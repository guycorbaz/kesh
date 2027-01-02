// Story 101-9c (#2050) — AC1 et les fonctions pures de la liste des propositions : la ligne à
// écart (`proposalGap`), le traitement par `decompose`, la clé d'un traitement, le prédicat
// « ligne marquée non traitée », l'élément du lot d'une ligne et les soldes après le lot.
// Montants inventés.

import { describe, it, expect, vi, beforeEach } from 'vitest';

vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: vi.fn(),
	getInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	writeOffInvoice: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

import * as invoicesApi from '$lib/features/invoices/invoices.api';
import type { ReconciliationCandidate, ReconciliationProposal } from './reconciliation.types';
import {
	acceptItemOf,
	carryTreatments,
	gapPanelCase,
	gapToTreat,
	isUntreatedGap,
	proposalGap,
	proposalGapDecomposition,
	rentPartialText,
	rentRest,
	settleLossesAfterBatch,
	standingTreatments,
	treatedText,
	treatmentKey,
	treatmentOf,
	type GapTreatmentChoice,
	type RentSettings,
	type RuleItemExtras,
} from './proposal-gap';

const mockInvoices = vi.mocked(invoicesApi);

function candidate(over: Partial<ReconciliationCandidate> = {}): ReconciliationCandidate {
	return {
		candidateType: 'invoice',
		invoiceId: 101,
		supplierInvoiceId: null,
		contactName: 'Atelier Vermeil',
		invoiceNumber: 'F-9C-1',
		internalNumber: null,
		invoiceAmount: '100.00',
		invoiceTotalTtc: null,
		invoiceDate: '2026-05-10',
		unpaidReminderFees: '0.00',
		ruleId: null,
		ruleLabel: null,
		ruleMatchType: null,
		counterpartyAccountId: null,
		counterpartyAccountName: null,
		score: { total: 0.9, amountScore: 0, referenceScore: 1, contactScore: 0.5 },
		...over,
	};
}

function ligne(
	amount: string,
	cand: Partial<ReconciliationCandidate> | null = {},
	txId = 1,
): ReconciliationProposal {
	return {
		bankTransactionId: txId,
		transaction: {
			bookingDate: '2026-05-14',
			valueDate: '2026-05-15',
			amount,
			currency: 'CHF',
			counterpartyName: 'Atelier Vermeil',
			details: '',
		},
		candidates: cand === null ? [] : [candidate(cand)],
		notice: null,
		alreadyBooked: null,
	} as ReconciliationProposal;
}

describe('proposalGap — la ligne à écart (AC1)', () => {
	it('client dû 100.00, payé 99.97 → less, différence 0.03', () => {
		expect(proposalGap(ligne('99.97'))).toEqual({
			kind: 'less',
			paid: 999_700n,
			due: 1_000_000n,
			difference: -300n,
		});
	});

	it('payé 100.00 → aucune marque', () => {
		expect(proposalGap(ligne('100.00'))).toBeNull();
	});

	it('reste dû + frais exacts (1 000.00 + 10.00, payé 1 010.00) → aucune marque (Q-h)', () => {
		expect(
			proposalGap(ligne('1010.00', { invoiceAmount: '1000.00', unpaidReminderFees: '10.00' })),
		).toBeNull();
	});

	it('même facture payée 1 012.00 → more, 12.00 ; decompose : frais 10.00, écart 2.00', () => {
		const p = ligne('1012.00', { invoiceAmount: '1000.00', unpaidReminderFees: '10.00' });
		expect(proposalGap(p)).toMatchObject({ kind: 'more', difference: 120_000n });
		const dec = proposalGapDecomposition(p);
		expect(dec?.fees).toBe(100_000n);
		expect(dec?.gap).toBe(20_000n);
	});

	it('frais payés en partie (1 005.00 pour 1 000.00 + 10.00) → marquée more 5.00 ; le panneau renvoie à la fenêtre', () => {
		const p = ligne('1005.00', { invoiceAmount: '1000.00', unpaidReminderFees: '10.00' });
		expect(proposalGap(p)).toMatchObject({ kind: 'more', difference: 50_000n });
		const dec = proposalGapDecomposition(p);
		expect(dec?.fees).toBe(50_000n);
		expect(dec?.gap).toBe(0n);
		expect(gapPanelCase(p, '0.05', '5.00').kind).toBe('window');
	});

	it('frais "0.00" ou null → frais 0', () => {
		expect(proposalGap(ligne('100.00', { unpaidReminderFees: '0.00' }))).toBeNull();
		expect(proposalGap(ligne('100.00', { unpaidReminderFees: null }))).toBeNull();
		expect(proposalGap(ligne('100.00', { unpaidReminderFees: undefined }))).toBeNull();
		expect(proposalGap(ligne('110.00', { unpaidReminderFees: null }))).toMatchObject({ kind: 'more' });
	});

	it('candidate de règle, ligne sans candidate → aucune marque', () => {
		expect(
			proposalGap(
				ligne('7.77', {
					candidateType: 'rule',
					invoiceId: null,
					invoiceAmount: null,
					unpaidReminderFees: null,
					ruleId: 3,
					counterpartyAccountId: 3000,
				}),
			),
		).toBeNull();
		expect(proposalGap(ligne('7.77', null))).toBeNull();
	});

	it('fournisseur au montant exact → aucune marque ; avec un montant différent → une ligne à écart', () => {
		const f = {
			candidateType: 'supplier_invoice' as const,
			invoiceId: null,
			supplierInvoiceId: 55,
			invoiceAmount: '42.15',
			unpaidReminderFees: null,
		};
		expect(proposalGap(ligne('-42.15', f))).toBeNull();
		expect(proposalGap(ligne('-42.20', f))).toMatchObject({ kind: 'more', difference: 500n });
	});

	it('montants illisibles → unreadable, marquée', () => {
		expect(proposalGap(ligne('abc'))).toEqual({ kind: 'unreadable' });
		expect(proposalGap(ligne('100.00', { invoiceAmount: null }))).toEqual({ kind: 'unreadable' });
		expect(proposalGap(ligne('100.00', { unpaidReminderFees: 'x' }))).toEqual({ kind: 'unreadable' });
		expect(gapPanelCase(ligne('abc'), '0.05', '5.00').kind).toBe('window');
	});

	it('M41 : frais imputés en partie ne lèvent pas la marque (1 005.00)', () => {
		expect(
			proposalGap(ligne('1005.00', { invoiceAmount: '1000.00', unpaidReminderFees: '10.00' })),
		).not.toBeNull();
	});
});

describe('gapPanelCase — ce que le panneau propose', () => {
	it('client 99.97 pour 100.00, seuil 0.05 → compte', () => {
		expect(gapPanelCase(ligne('99.97'), '0.05', '5.00')).toEqual({ kind: 'account', gap: -300n });
	});

	it('seuil 0.00 → perte (client, une facture, payé moins)', () => {
		expect(gapPanelCase(ligne('99.97'), '0.00', '5.00')).toEqual({ kind: 'loss', gap: -300n });
	});

	it('seuil illisible → compte, jamais la perte', () => {
		expect(gapPanelCase(ligne('99.97'), null, '5.00')).toEqual({ kind: 'account', gap: -300n });
	});

	it('plafond 0.00 → écart trop grand ; plafond illisible → le serveur tranche (compte)', () => {
		expect(gapPanelCase(ligne('99.97'), '0.05', '0.00')).toEqual({ kind: 'too-large', gap: -300n });
		expect(gapPanelCase(ligne('99.97'), '0.05', null)).toEqual({ kind: 'account', gap: -300n });
	});

	it('écart égal au plafond → admis, comme au serveur ; un centime au-delà → trop grand (L4, mutation `>=`)', () => {
		expect(gapPanelCase(ligne('99.97'), '0.05', '0.03')).toEqual({ kind: 'account', gap: -300n });
		expect(gapPanelCase(ligne('99.97'), '0.05', '0.02')).toEqual({ kind: 'too-large', gap: -300n });
	});

	it('fournisseur payé plus → compte', () => {
		const p = ligne('-42.20', {
			candidateType: 'supplier_invoice',
			invoiceId: null,
			supplierInvoiceId: 55,
			invoiceAmount: '42.15',
			unpaidReminderFees: null,
		});
		expect(gapPanelCase(p, '0.05', '5.00')).toEqual({ kind: 'account', gap: 500n });
	});
});

describe('treatmentKey et isUntreatedGap', () => {
	const account: GapTreatmentChoice = { kind: 'account', gap: -300n, accountId: 6960, accountLabel: '6960' };

	it('la clé suit la transaction, la facture, le reste dû et les frais', () => {
		const base = treatmentKey(ligne('99.97'));
		expect(base).not.toBeNull();
		expect(treatmentKey(ligne('99.97', {}, 2))).not.toBe(base);
		expect(treatmentKey(ligne('99.97', { invoiceId: 102 }))).not.toBe(base);
		expect(treatmentKey(ligne('99.97', { invoiceAmount: '100.01' }))).not.toBe(base);
		expect(treatmentKey(ligne('99.97', { unpaidReminderFees: '5.00' }))).not.toBe(base);
		expect(treatmentKey(ligne('98.00'))).toBe(base);
		expect(treatmentKey(ligne('7.77', null))).toBeNull();
	});

	it('une ligne marquée est non traitée tant que sa clé n’a pas de traitement', () => {
		const p = ligne('99.97');
		const vide = new Map<string, GapTreatmentChoice>();
		expect(isUntreatedGap(p, vide)).toBe(true);
		const traite = new Map([[treatmentKey(p) as string, account]]);
		expect(isUntreatedGap(p, traite)).toBe(false);
		// La candidate a changé : la clé ne correspond plus, la marque revient.
		expect(isUntreatedGap(ligne('99.97', { invoiceAmount: '100.01' }), traite)).toBe(true);
	});

	it('une ligne sans écart n’est jamais en cause ; une ligne illisible l’est toujours', () => {
		expect(isUntreatedGap(ligne('100.00'), new Map())).toBe(false);
		expect(isUntreatedGap(ligne('7.77', null), new Map())).toBe(false);
		expect(isUntreatedGap(ligne('abc'), new Map())).toBe(true);
	});
});

describe('acceptItemOf — l’élément du lot d’une ligne', () => {
	it('sans écart : invoice, supplier_invoice, rule, comme avant', () => {
		expect(acceptItemOf(ligne('100.00'), undefined)).toEqual({
			type: 'invoice',
			bankTransactionId: 1,
			invoiceId: 101,
		});
		expect(
			acceptItemOf(
				ligne('-42.15', {
					candidateType: 'supplier_invoice',
					invoiceId: null,
					supplierInvoiceId: 55,
					invoiceAmount: '42.15',
				}),
				undefined,
			),
		).toEqual({ type: 'supplier_invoice', bankTransactionId: 1, supplierInvoiceId: 55 });
		expect(
			acceptItemOf(
				ligne('7.77', {
					candidateType: 'rule',
					invoiceId: null,
					invoiceAmount: null,
					ruleId: 3,
					counterpartyAccountId: 3000,
				}),
				undefined,
				// Fusion de l'Epic 101 dans release/2026-12-18 : `vatCodeId` obligatoire (PR #1997).
				{ ruleExtras: { vatCodeId: null } },
			),
		).toEqual({ type: 'rule', bankTransactionId: 1, ruleId: 3, counterpartyAccountId: 3000, vatCodeId: null });
	});

	it('traitée « compte » : règlement d’une pièce avec le compte confirmé (M18)', () => {
		expect(
			acceptItemOf(ligne('99.97'), { kind: 'account', gap: -300n, accountId: 6960, accountLabel: '6960' }),
		).toEqual({ type: 'invoice_group', bankTransactionId: 1, invoiceIds: [101], differenceAccountId: 6960 });
	});

	it('fournisseur traitée « compte » : supplier_invoice_group d’une facture (M33)', () => {
		expect(
			acceptItemOf(
				ligne('-42.20', {
					candidateType: 'supplier_invoice',
					invoiceId: null,
					supplierInvoiceId: 55,
					invoiceAmount: '42.15',
				}),
				{ kind: 'account', gap: 500n, accountId: 6940, accountLabel: '6940' },
			),
		).toEqual({
			type: 'supplier_invoice_group',
			bankTransactionId: 1,
			supplierInvoiceIds: [55],
			differenceAccountId: 6940,
		});
	});

	it('traitée « perte » : invoice (paiement partiel), le solde suit après le lot', () => {
		expect(acceptItemOf(ligne('99.60'), { kind: 'loss', gap: -4_000n })).toEqual({
			type: 'invoice',
			bankTransactionId: 1,
			invoiceId: 101,
		});
	});

	it('les champs propres à la règle passent par ruleExtras, et seulement pour une règle (M3, PR #1997)', () => {
		const regle = ligne('7.77', {
			candidateType: 'rule',
			invoiceId: null,
			invoiceAmount: null,
			ruleId: 3,
			counterpartyAccountId: 3000,
		});
		// Le champ de la PR #1997 (`vatCodeId`), présent sur le type depuis la fusion de l'Epic 101
		// dans release/2026-12-18.
		const ruleExtras: RuleItemExtras = { vatCodeId: 12 };
		expect(acceptItemOf(regle, undefined, { ruleExtras })).toEqual({
			type: 'rule',
			bankTransactionId: 1,
			ruleId: 3,
			counterpartyAccountId: 3000,
			vatCodeId: 12,
		});
		expect(acceptItemOf(ligne('100.00'), undefined, { ruleExtras })).toEqual({
			type: 'invoice',
			bankTransactionId: 1,
			invoiceId: 101,
		});
		// Sans `ruleExtras`, une règle n'a pas d'élément : `vatCodeId` est obligatoire.
		expect(() => acceptItemOf(regle, undefined)).toThrow();
	});

	it('ligne sans candidate ou candidate incomplète → erreur', () => {
		expect(() => acceptItemOf(ligne('7.77', null), undefined)).toThrow();
		expect(() => acceptItemOf(ligne('7.77', { invoiceId: null }), undefined)).toThrow();
	});
});

describe('settleLossesAfterBatch — le solde des lignes « perte » acceptées', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	const lossLine = (txId: number, invoiceId: number) => ({
		bankTransactionId: txId,
		invoiceId,
		transaction: { valueDate: '2026-05-15', bookingDate: '2026-05-14' },
		remaining: '0.40',
	});

	it('une ligne après l’autre, à la date de paiement, sans second paiement (M40)', async () => {
		const ordre: string[] = [];
		mockInvoices.getInvoice.mockImplementation(async (id: number) => {
			ordre.push(`get ${id}`);
			return { id, version: 7, amountDue: '0.40' } as never;
		});
		mockInvoices.writeOffInvoice.mockImplementation(async (id: number) => {
			ordre.push(`write-off ${id}`);
			return { journalEntryId: 9 } as never;
		});
		const echecs = await settleLossesAfterBatch(
			[lossLine(1, 101), lossLine(2, 102), lossLine(3, 103)],
			new Set([1, 3]),
		);
		expect(echecs).toEqual([]);
		expect(ordre).toEqual(['get 101', 'write-off 101', 'get 103', 'write-off 103']);
		expect(mockInvoices.writeOffInvoice).toHaveBeenCalledWith(101, {
			nature: 'bad_debt',
			settledOn: '2026-05-15',
			version: 7,
		});
		expect(mockInvoices.settleInvoice).not.toHaveBeenCalled();
	});

	it('un solde refusé ou non confirmé se range, ligne par ligne', async () => {
		mockInvoices.getInvoice.mockResolvedValue({ version: 7, amountDue: '0.40' } as never);
		mockInvoices.writeOffInvoice
			.mockRejectedValueOnce({ code: 'WRITE_OFF_ACCOUNT_NOT_CONFIGURED', message: 'Compte manquant', status: 400 })
			.mockRejectedValueOnce({ code: 'TIMEOUT', message: 'délai', status: 0 });
		const echecs = await settleLossesAfterBatch([lossLine(1, 101), lossLine(2, 102)], new Set([1, 2]));
		expect(echecs).toEqual([
			{ bankTransactionId: 1, invoiceId: 101, status: 'write-off-failed', reason: 'Compte manquant', remaining: '0.40' },
			{ bankTransactionId: 2, invoiceId: 102, status: 'unconfirmed', reason: '', remaining: '0.40' },
		]);
	});

	it('H1 — le reste dû relu a changé (900.04 pour 0.04 attendu) : aucun solde, « montant changé »', async () => {
		mockInvoices.getInvoice.mockResolvedValue({ id: 101, version: 7, amountDue: '900.04' } as never);
		const echecs = await settleLossesAfterBatch([{ ...lossLine(1, 101), remaining: '0.04' }], new Set([1]));
		expect(mockInvoices.writeOffInvoice).not.toHaveBeenCalled();
		expect(echecs).toEqual([
			{
				bankTransactionId: 1,
				invoiceId: 101,
				status: 'amount-changed',
				reason: '',
				remaining: '0.04',
				amountDue: '900.04',
			},
		]);
	});

	it('H1 — égalité numérique, non textuelle (0.4 = 0.40 = 0.4000), et une fraction de centime arrondie comme le serveur', async () => {
		for (const amountDue of ['0.4', '0.40', '0.4000', '0.4049']) {
			mockInvoices.writeOffInvoice.mockClear();
			mockInvoices.getInvoice.mockResolvedValue({ id: 101, version: 7, amountDue } as never);
			mockInvoices.writeOffInvoice.mockResolvedValue({ journalEntryId: 9 } as never);
			expect(await settleLossesAfterBatch([lossLine(1, 101)], new Set([1]))).toEqual([]);
			expect(mockInvoices.writeOffInvoice).toHaveBeenCalledTimes(1);
		}
	});

	it('H1 — reste dû absent ou illisible à la relecture : aucun solde, non confirmé', async () => {
		for (const amountDue of [null, undefined, 'abc']) {
			mockInvoices.writeOffInvoice.mockClear();
			mockInvoices.getInvoice.mockResolvedValue({ id: 101, version: 7, amountDue } as never);
			const echecs = await settleLossesAfterBatch([lossLine(1, 101)], new Set([1]));
			expect(mockInvoices.writeOffInvoice).not.toHaveBeenCalled();
			expect(echecs).toMatchObject([{ status: 'unconfirmed' }]);
		}
	});
});

// Story 116-2a (#223, AC-6 à AC-8) — la ligne d'un loyer payé en moins.
describe('un loyer payé en moins (116-2a)', () => {
	const reglages = (threshold: string | null = '0.05', roundingAccountId: number | null = 6960) =>
		({
			settings: null,
			designated: { roundingAccountId, bankFeesAccountId: 6940 },
			maxDifference: '5.00',
			threshold,
		}) as unknown as Exclude<RentSettings, null | undefined>;
	const loyer = (paye: string, over: Partial<ReconciliationCandidate> = {}, tx = 1) =>
		ligne(paye, { invoiceAmount: '1500.00', leaseKind: 'rent', ...over }, tx);
	const abandon: GapTreatmentChoice = { kind: 'account', gap: -300n, accountId: 6960, accountLabel: '6960' };
	const garde: GapTreatmentChoice = { kind: 'partial', gap: -300n };
	const retenu = (p: ReconciliationProposal, t: GapTreatmentChoice) => new Map([[treatmentKey(p) as string, t]]);

	it('à 100 francs d’écart : rien à traiter, la phrase du reste, et `invoice` au lot', () => {
		const p = loyer('1400.00');
		expect(rentRest(p, reglages())).toBe('partial');
		expect(gapToTreat(p, reglages())).toBeNull();
		expect(isUntreatedGap(p, new Map(), reglages())).toBe(false);
		expect(rentPartialText(proposalGap(p))?.replace(/[’']/g, '')).toBe(
			'1400.00 payé pour 1500.00 dû ; il restera 100.00 à payer.',
		);
		expect(acceptItemOf(p, undefined)).toEqual({ type: 'invoice', bankTransactionId: 1, invoiceId: 101 });
	});

	it('jusqu’au seuil : à traiter, puis chaque réponse suffit, avec son élément du lot', () => {
		const p = loyer('1499.97');
		expect(rentRest(p, reglages())).toBe('ask');
		expect(isUntreatedGap(p, new Map(), reglages())).toBe(true);
		for (const t of [garde, abandon]) expect(isUntreatedGap(p, retenu(p, t), reglages())).toBe(false);
		expect(acceptItemOf(p, garde)).toEqual({ type: 'invoice', bankTransactionId: 1, invoiceId: 101 });
		expect(acceptItemOf(p, abandon)).toEqual({
			type: 'invoice_group',
			bankTransactionId: 1,
			invoiceIds: [101],
			differenceAccountId: 6960,
		});
		expect(treatedText(garde, proposalGap(p))).toContain('il restera 0.03 à payer.');
	});

	it('réglages pas encore lus : la ligne attend ; illisibles : le reste demeure dû', () => {
		const p = loyer('1499.97');
		expect(rentRest(p, undefined)).toBe('pending');
		expect(isUntreatedGap(p, new Map(), undefined)).toBe(true);
		expect(rentRest(p, null)).toBe('partial');
		expect(isUntreatedGap(p, new Map(), null)).toBe(false);
	});

	it('abandon retenu, puis seuil mis à 0 ou compte changé : il ne part pas', () => {
		const p = loyer('1499.97');
		const choix = retenu(p, abandon);
		expect(treatmentOf(p, choix, reglages('0.00'))).toBeUndefined();
		expect(acceptItemOf(p, treatmentOf(p, choix, reglages('0.00')))).toEqual({
			type: 'invoice',
			bankTransactionId: 1,
			invoiceId: 101,
		});
		expect(treatmentOf(p, choix, reglages('0.05', 6999))).toBeUndefined();
		expect(treatmentOf(p, choix, reglages())).toBe(abandon);
		const relu = standingTreatments([p], choix, reglages('0.00'));
		expect([...relu.lost]).toEqual([1]);
		expect(relu.treatments.size).toBe(0);
	});

	it('au rechargement : la réponse d’un loyer changé tombe et se dit, celle d’une facture ordinaire tombe', () => {
		const avant = [loyer('1499.97'), ligne('99.97', { invoiceId: 7 }, 2), loyer('1499.97', { invoiceId: 8 }, 3)];
		const choix = new Map(avant.map((p) => [treatmentKey(p) as string, abandon]));
		const apres = [
			loyer('1499.97', { invoiceAmount: '1499.98' }),
			ligne('99.97', { invoiceId: 7, invoiceAmount: '99.98' }, 2),
			loyer('1499.97', { invoiceId: 8 }, 3),
		];
		const r = carryTreatments(avant, apres, choix);
		expect([...r.lost]).toEqual([1]);
		expect([...r.treatments.keys()]).toEqual([treatmentKey(apres[2])]);
	});

	it('facture ordinaire, décompte de charges, loyer exact ou payé en trop : la règle ne joue pas', () => {
		for (const p of [
			ligne('99.97'),
			loyer('1499.97', { leaseKind: 'statement' }),
			loyer('1500.00'),
			loyer('1500.03'),
		]) {
			expect(rentRest(p, reglages())).toBeNull();
			expect(gapToTreat(p, reglages())).toEqual(proposalGap(p));
		}
	});
});
