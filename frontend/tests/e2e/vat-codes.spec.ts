import path from 'node:path';
import { expect, test, type Page, type TestInfo } from '@playwright/test';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { createUser, USER_PASSWORD } from './helpers/api-fixtures';

/**
 * Tests E2E — Story tva1-1b (#394, AC-4) : l'écran *Paramètres → Codes TVA*.
 *
 * Mode série (patron `backup-schedule.spec.ts`) : les étapes se suivent sur un même état.
 * La société du préréglage `with-company` ne porte pas le jeu suisse (C-1-18 de tva1-1a)
 * et ses quatre taux sont ceux de 2024 : la spec l'installe d'abord par l'écran.
 *
 * Story 81-1c (AC-17) : le jeu définitif de codes lisibles (trente et un depuis la Story 85-6b1),
 * rangés dans l'ordre du serveur (genre, puis code octet par octet : les ventes s'ouvrent sur
 * `DIMCP`) ; la ligne `TVA` porte le chiffre « déduit du taux (303 aujourd'hui) » et sa
 * description ; une acquisition montre sa dette du jour et sa déduction (« 383 aujourd'hui,
 * déduction au 405 ») et son dialogue propose 400 et 405 (Story 83-4a) ; un compte se crée avec le rôle
 * `ForeignVatPayable` à l'écran des comptes. Captures (thème clair) dans
 * `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon dans le dossier de sortie du test.
 *
 * Sélecteurs par `data-testid` seulement (garde `e2e-selecteurs-traduits`) ; les nombres
 * des comptes rendus se lisent dans les listes, jamais dans un libellé traduit.
 */

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

/** Le dossier des captures : `KESH_E2E_CAPTURES_DIR`, sinon la sortie du test. */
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

async function ouvrirEcran(page: Page) {
	await login(page);
	await page.goto('/settings/vat-codes');
	await expect(page.getByTestId('vat-codes-new')).toBeVisible();
}

/** Le nombre d'éléments d'une liste du compte rendu (`data-count`, sans libellé traduit). */
async function nombre(page: Page, testId: string): Promise<number> {
	return Number(await page.getByTestId(testId).getAttribute('data-count'));
}

async function idDuCode(page: Page, code: string): Promise<number> {
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.get('/api/v1/vat-codes?includeInactive=true');
		expect(res.ok()).toBeTruthy();
		const codes = (await res.json()) as { id: number; code: string }[];
		const trouve = codes.find((c) => c.code === code);
		expect(trouve, `code ${code}`).toBeTruthy();
		return trouve!.id;
	} finally {
		await disposeContextSafe(ctx);
	}
}

async function installer(page: Page) {
	await page.getByTestId('vat-codes-install').click();
	await page.getByTestId('vat-codes-install-confirm').click();
	await expect(page.getByTestId('vat-codes-install-report')).toBeVisible();
}

test.describe('Codes TVA — écran Paramètres → Codes TVA', () => {
	test('la carte de Paramètres mène à l’écran ; le jeu suisse s’installe', async ({
		page,
	}, testInfo) => {
		await login(page);
		await page.goto('/settings');
		await page.getByTestId('settings-vat-codes-manage-link').click();
		await expect(page).toHaveURL('/settings/vat-codes');
		await expect(page.getByTestId('vat-codes-new')).toBeVisible();

		await installer(page);
		expect(await nombre(page, 'vat-codes-report-codes-installed')).toBe(31);
		expect(await nombre(page, 'vat-codes-report-codes-skipped')).toBe(0);
		expect(await nombre(page, 'vat-codes-report-rates-installed')).toBe(4);
		expect(await nombre(page, 'vat-codes-report-rates-skipped')).toBe(0);
		await page.screenshot({ path: capturePath(testInfo, '03-compte-rendu-installation') });
		await page.getByTestId('vat-codes-report-close').click();

		const lignes = page.locator('[data-testid^="vat-codes-row-"]');
		await expect(lignes).toHaveCount(31);
		// L'ordre du serveur : genre, puis code octet par octet (les ventes sur `DIMCP`).
		const ordre = await page
			.getByTestId('vat-codes-group-sale')
			.locator('[data-testid^="vat-codes-row-"]')
			.evaluateAll((els) => els.map((e) => e.getAttribute('data-testid')));
		expect(ordre[0]).toBe('vat-codes-row-DIMCP');
		await expect(page.getByTestId('vat-codes-row-TVA')).toBeVisible();
		await expect(page.getByTestId('vat-codes-row-DONS')).toBeVisible();
		// Le chiffre déduit du taux, à la date du jour (303 depuis 2024), et la description.
		await expect(page.getByTestId('vat-codes-form-box-TVA')).toContainText(/\b303\b/);
		await expect(page.getByTestId('vat-codes-description-TVA')).not.toBeEmpty();
		// Story 83-4a (AC-16) : une acquisition, sa dette du jour et sa déduction.
		await expect(page.getByTestId('vat-codes-form-box-APSETRI')).toContainText(/\b383\b/);
		await expect(page.getByTestId('vat-codes-form-box-APSETRI')).toContainText(/\b405\b/);
		await expect(page.getByTestId('vat-codes-form-box-APSETRM')).toContainText(/\b400\b/);
		// Story 81-6 (AC-7) : le libellé de la méthode est celui des réglages, au singulier
		// (`EXPORT` couvre les trois méthodes ; `TVA`, la seule méthode effective).
		await expect(page.getByTestId('vat-codes-row-EXPORT')).toContainText(/Taux forfaitaire(?!s)/);
		await page.screenshot({ path: capturePath(testInfo, '01-liste-des-codes'), fullPage: true });
	});

	// Story 83-4a (AC-12, AC-16) : le dialogue d'une acquisition propose 400 et 405 (le chiffre
	// de sa déduction) et en exige un ; la catégorie est montrée.
	test('une acquisition : 400 et 405 proposés, catégorie montrée', async ({ page }, testInfo) => {
		await ouvrirEcran(page);
		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-kind').selectOption('acquisition');
		await expect(page.getByTestId('vat-codes-field-category')).toBeVisible();
		await expect(page.getByTestId('vat-codes-field-form-box').locator('option')).toHaveCount(2);
		await expect(page.getByTestId('vat-codes-field-form-box')).toHaveValue('400');
		await page.getByTestId('vat-codes-field-form-box').selectOption('405');
		await expect(page.getByTestId('vat-codes-field-form-box')).toHaveValue('405');
		await page.screenshot({ path: capturePath(testInfo, '02-dialogue-acquisition') });
		await page.keyboard.press('Escape');
	});

	test('créer, modifier, refuser un doublon, désactiver, supprimer', async ({ page }) => {
		await ouvrirEcran(page);

		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X0');
		await page.getByTestId('vat-codes-field-label').fill('Vente E2E');
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X0')).toContainText('Vente E2E');

		await page.getByTestId('vat-codes-edit-X0').click();
		await page.getByTestId('vat-codes-field-label').fill('Vente E2E modifiée');
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X0')).toContainText('Vente E2E modifiée');

		// Doublon : refusé par le serveur, son message est montré, rien n'est créé.
		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X0');
		await page.getByTestId('vat-codes-field-label').fill('Doublon');
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-form-error')).toContainText('X0');
		await page.keyboard.press('Escape');
		await expect(page.locator('[data-testid="vat-codes-row-X0"]')).toHaveCount(1);

		// Désactiver : la ligne quitte la liste, revient avec les inactifs.
		await page.getByTestId('vat-codes-toggle-X0').click();
		await expect(page.getByTestId('vat-codes-row-X0')).toBeHidden();
		await page.getByTestId('vat-codes-show-inactive').check();
		await expect(page.getByTestId('vat-codes-row-X0')).toBeVisible();

		// Supprimer, après confirmation.
		await page.getByTestId('vat-codes-delete-X0').click();
		await page.getByTestId('vat-codes-delete-confirm').click();
		await expect(page.getByTestId('vat-codes-row-X0')).toHaveCount(0);
	});

	test('un code employé : champs figés en lecture seule, pas de Supprimer', async ({ page }) => {
		await ouvrirEcran(page);
		const idExport = await idDuCode(page, 'EXPORT');

		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X1');
		await page.getByTestId('vat-codes-field-label').fill('Vente avec équivalence');
		await page.getByTestId('vat-codes-field-kind').selectOption('sale');
		await page.getByTestId('vat-codes-field-category').selectOption('normal');
		// Story 81-1d (AC-4) : l'équivalence se choisit par le sélecteur de code TVA ; `EXPORT`,
		// de genre vente comme `X1`, est parmi les principales, sans dépliage.
		await page.getByTestId('vat-codes-equivalence-flat_rate-vat-code').click();
		await page.getByTestId('vat-codes-equivalence-flat_rate-vat-code-option-EXPORT').click();
		await expect(page.getByTestId('vat-codes-equivalence-flat_rate-vat-code')).toHaveValue(/\(EXPORT · 220\)/);
		await page.getByTestId('vat-codes-save').click();
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X1')).toBeVisible();
		// La valeur envoyée est l'identifiant d'EXPORT, non le texte affiché.
		const ctx = await authedApiContext(page);
		try {
			const codes = (await (await ctx.get('/api/v1/vat-codes?includeInactive=true')).json()) as {
				code: string;
				equivalences: { method: string; equivalentCodeId: number }[];
			}[];
			expect(codes.find((c) => c.code === 'X1')?.equivalences).toEqual([
				{ method: 'flat_rate', equivalentCodeId: idExport },
			]);
		} finally {
			await disposeContextSafe(ctx);
		}

		await expect(page.getByTestId('vat-codes-in-use-EXPORT')).toBeVisible();
		await expect(page.getByTestId('vat-codes-delete-EXPORT')).toHaveCount(0);
		await page.getByTestId('vat-codes-edit-EXPORT').click();
		await expect(page.getByTestId('vat-codes-frozen-reason')).toBeVisible();
		for (const id of [
			'vat-codes-field-kind',
			'vat-codes-field-form-box',
			'vat-codes-method-effective',
			'vat-codes-method-net_tax_rate',
			'vat-codes-method-flat_rate',
		]) {
			await expect(page.getByTestId(id)).toBeDisabled();
		}
		await expect(page.getByTestId('vat-codes-field-label')).toBeEnabled();
		await page.keyboard.press('Escape');
	});

	test('le sélecteur de code : « 405 » trouve les trois IPI*, sous « Autres codes… » pour une vente (Story 81-1d, AC-8)', async ({
		page,
	}, testInfo) => {
		await ouvrirEcran(page);
		// Un code neuf d'impôt préalable de la seule méthode TDFN : l'équivalence de la méthode
		// effective, où vivent les IPI*, s'affiche alors.
		await page.getByTestId('vat-codes-new').click();
		await page.getByTestId('vat-codes-field-code').fill('X2');
		await page.getByTestId('vat-codes-field-label').fill('Impôt préalable TDFN');
		await page.getByTestId('vat-codes-field-kind').selectOption('purchase');
		await page.getByTestId('vat-codes-field-form-box').selectOption('405');
		await page.getByTestId('vat-codes-field-category').selectOption('normal');
		await page.getByTestId('vat-codes-method-net_tax_rate').check();
		await page.getByTestId('vat-codes-method-effective').uncheck();

		const prefixe = 'vat-codes-equivalence-effective-vat-code';
		const champ = page.getByTestId(prefixe);
		const options = page.locator(`[data-testid^="${prefixe}-option-"]`);
		const testIds = () => options.evaluateAll((els) => els.map((e) => e.getAttribute('data-testid')));

		// Ouvert sans recherche : « Aucune », puis l'impôt préalable (genre du code édité).
		await champ.click();
		await expect(page.getByTestId(`${prefixe}-none`)).toBeVisible();
		await expect(page.getByTestId(`${prefixe}-option-IPM`)).toBeVisible();
		await page.screenshot({ path: capturePath(testInfo, '81-1d-01-selecteur-ouvert') });

		// Recherche par chiffre : les trois IPI*, et eux seuls.
		await champ.fill('405');
		await expect(options).toHaveCount(3);
		expect(await testIds()).toEqual(['IPI', 'IPIHEB', 'IPIRED'].map((c) => `${prefixe}-option-${c}`));
		await page.screenshot({ path: capturePath(testInfo, '81-1d-02-recherche-par-chiffre') });

		// Échap, liste ouverte : la liste se ferme, le dialogue reste.
		await page.keyboard.press('Escape');
		await expect(page.locator(`[id="${prefixe}-listbox"]`)).toHaveCount(0);
		await expect(page.getByTestId('vat-codes-dialog')).toBeVisible();

		// Genre vente : les mêmes IPI*, sous « Autres codes… », dépliées d'office ; et, depuis la
		// Story 83-4a, les acquisitions de la famille « investissements » (chiffre de déduction 405).
		await page.getByTestId('vat-codes-field-kind').selectOption('sale');
		await champ.click();
		await champ.fill('405');
		await expect(page.getByTestId(`${prefixe}-others`)).toBeVisible();
		await expect(options).toHaveCount(5);
		expect(await testIds()).toEqual(
			['IPI', 'IPIHEB', 'IPIRED', 'APSETRI', 'APSETRIRED'].map((c) => `${prefixe}-option-${c}`),
		);
		await page.screenshot({ path: capturePath(testInfo, '81-1d-03-autres-codes-deplies') });

		// Échap ferme la liste, puis le dialogue ; rien n'est enregistré.
		await page.keyboard.press('Escape');
		await page.keyboard.press('Escape');
		await expect(page.getByTestId('vat-codes-dialog')).toBeHidden();
		await expect(page.getByTestId('vat-codes-row-X2')).toHaveCount(0);
	});

	test('réinstaller après la suppression de TVA : TVA seul installé, le reste ignoré', async ({
		page,
	}) => {
		await ouvrirEcran(page);
		await page.getByTestId('vat-codes-delete-TVA').click();
		await page.getByTestId('vat-codes-delete-confirm').click();
		await expect(page.getByTestId('vat-codes-row-TVA')).toHaveCount(0);

		await installer(page);
		expect(await nombre(page, 'vat-codes-report-codes-installed')).toBe(1);
		await expect(page.getByTestId('vat-codes-report-codes-installed').locator('dd')).toHaveText(
			'TVA',
		);
		// Les trente autres codes du jeu (trente et un depuis la Story 85-6b1).
		expect(await nombre(page, 'vat-codes-report-codes-skipped')).toBe(30);
		expect(await nombre(page, 'vat-codes-report-rates-installed')).toBe(0);
		expect(await nombre(page, 'vat-codes-report-rates-skipped')).toBe(4);
		await expect(page.getByTestId('vat-codes-report-skip-exists')).toHaveCount(4);
		await expect(page.getByTestId('vat-codes-report-skip-overlap')).toHaveCount(0);
		await page.getByTestId('vat-codes-report-close').click();
		await expect(page.getByTestId('vat-codes-row-TVA')).toBeVisible();
	});

	test('un compte se crée avec le rôle TVA étrangère due (Story 81-1c, AC-17)', async ({
		page,
	}, testInfo) => {
		await login(page);
		await page.goto('/accounts');
		await page.locator('[data-testid="account-create-button"]').click();
		const numero = `2${String(Date.now()).slice(-3)}`;
		await page.fill('#create-number', numero);
		await page.fill('#create-name', 'TVA étrangère E2E');
		await page.getByTestId('account-create-dialog-role').click();
		// Par la valeur de l'entrée, non par son libellé traduit (garde e2e-selecteurs-traduits).
		await page.locator('[role="option"][data-value="ForeignVatPayable"]').click();
		await page.screenshot({ path: capturePath(testInfo, '04-compte-role-tva-etrangere') });
		await page.locator('[data-testid="account-create-dialog-submit"]').click();
		await expect(page.locator(`[data-testid="account-row-${numero}"]`)).toBeVisible();
		const ctx = await authedApiContext(page);
		try {
			const res = await ctx.get('/api/v1/accounts?includeArchived=true');
			expect(res.ok()).toBeTruthy();
			const comptes = (await res.json()) as { number: string; role: string | null }[];
			const cree = comptes.find((c) => c.number === numero);
			expect(cree?.role).toBe('ForeignVatPayable');
		} finally {
			await disposeContextSafe(ctx);
		}
	});

	test('un Comptable est redirigé et ne voit pas la carte', async ({ page }) => {
		const username = await createUser(page, 'Comptable');
		await login(page, username, USER_PASSWORD);
		await page.goto('/settings/vat-codes');
		await expect(page).toHaveURL('/');
		await page.goto('/settings');
		await expect(page.getByTestId('settings-vat-rates-manage-link')).toBeVisible();
		await expect(page.getByTestId('settings-vat-codes-manage-link')).toHaveCount(0);
	});
});
