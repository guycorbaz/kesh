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
	| 'already_deferred'
	| 'inconsistent_remaining'
	/** Story 87-6a1 (AC-10) — pièce écrite en reçu, passée au convenu, que Kesh ne re-diffère pas. */
	| 'redeferral_required';

/**
 * Story 87-6a1 (AC-10), affichée par 87-6a2 (AC-3) — une entrée de `toReverse` : la TVA (ou la base,
 * pour un code sans impôt) en cause, par côté et par code, au reste dû (figée à la confirmation).
 * Montants en chaînes à deux décimales.
 */
export interface VatTransitionToReverse {
	side: 'sale' | 'purchase' | string;
	vatCodeId: number;
	/** Le compte ordinaire de la transition ; `null` pour un code sans impôt. */
	vatAccountId: number | null;
	base: string;
	tax: string;
}

/** Les blocages de la confirmation, liste close (87-3a, AC-6). */
export type VatTransitionBlocker =
	| 'year_not_started'
	| 'vat_payable_account_missing'
	| 'vat_recoverable_account_missing'
	| 'deferred_account_missing'
	| 'deferred_account_ambiguous'
	| 'fiscal_year_unavailable'
	| 'period_filed'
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

/** Une pièce corrigée. */
export interface VatTransitionPiece {
	kind: VatTransitionPieceKind | string;
	id: number;
	label: string;
	due: string;
	lines: VatTransitionLine[];
}

/** Une pièce que la transition ne corrige pas. */
export interface VatTransitionIgnored {
	kind: VatTransitionPieceKind | string;
	id: number;
	label: string;
	reason: VatTransitionIgnoredReason | string;
	/** Story 87-6a1 (AC-10) — présent pour le seul motif `redeferral_required`. */
	toReverse?: VatTransitionToReverse[];
}

/**
 * Story 87-6a1 (AC-10) — une pièce signalée à la confirmation (`posted.redeferrals[]`), relue de
 * l'audit : même forme qu'une entrée d'`ignored[]`, `toReverse` toujours présent.
 */
export interface VatTransitionRedeferral {
	kind: VatTransitionPieceKind | string;
	id: number;
	label: string;
	reason: string;
	toReverse: VatTransitionToReverse[];
}

/** La proposition : signée par le sens (négative du convenu au reçu). */
export interface VatTransitionProposal {
	fingerprint: string;
	pieces: VatTransitionPiece[];
	ignored: VatTransitionIgnored[];
	totals: { taxDue: string; inputTax: string };
}

/** Une écriture d'une transition passée. */
export interface VatTransitionPostedEntry {
	journalEntryId: number;
	entryNumber: number;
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
	/**
	 * Story 87-6a1 (AC-10) — les pièces signalées `redeferral_required` à la confirmation ; `[]` si
	 * rien. Lu `?? []` par l'écran (serveur antérieur).
	 */
	redeferrals?: VatTransitionRedeferral[];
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
}
