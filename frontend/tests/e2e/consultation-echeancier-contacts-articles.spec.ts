import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
	createAndValidateInvoiceViaApi,
	createUser,
	USER_PASSWORD,
} from './helpers/api-fixtures';

/**
 * Tests E2E — Story 108-2 (#2108, #2109, #2110) : un rôle ne voit pas ce qu'il ne peut pas faire.
 * Au rôle Consultation, l'échéancier, les contacts et les articles n'offrent ni *Régler*, ni lien
 * vers les rappels, ni *Nouveau*, *Modifier*, *Archiver* ; une liste vide ne promet pas de bouton.
 * Sélecteurs : `data-testid` seulement. Captures (recette visuelle) : `KESH_CAPTURES_DIR`.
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

async function createProductViaApi(page: Page, name: string): Promise<void> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/products', {
			data: { name, unitPrice: '150.00', vatRate: '8.10' },
		});
		expect(res.ok(), `création de l'article : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('Échéancier, contacts et articles selon le rôle (108-2)', () => {
	test('Comptable : tous les gestes ; Consultation : aucun geste refusé', async ({ page }) => {
		const consultation = await createUser(page, 'Consultation');
		const comptable = await createUser(page, 'Comptable');
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const suffixe = Date.now();
		const nomContact = `Client 108-2 ${suffixe}`;
		const nomArticle = `Article 108-2 ${suffixe}`;
		const contactId = await createContactWithAddressViaApi(page, nomContact);
		const factureId = await createAndValidateInvoiceViaApi(page, contactId);
		await createProductViaApi(page, nomArticle);
		// Sans chiffre : la recherche des contacts compare aussi des numéros, et le suffixe y trouverait le contact.
		const rien = 'zqxwvbn';

		// Comptable : tous les gestes, et le clic sur Régler ouvre le panneau.
		await clearAuthStorage(page);
		await login(page, comptable, USER_PASSWORD);
		await page.goto('/invoices/due-dates');
		await expect(page.getByTestId('due-dates-date').first()).toBeVisible();
		await expect(page.getByTestId(`due-dates-settle-${factureId}`)).toBeVisible();
		await expect(page.getByTestId('due-dates-link-reminders')).toBeVisible();
		await expect(page.getByTestId('due-dates-export-csv')).toBeVisible();
		await capture(page, '1-echeancier-comptable');
		await page.getByTestId(`due-dates-settle-${factureId}`).click();
		await expect(page.getByTestId('settle-panel')).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(page.getByTestId('settle-panel')).toHaveCount(0);

		await page.goto(`/contacts?search=${encodeURIComponent(nomContact)}`);
		await expect(page.getByText(nomContact).first()).toBeVisible();
		await expect(page.getByTestId('contact-new')).toBeVisible();
		await expect(page.getByTestId('contact-edit').first()).toBeVisible();
		await expect(page.getByTestId('contact-archive').first()).toBeVisible();
		await capture(page, '3-contacts-comptable');

		await page.goto(`/products?search=${encodeURIComponent(nomArticle)}`);
		await expect(page.getByText(nomArticle).first()).toBeVisible();
		await expect(page.getByTestId('product-list-new')).toBeVisible();
		await expect(page.getByTestId('product-list-edit').first()).toBeVisible();
		await expect(page.getByTestId('product-list-archive').first()).toBeVisible();
		await capture(page, '5-articles-comptable');

		await page.goto(`/contacts?search=${rien}`);
		await expect(page.getByTestId('contact-empty-row')).toBeVisible();
		await expect(page.getByTestId('contact-new')).toBeVisible();
		await capture(page, '8-contacts-vide-comptable');
		await page.goto(`/products?search=${rien}`);
		await expect(page.getByTestId('product-empty-row')).toBeVisible();
		await expect(page.getByTestId('product-list-new')).toBeVisible();
		await capture(page, '8-articles-vide-comptable');

		// Consultation : mêmes pages, après rendu de la liste, aucun de ces contrôles.
		await clearAuthStorage(page);
		await login(page, consultation, USER_PASSWORD);
		await page.goto('/invoices/due-dates');
		await expect(page.getByTestId('due-dates-date').first()).toBeVisible();
		await expect(page.getByTestId(`due-dates-settle-${factureId}`)).toHaveCount(0);
		await expect(page.getByTestId('due-dates-link-reminders')).toHaveCount(0);
		await expect(page.getByTestId('due-dates-export-csv')).toHaveCount(0);
		await expect(page.getByTestId('due-dates-link-aged')).toBeVisible();
		await capture(page, '2-echeancier-consultation');

		await page.goto(`/contacts?search=${encodeURIComponent(nomContact)}`);
		await expect(page.getByText(nomContact).first()).toBeVisible();
		await expect(page.getByTestId('contact-new')).toHaveCount(0);
		await expect(page.getByTestId('contact-edit')).toHaveCount(0);
		await expect(page.getByTestId('contact-archive')).toHaveCount(0);
		await capture(page, '4-contacts-consultation');

		await page.goto(`/products?search=${encodeURIComponent(nomArticle)}`);
		await expect(page.getByText(nomArticle).first()).toBeVisible();
		await expect(page.getByTestId('product-list-new')).toHaveCount(0);
		await expect(page.getByTestId('product-list-edit')).toHaveCount(0);
		await expect(page.getByTestId('product-list-archive')).toHaveCount(0);
		await capture(page, '6-articles-consultation');

		await page.goto(`/contacts?search=${rien}`);
		await expect(page.getByTestId('contact-empty-row')).toBeVisible();
		await expect(page.getByTestId('contact-new')).toHaveCount(0);
		await capture(page, '7-contacts-vide-consultation');
		await page.goto(`/products?search=${rien}`);
		await expect(page.getByTestId('product-empty-row')).toBeVisible();
		await expect(page.getByTestId('product-list-new')).toHaveCount(0);
		await capture(page, '7-articles-vide-consultation');
	});
});
