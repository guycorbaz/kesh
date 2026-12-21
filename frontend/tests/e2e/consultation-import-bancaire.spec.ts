import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { createUser, USER_PASSWORD, todayInZurich, wiredBankAccountViaApi } from './helpers/api-fixtures';

/** IBAN suisse synthétique valide, celui des autres specs bancaires. */
const IBAN = 'CH4431999123000889012';

/**
 * Tests E2E — Story 111-5 (#2182) : au rôle Consultation, la page d'import bancaire ne montre pas la
 * zone de dépôt d'un relevé (geste d'écriture) ; elle garde le titre et la liste des imports précédents.
 * Captures : `KESH_CAPTURES_DIR`.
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

test.describe('Import bancaire : zone de dépôt selon le rôle (111-5)', () => {
	test('Comptable : zone de dépôt ; Consultation : liste seule', async ({ page }) => {
		await login(page);
		const consultation = await createUser(page, 'Consultation');
		const comptable = await createUser(page, 'Comptable');

		await clearAuthStorage(page);
		await login(page, comptable, USER_PASSWORD);
		await page.goto('/bank-import');
		await expect(page.getByTestId('bank-import-drop-zone')).toBeVisible();
		await expect(page.getByTestId('bank-import-manual-link')).toBeVisible();
		await capture(page, 'comptable-import-bancaire-vide');

		// Le Comptable saisit un relevé d'une ligne : la liste n'est plus vide.
		const today = todayInZurich();
		const bankAccountId = await wiredBankAccountViaApi(page, IBAN);
		await page.getByTestId('bank-import-manual-link').click();
		await expect(page).toHaveURL(/\/bank-import\/manual$/);
		await page.getByTestId('bank-import-manual-account').selectOption(bankAccountId.toString());
		await page.getByTestId('bank-import-manual-period-from').fill(today);
		await page.getByTestId('bank-import-manual-period-to').fill(today);
		await page.getByTestId('bank-import-manual-opening-balance').fill('0');
		await page.getByTestId('bank-import-manual-closing-balance').fill('10');
		const ligne = page.getByTestId('bank-import-manual-line').first();
		await ligne.getByTestId('bank-import-manual-line-booking-date').fill(today);
		await ligne.getByTestId('bank-import-manual-line-details').fill('Virement 111-5');
		await ligne.getByTestId('bank-import-manual-line-credit').fill('10');
		await page.getByTestId('bank-import-manual-verify').click();
		await expect(page.getByTestId('bank-import-manual-preview-ok')).toBeVisible();
		await page.getByTestId('bank-import-manual-save').click();
		await expect(page).toHaveURL(/\/bank-import$/);
		await expect(page.getByTestId('bank-import-list-row')).toHaveCount(1);
		await capture(page, 'comptable-import-bancaire');

		await clearAuthStorage(page);
		await login(page, consultation, USER_PASSWORD);
		await page.goto('/bank-import');
		await expect(page.getByTestId('bank-import-page-title')).toBeVisible();
		// Le Consultation lit la liste : la ligne saisie par le Comptable y paraît, avec son lien de détail.
		await expect(page.getByTestId('bank-import-list')).toBeVisible();
		await expect(page.getByTestId('bank-import-list-row')).toHaveCount(1);
		await expect(page.getByTestId('bank-import-list-link')).toHaveCount(1);
		await expect(page.getByTestId('bank-import-list-loading')).toHaveCount(0);
		await expect(page.getByTestId('bank-import-drop-zone')).toHaveCount(0);
		await expect(page.getByTestId('bank-import-upload')).toHaveCount(0);
		await expect(page.getByTestId('bank-import-manual-link')).toHaveCount(0);
		await capture(page, 'consultation-import-bancaire');
	});
});
