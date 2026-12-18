import { expect, test, type Page, type Route } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createInvoiceWithLinesViaApi,
} from './helpers/api-fixtures';

/**
 * Story 105-1 (#2107) : dans la liste des factures, la fenêtre « Supprimer » rouverte après un
 * refus n'affiche plus l'ancien message.
 *
 * Le refus est SIMULÉ par `page.route` sur le DELETE de **la facture créée par la spec** (jamais
 * un brouillon étranger) ; les sélecteurs passent par `data-testid` (garde KF-043).
 * `KESH_E2E_CAPTURES_DIR` (+ `KESH_E2E_CAPTURES_TAG`) active les captures de la recette visuelle.
 */

const REFUS = 'Refus simulé avant la correction de la cause';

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

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

async function capture(page: Page, nom: string) {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	if (!dossier) return;
	await page.screenshot({ path: `${dossier}/${nom}.png` });
}

test.describe('Liste des factures : Supprimer rouvert sans ancien refus (105-1, #2107)', () => {
	test('refus, Annuler, réouverture sans message', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const nom = uniq('Rouvrir Liste SA');
		const contact = await createContactWithAddressViaApi(page, nom);
		const id = await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');

		const appels = { n: 0 };
		const url = new RegExp(`/api/v1/invoices/${id}$`);
		const handler = async (route: Route) => {
			if (route.request().method() !== 'DELETE') return route.fallback();
			appels.n += 1;
			await route.fulfill({
				status: 400,
				contentType: 'application/json',
				body: JSON.stringify({ error: { code: 'VALIDATION_ERROR', message: REFUS } }),
			});
		};
		await page.route(url, handler);

		await page.goto('/invoices');
		await page.locator('#invoice-search').fill(nom);
		const ligne = page.getByRole('row').filter({ hasText: nom });
		await expect(ligne).toHaveCount(1);

		await ligne.getByTestId('invoice-list-delete-open').click();
		await page.getByTestId('invoice-list-delete-confirm').click();
		await expect(page.getByTestId('invoice-list-delete-dialog-error')).toHaveText(REFUS);
		expect(appels.n).toBe(1);
		await capture(page, 'refus-affiche');

		await page.getByTestId('invoice-list-delete-cancel').click();
		await expect(page.getByTestId('invoice-list-delete-dialog')).toHaveCount(0);
		await page.unroute(url, handler);

		await ligne.getByTestId('invoice-list-delete-open').click();
		await expect(page.getByTestId('invoice-list-delete-dialog')).toBeVisible();
		await expect(page.getByTestId('invoice-list-delete-dialog')).toContainText(nom);
		await capture(page, 'reouverture-sans-message');
		await expect(page.getByTestId('invoice-list-delete-dialog-error')).toHaveCount(0);
	});
});
