import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Tests E2E — Story 111-4 (#2180) : la tuile « Comptes bancaires » de l'accueil ne propose pas de lier
 * un compte au plan comptable à qui ne peut pas le faire. Un compte sans compte du plan lié : le
 * Comptable y trouve le lien, le Consultation lit la mention sans lien. Captures : `KESH_CAPTURES_DIR`.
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
	await page
		.getByTestId('homepage-card-bank-accounts')
		.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/${nom}.png` });
}

test.describe('Tuile des comptes de l’accueil selon le rôle (111-4)', () => {
	test('compte non lié : lien pour le Comptable, texte neutre pour le Consultation', async ({ page }) => {
		const consultation = await createUser(page, 'Consultation');
		const comptable = await createUser(page, 'Comptable');
		await login(page);
		const ctx = await authedApiContext(page);
		let id: number;
		try {
			const res = await ctx.post('/api/v1/bank-accounts', {
				data: { bankName: `Banque 111-4 ${Date.now()}`, iban: 'CH9300762011623852957', qrIban: null, isPrimary: false },
			});
			expect(res.status(), await res.text()).toBe(201);
			id = ((await res.json()) as { id: number }).id;
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);

		await login(page, comptable, USER_PASSWORD);
		const p = page.getByTestId(`homepage-bank-balance-unavailable-${id}`);
		await expect(p).toBeVisible();
		await expect(p.getByRole('link')).toHaveCount(1);
		await capture(page, 'accueil-comptable');
		await clearAuthStorage(page);

		await login(page, consultation, USER_PASSWORD);
		const p2 = page.getByTestId(`homepage-bank-balance-unavailable-${id}`);
		await expect(p2).toBeVisible();
		await expect(p2.getByRole('link')).toHaveCount(0);
		await capture(page, 'accueil-consultation');
	});
});
