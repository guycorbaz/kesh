/**
 * Story 82-5b (AC-8, E2E) — le code TVA à l'acceptation, de l'écran à l'écriture, par l'API réelle :
 *
 * 1. rapprochement bancaire : une règle vers un compte de produit à défaut « vente au taux
 *    normal » ; la ligne annonce la TVA due ; « Accepter » écrit la ligne de base et la ligne de
 *    TVA, codées (lues par l'API) ; le corps porte le `vatCodeId` du code affiché ;
 * 2. même parcours, « Aucune » choisi : deux lignes, aucun code ; le corps porte `null` ;
 * 3. revue PayPal (compte CHF, CSV d'une ligne) : une règle vers un compte de charge à défaut
 *    « achat au taux normal » (impôt préalable calculé) ; « Aucune » présélectionnée et l'avis
 *    « à comparer à la pièce » ; le code choisi au sélecteur, l'acceptation écrit la base codée et
 *    la ligne d'impôt préalable au compte désigné `VatRecoverable` (corps : le code choisi) ;
 * 4. le même achat au rapprochement, **sans** choix : deux lignes sans code (corps : `null`).
 *
 * Montage par l'API dans chaque cas (base partagée, `workers: 1`) : jeu suisse, comptes de rôle de
 * TVA désignés dans les réglages de facturation (rétablis ensuite), inscription et année 2026 en
 * méthode effective (retirées ensuite), comptes neufs à numéro unique portant le défaut ; le
 * rapprochement accepté est annulé au nettoyage (contre-passation, avant le retrait de
 * l'inscription). **Aucun
 * nom de code écrit en dur** : codes retrouvés par `GET /vat-codes?date=` (genre, catégorie,
 * chiffre). Chaque nettoyage a son `try` ; l'erreur du parcours n'est jamais masquée.
 *
 * Captures (thème clair) : `KESH_E2E_CAPTURES_DIR` s'il est posé, sinon la sortie du test.
 */

import { expect, test, type APIRequestContext, type Page, type TestInfo } from '@playwright/test';
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';
import { seedTestState, clearAuthStorage, authedApiContext, disposeContextSafe } from './helpers/test-state';
import { retirerInscriptions } from './helpers/vat-settings';

const FIXTURE = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fixtures', 'camt053_v04_minimal.xml');
const TEST_IBAN = 'CH4431999123000889012';
/** La date des transactions (relevé de la fixture) : l'année 2026 est inscrite et réglée. */
const DATE = '2026-05-15';
const ANNEE = 2026;

test.beforeAll(async () => {
	await seedTestState('with-company');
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

interface Compte {
	id: number;
	number: string;
	role?: string | null;
	accountType?: string;
	active?: boolean;
	postable?: boolean;
	currency?: string | null;
}
interface Code {
	id: number;
	code: string;
	kind: string;
	rateCategory: string | null;
	formBox: number | null;
	jurisdiction?: string;
}
interface Ligne {
	accountId: number;
	debit: string;
	credit: string;
	vat?: { codeId: number; role: string };
}

async function ok<T>(res: { ok(): boolean; status(): number; text(): Promise<string>; json(): Promise<unknown> }, quoi: string): Promise<T> {
	expect(res.ok(), `${quoi} : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as T;
}

async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	return ok<Compte>(await ctx.post('/api/v1/accounts', { data }), 'création du compte');
}

async function compteDeRole(ctx: APIRequestContext, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

/**
 * Le code suisse de ce genre, de cette catégorie et de ce chiffre **posé** (`null` : chiffre déduit
 * du taux, la vente imposable ordinaire) — jamais par son nom.
 */
async function codeDe(ctx: APIRequestContext, kind: string, rateCategory: string | null, formBox: number | null): Promise<Code> {
	const codes = (await (await ctx.get(`/api/v1/vat-codes?date=${DATE}`)).json()) as Code[];
	const c = codes.find(
		(x) => x.kind === kind && x.rateCategory === rateCategory && (x.jurisdiction ?? 'CH') === 'CH' && x.formBox === formBox,
	);
	expect(c, `code ${kind}/${rateCategory}/${formBox ?? '-'}`).toBeTruthy();
	return c!;
}

interface Montage {
	tvaDue: Compte;
	impot: Compte;
	produit: Compte;
	charge: Compte;
	vente: Code;
	achat: Code;
	unique: string;
}

/** Les réglages de facturation d'avant le premier montage, rétablis à la fin de chaque cas. */
let reglagesAvant: Record<string, unknown> | null = null;

async function monter(ctx: APIRequestContext): Promise<Montage> {
	const unique = `${Date.now()}`.slice(-6);
	await retirerInscriptions(ctx);
	const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
	expect(jeu.ok(), `jeu suisse : ${jeu.status()}`).toBeTruthy();
	const tvaDue = await compteDeRole(ctx, 'VatPayable', { number: '2200', name: 'TVA due', accountType: 'Liability' });
	const impot = await compteDeRole(ctx, 'VatRecoverable', { number: '1170', name: 'Impôt préalable', accountType: 'Asset' });
	const vente = await codeDe(ctx, 'sale', 'normal', null);
	const achat = await codeDe(ctx, 'purchase', 'normal', 400);
	const produit = await creerCompte(ctx, {
		number: `38${unique}`,
		name: `Ventes TVA ${unique}`,
		accountType: 'Revenue',
		defaultVatCodeId: vente.id,
	});
	const charge = await creerCompte(ctx, {
		number: `48${unique}`,
		name: `Achats TVA ${unique}`,
		accountType: 'Expense',
		defaultVatCodeId: achat.id,
	});
	const reglages = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
	reglagesAvant ??= reglages;
	await ok(
		await ctx.put('/api/v1/company/invoice-settings', {
			data: { ...reglages, defaultVatPayableAccountId: tvaDue.id, defaultVatRecoverableAccountId: impot.id },
		}),
		'comptes de TVA désignés',
	);
	await ok(
		await ctx.post('/api/v1/vat-settings/registrations', {
			data: { registeredFrom: `${ANNEE}-01-01`, registeredTo: null, vatNumber: 'CHE-109.322.551' },
		}),
		'inscription',
	);
	await ok(
		await ctx.put(`/api/v1/vat-settings/years/${ANNEE}`, {
			data: {
				method: 'effective',
				periodicity: 'quarterly',
				consideration: 'agreed',
				pricesIncludeVat: false,
				reason: 'Recette E2E 82-5b',
			},
		}),
		'année',
	);
	return { tvaDue, impot, produit, charge, vente, achat, unique };
}

/** Rétablit l'état TVA de la société : inscriptions retirées, désignations d'avant. */
async function demonter(ctx: APIRequestContext): Promise<void> {
	await retirerInscriptions(ctx);
	if (reglagesAvant !== null) {
		const actuels = (await (await ctx.get('/api/v1/company/invoice-settings')).json()) as Record<string, unknown>;
		await ok(
			await ctx.put('/api/v1/company/invoice-settings', {
				data: {
					...actuels,
					defaultVatPayableAccountId: reglagesAvant.defaultVatPayableAccountId ?? null,
					defaultVatRecoverableAccountId: reglagesAvant.defaultVatRecoverableAccountId ?? null,
				},
			}),
			'restauration des comptes désignés',
		);
	}
}

type BankAccount = { id: number; iban: string | null; journalAccountId: number | null } & Record<string, unknown>;

/** Le compte bancaire de test, lié au grand livre ; rend son état d'origine (lien absent) ou `null`. */
async function compteBancaire(ctx: APIRequestContext): Promise<{ id: number; original: BankAccount | null }> {
	const lister = async () => (await (await ctx.get('/api/v1/bank-accounts')).json()) as BankAccount[];
	let ba = (await lister()).find((b) => b.iban === TEST_IBAN);
	if (!ba) {
		await ok(
			await ctx.post('/api/v1/bank-accounts', { data: { bankName: 'UBS Test', iban: TEST_IBAN, qrIban: null, isPrimary: true } }),
			'création du compte bancaire',
		);
		ba = (await lister()).find((b) => b.iban === TEST_IBAN)!;
	}
	if (ba.journalAccountId !== null) return { id: ba.id, original: null };
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as Compte[];
	const liquid = plan.find((a) => a.active && a.postable && a.accountType === 'Asset' && a.number.startsWith('10'));
	expect(liquid, 'un compte de liquidités imputable').toBeTruthy();
	await ok(await ctx.put(`/api/v1/bank-accounts/${ba.id}`, { data: { ...ba, journalAccountId: liquid!.id } }), 'liaison du compte bancaire');
	return { id: ba.id, original: ba };
}

/** Importe un relevé d'une transaction (montant, sens, contrepartie) ; rend l'import et la transaction. */
async function importer(
	ctx: APIRequestContext,
	baId: number,
	unique: string,
	montant: string,
	sens: 'CRDT' | 'DBIT',
	contrepartie: string,
): Promise<{ importId: number; txId: number }> {
	let xml = fs.readFileSync(FIXTURE, 'utf8');
	for (const [from, to] of [
		['STMT-2026-05-001', `TVA-STMT-${unique}`],
		['BANK-TX-42', `TVA-SVCR-${unique}`],
		['E2E-2026-05-001', `TVA-E2E-${unique}`],
		['<Ref>RF18539007547034</Ref>', `<Ref>TVA-REF-${unique}</Ref>`],
		['<Ustrd>Loyer mai 2026</Ustrd>', `<Ustrd>TVA-USTRD-${unique}</Ustrd>`],
		['<Amt Ccy="CHF">1234.56</Amt>\n        <CdtDbtInd>CRDT</CdtDbtInd>', `<Amt Ccy="CHF">${montant}</Amt>\n        <CdtDbtInd>${sens}</CdtDbtInd>`],
		['<Nm>Acme SA</Nm>', `<Nm>${contrepartie}</Nm>`],
	]) {
		expect(xml.includes(from), `fixture : « ${from} » introuvable`).toBeTruthy();
		xml = xml.replace(from, to);
	}
	const imported = await ctx.post('/api/v1/bank-imports', {
		multipart: {
			bankAccountId: baId.toString(),
			file: { name: `tva-${unique}.xml`, mimeType: 'application/xml', buffer: Buffer.from(xml, 'utf8') },
			confirmBalanceMismatch: 'true',
			confirmDuplicateFile: 'true',
		},
	});
	expect(imported.status(), await imported.text()).toBe(201);
	const importId = ((await imported.json()) as { id: number }).id;
	const detail = (await (await ctx.get(`/api/v1/bank-imports/${importId}`)).json()) as { transactions: { id: number }[] };
	return { importId, txId: detail.transactions[0].id };
}

async function regle(ctx: APIRequestContext, unique: string, valeur: string, compte: number, extra: Record<string, unknown> = {}): Promise<number> {
	const r = await ctx.post('/api/v1/reconciliation/rules', {
		data: { label: `E2E 82-5b ${unique}`, matchType: 'counterparty_contains', matchValue: valeur, counterpartyAccountId: compte, ...extra },
	});
	expect(r.status(), await r.text()).toBe(201);
	return ((await r.json()) as { id: number }).id;
}

async function lignesDe(ctx: APIRequestContext, entryId: number): Promise<Ligne[]> {
	return (await ok<{ lines: Ligne[] }>(await ctx.get(`/api/v1/journal-entries/${entryId}`), `écriture ${entryId}`)).lines;
}

/** Supprime la règle (`204`, sans corps) ; lève sur un autre statut. */
async function supprimerRegle(ctx: APIRequestContext, ruleId: number | null): Promise<void> {
	if (ruleId === null) return;
	const res = await ctx.delete(`/api/v1/reconciliation/rules/${ruleId}`);
	if (!res.ok()) throw new Error(`suppression de la règle : statut ${res.status()}`);
}

/**
 * Annule le rapprochement d'une transaction acceptée (contre-passation, revue de code P1, L8) : les
 * écritures 2026 codées ne restent pas seules sur la base partagée — la contre-passation les
 * annule pour toute spec ultérieure qui lirait un décompte de 2026. `null` : rien d'accepté.
 */
async function annulerRapprochement(ctx: APIRequestContext, txId: number | null): Promise<void> {
	if (txId === null) return;
	const res = await ctx.post(`/api/v1/reconciliation/transactions/${txId}/cancel`, { data: {} });
	if (!res.ok()) throw new Error(`annulation du rapprochement : statut ${res.status()} ${await res.text()}`);
}

/** Les nettoyages, chacun dans son `try` ; un échec n'est rapporté que si le parcours a réussi. */
async function nettoyer(etapes: [string, () => Promise<void>][], parcoursReussi: boolean): Promise<void> {
	const echecs: string[] = [];
	for (const [quoi, faire] of etapes) {
		try {
			await faire();
		} catch (e) {
			echecs.push(`${quoi} : ${e instanceof Error ? e.message : String(e)}`);
		}
	}
	if (echecs.length > 0) {
		console.warn(`[reconciliation-vat-rule] nettoyage incomplet : ${echecs.join(' ; ')}`);
		if (parcoursReussi) throw new Error(`nettoyage incomplet : ${echecs.join(' ; ')}`);
	}
}

/** Le parcours du rapprochement bancaire d'une règle ; `choisir` agit sur le sélecteur avant « Accepter ». */
async function parcoursRapprochement(
	page: Page,
	testInfo: TestInfo,
	cas: {
		montant: string;
		sens: 'CRDT' | 'DBIT';
		compte: (m: Montage) => Compte;
		avant?: (page: Page, txId: number, m: Montage) => Promise<void>;
		capture?: string;
		verifier: (body: { proposals: { vatCodeId?: number | null }[] }, lignes: Ligne[], m: Montage) => void;
	},
): Promise<void> {
	await login(page);
	const ctx = await authedApiContext(page);
	let m: Montage | null = null;
	let ruleId: number | null = null;
	let importId: number | null = null;
	let original: BankAccount | null = null;
	let accepteeTx: number | null = null;
	let reussi = false;
	try {
		m = await monter(ctx);
		const ba = await compteBancaire(ctx);
		original = ba.original;
		const valeur = `TvaRegle${m.unique}`;
		ruleId = await regle(ctx, m.unique, valeur, cas.compte(m).id);
		const imp = await importer(ctx, ba.id, m.unique, cas.montant, cas.sens, `Client ${valeur}`);
		importId = imp.importId;

		await page.goto('/reconciliation');
		await page.getByTestId('bank-account-select').selectOption(ba.id.toString());
		const row = page.locator(`[data-testid="reconciliation-row"][data-tx-id="${imp.txId}"]`);
		await expect(row.getByTestId('candidate-rule-badge')).toBeVisible({ timeout: 10000 });
		await expect(row.getByTestId(`reconciliation-vat-${imp.txId}-vat`)).toBeVisible();
		await cas.avant?.(page, imp.txId, m);
		if (cas.capture) await page.screenshot({ path: capturePath(testInfo, cas.capture), fullPage: true });

		await row.getByTestId('tx-checkbox').check();
		const reponse = page.waitForResponse((r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/reconciliation/accept'));
		await page.getByTestId('reconciliation-accept-btn').click();
		const r = await reponse;
		expect(r.status(), await r.text()).toBe(200);
		const corps = r.request().postDataJSON() as { proposals: { vatCodeId?: number | null }[] };
		const res = (await r.json()) as { accepted: { journalEntryId: number }[]; failed: unknown[] };
		if (res.accepted.length > 0) accepteeTx = imp.txId;
		expect(res.failed).toEqual([]);
		cas.verifier(corps, await lignesDe(ctx, res.accepted[0].journalEntryId), m);
		reussi = true;
	} finally {
		await nettoyer(
			[
				['rapprochement', () => annulerRapprochement(ctx, accepteeTx)],
				['règle', () => supprimerRegle(ctx, ruleId)],
				[
					'import',
					async () => {
						if (importId === null) return;
						const res = await ctx.delete(`/api/v1/bank-imports/${importId}`);
						// 409 toléré : l'import peut garder la trace d'une transaction rapprochée puis annulée.
						if (res.status() !== 409 && !res.ok()) throw new Error(`statut ${res.status()}`);
					},
				],
				[
					'lien du compte bancaire',
					async () => {
						if (original === null) return;
						const list = (await (await ctx.get('/api/v1/bank-accounts')).json()) as BankAccount[];
						const actuel = list.find((b) => b.id === original!.id);
						if (actuel) await ok(await ctx.put(`/api/v1/bank-accounts/${original.id}`, { data: { ...actuel, journalAccountId: original.journalAccountId } }), 'restauration du lien');
					},
				],
				['état TVA', () => demonter(ctx)],
				['contexte', () => disposeContextSafe(ctx)],
			],
			reussi,
		);
		await clearAuthStorage(page);
	}
}

test('(1) rapprochement : règle de vente codée — base et TVA due écrites, codées', async ({ page }, testInfo) => {
	await parcoursRapprochement(page, testInfo, {
		montant: '108.10',
		sens: 'CRDT',
		compte: (m) => m.produit,
		capture: '82-5b-rapprochement-regle-codee',
		avant: async (p, txId) => {
			await expect(p.getByTestId(`reconciliation-vat-${txId}-line`).first()).toContainText('dont TVA 8.10 CHF');
			await expect(p.getByTestId(`reconciliation-vat-${txId}-vat-code`)).toHaveValue(/Selon compte/);
		},
		verifier: (corps, lignes, m) => {
			expect(corps.proposals[0].vatCodeId).toBe(m.vente.id);
			const codees = lignes.filter((l) => l.vat?.codeId === m.vente.id);
			expect(codees.map((l) => l.vat!.role).sort()).toEqual(['base', 'tax']);
			const tva = codees.find((l) => l.vat!.role === 'tax')!;
			expect(tva.accountId).toBe(m.tvaDue.id);
			expect(Number(tva.credit)).toBe(8.1);
		},
	});
});

test('(2) rapprochement : « Aucune » choisie — deux lignes, aucun code ; le corps porte null', async ({ page }, testInfo) => {
	await parcoursRapprochement(page, testInfo, {
		montant: '108.10',
		sens: 'CRDT',
		compte: (m) => m.produit,
		capture: '82-5b-rapprochement-aucune',
		avant: async (p, txId) => {
			await p.getByTestId(`reconciliation-vat-${txId}-vat-code`).click();
			await p.getByTestId(`reconciliation-vat-${txId}-vat-code-none`).click();
			await expect(p.getByTestId(`reconciliation-vat-${txId}-line`)).toContainText('Aucun code TVA');
			await expect(p.getByTestId(`reconciliation-vat-${txId}-line`)).not.toContainText('dont TVA');
		},
		verifier: (corps, lignes) => {
			expect(corps.proposals[0]).toHaveProperty('vatCodeId', null);
			expect(lignes).toHaveLength(2);
			expect(lignes.some((l) => l.vat)).toBe(false);
		},
	});
});

test('(4) rapprochement : achat à impôt préalable calculé, sans choix — deux lignes sans code', async ({ page }, testInfo) => {
	await parcoursRapprochement(page, testInfo, {
		montant: '108.10',
		sens: 'DBIT',
		compte: (m) => m.charge,
		capture: '82-5b-rapprochement-achat-a-comparer',
		avant: async (p, txId) => {
			await expect(p.getByTestId(`reconciliation-vat-${txId}-notice`)).toContainText('à comparer à la pièce');
			await expect(p.getByTestId(`reconciliation-vat-${txId}-vat-code`)).toHaveValue('Aucune');
		},
		verifier: (corps, lignes) => {
			expect(corps.proposals[0]).toHaveProperty('vatCodeId', null);
			expect(lignes).toHaveLength(2);
			expect(lignes.some((l) => l.vat)).toBe(false);
		},
	});
});

test('(3) revue PayPal CHF : achat, code choisi au sélecteur — base codée et impôt préalable écrits', async ({ page }, testInfo) => {
	await login(page);
	const ctx = await authedApiContext(page);
	let m: Montage | null = null;
	let ruleId: number | null = null;
	let accepteeTx: number | null = null;
	let reussi = false;
	try {
		m = await monter(ctx);
		const label = `zz-paypal-tva-${m.unique}`;
		const solde = await creerCompte(ctx, { number: `10${m.unique}`, name: `PayPal CHF ${m.unique}`, accountType: 'Asset' });
		const frais = await creerCompte(ctx, { number: `68${m.unique}`, name: `Frais PayPal ${m.unique}`, accountType: 'Expense' });
		await ok(
			await ctx.post('/api/v1/bank-accounts', { data: { bankName: 'PayPal', journalAccountId: solde.id, paypal: { account: label, feeAccountId: frais.id } } }),
			'compte PayPal CHF',
		);
		const fournisseur = `Fournisseur ${m.unique}`;
		ruleId = await regle(ctx, m.unique, fournisseur, m.charge.id, { direction: 'debit' });
		const entete =
			'"Date","Time","TimeZone","Name","Type","Status","Currency","Gross","Fee","Net","From Email Address","To Email Address","Transaction ID","Shipping Address","Address Status","Item Title","Item ID","Shipping and Handling Amount","Insurance Amount","Sales Tax","Option 1 Name","Option 1 Value","Option 2 Name","Option 2 Value","Reference Txn ID","Invoice Number","Custom Number","Quantity","Receipt ID","Balance","Address Line 1","Address Line 2/District/Neighborhood","Town/City","State/Province/Region/County/Territory/Prefecture/Republic","Zip/Postal Code","Country","Contact Phone Number","Subject","Note","Country Code","Balance Impact"';
		const txn = `0TVA${m.unique}0000000`.slice(0, 17);
		const ligne = `"15/05/2026","10:00:00","CET","${fournisseur}","General Payment","Completed","CHF","-108.10","0.00","-108.10","compte@example.invalid","fournisseur@example.invalid","${txn}","","","Licence","","","","","","","","","","","","","","-108.10","","","","","","","","","","","Debit"`;
		await ok(
			await ctx.post('/api/v1/paypal-imports', {
				multipart: { account: label, file: { name: `paypal-${m.unique}.csv`, mimeType: 'text/csv', buffer: Buffer.from(`${entete}\n${ligne}\n`, 'utf8') } },
			}),
			'import du CSV PayPal',
		);

		await page.goto('/reconciliation/paypal');
		await page.getByTestId('paypal-account').selectOption(label);
		const proposition = page.locator('[data-testid^="paypal-proposal-"]', { hasText: fournisseur });
		await expect(proposition).toBeVisible({ timeout: 10000 });
		const txId = Number((await proposition.getAttribute('data-testid'))!.replace('paypal-proposal-', ''));
		const prefixe = `provider-vat-rule-${txId}`;
		await expect(page.getByTestId(`${prefixe}-notice`)).toContainText('à comparer à la pièce');
		await expect(page.getByTestId(`${prefixe}-vat-code`)).toHaveValue('Aucune');
		await page.screenshot({ path: capturePath(testInfo, '82-5b-paypal-achat-a-comparer'), fullPage: true });
		await page.getByTestId(`${prefixe}-vat-code`).click();
		await page.screenshot({ path: capturePath(testInfo, '82-5b-paypal-selecteur-ouvert'), fullPage: true });
		await page.getByTestId(`${prefixe}-vat-code-option-${m.achat.code}`).click();
		await expect(page.getByTestId(`${prefixe}-line`)).toContainText('dont TVA déductible 8.10 CHF');

		await page.getByTestId(`paypal-check-${txId}`).check();
		const reponse = page.waitForResponse((r) => r.request().method() === 'POST' && r.url().endsWith('/api/v1/paypal/accept'));
		await page.getByTestId('paypal-accept').click();
		const r = await reponse;
		expect(r.status(), await r.text()).toBe(200);
		const corps = r.request().postDataJSON() as { proposals: { type: string; vatCodeId?: number | null }[] };
		expect(corps.proposals).toEqual([expect.objectContaining({ type: 'rule', vatCodeId: m.achat.id })]);
		const res = (await r.json()) as { accepted: { journalEntryIds: number[] }[]; failed: unknown[] };
		if (res.accepted.length > 0) accepteeTx = txId;
		expect(res.failed).toEqual([]);
		const lignes = await lignesDe(ctx, res.accepted[0].journalEntryIds[0]);
		const codees = lignes.filter((l) => l.vat?.codeId === m!.achat.id);
		expect(codees.map((l) => l.vat!.role).sort()).toEqual(['base', 'tax']);
		const tva = codees.find((l) => l.vat!.role === 'tax')!;
		expect(tva.accountId).toBe(m.impot.id);
		expect(Number(tva.debit)).toBe(8.1);
		reussi = true;
	} finally {
		await nettoyer(
			[
				['rapprochement', () => annulerRapprochement(ctx, accepteeTx)],
				['règle', () => supprimerRegle(ctx, ruleId)],
				['état TVA', () => demonter(ctx)],
				['contexte', () => disposeContextSafe(ctx)],
			],
			reussi,
		);
		await clearAuthStorage(page);
	}
});
