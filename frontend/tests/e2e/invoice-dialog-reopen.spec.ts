import { expect, test, type Page, type Route } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createAndValidateInvoiceViaApi,
	createInvoiceWithLinesViaApi,
} from './helpers/api-fixtures';

/**
 * Tests E2E — Story 101-4 (#1990) : les quatre dialogues de la fiche d'une facture client
 * (Valider, Supprimer, Dévalider, Refiger le document) n'affichent plus l'ancien refus à la
 * réouverture.
 *
 * Le refus est SIMULÉ par `page.route` (aucune donnée de la base n'est altérée) ; les
 * sélecteurs passent tous par `data-testid` (garde KF-043 : aucun libellé traduit).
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
	const tag = process.env.KESH_E2E_CAPTURES_TAG ?? 'capture';
	await page.screenshot({ path: `${dossier}/${nom}-${tag}.png` });
}

/** Refus 4xx simulé pour une méthode et une URL exactes ; le reste passe. Compte les appels. */
async function refuser(page: Page, methode: string, url: RegExp, code = 'VALIDATION_ERROR') {
	const appels = { n: 0 };
	const handler = async (route: Route) => {
		if (route.request().method() !== methode) return route.fallback();
		appels.n += 1;
		await route.fulfill({
			status: 400,
			contentType: 'application/json',
			body: JSON.stringify({ error: { code, message: REFUS } }),
		});
	};
	await page.route(url, handler);
	return { appels, retirer: () => page.unroute(url, handler) };
}

test.describe('Dialogues de la fiche facture — réouverture sans ancien refus (101-4, #1990)', () => {
	test('Supprimer : refus, Annuler, réouverture sans message', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Rouvrir Supprimer SA'));
		const id = await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
		const refus = await refuser(page, 'DELETE', new RegExp(`/api/v1/invoices/${id}$`));
		await page.goto(`/invoices/${id}`);

		await page.getByTestId('invoice-delete-button').click();
		await page.getByTestId('invoice-delete-confirm').click();
		await expect(page.getByTestId('invoice-delete-error')).toHaveText(REFUS);
		expect(refus.appels.n).toBe(1);
		await capture(page, 'supprimer-1-refus');

		await page.getByTestId('invoice-delete-cancel').click();
		await expect(page.getByTestId('invoice-delete-confirm')).toHaveCount(0);
		await refus.retirer();
		await page.getByTestId('invoice-delete-button').click();
		await expect(page.getByTestId('invoice-delete-confirm')).toBeVisible();
		await capture(page, 'supprimer-2-rouvert');
		await expect(page.getByTestId('invoice-delete-error')).toHaveCount(0);
	});

	test('Dévalider : refus, Annuler, réouverture sans message', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Rouvrir Dévalider SA'));
		const id = await createAndValidateInvoiceViaApi(page, contact);
		const refus = await refuser(page, 'POST', new RegExp(`/api/v1/invoices/${id}/unvalidate$`));
		await page.goto(`/invoices/${id}`);

		await page.getByTestId('invoice-unvalidate-button').click();
		await page.getByTestId('invoice-unvalidate-confirm').click();
		await expect(page.getByTestId('invoice-unvalidate-error')).toHaveText(REFUS);
		expect(refus.appels.n).toBe(1);
		await capture(page, 'devalider-1-refus');

		await page.getByTestId('invoice-unvalidate-cancel').click();
		await expect(page.getByTestId('invoice-unvalidate-confirm')).toHaveCount(0);
		await refus.retirer();
		await page.getByTestId('invoice-unvalidate-button').click();
		await expect(page.getByTestId('invoice-unvalidate-confirm')).toBeVisible();
		await capture(page, 'devalider-2-rouvert');
		await expect(page.getByTestId('invoice-unvalidate-error')).toHaveCount(0);
	});

	test('Refiger le document : refus, Annuler, réouverture sans message', async ({ page }) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Rouvrir Refiger SA'));
		const id = await createAndValidateInvoiceViaApi(page, contact);
		// 410 sur le GET exact du PDF (jamais un glob qui couvrirait `/pdf/refreeze`).
		await page.route(new RegExp(`/api/v1/invoices/${id}/pdf$`), (route) =>
			route.fulfill({
				status: 410,
				contentType: 'application/json',
				body: JSON.stringify({
					error: { code: 'INVOICE_PDF_GONE', message: 'Le fichier du PDF est introuvable.' },
				}),
			}),
		);
		const refus = await refuser(
			page,
			'POST',
			new RegExp(`/api/v1/invoices/${id}/pdf/refreeze$`),
		);
		await page.goto(`/invoices/${id}`);

		// `pdfGone` ne passe à vrai que sur le clic du téléchargement refusé.
		await page.getByTestId('invoice-download-pdf').click();
		await page.getByTestId('invoice-pdf-refreeze-button').click();
		await page.getByTestId('invoice-pdf-refreeze-confirm').click();
		await expect(page.getByTestId('invoice-pdf-refreeze-error')).toHaveText(REFUS);
		expect(refus.appels.n).toBe(1);
		await capture(page, 'refiger-1-refus');

		await page.getByTestId('invoice-pdf-refreeze-cancel').click();
		await expect(page.getByTestId('invoice-pdf-refreeze-confirm')).toHaveCount(0);
		await refus.retirer();
		await page.getByTestId('invoice-pdf-refreeze-button').click();
		await expect(page.getByTestId('invoice-pdf-refreeze-confirm')).toBeVisible();
		await capture(page, 'refiger-2-rouvert');
		await expect(page.getByTestId('invoice-pdf-refreeze-error')).toHaveCount(0);
	});

	test('Valider : refus qui ferme le dialogue (ACCOUNT_NOT_POSTABLE), réouverture sans message', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Rouvrir Valider SA'));
		const id = await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
		const refus = await refuser(
			page,
			'POST',
			new RegExp(`/api/v1/invoices/${id}/validate$`),
			'ACCOUNT_NOT_POSTABLE',
		);
		await page.goto(`/invoices/${id}`);

		await page.getByTestId('invoice-validate-button').click();
		await page.getByTestId('invoice-validate-confirm').click();
		// Ce refus ferme le dialogue : ni message à lire dedans, ni Annuler à cliquer.
		await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);
		expect(refus.appels.n).toBe(1);
		await capture(page, 'valider-1-refus-ferme');

		await refus.retirer();
		await page.getByTestId('invoice-validate-button').click();
		await expect(page.getByTestId('invoice-validate-dialog')).toBeVisible();
		await capture(page, 'valider-2-rouvert');
		await expect(page.getByTestId('invoice-validate-error')).toHaveCount(0);
	});

	test('Valider : refus qui laisse le dialogue ouvert, Annuler, réouverture sans message', async ({
		page,
	}) => {
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contact = await createContactWithAddressViaApi(page, uniq('Rouvrir Valider ouvert SA'));
		const id = await createInvoiceWithLinesViaApi(page, contact, 1, 'draft');
		// Un code hors de la liste de fermeture : le refus reste affiché dans le dialogue.
		const refus = await refuser(page, 'POST', new RegExp(`/api/v1/invoices/${id}/validate$`));
		await page.goto(`/invoices/${id}`);

		await page.getByTestId('invoice-validate-button').click();
		await page.getByTestId('invoice-validate-confirm').click();
		await expect(page.getByTestId('invoice-validate-error')).toHaveText(REFUS);
		expect(refus.appels.n).toBe(1);
		await capture(page, 'valider-3-refus-ouvert');

		await page.getByTestId('invoice-validate-cancel').click();
		await expect(page.getByTestId('invoice-validate-confirm')).toHaveCount(0);
		await refus.retirer();
		await page.getByTestId('invoice-validate-button').click();
		await expect(page.getByTestId('invoice-validate-confirm')).toBeVisible();
		await capture(page, 'valider-4-rouvert-apres-annuler');
		await expect(page.getByTestId('invoice-validate-error')).toHaveCount(0);
	});
});
