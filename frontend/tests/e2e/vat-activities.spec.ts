import path from 'node:path';
import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import { createUser, todayInZurich, USER_PASSWORD } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 86-2 (AC-13 à AC-16) — les activités TVA de *Paramètres → TVA*, sur l'**année de Zurich**
 * (jamais une année écrite en dur), numéro d'activité **tiré de l'horloge** à chaque passage.
 *
 * Montage par l'API : jeu suisse (idempotent), inscription couvrant l'année, année réglée en TDFN
 * **annuel** (seule périodicité admise en TDFN et en méthode effective : l'étape 3 passe l'année en
 * effective sans changer la périodicité).
 *
 * 1. Créer l'activité (fenêtre) → panneau de proposition → état du serveur gardé → *Créer les codes
 *    cochés* → « 1 code créé » ; *Proposer les codes* dit le code pris et « déjà rattaché ».
 * 2. *Codes TVA* : la colonne *Activité* ; désactiver puis réactiver le code, l'activité reste.
 * 3. Taux TDFN de l'année saisi « 7.8 » → « 7,8 % » ; l'année passée en effective (API) : la ligne
 *    porte l'avertissement de méthode ; l'année remise en TDFN. Refus du code technique (T0005).
 * 4. Supprimer l'activité employée → refus, conséquence, *Désactiver plutôt* ; *Annuler* ; puis
 *    *Désactiver* : fenêtre, *Annuler* ne change rien, *Désactiver* la désactive ; *Réactiver*.
 * 5. Un Comptable voit l'activité du code au sélecteur d'une écriture.
 * 6. Audit : `vat_activity.created`, `vat_net_rate.set`.
 *
 * Nettoyage en tête et en fin, dans l'ordre des clés : équivalences posées sur les codes de vente
 * retirées (code relu juste avant), codes d'activité supprimés, taux, activités, années et
 * inscriptions ; la spec échoue si elle ne vide pas tout.
 */

const ANNEE = Number(todayInZurich().slice(0, 4));
const PREFIXE = 'E2E 86-2';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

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

type Activite = { id: number; activityNumber: string; label: string; version: number; active: boolean };
type Code = {
	id: number;
	code: string;
	label: string;
	kind: string;
	formBox: number | null;
	rateCategory: string | null;
	methods: string[];
	deductiblePct: string;
	active: boolean;
	version: number;
	equivalences: { method: string; equivalentCodeId: number }[];
	reverseCharge?: boolean;
	activityId?: number | null;
};

const codes = async (ctx: APIRequestContext) =>
	(await (await ctx.get('/api/v1/vat-codes?includeInactive=true')).json()) as Code[];
const activites = async (ctx: APIRequestContext) =>
	(await (await ctx.get('/api/v1/vat-activities?includeInactive=true')).json()) as Activite[];

/** Retire les activités de la spec et tout ce qui en dépend, puis les années et inscriptions. */
async function nettoyer(ctx: APIRequestContext) {
	const miennes = (await activites(ctx)).filter((a) => a.label.startsWith(PREFIXE));
	const ids = new Set(miennes.map((a) => a.id));
	const deLActivite = (await codes(ctx)).filter((c) => c.activityId != null && ids.has(c.activityId));
	const cibles = new Set(deLActivite.map((c) => c.id));
	// Les équivalences vers ces codes, retirées du code qui les porte (relu, à sa version).
	for (const c of await codes(ctx)) {
		if (!c.equivalences.some((e) => cibles.has(e.equivalentCodeId))) continue;
		const r = await ctx.put(`/api/v1/vat-codes/${c.id}`, {
			data: {
				code: c.code,
				label: c.label,
				kind: c.kind,
				formBox: c.formBox,
				rateCategory: c.rateCategory,
				methods: c.methods,
				deductiblePct: c.deductiblePct,
				active: c.active,
				equivalences: c.equivalences.filter((e) => !cibles.has(e.equivalentCodeId)),
				reverseCharge: c.reverseCharge ?? false,
				activityId: c.activityId ?? null,
				version: c.version,
			},
		});
		expect(r.ok(), `équivalence retirée de ${c.code} : ${r.status()} ${await r.text()}`).toBeTruthy();
	}
	for (const c of (await codes(ctx)).filter((x) => cibles.has(x.id))) {
		const r = await ctx.delete(`/api/v1/vat-codes/${c.id}`, { data: { version: c.version } });
		expect(r.ok(), `code ${c.code} supprimé : ${r.status()} ${await r.text()}`).toBeTruthy();
	}
	for (const a of miennes) {
		const taux = (await (await ctx.get(`/api/v1/vat-activities/${a.id}/net-rates`)).json()) as {
			year: number;
			version: number;
		}[];
		for (const t of taux) {
			const r = await ctx.delete(`/api/v1/vat-activities/${a.id}/net-rates/${t.year}`, { data: { version: t.version } });
			expect(r.ok(), `taux ${t.year} supprimé : ${r.status()}`).toBeTruthy();
		}
		const relue = (await (await ctx.get(`/api/v1/vat-activities/${a.id}`)).json()) as Activite;
		const r = await ctx.delete(`/api/v1/vat-activities/${a.id}`, { data: { version: relue.version } });
		expect(r.ok(), `activité ${a.activityNumber} supprimée : ${r.status()} ${await r.text()}`).toBeTruthy();
	}
	expect((await activites(ctx)).filter((a) => a.label.startsWith(PREFIXE))).toEqual([]);
	await retirerInscriptions(ctx);
}

async function regler(ctx: APIRequestContext, method: 'net_tax_rate' | 'effective') {
	const lu = (await (await ctx.get('/api/v1/vat-settings')).json()) as { years: { year: number; version: number }[] };
	const version = lu.years.find((y) => y.year === ANNEE)?.version;
	const r = await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
		data: {
			method,
			periodicity: 'yearly',
			consideration: 'agreed',
			reason: 'Mise en place E2E',
			...(version === undefined ? {} : { version }),
		},
	});
	expect(r.ok(), `année ${method} : ${r.status()} ${await r.text()}`).toBeTruthy();
}

async function monter(page: Page) {
	const ctx = await authedApiContext(page);
	try {
		await nettoyer(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		const r = await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${ANNEE - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		});
		expect(r.ok(), `inscription : ${r.status()} ${await r.text()}`).toBeTruthy();
		await regler(ctx, 'net_tax_rate');
	} finally {
		await disposeContextSafe(ctx);
	}
}

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		await nettoyer(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

test('activités : création, codes proposés, taux, avertissement, désactivation, sélecteur, audit', async ({
	page,
}, testInfo) => {
	const numero = String((Date.now() % 90000) + 10000);
	const libelle = `${PREFIXE} Conseil ${numero}`;
	await login(page);
	await monter(page);

	await page.goto('/settings/vat');
	const section = page.getByTestId('vat-activities-section');
	await expect(section).toBeVisible();
	await section.scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '86-2-01-section'), fullPage: true });

	// 1. Créer l'activité : fenêtre à deux champs, puis le panneau de proposition sous sa ligne.
	await page.getByTestId('vat-activities-new').click();
	await expect(page.getByTestId('vat-activities-dialog')).toBeVisible();
	await page.getByTestId('vat-activities-number').fill('1234');
	await page.getByTestId('vat-activities-label').fill(libelle);
	await page.getByTestId('vat-activities-dialog-submit').click();
	await expect(page.getByTestId('vat-activities-number-error')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '86-2-02-fenetre-refus-numero'), fullPage: true });
	await page.getByTestId('vat-activities-number').fill(numero);
	await page.screenshot({ path: capturePath(testInfo, '86-2-03-fenetre-creation'), fullPage: true });
	await page.getByTestId('vat-activities-dialog-submit').click();
	const panneau = page.getByTestId('vat-activities-proposal-panel');
	await expect(panneau).toBeVisible();
	const cases = page.getByTestId('vat-activities-proposal-code');
	await expect(cases.first()).toBeChecked();
	const nombre = await cases.count();
	for (let i = 1; i < nombre; i += 1) await expect(cases.nth(i)).not.toBeChecked();
	await page.screenshot({ path: capturePath(testInfo, '86-2-04-proposition'), fullPage: true });
	await page.getByTestId('vat-activities-proposal-submit').click();
	await expect(page.getByTestId('vat-activities-proposal-report')).toContainText('1 code créé.');
	await page.screenshot({ path: capturePath(testInfo, '86-2-05-compte-rendu'), fullPage: true });
	await page.getByTestId('vat-activities-proposal-close').click();

	const ligne = page.locator(`[data-testid="vat-activities-row"][data-activity-number="${numero}"]`);
	await expect(ligne).toBeVisible();
	await ligne.getByTestId('vat-activities-propose').click();
	await expect(page.getByTestId('vat-activities-proposal-code-taken').first()).toBeVisible();
	await expect(page.getByTestId('vat-activities-proposal-existing').first()).toContainText('déjà rattaché');
	await page.screenshot({ path: capturePath(testInfo, '86-2-06-proposition-deja-rattache'), fullPage: true });
	await page.getByTestId('vat-activities-proposal-cancel').click();

	// Le code créé, lu par l'API (son nom vient du serveur).
	const api = await authedApiContext(page);
	let activite: Activite;
	let code: Code;
	try {
		activite = (await activites(api)).find((a) => a.activityNumber === numero)!;
		code = (await codes(api)).find((c) => c.activityId === activite.id)!;
		expect(code, 'code d’activité créé').toBeTruthy();
	} finally {
		await disposeContextSafe(api);
	}

	// 2. Codes TVA : la colonne Activité ; désactiver puis réactiver le code, l'activité reste.
	await page.goto('/settings/vat-codes');
	await expect(page.getByTestId(`vat-codes-activity-${code.code}`)).toContainText(numero);
	await page.screenshot({ path: capturePath(testInfo, '86-2-07-codes-colonne-activite'), fullPage: true });
	await page.getByTestId(`vat-codes-toggle-${code.code}`).click();
	await page.getByTestId('vat-codes-show-inactive').check();
	await page.getByTestId(`vat-codes-toggle-${code.code}`).click();
	await expect(page.getByTestId(`vat-codes-activity-${code.code}`)).toContainText(numero);
	await page.getByTestId(`vat-codes-edit-${code.code}`).click();
	await expect(page.getByTestId('vat-codes-activity-select')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '86-2-08-dialogue-code-activite'), fullPage: true });
	await page.keyboard.press('Escape');

	// 3. Taux TDFN de l'année, puis l'année passée en effective : avertissement de méthode.
	await page.goto('/settings/vat');
	await ligne.getByTestId('vat-activities-add-rate').click();
	const panneauTaux = page.getByTestId('vat-activities-rate-panel');
	await expect(panneauTaux).toBeVisible();
	await expect(page.getByTestId('vat-activities-rate-year')).toHaveValue(String(ANNEE));
	await page.getByTestId('vat-activities-rate-rate').fill('7.8');
	await page.screenshot({ path: capturePath(testInfo, '86-2-09-panneau-taux'), fullPage: true });
	await page.getByTestId('vat-activities-rate-submit').click();
	await expect(panneauTaux).toHaveCount(0);
	const tauxActivite = page.getByTestId(`vat-activities-rates-${activite.id}`);
	await expect(tauxActivite.getByTestId('vat-activities-rate-value')).toHaveText('7,8 %');

	const reglages = await authedApiContext(page);
	try {
		await regler(reglages, 'effective');
	} finally {
		await disposeContextSafe(reglages);
	}
	await page.reload();
	await expect(
		tauxActivite.locator('[data-testid="vat-activities-rate-warning"][data-code="VAT_NET_RATE_METHOD_MISMATCH"]'),
	).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '86-2-10-liste-avertissement-methode'), fullPage: true });
	// Modifier le taux : l'enregistrement passe, l'étape d'information montre l'avertissement.
	await tauxActivite.getByTestId('vat-activities-rate-edit').click();
	await page.getByTestId('vat-activities-rate-submit').click();
	await expect(page.getByTestId('vat-activities-rate-info')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '86-2-11-etape-avertissement'), fullPage: true });
	await page.getByTestId('vat-activities-rate-info-close').click();
	const retour = await authedApiContext(page);
	try {
		await regler(retour, 'net_tax_rate');
		// Le code technique impose le taux de la norme : le refus dit le taux attendu.
		const t = await retour.post('/api/v1/vat-activities', { data: { activityNumber: 'T0005', label: `${PREFIXE} Technique` } });
		expect(t.ok(), `activité technique : ${t.status()} ${await t.text()}`).toBeTruthy();
		// Revue de code P2 (MEDIUM-1) : un libellé de 128 caractères passe à la ligne, les actions de
		// sa ligne restent dans la vue.
		// Revue de code P4 (M1) : un libellé de 128 caractères dont la fin (119 caractères) est sans espace.
		const long = `${PREFIXE} ${'CommerceDeDetail'.repeat(8)}`.slice(0, 128);
		const l = await retour.post('/api/v1/vat-activities', {
			data: { activityNumber: String((Date.now() % 90000) + 10000).replace(/^./, '9'), label: long },
		});
		expect(l.ok(), `activité au libellé long : ${l.status()} ${await l.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(retour);
	}
	await page.reload();
	const ligneLongue = page.locator('[data-testid="vat-activities-row"]').filter({ hasText: 'CommerceDeDetail' });
	await ligneLongue.scrollIntoViewIfNeeded();
	await expect(ligneLongue.getByTestId('vat-activities-propose')).toBeInViewport();
	// Le tableau des activités ne défile pas horizontalement : il tient dans sa carte.
	const conteneur = page.getByTestId('vat-activities-table').locator('xpath=..');
	const [large, visible] = await conteneur.evaluate((e) => [e.scrollWidth, e.clientWidth]);
	expect(large, 'tableau des activités sans défilement horizontal').toBeLessThanOrEqual(visible + 1);
	// Revue de code P3 (L4), refait à la P4 (L2) : le sous-tableau des taux tient dans la carte de la
	// section. Mesuré par les bords, non par le défilement de son conteneur : un sous-tableau trop
	// large élargit le tableau qui le contient au lieu de défiler (mutation de la P4, restée verte
	// avec la mesure du défilement).
	const carte = await page.getByTestId('vat-activities-section').boundingBox();
	const sousTableau = await tauxActivite.boundingBox();
	expect(
		sousTableau!.x + sousTableau!.width,
		'sous-tableau des taux dans la carte de la section',
	).toBeLessThanOrEqual(carte!.x + carte!.width + 1);
	await page.screenshot({ path: capturePath(testInfo, '86-2-18-libelle-long'), fullPage: true });
	const technique = page.locator('[data-testid="vat-activities-row"][data-activity-number="T0005"]');
	await technique.getByTestId('vat-activities-add-rate').click();
	await page.getByTestId('vat-activities-rate-rate').fill('7.8');
	await page.getByTestId('vat-activities-rate-submit').click();
	await expect(page.getByTestId('vat-activities-rate-rate-error')).toContainText('3 %');
	await page.screenshot({ path: capturePath(testInfo, '86-2-12-refus-code-technique'), fullPage: true });
	await page.getByTestId('vat-activities-rate-cancel').click();

	// 4. Supprimer l'activité employée : refus, conséquence, Désactiver plutôt (non cliqué).
	await ligne.getByTestId('vat-activities-delete').click();
	await page.getByTestId('vat-activities-delete-confirm-submit').click();
	await expect(page.getByTestId('vat-activities-deactivate-instead')).toBeVisible();
	await expect(page.getByTestId('vat-activities-deactivate-confirm-body')).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '86-2-13-refus-suppression'), fullPage: true });
	await page.getByTestId('vat-activities-window-cancel').click();
	// Désactiver : la fenêtre ; Annuler ne change rien ; Désactiver la désactive.
	await ligne.getByTestId('vat-activities-deactivate').click();
	const fenetre = page.getByTestId('vat-activities-deactivate-confirm');
	await expect(fenetre).toBeVisible();
	await expect(page.getByTestId('vat-activities-deactivate-confirm-body')).toContainText('restent actifs');
	await page.screenshot({ path: capturePath(testInfo, '86-2-14-confirmation-desactivation'), fullPage: true });
	await page.getByTestId('vat-activities-window-cancel').click();
	await expect(fenetre).toHaveCount(0);
	await expect(ligne.getByTestId('vat-activities-deactivate')).toBeVisible();
	await ligne.getByTestId('vat-activities-deactivate').click();
	await page.getByTestId('vat-activities-deactivate-confirm-submit').click();
	await expect(page.getByText(`Activité ${numero} ${libelle} désactivée.`)).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '86-2-15-avis-desactivation'), fullPage: true });
	await page.getByTestId('vat-activities-show-inactive').check();
	await expect(ligne.getByTestId('vat-activities-propose')).toBeDisabled();
	await ligne.getByTestId('vat-activities-propose-wrapper').hover();
	await page.screenshot({ path: capturePath(testInfo, '86-2-16-proposer-desactive'), fullPage: true });
	await ligne.getByTestId('vat-activities-reactivate').click();
	await expect(ligne.getByTestId('vat-activities-deactivate')).toBeVisible();
	await expect(page.getByTestId('vat-activities-deactivate-confirm')).toHaveCount(0);

	// 6. Audit.
	const audit = await authedApiContext(page);
	let produit: string;
	try {
		const plan = (await (await audit.get('/api/v1/accounts')).json()) as {
			number: string;
			accountType: string;
			active: boolean;
			postable: boolean;
			currency?: string;
		}[];
		produit = plan.find((x) => x.accountType === 'Revenue' && x.active && x.postable && !x.currency)!.number;
		const a = await audit.get(`/api/v1/audit-log?entityType=vat_activity&entityId=${activite.id}`);
		expect(((await a.json()).items as { action: string }[]).map((i) => i.action)).toContain('vat_activity.created');
		const t = await audit.get('/api/v1/audit-log?entityType=vat_net_rate');
		expect(((await t.json()).items as { action: string }[]).map((i) => i.action)).toContain('vat_net_rate.set');
	} finally {
		await disposeContextSafe(audit);
	}

	// 5. Un Comptable : la page des réglages lui est fermée ; le sélecteur d'une écriture nomme
	// l'activité du code.
	const comptable = await createUser(page, 'Comptable');
	await clearAuthStorage(page);
	await login(page, comptable, USER_PASSWORD);
	await page.goto('/settings/vat');
	await expect(page).toHaveURL('/');
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
	// Le compte de produit de la ligne : champ de compte (non le sélecteur de code, combobox).
	const champCompte = page
		.getByTestId('journal-entry-fields')
		.locator('table input[aria-autocomplete="list"]:not([role="combobox"])')
		.first();
	await champCompte.fill(produit);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${produit}`) }).first().click();
	const champCode = page.getByTestId('journal-entry-line-0-vat-code');
	await champCode.click();
	await champCode.fill(numero);
	const option = page.getByTestId(`journal-entry-line-0-vat-code-option-${code.code}`);
	await expect(option).toContainText(`act. ${numero}`);
	await page.screenshot({ path: capturePath(testInfo, '86-2-17-selecteur-activite'), fullPage: true });
});
