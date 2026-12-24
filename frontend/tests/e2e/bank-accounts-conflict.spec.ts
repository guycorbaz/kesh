/**
 * Story 73-1a (#984) — le conflit de version d'un compte bancaire, de bout en bout : un autre
 * geste modifie le compte pendant que le formulaire de modification est ouvert, le premier
 * enregistrement est refusé (`409 OPTIMISTIC_LOCK_CONFLICT`, réel, non simulé), l'écran relit le
 * compte et montre ce qui a changé, puis le second clic part à la version relue.
 *
 * Le détail des cas (réponse perdue, relecture impossible, archivage, 404) est en Vitest
 * (`bank-accounts-conflict-page.test.ts`).
 *
 * Story 108-5 (#1820) — l'archivage d'un compte qu'un autre geste vient de clore : le refus
 * `409 BANK_ACCOUNT_CLOSED` est réel (non simulé), l'écran relit et referme le dialogue sur
 * l'avis. Captures (thème clair) si `KESH_CAPTURES_DIR` est posé, hors dépôt.
 */

import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { basculerParApi } from './helpers/bank-accounts-api';

// IBAN d'essai MOD-97 valide, propre à cette spec (isolement).
const IBAN = 'CH4431999123000889012';
const NOM = 'Conflit E2E';
// Story 108-5 (#1820) — un IBAN d'essai MOD-97 par parcours (le compte du premier est clos au terme).
const IBAN_CLOS_MASQUE = 'CH2900483526202000071';
const IBAN_CLOS_AFFICHE = 'CH0200483526202000072';
const CAPTURES = process.env.KESH_CAPTURES_DIR;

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
	for (const variante of [
		{ nom: 'comptes clos masqués', iban: IBAN_CLOS_MASQUE, affiches: false },
		{ nom: 'comptes clos affichés', iban: IBAN_CLOS_AFFICHE, affiches: true },
	]) {
		test(`archiver un compte clos entre-temps referme le dialogue sur l'avis (${variante.nom})`, async ({
			page,
		}) => {
			await loginAsAdmin(page);
			const ctx = await authedApiContext(page);
			let id: number;
			try {
				const res = await ctx.post('/api/v1/bank-accounts', {
					data: { bankName: `${NOM} clos ${variante.affiches ? 'affichés' : 'masqués'}`, iban: variante.iban, isPrimary: false },
				});
				expect(res.ok(), `création du compte : ${res.status()}`).toBeTruthy();
				id = ((await res.json()) as { id: number }).id;
			} finally {
				await disposeContextSafe(ctx);
			}

			await page.goto('/bank-accounts');
			if (variante.affiches) await page.click('[data-testid="toggle-closed"]');
			await page.click(`[data-testid="archive-button-${id}"]`);
			// Sonde positive : le dialogue est bien ouvert avant la clôture par l'autre geste.
			await expect(page.locator('[data-testid="archive-confirm"]')).toBeVisible();
			if (CAPTURES) await page.screenshot({ path: `${CAPTURES}/1-dialogue-archivage-${variante.affiches ? 'affiches' : 'masques'}.png`, fullPage: true });

			await basculerParApi(page, id, 'close');

			await page.click('[data-testid="archive-confirm-button"]');
			await expect(page.locator('[data-testid="archive-confirm"]')).toHaveCount(0);
			await expect(page.locator('[data-testid="bank-accounts-stale-notice"]')).toBeVisible();
			if (variante.affiches) {
				await expect(page.locator(`[data-testid="closed-badge-${id}"]`)).toBeVisible();
			}
			if (CAPTURES) await page.screenshot({ path: `${CAPTURES}/${variante.affiches ? '3-clos-affiches' : '2-clos-masques'}-avis.png`, fullPage: true });
		});
	}
});
