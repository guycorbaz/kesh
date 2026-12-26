/**
 * Story 83-3b (AC-1) — types de la section *Concordance* de l'écran *Décompte TVA* : miroir de
 * `ConcordanceTva` de `kesh-core::accounting::vat_concordance` (Story 83-3a, AC-9, sérialisé en
 * `camelCase`), champs recopiés tels quels.
 *
 * Les montants sont des **chaînes décimales** : l'écran ne les convertit jamais en `number` pour
 * calculer. Les listes fermées (genres, motifs, statuts) sont typées **avec** un repli `string` :
 * une valeur inconnue (serveur plus récent) s'affiche par son code brut, sans planter.
 */

import type { VatFormPeriod } from './vat-form.types';
import type { VatReturnRef } from '$lib/features/vat-returns/vat-returns-labels';

/** Le genre d'un écart (`GenreEcartConcordance::ALL`). */
export type ConcordanceKind =
	| 'UNCODED_LINE_ON_VAT_ACCOUNT'
	| 'CODED_LINE_NOT_COUNTED'
	| 'TAX_LINE_OFF_VAT_ACCOUNT'
	| 'TAX_LINE_ON_OTHER_SIDE'
	| 'TAX_AMOUNT_DEVIATION'
	// Story tva4b-6 (AC-13) — une écriture de décompte datée hors de la période qu'elle solde (tva4b-2).
	| 'SETTLEMENT_ENTRY_OF_OTHER_PERIOD';

/** Le motif d'une ligne codée non comptée (`MotifNonCompte::ALL`). */
export type ConcordanceReason = 'foreign_code' | 'deferred_role' | 'base_role' | 'form_warning';

/** Le statut de la concordance (`StatutConcordance::ALL`). */
export type ConcordanceStatus = 'balanced' | 'amount_deviations_only' | 'discrepancies';

/** Le côté d'un compte de TVA ou d'un total (`CoteTva::ALL`). */
export type ConcordanceSide = 'taxDue' | 'inputTax';

/** Les deux totaux d'un membre, ou leur différence. */
export interface ConcordanceTotals {
	taxDue: string;
	inputTax: string;
}

/** Un compte de rôle de TVA lu par la concordance. */
export interface ConcordanceAccount {
	side: ConcordanceSide | string;
	accountId: number;
	accountNumber: string;
	accountName: string;
	debit: string;
	credit: string;
}

/** Le membre « grand livre » : ses totaux et les comptes lus. */
export interface ConcordanceLedger extends ConcordanceTotals {
	accounts: ConcordanceAccount[];
}

/** Un écart : une ligne d'écriture qui explique la différence. */
export interface ConcordanceDiscrepancy {
	kind: ConcordanceKind | string;
	reason?: ConcordanceReason | string;
	formWarning?: string;
	lineId: number;
	entryId: number;
	entryNumber: number;
	entryDate: string;
	journal: string;
	description: string;
	accountId: number;
	accountNumber: string;
	accountName: string;
	accountRole: string | null;
	vatCodeId?: number;
	vatCode?: string;
	vatJurisdiction?: string;
	vatRole?: string;
	vatGroup?: number;
	debit: string;
	credit: string;
	effectTaxDue: string;
	effectInputTax: string;
	expected?: string;
	found?: string;
	/**
	 * Story tva4b-6 (AC-13) — le décompte que solde l'écriture (`SETTLEMENT_ENTRY_OF_OTHER_PERIOD`
	 * seulement, tva4b-2) ; absent sinon, ou d'un serveur antérieur.
	 */
	settledVatReturn?: VatReturnRef;
}

/** Story tva4b-6 (AC-20) — l'état d'une écriture de décompte écartée (`EtatDEcritureDeDecompte`). */
export type SettlementEntryState = 'live' | 'cancelled' | 'reversal';

/**
 * Story tva4b-6 (AC-20) — une écriture de décompte **écartée** de la comparaison (tva4b-2, AC-2 :
 * `settlementEntries`), avec ses effets (chaînes du serveur, mêmes signes que le grand livre).
 */
export interface ConcordanceSettlementEntry {
	entryId: number;
	entryNumber: number;
	entryDate: string;
	state: SettlementEntryState | string;
	settledVatReturn: VatReturnRef;
	effectTaxDue: string;
	effectInputTax: string;
}

/** Un compte désigné (réglages de facturation) qui n'est pas le compte du rôle. */
export interface ConcordanceDesignatedMismatch {
	side: ConcordanceSide | string;
	designatedAccountId: number;
	roleAccountId: number | null;
}

/**
 * Story 87-3b (AC-9) — le bloc **des comptes différés** de la concordance (87-3a, AC-13 :
 * `ConcordanceDifferes` de `kesh-core::accounting::vat_concordance_differes`), champs recopiés tels
 * quels. Le rapprochement est structurel : il ne recalcule pas la TVA différée d'une pièce.
 */
export type DeferredDiscrepancyKind =
	| 'unattributed_line'
	| 'closed_piece_remaining'
	| 'negative_remaining'
	| 'reversed_after_date'
	// Story 87-6a1 (revue P1, M-3).
	| 'remaining_after_transition';

/** Un compte différé rapproché : solde, pièces ouvertes et différence servis. */
export interface DeferredConcordanceAccount {
	accountId: number;
	number: string;
	name: string;
	balance: string;
	openPieces: string;
	difference: string;
}

/** Un écart du bloc ; `amount` signé comme le solde du compte. */
export interface DeferredConcordanceDiscrepancy {
	kind: DeferredDiscrepancyKind | string;
	accountId: number;
	amount: string;
	entryId?: number;
	/** Story 87-3b (revue P1, M-1) — le numéro de l'écriture et le nom de son exercice. */
	entryNumber?: number;
	fiscalYearName?: string;
	lineId?: number;
	/** `label` : le numéro de la pièce (revue P1, M-1), absent si elle n'en a pas. */
	pieces?: { kind: string; id: number; label?: string }[];
}

/** Le bloc `deferredAccounts`. */
export interface DeferredConcordance {
	asOf: string;
	status: 'balanced' | 'discrepancies' | string;
	accounts: DeferredConcordanceAccount[];
	discrepancies: DeferredConcordanceDiscrepancy[];
}

/** La concordance d'une période (`GET …/{period}/concordance`). */
export interface VatConcordance {
	period: VatFormPeriod;
	status: ConcordanceStatus | string;
	form: ConcordanceTotals;
	ledger: ConcordanceLedger;
	difference: ConcordanceTotals;
	discrepancies: ConcordanceDiscrepancy[];
	designatedAccountMismatches: ConcordanceDesignatedMismatch[];
	/** Story tva4b-6 (AC-20) — les écritures de décompte écartées ; absent d'un serveur antérieur. */
	settlementEntries?: ConcordanceSettlementEntry[];
	/** Story 86-5b (AC-25) — la méthode de la période (86-5a1 AC-15). */
	method?: string;
	/**
	 * Story 86-5b (AC-25) — en méthode simple, l'impôt **calculé** par le formulaire (`taxDue` = 399,
	 * `inputTax` = 479) : il ne passe aux comptes qu'à l'écriture du décompte ; absent en effective.
	 */
	computedTotals?: { taxDue: string; inputTax: string };
	/**
	 * Story 87-3b (AC-9) — le bloc des comptes différés (87-3a, AC-13) : présent quand l'année est en
	 * reçu ou qu'un compte différé a un solde ; absent sinon, ou d'un serveur antérieur.
	 */
	deferredAccounts?: DeferredConcordance;
}
