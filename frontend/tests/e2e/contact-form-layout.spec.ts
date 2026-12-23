import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext } from './helpers/test-state';

/**
 * Tests E2E — la fiche de contact élargie, sur deux colonnes (Story 99-2, #1985).
 *
 * Story 85-11 (reprise de `main`, ajout du coordinateur) — la 85-4b a sorti le formulaire de la
 * fenêtre (`Dialog`) dans le **panneau de la page** (`PagePanel`, `contact-form-panel`, borné à
 * 48 rem comme l'était la fenêtre). La fiche se mesure donc sur le panneau ; ce qui est vérifié
 * ne change pas : largeur et marges, deux colonnes puis une, aucun défilement horizontal, ordre
 * de tabulation (le numéro TVA de la 85-4b, `form-vat-number`, suit l'IDE), « Enregistrer »
 * atteignable sur un écran peu haut — par le défilement de la page, le panneau ne défilant plus
 * lui-même (il ne cache rien : son contenu tient dans sa hauteur).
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
/**
 * Les boîtes de plusieurs éléments, lues **ensemble** (un seul `evaluate`). Story 85-11 : le
 * panneau se fait défiler en douceur à l'ouverture (`scrollIntoView({ behavior: 'smooth' })`) ;
 * deux lectures successives pendant ce défilement comparaient deux instants différents.
 */
const boitesEnsemble = (page: Page, sels: string[]) =>
	page.evaluate((s) => s.map((sel) => {
		const r = document.querySelector(sel)!.getBoundingClientRect();
		return { x: r.x, y: r.y, width: r.width, height: r.height };
	}), sels);
const fiche = (page: Page) => page.getByTestId('contact-form-panel');

/** Repère d'un élément focalisé : son `id` ou son `data-testid`. */
const reperer = (page: Page) =>
	page.evaluate(() => {
		const e = document.activeElement as HTMLElement | null;
		if (!e) return '?';
		if (e.id) return e.id;
		const t = e.getAttribute('data-testid');
		if (t) return t;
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
	test('AC1 — à 1280 px le panneau mesure environ 770 px ; à 700 px il garde 16 px de marge (M1)', async ({ page }) => {
		await ouvrirCreation(page, 1280);
		// Le formulaire est dans le panneau de la page, plus dans une fenêtre (85-4b).
		await expect(page.locator('[data-slot="dialog-content"]')).toHaveCount(0);
		await expect(fiche(page).locator('#form-type')).toBeVisible();
		const b = await fiche(page).boundingBox();
		expect(b!.width).toBeGreaterThanOrEqual(740);
		expect(b!.width).toBeLessThanOrEqual(790);
		await page.getByRole('button', { name: /Annuler|Abbrechen|Annulla|Cancel/ }).click();
		await page.setViewportSize({ width: 700, height: 900 });
		await page.getByTestId('contact-new').click();
		// Le panneau vit dans la mise en page de l'application, large d'au moins 1280 px
		// (`min-w-[1280px]`) : sur un écran de 700 px la page défile ; ses 16 px de marge se mesurent
		// donc dans la zone de contenu (`main`), non dans la fenêtre du navigateur.
		const [e, zone] = await boitesEnsemble(page, ['[data-testid="contact-form-panel"]', 'main']);
		expect(e.x - zone.x).toBeGreaterThanOrEqual(16);
		expect(zone.x + zone.width - (e.x + e.width)).toBeGreaterThanOrEqual(16);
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
		// La rue est en haut de la colonne de droite (sous la légende du bloc Adresse) : aucun champ
		// de la colonne n'est au-dessus d'elle. Pas de seuil en pixels depuis le haut de la colonne :
		// la hauteur de la légende et du libellé dépend des polices de l'environnement (66 à 72 px
		// mesurés sur le serveur d'exécution dans le panneau de page, sous 60 ailleurs).
		const ysChamps = await page
			.locator('[data-testid="contact-form-col-address"] input, [data-testid="contact-form-col-address"] select, [data-testid="contact-form-col-address"] textarea')
			.evaluateAll((els) => els.map((el) => el.getBoundingClientRect().y));
		expect(ysChamps.length).toBeGreaterThan(1);
		expect(rue.y).toBeLessThanOrEqual(Math.min(...ysChamps) + 1);
		expect(rue.y).toBeGreaterThanOrEqual(droite.y);
	});

	test('AC3 — à 600 px : une colonne, même abscisse et même largeur, pas de défilement horizontal (M2)', async ({ page }) => {
		await ouvrirCreation(page, 600);
		const [g, d] = await boitesEnsemble(page, [
			'[data-testid="contact-form-col-identity"]',
			'[data-testid="contact-form-col-address"]',
		]);
		expect(Math.abs(g.x - d.x)).toBeLessThan(1);
		expect(Math.abs(g.width - d.width)).toBeLessThan(1);
		expect(d.y).toBeGreaterThanOrEqual(g.y + g.height - 1);
		const defile = await fiche(page).evaluate((e) => e.scrollWidth > e.clientWidth);
		expect(defile).toBe(false);
		// Ni la page : le panneau ne l'élargit pas. (La mise en page de l'application a une largeur
		// minimale de 1280 px : à 600 px elle défile déjà sans le panneau ; c'est cette largeur que
		// le formulaire ne doit pas dépasser.)
		const largeurOuverte = await page.evaluate(() => document.documentElement.scrollWidth);
		await page.getByRole('button', { name: /Annuler|Abbrechen|Annulla|Cancel/ }).click();
		const largeurFermee = await page.evaluate(() => document.documentElement.scrollWidth);
		expect(largeurOuverte).toBeLessThanOrEqual(largeurFermee);
		await page.getByTestId('contact-new').click();
		await expect(page.locator('#form-type')).toBeVisible();
		// Le bouton d'enregistrement s'atteint par défilement interne.
		const submit = page.getByTestId('contact-form-submit');
		await submit.scrollIntoViewIfNeeded();
		await expect(submit).toBeInViewport();
	});

	test('AC4 — ordre de tabulation d’une entreprise, à 1280 et à 600 px (M3, M4)', async ({ page }) => {
		const attendu = [
			'form-type', 'form-name', 'contact-form-is-client', 'contact-form-is-supplier', 'form-ide',
			'form-vat-number', 'form-email', 'form-phone', 'form-language', ...SUITE_DROITE, 'contact-form-cancel', 'contact-form-submit',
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
		for (let i = 0; i < 8; i++) {
			await page.keyboard.press('Tab');
			vus.push(await reperer(page));
		}
		expect(vus).toEqual(['form-firstname', 'form-lastname', 'form-salutation', 'contact-form-is-client', 'contact-form-is-supplier', 'form-ide', 'form-vat-number', 'form-email']);
	});

	test('M7 — sur un écran peu haut (600 × 500), Enregistrer reste atteignable par défilement', async ({ page }) => {
		await ouvrirCreation(page, 600, 500);
		const submit = page.getByTestId('contact-form-submit');
		await submit.scrollIntoViewIfNeeded();
		await expect(submit).toBeInViewport();
		// Le panneau ne cache rien sous un défilement interne : son contenu tient dans sa hauteur,
		// la page défile (85-4b : plus de fenêtre bornée à la hauteur de l'écran).
		const cache = await fiche(page).evaluate((e) => e.scrollHeight > e.clientHeight + 1);
		expect(cache).toBe(false);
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
