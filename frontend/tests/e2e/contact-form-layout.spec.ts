import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext } from './helpers/test-state';

/**
 * Tests E2E — la fiche de contact élargie, sur deux colonnes (Story 99-2, #1985).
 *
 * Seule l'E2E prouve ce que jsdom ne voit pas : la largeur mesurée de la fenêtre, le passage
 * de deux colonnes à une, l'absence de défilement horizontal, l'ordre réel de tabulation. Les
 * écrans sont fixés par `page.setViewportSize` ; les sélecteurs sont des `id` ou des
 * `data-testid` (garde KF-043 : jamais un libellé traduit).
 *
 * ⚠️ Le fichier DOIT être nommé `*.spec.ts` (`testMatch` de `playwright.config.ts`).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Ouvre la fiche de création dans un écran de la taille donnée. */
async function ouvrirCreation(page: Page, largeur: number, hauteur = 900) {
	await page.setViewportSize({ width: largeur, height: hauteur });
	await login(page);
	await page.goto('/contacts');
	await page.getByTestId('contact-new').click();
	await expect(page.locator('#form-type')).toBeVisible();
}

const boite = async (page: Page, sel: string) => {
	const b = await page.locator(sel).boundingBox();
	if (!b) throw new Error(`pas de boîte pour ${sel}`);
	return b;
};
const fiche = (page: Page) => page.locator('[data-slot="dialog-content"]');

/** Repère d'un élément focalisé : son `id`, son `data-testid`, ou « annuler » pour le bouton du pied. */
const reperer = (page: Page) =>
	page.evaluate(() => {
		const e = document.activeElement as HTMLElement | null;
		if (!e) return '?';
		if (e.id) return e.id;
		const t = e.getAttribute('data-testid');
		if (t) return t;
		if (e.tagName === 'BUTTON' && e.getAttribute('type') === 'button' && e.closest('form')) return 'annuler';
		return `${e.tagName.toLowerCase()}?`;
	});

/** Tab successifs depuis `form-type` jusqu'au bouton d'enregistrement ; `saisies` remplit au passage. */
async function parcours(page: Page, saisies: Record<string, string>, max = 30): Promise<string[]> {
	await page.focus('#form-type');
	const vus: string[] = ['form-type'];
	for (let i = 0; i < max; i++) {
		await page.keyboard.press('Tab');
		const r = await reperer(page);
		vus.push(r);
		if (saisies[r] !== undefined) await page.keyboard.type(saisies[r]);
		if (r === 'contact-form-submit') break;
	}
	return vus;
}

const SUITE_DROITE = ['form-street', 'form-building', 'form-npa', 'form-city', 'form-country', 'form-client-number', 'form-payment-terms-days', 'form-payment-terms'];

test.describe('Fiche de contact — deux colonnes (99-2)', () => {
	test('AC1 — à 1280 px la fenêtre mesure environ 770 px ; à 700 px elle garde 16 px de marge (M1)', async ({ page }) => {
		await ouvrirCreation(page, 1280);
		const b = await fiche(page).boundingBox();
		expect(b!.width).toBeGreaterThanOrEqual(740);
		expect(b!.width).toBeLessThanOrEqual(790);
		await page.getByRole('button', { name: /Annuler|Abbrechen|Annulla|Cancel/ }).click();
		await page.setViewportSize({ width: 700, height: 900 });
		await page.getByTestId('contact-new').click();
		const e = await fiche(page).boundingBox();
		expect(e!.x).toBeGreaterThanOrEqual(16);
		expect(700 - (e!.x + e!.width)).toBeGreaterThanOrEqual(16);
	});

	test('AC2 — à 1280 px : l’e-mail est à gauche de la rue ; IDE à gauche ; paiement à droite (M2, M3)', async ({ page }) => {
		await ouvrirCreation(page, 1280);
		const email = await boite(page, '#form-email');
		const rue = await boite(page, '#form-street');
		expect(email.x + email.width).toBeLessThanOrEqual(rue.x);
		const gauche = await boite(page, '[data-testid="contact-form-col-identity"]');
		const droite = await boite(page, '[data-testid="contact-form-col-address"]');
		const ide = await boite(page, '#form-ide');
		expect(ide.x).toBeGreaterThanOrEqual(gauche.x);
		expect(ide.x + ide.width).toBeLessThanOrEqual(droite.x);
		for (const id of ['form-client-number', 'form-payment-terms-days', 'form-payment-terms']) {
			const b = await boite(page, `#${id}`);
			expect(b.x, id).toBeGreaterThanOrEqual(droite.x);
		}
		// La rue est en haut de la colonne de droite (sous la légende du bloc Adresse).
		expect(rue.y - droite.y).toBeLessThan(60);
	});

	test('AC3 — à 600 px : une colonne, même abscisse et même largeur, pas de défilement horizontal (M2)', async ({ page }) => {
		await ouvrirCreation(page, 600);
		const g = await boite(page, '[data-testid="contact-form-col-identity"]');
		const d = await boite(page, '[data-testid="contact-form-col-address"]');
		expect(Math.abs(g.x - d.x)).toBeLessThan(1);
		expect(Math.abs(g.width - d.width)).toBeLessThan(1);
		expect(d.y).toBeGreaterThanOrEqual(g.y + g.height - 1);
		const defile = await fiche(page).evaluate((e) => e.scrollWidth > e.clientWidth);
		expect(defile).toBe(false);
		// Le bouton d'enregistrement s'atteint par défilement interne.
		const submit = page.getByTestId('contact-form-submit');
		await submit.scrollIntoViewIfNeeded();
		await expect(submit).toBeInViewport();
	});

	test('AC4 — ordre de tabulation d’une entreprise, à 1280 et à 600 px (M3, M4)', async ({ page }) => {
		const attendu = [
			'form-type', 'form-name', 'contact-form-is-client', 'contact-form-is-supplier', 'form-ide',
			'form-email', 'form-phone', 'form-language', ...SUITE_DROITE, 'annuler', 'contact-form-submit',
		];
		await ouvrirCreation(page, 1280);
		expect(await parcours(page, { 'form-name': 'Atelier Essai Deux Colonnes' })).toEqual(attendu);
		await page.getByRole('button', { name: /Annuler|Abbrechen|Annulla|Cancel/ }).click();
		await page.setViewportSize({ width: 600, height: 900 });
		await page.getByTestId('contact-new').click();
		await expect(page.locator('#form-type')).toBeVisible();
		expect(await parcours(page, { 'form-name': 'Atelier Essai Deux Colonnes' })).toEqual(attendu);
	});

	test('AC4 — ordre de tabulation d’une personne (M3, M4)', async ({ page }) => {
		await ouvrirCreation(page, 1280);
		await page.selectOption('#form-type', 'Personne');
		await page.focus('#form-type');
		const vus: string[] = [];
		for (let i = 0; i < 7; i++) {
			await page.keyboard.press('Tab');
			vus.push(await reperer(page));
		}
		expect(vus).toEqual(['form-firstname', 'form-lastname', 'form-salutation', 'contact-form-is-client', 'contact-form-is-supplier', 'form-ide', 'form-email']);
	});

	test('M7 — sur un écran peu haut (600 × 500), Enregistrer reste atteignable par défilement interne', async ({ page }) => {
		await ouvrirCreation(page, 600, 500);
		const submit = page.getByTestId('contact-form-submit');
		await submit.scrollIntoViewIfNeeded();
		await expect(submit).toBeInViewport();
		const b = await fiche(page).boundingBox();
		expect(b!.height).toBeLessThanOrEqual(500);
	});

	test('Géométrie de la grille — une colonne ne déborde pas sur l’autre quand un avertissement porte un nom très long', async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 900 });
		await login(page);
		// Un contact au nom d'un seul tenant (255 caractères au plus) et à l'IDE connu : l'avertissement
		// « IDE déjà pris » le nomme, sous le champ, et n'a aucun point de coupure.
		const api = await authedApiContext(page);
		try {
			const r = await api.post('/api/v1/contacts', {
				data: { contactType: 'Entreprise', name: 'Z' + 'x'.repeat(200), isClient: true, isSupplier: false, ideNumber: 'CHE-109.322.551',
					addressStructured: { street: 'Rue du Test', building: '1', postalCode: '1000', city: 'Lausanne', country: 'CH' } },
			});
			expect(r.ok()).toBe(true);
		} finally {
			await api.dispose();
		}
		await page.goto('/contacts');
		await page.getByTestId('contact-new').click();
		await page.fill('#form-name', 'Autre contact');
		await page.fill('#form-ide', 'CHE-109.322.551');
		await expect(page.getByTestId('contact-duplicate-ide')).toContainText('Zxxxx');
		const g = await boite(page, '[data-testid="contact-form-col-identity"]');
		const d = await boite(page, '[data-testid="contact-form-col-address"]');
		expect(g.x + g.width).toBeLessThanOrEqual(d.x + 1);
		const f = await boite(page, 'form');
		expect(d.x + d.width).toBeLessThanOrEqual(f.x + f.width + 1);
	});
});
