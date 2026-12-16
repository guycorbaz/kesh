import { expect, test, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createInvoiceWithLinesViaApi } from './helpers/api-fixtures';

/**
 * Tests E2E — valider une facture pose le rôle client (Story 72-6b, #2083).
 *
 * Un fournisseur seul reçoit une facture : à la validation, Kesh coche sa case
 * « Client », le dit par une seconde notification, et la case de sa fiche est
 * ensuite grisée et cochée. Un contact déjà client ne reçoit pas la seconde
 * notification. Contacts et montants inventés. Captures : `KESH_CAPTURES_DIR`.
 *
 * ⚠️ Nommé `*.spec.ts` : `playwright.config.ts` ignore le reste.
 */

const PHRASE = "Le contact de cette facture n'était pas client : Kesh a coché sa case « Client ».";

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

async function capture(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/72-6b-${nom}.png` });
}

async function contact(page: Page, nom: string, isClient: boolean): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const r = await ctx.post('/api/v1/contacts', {
			data: { contactType: 'Entreprise', name: nom, isClient, isSupplier: !isClient },
		});
		expect(r.ok()).toBeTruthy();
		return (await r.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function validerParLEcran(page: Page, invoiceId: number): Promise<void> {
	await page.goto(`/invoices/${invoiceId}`);
	await page.getByTestId('invoice-validate-button').click();
	await page.getByTestId('invoice-validate-confirm').click();
}

test.describe('Valider une facture pose le rôle client', () => {
	test('un fournisseur seul : seconde notification, puis case Client grisée', async ({ page }) => {
		await login(page);
		const nom = `Fournisseur Facture ${Date.now()}`;
		const id = await contact(page, nom, false);
		const facture = await createInvoiceWithLinesViaApi(page, id, 1, 'draft');

		await validerParLEcran(page, facture);
		await expect(page.getByText(PHRASE)).toBeVisible();
		await capture(page, 'deux-notifications');

		await page.goto(`/contacts?search=${encodeURIComponent(nom)}`);
		await page
			.locator('tr', { hasText: nom })
			.first()
			.getByRole('button', { name: /Modifier/ })
			.click();
		await expect(page.getByTestId('contact-form-is-client')).toBeChecked();
		await expect(page.getByTestId('contact-form-is-client')).toBeDisabled();
		await capture(page, 'case-client-grisee');
	});

	test('un contact déjà client : aucune seconde notification', async ({ page }) => {
		await login(page);
		const id = await contact(page, `Client Facture ${Date.now()}`, true);
		const facture = await createInvoiceWithLinesViaApi(page, id, 1, 'draft');

		await validerParLEcran(page, facture);
		await expect(page.getByText(/Facture validée/).first()).toBeVisible();
		await expect(page.getByText(PHRASE)).toHaveCount(0);
		await capture(page, 'une-notification');
	});
});
