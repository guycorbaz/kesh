/**
 * Story 73-1a (#984) — le conflit de version d'un compte bancaire, de bout en bout : un autre
 * geste modifie le compte pendant que le formulaire de modification est ouvert, le premier
 * enregistrement est refusé (`409 OPTIMISTIC_LOCK_CONFLICT`, réel, non simulé), l'écran relit le
 * compte et montre ce qui a changé, puis le second clic part à la version relue.
 *
 * Un seul parcours : le détail des cas (réponse perdue, relecture impossible, archivage, 404)
 * est en Vitest (`bank-accounts-conflict-page.test.ts`).
 */

import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

// IBAN d'essai MOD-97 valide, propre à cette spec (isolement).
const IBAN = 'CH4431999123000889012';
const NOM = 'Conflit E2E';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function loginAsAdmin(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test.describe('Comptes bancaires — conflit de version (Story 73-1a)', () => {
	test('un enregistrement refusé relit le compte, montre la valeur, et le second clic aboutit', async ({
		page,
	}) => {
		await loginAsAdmin(page);
		const ctx = await authedApiContext(page);
		let id: number;
		try {
			const res = await ctx.post('/api/v1/bank-accounts', {
				data: { bankName: NOM, iban: IBAN, isPrimary: true },
			});
			expect(res.ok(), `création du compte : ${res.status()}`).toBeTruthy();
			const created = (await res.json()) as { id: number; version: number };
			id = created.id;

			await page.goto('/bank-accounts');
			await page.click(`[data-testid="edit-button-${id}"]`);
			await expect(page.locator('[data-testid="edit-bank-account-form"]')).toBeVisible();
			await page.locator('[data-testid="edit-bank-name"]').fill(`${NOM} renommé`);

			// Un autre geste modifie la description entre-temps : la version monte.
			const put = await ctx.put(`/api/v1/bank-accounts/${id}`, {
				data: {
					bankName: NOM,
					description: 'Épargne',
					iban: IBAN,
					qrIban: null,
					isPrimary: true,
					journalAccountId: null,
					version: created.version,
				},
			});
			expect(put.ok(), `modification concurrente : ${put.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}

		await page.click('[data-testid="edit-form-submit"]');
		const ligne = page.locator('[data-testid="edit-conflict-merged-description"]');
		await expect(ligne).toBeVisible();
		await expect(ligne).toContainText('Épargne');
		await expect(page.locator('[data-testid="edit-conflict-notice"]')).toBeVisible();
		await expect(page.locator('[data-testid="edit-description"]')).toHaveValue('Épargne');
		await expect(page.locator('[data-testid="edit-bank-name"]')).toHaveValue(`${NOM} renommé`);

		await page.click('[data-testid="edit-form-submit"]');
		await expect(page.locator('[data-testid="edit-bank-account-form"]')).toHaveCount(0);
		await expect(page.locator(`[data-testid="bank-account-name-${id}"]`)).toContainText('renommé');
	});
});
