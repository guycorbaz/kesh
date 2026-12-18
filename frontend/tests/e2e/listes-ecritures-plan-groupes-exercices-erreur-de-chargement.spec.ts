import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { estLaListe, panneJusqua } from './helpers/panne-liste';

/**
 * Story 105-3 (#2119, #2120, #2127, #2124) — une erreur de chargement des écritures, du plan comptable, de la
 * page *Créer des groupes* et des exercices comptables ne s'affiche plus comme une liste vide : un avis d'erreur
 * reste à la place de la liste, avec *Réessayer* (motif de la 101-3 et de la 105-2).
 *
 * L'erreur se provoque par une **interception de route** (`page.route`), jamais en arrêtant le backend ; toutes
 * les lectures du chemin échouent jusqu'à la levée (d'autres composants lisent `accounts` et `fiscal-years`).
 * Sélecteurs par `data-testid` ; les messages de liste vide n'ont pas de `data-testid` : leur texte est pris dans
 * la table de données ci-dessous, jamais en littéral dans l'appel.
 *
 * # Recette visuelle
 *
 * Si `KESH_E2E_CAPTURES_DIR` est posé, le dernier bloc capture chaque état touché (thème clair, base de
 * démonstration) ; hors dépôt. Sans la variable, rien n'est écrit.
 *
 * `KESH_TEST_MODE=true`, `LANG=fr_CH.UTF-8`.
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

const MESSAGE_SERVEUR = 'Le serveur a rencontré une erreur de test (105-3).';

/** Les quatre écrans : adresse, chemin d'API, signes de la liste et de l'avis, message de liste vide. */
const ECRANS = [
	{
		nom: 'écritures',
		url: '/journal-entries',
		chemin: '/api/v1/journal-entries',
		avis: 'journal-entries-load-error',
		reessayer: 'journal-entries-retry',
		liste: null,
		vide: "Aucune écriture saisie pour l'instant",
	},
	{
		nom: 'plan comptable',
		url: '/accounts',
		chemin: '/api/v1/accounts',
		avis: 'accounts-load-error',
		reessayer: 'accounts-retry',
		liste: 'account-table',
		vide: 'Aucun élément trouvé.',
	},
	{
		nom: 'groupes de comptes',
		url: '/accounts/groups',
		chemin: '/api/v1/accounts',
		avis: 'account-groups-load-error',
		reessayer: 'account-groups-retry',
		liste: 'account-groups-selection',
		vide: null,
	},
	{
		nom: 'exercices comptables',
		url: '/settings/fiscal-years',
		chemin: '/api/v1/fiscal-years',
		avis: 'fiscal-year-load-error',
		reessayer: 'fiscal-year-retry',
		liste: 'fiscal-year-table',
		vide: 'Aucun exercice comptable.',
	},
] as const;

test.describe('Listes en erreur de chargement (Story 105-3)', () => {
	for (const e of ECRANS) {
		test(`${e.nom} : l’avis d’erreur, jamais la liste vide ; Réessayer rend la liste`, async ({ page }) => {
			await login(page);
			const panne = await panneJusqua(page, e.chemin, MESSAGE_SERVEUR);
			await page.goto(e.url);

			const avis = page.getByTestId(e.avis);
			await expect(avis).toBeVisible({ timeout: 15000 });
			await expect(avis).toHaveAttribute('role', 'alert');
			await expect(avis).toContainText(MESSAGE_SERVEUR);
			if (e.vide) await expect(page.getByText(e.vide)).toHaveCount(0);
			if (e.liste) await expect(page.getByTestId(e.liste)).toHaveCount(0);
			else await expect(page.getByRole('table')).toHaveCount(0);

			const avant = panne.lectures();
			panne.lever();
			await page.getByTestId(e.reessayer).click();
			await expect(avis).toHaveCount(0, { timeout: 15000 });
			if (e.liste) await expect(page.getByTestId(e.liste)).toBeVisible({ timeout: 15000 });
			// Les écritures : la base de ce test n'en porte pas, la liste réellement vide dit son message.
			else await expect(page.getByText(e.vide)).toBeVisible({ timeout: 15000 });
			// Une seule lecture de la liste part au clic sur Réessayer (le plan et les groupes partagent le chemin
			// `accounts` avec d'autres composants : le décompte exact ne vaut que pour les deux autres).
			if (e.chemin === '/api/v1/journal-entries' || e.chemin === '/api/v1/fiscal-years') {
				expect(panne.lectures() - avant).toBe(1);
			}
		});
	}
});

// Recette visuelle (hors dépôt) : chaque état touché, thème clair, base de démonstration.
test.describe('Recette visuelle 105-3', () => {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	test.skip(!dossier, 'KESH_E2E_CAPTURES_DIR non posé : aucune capture');

	const SLUG = ['ecritures', 'plan', 'groupes', 'exercices'] as const;

	test('captures des quatre écrans', async ({ page }) => {
		test.setTimeout(120_000);
		await page.setViewportSize({ width: 1280, height: 800 });
		await login(page);
		for (const [i, e] of ECRANS.entries()) {
			const slug = SLUG[i];
			const cap = (nom: string) => page.screenshot({ path: `${dossier}/${slug}-${nom}.png` });

			// 1. Liste, puis 1b. pendant le chargement (lecture retenue)
			await page.goto(e.url);
			if (e.liste) await expect(page.getByTestId(e.liste)).toBeVisible({ timeout: 15000 });
			await cap('1-liste');
			let liberer!: () => void;
			const porte = new Promise<void>((ok) => (liberer = ok));
			await page.route(estLaListe(e.chemin), async (route) => {
				await porte;
				await route.continue();
			});
			await page.goto(e.url);
			await expect(page.getByText('Chargement…').first()).toBeVisible();
			await cap('1b-chargement');
			liberer();
			await page.unroute(estLaListe(e.chemin));

			// 2. Avis d'erreur, 3. après Réessayer
			const panne = await panneJusqua(page, e.chemin, MESSAGE_SERVEUR);
			await page.goto(e.url);
			await expect(page.getByTestId(e.avis)).toBeVisible({ timeout: 15000 });
			await cap('2-erreur');
			panne.lever();
			await page.getByTestId(e.reessayer).click();
			await expect(page.getByTestId(e.avis)).toHaveCount(0, { timeout: 15000 });
			await cap('3-apres-reessayer');
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			// 4. Liste réellement vide (réponse 200 sans élément) — sans objet aux groupes (la grille rend un plan vide)
			if (e.vide) {
				const corps = e.chemin === '/api/v1/journal-entries' ? { items: [], total: 0, offset: 0, limit: 50 } : [];
				await page.route(estLaListe(e.chemin), (route) =>
					route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(corps) }),
				);
				await page.goto(e.url);
				await expect(page.getByText(e.vide)).toBeVisible({ timeout: 15000 });
				await cap('4-vide');
				await page.unrouteAll({ behavior: 'ignoreErrors' });
			}
		}
	});
});
