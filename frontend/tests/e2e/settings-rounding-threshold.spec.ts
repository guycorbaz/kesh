/**
 * Story 101-9a (#2050, T9) — le seuil du compte d'arrondi, réglé à
 * Administration → Facturation.
 *
 * L'administrateur voit 0.05 (défaut de la colonne), saisit 1.01 (erreur sous le champ,
 * *Enregistrer* grisé), puis 0.50, enregistre, recharge la page et relit 0.50. Le test
 * remet le seuil à 0.05 à la fin : la base est partagée entre specs.
 *
 * Pré-requis : MariaDB up + KESH_TEST_MODE=true (cf. docs/testing.md).
 */

import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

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

async function saveSettings(page: Page): Promise<void> {
	const saved = page.waitForResponse(
		(r) => r.url().includes('/api/v1/company/invoice-settings') && r.request().method() === 'PUT',
	);
	await page.getByTestId('settings-invoicing-save').click();
	expect((await saved).status()).toBe(200);
}

test('l’administrateur règle le seuil du compte d’arrondi', async ({ page }) => {
	await login(page);
	const field = page.getByTestId('settings-rounding-threshold');
	try {
		await page.goto('/settings/invoicing');
		await expect(field).toHaveValue('0.05');

		await field.fill('1.01');
		await expect(page.getByTestId('settings-rounding-threshold-error')).toHaveText(
			'Le seuil va de 0 à 1.00.',
		);
		await expect(page.getByTestId('settings-invoicing-save')).toBeDisabled();

		await field.fill('0.50');
		await expect(page.getByTestId('settings-rounding-threshold-error')).toHaveCount(0);
		await saveSettings(page);

		await page.reload();
		await expect(field).toHaveValue('0.50');
	} finally {
		await page.goto('/settings/invoicing');
		await field.fill('0.05');
		const saved = page.waitForResponse(
			(r) => r.url().includes('/api/v1/company/invoice-settings') && r.request().method() === 'PUT',
		);
		await page.getByTestId('settings-invoicing-save').click();
		await saved;
	}
});
