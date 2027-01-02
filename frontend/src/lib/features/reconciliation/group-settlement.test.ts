// Story 43-3 (#823, D2 bis, D3) — les grandeurs du règlement groupé, en entiers de 1/10 000.
//
// Le tableau des six cas de `kesh-gate-logs/e43/decision-difference.md` fait foi : il est
// recopié ici EN DUR (une table calculée par le module serait verte par construction).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import {
	reasonWithoutFinalPeriod,
	NO_CHOICE,
	candidateNumber,
	decompose,
	displayDue,
	effectiveDifferenceAccount,
	enoughInvoices,
	gapTreatment,
	paymentDateOf,
	settleKeepingRest,
	settleWithLoss,
	writeOffAfterPayment,
	formatSignedUnits,
	formatUnits,
	gapOf,
	gapSense,
	parseUnits,
	prefillAccount,
	selectAccount,
	submitBlock,
	submitBlocks,
	type SubmitInput,
} from './group-settlement';

function account(id: number, over: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id,
		companyId: 1,
		number: String(id),
		name: `Compte ${id}`,
		accountType: 'Expense',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over,
	};
}

const mocks = vi.hoisted(() => ({
	getInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	writeOffInvoice: vi.fn(),
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoice: mocks.getInvoice,
	settleInvoice: mocks.settleInvoice,
	writeOffInvoice: mocks.writeOffInvoice,
}));
vi.mock('./reconciliation.api', () => ({
	getLinkCandidates: mocks.getLinkCandidates,
	linkTransaction: mocks.linkTransaction,
}));

/** Banque 1020 (identifiant 1020), arrondi 6960, frais bancaires 6940, archivé 6941, groupe 6900. */
const ACCOUNTS = [
	account(1020, { accountType: 'Asset' }),
	account(6960),
	account(6940),
	account(6941, { active: false }),
	account(6900, { postable: false }),
];
const BANK = 1020;

describe('parseUnits / formatUnits', () => {
	it('lit deux et quatre décimales, signe compris', () => {
		expect(parseUnits('1250.00')).toBe(12_500_000n);
		expect(parseUnits('-1250.00')).toBe(-12_500_000n);
		expect(parseUnits('10.0050')).toBe(100_050n);
		expect(parseUnits('0.5')).toBe(5_000n);
		expect(parseUnits('7')).toBe(70_000n);
	});

	it('refuse plus de quatre décimales et toute autre forme', () => {
		expect(parseUnits('1.23456')).toBeNull();
		expect(parseUnits('1,25')).toBeNull();
		expect(parseUnits("1'250.00")).toBeNull();
		expect(parseUnits('')).toBeNull();
		expect(parseUnits(null)).toBeNull();
		expect(parseUnits('abc')).toBeNull();
	});

	// La mutation « Number au lieu des entiers » fait rougir ce test : 0.1 + 0.2 = 0.30000000000000004.
	it('0.10 + 0.20 vaut exactement 0.30', () => {
		const a = parseUnits('0.10');
		const b = parseUnits('0.20');
		expect(a !== null && b !== null && a + b === parseUnits('0.30')).toBe(true);
		const dec = decompose('0.30', ['0.10', '0.20']);
		expect(dec?.difference).toBe(0n);
		expect(dec?.gap).toBe(0n);
		expect(dec?.rounding).toBe(0n);
	});

	it('met en forme au centime et au brut', () => {
		expect(formatUnits(12_500_000n)).toBe('1250.00');
		expect(formatUnits(-4_000n)).toBe('-0.40');
		expect(formatUnits(100_050n, 4)).toBe('10.0050');
		expect(formatUnits(-50n, 4)).toBe('-0.0050');
		expect(formatSignedUnits(50n)).toBe('+0.0050');
		expect(formatSignedUnits(-49n)).toBe('-0.0049');
		expect(formatSignedUnits(0n)).toBe('0.0000');
	});

	it('affiche un reste dû au brut s’il porte une fraction de centime, au centime sinon', () => {
		expect(displayDue('500.0000')).toBe('500.00');
		expect(displayDue('10.0050')).toBe('10.0050');
		expect(displayDue('300.00')).toBe('300.00');
	});
});

describe('décomposition de l’écart — le tableau de decision-difference.md (C-43-25)', () => {
	// [cas, montant, restes bruts, e attendu (texte au centime), r attendu (texte brut), compte demandé]
	const SIX: [string, string, string[], string, string, boolean][] = [
		['2 × 10.0050 payés 20.01', '20.01', ['10.0050', '10.0050'], '0.00', '0.0000', false],
		['2 × 10.0050 payés 20.02', '20.02', ['10.0050', '10.0050'], '0.01', '0.0000', true],
		['500.00 + 300.00 payés 799.99', '799.99', ['500.0000', '300.0000'], '-0.01', '0.0000', true],
		['3 × 10.0050 payés 30.06', '30.06', ['10.0050', '10.0050', '10.0050'], '0.05', '-0.0050', true],
		['10.0049 + 10.0000 payés 20.00', '20.00', ['10.0049', '10.0000'], '0.00', '-0.0049', false],
		['10.0050 + 10.0000 payés 20.00', '20.00', ['10.0050', '10.0000'], '-0.01', '+0.0050', true],
	];

	it.each(SIX)('%s → e, r et compte demandé', (_cas, montant, restes, e, r, compte) => {
		const dec = decompose(montant, restes);
		expect(dec).not.toBeNull();
		if (!dec) return;
		expect(formatUnits(dec.gap)).toBe(e);
		expect(formatSignedUnits(dec.rounding)).toBe(r);
		expect(dec.difference).toBe(dec.gap + dec.rounding);
		// Compte demandé : dès que e ≠ 0, et seulement alors (plafond large, compte d'arrondi désigné).
		const block = submitBlock({
			count: restes.length,
			decomposition: dec,
			maxDifference: '5.00',
			roundingDesignated: true,
			differenceAccountId: null,
		});
		expect(block === 'account-required').toBe(compte);
		if (!compte) expect(block).toBeNull();
	});

	it('un débit se calcule sur la valeur absolue du montant', () => {
		const dec = decompose('-799.60', ['500.00', '300.00']);
		expect(dec && formatUnits(dec.gap)).toBe('-0.40');
	});

	it('demi-centime arrondi en s’éloignant de zéro, des deux côtés', () => {
		expect(gapOf(50n)).toBe(100n);
		expect(gapOf(-50n)).toBe(-100n);
		expect(gapOf(49n)).toBe(0n);
		expect(gapOf(-49n)).toBe(0n);
		expect(gapOf(150n)).toBe(200n);
	});

	it('un montant illisible ne se décompose pas', () => {
		expect(decompose('abc', ['1.00'])).toBeNull();
		expect(decompose('1.00', ['1.00001'])).toBeNull();
	});
});

// Story 67-1b (#401, AC 7) — l'excédent d'un groupe client va d'abord aux frais de rappel non
// encaissés, dans l'ordre des identifiants ; seul le reste est l'écart. Cas écrits à la main
// (règle du serveur, `docs/api-external.md`, « Les frais de rappel du groupe »).
describe('décomposition — frais de rappel du groupe (67-1b)', () => {
	const ctx = (dec: ReturnType<typeof decompose>, max = '5.00') =>
		submitBlocks({
			count: 2,
			decomposition: dec,
			maxDifference: max,
			roundingDesignated: true,
			differenceAccountId: null,
		});

	it('(a) payé exactement Σ R + frais : écart 0, frais posés, aucun compte (mutation : frais ignorés)', () => {
		const dec = decompose('830.00', ['500.0000', '300.0000'], [
			{ invoiceId: 12, unpaidReminderFees: '10.00' },
			{ invoiceId: 15, unpaidReminderFees: '20.00' },
		]);
		expect(dec && formatUnits(dec.fees)).toBe('30.00');
		expect(dec?.gap).toBe(0n);
		expect(dec?.rounding).toBe(0n);
		expect(ctx(dec)).toEqual([]);
	});

	it('(b) payé Σ R + frais + 0.40 : les frais, puis l’écart 0.40 seul au plafond', () => {
		const dec = decompose('830.40', ['500.0000', '300.0000'], [
			{ invoiceId: 12, unpaidReminderFees: '10.00' },
			{ invoiceId: 15, unpaidReminderFees: '20.00' },
		]);
		expect(dec && formatUnits(dec.fees)).toBe('30.00');
		expect(dec && formatUnits(dec.gap)).toBe('0.40');
		expect(ctx(dec)).toEqual(['account-required']);
	});

	it('(c) payé Σ R + 20 pour 3.00 de frais : frais 3.00, écart 17.00 refusé au plafond 5.00', () => {
		const dec = decompose('820.00', ['500.0000', '300.0000'], [
			{ invoiceId: 12, unpaidReminderFees: '3.00' },
			{ invoiceId: 15, unpaidReminderFees: '0.00' },
		]);
		expect(dec && formatUnits(dec.fees)).toBe('3.00');
		expect(dec && formatUnits(dec.gap)).toBe('17.00');
		expect(ctx(dec)).toEqual(['gap-too-large']);
	});

	it('(d) frais répartis sur deux factures dans l’ordre des identifiants, chacune à concurrence de ses frais', () => {
		// Excédent 25.00 pour 20.00 + 20.00 de frais : la 12 d'abord (20.00), puis la 15 (5.00),
		// même listées dans l'autre ordre.
		const dec = decompose('825.00', ['300.0000', '500.0000'], [
			{ invoiceId: 15, unpaidReminderFees: '20.00' },
			{ invoiceId: 12, unpaidReminderFees: '20.00' },
		]);
		expect(dec?.feesByInvoice.get(12)).toBe(200_000n);
		expect(dec?.feesByInvoice.get(15)).toBe(50_000n);
		expect(dec?.gap).toBe(0n);
	});

	it('(e) restes à quatre décimales : l’excédent arrondi une fois, le reste sous le centime à l’arrondi', () => {
		// 2 × 10.004, 20.00 de frais, payés 40.00 : excédent 19.992 → 19.99 de frais ; d = 0.002.
		const dec = decompose('40.00', ['10.0040', '10.0040'], [
			{ invoiceId: 1, unpaidReminderFees: '20.00' },
			{ invoiceId: 2, unpaidReminderFees: '0.00' },
		]);
		expect(dec && formatUnits(dec.fees)).toBe('19.99');
		expect(dec?.gap).toBe(0n);
		expect(dec && formatSignedUnits(dec.rounding)).toBe('+0.0020');
		// Cas inverse : 2 × 10.006 payés 40.02 → frais 20.00, écart 0.01, arrondi −0.0020.
		const inv = decompose('40.02', ['10.0060', '10.0060'], [
			{ invoiceId: 1, unpaidReminderFees: '20.00' },
			{ invoiceId: 2, unpaidReminderFees: '0.00' },
		]);
		expect(inv && formatUnits(inv.fees)).toBe('20.00');
		expect(inv && formatUnits(inv.gap)).toBe('0.01');
		expect(inv && formatSignedUnits(inv.rounding)).toBe('-0.0020');
	});

	it('(f) un seul `unpaidReminderFees` illisible : rien ne se décompose', () => {
		expect(
			decompose('830.00', ['500.0000', '300.0000'], [
				{ invoiceId: 12, unpaidReminderFees: '10.00' },
				{ invoiceId: 15, unpaidReminderFees: 'dix' },
			]),
		).toBeNull();
	});

	it('payé au plus Σ R : aucun frais, l’écart comme avant', () => {
		const dec = decompose('799.60', ['500.0000', '300.0000'], [
			{ invoiceId: 12, unpaidReminderFees: '10.00' },
		]);
		expect(dec?.fees).toBe(0n);
		expect(dec && formatUnits(dec.gap)).toBe('-0.40');
	});
});

describe('Enregistrer — ce qui le retient (D3)', () => {
	function input(over: Partial<SubmitInput>): SubmitInput {
		return {
			count: 2,
			decomposition: decompose('799.60', ['500.00', '300.00']),
			maxDifference: '5.00',
			roundingDesignated: true,
			differenceAccountId: 6940,
			...over,
		};
	}

	it('aucune facture → « au moins deux » ; une seule : selon son écart (101-9b)', () => {
		expect(submitBlock(input({ count: 0 }))).toBe('too-few');
		// Une facture seule, écart dans le plafond : un compte suffit (Story 101-9b).
		expect(submitBlock(input({ count: 1 }))).toBeNull();
		expect(submitBlock(input({ count: 1, differenceAccountId: null }))).toBe('account-required');
	});

	// Revue P1 (A M-1, E-M1) : une cause n'en masque aucune autre ; sous deux factures, le compte
	// n'est pas demandé.
	it('toutes les causes : moins de deux factures n’efface pas le plafond, ni l’arrondi', () => {
		const grand = decompose('293.60', []);
		expect(submitBlocks(input({ count: 0, decomposition: grand }))).toEqual(['too-few', 'gap-too-large']);
		// Une pièce sans écart (ou au-delà du plafond) : seulement « assez de factures ».
		const exact1 = decompose('800.00', ['800.00']);
		expect(submitBlocks(input({ count: 1, decomposition: exact1, differenceAccountId: null }))).toEqual(['too-few']);
		const grand1 = decompose('793.00', ['800.00']);
		expect(submitBlocks(input({ count: 1, decomposition: grand1 }))).toEqual(['too-few']);
		const arrondiEtGrand = decompose('26.00', ['10.0049', '10.0000']);
		expect(
			submitBlocks(input({ decomposition: arrondiEtGrand, roundingDesignated: false })),
		).toEqual(['rounding-not-configured', 'gap-too-large']);
		expect(submitBlocks(input({}))).toEqual([]);
	});

	it('écart dans le plafond, compte choisi → actif', () => {
		expect(submitBlock(input({}))).toBeNull();
	});

	it('écart sans compte → compte demandé', () => {
		expect(submitBlock(input({ differenceAccountId: null }))).toBe('account-required');
	});

	it('écart au-delà du plafond → trop grand, compte ou non', () => {
		expect(submitBlock(input({ maxDifference: '0.39' }))).toBe('gap-too-large');
		expect(submitBlock(input({ maxDifference: '0.40' }))).toBeNull();
	});

	it('maxDifference lu de la réponse : un réglage à 1.00 borne un écart de 1.01', () => {
		const dec = decompose('798.99', ['500.00', '300.00']);
		expect(submitBlock(input({ decomposition: dec, maxDifference: '1.00' }))).toBe('gap-too-large');
		const ok = decompose('799.00', ['500.00', '300.00']);
		expect(submitBlock(input({ decomposition: ok, maxDifference: '1.00' }))).toBeNull();
	});

	it('arrondi automatique avec un plafond réglé à 0.00 → actif (P5, L1)', () => {
		const dec = decompose('20.00', ['10.0049', '10.0000']);
		expect(
			submitBlock(input({ decomposition: dec, maxDifference: '0.00', differenceAccountId: null })),
		).toBeNull();
	});

	it('r ≠ 0 sans compte d’arrondi désigné → retenu, même si e = 0 (P5, L2)', () => {
		const dec = decompose('20.00', ['10.0049', '10.0000']);
		expect(submitBlock(input({ decomposition: dec, roundingDesignated: false }))).toBe(
			'rounding-not-configured',
		);
		// Réglages illisibles : le serveur tranche (C-e433-2).
		expect(submitBlock(input({ decomposition: dec, roundingDesignated: null }))).toBeNull();
		// r = 0 : le compte d'arrondi ne joue pas.
		expect(submitBlock(input({ roundingDesignated: false }))).toBeNull();
	});

	it('plafond illisible, deux factures → illisible tant qu’un écart est à borner', () => {
		expect(submitBlock(input({ maxDifference: null }))).toBe('unreadable');
		const exact = decompose('800.00', ['500.00', '300.00']);
		expect(submitBlock(input({ decomposition: exact, maxDifference: null }))).toBeNull();
	});

	// Revue P2 (M-1) : sous deux factures, un plafond non lu (chargement) n'est pas un montant
	// illisible ; seule la cause « deux factures » est dite.
	it('plafond pas encore lu, moins de deux factures → seulement « deux factures »', () => {
		expect(submitBlocks(input({ count: 0, maxDifference: null }))).toEqual(['too-few']);
		expect(submitBlocks(input({ count: 1, maxDifference: null }))).toEqual(['too-few']);
		// 101-9b : une pièce dont les frais de rappel absorbent l'écart (e = 0, fees > 0).
		const fees = decompose('1005.00', ['1000.00'], [{ invoiceId: 1, unpaidReminderFees: '10.00' }]);
		expect(fees?.gap).toBe(0n);
		expect(fees?.fees).toBe(50000n);
		// Revue de code P2 (H1, décision de Guy du 2026-12-13) : aucun compte n'est envoyé ni
		// exigé ; le compte de produit des frais, non désigné, est refusé par le serveur, sans
		// griser *Enregistrer*.
		expect(submitBlocks(input({ count: 1, decomposition: fees, differenceAccountId: null }))).toEqual([]);
	});

	// Revue de code P2 (L3) : une facture seule dont les frais absorbent l'écart ne masque
	// plus l'arrondi sans compte (« une cause n'en masque aucune autre »).
	it('frais qui absorbent l’écart et fraction de centime sans compte d’arrondi → l’arrondi est dit', () => {
		const fr = decompose('1005.00', ['1000.0040'], [{ invoiceId: 1, unpaidReminderFees: '10.00' }]);
		expect(fr?.gap).toBe(0n);
		expect(fr?.fees).not.toBe(0n);
		expect(fr?.rounding).not.toBe(0n);
		expect(
			submitBlocks(input({ count: 1, decomposition: fr, differenceAccountId: null, roundingDesignated: false })),
		).toEqual(['rounding-not-configured']);
	});

	// 101-9b (AC12, AC26, M36) : la perte d'une facture seule passe par `enoughInvoices`.
	it('perte : actif, ou retenu par missingAccount ; au-delà du plafond → « assez de factures » seul', () => {
		const loss = (txAmount: string) =>
			input({
				count: 1,
				decomposition: decompose(txAmount, ['100.00']),
				differenceAccountId: null,
				treatment: 'loss',
			});
		expect(submitBlocks({ ...loss('99.60'), lossMissing: null })).toEqual([]);
		expect(submitBlocks({ ...loss('99.60'), lossMissing: 'nature' })).toEqual([
			'loss-missing-bad-debt-account',
		]);
		expect(submitBlocks({ ...loss('99.60'), lossMissing: 'rounding' })).toEqual([
			'loss-missing-rounding-account',
		]);
		// Plafond 5.00 : −5.00 au plafond, admis ; −5.01 au-delà, seulement « assez de factures ».
		expect(submitBlocks(loss('95.00'))).toEqual([]);
		expect(submitBlocks(loss('94.99'))).toEqual(['too-few']);
		expect(submitBlocks({ ...loss('99.60'), maxDifference: null })).toEqual(['too-few']);
	});

	// Revue P2 (L-1) : le serveur a demandé un compte alors que l'écart calculé est nul.
	it('écart nul, le serveur demande un compte → compte demandé tant qu’aucun n’est choisi', () => {
		const exact = decompose('800.00', ['500.00', '300.00']);
		const base = { decomposition: exact, differenceAccountId: null };
		expect(submitBlocks(input(base))).toEqual([]);
		expect(submitBlocks(input({ ...base, serverWantsAccount: true }))).toEqual(['account-required']);
		expect(submitBlocks(input({ ...base, serverWantsAccount: true, differenceAccountId: 6940 }))).toEqual([]);
	});
});

describe('enoughInvoices (101-9b)', () => {
	it('deux factures ou plus : toujours ; aucune : jamais', () => {
		expect(enoughInvoices(2, null, null)).toBe(true);
		expect(enoughInvoices(0, decompose('10.05', []), '5.00')).toBe(false);
	});

	it('une seule : écart non nul dans le plafond (borne incluse), ou frais qui absorbent tout', () => {
		const dans = decompose('1000.05', ['1000.00']);
		expect(enoughInvoices(1, dans, '0.05')).toBe(true);
		expect(enoughInvoices(1, dans, '0.04')).toBe(false);
		expect(enoughInvoices(1, decompose('999.95', ['1000.00']), '0.05')).toBe(true);
		expect(enoughInvoices(1, dans, null)).toBe(false);
		expect(enoughInvoices(1, null, '5.00')).toBe(false);
		// Écart nul sans frais : non ; avec frais : oui, le plafond ne joue pas (même à 0.00).
		expect(enoughInvoices(1, decompose('1000.00', ['1000.00']), '5.00')).toBe(false);
		const frais = decompose('1005.00', ['1000.00'], [{ invoiceId: 1, unpaidReminderFees: '10.00' }]);
		expect(enoughInvoices(1, frais, '0.00')).toBe(true);
		expect(enoughInvoices(1, frais, null)).toBe(true);
	});
});

describe('traitement de l’écart et compte proposé (101-9b, AC16)', () => {
	// Arrondi 6960, frais bancaires 6940, pertes sur créances 3805 (hors liste du sélecteur).
	const designated = { roundingAccountId: 6960, bankFeesAccountId: 6940, badDebtAccountId: 3805 };
	const prefill = (family: 'client' | 'supplier', gap: bigint, threshold: string | null = '0.05') =>
		prefillAccount(family, gap, designated, threshold, ACCOUNTS, BANK);
	const c = (centimes: number) => BigInt(centimes) * 100n;

	it('fournisseur : arrondi jusqu’au seuil (borne incluse, plus et moins), frais bancaires au-dessus, rien en dessous', () => {
		expect(prefill('supplier', c(4))).toBe(6960);
		expect(prefill('supplier', c(5))).toBe(6960);
		expect(prefill('supplier', c(-5))).toBe(6960);
		expect(prefill('supplier', c(6))).toBe(6940);
		expect(prefill('supplier', c(35))).toBe(6940);
		expect(prefill('supplier', c(-6))).toBeNull();
		expect(prefill('supplier', c(-35))).toBeNull();
	});

	it('client : arrondi jusqu’au seuil ; au-delà, aucun compte, dans les deux sens', () => {
		expect(prefill('client', c(5))).toBe(6960);
		expect(prefill('client', c(-5))).toBe(6960);
		expect(prefill('client', c(-6))).toBeNull();
		expect(prefill('client', c(-40))).toBeNull();
		expect(prefill('client', c(6))).toBeNull();
		expect(prefill('client', c(200))).toBeNull();
	});

	it('la perte : une seule facture client payée en moins au-delà du seuil, nulle part ailleurs', () => {
		expect(gapTreatment('client', c(-6), 1, '0.05')).toEqual({ kind: 'loss' });
		expect(gapTreatment('client', c(-40), 1, '0.05')).toEqual({ kind: 'loss' });
		expect(gapTreatment('client', c(-5), 1, '0.05')).toEqual({ kind: 'account' });
		expect(gapTreatment('client', c(5), 1, '0.05')).toEqual({ kind: 'account' });
		expect(gapTreatment('client', c(6), 1, '0.05')).toEqual({ kind: 'account' });
		// Deux factures : jamais la perte (Q-j) ; fournisseur : jamais (Q-a).
		expect(gapTreatment('client', c(-40), 2, '0.05')).toEqual({ kind: 'account' });
		expect(gapTreatment('supplier', c(-40), 1, '0.05')).toEqual({ kind: 'account' });
		expect(gapTreatment('client', 0n, 1, '0.05')).toEqual({ kind: 'account' });
	});

	it('seuil 0.00 : tout écart non nul est « au-delà » ; seuil 1.00 : ±1.00 arrondi, −1.01 perte', () => {
		expect(prefill('supplier', c(1), '0.00')).toBe(6940);
		expect(gapTreatment('client', c(-1), 1, '0.00')).toEqual({ kind: 'loss' });
		expect(prefill('supplier', c(100), '1.00')).toBe(6960);
		expect(prefill('client', c(-100), '1.00')).toBe(6960);
		expect(gapTreatment('client', c(-100), 1, '1.00')).toEqual({ kind: 'account' });
		expect(gapTreatment('client', c(-101), 1, '1.00')).toEqual({ kind: 'loss' });
	});

	it('e = 0 : ni préremplissage ni perte', () => {
		expect(prefill('client', 0n)).toBeNull();
		expect(prefill('supplier', 0n)).toBeNull();
	});

	it('compte archivé, non imputable, absent, banque ou non désigné → champ vide, sans repli', () => {
		const d = (over: object) => ({ roundingAccountId: null, bankFeesAccountId: null, ...over });
		for (const id of [6941, 6900, 9999, 1020, null]) {
			expect(prefillAccount('supplier', c(35), d({ bankFeesAccountId: id }), '0.05', ACCOUNTS, BANK)).toBeNull();
			expect(prefillAccount('supplier', c(5), d({ roundingAccountId: id }), '0.05', ACCOUNTS, BANK)).toBeNull();
		}
		expect(prefillAccount('supplier', c(35), null, '0.05', ACCOUNTS, BANK)).toBeNull();
	});

	it('seuil illisible : un compte, jamais la perte ; aucun préremplissage', () => {
		for (const t of [null, undefined, 'abc', '']) {
			expect(gapTreatment('client', c(-40), 1, t)).toEqual({ kind: 'account' });
			expect(prefillAccount('supplier', c(5), designated, t, ACCOUNTS, BANK)).toBeNull();
		}
	});

	it('le sens reste celui du libellé', () => {
		expect(gapSense('client', -100n)).toBe('client-under');
		expect(gapSense('client', 100n)).toBe('client-over');
		expect(gapSense('supplier', 100n)).toBe('supplier-over');
		expect(gapSense('supplier', -100n)).toBe('supplier-under');
		expect(gapSense('client', 0n)).toBeNull();
	});
});

describe('la perte enchaînée (101-9b, AC20, AC21, AC27)', () => {
	const tx = { amount: '99.60', valueDate: '2026-03-05', bookingDate: '2026-03-04' };
	const input = { bankAccountId: 11, bankTransactionId: 77, transaction: tx, invoiceId: 5, displayedAmountDue: '100.0000', seenEntryIds: [] as number[] };
	/** #2370 — la lecture d'avant le paiement : rien de semblable. */
	const AVANT = { similarEntryIds: [], candidates: [] };
	const apiError = (status: number, code: string) => ({ status, code, message: `refus ${code}` });

	beforeEach(() => {
		for (const m of Object.values(mocks)) m.mockReset();
		mocks.getInvoice
			.mockResolvedValueOnce({ amountDue: '100.00', version: 3 })
			.mockResolvedValueOnce({ amountDue: '0.40', version: 4 });
		mocks.settleInvoice.mockResolvedValue({ journalEntryId: 900 });
		mocks.getLinkCandidates.mockResolvedValue({
			similarEntryIds: [],
			candidates: [
				{ settlementId: 1, journalEntryId: 111 },
				{ settlementId: 2, journalEntryId: 900 },
			],
		});
		mocks.linkTransaction.mockResolvedValue({ settlementId: 2 });
		mocks.writeOffInvoice.mockResolvedValue({ amount: '0.40' });
	});

	it('paymentDateOf : la date de valeur, à défaut la date de comptabilisation', () => {
		expect(paymentDateOf(tx)).toBe('2026-03-05');
		expect(paymentDateOf({ valueDate: null, bookingDate: '2026-03-04' })).toBe('2026-03-04');
	});

	it('sept appels dans l’ordre (les écritures semblables avant le paiement), version du second GET, candidate du journalEntryId, jamais accept', async () => {
		const order: string[] = [];
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockImplementation(async () => {
			order.push('get');
			return order.filter((x) => x === 'get').length === 1
				? { amountDue: '100.00', version: 3 }
				: { amountDue: '0.40', version: 4 };
		});
		mocks.settleInvoice.mockImplementation(async () => (order.push('settle'), { journalEntryId: 900 }));
		mocks.getLinkCandidates.mockImplementation(async () => (order.push('candidates'), { similarEntryIds: [], candidates: [{ settlementId: 1, journalEntryId: 111 }, { settlementId: 2, journalEntryId: 900 }] }));
		mocks.linkTransaction.mockImplementation(async () => (order.push('link'), {}));
		mocks.writeOffInvoice.mockImplementation(async () => (order.push('writeoff'), { amount: '0.40' }));
		expect(await settleWithLoss(input)).toEqual({ status: 'done' });
		expect(order).toEqual(['get', 'candidates', 'settle', 'candidates', 'link', 'get', 'writeoff']);
		expect(mocks.settleInvoice).toHaveBeenCalledWith(5, {
			settlementType: 'bank_transfer',
			bankAccountId: 11,
			amount: '99.60',
			settledOn: '2026-03-05',
			version: 3,
		});
		expect(mocks.linkTransaction).toHaveBeenCalledWith(77, 2);
		expect(mocks.writeOffInvoice).toHaveBeenCalledWith(5, { nature: 'bad_debt', settledOn: '2026-03-05', version: 4 });
	});

	it('sans date de valeur : la date de comptabilisation', async () => {
		await settleWithLoss({ ...input, transaction: { amount: '99.60', bookingDate: '2026-03-04' } });
		expect(mocks.settleInvoice.mock.calls[0][1].settledOn).toBe('2026-03-04');
		expect(mocks.writeOffInvoice.mock.calls[0][1].settledOn).toBe('2026-03-04');
	});

	it('reste dû relu : comparaison numérique (0.4 = 0.4000), différent → unconfirmed sans écrire', async () => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100', version: 3 }).mockResolvedValueOnce({ amountDue: '0.4', version: 4 });
		expect(await settleWithLoss(input)).toEqual({ status: 'done' });
		mocks.getInvoice.mockReset();
		mocks.settleInvoice.mockClear();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '40.00', version: 3 });
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.settleInvoice).not.toHaveBeenCalled();
	});

	it.each([
		['null', { amountDue: null, version: 3 }],
		['illisible', { amountDue: 'abc', version: 3 }],
	])('amountDue %s → unconfirmed, aucun règlement', async (_n, inv) => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce(inv);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.settleInvoice).not.toHaveBeenCalled();
	});

	it('GET rejeté → unconfirmed, aucun règlement', async () => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockRejectedValueOnce(apiError(404, 'NOT_FOUND'));
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.settleInvoice).not.toHaveBeenCalled();
	});

	// Revue P2 de la 87-7c : tout 4xx structuré est un refus sûr, sans liste de codes à tenir.
	it.each([
		[409, 'OPTIMISTIC_LOCK_CONFLICT'],
		[409, 'VAT_TRANSITION_POSTED_FOR_PIECE'],
		[403, 'FORBIDDEN'],
		[404, 'UN_CODE_A_VENIR'],
	])('étape 2 : %i %s → payment-refused, avec le message du serveur', async (status, code) => {
		mocks.settleInvoice.mockRejectedValueOnce(apiError(status, code));
		expect(await settleWithLoss(input)).toEqual({ status: 'payment-refused', reason: `refus ${code}` });
		expect(mocks.getLinkCandidates).toHaveBeenCalledTimes(1);
	});

	it.each(['getLinkCandidates', 'linkTransaction'] as const)('%s : 4xx structuré → link-failed, aucun solde', async (which) => {
		mocks.getLinkCandidates.mockResolvedValueOnce(AVANT);
		mocks[which].mockRejectedValueOnce(apiError(409, 'BANK_ACCOUNT_IS_PROVIDER'));
		expect(await settleWithLoss(input)).toEqual({
			status: 'link-failed',
			reason: 'refus BANK_ACCOUNT_IS_PROVIDER',
			remaining: '0.40',
		});
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
	});

	it.each(['VAT_PERIOD_FILED', 'UN_CODE_A_VENIR'])('étape 6 : 409 %s → write-off-failed, avec le message du serveur', async (code) => {
		mocks.writeOffInvoice.mockRejectedValueOnce(apiError(409, code));
		expect(await settleWithLoss(input)).toEqual({
			status: 'write-off-failed',
			reason: `refus ${code}`,
			remaining: '0.40',
		});
	});

	it.each([
		['TIMEOUT', { status: 0, code: 'TIMEOUT', message: 'x' }],
		['NETWORK_ERROR', { status: 0, code: 'NETWORK_ERROR', message: 'x' }],
		['500', { status: 500, code: 'INTERNAL_ERROR', message: 'x' }],
		['502 non JSON', { status: 502, code: 'UNKNOWN_ERROR', message: 'x' }],
		['503', { status: 503, code: 'UNKNOWN_ERROR', message: 'x' }],
		['4xx sans code', { status: 413, code: 'UNKNOWN_ERROR', message: 'x' }],
	])('étape 2 : %s → unconfirmed, aucun appel suivant', async (_n, err) => {
		mocks.settleInvoice.mockRejectedValueOnce(err);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.getLinkCandidates).toHaveBeenCalledTimes(1);
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
	});

	// Story 120-5b (#2288) — la session n'a pas pu être prolongée à temps : la requête a reçu un 401,
	// rien n'a été exécuté. Un refus sûr, malgré son statut 0.
	describe('SESSION_RENEWAL_TIMEOUT : un refus sûr, à chaque envoi', () => {
		const err = { status: 0, code: 'SESSION_RENEWAL_TIMEOUT', message: 'Le serveur ne répond pas.' };

		it('étape 2 → payment-refused, aucun appel suivant', async () => {
			mocks.settleInvoice.mockRejectedValueOnce(err);
			expect(await settleWithLoss(input)).toEqual({ status: 'payment-refused', reason: err.message });
			expect(mocks.settleInvoice).toHaveBeenCalledTimes(1);
			expect(mocks.getLinkCandidates).toHaveBeenCalledTimes(1);
			expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
		});

		it.each(['getLinkCandidates', 'linkTransaction'] as const)('%s → link-failed, aucun solde', async (which) => {
			mocks.getLinkCandidates.mockResolvedValueOnce(AVANT);
			mocks[which].mockRejectedValueOnce(err);
			expect(await settleWithLoss(input)).toEqual({ status: 'link-failed', reason: err.message, remaining: '0.40' });
			expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
		});

		it('étape 6 → write-off-failed', async () => {
			mocks.writeOffInvoice.mockRejectedValueOnce(err);
			expect(await settleWithLoss(input)).toEqual({ status: 'write-off-failed', reason: err.message, remaining: '0.40' });
		});
	});

	it.each([
		['200 sans journalEntryId', {}],
		['200 illisible', undefined],
	])('étape 2 : %s → unconfirmed', async (_n, rep) => {
		mocks.settleInvoice.mockReset();
		mocks.settleInvoice.mockResolvedValueOnce(rep);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.getLinkCandidates).toHaveBeenCalledTimes(1);
	});

	it('étape 3 ou 4 : transaction déjà rapprochée (code, statut 404) → link-already-reconciled', async () => {
		mocks.getLinkCandidates.mockResolvedValueOnce(AVANT).mockRejectedValueOnce(apiError(404, 'RECONCILIATION_TRANSACTION_NOT_PENDING'));
		expect(await settleWithLoss(input)).toEqual({ status: 'link-already-reconciled', remaining: '0.40' });
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 });
		mocks.getLinkCandidates.mockResolvedValue({ similarEntryIds: [], candidates: [{ settlementId: 2, journalEntryId: 900 }] });
		mocks.linkTransaction.mockRejectedValueOnce(apiError(404, 'RECONCILIATION_TRANSACTION_NOT_PENDING'));
		expect(await settleWithLoss(input)).toEqual({ status: 'link-already-reconciled', remaining: '0.40' });
	});

	it('étape 4 : refus du serveur, ou candidate absente d’une réponse lisible → link-failed', async () => {
		mocks.linkTransaction.mockRejectedValueOnce(apiError(409, 'RECONCILIATION_SETTLEMENT_NOT_LINKABLE'));
		const r = await settleWithLoss(input);
		expect(r).toMatchObject({ status: 'link-failed', remaining: '0.40' });
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 });
		mocks.getLinkCandidates.mockResolvedValue({ similarEntryIds: [], candidates: [{ settlementId: 1, journalEntryId: 111 }] });
		expect(await settleWithLoss(input)).toMatchObject({ status: 'link-failed' });
	});

	it.each([
		['étape 3 TIMEOUT', 'getLinkCandidates', { status: 0, code: 'TIMEOUT', message: 'x' }],
		['étape 3 500', 'getLinkCandidates', { status: 500, code: 'X', message: 'x' }],
		['étape 4 TIMEOUT', 'linkTransaction', { status: 0, code: 'TIMEOUT', message: 'x' }],
		['étape 4 NETWORK_ERROR', 'linkTransaction', { status: 0, code: 'NETWORK_ERROR', message: 'x' }],
		['étape 4 500', 'linkTransaction', { status: 500, code: 'X', message: 'x' }],
		['étape 6 500', 'writeOffInvoice', { status: 500, code: 'X', message: 'x' }],
		['étape 6 TIMEOUT', 'writeOffInvoice', { status: 0, code: 'TIMEOUT', message: 'x' }],
		['étape 6 502', 'writeOffInvoice', { status: 502, code: 'UNKNOWN_ERROR', message: 'x' }],
		['étape 6 4xx sans code', 'writeOffInvoice', { status: 413, code: 'UNKNOWN_ERROR', message: 'x' }],
	] as const)('%s → unconfirmed, ni link-failed ni write-off-failed', async (_n, which, err) => {
		mocks.getLinkCandidates.mockResolvedValueOnce(AVANT);
		mocks[which].mockRejectedValueOnce(err);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		if (which === 'getLinkCandidates') expect(mocks.linkTransaction).not.toHaveBeenCalled();
		if (which !== 'writeOffInvoice') expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
	});

	it.each([
		['TIMEOUT', { status: 0, code: 'TIMEOUT', message: 'x' }],
		['418', { status: 418, code: 'TEAPOT', message: 'x' }],
		['RECONCILIATION_TRANSACTION_NOT_PENDING', { status: 404, code: 'RECONCILIATION_TRANSACTION_NOT_PENDING', message: 'x' }],
	])('étape 5 (relecture) : %s → unconfirmed, aucun solde', async (_n, err) => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 }).mockRejectedValueOnce(err);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
	});

	it('étape 3 : 200 illisible → unconfirmed, aucun rattachement (M53)', async () => {
		mocks.getLinkCandidates.mockReset();
		mocks.getLinkCandidates.mockResolvedValueOnce(AVANT).mockResolvedValueOnce(undefined);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.linkTransaction).not.toHaveBeenCalled();
	});

	it('étape 6 : compte de TVA due non désigné (CONFIGURATION_REQUIRED) → write-off-failed', async () => {
		mocks.writeOffInvoice.mockRejectedValueOnce(apiError(400, 'CONFIGURATION_REQUIRED'));
		expect(await settleWithLoss(input)).toEqual({
			status: 'write-off-failed',
			reason: 'refus CONFIGURATION_REQUIRED',
			remaining: '0.40',
		});
	});

	it('étape 5 : GET rejeté ou sans version → unconfirmed, aucun solde', async () => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 }).mockRejectedValueOnce({ status: 500, code: 'X', message: 'x' });
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 }).mockResolvedValueOnce(undefined);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
	});

	it('étape 6 : refus du serveur → write-off-failed avec le reste ; 200 illisible → unconfirmed', async () => {
		mocks.writeOffInvoice.mockRejectedValueOnce(apiError(400, 'WRITE_OFF_ACCOUNT_NOT_CONFIGURED'));
		expect(await settleWithLoss(input)).toEqual({
			status: 'write-off-failed',
			reason: 'refus WRITE_OFF_ACCOUNT_NOT_CONFIGURED',
			remaining: '0.40',
		});
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 }).mockResolvedValueOnce({ amountDue: '0.40', version: 4 });
		mocks.writeOffInvoice.mockResolvedValueOnce(undefined);
		expect(await settleWithLoss(input)).toEqual({ status: 'unconfirmed' });
	});

	it('writeOffAfterPayment seule : relecture puis solde, sans règlement', async () => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '0.40', version: 9 });
		expect(await writeOffAfterPayment(5, '2026-03-05', '0.40')).toEqual({ status: 'done' });
		expect(mocks.settleInvoice).not.toHaveBeenCalled();
		expect(mocks.writeOffInvoice).toHaveBeenCalledWith(5, { nature: 'bad_debt', settledOn: '2026-03-05', version: 9 });
	});

	it('writeOffAfterPayment seule : reste dû relu différent de l’attendu → amount-changed, aucun solde (H1 de la 9c)', async () => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice.mockResolvedValueOnce({ amountDue: '900.04', version: 9 });
		expect(await writeOffAfterPayment(5, '2026-03-05', '0.04')).toEqual({
			status: 'amount-changed',
			remaining: '0.04',
			amountDue: '900.04',
		});
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
	});

	it('étape 5 : le reste a changé entre le paiement et le solde → amount-changed, aucun solde (9b, H1 de la 9c)', async () => {
		mocks.getInvoice.mockReset();
		mocks.getInvoice
			.mockResolvedValueOnce({ amountDue: '100.00', version: 3 })
			.mockResolvedValueOnce({ amountDue: '900.40', version: 4 });
		expect(await settleWithLoss(input)).toEqual({
			status: 'amount-changed',
			remaining: '0.40',
			amountDue: '900.40',
		});
		expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
	});
});

describe('choix gardé (D2 bis, C-e433-3)', () => {
	it('sans choix, le préremplissage suit le signe', () => {
		expect(effectiveDifferenceAccount(NO_CHOICE, 6940, ACCOUNTS, BANK)).toBe(6940);
		expect(effectiveDifferenceAccount(NO_CHOICE, 6960, ACCOUNTS, BANK)).toBe(6960);
	});

	it('une sélection manuelle reste quand le signe change (le préremplissage change, pas le choix)', () => {
		const choice = selectAccount(6960);
		expect(choice.byUser).toBe(true);
		expect(effectiveDifferenceAccount(choice, 6940, ACCOUNTS, BANK)).toBe(6960);
		expect(effectiveDifferenceAccount(choice, 6960, ACCOUNTS, BANK)).toBe(6960);
		expect(effectiveDifferenceAccount(choice, null, ACCOUNTS, BANK)).toBe(6960);
	});

	it('choisir le compte prérempli pose aussi le drapeau', () => {
		expect(selectAccount(6940)).toEqual({ byUser: true, accountId: 6940 });
	});

	// Revue P1 (C-e433-13) : le « × » d'un champ prérempli a un effet réel.
	it('vider le champ le laisse vide, même si un préremplissage existe', () => {
		const choice = selectAccount(null);
		expect(choice).toEqual({ byUser: true, accountId: null });
		expect(effectiveDifferenceAccount(choice, 6940, ACCOUNTS, BANK)).toBeNull();
	});

	it('un choix sorti de la liste (banque) retombe à vide', () => {
		expect(effectiveDifferenceAccount(selectAccount(1020), 6940, ACCOUNTS, BANK)).toBeNull();
	});
});

describe('candidateNumber', () => {
	it('numéro client, numéro interne, numéro du fournisseur, à défaut #id', () => {
		expect(candidateNumber({ kind: 'invoice', id: 3, number: 'F-1' })).toBe('F-1');
		expect(candidateNumber({ kind: 'invoice', id: 3, number: null })).toBe('#3');
		expect(
			candidateNumber({ kind: 'supplier_invoice', id: 4, internalNumber: 'FF-1', supplierInvoiceNumber: 'X' }),
		).toBe('FF-1');
		expect(
			candidateNumber({ kind: 'supplier_invoice', id: 4, internalNumber: null, supplierInvoiceNumber: 'X' }),
		).toBe('X');
	});
});

describe('reasonWithoutFinalPeriod (revue de code P2, L1)', () => {
	it('retire le point final du motif, et lui seul', () => {
		expect(reasonWithoutFinalPeriod('compte de TVA non désigné.')).toBe('compte de TVA non désigné');
		expect(reasonWithoutFinalPeriod('compte de TVA non désigné')).toBe('compte de TVA non désigné');
		expect(reasonWithoutFinalPeriod('Version 1.2 refusée. ')).toBe('Version 1.2 refusée');
		expect(reasonWithoutFinalPeriod('')).toBe('');
	});

	it('ne retire jamais plus d’un point, ni ne vide le motif (revue de code P3, L1)', () => {
		expect(reasonWithoutFinalPeriod('etc..')).toBe('etc..');
		expect(reasonWithoutFinalPeriod('...')).toBe('...');
		expect(reasonWithoutFinalPeriod('.')).toBe('.');
		expect(reasonWithoutFinalPeriod('refusé…')).toBe('refusé…');
	});
});

// Story 116-2a (#223, AC-7 à AC-9) — un loyer payé en moins. Table écrite en dur.
describe('un loyer payé en moins (116-2a)', () => {
	const u = (s: string) => parseUnits(s) as bigint;
	const loyer = (maxDifference: string | null = '5.00') => ({ leaseKind: 'rent', maxDifference });

	it.each([
		// écart, seuil, plafond, attendu pour un loyer, attendu pour une facture ordinaire
		['-0.03', '0.05', '5.00', 'ask', 'account'],
		['-0.05', '0.05', '5.00', 'ask', 'account'],
		['-0.06', '0.05', '5.00', 'partial', 'loss'],
		['-0.20', '0.50', '5.00', 'ask', 'account'],
		['-0.03', '0.00', '5.00', 'partial', 'loss'],
		['-100.00', '0.05', '5.00', 'partial', 'loss'],
		['-0.20', '0.50', '0.10', 'partial', 'account'],
		['-0.03', null, '5.00', 'partial', 'account'],
		['-0.03', '0.05', null, 'partial', 'account'],
	] as const)('écart %s, seuil %s, plafond %s : loyer %s, facture ordinaire %s', (gap, seuil, max, attendu, ordinaire) => {
		expect(gapTreatment('client', u(gap), 1, seuil, loyer(max)).kind).toBe(attendu);
		expect(gapTreatment('client', u(gap), 1, seuil, { leaseKind: null, maxDifference: max }).kind).toBe(ordinaire);
	});

	it('la règle ne vaut que pour un loyer, seul, payé en moins', () => {
		expect(gapTreatment('client', u('-0.03'), 2, '0.05', loyer()).kind).toBe('account');
		expect(gapTreatment('client', u('0.03'), 1, '0.05', loyer()).kind).toBe('account');
		expect(gapTreatment('client', 0n, 1, '0.05', loyer()).kind).toBe('account');
		// Un décompte de charges suit la règle d'une facture ordinaire.
		expect(gapTreatment('client', u('-1.00'), 1, '0.05', { leaseKind: 'statement', maxDifference: '5.00' }).kind).toBe('loss');
	});

	it('à 100 francs d’écart, le reste dû ne connaît ni plafond, ni compte, ni arrondi', () => {
		const dec = decompose('1400.00', ['1500.0040']);
		expect(enoughInvoices(1, dec, '5.00', 'partial')).toBe(true);
		expect(enoughInvoices(1, dec, '5.00', 'loss')).toBe(false);
		const input: SubmitInput = {
			count: 1,
			decomposition: dec,
			maxDifference: '5.00',
			roundingDesignated: false,
			differenceAccountId: null,
			treatment: 'partial',
		};
		expect(submitBlocks(input)).toEqual([]);
		expect(submitBlocks({ ...input, restSettingsPending: true })).toEqual(['rest-settings-pending']);
	});

	it('jusqu’au seuil : la réponse manque, puis garder passe, abandonner veut un compte', () => {
		const input: SubmitInput = {
			count: 1,
			decomposition: decompose('1499.97', ['1500.00']),
			maxDifference: '5.00',
			roundingDesignated: true,
			differenceAccountId: 6960,
			treatment: 'ask',
			restAnswer: null,
		};
		expect(submitBlocks(input)).toEqual(['rest-answer-required']);
		expect(submitBlocks({ ...input, differenceAccountId: null, restAnswer: 'keep' })).toEqual([]);
		expect(submitBlocks({ ...input, restAnswer: 'drop' })).toEqual([]);
		expect(submitBlocks({ ...input, restAnswer: 'drop', differenceAccountId: null })).toEqual(['account-required']);
	});

	it('compte proposé : aucun pour plusieurs factures dont un loyer, payées en moins ; sinon l’arrondi', () => {
		const designated = { roundingAccountId: 6960, bankFeesAccountId: 6940 };
		const compte = (gap: string, severalWithRent: boolean) =>
			prefillAccount('client', u(gap), designated, '0.05', ACCOUNTS, BANK, severalWithRent);
		expect(compte('-0.03', true)).toBeNull();
		expect(compte('-0.03', false)).toBe(6960);
		expect(compte('0.03', true)).toBe(6960);
	});

	describe('settleKeepingRest', () => {
		const input = {
			bankAccountId: 11,
			bankTransactionId: 77,
			transaction: { amount: '1400.00', valueDate: '2026-03-05', bookingDate: '2026-03-04' },
			invoiceId: 5,
			displayedAmountDue: '1500.0000',
			seenEntryIds: [] as number[],
		};

		beforeEach(() => {
			for (const m of Object.values(mocks)) m.mockReset();
			mocks.getInvoice.mockResolvedValue({ amountDue: '1500.00', version: 3 });
			mocks.settleInvoice.mockResolvedValue({ journalEntryId: 900 });
			mocks.getLinkCandidates.mockResolvedValue({ similarEntryIds: [], candidates: [{ settlementId: 2, journalEntryId: 900 }] });
			mocks.linkTransaction.mockResolvedValue({ settlementId: 2 });
		});

		it('paiement puis rattachement, sans perte ; rend le reste dû', async () => {
			expect(await settleKeepingRest(input)).toEqual({ status: 'done', remaining: '100.00' });
			expect(mocks.settleInvoice).toHaveBeenCalledWith(5, {
				settlementType: 'bank_transfer',
				bankAccountId: 11,
				amount: '1400.00',
				settledOn: '2026-03-05',
				version: 3,
			});
			expect(mocks.linkTransaction).toHaveBeenCalledWith(77, 2);
			expect(mocks.getInvoice).toHaveBeenCalledTimes(1);
			expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
		});

		it.each([
			[409, 'ACCOUNT_FROZEN'],
			[400, 'FISCAL_YEAR_CLOSED'],
			[409, 'VAT_PERIOD_FILED'],
		])('refus avant écriture %i %s : la raison du serveur', async (status, code) => {
			mocks.settleInvoice.mockRejectedValue({ status, code, message: `refus ${code}` });
			expect(await settleKeepingRest(input)).toEqual({ status: 'payment-refused', reason: `refus ${code}` });
			expect(mocks.getLinkCandidates).toHaveBeenCalledTimes(1);
		});

		it('rattachement refusé : link-failed, avec le reste', async () => {
			mocks.linkTransaction.mockRejectedValue({ status: 409, code: 'X', message: 'refusé' });
			expect(await settleKeepingRest(input)).toEqual({ status: 'link-failed', reason: 'refusé', remaining: '100.00' });
		});

		// #2370 (D5) — les écritures semblables se relisent AVANT le paiement.
		describe('écriture semblable apparue depuis la lecture de la liste', () => {
			const deja = (similarEntryIds: unknown) =>
				mocks.getLinkCandidates.mockResolvedValueOnce({ similarEntryIds, candidates: [] });
			const rienEcrit = () => {
				expect(mocks.settleInvoice).not.toHaveBeenCalled();
				expect(mocks.linkTransaction).not.toHaveBeenCalled();
				expect(mocks.writeOffInvoice).not.toHaveBeenCalled();
			};

			it.each([
				['reste gardé dû', settleKeepingRest],
				['perte', settleWithLoss],
			])('%s, identifiant non vu → already-booked, rien payé', async (_n, regler) => {
				deja([31, 30]);
				expect(await regler({ ...input, seenEntryIds: [30] })).toEqual({ status: 'already-booked' });
				rienEcrit();
			});

			it('toutes vues, ou une vue qui a disparu → le paiement a lieu', async () => {
				deja([31, 30]);
				expect(await settleKeepingRest({ ...input, seenEntryIds: [30, 31] })).toMatchObject({ status: 'done' });
				deja([31]);
				expect(await settleKeepingRest({ ...input, seenEntryIds: [30, 31] })).toMatchObject({ status: 'done' });
			});

			it('lecture refusée → payment-refused ; sans réponse sûre ou illisible → unconfirmed ; rien payé', async () => {
				mocks.getLinkCandidates.mockRejectedValueOnce({ status: 409, code: 'BANK_ACCOUNT_CLOSED', message: 'compte clos' });
				expect(await settleKeepingRest(input)).toEqual({ status: 'payment-refused', reason: 'compte clos' });
				mocks.getLinkCandidates.mockRejectedValueOnce({ status: 0, code: 'TIMEOUT', message: 'x' });
				expect(await settleKeepingRest(input)).toEqual({ status: 'unconfirmed' });
				deja(undefined);
				expect(await settleKeepingRest(input)).toEqual({ status: 'unconfirmed' });
				rienEcrit();
			});
		});
	});
});
