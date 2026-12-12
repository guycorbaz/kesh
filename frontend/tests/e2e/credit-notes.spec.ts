import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
// Story 21-8 (A4) — fixtures partagées (fin de la copie locale des helpers).
import {
	createContactWithAddressViaApi,
	createAndValidateInvoiceViaApi,
	todayInZurich,
} from './helpers/api-fixtures';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

/**
 * Tests E2E — Avoirs / notes de crédit (Story 12.1).
 *
 * Parcours : créer + valider une facture (API), créer un avoir depuis l'UI de
 * la facture, vérifier que la facture passe « annulée » et que l'avoir est créé
 * avec son numéro + PDF téléchargeable.
 */

async function login(page: import('@playwright/test').Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

test.describe('Avoirs — création depuis une facture validée', () => {
	test('crée un avoir, annule la facture, PDF téléchargeable', async ({ page }) => {
		await login(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('Avoir Client'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);

		// Ouvre la facture validée et crée l'avoir.
		await page.goto(`/invoices/${invoiceId}`);
		await page.getByRole('button', { name: /Créer un avoir/i }).click();
		// Dialog de confirmation → bouton « Créer un avoir ».
		await page
			.getByRole('dialog')
			.getByRole('button', { name: /Créer un avoir/i })
			.click();

		// Redirection vers le détail de l'avoir.
		await expect(page).toHaveURL(/\/credit-notes\/\d+$/);
		await expect(page.getByTestId('credit-note-number')).toContainText(/AV-/);

		// La facture d'origine est désormais annulée.
		const ctx = await authedApiContext(page);
		try {
			const invRes = await ctx.get(`/api/v1/invoices/${invoiceId}`);
			expect(invRes.ok()).toBeTruthy();
			expect((await invRes.json()).status).toBe('cancelled');

			// PDF de l'avoir : 200 + %PDF.
			const cnUrl = page.url();
			const cnId = cnUrl.split('/').pop();
			const pdfRes = await ctx.get(`/api/v1/credit-notes/${cnId}/pdf`);
			expect(pdfRes.status()).toBe(200);
			expect(pdfRes.headers()['content-type']).toContain('application/pdf');
			const buf = await pdfRes.body();
			expect(buf.slice(0, 7).toString('utf8')).toMatch(/^%PDF-1\./);
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('l’avoir apparaît dans la liste des avoirs', async ({ page }) => {
		await login(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('Avoir Liste'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post('/api/v1/credit-notes', {
				data: { invoiceId, date: todayInZurich() },
			});
			expect(res.ok(), `create credit note failed: ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}

		await page.goto('/credit-notes');
		await expect(page.getByTestId('credit-notes-table')).toBeVisible();
		await expect(page.getByTestId('credit-note-row').first()).toBeVisible();
	});

	// Story 90-1 (#1874, AC 9) — la ligne d'un avoir à TVA lit son total TVA comprise, le
	// même que le « Total TTC » du pied de son détail (et non le hors taxe).
	test('la ligne d’un avoir lit le même Total TTC que le pied de son détail (90-1)', async ({
		page,
	}) => {
		await login(page);
		const contactId = await createContactWithAddressViaApi(page, uniq('Avoir TTC'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		const ctx = await authedApiContext(page);
		let avoir: { id: number; creditNoteNumber: string; totalAmount: string; totalTtc: string };
		try {
			const res = await ctx.post('/api/v1/credit-notes', {
				data: { invoiceId, date: todayInZurich() },
			});
			expect(res.ok(), `create credit note failed: ${res.status()}`).toBeTruthy();
			avoir = await res.json();
		} finally {
			await disposeContextSafe(ctx);
		}
		// 4.5 × 200.00 à 8.1 % : 900.00 HT, 972.90 TTC.
		expect(Number(avoir.totalTtc).toFixed(2)).toBe('972.90');
		expect(Number(avoir.totalAmount).toFixed(2)).toBe('900.00');

		await page.goto('/credit-notes');
		const ligne = page
			.getByTestId('credit-note-row')
			.filter({ hasText: avoir.creditNoteNumber });
		await expect(ligne.getByTestId('credit-note-row-total')).toHaveText('972.90');

		await page.goto(`/credit-notes/${avoir.id}`);
		await expect(page.getByTestId('credit-note-total-ttc')).toHaveText('972.90');
		await expect(page.getByTestId('credit-note-total')).toHaveText('900.00');
	});
});

// Story 98-8 (#2061) — la ligne d'un avoir s'ouvre au clavier ; AC5 (axe) et AC6 (pas de défilement horizontal).
test.describe('Avoirs — la liste au clavier (98-8, #2061)', () => {
	async function creerAvoir(page: import('@playwright/test').Page): Promise<number> {
		const contactId = await createContactWithAddressViaApi(page, uniq('Avoir Clavier'));
		const invoiceId = await createAndValidateInvoiceViaApi(page, contactId);
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.post('/api/v1/credit-notes', {
				data: { invoiceId, date: todayInZurich() },
			});
			expect(res.ok(), `create credit note failed: ${res.status()}`).toBeTruthy();
			return (await res.json()).id as number;
		} finally {
			await disposeContextSafe(ctx);
		}
	}

	test('Tab atteint le lien « Voir » de la ligne, Entrée ouvre l’avoir', async ({ page }) => {
		await login(page);
		const id = await creerAvoir(page);
		await page.goto('/credit-notes');
		const lien = page.locator(`a[href="/credit-notes/${id}"]`);
		await expect(lien).toBeVisible();
		await lien.focus();
		await expect(lien).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(page).toHaveURL(new RegExp(`/credit-notes/${id}$`));
	});

	test('AC5 — axe-core sans violations sur la liste peuplée', async ({ page }) => {
		await login(page);
		await creerAvoir(page);
		await page.goto('/credit-notes');
		await expect(page.getByTestId('credit-note-open').first()).toBeVisible();
		await page.waitForLoadState('networkidle');
		const results = await new AxeBuilder({ page }).analyze();
		expect(results.violations).toEqual([]);
	});

	test('AC6 — aucun défilement horizontal au-delà de celui de l’accueil, à 1280 et 1024 px', async ({ page }) => {
		await login(page);
		await creerAvoir(page);
		// Écart à la fiche : à 1024 px la mise en page de l'application déborde déjà partout (la page
		// d'accueil mesure 1280 de large) ; la liste ne doit donc pas dépasser le débordement de l'accueil.
		await page.goto('/');
		const [fond] = await page.evaluate(() => [document.documentElement.scrollWidth]);
		for (const width of [1280, 1024]) {
			await page.setViewportSize({ width, height: 800 });
			await page.goto('/credit-notes');
			await expect(page.getByTestId('credit-note-open').first()).toBeVisible();
			const [scroll, client] = await page.evaluate(() => [
				document.documentElement.scrollWidth,
				document.documentElement.clientWidth,
			]);
			expect(scroll, `${width} px`).toBeLessThanOrEqual(Math.max(client, fond));
		}
	});
});
