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

/** Le genre d'un écart (`GenreEcartConcordance::ALL`). */
export type ConcordanceKind =
	| 'UNCODED_LINE_ON_VAT_ACCOUNT'
	| 'CODED_LINE_NOT_COUNTED'
	| 'TAX_LINE_OFF_VAT_ACCOUNT'
	| 'TAX_LINE_ON_OTHER_SIDE'
	| 'TAX_AMOUNT_DEVIATION';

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
}

/** Un compte désigné (réglages de facturation) qui n'est pas le compte du rôle. */
export interface ConcordanceDesignatedMismatch {
	side: ConcordanceSide | string;
	designatedAccountId: number;
	roleAccountId: number | null;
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
}
