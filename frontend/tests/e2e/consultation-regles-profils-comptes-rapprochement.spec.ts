import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { ensurePrimaryBankAccountViaApi, createUser, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Tests E2E — Story 108-3 (#2111 à #2114) : un rôle ne voit pas ce qu'il ne peut pas faire. Au rôle
 * Consultation, les règles d'affectation, les profils bancaires et les comptes bancaires n'offrent aucun
 * geste d'écriture ; l'adresse de création d'un profil renvoie à la liste. La page *Réconciliation* ouvre
 * sur le refus du serveur (la preuve de #2114 est le test de composant). Captures : `KESH_CAPTURES_DIR`.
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

test.describe('Règles, profils, comptes bancaires, rapprochement selon le rôle (108-3)', () => {
	test('Comptable : tous les gestes ; Consultation : aucun geste refusé', async ({ page }) => {
		const consultation = await createUser(page, 'Consultation');
		const comptable = await createUser(page, 'Comptable');
		await login(page);
		await ensurePrimaryBankAccountViaApi(page);
		const ctx = await authedApiContext(page);
		let ruleId: number;
		let accountId: number;
		try {
			const comptes = await (await ctx.get('/api/v1/accounts')).json();
			const charge = (comptes as Array<{ id: number; accountType: string; postable: boolean }>).find(
				(a) => a.accountType === 'Expense' && a.postable,
			);
			expect(charge, 'un compte de charge imputable').toBeTruthy();
			const rule = await ctx.post('/api/v1/reconciliation/rules', {
				data: {
					label: `Règle 108-3 ${Date.now()}`,
					matchType: 'counterparty_contains',
					matchValue: `R1083${Date.now()}`,
					counterpartyAccountId: charge!.id,
				},
			});
			expect(rule.status(), await rule.text()).toBe(201);
			ruleId = ((await rule.json()) as { id: number }).id;
			const profile = await ctx.post('/api/v1/bank-profiles', {
				data: {
					bankName: `Banque 108-3 ${Date.now()}`,
					filenamePattern: '^csv_108_3\\.csv$',
					columnMapping: { date: 0, amount: 1, reference: 2, details: 3 },
					dateFormat: '%Y-%m-%d',
					decimalSeparator: '.',
					fieldSeparator: ';',
					encoding: null,
					headerRowCount: 1,
					debitSign: 'positive',
				},
			});
			expect(profile.status(), await profile.text()).toBe(201);
			const comptesBancaires = (await (await ctx.get('/api/v1/bank-accounts')).json()) as Array<{ id: number }>;
			accountId = comptesBancaires[0].id;
		} finally {
			await disposeContextSafe(ctx);
		}

		// Comptable : tous les gestes.
		await clearAuthStorage(page);
		await login(page, comptable, USER_PASSWORD);
		await page.goto('/reconciliation/rules');
		await expect(page.getByTestId(`rule-row-${ruleId}`)).toBeVisible();
		await expect(page.getByTestId('rules-create-button')).toBeVisible();
		await expect(page.getByTestId(`edit-button-${ruleId}`)).toBeVisible();
		await capture(page, '1-regles-comptable');
		await page.goto('/bank-import/profiles');
		await expect(page.getByTestId('bank-import-profile-list-row').first()).toBeVisible();
		await expect(page.getByTestId('bank-import-profile-new-link')).toBeVisible();
		await expect(page.getByTestId('bank-import-profile-delete-button').first()).toBeVisible();
		await capture(page, '3-profils-comptable');
		await page.goto('/bank-accounts');
		await expect(page.getByTestId(`bank-account-row-${accountId}`)).toBeVisible();
		await expect(page.getByTestId('create-bank-account-button')).toBeVisible();
		await capture(page, '6-comptes-comptable');

		// Consultation : lignes lisibles, aucun geste.
		await clearAuthStorage(page);
		await login(page, consultation, USER_PASSWORD);
		await page.goto('/reconciliation/rules');
		await expect(page.getByTestId(`rule-row-${ruleId}`)).toBeVisible();
		await expect(page.getByTestId('rules-create-button')).toHaveCount(0);
		await expect(page.getByTestId(`edit-button-${ruleId}`)).toHaveCount(0);
		await expect(page.getByTestId(`toggle-active-button-${ruleId}`)).toHaveCount(0);
		await expect(page.getByTestId(`delete-button-${ruleId}`)).toHaveCount(0);
		await capture(page, '2-regles-consultation');

		await page.goto('/bank-import/profiles');
		await expect(page.getByTestId('bank-import-profile-list-row').first()).toBeVisible();
		await expect(page.getByTestId('bank-import-profile-edit-link').first()).toBeVisible();
		await expect(page.getByTestId('bank-import-profile-new-link')).toHaveCount(0);
		await expect(page.getByTestId('bank-import-profile-delete-button')).toHaveCount(0);
		await capture(page, '4-profils-consultation');

		await page.goto('/bank-import/profiles/new');
		await expect(page).toHaveURL(/\/bank-import\/profiles$/);
		await expect(page.getByTestId('bank-import-profile-list-row').first()).toBeVisible();
		// Une capture n'a pas de barre d'adresse : le chemin atteint s'écrit sur la page à chaque passage (pour la capture ; sans effet sur les assertions).
		await page.evaluate(() => {
			const bandeau = document.createElement('div');
			bandeau.textContent = `Adresse ouverte : /bank-import/profiles/new — chemin atteint : ${location.pathname}`;
			bandeau.style.cssText = 'position:fixed;bottom:0;left:0;right:0;background:#fef3c7;padding:8px;font:14px monospace;z-index:9999';
			document.body.appendChild(bandeau);
		});
		await capture(page, '5-profils-new-consultation');

		await page.goto('/bank-accounts');
		await expect(page.getByTestId(`bank-account-row-${accountId}`)).toBeVisible();
		await expect(page.getByTestId('toggle-archived')).toBeVisible();
		await expect(page.getByTestId('toggle-closed')).toBeVisible();
		await expect(page.getByTestId('create-bank-account-button')).toHaveCount(0);
		for (const t of ['edit-button', 'link-button', 'archive-button', 'close', 'opening-balance-button', 'reopen']) {
			await expect(page.getByTestId(`${t}-${accountId}`), t).toHaveCount(0);
		}
		await capture(page, '7-comptes-consultation');

		// Réconciliation : le serveur refuse la lecture (Q1) ; aucun geste n'apparaît.
		await page.goto('/reconciliation');
		// Le premier compte est choisi d'office.
		await expect(page.getByTestId('bank-account-select')).toBeVisible();
		await expect(page.getByTestId('reconciliation-error')).toBeVisible();
		await expect(page.getByTestId('reconciliation-accept-btn')).toHaveCount(0);
		await expect(page.getByTestId('reconciliation-reject-btn')).toHaveCount(0);
		await capture(page, '8-reconciliation-consultation');
	});
});
