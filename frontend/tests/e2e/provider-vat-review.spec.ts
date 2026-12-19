/**
 * Story 82-5b (AC-1, AC-2, AC-4, AC-7) — les états du code TVA dans la revue d'un prestataire,
 * montrés par l'écran réel sur une **revue simulée** (`page.route`) : chaque statut de `vat`
 * (82-5a AC-7) se monte sans devoir reproduire en base sa cause (taux absent, compte non désigné,
 * méthode TDFN, transaction en devise, paiement par carte groupé de Wise…). La revue réelle,
 * l'acceptation réelle et l'écriture sont couvertes par `reconciliation-vat-rule.spec.ts`.
 *
 * Simulés : la liste des comptes bancaires (un compte PayPal et un compte Wise ajoutés à la liste
 * réelle), la revue, l'acceptation (refus et avertissements), les inscriptions TVA, et, selon le
 * cas, la liste des codes (échec) et les comptes du plan (un compte tenu en EUR ajouté). Réels :
 * le jeu suisse, installé par l'API, dont les codes se retrouvent par genre, catégorie et chiffre
 * — **aucun nom de code écrit en dur**.
 *
 * Captures (thème clair) : `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon la sortie du test.
 */

import { expect, test, type APIRequestContext, type Page, type Route, type TestInfo } from '@playwright/test';
import path from 'path';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';

test.beforeAll(async () => {
	await seedTestState('with-company');
});

test.afterEach(async ({ page }) => {
	await clearAuthStorage(page);
});

function capturePath(testInfo: TestInfo, name: string): string {
	const dossier = process.env.KESH_E2E_CAPTURES_DIR;
	return dossier ? path.join(dossier, `${name}.png`) : testInfo.outputPath(`${name}.png`);
}

async function login(page: Page): Promise<void> {
	await page.goto('/login');
	await page.fill('#username', 'admin');
	await page.fill('#password', 'admin123');
	await page.click('button[type="submit"]');
	await expect(page).toHaveURL('/');
}

interface Code {
	id: number;
	code: string;
	label: string;
	kind: string;
	rateCategory: string | null;
	formBox: number | null;
	jurisdiction?: string;
}
interface Compte {
	id: number;
	number: string;
	accountType: string;
	active: boolean;
	postable: boolean;
	currency?: string | null;
	role?: string | null;
}

interface Donnees {
	vente: Code;
	achat: Code;
	horsChamp: Code;
	produit: Compte;
	charge: Compte;
	tvaDue: Compte;
	impot: Compte;
}

const PAYPAL = 'zz-paypal-captures';
const WISE = 'zz-wise-captures';
const EUR_ID = 990010;

/** Les codes et comptes réels qu'utilisent les revues simulées. */
async function donnees(ctx: APIRequestContext): Promise<Donnees> {
	const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
	expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
	const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as Code[];
	const trouver = (pred: (c: Code) => boolean, quoi: string) => {
		const c = codes.find((x) => (x.jurisdiction ?? 'CH') === 'CH' && pred(x));
		expect(c, quoi).toBeTruthy();
		return c!;
	};
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	const premier = (pred: (a: Compte) => boolean, quoi: string) => {
		const a = plan.find((x) => x.active && x.postable && !x.currency && pred(x));
		expect(a, quoi).toBeTruthy();
		return a!;
	};
	return {
		vente: trouver((c) => c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null, 'vente au taux normal'),
		achat: trouver((c) => c.kind === 'purchase' && c.rateCategory === 'normal' && c.formBox === 400, 'achat au taux normal'),
		horsChamp: trouver((c) => c.kind === 'outside', 'hors champ'),
		produit: premier((a) => a.accountType === 'Revenue', 'un compte de produit'),
		charge: premier((a) => a.accountType === 'Expense', 'un compte de charge'),
		tvaDue: premier((a) => a.accountType === 'Liability', 'un compte de passif (TVA due affichée)'),
		impot: premier((a) => a.accountType === 'Asset', 'un compte d’actif (impôt préalable affiché)'),
	};
}

const tx = (id: number, currency = 'CHF', amount = '-108.10', name = `Contrepartie ${id}`) => ({
	id,
	bankAccountId: 990001,
	date: '2026-05-15',
	amount,
	currency,
	providerType: 'General Payment',
	name,
	transactionId: `T${id}`,
	counterpartyEmail: null,
});

const compteBancaire = (id: number, provider: 'paypal' | 'wise', label: string, journalAccountId: number) => ({
	id,
	bankName: provider === 'paypal' ? 'PayPal' : 'Wise',
	description: null,
	iban: null,
	qrIban: null,
	accountKind: 'bank',
	cardLast4: null,
	provider,
	paypal: provider === 'paypal' ? { account: label, feeAccountId: null } : null,
	wise: provider === 'wise' ? { account: label, feeAccountId: null } : null,
	stripe: null,
	isPrimary: false,
	journalAccountId,
	version: 1,
	archived: false,
	closedOn: null,
	currentBalance: null,
	lastTransactionDate: null,
	statementClosingBalance: null,
	statementDate: null,
	ledgerBalanceAtStatement: null,
	statementGap: null,
});

/** Simule les lectures communes : comptes bancaires (+ PayPal, Wise), inscriptions, comptes du plan (+ EUR). */
async function simuler(
	page: Page,
	d: Donnees,
	options: { inscrite: boolean; codesIllisibles?: boolean } = { inscrite: true },
): Promise<void> {
	await page.route('**/api/v1/bank-accounts*', async (route: Route) => {
		if (route.request().method() !== 'GET') return route.continue();
		const reel = (await (await route.fetch()).json()) as unknown[];
		await route.fulfill({
			json: [...reel, compteBancaire(990001, 'paypal', PAYPAL, d.impot.id), compteBancaire(990002, 'wise', WISE, d.impot.id)],
		});
	});
	await page.route('**/api/v1/vat-settings', (route) =>
		route.fulfill({
			json: {
				registrations: options.inscrite
					? [{ id: 1, registeredFrom: '2020-01-01', registeredTo: null, vatNumber: 'CHE109322551', version: 1 }]
					: [],
				years: [],
				rules: {},
			},
		}),
	);
	await page.route('**/api/v1/accounts*', async (route) => {
		if (route.request().method() !== 'GET') return route.continue();
		const reel = (await (await route.fetch()).json()) as Record<string, unknown>[];
		await route.fulfill({
			json: [
				...reel,
				{ ...reel[0], id: EUR_ID, number: '3299', name: 'Ventes en EUR', accountType: 'Revenue', currency: 'EUR', defaultVatCodeId: undefined },
			],
		});
	});
	if (options.codesIllisibles) {
		await page.route('**/api/v1/vat-codes*', (route) => route.fulfill({ status: 500, json: { error: { code: 'INTERNAL_ERROR' } } }));
	}
}

const vue = (code: Code, over: Record<string, unknown> = {}) => ({
	status: 'coded',
	vatCodeId: code.id,
	code: code.code,
	label: code.label,
	source: 'account',
	method: 'effective',
	baseAmount: '100.00',
	category: code.rateCategory ?? undefined,
	...over,
});

async function revuePaypal(page: Page, proposals: unknown[]): Promise<void> {
	await page.route('**/api/v1/paypal/review*', (route) =>
		route.fulfill({ json: { account: PAYPAL, fiscalYearId: 1, proposals, gaps: [], toReview: [] } }),
	);
	await page.goto('/reconciliation/paypal');
	await page.getByTestId('paypal-account').selectOption(PAYPAL);
	await expect(page.getByTestId('paypal-proposals-table')).toBeVisible();
}

const regle = (id: number, counterpartyAccountId: number, extra: Record<string, unknown> = {}) => ({
	type: 'rule',
	bankTransactionId: id,
	ruleId: 1,
	counterpartyAccountId,
	transaction: tx(id),
	...extra,
});

test('société inscrite : chaque statut, le choix, le corps envoyé, le compte rendu des refus et avertissements', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let d: Donnees;
	try {
		d = await donnees(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await simuler(page, d);
	const ligneTva = { accountId: d.tvaDue.id, amount: '8.10', computed: true };
	await revuePaypal(page, [
		regle(1, d.produit.id, { transaction: tx(1, 'CHF', '108.10'), vat: vue(d.vente, { taxLine: ligneTva, role: 'VatPayable' }) }),
		regle(2, d.produit.id, { transaction: tx(2, 'CHF', '108.10'), vat: vue(d.vente, { method: 'net_tax_rate', baseAmount: '108.10' }) }),
		regle(3, d.produit.id, { transaction: tx(3, 'CHF', '108.10'), vat: vue(d.vente, { status: 'rate_missing', baseAmount: undefined, category: 'reduced' }) }),
		regle(4, d.charge.id, {
			vat: vue(d.achat, { taxLine: { ...ligneTva, accountId: d.impot.id }, explicitChoiceRequired: true, role: 'VatRecoverable' }),
		}),
		regle(5, d.charge.id, { vat: vue(d.achat, { status: 'vat_account_missing', baseAmount: undefined, role: 'VatRecoverable' }) }),
		regle(6, d.produit.id, { transaction: tx(6, 'EUR', '100.00'), vat: vue(d.vente, { taxLine: ligneTva, role: 'VatPayable' }) }),
		regle(7, EUR_ID, { transaction: tx(7, 'EUR', '100.00') }),
		{ type: 'fee', bankTransactionId: 8, feeAccountId: d.charge.id, transaction: tx(8, 'CHF', '-2.00') },
		// Story 82-6 (AC-1) : impôt préalable proposé, non choisi, taux absent — l'achat s'écrira sans code.
		regle(9, d.charge.id, {
			vat: vue(d.achat, { status: 'rate_missing', baseAmount: undefined, explicitChoiceRequired: true, role: 'VatRecoverable' }),
		}),
	]);

	// Story 82-6 (AC-1) : l'avis ne dit plus « refusée », il dit que l'achat s'écrit sans code TVA.
	await expect(page.getByTestId('provider-vat-rule-9-notice').first()).toContainText('Aucun taux à cette date');
	await expect(page.getByTestId('provider-vat-rule-9-notice').first()).toContainText('s’écrit sans code TVA');
	await expect(page.getByTestId('provider-vat-rule-9-vat')).not.toContainText('sera refusée');
	await expect(page.getByTestId('provider-vat-rule-9-vat-code')).toHaveValue('Aucune');
	await page.getByTestId('provider-vat-rule-9-vat').screenshot({ path: capturePath(testInfo, '82-6-revue-achat-non-choisi-taux-absent') });

	// Effective : la TVA due annoncée, sans répéter le code (le champ le dit, une fois).
	await expect(page.getByTestId('provider-vat-rule-1-line').first()).toContainText('dont TVA 8.10 CHF');
	await expect(page.getByTestId('provider-vat-rule-1-vat-code')).toHaveValue(/Selon compte/);
	// TDFN : TVA comprise, sans ligne de TVA.
	await expect(page.getByTestId('provider-vat-rule-2-line')).toContainText('TVA comprise, sans ligne de TVA');
	// Taux absent : l'avis, « Aucune » ; compte de TVA non désigné : l'avis du côté, le lieu du réglage.
	await expect(page.getByTestId('provider-vat-rule-3-notice')).toContainText('Aucun taux à cette date');
	await expect(page.getByTestId('provider-vat-rule-5-notice')).toContainText('impôt préalable');
	await expect(page.getByTestId('provider-vat-rule-5-notice')).toContainText('Administration → Facturation');
	// Impôt préalable calculé : « Aucune » présélectionnée, « à comparer à la pièce ».
	await expect(page.getByTestId('provider-vat-rule-4-vat-code')).toHaveValue('Aucune');
	await expect(page.getByTestId('provider-vat-rule-4-notice')).toContainText('à comparer à la pièce');
	// Transaction en EUR sur une contrepartie en CHF : montants « CHF », « au cours du mois ».
	await expect(page.getByTestId('provider-vat-rule-6-vat')).toContainText('CHF');
	await expect(page.getByTestId('provider-vat-rule-6-vat')).toContainText('au cours du mois du paiement');
	// Contrepartie tenue en EUR sans défaut : aucun sélecteur.
	await expect(page.getByTestId('provider-vat-rule-7-vat')).toHaveCount(0);
	// Frais sans code proposé, société inscrite : le sélecteur seul, sur « Aucune ».
	await expect(page.getByTestId('provider-vat-fee-8-vat-code')).toHaveValue('Aucune');
	await page.screenshot({ path: capturePath(testInfo, '82-5b-revue-statuts'), fullPage: true });

	// Le sélecteur ouvert, « Autres codes… » déplié.
	await page.getByTestId('provider-vat-rule-1-vat-code').click();
	await page.getByTestId('provider-vat-rule-1-vat-code-others').click();
	await page.screenshot({ path: capturePath(testInfo, '82-5b-revue-selecteur-autres-codes'), fullPage: true });
	// « Aucune » sur la proposition codée : la ligne ne dit plus « dont TVA ».
	await page.getByTestId('provider-vat-rule-1-vat-code-none').click();
	await expect(page.getByTestId('provider-vat-rule-1-line')).toContainText('Aucun code TVA');
	await expect(page.getByTestId('provider-vat-rule-1-vat')).not.toContainText('dont TVA');
	await page.getByTestId('provider-vat-rule-1-vat').screenshot({ path: capturePath(testInfo, '82-5b-revue-aucune-choisie') });

	// Acceptation simulée : un refus du compte de TVA, un avertissement, le corps envoyé.
	await page.route('**/api/v1/paypal/accept', (route) =>
		route.fulfill({
			json: {
				accepted: [
					{
						type: 'rule',
						bankTransactionIds: [2],
						journalEntryIds: [4242],
						warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '8.15' }],
					},
				],
				failed: [{ bankTransactionId: 5, errorCode: 'CONFIGURATION_REQUIRED', details: { role: 'VatRecoverable', reason: 'not_configured' } }],
			},
		}),
	);
	for (const id of [1, 2, 4, 5, 8]) await page.getByTestId(`paypal-check-${id}`).check();
	const requete = page.waitForRequest((r) => r.method() === 'POST' && r.url().endsWith('/api/v1/paypal/accept'));
	await page.getByTestId('paypal-accept').click();
	const corps = (await requete).postDataJSON() as { proposals: { bankTransactionId: number; vatCodeId?: number | null }[] };
	const envoye = Object.fromEntries(corps.proposals.map((p) => [p.bankTransactionId, p.vatCodeId]));
	expect(envoye).toEqual({ 1: null, 2: d.vente.id, 4: null, 5: d.achat.id, 8: null });
	await expect(page.getByTestId('paypal-accept-failed')).toContainText('Aucun compte d’impôt préalable n’est désigné');
	await expect(page.getByTestId('paypal-accept-warning')).toContainText('Ligne 2');
	await page.getByTestId('paypal-accept-report').screenshot({ path: capturePath(testInfo, '82-5b-revue-compte-rendu-refus') });
});

test('société non inscrite : aucun contrôle neuf ; défaut hors champ montré, choix limité', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let d: Donnees;
	try {
		d = await donnees(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await simuler(page, d, { inscrite: false });
	await revuePaypal(page, [
		regle(11, d.produit.id),
		{ type: 'fee', bankTransactionId: 12, feeAccountId: d.charge.id, transaction: tx(12, 'CHF', '-2.00') },
	]);
	await expect(page.getByTestId('provider-vat-rule-11-vat')).toHaveCount(0);
	await expect(page.getByTestId('provider-vat-fee-12-vat')).toHaveCount(0);
	await page.screenshot({ path: capturePath(testInfo, '82-5b-non-inscrite-sans-controle'), fullPage: true });

	await page.unroute('**/api/v1/paypal/review*');
	await revuePaypal(page, [
		regle(13, d.produit.id, {
			transaction: tx(13, 'CHF', '108.10'),
			vat: vue(d.horsChamp, { method: undefined, baseAmount: '108.10', category: undefined }),
		}),
	]);
	await expect(page.getByTestId('provider-vat-rule-13-line')).toContainText('Sans ligne de TVA');
	await page.getByTestId('provider-vat-rule-13-vat-code').click();
	await expect(page.getByTestId(`provider-vat-rule-13-vat-code-option-${d.vente.code}`)).toHaveCount(0);
	await expect(page.getByTestId(`provider-vat-rule-13-vat-code-option-${d.horsChamp.code}`)).toBeVisible();
	await page.screenshot({ path: capturePath(testInfo, '82-5b-non-inscrite-hors-champ'), fullPage: true });
});

test('liste des codes illisible : la ligne de TVA sans sélecteur, « TVA : nom (CODE) »', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let d: Donnees;
	try {
		d = await donnees(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await simuler(page, d, { inscrite: true, codesIllisibles: true });
	await revuePaypal(page, [
		regle(21, d.produit.id, {
			transaction: tx(21, 'CHF', '108.10'),
			vat: vue(d.vente, { taxLine: { accountId: d.tvaDue.id, amount: '8.10', computed: true }, role: 'VatPayable' }),
		}),
	]);
	await expect(page.getByTestId('provider-vat-rule-21-vat-code')).toHaveCount(0);
	await expect(page.getByTestId('provider-vat-rule-21-line').first()).toContainText(`(${d.vente.code})`);
	await expect(page.getByTestId('provider-vat-rule-21-vat')).not.toContainText(`#${d.vente.id}`);
	await page.screenshot({ path: capturePath(testInfo, '82-5b-codes-illisibles'), fullPage: true });
});

test('Wise, paiement par carte groupé : montants « CHF » sans « au cours du mois », frais sans code', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let d: Donnees;
	try {
		d = await donnees(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await simuler(page, d);
	const principale = tx(31, 'EUR', '-100.00', 'Marchand');
	await page.route('**/api/v1/wise/review*', (route) =>
		route.fulfill({
			json: {
				account: WISE,
				fiscalYearId: 1,
				proposals: [
					{
						type: 'card_group',
						bankTransactionIds: [31, 32],
						ruleId: 1,
						counterpartyAccountId: d.charge.id,
						lines: [principale, { ...tx(32, 'EUR', '-1.00', 'Marchand'), transactionId: 'FEE-T31' }],
						merchantAmount: '97.50',
						transaction: principale,
						vat: vue(d.achat, {
							taxLine: { accountId: d.impot.id, amount: '7.30', computed: true },
							explicitChoiceRequired: true,
							role: 'VatRecoverable',
							baseAmount: '90.20',
						}),
					},
				],
				gaps: [],
				toReview: [],
			},
		}),
	);
	await page.goto('/reconciliation/wise');
	await page.getByTestId('wise-account').selectOption(WISE);
	const ligne = page.getByTestId('provider-vat-card_group-31-vat');
	await expect(ligne).toContainText('CHF');
	await expect(ligne).not.toContainText('au cours du mois');
	await expect(page.getByTestId('provider-vat-card_group-31-group-note')).toContainText('sans code TVA');
	await page.screenshot({ path: capturePath(testInfo, '82-5b-wise-carte-groupee'), fullPage: true });
});

// Story 82-6 (AC-2) : tant que la liste des codes est en vol, la revue n'invite pas à choisir un
// code qui n'est pas encore offert ; à son arrivée, l'invitation revient.
test('liste des codes en vol : aucune invitation à choisir, « la liste des codes se charge »', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let d: Donnees;
	try {
		d = await donnees(ctx);
	} finally {
		await disposeContextSafe(ctx);
	}
	await simuler(page, d);
	// Codes et inscriptions arrivent ensemble : retenir les inscriptions tient la liste en vol.
	let lacher: () => void = () => {};
	const retenue = new Promise<void>((r) => (lacher = r));
	await page.route('**/api/v1/vat-settings', async (route) => {
		await retenue;
		await route.fallback();
	});
	const bloc = page.getByTestId('provider-vat-rule-1-vat');
	// Revue de code P1 (L3) : la requête retenue est relâchée même si une assertion échoue avant.
	try {
		await revuePaypal(page, [
			regle(1, d.charge.id, {
				vat: vue(d.achat, { taxLine: { accountId: d.impot.id, amount: '8.10', computed: true }, explicitChoiceRequired: true, role: 'VatRecoverable' }),
			}),
		]);
		await expect(bloc).toContainText('la liste des codes se charge');
		await expect(bloc).not.toContainText('choisissez ce code');
		await expect(bloc).not.toContainText('rechargez');
		await bloc.screenshot({ path: capturePath(testInfo, '82-6-revue-liste-en-vol') });
	} finally {
		lacher();
	}
	await expect(bloc).toContainText('choisissez ce code pour l’écrire');
	await expect(bloc).not.toContainText('se charge');
});
