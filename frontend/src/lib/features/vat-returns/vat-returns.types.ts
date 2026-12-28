/**
 * Story 84-3b (AC-1) — types de l'écran du dépôt des décomptes de TVA : miroir des réponses de
 * `/api/v1/vat-returns` (Story 84-3a, AC-5, AC-7, AC-9, AC-10 ; sérialisation `camelCase`).
 *
 * Les montants sont des **chaînes décimales** : l'écran ne calcule rien. Les chiffres d'un
 * décompte (`figures`, `suppliesPerRate`, `acquisitions`, `totals`) ont **la même forme** que
 * ceux du formulaire de la période : leurs types se réemploient de `vat-form.types.ts`.
 * `revision` (affichée) ≠ `version` (verrou optimiste, envoyée dans les corps) — C-0-4.
 */

import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import type { VatReturnInstalments } from '$lib/features/vat-instalments/vat-instalments.types';
import type {
	VatFormActivityLine,
	VatFormFigure,
	VatFormRateLine,
	VatFormTotals,
	VatFormUnavailableReason,
} from '$lib/features/vat-form/vat-form.types';

/** Statut d'une période (`filing.status`) ; une valeur inconnue (bundle périmé) reste une chaîne. */
export type VatFilingStatus = 'none' | 'draft' | 'filed' | 'reopened';

/** Statut d'un décompte (`VatReturnStatus`, 84-1). */
export type VatReturnStatus = 'draft' | 'filed' | 'reopened' | 'superseded';

/** Genre d'un décompte (`VatReturnKind`, 84-1). */
export type VatReturnKind = 'initial' | 'correction' | 'annual';

/** Le statut de dépôt d'une période (`StatutDepot`). */
export interface VatPeriodFiling {
	status: VatFilingStatus | string;
	currentReturnId: number | null;
	revision: number | null;
	filedAt: string | null;
	draftId: number | null;
}

/** Une période de l'année et son statut de dépôt. */
export interface VatFilingPeriod {
	number: number;
	calendarFrom: string;
	calendarTill: string;
	from: string | null;
	till: string | null;
	provisional: boolean;
	available: boolean;
	unavailableReason: VatFormUnavailableReason | null;
	filing: VatPeriodFiling;
}

/** Un décompte de la liste de l'année (`ResumeDuDepot`). */
export interface VatReturnSummary {
	id: number;
	period: number;
	kind: VatReturnKind | string;
	revision: number;
	status: VatReturnStatus | string;
	computedAmountDue: string;
	amountDue: string | null;
	filedAt: string | null;
	createdAt: string;
	version: number;
	// Story 84-4b (84-4a AC-16) — l'historique d'une période : champs livrés par 84-4a.
	filedBy?: number | null;
	/** Libellé de l'auteur du dépôt, rendu par le serveur ; `null` s'il a disparu (C-4b-10). */
	filedByLabel?: string | null;
	supersedesId?: number | null;
	/** La version déposée qui remplace celle-ci, `null` sinon. */
	supersededById?: number | null;
	reopenedAt?: string | null;
	reopenedBy?: number | null;
	reopenedByLabel?: string | null;
	reopenReason?: string | null;
}

/** `GET /api/v1/vat-returns?year=` (`DepotsDeLAnnee`). */
export interface VatReturnsOfYear {
	year: number;
	/** La périodicité de l'année ; `null` si l'année n'est pas réglée. */
	periodicity: VatPeriodicity | null;
	periods: VatFilingPeriod[];
	returns: VatReturnSummary[];
}

/** Story 86-9 — une ligne que Kesh ne compte pas (`linesNotCounted`, `VAT_RETURN_LINES_NOT_COUNTED`). */
export interface VatReturnLineNotCounted {
	lineId?: number;
	entryId?: number;
	entryNumber?: number;
	amount?: string;
	expected?: string;
	reason?: string;
	variant?: string;
	origin?: string;
	remedy?: string;
	obstacles?: string[];
	turnoverGap?: string;
}

/** Ce que les lignes non comptées font au chiffre d'affaires déclaré : deux sommes, jamais compensées. */
export interface VatReturnLinesNotCountedTotals {
	turnoverTooLow?: string;
	turnoverNotReduced?: string;
}

/** `details` de `409 VAT_RETURN_LINES_NOT_COUNTED` (dépôt et fichier XML d'une période). */
export interface VatReturnLinesNotCountedDetails extends VatReturnLinesNotCountedTotals {
	lines?: VatReturnLineNotCounted[];
}

/** `GET /api/v1/vat-returns/{id}` (`DetailDuDepot`). */
export interface VatReturnDetail {
	id: number;
	year: number;
	period: number;
	periodStart: string;
	periodEnd: string;
	kind: VatReturnKind | string;
	revision: number;
	status: VatReturnStatus | string;
	method: string;
	periodicity: VatPeriodicity | string;
	consideration: string;
	roundPayableTo5ct: boolean;
	figures: VatFormFigure[];
	suppliesPerRate: VatFormRateLine[];
	/**
	 * Story 86-5b (AC-11) — les lignes par activité figées (méthode simple) ; omises en effective,
	 * lues comme `[]`. Numéro, libellé et taux net de l'instantané (C-5b-13).
	 */
	suppliesPerActivity?: VatFormActivityLine[];
	acquisitions: VatFormRateLine[];
	/** Story 86-9 — les lignes que Kesh ne compte pas, à confirmer au dépôt (confirmées, une fois déposé) ; omises sinon. */
	linesNotCounted?: VatReturnLineNotCounted[];
	/** Omis quand aucune de ces lignes n'est une vente. */
	linesNotCountedTotals?: VatReturnLinesNotCountedTotals;
	totals: VatFormTotals;
	computedAmountDue: string;
	amountDue: string | null;
	xmlSha256: string | null;
	rfReference: string | null;
	filedAt: string | null;
	filedBy: number | null;
	filedByLabel: string | null;
	supersedesId: number | null;
	reopenedAt: string | null;
	reopenedBy: number | null;
	reopenedByLabel: string | null;
	reopenReason: string | null;
	version: number;
	createdAt: string;
	/** Story 84-4b (84-4a AC-11) — l'écart d'un rectificatif ; `null` (ou absent) sinon. */
	delta?: VatReturnDelta | null;
	/** Story 84-4b — les notices de la réponse d'un geste (réouverture, rectificatif) ; absentes à la lecture. */
	notices?: VatReturnNotice[];
	// Story tva4b-5 (D-1 (e), D-2 (c)) — champs servis par tva4b-1 et tva4b-3 ; facultatifs ici pour
	// les fixtures antérieures, toujours présents dans une réponse du serveur.
	/** L'écriture de décompte passée (tva4b-1), `null` sinon. */
	settlementEntryId?: number | null;
	/**
	 * Story tva4b-6 (revue de code P2, M1, Q-0-5) — cette version attend sa comptabilisation, le
	 * geste lui étant ouvert (déposée, méthode servie, sans écriture de décompte) : règle du serveur,
	 * la même que `vatReturn.settlementPending` d'une candidate de paiement. Absent (serveur
	 * antérieur) : le panneau de paiement n'avertit pas.
	 */
	settlementPending?: boolean;
	/** L'écriture de paiement rapprochée (tva4b-4), `null` sinon. */
	paymentEntryId?: number | null;
	/** L'échéance de paiement calculée par le serveur ; `null` : concordance, montant nul, brouillon. */
	paymentDueDate?: string | null;
	/** Le statut du paiement servi (`null` sur un brouillon). */
	paymentStatus?: VatPaymentStatus | string | null;
	/** Premier jour de retard d'un `overdue`, `null` sinon. */
	interestFrom?: string | null;
	/**
	 * Story 87-5b (AC-9) — les acomptes imputés (87-5a AC-10) : non `null` pour la version initiale
	 * de la période unique d'une année annuelle, remplacée comprise ; `null` sinon.
	 */
	instalments?: VatReturnInstalments | null;
}

// ---------------------------------------------------------------------------
// Story tva4b-5 — comptabiliser (tva4b-1) et payer (tva4b-3) un décompte déposé.
// ---------------------------------------------------------------------------

/** Statut du paiement servi (tva4b-3 AC-22). */
export type VatPaymentStatus = 'open' | 'paid' | 'overdue' | 'nothing_due';

/** Un avertissement ou un blocage de la proposition (`Constat`) : code, params, message traduit. */
export type VatSettlementNotice = VatReturnNotice;

/** Une ligne proposée de l'écriture de décompte (`LigneVue`). */
export interface VatSettlementLine {
	accountId: number;
	accountNumber: string;
	accountName: string;
	kind: 'vat' | 'settlement' | 'rounding' | 'previous' | string;
	debit: string;
	credit: string;
}

/** Une écriture de décompte d'une version précédente, déjà passée (`EcritureAnterieure`). */
export interface VatSettlementPreviousEntry {
	entryId: number;
	entryNumber: number;
	entryDate: string;
	returnId: number;
	revision: number;
}

/** La proposition de l'écriture de décompte (`Proposition`, tva4b-1 AC-11). */
export interface VatSettlementProposal {
	/** `null` : aucune date proposable (blocage `VAT_SETTLEMENT_DATE_UNAVAILABLE`). */
	date: string | null;
	defaultDate: string | null;
	dateMoved: Record<string, unknown> | null;
	periodFrom: string;
	periodTill: string;
	label: string;
	basis: 'initial' | 'correction' | 'annual' | string;
	previousEntries: VatSettlementPreviousEntry[];
	lines: VatSettlementLine[];
	totals: { debit: string; credit: string };
	/** Signé, dû positif. */
	settlementAmount: string;
	rounding: { amount: string; accountId: number | null; proposedAccountId: number | null } | null;
	nothingToPost: boolean;
	fingerprint: string;
	warnings: VatSettlementNotice[];
	blockers: VatSettlementNotice[];
}

/** L'écriture de décompte passée (`Comptabilise`). */
export interface VatSettlementSettled {
	entry: { id: number; number: number; date: string };
	cancellable: boolean;
	cancelBlockedBy: 'VAT_SETTLEMENT_PAID' | 'VAT_SETTLEMENT_LATER_VERSION_SETTLED' | string | null;
}

/** `GET /api/v1/vat-returns/{id}/settlement` (`VueComptabilisation`). */
export interface VatSettlement {
	vatReturnId: number;
	version: number;
	state: 'proposed' | 'settled' | string;
	proposal: VatSettlementProposal | null;
	settled: VatSettlementSettled | null;
}

/** L'aperçu d'un choix (`?date=&roundingAccountId=`). */
export interface VatSettlementPreview {
	date?: string | null;
	roundingAccountId?: number | null;
}

/** Corps de `POST …/settlement`. */
export interface VatSettlementRequest {
	version: number;
	date: string;
	roundingAccountId?: number;
	fingerprint: string;
}

/** `200` de `POST …/settlement`. */
export interface VatSettlementDone {
	vatReturn: VatReturnDetail;
	entry: { id: number; number: number; date: string };
	warnings: VatSettlementNotice[];
}

/** `200` de `DELETE …/settlement`. */
export interface VatSettlementCancelled {
	vatReturn: VatReturnDetail;
	reversalEntry: { id: number; number: number; date: string };
}

/** Corps de `PUT …/payment` : `amountDue` en chaîne signée, `rfReference` `null` si vide. */
export interface VatPaymentRequest {
	version: number;
	rfReference: string | null;
	amountDue: string;
}

/** Un candidat lu dans le PDF du portail. */
export interface VatPaymentCandidate {
	value: string;
	source: string;
	documentId: number;
}

/** Statut d'une valeur lue (`proposed`, `ambiguous`, `not_found`). */
export type VatPaymentProposalStatus = 'proposed' | 'ambiguous' | 'not_found';

/** `GET …/payment/proposal` (tva4b-3 AC-17). */
export interface VatPaymentProposal {
	vatReturnId: number;
	version: number;
	current: { rfReference: string | null; amountDue: string | null };
	comparison: { basis: string; computedAmountDue: string; periodTotal: string | null };
	rfReference: {
		status: VatPaymentProposalStatus | string;
		value: string | null;
		formatted: string | null;
		source: string | null;
		documentId: number | null;
		candidates: VatPaymentCandidate[];
	};
	amountDue: {
		status: VatPaymentProposalStatus | string;
		/** Signé : un remboursement y est négatif. */
		value: string | null;
		direction: 'payment' | 'refund' | string;
		source: string | null;
		documentId: number | null;
		matchesComputed: boolean;
		candidates: VatPaymentCandidate[];
	};
	documents: { documentId: number; originalFilename: string; read: boolean; reason: string | null }[];
	notices: VatReturnNotice[];
}

/** Un chiffre des deux instantanés (`DeltaDuChiffre`, 84-4a AC-11) ; montants en chaînes. */
export interface VatReturnDeltaFigure {
	box: number;
	previous: string;
	current: string;
	delta: string;
}

/** Une ligne par taux des deux instantanés (`DeltaParTaux`). */
export interface VatReturnDeltaRate {
	box: number;
	category: string;
	rate: string;
	previousBase: string;
	currentBase: string;
	deltaBase: string;
	previousTax: string;
	currentTax: string;
	deltaTax: string;
}

/**
 * Story 86-5b (AC-14) — une ligne par activité du delta (`DeltaParActivite`, 86-5a2 AC-3) : `rate`
 * et les trois impôts valent `null` quand l'activité n'a pas de taux de la méthode (« — » à
 * l'écran). Le taux est servi normalisé (`"7.8"`) : la jointure se fait par `activityId`.
 */
export interface VatReturnDeltaActivity {
	box: number;
	activityId: number;
	activityNumber: string;
	label: string;
	rate: string | null;
	previousBase: string;
	currentBase: string;
	deltaBase: string;
	previousTax: string | null;
	currentTax: string | null;
	deltaTax: string | null;
}

/** Un total des deux instantanés (`DeltaDuTotal`). */
export interface VatReturnDeltaTotal {
	previous: string;
	current: string;
	delta: string;
}

/**
 * Le delta d'un rectificatif contre la version qu'il remplace (`DeltaDuDepot`, 84-4a AC-11).
 * **Aucun `amountDue`** (C-0-9, C-0-11, C-4b-12) ; l'écran n'en calcule rien (C-4b-3).
 */
export interface VatReturnDelta {
	/** La version comparée (= `supersedesId` du détail). */
	supersededId: number;
	revision: number;
	previousRevision: number;
	figures: VatReturnDeltaFigure[];
	suppliesPerRate: VatReturnDeltaRate[];
	/** Story 86-5b (AC-14) — les lignes par activité (méthode simple) ; omises en effective. */
	suppliesPerActivity?: VatReturnDeltaActivity[];
	acquisitions: VatReturnDeltaRate[];
	totals: {
		taxDue: VatReturnDeltaTotal;
		inputTax: VatReturnDeltaTotal;
		payable: VatReturnDeltaTotal;
		payableRounded: VatReturnDeltaTotal;
		acquisitionBase: VatReturnDeltaTotal;
		acquisitionTax: VatReturnDeltaTotal;
	};
}

/** Corps de `POST /api/v1/vat-returns/{id}/reopen` : `version` est le verrou optimiste (C-0-4). */
export interface ReopenVatReturnRequest {
	version: number;
	motif: string;
}

/** Une notice de la réponse d'un dépôt (`[{ code, params }]`, 84-4a, 84-5). */
export interface VatReturnNotice {
	code: string;
	params: Record<string, unknown>;
	/** Texte traduit par le serveur (C-4a-17) ; l'écran garde ses phrases (C-4b-8). */
	message?: string;
}

/** La proposition du verrou de période (`booksLock` de la réponse du dépôt). */
export interface VatBooksLock {
	current: string | null;
	proposedThrough: string | null;
	canAdvance: boolean;
}

/** `200` de `POST /api/v1/vat-returns/{id}/file`. */
export interface VatReturnFiled {
	vatReturn: VatReturnDetail;
	staleAcknowledged: boolean;
	booksLock: VatBooksLock;
	notices: VatReturnNotice[];
}

/** Un chiffre qui diffère entre le brouillon et le grand livre. */
export interface VatStaleFigure {
	box: number;
	snapshot: string;
	ledger: string;
}

/** Une ligne par taux qui diffère (`EcartParTaux`). */
export interface VatStaleRate {
	list: string;
	box: number;
	/** Omise pour un écart d'activité (`list === 'suppliesPerActivity'`, Story 86-5b AC-16). */
	category?: string;
	/** `null` pour une activité sans taux de la méthode (86-5a2 AC-7). */
	rate: string | null;
	snapshotBase: string;
	ledgerBase: string;
	snapshotTax: string | null;
	ledgerTax: string | null;
	/** Story 86-5b (AC-16) — l'activité d'un écart de `suppliesPerActivity`. */
	activityId?: number;
	activityNumber?: string;
	label?: string;
}

/** `details` de `409 VAT_RETURN_STALE` (`Ecarts` et `acknowledgeable`, C-0-20). */
export interface VatReturnStaleDetails {
	figures?: VatStaleFigure[];
	rates?: VatStaleRate[];
	linesAdded?: number;
	linesRemoved?: number;
	linesChanged?: number;
	lineIds?: { added: number[]; removed: number[]; changed: number[] };
	header?: { uid: boolean; organisationName: boolean };
	settingsChanged?: boolean;
	/** `{ code, reason? }` : refus du recalcul, ou `settings_changed` (non accusable). */
	reason?: { code: string; reason?: string };
	acknowledgeable?: boolean;
	/** Story 84-5 (AC-12, AC-22) — concordance annuelle : une période déposée ou rectifiée a changé. */
	basisChanged?: boolean;
	/** Story 84-5 (AC-22) — concordance annuelle : ce qui empêcherait aujourd'hui de la préparer. */
	blocking?: VatAnnualBlocking[];
}

// ---------------------------------------------------------------------------
// Story 84-5 (AC-10, AC-21) — la concordance annuelle.
// ---------------------------------------------------------------------------

/** Un blocage de la concordance annuelle (`period_not_filed`, `period_draft_pending`, …). */
export interface VatAnnualBlocking {
	code: string;
	params: Record<string, unknown>;
}

/** Une notice de la concordance annuelle ; `message` est la phrase du serveur (repli). */
export interface VatAnnualNotice {
	code: string;
	params: Record<string, unknown>;
	message?: string;
}

/** Le statut d'un délai de correction (AC-7). */
export type VatAnnualDeadlineStatus = 'open' | 'finalized' | 'deadline_passed';

/** Le délai de correction d'un exercice qui chevauche l'année (`DelaiDeCorrection`). */
export interface VatAnnualDeadline {
	fiscalYearId: number | null;
	fiscalYearName: string | null;
	fiscalYearEnd: string;
	assumedFiscalYearEnd: boolean;
	correctionDay: string;
	deadlinePeriod: { year: number; period: number; from: string; till: string; periodicityAssumed: boolean };
	filingDue: string;
	finalizedOn: string;
	finalized: boolean;
	deadlinePassed: boolean;
	status: VatAnnualDeadlineStatus | string;
}

/** Un chiffre comparé : déposé (somme des bases), grand livre, différence ; `declared` si déposée. */
export interface VatAnnualFigure {
	box: number;
	filed: string;
	ledger: string;
	delta: string;
	/** Le delta de la concordance déposée ; `null` (ou absent) sans concordance déposée. */
	declared?: string | null;
}

/** Une ligne par taux comparée (base et impôt). */
export interface VatAnnualRateLine {
	box: number;
	category: string;
	rate: string;
	filedBase: string;
	ledgerBase: string;
	deltaBase: string;
	filedTax: string;
	ledgerTax: string;
	deltaTax: string;
}

/**
 * Story 86-5b (AC-15) — une ligne par activité de la concordance annuelle (86-5a2 AC-1) : `rate`
 * et les trois impôts `null` quand l'activité n'a pas de taux de la méthode (« — » à l'écran).
 */
export interface VatAnnualActivityLine {
	box: number;
	activityId: number;
	activityNumber: string;
	label: string;
	rate: string | null;
	filedBase: string;
	ledgerBase: string;
	deltaBase: string;
	filedTax: string | null;
	ledgerTax: string | null;
	deltaTax: string | null;
}

/** Un total comparé. */
export interface VatAnnualTotal {
	filed: string;
	ledger: string;
	delta: string;
	declared?: string | null;
}

/** Les totaux comparés ; le solde arrondi n'a que son delta. */
export interface VatAnnualTotals {
	taxDue: VatAnnualTotal;
	inputTax: VatAnnualTotal;
	payable: VatAnnualTotal;
	payableRounded: { delta: string };
}

/** Un montant déclaré par la concordance pour une période (`declaredDelta`). */
export interface VatAnnualDeclaredAmount {
	box: number;
	amount: string;
}

/** Une période comparée : sa version de base et ses chiffres non nuls. */
export interface VatAnnualPeriod {
	period: number;
	from: string;
	till: string;
	required: boolean;
	filing: VatPeriodFiling;
	figures: VatAnnualFigure[];
	linesDelta: number;
	/** Présent si la concordance est déposée. */
	declaredDelta?: VatAnnualDeclaredAmount[];
	/** Présent si la concordance est déposée : la période a changé depuis. */
	changedSinceAnnual?: boolean;
}

/** Une ligne d'instantané (forme de `GET /{id}/lines`) ; ici, une ligne du delta. */
export interface VatReturnLine {
	journalEntryId: number;
	journalEntryLineId: number;
	entryNumber: number;
	entryDate: string;
	accountId: number;
	accountNumber: string;
	vatCodeId: number;
	vatCode: string;
	rateCategory: string | null;
	vatRole: string;
	lineAmount: string;
	formBox: number | null;
	rate: string | null;
	amount: string;
	baseAmount: string;
}

/** `GET /api/v1/vat-returns/annual-reconciliation?year=` (AC-10). */
export interface VatAnnualReconciliation {
	year: number;
	from: string;
	till: string;
	method: string;
	periodicity: VatPeriodicity | string;
	consideration: string;
	roundPayableTo5ct: boolean;
	ready: boolean;
	provisional: boolean;
	blocking: VatAnnualBlocking[];
	notices: VatAnnualNotice[];
	deadlines: VatAnnualDeadline[];
	annual: { draftId: number | null; filedId: number | null; filedAt: string | null } | null;
	figures: VatAnnualFigure[];
	suppliesPerRate: VatAnnualRateLine[];
	/** Story 86-5b (AC-15) — les lignes par activité (méthode simple) ; omises en effective. */
	suppliesPerActivity?: VatAnnualActivityLine[];
	acquisitions: VatAnnualRateLine[];
	totals: VatAnnualTotals;
	periods: VatAnnualPeriod[];
	lines: VatReturnLine[];
}

/** `201` de `POST /api/v1/vat-returns` pour une concordance : le détail et ses notices. */
export type VatAnnualCreated = VatReturnDetail & { notices?: VatReturnNotice[] };

/**
 * L'état du formulaire de la période, reçu de l'écran du décompte (C-3b-3) : il décide du bouton
 * *Préparer le dépôt* (C-3b-9) ; le serveur reste juge.
 */
export interface VatFilingFormState {
	/** Le formulaire de la période est servi. */
	served: boolean;
	/** Le formulaire porte un avertissement bloquant. */
	blocking: boolean;
	/** La période n'est pas terminée. */
	provisional: boolean;
	/** Motif d'indisponibilité du formulaire (83-2b), ou `null`. */
	unavailableReason: string | null;
	/** Revue de code P1 (L2) — la lecture du formulaire a échoué (erreur réseau ou du serveur). */
	error?: boolean;
	/**
	 * Story 86-5b (AC-10) — les causes des avertissements bloquants (`vatFormBlockingCauses`) :
	 * la raison et le lien de *Préparer le dépôt* en dépendent. Absent : comportement d'avant.
	 */
	blockingCauses?: { uncounted: boolean; netRateMissing: boolean };
}
