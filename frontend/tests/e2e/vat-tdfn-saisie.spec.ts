import path from 'node:path';
import { expect, test, type APIRequestContext, type Page, type Route, type TestInfo } from '@playwright/test';
import { authedApiContext, clearAuthStorage, disposeContextSafe, seedTestState } from './helpers/test-state';
import { todayInZurich } from './helpers/api-fixtures';
import { retirerInscriptions } from './helpers/vat-settings';

/**
 * Story 86-3 (AC-17, AC-18) — la saisie en TDFN et les parts des activités, à l'écran :
 *
 * 1. formulaire d'écriture, date de l'année en TDFN : le champ de code d'une ligne au compte de
 *    produit affiche l'équivalent du défaut du compte, le **code d'activité** (« Selon compte,
 *    équivalent pour la méthode : … ») ; l'écriture enregistrée sans taux net porte
 *    l'avertissement `VAT_NET_RATE_MISSING`, affiché en notification (texte nommant l'activité et,
 *    pour l'Administrateur, *Paramètres → TVA → Activités* en texte, sans lien) ;
 * 2. le panneau des parts de *Paramètres → TVA* : l'année en cours affichée, « provisoire »,
 *    marquée « en cours, non comptée » ; puis, réponse de la route **substituée** (trois années
 *    closes d'activités 89/11 et une exportation de 5 : `page.route`, l'écran ne recalcule rien),
 *    l'avertissement de dépassement régulier et les taux à la française (« 6,2 % », « 10 % ») ; la
 *    même réponse sur deux années : aucun avertissement ;
 * 3. une année en méthode effective : la phrase « ne se calculent qu'en TDFN… ».
 *
 * Les trois années closes du point 2 ne sont pas montées par écritures (exercices passés, codes
 * employés que le nettoyage ne retirerait plus) : la route et son calcul sont gardés par
 * `vat_activity_shares_e2e.rs` ; ici, l'écran.
 *
 * Story 86-3b (AC-14, AC-15) — l'activité d'une exportation, second cas : une exportation
 * (vente au chiffre 220) saisie au formulaire en TDFN, l'activité choisie au champ *Activité* ;
 * le panneau des parts la compte à l'activité ; une seconde exportation, posée sans activité
 * (« non ventilées »), se rattache après coup par *Modifier les attributs* (gel des montants du
 * compte de produit, qui offre le dialogue) ; le panneau la compte alors à l'activité.
 */

const ANNEE = Number(todayInZurich().slice(0, 4));
const PREFIXE = 'E2E 86-3';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page) {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

type Compte = { id: number; number: string; version: number };
type Monte = { activite: number; numero: string; codeActivite: number; vente: number; produit: Compte };

async function poster<T>(ctx: APIRequestContext, url: string, data: unknown, quoi: string): Promise<T> {
	const r = await ctx.post(url, { data });
	expect(r.ok(), `${quoi} : ${r.status()} ${await r.text()}`).toBeTruthy();
	return (await r.json()) as T;
}

async function regler(ctx: APIRequestContext, year: number, method: 'net_tax_rate' | 'effective') {
	const r = await ctx.put(`/api/v1/vat-settings/years/${year}`, {
		data: { method, periodicity: 'yearly', consideration: 'agreed', reason: 'Mise en place E2E' },
	});
	expect(r.ok(), `année ${year} ${method} : ${r.status()} ${await r.text()}`).toBeTruthy();
}

/**
 * Inscription dès l'année d'avant `an`, celle-ci en effective, `an` en TDFN ; activité, code, équivalence.
 * `an` vaut l'année en cours par défaut ; la 86-3b passe l'année écoulée.
 */
async function monter(page: Page, an = ANNEE): Promise<Monte> {
	const ctx = await authedApiContext(page);
	try {
		await retirerInscriptions(ctx);
		const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
		expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
		await poster(
			ctx,
			'/api/v1/vat-settings/registrations',
			{ registeredFrom: `${an - 1}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
			'inscription'
		);
		await regler(ctx, an - 1, 'effective');
		await regler(ctx, an, 'net_tax_rate');
		const k = Date.now().toString().slice(-4);
		const numero = String((Date.now() % 90000) + 10000);
		const a = await poster<{ activity: { id: number } }>(
			ctx,
			'/api/v1/vat-activities',
			{ activityNumber: numero, label: `${PREFIXE} Conseil` },
			'activité'
		);
		const act = await poster<{ id: number }>(
			ctx,
			'/api/v1/vat-codes',
			{
				code: `A${k}`,
				label: 'Ventes de conseil',
				kind: 'sale',
				formBox: null,
				rateCategory: 'normal',
				methods: ['net_tax_rate'],
				deductiblePct: '100.00',
				active: true,
				equivalences: [],
				activityId: a.activity.id,
			},
			'code d’activité'
		);
		const vente = await poster<{ id: number }>(
			ctx,
			'/api/v1/vat-codes',
			{
				code: `V${k}`,
				label: 'Ventes au taux normal (effective)',
				kind: 'sale',
				formBox: null,
				rateCategory: 'normal',
				methods: ['effective'],
				deductiblePct: '100.00',
				active: true,
				equivalences: [{ method: 'net_tax_rate', equivalentCodeId: act.id }],
			},
			'code de vente'
		);
		const produit = await poster<Compte>(
			ctx,
			'/api/v1/accounts',
			{ number: `37${k}`, name: `${PREFIXE} Produits`, accountType: 'Revenue', defaultVatCodeId: vente.id },
			'compte de produit'
		);
		return { activite: a.activity.id, numero, codeActivite: act.id, vente: vente.id, produit };
	} finally {
		await disposeContextSafe(ctx);
	}
}

/** Les écritures du cas, contre-passées au nettoyage (une écriture codée ne se supprime pas forcément). */
let ecrituresDuCas: number[] = [];

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
	await login(page);
	const ctx = await authedApiContext(page);
	try {
		for (const e of ecrituresDuCas) {
			const d = await ctx.delete(`/api/v1/journal-entries/${e}`);
			if (!d.ok()) await ctx.post(`/api/v1/journal-entries/${e}/reverse`, { data: {} });
		}
		ecrituresDuCas = [];
		await retirerInscriptions(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await clearAuthStorage(page);
});

/** Une réponse de la route des parts : trois années closes (ou deux, `deux`), et l'année en cours. */
function reponseDesParts(activite: number, numero: string, deux: boolean) {
	const an = (year: number, counted: boolean, provisional: boolean, vide = false) => ({
		year,
		method: 'net_tax_rate',
		provisional,
		counted,
		activitiesTurnover: vide ? '0.00' : '100.00',
		exemptTurnover: vide ? '0.00' : '5.00',
		unallocatedExemptTurnover: vide ? '0.00' : '5.00',
		notificationProcedureTurnover: '0.00',
		total: vide ? '0.00' : '105.00',
	});
	const debut = ANNEE - 3;
	return {
		year: ANNEE,
		method: 'net_tax_rate',
		provisional: true,
		thresholdPct: '10.00',
		periodsBeforeLapse: 3,
		years: [an(debut, !deux, false, deux), an(debut + 1, true, false), an(debut + 2, true, false), an(ANNEE, false, true, true)],
		activities: [
			{
				activityId: activite,
				activityNumber: numero,
				label: `${PREFIXE} Conseil`,
				active: true,
				netRate: { rate: '6.20', method: 'net_tax_rate', ownRate: false },
				shares: [debut, debut + 1, debut + 2, ANNEE].map((year, i) => ({
					year,
					turnover: i === 3 || (deux && i === 0) ? '0.00' : '11.00',
					sharePct: i === 3 || (deux && i === 0) ? null : '10.48',
				})),
			},
		],
		warnings: deux
			? []
			: [
					{
						code: 'VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD',
						activityId: activite,
						firstYear: debut,
						lastYear: debut + 2,
						rateRequiredFrom: ANNEE,
					},
				],
	};
}

test('saisie en TDFN et parts des activités (Story 86-3)', async ({ page }, testInfo) => {
	test.setTimeout(180_000);
	await login(page);
	const m = await monter(page);

	// 1. Le formulaire d'écriture : l'équivalent, le code d'activité, puis l'avertissement.
	await page.goto('/journal-entries');
	await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
	await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
	await page.fill('#entry-date', `${ANNEE}-02-15`);
	const champs = page
		.getByTestId('journal-entry-fields')
		.locator('table input[aria-autocomplete="list"]:not([role="combobox"])');
	await champs.nth(0).fill(m.produit.number);
	await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${m.produit.number}`) }).first().click();
	await page.getByTestId('journal-entry-line-credit-0').fill('108.10');
	await expect(page.getByTestId('journal-entry-line-0-vat-code')).toHaveValue(
		/^Selon compte, équivalent pour la méthode : Ventes de conseil/
	);
	await page.screenshot({ path: capturePath(testInfo, '86-3-01-equivalent-code-d-activite'), fullPage: true });
	await champs.nth(1).fill('1100');
	await page.getByRole('listbox').getByRole('option', { name: /^1100/ }).first().click();
	await page.getByTestId('journal-entry-line-debit-1').fill('108.10');
	await page.fill('#entry-description', `${PREFIXE} vente`);
	const reponse = page.waitForResponse(
		(r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries')
	);
	await page.getByTestId('journal-entry-submit').click();
	const r = await reponse;
	expect(r.status(), await r.text()).toBe(201);
	const ecrite = (await r.json()) as { id: number; warnings?: { code: string }[] };
	ecrituresDuCas.push(ecrite.id);
	expect(ecrite.warnings?.map((w) => w.code)).toEqual(['VAT_NET_RATE_MISSING']);
	const toast = page.locator('[data-sonner-toast]').filter({ hasText: 'pas de taux net' });
	await expect(toast).toBeVisible();
	await expect(toast).toContainText(m.numero);
	await expect(toast).toContainText('Paramètres → TVA → Activités');
	await expect(toast.locator('a')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '86-3-02-taux-net-manquant'), fullPage: true });

	// 2. Le panneau des parts : l'année en cours, provisoire, non comptée.
	await page.goto('/settings/vat');
	const panneau = page.getByTestId('vat-activity-shares-panel');
	await panneau.scrollIntoViewIfNeeded();
	await expect(page.getByTestId('vat-activity-shares-table')).toBeVisible();
	await expect(page.getByTestId('vat-activity-shares-provisional')).toBeVisible();
	await expect(page.getByTestId(`vat-activity-shares-year-${ANNEE}`)).toContainText('en cours, non comptée');
	await expect(page.getByTestId(`vat-activity-shares-row-${m.activite}`)).toContainText('108.10');
	await page.screenshot({ path: capturePath(testInfo, '86-3-03-parts-annee-en-cours'), fullPage: true });

	// Réponse substituée : trois années closes → l'avertissement ; deux → aucun.
	let deux = false;
	await page.route('**/api/v1/vat-activities/shares?**', (route: Route) =>
		route.fulfill({ json: reponseDesParts(m.activite, m.numero, deux) })
	);
	await page.reload();
	const avert = page.getByTestId(`vat-activity-shares-warning-${m.activite}`);
	await expect(avert).toBeVisible();
	const texte = (await avert.textContent()) ?? '';
	expect(texte).toContain(`a dépassé 10 % de votre chiffre d’affaires pendant 3 années civiles de suite (${ANNEE - 3} à ${ANNEE - 1})`);
	expect(texte).toContain(`dès le 1.1.${ANNEE}`);
	expect(texte).not.toContain(String.fromCharCode(0xa0));
	const taux = (await page.getByTestId(`vat-activity-shares-rate-${m.activite}`).textContent()) ?? '';
	expect(taux).toContain('6,2 %');
	await expect(page.getByTestId('vat-activity-shares-unallocated')).toContainText('5.00');
	await page.getByTestId('vat-activity-shares-panel').scrollIntoViewIfNeeded();
	await page.screenshot({ path: capturePath(testInfo, '86-3-04-parts-depassement-regulier'), fullPage: true });
	deux = true;
	await page.reload();
	await expect(page.getByTestId('vat-activity-shares-table')).toBeVisible();
	await expect(page.getByTestId('vat-activity-shares-warnings')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '86-3-05-parts-deux-annees-sans-avertissement'), fullPage: true });
	await page.unroute('**/api/v1/vat-activities/shares?**');

	// 3. L'année d'avant, en méthode effective : la phrase, aucun tableau.
	await page.reload();
	await page.getByTestId('vat-activity-shares-year').selectOption(String(ANNEE - 1));
	await expect(page.getByTestId('vat-activity-shares-not-served')).toContainText(
		'Les parts ne se calculent qu’en TDFN ou au taux forfaitaire.'
	);
	await expect(page.getByTestId('vat-activity-shares-table')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '86-3-06-parts-annee-effective'), fullPage: true });
});

/**
 * Le code d'exportation du jeu suisse (vente au chiffre 220), **épinglé** par son code (passe ciblée P3,
 * M1 : le jeu en porte deux au chiffre 220, et l'ordre de l'API dépendait des specs jouées avant).
 */
async function codeDExportation(ctx: APIRequestContext, date: string): Promise<{ id: number; code: string }> {
	const codes = (await (await ctx.get(`/api/v1/vat-codes?date=${date}`)).json()) as {
		id: number;
		code: string;
		kind: string;
		formBox: number | null;
		active: boolean;
	}[];
	const c = codes.find((x) => x.active && x.code === 'EXPORT' && x.kind === 'sale' && x.formBox === 220);
	expect(c, 'code de vente au chiffre 220 du jeu suisse').toBeTruthy();
	return c!;
}

test('activité d’une exportation : saisie, parts, rattachement après coup (Story 86-3b)', async ({ page }, testInfo) => {
	test.setTimeout(240_000);
	// Story 86-9 (date du jour) : tout dans l'année écoulée, en TDFN, à des dates fixes ; l'année d'avant en
	// effective. Le test tourne chaque jour, 1er janvier compris (il se sautait du 1er au 3 janvier).
	const AN = ANNEE - 1;
	const date = `${AN}-06-10`;
	const borne = `${AN}-06-11`;
	const dateEffective = `${AN - 1}-06-15`;
	await login(page);
	const m = await monter(page, AN);
	const ctx = await authedApiContext(page);
	try {
		const exportation = await codeDExportation(ctx, date);
		const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
		const debiteurs = plan.find((a) => a.number === '1100');
		expect(debiteurs, 'compte 1100 du seed').toBeTruthy();

		// 1. Le formulaire : le champ « Activité » sur la ligne d'exportation, l'activité choisie.
		await page.goto('/journal-entries');
		await page.getByRole('button', { name: /Nouvelle écriture/ }).click();
		await expect(page.getByText(/Saisie d'écriture/)).toBeVisible();
		// Passe ciblée P3 (M1) : le champ dépend du statut de la date exacte et de la liste datée des
		// codes ; les deux lectures sont attendues, puis l'avis TDFN (signe positif de la méthode).
		const statutDeLaDate = page.waitForResponse(
			(r) => r.url().includes(`/api/v1/vat-settings/status?date=${date}`) && r.ok()
		);
		const codesDeLaDate = page.waitForResponse(
			(r) => r.url().includes('/api/v1/vat-codes?') && r.url().includes(`date=${date}`) && r.ok()
		);
		await page.fill('#entry-date', date);
		await Promise.all([statutDeLaDate, codesDeLaDate]);
		await expect(page.getByTestId('journal-entries-vat-notice-net-tax-rate')).toBeVisible();
		const champs = page
			.getByTestId('journal-entry-fields')
			.locator('table input[aria-autocomplete="list"]:not([role="combobox"])');
		await champs.nth(0).fill(m.produit.number);
		await page.getByRole('listbox').getByRole('option', { name: new RegExp(`^${m.produit.number}`) }).first().click();
		await page.getByTestId('journal-entry-line-credit-0').fill('100.00');
		await page.getByTestId('journal-entry-line-0-vat-code').click();
		await page.getByTestId(`journal-entry-line-0-vat-code-option-${exportation.code}`).click();
		const activite = page.getByTestId('journal-entries-vat-line-0-activity');
		await expect(activite).toBeVisible();
		await expect(activite).toHaveValue('');
		await page.screenshot({ path: capturePath(testInfo, '86-3b-01-champ-activite-ferme'), fullPage: true });
		await activite.selectOption(String(m.activite));
		await activite.focus();
		await page.screenshot({ path: capturePath(testInfo, '86-3b-02-champ-activite-choisie'), fullPage: true });
		// Revue de code P1 (M1) : la date passe dans l'année d'avant, en méthode effective —
		// l'activité posée reste affichée, signalée, au lieu de disparaître en restant envoyée.
		// Passe ciblée P2 (M1) : un signe positif de l'année effective — la réponse du statut de la
		// date, `effective` — avant d'asserter le signal, qui ne paraît plus pendant la lecture.
		const statutEffectif = page.waitForResponse(
			(r) => r.url().includes(`/api/v1/vat-settings/status?date=${dateEffective}`) && r.ok()
		);
		// Passe ciblée P4 (L-3) : le signal se juge aussi sur la liste des codes de la date.
		const codesEffectifs = page.waitForResponse(
			(r) => r.url().includes('/api/v1/vat-codes?') && r.url().includes(`date=${dateEffective}`) && r.ok()
		);
		await page.fill('#entry-date', dateEffective);
		await codesEffectifs;
		const lu = (await (await statutEffectif).json()) as { setting?: { method?: string } };
		expect(lu.setting?.method).toBe('effective');
		await expect(page.getByTestId('journal-entries-vat-line-0-activity-not-allowed')).toBeVisible();
		await expect(activite).toHaveValue(String(m.activite));
		await page.screenshot({ path: capturePath(testInfo, '86-3b-06-activite-non-admise'), fullPage: true });
		await page.fill('#entry-date', date);
		await expect(page.getByTestId('journal-entries-vat-notice-net-tax-rate')).toBeVisible();
		await expect(page.getByTestId('journal-entries-vat-line-0-activity-not-allowed')).toHaveCount(0);
		await expect(activite).toHaveValue(String(m.activite));
		await champs.nth(1).fill('1100');
		await page.getByRole('listbox').getByRole('option', { name: /^1100/ }).first().click();
		await page.getByTestId('journal-entry-line-debit-1').fill('100.00');
		await page.fill('#entry-description', `${PREFIXE}b exportation`);
		const reponse = page.waitForResponse(
			(r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/journal-entries')
		);
		await page.getByTestId('journal-entry-submit').click();
		const r = await reponse;
		expect(r.status(), await r.text()).toBe(201);
		const ecrite = (await r.json()) as { id: number; lines: { vat?: { activityId?: number } }[] };
		ecrituresDuCas.push(ecrite.id);
		expect(ecrite.lines[0].vat?.activityId).toBe(m.activite);

		// 2. Une seconde exportation, sans activité : non ventilée au panneau des parts.
		const seconde = await ctx.post('/api/v1/journal-entries', {
			data: {
				entryDate: date,
				journal: 'Ventes',
				description: `${PREFIXE}b exportation facturée`,
				lines: [
					{ accountId: debiteurs!.id, debit: '50.00', credit: '0.00' },
					{ accountId: m.produit.id, debit: '0.00', credit: '50.00', vat: { codeId: exportation.id, role: 'base', group: 1 } },
				],
			},
		});
		expect(seconde.status(), await seconde.text()).toBe(201);
		const ecriture2 = (await seconde.json()) as { id: number; lines: { id: number; vat?: unknown }[] };
		ecrituresDuCas.push(ecriture2.id);
		const ligneExport = ecriture2.lines.find((l) => l.vat !== undefined)!.id;

		await page.goto('/settings/vat');
		await page.getByTestId('vat-activity-shares-panel').scrollIntoViewIfNeeded();
		await page.getByTestId('vat-activity-shares-year').selectOption(String(AN));
		await expect(page.getByTestId(`vat-activity-shares-row-${m.activite}`)).toContainText('100.00');
		await expect(page.getByTestId('vat-activity-shares-unallocated')).toContainText('50.00');
		await page.screenshot({ path: capturePath(testInfo, '86-3b-03-parts-avant-rattachement'), fullPage: true });

		// 3. Rattachement après coup : gel des montants du compte de produit, dialogue des attributs.
		const gel = await ctx.post(`/api/v1/accounts/${m.produit.id}/freeze`, { data: { amountsThrough: borne } });
		expect(gel.status(), await gel.text()).toBe(200);
		try {
			await page.goto(`/journal-entries/${ecriture2.id}`);
			await page.getByTestId('line-attributes-open').click();
			await expect(page.getByTestId('line-attributes-dialog')).toBeVisible();
			const champ = page.getByTestId(`line-attributes-${ligneExport}-activity`);
			await expect(champ).toBeEnabled();
			await champ.selectOption(String(m.activite));
			await page.screenshot({ path: capturePath(testInfo, '86-3b-04-dialogue-attributs-activite'), fullPage: true });
			await page.getByTestId('line-attributes-save').click();
			await expect(page.getByTestId('line-attributes-dialog')).toHaveCount(0);
			const relue = (await (await ctx.get(`/api/v1/journal-entries/${ecriture2.id}`)).json()) as {
				lines: { id: number; vat?: { activityId?: number } }[];
			};
			expect(relue.lines.find((l) => l.id === ligneExport)?.vat?.activityId).toBe(m.activite);
		} finally {
			await ctx.post(`/api/v1/accounts/${m.produit.id}/freeze/release`, {
				data: { amountsThrough: null, motif: 'Fin du test E2E 86-3b' },
			});
		}

		// 4. Le panneau : les deux exportations à l'activité, aucune non ventilée.
		await page.goto('/settings/vat');
		await page.getByTestId('vat-activity-shares-panel').scrollIntoViewIfNeeded();
		await page.getByTestId('vat-activity-shares-year').selectOption(String(AN));
		await expect(page.getByTestId(`vat-activity-shares-row-${m.activite}`)).toContainText('150.00');
		await expect(page.getByTestId('vat-activity-shares-unallocated')).not.toContainText('50.00');
		await page.screenshot({ path: capturePath(testInfo, '86-3b-05-parts-apres-rattachement'), fullPage: true });
	} finally {
		await disposeContextSafe(ctx);
	}
});
