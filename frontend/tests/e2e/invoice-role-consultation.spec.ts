import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createAndValidateInvoiceViaApi,
	createUser,
	todayInZurich,
	USER_PASSWORD,
} from './helpers/api-fixtures';

/**
 * Tests E2E — Story 101-2 (#1986) : un rôle ne voit pas ce qu'il ne peut pas faire. Au rôle
 * Consultation, les écrans des factures clients n'offrent ni *Nouvelle facture*, ni *Modifier*,
 * ni *Valider*, ni *Enregistrer un règlement* ; l'adresse d'une page de saisie renvoie à la liste.
 * Captures (recette visuelle) : `KESH_CAPTURES_DIR`, thème clair.
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});
test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page, user = 'admin', pwd = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', user);
	await page.fill('#password', pwd);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/${nom}.png`, fullPage: false });
}

async function createDraftViaApi(page: Page, contactId: number): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const today = todayInZurich();
		const res = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: today,
				dueDate: today,
				paymentTerms: '30 jours net',
				lines: [{ description: 'Brouillon 101-2', quantity: '1', unitPrice: '100.00', vatRate: '8.10' }],
			},
		});
		expect(res.ok(), `création du brouillon : ${res.status()}`).toBeTruthy();
		return (await res.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('Factures clients selon le rôle (101-2)', () => {
	test('Comptable : tous les gestes ; Consultation : aucun geste refusé, adresses renvoyées à la liste', async ({
		page,
	}) => {
		test.slow(); // trois connexions et six captures : près de 30 s sur un poste chargé
		const consultation = await createUser(page, 'Consultation');
		const comptable = await createUser(page, 'Comptable');
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(page, `Client 101-2 ${Date.now()}`);
		const draftId = await createDraftViaApi(page, contactId);
		const validatedId = await createAndValidateInvoiceViaApi(page, contactId);

		// Comptable : le bouton ouvre le formulaire ; la fiche d'un brouillon porte Valider et Modifier.
		await clearAuthStorage(page);
		await login(page, comptable, USER_PASSWORD);
		await page.goto('/invoices');
		await expect(page.getByTestId('invoice-open').first()).toBeVisible();
		await expect(page.getByTestId('invoice-create-button')).toBeVisible();
		await capture(page, '2-liste-comptable');
		await page.getByTestId('invoice-create-button').click();
		await expect(page).toHaveURL(/\/invoices\/new$/);
		await expect(page.locator('form')).toHaveCount(1);
		await page.goto(`/invoices/${draftId}`);
		await expect(page.getByTestId('invoice-detail-date')).toBeVisible();
		await expect(page.getByTestId('invoice-validate-button')).toBeVisible();
		await expect(page.getByTestId('invoice-edit-button')).toBeVisible();
		await page.goto(`/invoices/${validatedId}`);
		await expect(page.getByTestId('invoice-download-pdf')).toBeVisible();
		await expect(page.getByTestId('settle-open')).toBeVisible();
		await capture(page, '5-fiche-validee-comptable');

		// Consultation : liste sans bouton ni crayon (après rendu de la liste).
		await clearAuthStorage(page);
		await login(page, consultation, USER_PASSWORD);
		await page.goto('/invoices');
		await expect(page.getByTestId('invoice-open').first()).toBeVisible();
		await expect(page.getByTestId('invoice-create-button')).toHaveCount(0);
		await expect(page.locator('a[href$="/edit"]')).toHaveCount(0);
		await capture(page, '1-liste-consultation');

		await page.goto(`/invoices/${draftId}`);
		await expect(page.getByTestId('invoice-detail-date')).toBeVisible();
		await expect(page.getByTestId('invoice-validate-button')).toHaveCount(0);
		await expect(page.getByTestId('invoice-edit-button')).toHaveCount(0);
		await capture(page, '3-fiche-brouillon-consultation');

		await page.goto(`/invoices/${validatedId}`);
		await expect(page.getByTestId('invoice-download-pdf')).toBeVisible();
		await expect(page.getByTestId('settle-open')).toHaveCount(0);
		await capture(page, '4-fiche-validee-consultation');

		// Adresses de saisie : renvoi à la liste, sans formulaire.
		await page.goto('/invoices/new');
		await expect(page).toHaveURL(/\/invoices$/);
		await expect(page.locator('form')).toHaveCount(0);
		await capture(page, '6-renvoi-new-consultation');
		await page.goto(`/invoices/${draftId}/edit`);
		await expect(page).toHaveURL(/\/invoices$/);
		await expect(page.locator('form')).toHaveCount(0);
		await capture(page, '6-renvoi-edit-consultation');
	});
});
