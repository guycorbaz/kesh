import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

/**
 * Tests E2E — le champ de compte quand la liste des comptes ne se charge pas (Story 89-8, #1938).
 *
 * Avant la story, en mode dégradé, le nombre tapé dans le champ de compte partait comme
 * IDENTIFIANT INTERNE d'un compte (`accounts.id`) : une écriture ou un article pouvait viser un autre
 * compte que celui voulu. Désormais le champ est en lecture seule, dit pourquoi, propose
 * « Réessayer », et rien ne s'enregistre tant que la liste n'est pas chargée.
 *
 * ⚠️ Le chargement est simulé par `page.route` (un 500 sur `GET /api/v1/accounts`) : sans cela, le
 * serveur répond 200 et le test est vert par construction. La frappe se joue par `pressSequentially`
 * (`fill` échoue sur un champ `readonly`). Sélecteurs par `data-testid` (garde KF-043).
 *
 * Convention Playwright du dépôt : le fichier DOIT s'appeler `*.spec.ts`.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

const COMPTES = '**/api/v1/accounts*';

async function login(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Les comptes en échec : 500 immédiat (`fetchWithRetry` ne rejoue que réseau, délai et 503). */
async function faireEchouerLesComptes(page: import('@playwright/test').Page) {
	await page.route(COMPTES, (route) => route.fulfill({ status: 500, body: '{}' }));
}

async function numerosDuPlan(page: import('@playwright/test').Page) {
	const ctx = await authedApiContext(page);
	try {
		const resp = await ctx.get('/api/v1/accounts?includeArchived=false');
		expect(resp.ok()).toBeTruthy();
		const comptes: Array<{ id: number; number: string }> = await resp.json();
		const actif = comptes.find((a) => /^10[0-9]{2}$/.test(a.number)) ?? comptes[0];
		const produit = comptes.find((a) => /^3[0-9]{3}$/.test(a.number)) ?? comptes[1];
		return { debit: actif.number, credit: produit.number, debitId: actif.id, creditId: produit.id };
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('Champ de compte — liste des comptes en échec', () => {
	test('scénario 1, écriture : lecture seule, motif, Réessayer, saisie intacte, écriture enregistrée', async ({
		page,
	}) => {
		await login(page);
		const { debit, credit, debitId, creditId } = await numerosDuPlan(page);
		await faireEchouerLesComptes(page);
		await page.goto('/journal-entries');
		await page.getByRole('button', { name: /Nouvelle écriture/ }).click();

		const champs = page.locator('input[aria-autocomplete="list"]');
		await expect(page.getByTestId('account-load-failed').first()).toBeVisible();
		await expect(champs.first()).toHaveJSProperty('readOnly', true);
		await champs.first().pressSequentially('10');
		await expect(champs.first()).toHaveValue('');

		// Accessibilité, bornée au champ, à son motif et à son bouton (aucune mesure n'existe sur la page entière).
		const axe = await new AxeBuilder({ page })
			.include('input[aria-autocomplete="list"]')
			.include('[data-testid="account-load-failed"]')
			.include('[data-testid="account-retry"]')
			// Défaut PRÉEXISTANT du composant, étranger à la story : `aria-expanded` posé sur un
			// `<input type="text">` sans rôle `combobox` (`aria-allowed-attr`), dans tous les états du
			// champ. Le corriger changerait le rôle de tous les champs de compte (des centaines de
			// tests le visent par `textbox`) : hors périmètre, tracé : #1935 (l'exclusion se retire à sa fermeture).
			.disableRules(['aria-allowed-attr'])
			.analyze();
		expect(axe.violations).toEqual([]);

		const description = `E2E 89-8 ${Date.now()}`;
		await page.fill('#entry-description', description);
		await page.locator('input[inputmode="decimal"]').nth(0).fill('100.00');
		await page.locator('input[inputmode="decimal"]').nth(3).fill('100.00');

		// Réessayer : la liste revient, la saisie (libellé, montants) est intacte.
		await page.unroute(COMPTES);
		await page.getByTestId('account-retry').first().click();
		await expect(champs.first()).toHaveJSProperty('readOnly', false);
		await expect(page.getByTestId('account-load-failed')).toHaveCount(0);
		await expect(page.locator('#entry-description')).toHaveValue(description);
		await expect(page.locator('input[inputmode="decimal"]').nth(0)).toHaveValue('100.00');

		await champs.nth(0).fill(debit);
		await page.getByRole('listbox').getByRole('option').first().click();
		await champs.nth(1).fill(credit);
		await page.getByRole('listbox').getByRole('option').first().click();
		await expect(page.getByText(/✓ Équilibré/)).toBeVisible();
		await page.getByTestId('journal-entry-submit').click();
		await expect(page.getByText(description)).toBeVisible({ timeout: 5000 });

		// Vérité de l'API : l'écriture enregistrée porte les comptes CHOISIS dans la liste revenue,
		// non un nombre tapé pendant l'échec.
		const ctx = await authedApiContext(page);
		try {
			const resp = await ctx.get(`/api/v1/journal-entries?description=${encodeURIComponent(description)}`);
			expect(resp.ok()).toBeTruthy();
			const liste: { items: Array<{ lines: Array<{ accountId: number }> }> } = await resp.json();
			expect(liste.items.length).toBe(1);
			expect(liste.items[0].lines.map((l) => l.accountId)).toEqual([debitId, creditId]);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('scénario 2, fiche d’article : lecture seule, avis sans identifiant, Créer refusé, Réessayer débloque', async ({
		page,
	}) => {
		await login(page);
		await faireEchouerLesComptes(page);
		const envois: string[] = [];
		page.on('request', (req) => {
			if (req.method() === 'POST' && /\/api\/v1\/products$/.test(req.url())) envois.push(req.url());
		});
		await page.goto('/products');
		await page.getByRole('button', { name: /Nouveau produit/ }).click();
		await page.fill('#form-name', `Article 89-8 ${Date.now()}`);
		await page.fill('#form-price', '100');

		await expect(page.locator('#form-revenue-account')).toHaveJSProperty('readOnly', true);
		await expect(page.getByTestId('account-load-failed')).toBeVisible();
		// Ni le motif sous le champ ni rien d'autre ne parle d'identifiant.
		await expect(page.locator('body')).not.toContainText(/identifiant/i);
		// Refus : bouton désactivé, et Entrée dans un champ n'envoie rien.
		await expect(page.getByTestId('product-form-submit')).toBeDisabled();
		await page.locator('#form-name').press('Enter');
		await page.waitForTimeout(500);
		expect(envois).toEqual([]);

		// Réessayer : champ utilisable, saisie intacte, bouton actif.
		await page.unroute(COMPTES);
		await page.getByTestId('account-retry').click();
		await expect(page.locator('#form-revenue-account')).toHaveJSProperty('readOnly', false);
		await expect(page.locator('#form-price')).toHaveValue('100');
		await expect(page.getByTestId('product-form-submit')).toBeEnabled();
	});

	test('scénario 3, le défaut d’origine ne revient pas : « 3200 » tapé ne devient jamais un identifiant', async ({
		page,
	}) => {
		await login(page);
		await faireEchouerLesComptes(page);
		const envois: string[] = [];
		page.on('request', (req) => {
			if (req.method() === 'POST' && /\/api\/v1\/journal-entries$/.test(req.url())) envois.push(req.url());
		});
		// Signal commun au code corrigé et à celui d'avant (qui n'a pas les `data-testid` de la
		// story) : la réponse en échec de `/accounts`. Le test ne rougit donc que sur la frappe.
		const echecComptes = page.waitForResponse(
			(r) => /\/api\/v1\/accounts(\?|$)/.test(r.url()) && r.status() === 500
		);
		await page.goto('/journal-entries');
		await echecComptes;
		await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
		const champs = page.locator('input[aria-autocomplete="list"]');
		await expect(champs.first()).toBeVisible();

		await page.fill('#entry-description', `E2E 89-8 sans identifiant ${Date.now()}`);
		await champs.nth(0).pressSequentially('3200');
		await champs.nth(1).pressSequentially('3200');
		await page.locator('input[inputmode="decimal"]').nth(0).fill('100.00');
		await page.locator('input[inputmode="decimal"]').nth(3).fill('100.00');
		await expect(champs.nth(0)).toHaveValue('');
		await expect(champs.nth(1)).toHaveValue('');
		await expect(page.getByTestId('journal-entry-submit')).toBeDisabled();
		await page.waitForTimeout(300);
		expect(envois).toEqual([]);
	});
});
