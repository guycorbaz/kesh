import { test, expect } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Story 113-1 (#2072, AC6) — seul l'Administrateur mène l'assistant de configuration.
 *
 * Un Comptable qui se connecte avant la fin de la configuration voit l'écran neutre de
 * l'assistant (aucun bouton d'étape, la déconnexion seule) et, dans l'application, la
 * bannière « Configuration incomplète » sans le lien *Terminer la configuration*.
 *
 * Montage (fiche, T3), sans préréglage neuf : `fresh`, l'administrateur `changeme` mène
 * les étapes 0 à 5 par l'API (l'assistant reste à l'étape 6), crée le Comptable par
 * `POST /api/v1/users`, puis se déconnecte. À l'étape 6, `(app)/+layout.ts` ne renvoie
 * plus vers l'assistant : la spec y va par une adresse explicite. Sélecteurs par
 * `data-testid` seulement.
 */
test.describe('Assistant — réservé à l’administrateur (113-1)', () => {
	test('un Comptable voit l’écran neutre, puis la bannière sans lien', async ({ page }) => {
		await seedTestState('fresh');
		await page.goto('/login');
		await page.fill('#username', 'changeme');
		await page.fill('#password', 'changeme');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL(/\/onboarding/);

		const username = `comptable-113-1-${Date.now()}`;
		const ctx = await authedApiContext(page);
		try {
			const etapes: [string, Record<string, unknown> | undefined][] = [
				['/api/v1/onboarding/language', { language: 'FR' }],
				['/api/v1/onboarding/mode', { mode: 'guided' }],
				['/api/v1/onboarding/start-production', undefined],
				['/api/v1/onboarding/org-type', { orgType: 'Pme' }],
				['/api/v1/onboarding/accounting-language', { language: 'FR' }],
				[
					'/api/v1/onboarding/coordinates',
					{
						name: 'Exemple Attente SA',
						address: {
							street: 'Rue du Lac',
							building: '12',
							postalCode: '1003',
							city: 'Lausanne',
							country: 'CH',
						},
						ideNumber: null,
					},
				],
			];
			for (const [chemin, data] of etapes) {
				const res = await ctx.post(chemin, data ? { data } : {});
				expect(res.ok(), `montage ${chemin} : ${res.status()}`).toBeTruthy();
			}
			const res = await ctx.post('/api/v1/users', {
				data: { username, password: USER_PASSWORD, role: 'Comptable' },
			});
			expect(res.ok(), `création du Comptable : ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(ctx);
		}
		await clearAuthStorage(page);

		await page.goto('/login');
		await page.fill('#username', username);
		await page.fill('#password', USER_PASSWORD);
		await page.click('button[type="submit"]');
		await expect(page).not.toHaveURL(/\/login/);

		// L'assistant : l'écran neutre, aucun bouton d'étape, la déconnexion.
		await page.goto('/onboarding');
		await expect(page.getByTestId('onboarding-screen-admin-only')).toBeVisible();
		await expect(page.getByTestId('onboarding-admin-only-logout')).toBeVisible();
		await expect(page.locator('[data-testid^="onboarding-screen-"]')).toHaveCount(1);
		await expect(page.getByTestId('onboarding-skip-bank')).toHaveCount(0);
		await expect(page.getByTestId('onboarding-restore-link')).toHaveCount(0);

		// L'application : la bannière, sans lien vers l'assistant.
		await page.goto('/');
		const banniere = page.getByTestId('incomplete-config-banner');
		await expect(banniere).toBeVisible();
		await expect(banniere.locator('a')).toHaveCount(0);
	});
});
