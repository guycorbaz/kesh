import path from 'node:path';
import { expect, test, type Page, type TestInfo } from '@playwright/test';
import { authedApiContext, clearAuthStorage, seedTestState } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Story tva1-3 (AC-19) — *Paramètres → TVA*, sur l'**année courante** (jour de Zurich,
 * jamais une année écrite en dur : le serveur E2E tourne sur l'horloge réelle).
 *
 * Parcours : déclarer une inscription couvrant l'année ; régler l'année en effective,
 * trimestriel, convenu (statut du jour « assujettie ») ; en changer la méthode pour la
 * TDFN en semestriel (la liste des périodicités suit la méthode) → `MID_YEAR_CHANGE`,
 * motif exigé, enregistré ; le taux forfaitaire n'est pas offert (société du seed CI,
 * non association), son refus se vérifie par l'API ; une inscription qui chevauche la
 * première est refusée ; supprimer l'année (motif exigé) ; un Comptable est redirigé.
 *
 * La base E2E persiste d'un passage à l'autre : la spec supprime ses années (avec un
 * motif) puis ses inscriptions, en tête et en fin de test, et échoue si elle ne vide
 * pas tout.
 */

const ANNEE = Number(todayInZurich().slice(0, 4));

test.beforeAll(async () => {
	await seedTestState('with-company');
});

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test (hors dépôt). */
function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page, username = 'admin', password = 'admin123') {
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', password);
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

/** Supprime toutes les années (avec un motif) puis toutes les inscriptions. */
async function nettoyer(page: Page) {
	const ctx = await authedApiContext(page);
	try {
		const lire = async () => (await (await ctx.get('/api/v1/vat-settings')).json()) as {
			registrations: { id: number; version: number }[];
			years: { year: number; version: number }[];
		};
		const avant = await lire();
		for (const y of avant.years) {
			const r = await ctx.delete(`/api/v1/vat-settings/years/${y.year}`, {
				data: { version: y.version, reason: 'Nettoyage E2E' },
			});
			expect(r.ok(), `suppression de l'année ${y.year} : ${r.status()}`).toBeTruthy();
		}
		for (const i of avant.registrations) {
			const r = await ctx.delete(`/api/v1/vat-settings/registrations/${i.id}`, {
				data: { version: i.version, reason: 'Nettoyage E2E' },
			});
			expect(r.ok(), `suppression de l'inscription ${i.id} : ${r.status()}`).toBeTruthy();
		}
		const apres = await lire();
		expect(apres.years).toEqual([]);
		expect(apres.registrations).toEqual([]);
	} finally {
		await ctx.dispose();
	}
}

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	await nettoyer(page);
	await clearAuthStorage(page);
});

test('inscription, année, changement de méthode avec motif, chevauchement, suppression', async ({
	page,
}, testInfo) => {
	await login(page);
	await nettoyer(page);

	// La carte de Paramètres mène à l'écran.
	await page.goto('/settings');
	await page.getByTestId('settings-vat-settings-manage-link').click();
	await expect(page).toHaveURL('/settings/vat');
	await expect(page.getByTestId('vat-settings-status')).toHaveAttribute('data-subject', 'false');

	// Inscription couvrant l'année courante.
	await page.getByTestId('vat-settings-registration-new').click();
	await page.getByTestId('vat-settings-registration-from').fill(`${ANNEE - 1}-01-01`);
	await page.getByTestId('vat-settings-registration-number').fill('CHE-109.322.551');
	await page.getByTestId('vat-settings-submit').click();
	// La simulation avertit (années non réglées, seuil de libération) : on confirme.
	await expect(page.getByTestId('vat-settings-warnings')).toBeVisible();
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-registration-row')).toHaveCount(1);

	// L'année courante en effective, trimestriel, convenu.
	await page.getByTestId('vat-settings-year-new').click();
	await page.getByTestId('vat-settings-year-year').fill(String(ANNEE));
	const methode = page.getByTestId('vat-settings-year-method-select');
	const periodicite = page.getByTestId('vat-settings-year-periodicity-select');
	await expect(methode.locator('option')).toHaveCount(2);
	await expect(page.getByTestId('vat-settings-flat-rate-hint')).toBeVisible();
	await expect(periodicite.locator('option')).toHaveCount(3);
	await periodicite.selectOption('quarterly');
	// Story 87-1b (AC-3 bis) : le formulaire d'année est un panneau de la page, non une fenêtre.
	// Sonde positive avant l'enregistrement : sans elle, le `toHaveCount(0)` qui suit serait vert
	// par construction.
	await expect(page.getByTestId('vat-settings-year-panel')).toBeVisible();
	await expect(page.getByTestId('vat-settings-dialog')).toHaveCount(0);
	// Année entièrement couverte, sans année précédente réglée : aucun avertissement, la
	// simulation enchaîne directement sur l'enregistrement.
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-year-panel')).toHaveCount(0);
	await expect(page.getByTestId('vat-settings-year-row')).toHaveCount(1);
	await expect(page.getByTestId('vat-settings-status')).toHaveAttribute('data-subject', 'true');

	// Passage à la TDFN en semestriel : la liste suit la méthode ; MID_YEAR_CHANGE, motif exigé.
	await page.getByTestId('vat-settings-year-edit').click();
	await methode.selectOption('net_tax_rate');
	await expect(periodicite.locator('option')).toHaveCount(2);
	await periodicite.selectOption('half_yearly');
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-warnings-exception')).toBeVisible();
	await expect(
		page.locator('[data-testid="vat-settings-warning"][data-code="MID_YEAR_CHANGE"]'),
	).toBeVisible();
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-error')).toBeVisible();
	await page.getByTestId('vat-settings-reason').fill("Décision de l'AFC");
	await expect(page.getByTestId('vat-settings-year-panel')).toBeVisible();
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-year-panel')).toHaveCount(0);
	// Story 81-6 (AC-5, AC-7) : le libellé de la méthode vient de l'assistant partagé.
	await expect(page.getByTestId('vat-settings-year-method')).toHaveText(
		'Taux de la dette fiscale nette (TDFN)',
	);
	await page.screenshot({ path: capturePath(testInfo, '81-6-reglages-methode'), fullPage: true });

	// Le taux forfaitaire, refusé par l'API (l'écran ne l'offre pas).
	const ctx = await authedApiContext(page);
	try {
		// Le changement est bien enregistré : relu par l'API (revue P1, L1 — une
		// assertion sur un texte non vide passait sans changement).
		const lu = (await (await ctx.get('/api/v1/vat-settings')).json()) as {
			years: { year: number; method: string; periodicity: string }[];
		};
		expect(lu.years.find((y) => y.year === ANNEE)).toMatchObject({
			method: 'net_tax_rate',
			periodicity: 'half_yearly',
		});
		const r = await ctx.put(`/api/v1/vat-settings/years/${ANNEE + 1}`, {
			data: { method: 'flat_rate', periodicity: 'yearly', consideration: 'agreed' },
		});
		expect(r.status()).toBe(400);
		expect((await r.json()).error.code).toBe('VAT_FLAT_RATE_NOT_ALLOWED');
	} finally {
		await ctx.dispose();
	}

	// Une inscription qui chevauche la première : refus affiché.
	await page.getByTestId('vat-settings-registration-new').click();
	await page.getByTestId('vat-settings-registration-from').fill(`${ANNEE}-06-01`);
	await page.getByTestId('vat-settings-registration-to').fill(`${ANNEE}-06-30`);
	await page.getByTestId('vat-settings-registration-number').fill('CHE-109.322.551');
	await page.getByTestId('vat-settings-submit').click();
	// Le refus traduit de `VAT_REGISTRATION_OVERLAP` (clé
	// `vat-settings-refusal-registration-overlap`), non n'importe quelle erreur.
	await expect(page.getByTestId('vat-settings-error')).toHaveText(
		'Cette inscription chevauche une autre inscription.',
	);
	await page.getByTestId('vat-settings-cancel').click();
	await expect(page.getByTestId('vat-settings-registration-row')).toHaveCount(1);

	// Supprimer l'année en cours d'année : MID_YEAR_CHANGE, motif exigé.
	await page.getByTestId('vat-settings-year-delete').click();
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-warnings-exception')).toBeVisible();
	await page.getByTestId('vat-settings-reason').fill('Saisie erronée');
	await page.getByTestId('vat-settings-submit').click();
	await expect(page.getByTestId('vat-settings-year-row')).toHaveCount(0);
});

test('un Comptable est redirigé', async ({ page }) => {
	const comptable = await createUser(page, 'Comptable');
	await login(page, comptable, USER_PASSWORD);
	await page.goto('/settings/vat');
	await expect(page).toHaveURL('/');
});
