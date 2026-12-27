import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';
import { ouvrirLesImmeubles } from './helpers/menu';

/**
 * Tests E2E — Story 80-4c (refs #223) : les écrans des immeubles et de leurs objets
 * (`/leases/buildings`, `/leases/buildings/{id}`).
 *
 * Sélecteurs : des `data-testid` et des `id`, jamais un libellé traduit. Le premier test s'exécute
 * sur une liste VIDE : il reste en tête du fichier (un seul worker, ordre du fichier).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const uniq = () => `${Date.now().toString().slice(-7)}${Math.floor(Math.random() * 100)}`;

async function login(page: Page, username = 'admin', password = 'admin123'): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function buildingViaApi(ctx: APIRequestContext, name: string): Promise<number> {
	const res = await ctx.post('/api/v1/buildings', { data: { name, address: 'Rue des Tilleuls 4, 1000 Exemple' } });
	expect(res.ok(), `immeuble : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

async function unitViaApi(ctx: APIRequestContext, buildingId: number, label: string): Promise<number> {
	const res = await ctx.post(`/api/v1/buildings/${buildingId}/units`, { data: { label, usage: 'dwelling' } });
	expect(res.ok(), `objet : ${res.status()} ${await res.text()}`).toBeTruthy();
	return ((await res.json()) as { id: number }).id;
}

test('liste vide, puis par le menu : créer un immeuble et deux objets, relus par l’API', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const nom = `Tilleuls ${uniq()}`;
		await ouvrirLesImmeubles(page);
		await expect(page).toHaveURL(/\/leases\/buildings$/);
		await expect(page.getByTestId('buildings-empty')).toBeVisible();

		await page.getByTestId('building-new').click();
		await page.locator('#building-f-name').fill(nom);
		await page.locator('#building-f-address').fill('Rue des Tilleuls 4, 1000 Exemple');
		await page.getByTestId('building-save').click();
		await expect(page).toHaveURL(/\/leases\/buildings\/\d+$/);
		await expect(page.getByTestId('building-title')).toContainText(nom);
		// L'onglet nomme la société, puis la page (#1582).
		await expect(page).toHaveTitle(new RegExp(`${nom}$`));

		await page.getByTestId('unit-new').click();
		await page.locator('#unit-f-label').fill('1er étage');
		await page.locator('#unit-f-floorArea').fill('82,5');
		await page.getByTestId('unit-save').click();
		await expect(page.getByTestId('unit-form-panel')).toHaveCount(0);
		await expect(page.getByTestId('unit-new')).toBeFocused();
		await page.getByTestId('unit-new').click();
		await page.locator('#unit-f-label').fill('Garage 3');
		await page.locator('#unit-f-usage').selectOption('annex');
		await page.getByTestId('unit-save').click();
		await expect(page.locator('[data-testid^="unit-row-"]')).toHaveCount(2);

		const id = Number(page.url().split('/').pop());
		const lu = await (await ctx.get(`/api/v1/buildings/${id}`)).json();
		expect(
			lu.units.map((u: { label: string; usage: string; floorArea: string | null }) => [u.label, u.usage, u.floorArea])
		).toEqual([
			['1er étage', 'dwelling', '82.50'],
			['Garage 3', 'annex', null],
		]);

		// *Supprimer* l'immeuble est éteint, et l'immeuble est dans la liste avec ses deux objets.
		await expect(page.getByTestId('building-delete')).toBeDisabled();
		await page.getByTestId('building-back').click();
		await expect(page.getByTestId(`building-units-${id}`)).toHaveText('2');
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('/leases/buildings est la liste des immeubles, non une fiche de bail', async ({ page }) => {
	await login(page);
	await page.goto('/leases/buildings');
	await expect(page.getByTestId('building-new')).toBeVisible();
	await expect(page.locator('[id^="lease-f-"]')).toHaveCount(0);
});

test('un nom déjà pris se dit sous son champ, et la saisie reste', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const nom = `Érables ${uniq()}`;
		await buildingViaApi(ctx, nom);
		await page.goto('/leases/buildings');
		await page.getByTestId('building-new').click();
		await page.locator('#building-f-name').fill(nom);
		await page.getByTestId('building-save').click();
		await expect(page.locator('#building-f-name-error')).toBeVisible();
		await expect(page.locator('#building-f-name')).toBeFocused();
		await expect(page.locator('#building-f-name')).toHaveValue(nom);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('modifier un objet, puis le supprimer ; l’immeuble vidé se supprime', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const id = await buildingViaApi(ctx, `Sapins ${uniq()}`);
		const objet = await unitViaApi(ctx, id, 'Cave 1');
		await page.goto(`/leases/buildings/${id}`);
		await page.getByTestId(`unit-edit-${objet}`).click();
		await page.locator('#unit-f-label').fill('Cave 2');
		await page.getByTestId('unit-save').click();
		await expect(page.getByTestId(`unit-row-${objet}`)).toContainText('Cave 2');

		await page.getByTestId(`unit-delete-${objet}`).click();
		await expect(page.getByTestId('unit-delete-dialog')).toBeVisible();
		await page.getByTestId('unit-delete-confirm').click();
		await expect(page.getByTestId('units-empty')).toBeVisible();

		await page.getByTestId('building-delete').click();
		await page.getByTestId('building-delete-confirm').click();
		await expect(page).toHaveURL(/\/leases\/buildings$/);
		await expect(page.getByTestId(`building-row-${id}`)).toHaveCount(0);
		expect((await ctx.get(`/api/v1/buildings/${id}`)).status()).toBe(404);
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('archiver un immeuble, le retrouver par la case, le réactiver', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const id = await buildingViaApi(ctx, `Bouleaux ${uniq()}`);
		await page.goto(`/leases/buildings/${id}`);
		await page.getByTestId('building-archive').click();
		await expect(page.getByTestId('building-archived-note')).toBeVisible();
		await expect(page.getByTestId('unit-new')).toHaveCount(0);

		await page.getByTestId('building-back').click();
		await expect(page.getByTestId('buildings-table')).toBeVisible();
		await expect(page.getByTestId(`building-row-${id}`)).toHaveCount(0);
		await page.getByTestId('buildings-include-archived').check();
		await expect(page).toHaveURL(/includeArchived=true/);
		await page.getByTestId(`building-link-${id}`).click();

		await page.getByTestId('building-reactivate').click();
		await expect(page.getByTestId('building-archive')).toBeVisible();
		await expect(page.getByTestId('unit-new')).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('Échap ferme le panneau et rend le focus ; la bulle de *Supprimer* s’ouvre au clavier', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const id = await buildingViaApi(ctx, `Charmes ${uniq()}`);
		await unitViaApi(ctx, id, 'Rez');
		await page.goto(`/leases/buildings/${id}`);
		await page.getByTestId('unit-new').click();
		await expect(page.getByTestId('buildings-panel-open-note')).toBeVisible();
		await expect(page.getByTestId('building-archive')).toBeDisabled();
		await page.locator('#unit-f-label').fill('En cours');
		await page.keyboard.press('Escape');
		await expect(page.getByTestId('unit-form-panel')).toHaveCount(0);
		await expect(page.getByTestId('unit-new')).toBeFocused();

		// Une bulle se ferme au défilement (bits-ui) : attendre que la page soit en haut et immobile.
		await page.getByTestId('building-archive').focus();
		await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
		await expect.poll(() => page.evaluate(() => window.scrollY)).toBe(0);
		await page.waitForTimeout(300);
		await page.keyboard.press('Tab');
		await expect(page.getByTestId('building-delete-disabled-wrapper')).toBeFocused();
		await expect(page.locator('[data-slot="tooltip-content"]')).toBeVisible();
	} finally {
		await disposeContextSafe(ctx);
	}
});

test('Consultation : liste et fiche en lecture seule', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let id: number;
	let objet: number;
	try {
		id = await buildingViaApi(ctx, `Lecture ${uniq()}`);
		objet = await unitViaApi(ctx, id, 'Rez');
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
	const lecteur = await createUser(page, 'Consultation');
	await login(page, lecteur, USER_PASSWORD);

	await ouvrirLesImmeubles(page);
	await expect(page.getByTestId(`building-row-${id}`)).toBeVisible();
	await expect(page.getByTestId('building-new')).toHaveCount(0);
	await page.getByTestId(`building-link-${id}`).click();
	await expect(page.getByTestId(`unit-row-${objet}`)).toBeVisible();
	for (const testid of ['unit-new', 'building-edit', 'building-archive', 'building-delete', `unit-edit-${objet}`, `unit-delete-${objet}`]) {
		await expect(page.getByTestId(testid), testid).toHaveCount(0);
	}
});

test('accessibilité (axe) : la liste, la fenêtre, la fiche et le panneau', async ({ page }) => {
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		const id = await buildingViaApi(ctx, `Axe ${uniq()}`);
		await unitViaApi(ctx, id, 'Rez');
		const violations = async (zone: string) => (await new AxeBuilder({ page }).include(zone).analyze()).violations;

		await page.goto('/leases/buildings');
		await expect(page.getByTestId('buildings-table')).toBeVisible();
		expect(await violations('main')).toEqual([]);
		await page.getByTestId('building-new').click();
		await expect(page.locator('#building-f-name')).toBeVisible();
		// L'ouverture est animée : `axe` mesure les contrastes une fois la fenêtre posée.
		await page.getByTestId('building-form-dialog').evaluate((el) =>
			Promise.all(el.getAnimations({ subtree: true }).map((a) => a.finished))
		);
		expect(await violations('[data-testid="building-form-dialog"]')).toEqual([]);

		await page.goto(`/leases/buildings/${id}`);
		await expect(page.getByTestId('units-table')).toBeVisible();
		expect(await violations('main')).toEqual([]);
		await page.getByTestId('unit-new').click();
		await expect(page.locator('#unit-f-label')).toBeVisible();
		expect(await violations('main')).toEqual([]);
	} finally {
		await disposeContextSafe(ctx);
	}
});
