import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';

/**
 * Tests E2E — Story 70-1b-1 (#1832) : la fiche d'un article (type, prix en lecture seule) et le
 * dialogue « Prix » (prix datés : ajout, retrait, droits par rôle). Montants factices ; aucune
 * donnée réelle. Sélecteurs par `id` et `data-testid`, jamais par un libellé traduit.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function loginAs(page: Page, username: string, password: string) {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

const suffix = () => `${Date.now()}-${Math.floor(Math.random() * 1e6)}`;

/** Le premier 1er janvier strictement après `jour` (`AAAA-MM-JJ`). */
function prochainPremierJanvier(jour: string): string {
	return `${Number(jour.slice(0, 4)) + 1}-01-01`;
}

async function ouvrirPrix(page: Page, name: string) {
	await page.goto(`/products?search=${encodeURIComponent(name)}`);
	const ligne = page.locator('tbody tr', { hasText: name });
	await expect(ligne).toHaveCount(1);
	await ligne.getByTestId('product-list-prices').click();
	await expect(page.getByTestId('product-prices-dialog')).toBeVisible();
	await expect(page.getByTestId('price-row').first()).toBeVisible();
}

test('administrateur : créer un loyer, annoncer puis retirer un prix, modifier le type sans toucher au prix', async ({
	page,
}) => {
	await loginAs(page, 'admin', 'admin123');
	const name = `Loyer, objet A ${suffix()}`;
	const aujourdhui = todayInZurich();
	const janvier = prochainPremierJanvier(aujourdhui);

	// Création : le type Loyer propose la TVA à 0 %.
	await page.goto('/products');
	await page.getByTestId('product-list-new').click();
	await page.fill('#form-name', name);
	await page.locator('#form-type').selectOption('rent');
	await expect(page.locator('#form-vat-rate')).toHaveValue('0.00');
	await expect(page.getByTestId('product-form-type-rent-vat')).toBeVisible();
	await page.fill('#form-price', '1000');
	await page.getByTestId('product-form-submit').click();
	await expect(page.locator('tbody').getByText(name)).toBeVisible();

	// « Prix » : ajouter un prix au 1er janvier suivant.
	await ouvrirPrix(page, name);
	await expect(page.getByTestId('price-row')).toHaveCount(1);
	await page.fill('#price-valid-from', janvier);
	await page.fill('#price-amount', '1100');
	await page.getByTestId('price-add-submit').click();
	await expect(page.getByTestId('price-row')).toHaveCount(2);
	await expect(page.getByTestId('price-row').first().getByTestId('price-in-force')).toBeVisible();
	await expect(page.getByTestId('price-next')).toBeVisible();
	const axe = await new AxeBuilder({ page }).include('[data-testid="product-prices-dialog"]').analyze();
	expect(axe.violations).toEqual([]);

	// Retirer l'entrée de janvier, par le panneau de confirmation.
	await page.getByTestId('price-row').nth(1).getByTestId('price-remove').click();
	await expect(page.getByTestId('price-remove-panel')).toBeVisible();
	await page.getByTestId('price-remove-confirm').click();
	await expect(page.getByTestId('price-row')).toHaveCount(1);
	await expect(page.getByTestId('price-next')).toHaveCount(0);
	await page.getByTestId('price-close').click();
	await expect(page.getByTestId('product-prices-dialog')).toHaveCount(0);

	// « Modifier » : aucun champ prix ; le prix en vigueur se lit ; changer le type garde le prix.
	const ligne = page.locator('tbody tr', { hasText: name });
	await ligne.getByTestId('product-list-edit').click();
	await expect(page.locator('#form-name')).toHaveValue(name);
	await expect(page.locator('#form-price')).toHaveCount(0);
	await expect(page.getByTestId('product-form-price-current')).toContainText('1’000.00');
	await page.locator('#form-type').selectOption('service');
	await page.getByTestId('product-form-submit').click();
	await expect(page.locator('#form-name')).toHaveCount(0);

	const ctx = await authedApiContext(page);
	try {
		const r = await ctx.get(`/api/v1/products?search=${encodeURIComponent(name)}&limit=10`);
		const items = ((await r.json()) as { items: Array<{ name: string; productType: string; unitPrice: string }> })
			.items;
		const lu = items.find((p) => p.name === name)!;
		expect(lu.productType).toBe('service');
		expect(Number(lu.unitPrice)).toBe(1000);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('comptable : ajoute, ne retire pas, date passée refusée par l’écran ; consultation : tableau seul', async ({
	page,
}) => {
	const comptable = await createUser(page, 'Comptable');
	const lecteur = await createUser(page, 'Consultation');
	await loginAs(page, 'admin', 'admin123');
	const name = `Loyer droits ${suffix()}`;
	const ctx = await authedApiContext(page);
	try {
		const created = await ctx.post('/api/v1/products', {
			data: { name, description: null, unitPrice: '900', vatRate: '0.00', productType: 'rent' },
		});
		expect(created.ok(), `article : ${created.status()}`).toBeTruthy();
		const id = ((await created.json()) as { id: number }).id;
		const futur = ajouterJoursIso(todayInZurich(), 30);
		const ajoute = await ctx.post(`/api/v1/products/${id}/prices`, {
			data: { validFrom: futur, unitPrice: '950', version: 1 },
		});
		expect(ajoute.ok(), `prix : ${ajoute.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);

	await loginAs(page, comptable, USER_PASSWORD);
	await ouvrirPrix(page, name);
	await expect(page.getByTestId('price-add-submit')).toBeVisible();
	await expect(page.getByTestId('price-remove')).toHaveCount(0);
	await page.fill('#price-valid-from', ajouterJoursIso(todayInZurich(), -1));
	await page.fill('#price-amount', '1000');
	await expect(page.getByTestId('price-add-submit')).toBeDisabled();
	await expect(page.getByTestId('price-date-error')).toBeVisible();
	await clearAuthStorage(page);

	await loginAs(page, lecteur, USER_PASSWORD);
	await ouvrirPrix(page, name);
	await expect(page.getByTestId('price-row')).toHaveCount(2);
	await expect(page.getByTestId('price-add-submit')).toHaveCount(0);
	await expect(page.getByTestId('price-remove')).toHaveCount(0);
	await expect(page.getByTestId('price-replace')).toHaveCount(0);
});

// Story 70-1b-4 (#1832) — le prix daté d'aujourd'hui se remplace, par le comptable aussi.
test('comptable : remplace le prix du jour, l’historique et la liste suivent', async ({ page }) => {
	const comptable = await createUser(page, 'Comptable');
	await loginAs(page, 'admin', 'admin123');
	const name = `Loyer remplacé ${suffix()}`;
	const futur = ajouterJoursIso(todayInZurich(), 30);
	const ctx = await authedApiContext(page);
	try {
		const created = await ctx.post('/api/v1/products', {
			data: { name, description: null, unitPrice: '900', vatRate: '0.00', productType: 'rent' },
		});
		expect(created.ok(), `article : ${created.status()}`).toBeTruthy();
		const id = ((await created.json()) as { id: number }).id;
		const ajoute = await ctx.post(`/api/v1/products/${id}/prices`, {
			data: { validFrom: futur, unitPrice: '950', version: 1 },
		});
		expect(ajoute.ok(), `prix : ${ajoute.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);

	await loginAs(page, comptable, USER_PASSWORD);
	await ouvrirPrix(page, name);
	const lignes = page.getByTestId('price-row');
	await expect(lignes).toHaveCount(2);
	await expect(page.getByTestId('price-replace')).toHaveCount(1);
	await lignes.first().getByTestId('price-replace').click();
	await expect(page.locator('#price-replace-amount')).toBeFocused();
	const axe = await new AxeBuilder({ page }).include('[data-testid="product-prices-dialog"]').analyze();
	expect(axe.violations).toEqual([]);

	await page.fill('#price-replace-amount', "1'050.50");
	await page.keyboard.press('Enter');
	await expect(page.getByTestId('price-replace-panel')).toHaveCount(0);
	await expect(lignes).toHaveCount(2);
	await expect(lignes.first()).toContainText('1’050.50');
	await expect(lignes.nth(1)).toContainText('950.00');
	await expect(lignes.first().getByTestId('price-replace')).toBeFocused();
	await page.getByTestId('price-close').click();
	await expect(page.locator('tbody tr', { hasText: name })).toContainText('1’050.50');
});
