/**
 * Story 87-3b (AC-1) — types de la **transition convenu ↔ reçu** (art. 106 OTVA) : miroir exact de
 * `VueTransition` de `kesh-api::services::transition_tva` (Story 87-3a, AC-6), sérialisé en
 * `camelCase`, champs recopiés tels quels.
 *
 * Les montants sont des **chaînes décimales** : l'écran ne les convertit jamais en `number`. Les
 * listes fermées ont un repli `string` : une valeur inconnue (serveur plus récent) s'affiche sans
 * planter.
 */

/** Le sens de la transition (`SensTransition::as_str`). */
export type VatTransitionDirection = 'agreed_to_received' | 'received_to_agreed';

/** Pourquoi aucune transition ne se propose (`NonApplicable::reason`). */
export type VatTransitionReason =
	| 'year_not_set'
	| 'previous_year_not_set'
	| 'same_consideration'
	| 'method_not_served';

/** Le genre d'une pièce (`GenrePiece::as_str`). */
export type VatTransitionPieceKind = 'invoice' | 'supplierInvoice';

/** Le motif d'une pièce ignorée (`MotifIgnoree::as_str`). */
export type VatTransitionIgnoredReason =
	| 'not_coded'
	| 'not_coded_received'
	| 'already_deferred'
	| 'inconsistent_remaining'
	| 'settled_outside_method'
	| 'written_off_outside_method'
	| 'settled_outside_method_undeclared';

/** Les blocages de la confirmation, liste close (87-3a, AC-6). */
export type VatTransitionBlocker =
	| 'year_not_started'
	| 'vat_payable_account_missing'
	| 'vat_recoverable_account_missing'
	| 'deferred_account_missing'
	| 'deferred_account_ambiguous'
	| 'fiscal_year_unavailable'
	| 'period_filed'
	| 'regularization_period_filed'
	| 'regularization_fiscal_year_unavailable'
	| 'earlier_transition_pending'
	| 'later_transition_posted'
	| 'not_registered_at_date';

/** Le rôle TVA d'une ligne (`VatLineRole::as_str`). */
export type VatTransitionLineRole = 'base' | 'tax' | 'base_deferred' | 'tax_deferred';

/** Les attributs TVA d'une ligne de l'aperçu. */
export interface VatTransitionLineVat {
	codeId: number;
	role: VatTransitionLineRole | string;
	group: number;
	baseAmount: string | null;
}

/** Une ligne de l'aperçu ; compte cible non résolu → `accountId` et `accountNumber` nuls (C-3a-16). */
export interface VatTransitionLine {
	accountId: number | null;
	accountNumber: string | null;
	debit: string;
	credit: string;
	vat: VatTransitionLineVat | null;
}

/** La régularisation d'un règlement, d'un solde ou d'un avoir postérieur à la première période. */
export interface VatTransitionRegularization {
	/** Sa date, celle du geste régularisé. */
	entryDate: string;
	settlementJournalEntryId: number;
	settlementEntryNumber: number | null;
	lines: VatTransitionLine[];
}

/** Une pièce corrigée. */
export interface VatTransitionPiece {
	kind: VatTransitionPieceKind | string;
	id: number;
	label: string;
	/** Le reste dû à la fin de la première période de l'année. */
	due: string;
	lines: VatTransitionLine[];
	regularizations: VatTransitionRegularization[];
}

/** Une pièce que la transition ne corrige pas. */
export interface VatTransitionIgnored {
	kind: VatTransitionPieceKind | string;
	id: number;
	label: string;
	reason: VatTransitionIgnoredReason | string;
	/** La TVA due et l'impôt préalable à faire vérifier ; `null` pour un motif qui n'en laisse pas. */
	taxDue?: string | null;
	inputTax?: string | null;
}

/** Des totaux signés, à deux décimales. */
export interface VatTransitionTotals {
	taxDue: string;
	inputTax: string;
}

/** La proposition : signée par le sens (négative du convenu au reçu). */
export interface VatTransitionProposal {
	fingerprint: string;
	pieces: VatTransitionPiece[];
	ignored: VatTransitionIgnored[];
	/** Les totaux des écritures du 1er janvier. */
	totals: VatTransitionTotals;
	/** Ceux des régularisations ; absent sans régularisation. */
	regularizationTotals?: VatTransitionTotals;
}

/** Une écriture d'une transition passée. */
export interface VatTransitionPostedEntry {
	journalEntryId: number;
	entryNumber: number;
	/** Le 1er janvier, ou la date du geste régularisé. */
	entryDate: string;
	pieceKind: VatTransitionPieceKind | string;
	pieceId: number;
	/** Story 87-3b (revue P1, M-1) — le numéro de la pièce ; absent si elle n'en a pas. */
	pieceLabel?: string;
}

/** La transition passée (`postedAt` : horodatage sans fuseau ; `postedBy` : l'acteur de l'audit). */
export interface VatTransitionPosted {
	postedAt: string;
	postedBy: string;
	entries: VatTransitionPostedEntry[];
}

/** La vue de `GET /api/v1/vat-transitions/{year}` (et du `POST`). */
export interface VatModeTransition {
	year: number;
	direction: VatTransitionDirection | string | null;
	reason: VatTransitionReason | string | null;
	entryDate: string;
	posted: VatTransitionPosted | null;
	proposal: VatTransitionProposal | null;
	blockers: (VatTransitionBlocker | string)[];
	/** L'année à traiter d'abord (`earlier_transition_pending`, `later_transition_posted`). */
	blockingYear: number | null;
	/** Les pièces que les deux transitions concernent. */
	blockingPieces: { kind: VatTransitionPieceKind | string; id: number; label: string }[];
	/** Les années antérieures dont la transition n'est pas passée, sans effet sur celle-ci. */
	pendingYears: number[];
	/** Les dates de `regularization_fiscal_year_unavailable`. */
	missingFiscalYearDates: string[];
	/** Les périodes déposées de `regularization_period_filed`. */
	filedPeriods: { from: string; to: string }[];
}
