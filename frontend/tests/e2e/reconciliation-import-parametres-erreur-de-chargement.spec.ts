import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { panneJusqua } from './helpers/panne-liste';

/**
 * Story 105-5 (#2125, #2128, #2126) — une erreur de lecture de la société (`/api/v1/companies/current`) ne
 * s'affiche plus comme « aucun compte » (réconciliation), un choix de compte vide (import bancaire) ou « aucune
 * organisation » (Paramètres) : un avis d'erreur, avec *Réessayer*. À l'import, la liste des imports précédents
 * a son propre avis, et le formulaire d'envoi et le lien de saisie à la main restent.
 *
 * Le gabarit lit lui aussi `/api/v1/companies/current` (nom de l'en-tête, avis de cours de change) : la première
 * lecture n'est pas celle de la page, d'où `panneJusqua` (toutes les lectures échouent jusqu'à la levée) et aucun
 * décompte exact des lectures. `panneJusqua` intercepte toutes les méthodes du chemin : aucun relevé ne s'importe
 * pendant une panne de `/api/v1/bank-imports` (l'enregistrement est un `POST` au même chemin).
 *
 * Sélecteurs par `data-testid` ; les messages de vide sont pris dans la table de données, jamais en littéral
 * dans l'appel.
 *
 * # Recette visuelle
 *
 * Si `KESH_E2E_CAPTURES_DIR` est posé, le dernier bloc capture chaque état touché (thème clair) ; hors dépôt.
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

/** Un compte bancaire pour la réconciliation : la base `with-company` n'en porte aucun. */
async function creerCompte(page: Page) {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/bank-accounts', {
			data: { bankName: 'UBS Test 105-5', iban: 'CH4431999123000889012', qrIban: null, isPrimary: true },
		});
		expect(res.ok(), `bank-account create: ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}

const MESSAGE_SERVEUR = 'Le serveur a rencontré une erreur de test (105-5).';
const SOCIETE = '/api/v1/companies/current';
const IMPORTS = '/api/v1/bank-imports';

/** Les trois écrans : adresse, avis, bouton, ce que l'avis remplace, message de vide, ce qui revient. */
const ECRANS = [
	{
		nom: 'réconciliation',
		url: '/reconciliation',
		avis: 'reconciliation-load-error',
		reessayer: 'reconciliation-retry',
		remplace: 'bank-account-select',
		vide: 'Aucun compte bancaire configuré.',
		// Un compte bancaire est créé dans le test (`creerCompte`) : sans lui, le choix du compte n'existerait
		// pas non plus avant la panne, et son absence sous l'avis ne prouverait rien.
		revient: 'bank-account-select',
	},
	{
		nom: 'import bancaire',
		url: '/bank-import',
		avis: 'bank-import-company-load-error',
		reessayer: 'bank-import-company-retry',
		remplace: 'bank-import-upload',
		vide: null,
		revient: 'bank-import-upload',
	},
	{
		nom: 'Paramètres',
		url: '/settings',
		avis: 'settings-company-load-error',
		reessayer: 'settings-company-retry',
		remplace: 'settings-books-lock',
		vide: "Aucune organisation configurée. Complétez l'onboarding.",
		revient: 'settings-books-lock',
	},
] as const;

test.describe('Réconciliation, import, Paramètres en erreur de chargement (Story 105-5)', () => {
	for (const e of ECRANS) {
		test(`${e.nom} : l’avis d’erreur, jamais un vide ; Réessayer rend l’écran`, async ({ page }) => {
			await login(page);
			if (e.url === '/reconciliation') await creerCompte(page);
			const panne = await panneJusqua(page, SOCIETE, MESSAGE_SERVEUR);
			await page.goto(e.url);

			const avis = page.getByTestId(e.avis);
			await expect(avis).toBeVisible({ timeout: 15000 });
			await expect(avis).toHaveAttribute('role', 'alert');
			await expect(avis).toContainText(MESSAGE_SERVEUR);
			if (e.vide) await expect(page.getByText(e.vide)).toHaveCount(0);
			await expect(page.getByTestId(e.remplace)).toHaveCount(0);
			if (e.url === '/bank-import') {
				// La liste et le lien ne dépendent pas de la lecture en échec.
				await expect(page.getByTestId('bank-import-list')).toBeVisible({ timeout: 15000 });
				await expect(page.getByTestId('bank-import-manual-link')).toBeVisible();
				await expect(page.getByTestId('bank-import-list-load-error')).toHaveCount(0);
			}

			panne.lever();
			await page.getByTestId(e.reessayer).click();
			await expect(avis).toHaveCount(0, { timeout: 15000 });
			await expect(page.getByTestId(e.revient)).toBeVisible({ timeout: 15000 });
		});
	}

	test('import bancaire : la liste des imports en erreur ; formulaire et lien restent ; Réessayer rend la liste', async ({
		page,
	}) => {
		await login(page);
		const panne = await panneJusqua(page, IMPORTS, MESSAGE_SERVEUR);
		await page.goto('/bank-import');

		const avis = page.getByTestId('bank-import-list-load-error');
		await expect(avis).toBeVisible({ timeout: 15000 });
		await expect(avis).toHaveAttribute('role', 'alert');
		await expect(avis).toContainText(MESSAGE_SERVEUR);
		await expect(page.getByTestId('bank-import-list')).toHaveCount(0);
		await expect(page.getByTestId('bank-import-list-loading')).toHaveCount(0);
		await expect(page.getByTestId('bank-import-upload')).toBeVisible();
		await expect(page.getByTestId('bank-import-manual-link')).toBeVisible();
		await expect(page.getByTestId('bank-import-company-load-error')).toHaveCount(0);

		const avant = panne.lectures();
		panne.lever();
		await page.getByTestId('bank-import-list-retry').click();
		await expect(avis).toHaveCount(0, { timeout: 15000 });
		await expect(page.getByTestId('bank-import-list')).toBeVisible({ timeout: 15000 });
		// Seule la page lit la liste des imports : une lecture par clic.
		expect(panne.lectures() - avant).toBe(1);
	});
});

// Recette visuelle (hors dépôt) : chaque état touché, thème clair.
test.describe('Recette visuelle 105-5', () => {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	test.skip(!dossier, 'KESH_E2E_CAPTURES_DIR non posé : aucune capture');

	test('captures des trois écrans', async ({ page }) => {
		test.setTimeout(180_000);
		await page.setViewportSize({ width: 1280, height: 800 });
		await seedTestState('with-company');
		await login(page);
		await creerCompte(page);
		const cap = (nom: string) => page.screenshot({ path: `${dossier}/${nom}.png`, fullPage: true });

		// Réconciliation, Paramètres, import (avis des comptes) : avis, puis après Réessayer.
		for (const [slug, e] of [
			['reconciliation', ECRANS[0]],
			['parametres', ECRANS[2]],
			['import-comptes', ECRANS[1]],
		] as const) {
			const panne = await panneJusqua(page, SOCIETE, MESSAGE_SERVEUR);
			await page.goto(e.url);
			await expect(page.getByTestId(e.avis)).toBeVisible({ timeout: 15000 });
			if (e.url === '/bank-import') await expect(page.getByTestId('bank-import-list')).toBeVisible({ timeout: 15000 });
			await cap(`${slug}-1-erreur`);
			panne.lever();
			await page.getByTestId(e.reessayer).click();
			await expect(page.getByTestId(e.revient)).toBeVisible({ timeout: 15000 });
			await cap(`${slug}-2-apres-reessayer`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });
		}

		// Import : avis de la liste seul, puis après Réessayer (liste vide sur cette base : aucun relevé importé).
		let panne = await panneJusqua(page, IMPORTS, MESSAGE_SERVEUR);
		await page.goto('/bank-import');
		await expect(page.getByTestId('bank-import-list-load-error')).toBeVisible({ timeout: 15000 });
		await expect(page.getByTestId('bank-import-upload')).toBeVisible({ timeout: 15000 });
		await cap('import-liste-1-erreur');
		panne.lever();
		await page.getByTestId('bank-import-list-retry').click();
		await expect(page.getByTestId('bank-import-list')).toBeVisible({ timeout: 15000 });
		await cap('import-liste-2-apres-reessayer');
		await page.unrouteAll({ behavior: 'ignoreErrors' });

		// Import : les deux avis.
		const p1 = await panneJusqua(page, SOCIETE, MESSAGE_SERVEUR);
		panne = await panneJusqua(page, IMPORTS, MESSAGE_SERVEUR);
		await page.goto('/bank-import');
		await expect(page.getByTestId('bank-import-company-load-error')).toBeVisible({ timeout: 15000 });
		await expect(page.getByTestId('bank-import-list-load-error')).toBeVisible({ timeout: 15000 });
		await cap('import-deux-avis');
		p1.lever();
		panne.lever();
		await page.unrouteAll({ behavior: 'ignoreErrors' });

		// Vides réels : la réconciliation sans compte, l'import sans relevé (base `with-company` reprise à zéro).
		await clearAuthStorage(page);
		await seedTestState('with-company');
		await login(page);
		await page.goto('/reconciliation');
		await expect(page.getByTestId('reconciliation-no-account')).toBeVisible({ timeout: 15000 });
		await cap('reconciliation-3-vide');
		await page.goto('/bank-import');
		await expect(page.getByTestId('bank-import-list-empty')).toBeVisible({ timeout: 15000 });
		await cap('import-3-vide');
	});
});
