import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { panneJusqua } from './helpers/panne-liste';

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

			panne.lever();
			await page.getByTestId(e.reessayer).click();
			await expect(avis).toHaveCount(0, { timeout: 15000 });
			if (e.liste) await expect(page.getByTestId(e.liste)).toBeVisible({ timeout: 15000 });
			// Les écritures : la base de ce test n'en porte pas, la liste réellement vide dit son message.
			else await expect(page.getByText(e.vide)).toBeVisible({ timeout: 15000 });
		});
	}
});
