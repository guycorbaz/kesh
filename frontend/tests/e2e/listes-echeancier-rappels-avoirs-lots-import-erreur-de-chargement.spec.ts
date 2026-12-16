import { expect, test, type Page } from '@playwright/test';
import { seedTestState, clearAuthStorage } from './helpers/test-state';
import { pannePuisReprise } from './helpers/panne-liste';

/**
 * Story 105-4 (#2117, #2118, #2129, #2130, #2131) — une erreur de chargement de l'échéancier, des rappels,
 * des avoirs, des lots de paiement et des documents à traiter ne s'affiche plus comme une liste vide : un
 * avis d'erreur reste à la place de la liste, avec *Réessayer* (motif de la 101-3 et de la 105-2).
 *
 * L'erreur se provoque par une **interception de route** (`page.route`, méthode GET, chemin exact), jamais
 * en arrêtant le backend. La seed `with-company` ne porte ni avoir, ni lot, ni facture à rappeler, ni
 * document importé, et la spec n'en crée aucun : la liste lue après *Réessayer* est réellement vide, et son
 * message (pris dans la table de données `ECRANS`, jamais un littéral dans un appel) s'affiche alors.
 *
 * # Recette visuelle
 *
 * Si `KESH_E2E_CAPTURES_DIR` est posé, le dernier test capture chaque état touché (thème clair, base
 * de démonstration) ; hors dépôt. Sans la variable, rien n'est écrit.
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
	// L'accueil lit lui-même l'échéancier (limit=1) et les rappels : attendre la fin de ces lectures avant de
	// poser la panne, pour que ce soit la page visée, et non l'accueil, qui prenne le premier 500.
	await page.waitForLoadState('networkidle');
}

const MESSAGE_SERVEUR = 'Le serveur a rencontré une erreur de test (105-4).';

/** Les cinq écrans : adresse, chemin d'API de la liste, signes de l'avis, message de liste vide. */
const ECRANS = [
	{
		nom: 'échéancier',
		url: '/invoices/due-dates',
		chemin: '/api/v1/invoices/due-dates',
		avis: 'due-dates-load-error',
		reessayer: 'due-dates-retry',
		vide: 'Aucune facture à afficher.',
		videTestId: null,
		absentSousAvis: ['due-dates-summary'],
		presentApres: ['due-dates-summary'],
	},
	{
		nom: 'rappels',
		url: '/invoices/reminders',
		chemin: '/api/v1/dunning/reminders',
		avis: 'reminders-load-error',
		reessayer: 'reminders-retry',
		vide: 'Aucune facture à rappeler.',
		videTestId: 'reminders-empty',
		absentSousAvis: ['reminder-batch-send'],
		presentApres: ['reminder-batch-send'],
	},
	{
		nom: 'avoirs',
		url: '/credit-notes',
		chemin: '/api/v1/credit-notes',
		avis: 'credit-notes-load-error',
		reessayer: 'credit-notes-retry',
		vide: 'Aucun avoir.',
		videTestId: null,
		absentSousAvis: [],
		presentApres: [],
	},
	{
		nom: 'lots de paiement',
		url: '/payment-batches',
		chemin: '/api/v1/payment-batches',
		avis: 'payment-batches-load-error',
		reessayer: 'payment-batches-retry',
		vide: 'Aucun lot de paiement.',
		videTestId: null,
		absentSousAvis: ['payment-batch-new'],
		presentApres: ['payment-batch-new'],
	},
	{
		nom: 'documents à traiter',
		url: '/supplier-invoices/import',
		chemin: '/api/v1/imported-supplier-invoices',
		avis: 'imported-load-error',
		reessayer: 'imported-retry',
		vide: 'Aucun document à traiter.',
		videTestId: 'imported-empty',
		absentSousAvis: [],
		presentApres: ['inbox-import-trigger'],
	},
] as const;

test.describe('Listes en erreur de chargement (Story 105-4)', () => {
	for (const e of ECRANS) {
		test(`${e.nom} : l’avis d’erreur, jamais le message de liste vide ; Réessayer rend la liste vide réelle`, async ({
			page,
		}) => {
			await login(page);
			const lectures = await pannePuisReprise(page, e.chemin, MESSAGE_SERVEUR);
			await page.goto(e.url);

			const avis = page.getByTestId(e.avis);
			await expect(avis).toBeVisible({ timeout: 15000 });
			await expect(avis).toHaveAttribute('role', 'alert');
			await expect(avis).toContainText(MESSAGE_SERVEUR);
			await expect(page.getByText(e.vide)).toHaveCount(0);
			if (e.videTestId) await expect(page.getByTestId(e.videTestId)).toHaveCount(0);
			await expect(page.getByRole('table')).toHaveCount(0);
			for (const id of e.absentSousAvis) await expect(page.getByTestId(id)).toHaveCount(0);
			if (e.nom === 'lots de paiement') await expect(page.getByTestId('payment-batch-form')).toHaveCount(0);

			await page.getByTestId(e.reessayer).click();
			await expect(page.getByText(e.vide)).toBeVisible({ timeout: 15000 });
			await expect(avis).toHaveCount(0);
			for (const id of e.presentApres) await expect(page.getByTestId(id).first()).toBeVisible();
			expect(lectures()).toBe(2);
		});
	}
});

// Recette visuelle (hors dépôt) : chaque état touché, thème clair, base de démonstration.
test.describe('Recette visuelle 105-4', () => {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	test.skip(!dossier, 'KESH_E2E_CAPTURES_DIR non posé : aucune capture');

	test('captures des cinq listes : erreur, après Réessayer', async ({ page }) => {
		await page.setViewportSize({ width: 1280, height: 800 });
		await login(page);
		const shot = (nom: string) => page.screenshot({ path: `${dossier}/${nom}.png`, fullPage: true });
		for (const e of ECRANS) {
			await page.goto(e.url);
			await expect(page.getByText(e.vide)).toBeVisible({ timeout: 15000 });
			await shot(`${e.nom.replace(/ /g, '-')}-1-vide`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });

			await pannePuisReprise(page, e.chemin, MESSAGE_SERVEUR);
			await page.goto(e.url);
			await expect(page.getByTestId(e.avis)).toBeVisible({ timeout: 15000 });
			await shot(`${e.nom.replace(/ /g, '-')}-2-erreur`);
			await page.getByTestId(e.reessayer).click();
			await expect(page.getByText(e.vide)).toBeVisible({ timeout: 15000 });
			await shot(`${e.nom.replace(/ /g, '-')}-3-apres-reessayer`);
			await page.unrouteAll({ behavior: 'ignoreErrors' });
		}
	});
});
