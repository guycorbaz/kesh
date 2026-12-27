/**
 * Story 9-1 — Tests E2E Playwright pour la page `/reports`.
 *
 * Scénarios :
 *   1. AC #27 + #33 : page chargée + les onglets visibles (Bilan, Compte de résultat,
 *      Balance, Journaux, les deux rapports projet, Balance âgée, Grand livre ;
 *      l'onglet TVA retiré par la Story 83-6, le décompte vit sur `/vat`)
 *   2. AC #28 (T12.1) : génération bilan via UI sur preset `with-company` (sans
 *      écritures → empty-state message attendu, mais le flow Generate→Response
 *      est vérifié end-to-end avec MariaDB up + audit best-effort)
 *   3. AC #34 : axe a11y scan zero violations (état empty + état populé)
 *   4. AC #34 (T12.4) : company sans fiscal_year → sélecteur d'exercice désactivé (55-1a : plus de Générer)
 *      + message i18n `reports-error-no-fiscal-year-available` visible
 *      (preset `with-company-no-fy` — Issue #90). **Exécuté en dernier** car
 *      reseed la DB en état no-fy, incompatible avec les tests précédents.
 *
 * Pré-requis :
 *   - MariaDB up + KESH_TEST_MODE=true.
 *   - Seed `with-company` (1000-4000 comptes + fiscal_year, pas d'écritures).
 *   - Playwright browsers installés (Ubuntu 26.04+ :
 *     PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64).
 */

import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {
	seedTestState,
	clearAuthStorage,
	authedApiContext,
	disposeContextSafe,
} from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { ajouterJoursIso } from './helpers/dates';
import { aucunElement } from './helpers/toasts';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

test('reports page loads with 8 tabs (AC #27 + #33, + Balance âgée 21-7, + Grand livre 24-1, − TVA 83-6)', async ({ page }) => {
	await login(page);
	await page.goto('/reports');

	await expect(page.getByRole('heading', { name: /rapports/i })).toBeVisible();

	// 8 onglets : Bilan, Résultat, Balance, Journaux, Dépenses par projet,
	// Rendement par projet (19-6b), Balance âgée (21-7), + Grand livre (24-1).
	// Story 83-6 : l'onglet TVA (l'ancien rapport par taux) SORT — le décompte vit
	// sur `/vat`.
	//
	// ⚠️ Ce compte est le SEUL garde-fou du dépôt contre un onglet qui
	// disparaîtrait. Il se met à jour en NOMMANT ce qui entre ou sort, jamais en
	// alignant le chiffre sur ce qu'on observe.
	const tabs = page.getByRole('tab');
	await expect(tabs).toHaveCount(8);
	await expect(tabs.filter({ hasText: /^\s*TVA\s*$/ })).toHaveCount(0);
	await capture836(page, '01-rapports-sans-onglet-tva');
});

/** Story 83-6 (AC-4) — capture de recette, hors du dépôt, si `KESH_CAPTURES_DIR` est posé. */
async function capture836(page: Page, nom: string): Promise<void> {
	if (!process.env.KESH_CAPTURES_DIR) return;
	await page.screenshot({ path: `${process.env.KESH_CAPTURES_DIR}/${nom}.png`, fullPage: true });
}

test('Story 83-6 (AC-4) — une ancienne adresse de l’onglet TVA mène au décompte', async ({ page }) => {
	await login(page);
	await page.goto('/reports?tab=vat&fy=1&from=2026-01-01&to=2026-12-31');
	// L'écran du décompte peut écrire sa propre recherche (année, période) : seule la page compte, et
	// aucun paramètre de l'ancienne adresse n'y survit.
	await expect(page).toHaveURL(/\/vat(\?.*)?$/);
	expect(page.url()).not.toContain('tab=');
	expect(page.url()).not.toContain('fy=');
	await page.waitForLoadState('networkidle');
	await capture836(page, '02-ancienne-adresse-menee-au-decompte');
});

test('reports project-expenses tab generates end-to-end (Story 19-6a)', async ({ page }) => {
	await login(page);

	// Crée un projet via API (le sélecteur n'apparaît que si un projet existe).
	const api = await authedApiContext(page);
	const code = `E2E-${Date.now().toString().slice(-6)}`;
	const projRes = await api.post('/api/v1/projects', {
		data: { code, name: 'Projet E2E rapport', parentId: null },
	});
	expect(projRes.ok(), `create project: ${projRes.status()}`).toBeTruthy();

	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	// Bascule sur l'onglet « Dépenses par compte analytique » (Story 36-15, CR #1161).
	await page.getByRole('tab', { name: /dépenses par compte analytique/i }).click();
	await expect(page.getByTestId('project-report-controls')).toBeVisible();

	// Sélectionne le projet créé + mode Exercice (défaut) puis génère.
	await page.getByTestId('project-report-project').selectOption({ label: `${code} — Projet E2E rapport` });
	await page.getByTestId('project-report-generate').click();

	// La vue rend (empty-state attendu — le preset with-company n'a pas d'écritures
	// taguées) sans erreur backend. La vue englobe l'état vide.
	await expect(page.getByTestId('project-expenses-view')).toBeVisible({ timeout: 5000 });
	// Le titre de la vue porte le nouveau nom (Story 36-15, AC-5).
	await expect(page.getByTestId('project-expenses-view').getByRole('heading', { level: 2 })).toHaveText(
		/^Dépenses par compte analytique/i,
	);
	await expect(page.getByTestId('project-expenses-empty')).toBeVisible();
	await aucunElement(page, page.getByRole('alert'), 'aucune alerte attendue');

	await disposeContextSafe(api);
});

test('reports project-return tab generates end-to-end (Story 19-6b)', async ({ page }) => {
	await login(page);

	const api = await authedApiContext(page);
	const code = `RET-${Date.now().toString().slice(-6)}`;
	const projRes = await api.post('/api/v1/projects', {
		data: { code, name: 'Projet rendement E2E', parentId: null },
	});
	expect(projRes.ok(), `create project: ${projRes.status()}`).toBeTruthy();

	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	// Bascule sur l'onglet « Rendement par compte analytique » (Story 36-15, CR #1161).
	await page.getByRole('tab', { name: /rendement par compte analytique/i }).click();
	await expect(page.getByTestId('project-report-controls')).toBeVisible();

	await page.getByTestId('project-report-project').selectOption({ label: `${code} — Projet rendement E2E` });
	await page.getByTestId('project-report-generate').click();

	// La vue rend (empty-state attendu — pas d'écritures taguées) sans erreur.
	await expect(page.getByTestId('project-return-view')).toBeVisible({ timeout: 5000 });
	// Le titre de la vue porte le nouveau nom (Story 36-15, AC-5).
	await expect(page.getByTestId('project-return-view').getByRole('heading', { level: 2 })).toHaveText(
		/^Rendement par compte analytique/i,
	);
	await expect(page.getByTestId('project-return-empty')).toBeVisible();
	await aucunElement(page, page.getByRole('alert'), 'aucune alerte attendue');

	await disposeContextSafe(api);
});

test('reports page generates balance sheet end-to-end (AC #28, T12.1)', async ({ page }) => {
	await login(page);
	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	// L'onglet Bilan est actif par défaut. Le sélecteur d'exercice est populé
	// par +page.ts (preset `with-company` a 1 fiscal_year). Story 55-1a (D16) : plus
	// de *Générer* — le bilan se charge seul à l'ouverture de la page.
	await expect(page.locator('[data-testid="ledger-generate"], [data-testid="project-report-generate"]')).toHaveCount(0);

	// Vérifier que l'onglet Bilan est bien aria-selected (P6 ARIA patches).
	const bilanTab = page.getByRole('tab').first();
	await expect(bilanTab).toHaveAttribute('aria-selected', 'true');

	// Le preset `with-company` ne seed PAS d'écritures comptables → la génération
	// retourne un BalanceSheetDto avec assets:[] liabilities:[] → empty-state
	// message via `isReportEmpty` helper. C'est le chemin success path AC #28
	// (200 OK + DTO valide rendu) même sans données.
	const tabpanel = page.getByRole('tabpanel');
	await expect(tabpanel).toBeVisible();

	// Soit l'empty-state message s'affiche (cas sans écriture, attendu pour
	// `with-company`), soit une réponse non-vide avec des montants suisses.
	// On valide qu'AU MOINS un des deux a lieu (pas d'erreur backend rendue).
	const emptyMsg = page.getByText(/aucune écriture/i);
	const totalActifs = page.getByText(/total actifs/i);
	await expect(emptyMsg.or(totalActifs)).toBeVisible({ timeout: 5000 });
	// Après la réponse (le bilan est rendu) : une lecture avant elle précéderait l'erreur éventuelle.
	await aucunElement(page, page.getByRole('alert'), 'aucune alerte attendue');
});

test('reports page has zero axe a11y violations (empty state)', async ({ page }) => {
	await login(page);
	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	const results = await new AxeBuilder({ page })
		.withTags(['wcag2a', 'wcag2aa'])
		.analyze();
	expect(results.violations).toEqual([]);
});

test('reports page has zero axe a11y violations (populated state)', async ({ page }) => {
	await login(page);
	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	// P24 — scanner aussi l'état rendu (empty-state ou bilan), pas seulement
	// le shell vide. Avec `with-company` (sans écritures), on déclenche
	// l'empty-state via `isReportEmpty` — chargé seul à l'ouverture (Story 55-1a, D16).
	await expect(page.getByText(/aucune écriture|total actifs/i).first()).toBeVisible({ timeout: 5000 });

	const results = await new AxeBuilder({ page })
		.withTags(['wcag2a', 'wcag2aa'])
		.analyze();
	expect(results.violations).toEqual([]);
});

// ============================================================
// Story 21-7 — Balance âgée débiteurs (onglet /reports)
// ============================================================

/** Crée un contact + une facture validée échue (poste ouvert). Retourne le nom du contact. */
async function createOverdueInvoiceViaApi(page: Page, label: string): Promise<string> {
	const ctx = await authedApiContext(page);
	try {
		const name = `${label} ${Date.now().toString().slice(-6)}`;
		const contactRes = await ctx.post('/api/v1/contacts', {
			data: { contactType: 'Entreprise', name, isClient: true, isSupplier: false },
		});
		expect(contactRes.ok(), `create contact: ${contactRes.status()}`).toBeTruthy();
		const contactId = (await contactRes.json()).id as number;
		// Échéance 40 j dans le passe → bucket 31-60 ; poste ouvert (validée, impayée).
		const dueStr = ajouterJoursIso(todayInZurich(), -40);
		const invRes = await ctx.post('/api/v1/invoices', {
			data: {
				contactId,
				date: dueStr,
				dueDate: dueStr,
				lines: [{ description: 'Prestation', quantity: '1', unitPrice: '500.00', vatRate: '0.00' }],
			},
		});
		expect(invRes.ok(), `create invoice: ${invRes.status()}`).toBeTruthy();
		const invoiceId = (await invRes.json()).id as number;
		const valRes = await ctx.post(`/api/v1/invoices/${invoiceId}/validate`);
		expect(valRes.ok(), `validate: ${valRes.status()}`).toBeTruthy();
		return name;
	} finally {
		await disposeContextSafe(ctx);
	}
}

test('reports aged-receivables : génération + drill-down + export CSV (Admin)', async ({ page }) => {
	await login(page);
	const contactName = await createOverdueInvoiceViaApi(page, 'Débiteur âgé');

	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	// Bascule sur l'onglet Balance âgée → contrôles dédiés (pas de sélecteur FY).
	await page.getByRole('tab', { name: /balance âgée/i }).click();
	await expect(page.getByTestId('aged-report-controls')).toBeVisible();
	// L'URL est adressable (?tab=), synchro D-7c.
	await expect(page).toHaveURL(/\?tab=aged-receivables/);

	// Story 55-1a (D16) — chargée à l'arrivée sur l'onglet, sans *Générer*.

	// Le tableau affiche au moins la ligne du débiteur créé + le total général.
	const table = page.getByTestId('aged-receivables-table');
	await expect(table).toBeVisible({ timeout: 5000 });
	await expect(page.getByTestId('aged-receivables-total')).toBeVisible();
	const contactRow = page.getByTestId('aged-receivables-row').filter({ hasText: contactName });
	await expect(contactRow).toBeVisible();
	// Drill-down : le nom du contact est un lien vers la liste filtrée ?contactId=.
	await expect(contactRow.locator('a[href^="/invoices?contactId="]')).toBeVisible();

	// Export CSV visible pour Admin (canManage).
	await expect(page.getByTestId('aged-report-export-csv')).toBeVisible();
});

test('reports aged-receivables : deep-link ?tab= ouvre directement l’onglet', async ({ page }) => {
	await login(page);
	await page.goto('/reports?tab=aged-receivables');
	await page.waitForLoadState('networkidle');
	// L'onglet Balance âgée est actif + ses contrôles dédiés visibles.
	await expect(page.getByRole('tab', { name: /balance âgée/i })).toHaveAttribute(
		'aria-selected',
		'true',
	);
	await expect(page.getByTestId('aged-report-controls')).toBeVisible();
});

test('échéancier : le lien croisé ouvre la balance âgée', async ({ page }) => {
	await login(page);
	await page.goto('/invoices/due-dates');
	await page.getByTestId('due-dates-link-aged').click();
	await expect(page).toHaveURL(/\/reports\?tab=aged-receivables/);
	await expect(page.getByTestId('aged-report-controls')).toBeVisible();
});

// ---------------------------------------------------------------------------
// Story 24-1 — Grand livre
//
// ⚠️ Ce que SEUL un E2E vérifie ici : qu'une valeur traverse réellement la
// frontière HTTP. Vitest teste la construction du payload, les tests Rust la
// validation, et ni l'un ni l'autre ne voit une clé qui disparaît entre les
// deux. Le grand livre a précisément un contrat inhabituel — `from`/`to` et
// AUCUN `fiscalYearId` —, donc c'est le genre de rapport où une clé se perd.
// ---------------------------------------------------------------------------

test('grand livre : une écriture postée réapparaît dans l’extrait de son compte (Story 24-1)', async ({
	page,
}) => {
	await login(page);

	const api = await authedApiContext(page);
	let debitNumber = '';
	try {
		const accRes = await api.get('/api/v1/accounts?includeArchived=false');
		expect(accRes.ok(), `list accounts: ${accRes.status()}`).toBeTruthy();
		const accounts: Array<{ id: number; number: string }> = await accRes.json();
		const debit = accounts.find((a) => /^10[0-9]{2}$/.test(a.number)) ?? accounts[0];
		const credit = accounts.find((a) => /^3[0-9]{3}$/.test(a.number)) ?? accounts[1];
		debitNumber = debit.number;

		const today = todayInZurich();
		const libelle = `Grand livre E2E ${Date.now()}`;
		const entryRes = await api.post('/api/v1/journal-entries', {
			data: {
				entryDate: today,
				journal: 'OD',
				description: libelle,
				lines: [
					{ accountId: debit.id, debit: '1234.50', credit: '0.00' },
					{ accountId: credit.id, debit: '0.00', credit: '1234.50' },
				],
			},
		});
		expect(entryRes.ok(), `create entry: ${entryRes.status()}`).toBeTruthy();

		await page.goto('/reports');
		await page.waitForLoadState('networkidle');
		// ⚠️ L'onglet se cible par son ID, jamais par son libellé : un libellé est
		// traduit, et un sélecteur figé dessus casse à la première relecture de
		// la langue (règle du dépôt, issue #326).
		await page.locator('#reports-tab-general-ledger').click();
		await expect(page.getByTestId('ledger-controls')).toBeVisible();

		// Story 55-2 (AC-11) — l'exercice n'est qu'un raccourci : des dates choisies à la main franchissent la
		// borne, et le rapport reste concordant avec le bilan. Filtré sur un compte, il se charge au choix du
		// compte (D16), sans Générer.
		const year = today.slice(0, 4);
		await page.getByTestId('ledger-from').fill(`${year}-01-01`);
		await page.getByTestId('ledger-to').fill(`${year}-12-31`);
		await page.getByTestId('ledger-account').selectOption(String(debit.id));

		const section = page.getByTestId(`ledger-section-${debit.number}`);
		await expect(section).toBeVisible({ timeout: 5000 });
		await expect(section).toContainText(libelle);
		// Le montant a bien traversé : formaté à la suisse, apostrophe typographique.
		await expect(section).toContainText('1’234.50');
		// Les trois lignes d'encadrement, sans lesquelles ce n'est pas un extrait.
		await expect(page.getByTestId('ledger-opening')).toBeVisible();
		await expect(page.getByTestId('ledger-closing')).toBeVisible();
	} finally {
		await disposeContextSafe(api);
	}

	// Le lien depuis la balance mène à l'extrait de CE compte (AC11) — sans lui,
	// le rapport existe et personne ne le trouve.
	await page.goto('/reports');
	await page.waitForLoadState('networkidle');
	// Story 55-1a (D16) — le clic sur l'onglet charge la balance.
	await page.locator('#reports-tab-trial-balance').click();
	const lien = page.getByRole('link', { name: debitNumber }).first();
	await expect(lien).toBeVisible({ timeout: 5000 });
	// Story 25-5-b (#385) — la balance porte l'ouverture et la clôture, et la
	// ligne calculée du résultat reporté : les champs neufs traversent la frontière.
	const panel = page.getByRole('tabpanel');
	await expect(page.getByTestId('tb-col-opening')).toBeVisible();
	await expect(page.getByTestId('tb-col-closing')).toBeVisible();
	// Six colonnes : la colonne « Solde » (net des mouvements) a disparu.
	await expect(panel.getByRole('columnheader')).toHaveCount(6);
	await expect(page.getByTestId('tb-retained')).toBeVisible();
	await expect(page.getByTestId('tb-opening-check')).toHaveText('✓');
	await lien.click();
	await expect(page).toHaveURL(/tab=general-ledger/);
	await expect(page).toHaveURL(new RegExp(`accountId=`));
	// Le lien porte sa période : l'extrait se génère seul, sans redemander ce
	// que l'URL contenait déjà.
	await expect(page.getByTestId(`ledger-section-${debitNumber}`)).toBeVisible({ timeout: 5000 });
});

test('grand livre : deep-link ?tab= ouvre directement l’onglet (Story 24-1)', async ({ page }) => {
	await login(page);
	await page.goto('/reports?tab=general-ledger');
	await page.waitForLoadState('networkidle');
	await expect(page.locator('#reports-tab-general-ledger')).toHaveAttribute(
		'aria-selected',
		'true',
	);
	await expect(page.getByTestId('ledger-controls')).toBeVisible();
});

test('reports aged-receivables : export CSV absent pour un rôle Consultation', async ({ page }) => {
	await login(page);
	// Créer un user Consultation via API (admin connecté).
	const username = `consult-aged-${Date.now()}`;
	const ctx = await authedApiContext(page);
	try {
		const res = await ctx.post('/api/v1/users', {
			data: { username, password: 'MotDePasse12345', role: 'Consultation' },
		});
		expect(res.ok(), `create user: ${res.status()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
	await page.goto('/login');
	await page.fill('#username', username);
	await page.fill('#password', 'MotDePasse12345');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');

	await page.goto('/reports?tab=aged-receivables');
	await page.waitForLoadState('networkidle');
	// La vue est accessible (tous rôles) mais l'export CSV est masqué (Comptable+).
	await expect(page.getByTestId('aged-report-controls')).toBeVisible();
	await expect(page.getByTestId('aged-report-export-csv')).toHaveCount(0);
});

// Issue #90 — AC #34 / T12.4 : ce test reseed la DB avec `with-company-no-fy`
// et doit donc être exécuté EN DERNIER dans ce fichier. Sinon, les tests
// suivants qui s'attendent à un `with-company` (avec fiscal_year) seedé par
// `beforeAll` verraient un état dérivé (no-fy) et échoueraient en cascade.
test('reports page : sans exercice, sélecteur désactivé et message (AC #34, T12.4 ; 55-1a D16)', async ({
	page,
}) => {
	await seedTestState('with-company-no-fy');
	await login(page);
	await page.goto('/reports');
	await page.waitForLoadState('networkidle');

	// Story 55-1a (D16) — plus de *Générer* : le menu d'exercice est désactivé, rien n'est chargé.
	await expect(page.getByTestId('report-fiscal-year')).toBeDisabled();
	await expect(page.getByText(/aucun exercice comptable disponible/i)).toBeVisible();
});
