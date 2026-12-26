import { expect, test, type Page } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import {
	createContactWithAddressViaApi,
	ensurePrimaryBankAccountViaApi,
} from './helpers/api-fixtures';

/**
 * Tests E2E — Story tva1-2b (#395, AC-7) : les taux d'une facture sont ceux de sa DATE.
 *
 * ⚠️ La spec installe le jeu suisse par l'API d'abord (les taux de 2018 à 2023 : 7,7 %,
 * 2,5 %, 3,7 %), et cette installation est PERSISTANTE dans la base E2E partagée : elle est
 * idempotente (tva1-1a, AC-8 — elle n'ajoute que ce qui manque), mais une spec qui supposerait
 * une société sans jeu installé dépendrait de l'ordre d'exécution (registre, C-2-11).
 *
 * Scénario : une facture datée 2023 propose 7,70 et son brouillon s'enregistre ; la date passée
 * en 2026, la ligne garde 7,70 marquée « (non valide au … ) » et l'enregistrement est refusé avec
 * le message ; le taux changé pour 8,10, l'enregistrement et la validation sont acceptés.
 * Sélecteurs par `data-testid` ou identifiant de champ (garde `e2e-selecteurs-traduits`).
 */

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

async function installerJeuSuisse(page: Page) {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(res.ok(), `installation du jeu suisse : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function brouillon2023(page: Page, contactId: number): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: '2023-06-15',
				dueDate: '2023-07-15',
				paymentTerms: '30 jours net',
				lines: [{ description: 'Prestation 2023', quantity: '1', unitPrice: '100.00', vatRate: '7.70' }],
			},
		});
		expect(res.ok(), `brouillon de 2023 à 7,70 : ${res.status()} ${await res.text()}`).toBeTruthy();
		return (await res.json()).id as number;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.describe('Taux de TVA à la date de la facture (tva1-2b)', () => {
	test('2023 : 7,70 proposé ; passée en 2026 : marqué et refusé ; 8,10 : enregistré et validé', async ({
		page,
	}) => {
		await login(page);
		await installerJeuSuisse(page);
		await ensurePrimaryBankAccountViaApi(page);
		const contactId = await createContactWithAddressViaApi(page, `Client tva1-2b ${Date.now()}`);
		const id = await brouillon2023(page, contactId);

		// Facture datée 2023 : la liste est celle de 2023, 7,70 y est proposé et choisi.
		await page.goto(`/invoices/${id}/edit`);
		const taux = page.getByTestId('invoice-line-vat-rate').first();
		await expect(taux).toBeEnabled();
		await expect(taux).toHaveValue('7.70');
		// Story 85-4b (AC-18) : le taux s'écrit par `formatSwissRate` et le gabarit de la locale
		// (« 7,7 % » en fr-CH) ; l'attente « 7.70% » datait d'avant (corrigée par 85-9).
		await expect(taux.locator('option[value="7.70"]')).toHaveText('7,7 %');
		await expect(taux.locator('option[value="8.10"]')).toHaveCount(0);

		// Date passée en 2026 : la ligne garde 7,70, marquée à la date de la liste.
		await page.fill('#invoice-date', '2026-06-15');
		await page.fill('#invoice-due-date', '2026-07-15');
		await expect(taux.locator('option[value="8.10"]')).toHaveCount(1);
		await expect(taux).toHaveValue('7.70');
		await expect(taux.locator('option[value="7.70"]')).toContainText('15.06.2026');
		// Enregistrer : refusé à l'écran, le message nomme la ligne et la date.
		await page.getByTestId('create-invoice-button').click();
		await expect(page.getByTestId('invoice-form-error')).toContainText('Ligne 1');
		await expect(page.getByTestId('invoice-form-error')).toContainText('15.06.2026');
		await expect(page).toHaveURL(`/invoices/${id}/edit`);

		// Taux changé pour 8,10 : l'enregistrement part, puis la validation.
		await taux.selectOption('8.10');
		await expect(page.getByTestId('invoice-form-error')).toHaveCount(0);
		await page.getByTestId('create-invoice-button').click();
		await expect(page).toHaveURL(`/invoices/${id}`);
		await page.getByTestId('invoice-validate-button').click();
		await expect(page.getByTestId('invoice-validate-dialog')).toBeVisible();
		await page.getByTestId('invoice-validate-confirm').click();
		// Story 87-8 : la société n'est pas inscrite à la TVA, l'avis se confirme.
		await expect(page.getByTestId('invoice-validate-vat-status')).toContainText('CHF 8.10');
		await page.getByTestId('invoice-validate-confirm').click();
		await expect(page.getByTestId('invoice-validate-dialog')).toHaveCount(0);

		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.get(`/api/v1/invoices/${id}`);
			const facture = await res.json();
			expect(facture.status).toBe('validated');
			expect(facture.date).toBe('2026-06-15');
			expect(facture.lines[0].vatRate).toMatch(/^8\.10?0*$/);
		} finally {
			await disposeContextSafe(ctx);
		}
	});
});
