import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import { createContactWithAddressViaApi, createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { ouvrirLesBaux, reglerLoyersEtBaux } from './helpers/menu';

/**
 * Tests E2E — Story 80-6, lot B (refs #223) : la case « Gérer des loyers et des baux » des Paramètres,
 * et le groupe « Loyers et baux » du menu qu'elle montre ou cache.
 *
 * Chaque test pose lui-même la case dont il part. Sélecteurs : des `data-testid` et des `id`.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const GROUPE = 'nav-group-loyers';

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Connecté en administrateur, la case à `valeur`. L'appelant referme le contexte rendu. */
async function partir(page: Page, valeur: boolean): Promise<APIRequestContext> {
	await login(page);
	const ctx = await authedApiContext(page);
	await reglerLoyersEtBaux(ctx, valeur);
	return ctx;
}

/** Attend que le menu ait lu la société : sans cela, « le groupe est absent » est aussi l'état de départ. */
async function menuLu(page: Page): Promise<void> {
	await expect(page.getByTestId('company-name')).toBeVisible();
}

async function creer(ctx: APIRequestContext, chemin: string, data: Record<string, unknown>): Promise<number> {
	const res = await ctx.post(chemin, { data });
	expect(res.ok(), `${chemin} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

test('cocher montre le menu sans recharger, décocher le cache', async ({ page }) => {
	await seedTestState('with-company');
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await page.goto('/settings');
		await menuLu(page);
		const laCase = page.getByTestId('settings-leases-enabled');
		const enregistrer = page.getByTestId('settings-leases-save');
		await expect(laCase, 'décochée au départ').not.toBeChecked();
		await expect(enregistrer).toBeDisabled();
		await expect(page.getByTestId(GROUPE)).toHaveCount(0);
		await page.evaluate(() => ((window as unknown as { temoin: boolean }).temoin = true));

		// Au clavier : Espace coche, Tab mène au bouton, Entrée enregistre.
		await laCase.focus();
		await page.keyboard.press('Space');
		await expect(laCase).toBeChecked();
		await expect(page.getByTestId(GROUPE), 'cocher ne suffit pas').toHaveCount(0);
		await page.keyboard.press('Tab');
		await expect(enregistrer).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(page.getByTestId(GROUPE)).toBeVisible();
		await expect(enregistrer).toBeDisabled();

		await ouvrirLesBaux(page);
		await expect(page).toHaveURL(/\/leases$/);
		await page.getByTestId('nav-group-administration-toggle').click();
		await page.getByTestId('nav-link-settings').click();
		await expect(laCase).toBeChecked();
		await laCase.click();
		await enregistrer.click();
		await expect(page.getByTestId(GROUPE)).toHaveCount(0);
		await expect(laCase).not.toBeChecked();

		expect(
			await page.evaluate(() => (window as unknown as { temoin?: boolean }).temoin),
			'aucun rechargement de la page'
		).toBe(true);
		const lue = (await (await ctx.get('/api/v1/companies/current')).json()) as {
			company: { managesLeases: boolean };
		};
		expect(lue.company.managesLeases).toBe(false);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('menu caché : les baux et les immeubles s’ouvrent par leur adresse', async ({ page }) => {
	const ctx = await partir(page, false);
	try {
		const nom = `Glycines ${Date.now()}`;
		const immeuble = await creer(ctx, '/api/v1/buildings', { name: nom, address: null });
		for (const [adresse, titre] of [
			['/leases', 'Baux'],
			['/leases/buildings', 'Immeubles'],
			[`/leases/buildings/${immeuble}`, nom],
		]) {
			await page.goto(adresse);
			await menuLu(page);
			await expect(page.locator('main h1')).toHaveText(titre);
			expect(new URL(page.url()).pathname, 'aucun renvoi').toBe(adresse);
			await expect(page.getByTestId(GROUPE)).toHaveCount(0);
		}
		// Sur une page du groupe caché, aucun groupe n'est ouvert ; un clic en ouvre un.
		await page.goto('/leases');
		await menuLu(page);
		const ouverts = page.locator('aside nav button[aria-expanded="true"]');
		await expect(ouverts).toHaveCount(0);
		await page.getByTestId('nav-group-mensuel-toggle').click();
		await expect(ouverts).toHaveCount(1);
	} finally {
		await disposeContextSafe(ctx);
	}
});

// Reçu de la 80-4c-bis, arrivée avant ce lot (B5) : l'écran des baux y remarche.
test('menu caché : la création et la fiche d’un bail s’ouvrent et s’enregistrent', async ({ page }) => {
	const ctx = await partir(page, false);
	try {
		const n = Date.now().toString().slice(-7);
		const contactId = await createContactWithAddressViaApi(page, `Locataire ${n}`);
		const rentAccountId = await creer(ctx, '/api/v1/accounts', {
			number: `R${n}`,
			name: 'Loyers',
			accountType: 'Revenue',
		});
		const immeuble = await creer(ctx, '/api/v1/buildings', { name: `Lilas ${n}`, address: null });
		const unitId = await creer(ctx, `/api/v1/buildings/${immeuble}/units`, { label: 'Rez', usage: 'dwelling' });
		const bail = await creer(ctx, '/api/v1/leases', {
			contactId,
			unitId,
			rentAccountId,
			startDate: '2026-01-01',
			amounts: [{ validFrom: '2026-01-01', rentAmount: '1000.00' }],
		});

		await page.goto('/leases/new');
		await menuLu(page);
		await expect(page.locator('main h1')).toHaveText('Nouveau bail');
		await expect(page.locator('#lease-f-unitId')).toBeVisible();
		expect(new URL(page.url()).pathname, 'aucun renvoi').toBe('/leases/new');
		await expect(page.getByTestId(GROUPE)).toHaveCount(0);

		await page.goto(`/leases/${bail}`);
		await menuLu(page);
		await expect(page.getByTestId('lease-unit')).toContainText('Rez');
		await expect(page.getByTestId(GROUPE)).toHaveCount(0);
		await page.locator('#lease-f-remark').fill('Menu caché');
		await page.getByTestId('lease-save').click();
		await expect
			.poll(async () => ((await (await ctx.get(`/api/v1/leases/${bail}`)).json()) as { remark: string }).remark)
			.toBe('Menu caché');
		expect(new URL(page.url()).pathname).toBe(`/leases/${bail}`);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test("menu caché : la facture d'un bail reste dans Factures (80-5c)", async ({ page }) => {
	const nom = `Locataire ${Date.now()}`;
	const ctx = await partir(page, false);
	try {
		const contactId = await createContactWithAddressViaApi(page, nom);
		const rentAccountId = await creer(ctx, '/api/v1/accounts', {
			number: `R${Date.now().toString().slice(-8)}`,
			name: 'Produits des loyers',
			accountType: 'Revenue',
		});
		const immeuble = await creer(ctx, '/api/v1/buildings', { name: `Immeuble ${Date.now()}`, address: null });
		const unitId = await creer(ctx, `/api/v1/buildings/${immeuble}/units`, { label: 'Rez', usage: 'dwelling' });
		const mois = todayInZurich().slice(0, 7);
		const bail = await creer(ctx, '/api/v1/leases', {
			contactId,
			unitId,
			rentAccountId,
			startDate: `${mois}-01`,
			amounts: [{ validFrom: `${mois}-01`, rentAmount: '1000.00' }],
		});
		const res = await ctx.post('/api/v1/leases/invoices/prepare', { data: { month: mois } });
		expect(res.ok(), `${res.status()} ${await res.text()}`).toBeTruthy();

		await page.goto('/invoices');
		await menuLu(page);
		await expect(page.getByTestId(GROUPE)).toHaveCount(0);
		await expect(page.locator('main table')).toContainText(nom);
		// L'écran du mois s'ouvre encore par son adresse (R2115).
		await page.goto('/leases/invoices');
		await expect(page.getByTestId(`month-invoice-${bail}`)).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

for (const role of ['Comptable', 'Consultation']) {
	test(`${role} : case en lecture, et le menu suit la société`, async ({ page }) => {
		const username = await createUser(page, role);
		await disposeContextSafe(await partir(page, true));
		await clearAuthStorage(page);
		await login(page, username, USER_PASSWORD);
		await page.goto('/settings');
		await expect(page.getByTestId('settings-leases-enabled')).toBeChecked();
		await expect(page.getByTestId('settings-leases-enabled')).toBeDisabled();
		await expect(page.getByTestId('settings-leases-save')).toHaveCount(0);
		await expect(page.getByTestId('settings-leases-admin-only')).toBeVisible();
		await expect(page.getByTestId(GROUPE)).toBeVisible();
	});
}

test('axe : la page des Paramètres, et le cadre avec le groupe ouvert', async ({ page }) => {
	const ctx = await partir(page, true);
	try {
		await page.goto('/settings');
		await expect(page.getByTestId('settings-leases-enabled')).toBeVisible();
		const groupe = page.getByTestId('nav-group-loyers-toggle');
		await groupe.click();
		await expect(groupe).toHaveAttribute('aria-expanded', 'true');
		await page.waitForLoadState('networkidle');
		const resultat = await new AxeBuilder({ page }).analyze();
		expect(resultat.violations).toEqual([]);
	} finally {
		await disposeContextSafe(ctx);
	}
});
