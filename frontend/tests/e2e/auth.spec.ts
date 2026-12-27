import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { seedTestState, clearAuthStorage } from './helpers/test-state';

/**
 * Tests E2E — Authentification & Accessibilité (Story 1.11)
 *
 * Ces tests nécessitent un backend Kesh fonctionnel sur localhost
 * avec `KESH_TEST_MODE=true` (cf. Story 6.4).
 */

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	// Clear localStorage after each test to prevent token bleed to next test
	await clearAuthStorage(page);
});

test.describe('Login', () => {
	test('login réussi → redirection accueil, affichage header/sidebar', async ({ page }) => {
		await page.goto('/login');

		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');

		// Redirection vers l'accueil
		await expect(page).toHaveURL('/');

		// Header visible avec logo Kesh
		await expect(page.locator('header')).toBeVisible();
		await expect(page.locator('header').getByText('Kesh')).toBeVisible();

		// Sidebar navigation visible
		await expect(page.locator('nav[aria-label="Navigation principale"]')).toBeVisible();
	});

	test('login échoué → message d\'erreur affiché', async ({ page }) => {
		await page.goto('/login');

		await page.fill('#username', 'wrong');
		await page.fill('#password', 'wrong');
		await page.click('button[type="submit"]');

		// Rester sur la page login
		await expect(page).toHaveURL(/\/login/);

		// Message d'erreur visible
		await expect(page.locator('#login-error')).toContainText('Identifiant ou mot de passe incorrect');
	});

	test('accès page protégée sans auth → redirect login', async ({ page }) => {
		// Tenter d'accéder à l'accueil sans être connecté
		await page.goto('/');

		// Doit être redirigé vers /login
		await expect(page).toHaveURL(/\/login/);
	});

	// Story 119-5 (#1714) — le lien ouvert sans session se retrouve après la connexion.
	test('lien ouvert sans session → connexion → la page du lien', async ({ page }) => {
		await page.goto('/reports?tab=journals');
		await expect(page).toHaveURL(/\/login\?next=/);

		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');

		await expect(page).toHaveURL(/\/reports\?tab=journals/);
		await expect(page.locator('#reports-tab-journals')).toHaveAttribute('aria-selected', 'true');
	});

	// Une page gardée par rôle, et une page sans chargement propre : la garde de connexion passe la première.
	for (const lien of ['/settings/dunning', '/contacts?archived=1']) {
		test(`lien ouvert sans session, ${lien} → la page du lien`, async ({ page }) => {
			await page.goto(lien);
			await expect(page).toHaveURL(`/login?next=${encodeURIComponent(lien)}`);
			await page.fill('#username', 'admin');
			await page.fill('#password', 'admin123');
			await page.click('button[type="submit"]');
			await expect(page).toHaveURL(new RegExp(`${lien.split('?')[0]}(\\?|$)`));
		});
	}

	// Une adresse d'un autre site n'est jamais suivie : l'accueil de Kesh.
	test('/login?next=//autre-site → accueil de Kesh', async ({ page }) => {
		await page.goto('/login?next=//site.example/x');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');
	});

	test('raccourci Ctrl+S déclenche l\'événement kesh:save', async ({ page }) => {
		// Se connecter d'abord
		await page.goto('/login');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');

		// Attacher le listener AVANT de presser la touche (évite la race condition)
		await page.evaluate(() => {
			(window as unknown as Record<string, boolean>).__keshSaveFired = false;
			window.addEventListener('kesh:save', () => {
				(window as unknown as Record<string, boolean>).__keshSaveFired = true;
			}, { once: true });
		});

		// Presser Ctrl+S
		await page.keyboard.press('Control+s');

		// Vérifier que l'événement a été déclenché
		const eventFired = await page.evaluate(
			() => (window as unknown as Record<string, boolean>).__keshSaveFired,
		);
		expect(eventFired).toBe(true);
	});
});

test.describe('Accessibilité', () => {
	test('page login — axe-core sans violations', async ({ page }) => {
		await page.goto('/login');
		// Story 17-4e (T-E4) — anti-flake : attendre l'hydratation SvelteKit
		// (CSR pur, ssr=false) avant l'analyse. Sans ce wait, axe peut analyser
		// le shell SPA nu (aucun landmark <main> encore rendu) → faux
		// « landmark-one-main » selon le timing machine.
		await page.locator('main').waitFor();

		const results = await new AxeBuilder({ page }).analyze();

		expect(results.violations).toEqual([]);
	});

	test('layout principal — axe-core sans violations', async ({ page }) => {
		// Se connecter d'abord
		await page.goto('/login');
		await page.fill('#username', 'admin');
		await page.fill('#password', 'admin123');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL('/');

		const results = await new AxeBuilder({ page }).analyze();

		expect(results.violations).toEqual([]);
	});
});
