import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Tests E2E — Story 108-4 (#2115, #2116) : au rôle Consultation, l'adresse de saisie ou de modification
 * d'une facture fournisseur, des rappels, de la saisie bancaire manuelle et des documents à traiter renvoie
 * à la liste, sans message. Le Comptable reste sur la page. Captures : `KESH_CAPTURES_DIR` (un bandeau
 * pose le chemin atteint : une capture n'a pas de barre d'adresse ; la preuve reste `toHaveURL`).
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

async function capture(page: Page, nom: string, adresse: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.evaluate((a) => {
		const bandeau = document.createElement('div');
		bandeau.textContent = `Adresse ouverte : ${a} — chemin atteint : ${location.pathname}`;
		bandeau.style.cssText =
			'position:fixed;bottom:0;left:0;right:0;background:#fef3c7;padding:8px;font:14px monospace;z-index:9999';
		document.body.appendChild(bandeau);
	}, adresse);
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/${nom}.png`, fullPage: false });
}

test.describe('Cinq adresses renvoyées à la liste pour le Consultation (108-4)', () => {
	test('Comptable : reste sur les quatre pages de saisie et de traitement', async ({ page }) => {
		const comptable = await createUser(page, 'Comptable');
		await login(page, comptable, USER_PASSWORD);
		await page.goto('/supplier-invoices/new');
		await expect(page.getByTestId('supplier-invoice-form')).toBeVisible();
		await expect(page).toHaveURL(/\/supplier-invoices\/new$/);
		await capture(page, '6-saisie-facture-fournisseur-comptable', '/supplier-invoices/new');
		await page.goto('/invoices/reminders');
		await expect(page.getByTestId('reminders-link-due-dates')).toBeVisible();
		await expect(page).toHaveURL(/\/invoices\/reminders$/);
		await page.goto('/bank-import/manual');
		await expect(page.getByTestId('bank-import-manual-title')).toBeVisible();
		await expect(page).toHaveURL(/\/bank-import\/manual$/);
		await page.goto('/supplier-invoices/import');
		await expect(page.getByTestId('inbox-import-trigger')).toBeVisible();
		await expect(page).toHaveURL(/\/supplier-invoices\/import$/);
	});

	test('Consultation : chaque adresse aboutit à sa liste, sans message', async ({ page }) => {
		const lecteur = await createUser(page, 'Consultation');
		await login(page, lecteur, USER_PASSWORD);

		await page.goto('/supplier-invoices/new');
		await expect(page).toHaveURL('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-search')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-form')).toHaveCount(0);
		await capture(page, '1-saisie-facture-fournisseur-consultation', '/supplier-invoices/new');

		// AC1 « avec ?document= » : même cible, la requête est abandonnée.
		await page.goto('/supplier-invoices/new?document=1');
		await expect(page).toHaveURL('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-search')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-form')).toHaveCount(0);

		await page.goto('/supplier-invoices/1/edit');
		await expect(page).toHaveURL('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-search')).toBeVisible();
		await expect(page.getByTestId('supplier-invoice-form')).toHaveCount(0);
		await capture(page, '2-modification-facture-fournisseur-consultation', '/supplier-invoices/1/edit');

		await page.goto('/invoices/reminders');
		// L'échéancier ajoute lui-même son filtre par défaut (`?paymentStatus=unpaid`) : le chemin se compare, non la requête.
		await expect(page).toHaveURL(/\/invoices\/due-dates(\?|$)/);
		await expect(page.getByTestId('due-dates-link-aged')).toBeVisible();
		await expect(page.getByTestId('reminders-link-due-dates')).toHaveCount(0);
		await capture(page, '3-rappels-consultation', '/invoices/reminders');

		await page.goto('/bank-import/manual');
		await expect(page).toHaveURL('/bank-import');
		await expect(page.getByTestId('bank-import-page-title')).toBeVisible();
		await expect(page.getByTestId('bank-import-manual-title')).toHaveCount(0);
		await capture(page, '4-saisie-bancaire-consultation', '/bank-import/manual');

		await page.goto('/supplier-invoices/import');
		await expect(page).toHaveURL('/supplier-invoices');
		await expect(page.getByTestId('supplier-invoices-search')).toBeVisible();
		await expect(page.getByTestId('inbox-import-trigger')).toHaveCount(0);
		await capture(page, '5-documents-a-traiter-consultation', '/supplier-invoices/import');
	});
});
