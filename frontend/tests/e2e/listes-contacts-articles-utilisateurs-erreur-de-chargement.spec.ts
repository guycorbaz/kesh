import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { createContactWithAddressViaApi } from './helpers/api-fixtures';
import { estLaListe, pannePuisReprise } from './helpers/panne-liste';

/**
 * Story 105-2 (#2122, #2123, #2121) — une erreur de chargement des listes des contacts, des produits et des
 * utilisateurs ne s'affiche plus comme une liste vide : un avis d'erreur reste à la place de la liste, avec
 * *Réessayer* (motif de la 101-3).
 *
 * L'erreur se provoque par une **interception de route** (`page.route`), jamais en arrêtant le backend.
 * Sélecteurs par `data-testid` ou par rôle, jamais par un libellé traduit : le message de liste vide n'a pas
 * de `data-testid` (en poser un toucherait le `<tbody>`, que l'Epic 70 modifie), et l'on affirme à sa place
 * l'absence du tableau sous l'avis (`getByRole('table')`), puis sa présence après *Réessayer*.
 *
 * # Recette visuelle
 *
 * Si `KESH_E2E_CAPTURES_DIR` est posé, le dernier test capture chaque état touché (thème clair, base
 * de démonstration inventée) ; hors dépôt. Sans la variable, rien n'est écrit.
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

function uniq(prefix: string): string {
	return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

const MESSAGE_SERVEUR = 'Le serveur a rencontré une erreur de test (105-2).';

async function creerProduit(page: Page, nom: string) {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/products', {
			data: { name: nom, unitPrice: '100.00', vatRate: '8.10', defaultRevenueAccountId: null },
		});
		expect(res.ok(), `création produit : ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Les trois écrans : adresse, chemin d'API, signes de la liste et de l'avis. */
const ECRANS = [
	{
		nom: 'contacts',
		url: '/contacts',
		chemin: '/api/v1/contacts',
		avis: 'contact-list-load-error',
		reessayer: 'contact-list-retry',
		ligne: 'contact-edit',
		vide: 'Aucun contact.',
	},
	{
		nom: 'produits',
		url: '/products',
		chemin: '/api/v1/products',
		avis: 'product-list-load-error',
		reessayer: 'product-list-retry',
		ligne: 'product-list-edit',
		vide: 'Aucun produit.',
	},
	{
		nom: 'utilisateurs',
		url: '/users',
		chemin: '/api/v1/users',
		avis: 'users-load-error',
		reessayer: 'users-retry',
		ligne: 'user-table',
		vide: 'Aucun utilisateur trouvé.',
	},
] as const;

test.describe('Listes en erreur de chargement (Story 105-2)', () => {
	for (const e of ECRANS) {
		test(`${e.nom} : l’avis d’erreur, jamais « ${e.vide} » ; Réessayer rend la liste`, async ({ page }) => {
			await login(page);
			if (e.nom === 'contacts') await createContactWithAddressViaApi(page, uniq('Erreur SA'));
			if (e.nom === 'produits') await creerProduit(page, uniq('Produit erreur'));
			const lectures = await pannePuisReprise(page, e.chemin, MESSAGE_SERVEUR);
			await page.goto(e.url);

			const avis = page.getByTestId(e.avis);
			await expect(avis).toBeVisible({ timeout: 15000 });
			await expect(avis).toHaveAttribute('role', 'alert');
			await expect(avis).toContainText(MESSAGE_SERVEUR);
			await expect(page.getByRole('table')).toHaveCount(0);
			await expect(page.getByTestId(e.ligne)).toHaveCount(0);

			await page.getByTestId(e.reessayer).click();
			await expect(page.getByTestId(e.ligne).first()).toBeVisible({ timeout: 15000 });
			await expect(avis).toHaveCount(0);
			await expect(page.getByRole('table')).toBeVisible();
			expect(lectures()).toBe(2);
		});
	}
});

// Recette visuelle (hors dépôt) : chaque état touché, thème clair, données inventées.
test.describe('Recette visuelle 105-2', () => {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	test.skip(!dossier, 'KESH_E2E_CAPTURES_DIR non posé : aucune capture');

	/** Une lecture retenue jusqu'à `liberer()` : l'état pendant le chargement. */
	async function retenir(page: Page, chemin: string) {
		let liberer!: () => void;
		const porte = new Promise<void>((ok) => (liberer = ok));
		await page.route(estLaListe(chemin), async (route) => {
			await porte;
			await route.continue();
		});
		return liberer;
	}

	async function vide(page: Page, chemin: string) {
		await page.route(estLaListe(chemin), (route) =>
			route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({ items: [], total: 0, offset: 0, limit: 20 }),
			}),
		);
	}

	test('captures des trois listes', async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 800 });
		// Base de démonstration (`kesh-seed`, chemin A de l'assistant de première installation), non des
		// fixtures E2E : contacts et produits viennent des données de démonstration.
		await seedTestState('fresh');
		await page.goto('/login');
		await page.fill('#username', 'changeme');
		await page.fill('#password', 'changeme');
		await page.click('button[type="submit"]');
		await expect(page).toHaveURL(/\/onboarding/);
		await page.getByTestId('onboarding-language-FR').click();
		await page.getByTestId('onboarding-mode-guided').click();
		await page.getByTestId('onboarding-path-demo').click();
		await expect(page).toHaveURL(/\/$/, { timeout: 60000 });
		// Les données de démonstration n'ont ni contact ni produit : un de chacun, aux noms inventés.
		await createContactWithAddressViaApi(page, 'Cabinet Exemple SA');
		await creerProduit(page, 'Conseil exemple');
		const shot = (nom: string) => page.screenshot({ path: `${dossier}/${nom}.png`, fullPage: true });

		for (const e of ECRANS) {
			await page.goto(e.url);
			await expect(page.getByTestId(e.ligne).first()).toBeVisible({ timeout: 15000 });
			await shot(`${e.nom}-1-liste`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			const liberer = await retenir(page, e.chemin);
			await page.goto(e.url);
			await expect(page.locator('main, body').first()).toBeVisible();
			await page.waitForTimeout(500);
			await shot(`${e.nom}-1b-chargement`);
			liberer();
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			await pannePuisReprise(page, e.chemin, MESSAGE_SERVEUR);
			await page.goto(e.url);
			await expect(page.getByTestId(e.avis)).toBeVisible({ timeout: 15000 });
			await shot(`${e.nom}-2-erreur`);
			await page.getByTestId(e.reessayer).click();
			await expect(page.getByTestId(e.ligne).first()).toBeVisible({ timeout: 15000 });
			await shot(`${e.nom}-3-apres-reessayer`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			await vide(page, e.chemin);
			await page.goto(e.url);
			await expect(page.getByRole('table')).toBeVisible({ timeout: 15000 });
			await expect(page.getByTestId(e.avis)).toHaveCount(0);
			await shot(`${e.nom}-4-vide`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });
		}
	});
});
