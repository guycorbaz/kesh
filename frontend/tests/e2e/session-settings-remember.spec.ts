import { expect, test } from '@playwright/test';
import type { Browser, Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

/**
 * Story 2067a (CR #2067) — les réglages « rester connecté » de l'Administrateur, à
 * l'écran Paramètres, section Session : l'interrupteur, la durée maximale D (1 à 30
 * jours), le refus hors bornes, le conflit de version. `afterAll` remet l'interrupteur
 * à activé et D à 30 (`workers: 1` : la suite suivante ne doit rien hériter).
 */

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Remet les réglages « rester connecté » à leur défaut (activé, 30 jours). */
async function restoreDefaults(browser: Browser): Promise<void> {
	const ctx = await browser.newContext();
	const page = await ctx.newPage();
	try {
		await login(page);
		const api = await authedApiContext(page);
		try {
			const cur = await (await api.get('/api/v1/admin/session-settings')).json();
			const res = await api.put('/api/v1/admin/session-settings', {
				data: {
					sessionIdleMinutes: cur.sessionIdleMinutes,
					version: cur.version,
					rememberDeviceEnabled: true,
					rememberDeviceDays: 30,
				},
			});
			expect(res.ok(), `PUT session-settings : ${res.status()}`).toBeTruthy();
		} finally {
			await disposeContextSafe(api);
		}
	} finally {
		await ctx.close();
	}
}

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	await restoreDefaults(browser);
});

test.afterAll(async ({ browser }) => {
	await restoreDefaults(browser);
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test.describe('Réglages « rester connecté » (2067a)', () => {
	test("l'interrupteur et la durée se lisent, se règlent et se refusent hors bornes", async ({
		page,
	}) => {
		await login(page);
		await page.goto('/settings');
		const interrupteur = page.getByTestId('settings-session-remember-enabled');
		const duree = page.getByTestId('settings-session-remember-days-input');
		await expect(interrupteur).toBeChecked();
		await expect(duree).toHaveValue('30');
		await expect(page.getByTestId('settings-session-remember-help')).toContainText(/De 1 à 30 jours/);

		// Hors bornes : refus à l'écran, rien d'enregistré.
		await duree.fill('31');
		await page.getByTestId('settings-session-save').click();
		await expect(page.getByTestId('settings-session-remember-days-error')).toBeVisible();

		// Dans les bornes : enregistré, et relu après rechargement.
		await duree.fill('7');
		const putDuree = page.waitForResponse(
			(r) => r.url().includes('/admin/session-settings') && r.request().method() === 'PUT',
		);
		await page.getByTestId('settings-session-save').click();
		expect((await putDuree).ok()).toBeTruthy();
		await expect(page.getByTestId('settings-session-remember-days-error')).toHaveCount(0);
		await page.reload();
		await expect(page.getByTestId('settings-session-remember-days-input')).toHaveValue('7');

		// Couper l'interrupteur.
		await page.getByTestId('settings-session-remember-enabled').uncheck();
		const putInterrupteur = page.waitForResponse(
			(r) => r.url().includes('/admin/session-settings') && r.request().method() === 'PUT',
		);
		await page.getByTestId('settings-session-save').click();
		expect((await putInterrupteur).ok()).toBeTruthy();
		await page.reload();
		await expect(page.getByTestId('settings-session-remember-enabled')).not.toBeChecked();
	});

	test('une version périmée rend le conflit de version', async ({ page, browser }) => {
		await login(page);
		await page.goto('/settings');
		await expect(page.getByTestId('settings-session-remember-enabled')).toBeVisible();
		// Un autre administrateur enregistre entre-temps.
		const api = await authedApiContext(page);
		try {
			const cur = await (await api.get('/api/v1/admin/session-settings')).json();
			const res = await api.put('/api/v1/admin/session-settings', {
				data: {
					sessionIdleMinutes: cur.sessionIdleMinutes,
					version: cur.version,
					rememberDeviceDays: 12,
				},
			});
			expect(res.ok()).toBeTruthy();
		} finally {
			await disposeContextSafe(api);
		}
		await page.getByTestId('settings-session-remember-enabled').click();
		await page.getByTestId('settings-session-save').click();
		await expect(page.getByTestId('settings-session-form-error')).toBeVisible();
		await expect(page.getByTestId('settings-session-remember-days-input')).toHaveValue('12');
		void browser;
	});
});
