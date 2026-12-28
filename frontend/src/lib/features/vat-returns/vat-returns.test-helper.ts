/**
 * Story 84-3b — fixtures des tests de l'écran du dépôt : une année et ses périodes avec leur statut
 * de dépôt, le détail d'un décompte (chiffres de l'instantané **différents** de ceux du formulaire de
 * `vat-form.test-helper.ts`), les erreurs simulées et un `i18nMsg` simulé par son repli.
 * ⚠️ Module de test.
 */

import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import { chiffres } from '$lib/features/vat-form/vat-form.test-helper';
import type {
	VatAnnualPeriod,
	VatAnnualReconciliation,
	VatFilingFormState,
	VatFilingPeriod,
	VatPeriodFiling,
	VatReturnDelta,
	VatReturnDetail,
	VatReturnSummary,
	VatReturnsOfYear,
	VatPaymentProposal,
	VatSettlement,
	VatSettlementProposal,
	VatSettlementSettled,
} from './vat-returns.types';

/**
 * Story 84-5 — une concordance annuelle 2025, trimestrielle, **prête** : quatre périodes déposées,
 * une vente ajoutée au 2e trimestre (rouvert) : différence de 200.00 au chiffre 200, 16.20 d'impôt.
 */
export function concordanceAnnuelle(p: Partial<VatAnnualReconciliation> = {}): VatAnnualReconciliation {
	const periode = (n: number, q: Partial<VatAnnualPeriod> = {}): VatAnnualPeriod => ({
		period: n,
		from: '2025-01-01',
		till: '2025-12-31',
		required: true,
		filing: filing({ status: 'filed', currentReturnId: 10 + n, revision: 1, filedAt: '2026-01-20T09:00:00' }),
		figures: [],
		linesDelta: 0,
		...q,
	});
	return {
		year: 2025,
		from: '2025-01-01',
		till: '2025-12-31',
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'agreed',
		roundPayableTo5ct: false,
		ready: true,
		provisional: false,
		blocking: [],
		notices: [{ code: 'PERIOD_REOPENED', params: { periods: [{ period: 2, declaredDelta: [] }] }, message: 'serveur' }],
		deadlines: [
			{
				fiscalYearId: 1,
				fiscalYearName: 'Exercice 2025',
				fiscalYearEnd: '2025-12-31',
				assumedFiscalYearEnd: false,
				correctionDay: '2026-06-29',
				deadlinePeriod: { year: 2026, period: 2, from: '2026-04-01', till: '2026-06-30', periodicityAssumed: false },
				filingDue: '2026-08-31',
				finalizedOn: '2026-08-28',
				finalized: false,
				deadlinePassed: false,
				status: 'open',
			},
		],
		annual: null,
		figures: [
			{ box: 200, filed: '10000.00', ledger: '10200.00', delta: '200.00', declared: null },
			{ box: 299, filed: '10000.00', ledger: '10200.00', delta: '200.00', declared: null },
			{ box: 400, filed: '50.00', ledger: '50.00', delta: '0.00', declared: null },
			{ box: 500, filed: '760.00', ledger: '776.20', delta: '16.20', declared: null },
		],
		suppliesPerRate: [
			{
				box: 303,
				category: 'normal',
				rate: '8.10',
				filedBase: '10000.00',
				ledgerBase: '10200.00',
				deltaBase: '200.00',
				filedTax: '810.00',
				ledgerTax: '826.20',
				deltaTax: '16.20',
			},
		],
		acquisitions: [],
		totals: {
			taxDue: { filed: '810.00', ledger: '826.20', delta: '16.20' },
			inputTax: { filed: '50.00', ledger: '50.00', delta: '0.00' },
			payable: { filed: '760.00', ledger: '776.20', delta: '16.20', declared: null },
			payableRounded: { delta: '16.20' },
		},
		periods: [
			periode(1),
			periode(2, {
				filing: filing({ status: 'reopened', currentReturnId: 12, revision: 1, filedAt: '2025-07-10T09:00:00' }),
				figures: [{ box: 200, filed: '2000.00', ledger: '2200.00', delta: '200.00' }],
				linesDelta: 1,
			}),
			periode(3),
			periode(4),
		],
		lines: [
			{
				journalEntryId: 41,
				journalEntryLineId: 410,
				entryNumber: 17,
				entryDate: '2025-05-12',
				accountId: 3,
				accountNumber: '3200',
				vatCodeId: 5,
				vatCode: 'V81',
				rateCategory: 'normal',
				vatRole: 'base',
				lineAmount: '-200.00',
				formBox: 303,
				rate: '8.10',
				amount: '16.20',
				baseAmount: '200.00',
			},
		],
		...p,
	};
}

/** Un statut de dépôt ; `none` par défaut. */
export function filing(p: Partial<VatPeriodFiling> = {}): VatPeriodFiling {
	return { status: 'none', currentReturnId: null, revision: null, filedAt: null, draftId: null, ...p };
}

/** Une période de la liste de l'année. */
export function periodeDeDepot(
	number: number,
	f: Partial<VatPeriodFiling> = {},
	p: Partial<VatFilingPeriod> = {},
): VatFilingPeriod {
	return {
		number,
		calendarFrom: '2025-01-01',
		calendarTill: '2025-03-31',
		from: '2025-01-01',
		till: '2025-03-31',
		provisional: false,
		available: true,
		unavailableReason: null,
		filing: filing(f),
		...p,
	};
}

/** Le nombre de périodes d'une périodicité. */
const NOMBRE: Record<VatPeriodicity, number> = { monthly: 12, quarterly: 4, half_yearly: 2, yearly: 1 };

/** Une année : `n` périodes de la périodicité, statuts donnés par numéro. */
export function annee(
	year: number,
	periodicity: VatPeriodicity = 'quarterly',
	statuts: Record<number, Partial<VatPeriodFiling>> = {},
): VatReturnsOfYear {
	return {
		year,
		periodicity,
		periods: Array.from({ length: NOMBRE[periodicity] }, (_, i) => periodeDeDepot(i + 1, statuts[i + 1] ?? {})),
		returns: [],
	};
}

/** Le détail d'un décompte : un brouillon initial de 2025, 2e trimestre, par défaut. */
export function decompte(p: Partial<VatReturnDetail> = {}): VatReturnDetail {
	return {
		id: 7,
		year: 2025,
		period: 2,
		periodStart: '2025-04-01',
		periodEnd: '2025-06-30',
		kind: 'initial',
		revision: 1,
		status: 'draft',
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'agreed',
		roundPayableTo5ct: false,
		figures: chiffres({ 200: '4321.00', 299: '4321.00', 400: '11.11', 500: '338.89' }),
		suppliesPerRate: [{ box: 303, category: 'normal', rate: '8.10', base: '4321.00', tax: '350.00' }],
		acquisitions: [],
		totals: {
			taxDue: '350.00',
			inputTax: '11.11',
			payable: '338.89',
			payableRounded: '338.89',
			acquisitionBase: '0.00',
			acquisitionTax: '0.00',
		},
		computedAmountDue: '338.89',
		amountDue: null,
		xmlSha256: null,
		rfReference: null,
		filedAt: null,
		filedBy: null,
		filedByLabel: null,
		supersedesId: null,
		reopenedAt: null,
		reopenedBy: null,
		reopenedByLabel: null,
		reopenReason: null,
		version: 0,
		createdAt: '2025-07-03T08:15:00',
		// Story 87-5b (AC-9) — aucun acompte imputé par défaut.
		instalments: null,
		...p,
	};
}

/** Une version déposée (id 8, révision 1). */
export function depose(p: Partial<VatReturnDetail> = {}): VatReturnDetail {
	return decompte({
		id: 8,
		status: 'filed',
		filedAt: '2025-07-10T09:30:00',
		filedBy: 1,
		filedByLabel: 'admin',
		xmlSha256: 'abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789',
		version: 1,
		...p,
	});
}

/** Story 84-4b — une entrée de `returns[]` (version 8, initiale, déposée, T2 2025). */
export function resume(p: Partial<VatReturnSummary> = {}): VatReturnSummary {
	return {
		id: 8,
		period: 2,
		kind: 'initial',
		revision: 1,
		status: 'filed',
		computedAmountDue: '338.89',
		amountDue: null,
		filedAt: '2025-07-10T09:30:00',
		createdAt: '2025-07-03T08:15:00',
		version: 1,
		filedBy: 1,
		filedByLabel: 'admin',
		supersedesId: null,
		supersededById: null,
		reopenedAt: null,
		reopenedBy: null,
		reopenedByLabel: null,
		reopenReason: null,
		...p,
	};
}

/** Un total du delta. */
function total(previous: string, current: string, delta: string) {
	return { previous, current, delta };
}

/** Story 84-4b — un `delta` servi (v1 → v2), un écart non nul au chiffre 200 et aux totaux. */
export function deltaServi(p: Partial<VatReturnDelta> = {}): VatReturnDelta {
	return {
		supersededId: 8,
		revision: 2,
		previousRevision: 1,
		figures: [
			{ box: 200, previous: '4321.00', current: '4821.00', delta: '500.00' },
			{ box: 400, previous: '11.11', current: '11.11', delta: '0.00' },
		],
		suppliesPerRate: [],
		acquisitions: [],
		totals: {
			taxDue: total('350.00', '390.50', '40.50'),
			inputTax: total('11.11', '11.11', '0.00'),
			payable: total('338.89', '379.39', '40.50'),
			payableRounded: total('338.89', '379.39', '40.50'),
			acquisitionBase: total('0.00', '0.00', '0.00'),
			acquisitionTax: total('0.00', '0.00', '0.00'),
		},
		...p,
	};
}

/** Story 84-4b — un delta entièrement nul (rectificatif préparé sans correction). */
export function deltaNul(): VatReturnDelta {
	const zero = (v: string) => total(v, v, '0.00');
	return deltaServi({
		figures: [{ box: 200, previous: '4321.00', current: '4321.00', delta: '0.00' }],
		totals: {
			taxDue: zero('350.00'),
			inputTax: zero('11.11'),
			payable: zero('338.89'),
			payableRounded: zero('338.89'),
			acquisitionBase: zero('0.00'),
			acquisitionTax: zero('0.00'),
		},
	});
}

/** L'état d'un formulaire servi, période terminée, sans bloquant. */
export function formServi(p: Partial<VatFilingFormState> = {}): VatFilingFormState {
	return { served: true, blocking: false, provisional: false, unavailableReason: null, ...p };
}

/** Une erreur de l'API simulée (`isApiError` n'est pas mocké). */
export function erreur(status: number, code: string, details?: Record<string, unknown>, message?: string) {
	return { status, code, message: message ?? `refus ${code}`, details };
}

/** `i18nMsg` simulé : la table donnée, sinon le repli, variables `{ $x }` substituées. */
export function traduireAvec(messages: Record<string, string>) {
	return (key: string, fallback: string, args?: Record<string, unknown>) => {
		const raw = messages[key] ?? fallback;
		return args ? raw.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : raw;
	};
}

/** Une promesse dont on décide la résolution (réponses tardives). */
export { differee } from '$lib/features/vat-form/vat-form.test-helper';

// ---------------------------------------------------------------------------
// Story tva4b-5 — la comptabilisation (tva4b-1) et le paiement (tva4b-3).
// ---------------------------------------------------------------------------

/** Une proposition d'écriture de décompte : T2 2025, deux comptes de TVA, le compte de décompte. */
export function propositionDeDecompte(p: Partial<VatSettlementProposal> = {}): VatSettlementProposal {
	return {
		date: '2025-06-30',
		defaultDate: '2025-06-30',
		dateMoved: null,
		periodFrom: '2025-04-01',
		periodTill: '2025-06-30',
		label: 'Décompte TVA du 01.04.2025 au 30.06.2025',
		basis: 'initial',
		previousEntries: [],
		lines: [
			{ accountId: 21, accountNumber: '2200', accountName: 'TVA due', kind: 'vat', debit: '350.00', credit: '0.00' },
			{ accountId: 11, accountNumber: '1170', accountName: 'Impôt préalable', kind: 'vat', debit: '0.00', credit: '11.11' },
			{ accountId: 22, accountNumber: '2201', accountName: 'Décompte TVA', kind: 'settlement', debit: '0.00', credit: '338.89' },
		],
		totals: { debit: '350.00', credit: '350.00' },
		settlementAmount: '338.89',
		rounding: null,
		nothingToPost: false,
		fingerprint: 'fp-1',
		warnings: [],
		blockers: [],
		...p,
	};
}

/** `GET …/settlement` d'un décompte déposé non comptabilisé (`state = proposed`). */
export function vueProposee(p: Partial<VatSettlementProposal> = {}, version = 3): VatSettlement {
	return { vatReturnId: 8, version, state: 'proposed', proposal: propositionDeDecompte(p), settled: null };
}

/** `GET …/settlement` d'un décompte comptabilisé (`state = settled`). */
export function vueComptabilisee(p: Partial<VatSettlementSettled> = {}, version = 4): VatSettlement {
	return {
		vatReturnId: 8,
		version,
		state: 'settled',
		proposal: null,
		settled: { entry: { id: 501, number: 42, date: '2025-06-30' }, cancellable: true, cancelBlockedBy: null, ...p },
	};
}

/** Une proposition de paiement lue du PDF du portail ; rien trouvé par défaut. */
export function propositionDePaiement(p: Partial<VatPaymentProposal> = {}): VatPaymentProposal {
	return {
		vatReturnId: 8,
		version: 9,
		current: { rfReference: null, amountDue: null },
		comparison: { basis: 'return', computedAmountDue: '338.89', periodTotal: null },
		rfReference: { status: 'not_found', value: null, formatted: null, source: null, documentId: null, candidates: [] },
		amountDue: {
			status: 'not_found',
			value: null,
			direction: 'payment',
			source: null,
			documentId: null,
			matchesComputed: false,
			candidates: [],
		},
		documents: [],
		notices: [],
		...p,
	};
}
