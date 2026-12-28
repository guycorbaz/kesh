/**
 * Story 118-3 (#1358) — la réponse d'une création de contact se perd APRÈS l'écriture : le
 * contact existe, le navigateur ne le sait pas. L'écran garde la saisie, avertit et montre le
 * contact ; au panneau d'une facture fournisseur, *Retenir* le sélectionne. Un seul contact naît.
 *
 * La coupure est réelle (patron `supplier-invoice-unknown-outcome.spec.ts`) : `route.fetch()`
 * envoie la requête au serveur, puis `route.abort()` jette sa réponse.
 *
 * Décor synthétique : le seed `with-company`, des noms uniques inventés.
 */
import { expect, test, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { token } from './helpers/inbox';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Coupe la réponse de la première création, une fois le contact écrit par le serveur. */
async function couperLaCreation(page: Page): Promise<void> {
	let coupe = false;
	await page.route('**/api/v1/contacts', async (route) => {
		if (route.request().method() !== 'POST' || coupe) return route.fallback();
		coupe = true;
		const response = await route.fetch();
		expect(response.status(), 'le serveur a bien créé').toBe(201);
		await route.abort('connectionreset');
	});
}

/** Les identifiants des contacts de ce nom exact, lus par l'API. */
async function contactsNommes(page: Page, nom: string): Promise<number[]> {
	const ctx = await authedApiContext(page);
	try {
		const r = await ctx.get(`/api/v1/contacts?limit=100&search=${encodeURIComponent(nom)}`);
		expect(r.ok(), `liste : ${r.status()}`).toBeTruthy();
		const { items } = (await r.json()) as { items: Array<{ id: number; name: string }> };
		return items.filter((c) => c.name === nom).map((c) => c.id);
	} finally {
		await disposeContextSafe(ctx);
	}
}

test('carnet : création coupée après l’écriture, l’avis nomme le contact, un seul existe', async ({ page }) => {
	const nom = `Atelier Exemple ${token()}`;
	await login(page);
	await page.goto('/contacts');
	await couperLaCreation(page);
	await page.getByTestId('contact-new').click();
	await page.locator('#form-name').fill(nom);
	await page.getByTestId('contact-form-submit').click();

	const avis = page.getByTestId('contact-create-unknown');
	await expect(avis).toContainText(nom);
	await expect(avis).toContainText(/\d{2}\.\d{2}\.\d{4} \d{2}:\d{2}/);
	await expect(page.locator('#form-name')).toHaveValue(nom);
	await expect(page.getByTestId('contact-form-submit')).toBeEnabled();
	await expect(page.getByTestId('contact-form-error')).toHaveCount(0);
	expect(await contactsNommes(page, nom)).toHaveLength(1);
});

test('carnet : l’avis ne suit pas sur le formulaire d’un autre contact', async ({ page }) => {
	const nom = `Atelier Exemple ${token()}`;
	await login(page);
	await page.goto('/contacts');
	await couperLaCreation(page);
	await page.getByTestId('contact-new').click();
	await page.locator('#form-name').fill(nom);
	await page.getByTestId('contact-form-submit').click();
	await expect(page.getByTestId('contact-create-unknown')).toContainText(nom);
	// Le geste naturel : ouvrir la fiche du contact, dans la liste relue sous le formulaire.
	// Le courriel saisi après l'envoi prouve que le formulaire a changé : la fiche n'en porte pas.
	await page.locator('#form-email').fill('apres@exemple.example');
	await page.locator('tr', { hasText: nom }).getByTestId('contact-edit').click();
	await expect(page.locator('#form-email')).toHaveValue('');
	await expect(page.locator('#form-name')).toHaveValue(nom);
	await expect(page.getByTestId('contact-create-unknown')).toHaveCount(0);
});

test('panneau d’une facture : création coupée, Retenir sélectionne le fournisseur, la saisie reste', async ({ page }) => {
	const nom = `Fournitures Exemple ${token()}`;
	await login(page);
	await page.goto('/supplier-invoices/new');
	const ligne = page.getByTestId('supplier-invoice-line').first();
	await ligne.getByTestId('supplier-invoice-line-desc').fill('Papier et classeurs');
	await ligne.getByTestId('supplier-invoice-line-unit-price').fill('84.50');
	await couperLaCreation(page);
	await page.getByTestId('supplier-new-open').click();
	await page.getByTestId('supplier-new-name').fill(nom);
	await page.getByTestId('supplier-new-create').click();

	await expect(page.getByTestId('contact-create-unknown')).toContainText(nom);
	await page.getByTestId('contact-create-unknown-retain').click();
	await expect(page.getByTestId('supplier-new-panel')).toHaveCount(0);
	const crees = await contactsNommes(page, nom);
	expect(crees).toHaveLength(1);
	await expect(page.getByTestId('supplier-invoice-supplier')).toHaveValue(String(crees[0]));
	await expect(ligne.getByTestId('supplier-invoice-line-desc')).toHaveValue('Papier et classeurs');
	await expect(ligne.getByTestId('supplier-invoice-line-unit-price')).toHaveValue('84.50');
});
