import { expect, test } from '@playwright/test';
import type { Browser, Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

/**
 * Story 2067b (CR #2073) — la case « Rester connecté sur cet appareil » de l'écran de
 * connexion.
 *
 * (1) absente quand l'Administrateur a coupé la fonction, présente et décochée sinon ;
 * (2) cochée, sous une durée d'inactivité N d'une minute, 75 s sans geste (horloge
 *     RÉELLE, celle du serveur comprise) : aucun avertissement, et une navigation
 *     complète réussit ;
 * (3) témoin, non cochée sous le même réglage : l'avertissement d'inactivité paraît.
 *
 * Les réglages vivent dans `_kesh_installation_settings`, que ni `seedTestState` ni la
 * sauvegarde ne rétablissent : `afterAll` remet N à sa valeur d'origine, l'interrupteur
 * à activé et D à 30, même après un échec (`workers: 1`, la suite suivante ne doit rien
 * hériter) ; `beforeAll` s'assure d'abord que l'interrupteur est activé.
 */

interface SessionSettings {
	sessionIdleMinutes: number;
	version: number;
	rememberDeviceEnabled: boolean;
	rememberDeviceDays: number;
}

let originalIdleMinutes = 60;

async function login(page: Page, opts: { remember?: boolean } = {}) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	if (opts.remember) {
		await page.getByTestId('login-remember-device').check();
	}
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Lit puis écrit les réglages de session par l'API d'administration, dans un contexte à part. */
async function updateSettings(
	browser: Browser,
	change: (cur: SessionSettings) => Partial<SessionSettings>,
): Promise<SessionSettings> {
	const ctx = await browser.newContext();
	const page = await ctx.newPage();
	try {
		await login(page);
		const api = await authedApiContext(page);
		try {
			const cur = (await (await api.get('/api/v1/admin/session-settings')).json()) as SessionSettings;
			const res = await api.put('/api/v1/admin/session-settings', {
				data: { sessionIdleMinutes: cur.sessionIdleMinutes, version: cur.version, ...change(cur) },
			});
			expect(res.ok(), `PUT session-settings : ${res.status()}`).toBeTruthy();
			return cur;
		} finally {
			await disposeContextSafe(api);
		}
	} finally {
		await ctx.close();
	}
}

const caseRester = (page: Page) => page.getByTestId('login-remember-device');
const warning = (page: Page) => page.getByTestId('session-idle-warning');

test.beforeAll(async ({ browser }) => {
	await seedTestState('with-company');
	const cur = await updateSettings(browser, () => ({ rememberDeviceEnabled: true }));
	originalIdleMinutes = cur.sessionIdleMinutes;
});

test.afterAll(async ({ browser }) => {
	await updateSettings(browser, () => ({
		sessionIdleMinutes: originalIdleMinutes,
		rememberDeviceEnabled: true,
		rememberDeviceDays: 30,
	}));
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

test.describe('Case « Rester connecté sur cet appareil » (2067b)', () => {
	test('(1) absente quand la fonction est coupée, présente et décochée sinon', async ({ page, browser }) => {
		await updateSettings(browser, () => ({ rememberDeviceEnabled: false }));
		try {
			await page.goto('/login');
			await expect(page.locator('#username')).toBeVisible();
			// `/health` a répondu (la version a remplacé « — ») : l'absence de la case
			// n'est pas celle du défaut d'avant la réponse.
			await expect(page.getByTestId('app-version')).toHaveText(/Kesh v\d/);
			await expect(caseRester(page)).toHaveCount(0);
			await expect(page.getByTestId('login-remember-device-hint')).toHaveCount(0);
		} finally {
			await updateSettings(browser, () => ({ rememberDeviceEnabled: true }));
		}
		await page.goto('/login');
		await expect(caseRester(page)).toBeVisible();
		await expect(caseRester(page)).not.toBeChecked();
		await expect(page.getByTestId('login-remember-device-hint')).toBeVisible();
	});

	test('(2) cochée : 75 s sans geste sous N = 1 minute, aucun avertissement, la navigation réussit', async ({
		page,
		browser,
	}) => {
		test.setTimeout(180_000);
		await updateSettings(browser, () => ({ sessionIdleMinutes: 1 }));
		const reponseConnexion = page.waitForResponse(
			(r) => r.url().endsWith('/api/v1/auth/login') && r.request().method() === 'POST',
		);
		await login(page, { remember: true });
		const corps = (await (await reponseConnexion).json()) as { rememberDevice?: boolean };
		expect(corps.rememberDevice).toBe(true);

		// 75 s sans geste, l'avertissement surveillé à mi-chemin et au bout.
		await page.waitForTimeout(40_000);
		await expect(warning(page)).toHaveCount(0);
		await page.waitForTimeout(35_000);
		await expect(warning(page)).toHaveCount(0);
		await expect(page).toHaveURL('/');

		// Navigation complète : le navigateur relit `/me`, le serveur doit accepter.
		await page.goto('/contacts');
		await expect(page).toHaveURL('/contacts');
		await page.waitForLoadState('networkidle');
		await expect(page).toHaveURL('/contacts');
		await expect(warning(page)).toHaveCount(0);
	});

	test('(3) témoin, non cochée sous N = 1 minute : l’avertissement paraît', async ({ page, browser }) => {
		await updateSettings(browser, () => ({ sessionIdleMinutes: 1 }));
		await page.clock.install();
		await login(page);
		await page.waitForLoadState('networkidle');
		await expect(caseRester(page)).toHaveCount(0);
		// N = 1 minute : l'avertissement vient 30 secondes avant la fermeture.
		await page.clock.fastForward(31_000);
		await expect(warning(page)).toBeVisible();
	});
});
