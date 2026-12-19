/**
 * Story 40-7d (AC-2, AC-3) — DTO **communs** aux pages des prestataires
 * (PayPal, Stripe), miroir de la revue commune de `kesh-reconciliation::
 * provider_review` (38-11c2) : ce que la revue montre d'une transaction et
 * d'une écriture, les écarts et lignes « à examiner », la réponse de
 * l'acceptation (*Pattern batch*) et le compte rendu d'une devise de l'import.
 * Montants en chaînes décimales. Les propositions, propres à chaque
 * prestataire, se déclarent dans sa feature (`paypal.types.ts`,
 * `stripe.types.ts`) sur {@link ProviderProposalBase}.
 */

import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';

/** Ce que la revue montre d'une transaction (`TransactionSummary`). */
export interface ProviderReviewTransaction {
	id: number;
	bankAccountId: number;
	/** Date de paiement (`value_date`, à défaut `booking_date`), `AAAA-MM-JJ`. */
	date: string;
	/** Montant signé, deux décimales. */
	amount: string;
	currency: string;
	providerType: string | null;
	name: string | null;
	/** Identifiant chez le prestataire (suffixe `:FEE` des frais compris). */
	transactionId: string | null;
	/** E-mail de la contrepartie (importé du CSV ; revue P1 de la 38-11d, M5). */
	counterpartyEmail: string | null;
}

/** Une écriture que nomme la revue (`EntrySummary`). */
export interface ProviderReviewEntry {
	journalEntryId: number;
	entryNumber: number;
	entryDate: string;
	description: string;
	/** Identifiants tirés du libellé (« TXN … », `ch_…`). */
	ids: string[];
}

/**
 * Story 82-5b (AC-1) — le statut du code TVA proposé (`VatProposalView.status`, 82-5a AC-7) :
 * `coded` (l'acceptation écrirait le plan), `foreign_counterparty` (contrepartie en devise, non
 * codée), `rate_missing` (aucun taux à la date : l'acceptation refuserait), `vat_account_missing`
 * (compte de TVA désigné absent ou inutilisable), `kind_not_automated` (genre non automatisé).
 */
export type VatProposalStatus =
	| 'coded'
	| 'foreign_counterparty'
	| 'rate_missing'
	| 'vat_account_missing'
	| 'kind_not_automated';

/**
 * Story 82-5b (AC-1) — ce que la revue d'un prestataire et les candidats de règle du
 * rapprochement montrent du code TVA proposé pour la ligne de contrepartie (`VatProposalView`
 * de `kesh-reconciliation::provider_review`, 82-5a AC-7). **Omis**, jamais `null`, quand aucun
 * code n'est proposé. Montants en chaînes CHF à deux décimales.
 */
export interface VatProposalView {
	status: VatProposalStatus;
	vatCodeId: number;
	code: string;
	/** Clé `vat-code-std-…` du jeu ou texte libre : s'affiche par `codeLabel`, jamais brut. */
	label: string;
	/** Provenance : le défaut du compte, ou son équivalent pour la méthode de l'année. */
	source?: 'account' | 'equivalence';
	/** Méthode de l'année ; absente hors assujettissement (année non réglée comprise). */
	method?: 'effective' | 'net_tax_rate' | 'flat_rate';
	/**
	 * La ligne de TVA du plan, **calculée** du montant payé : le serveur ne rend que `computed: true`
	 * (`docs/api-external.md`), d'où le littéral, qui fonde la mention « calculée du montant payé »
	 * de la ligne (revue de code P1, L5). Une ligne lue d'une pièce changerait ce type et ce texte.
	 */
	taxLine?: { accountId: number; amount: string; computed: true };
	/**
	 * Ligne d'impôt préalable écrite seulement sur un `vatCodeId` explicite (C-82-5-22) ; posé
	 * aussi sur `rate_missing` et `vat_account_missing` d'un impôt préalable proposé.
	 */
	explicitChoiceRequired?: boolean;
	nonDeductibleAmount?: string;
	baseAmount?: string;
	/** Catégorie de taux du code (`normal`, `reduced`…), omise sans catégorie. */
	category?: string;
	/** Rôle du compte de TVA que le plan exige (`VatPayable`, `VatRecoverable`). */
	role?: string;
}

/** Ce que toute proposition porte : son genre, sa transaction, et ce que la revue y ajoute. */
export interface ProviderProposalBase {
	type: string;
	transaction: ProviderReviewTransaction;
	otherTransaction?: ProviderReviewTransaction;
	entry?: ProviderReviewEntry;
	/** Story 82-5b — le code TVA proposé d'un `fee`, d'une `rule`, d'un `card_group` (omis sinon). */
	vat?: VatProposalView;
}

/** Un écart ou une ligne « à examiner » (`ReviewFinding`). */
export interface ProviderFinding {
	/** Le motif : genre d'écart ou motif « à examiner ». */
	code: string;
	/** La transaction (absente d'une vente sans encaissement). */
	transaction?: ProviderReviewTransaction;
	/** Les écritures en cause. */
	entries?: ProviderReviewEntry[];
	/** Détails propres au motif. */
	details?: Record<string, unknown> | null;
}

/**
 * Story 110-4 (#1850) — un montant identique déjà comptabilisé sur un autre compte bancaire
 * (`sameAmountReceived[]` de la réponse), rattaché à sa proposition par `proposedTransactionId`.
 * Une information : rien n'est refusé.
 */
export interface SameAmountReceived {
	/** La transaction de la proposition qui porte le signal. */
	proposedTransactionId: number;
	/** La réception déjà comptabilisée. */
	bankTransactionId: number;
	journalEntryId: number;
	/** Numéro de l'écriture (séquentiel par exercice). */
	entryNumber: number;
	/** Date comptable de la réception, `AAAA-MM-JJ`. */
	bookingDate: string;
	bankAccountId: number;
	bankAccountLabel: string;
	/** Montant reçu, deux décimales. */
	amount: string;
}

/** Réponse de `GET /api/v1/<prestataire>/review`. */
export interface ProviderReview<P extends ProviderProposalBase = ProviderProposalBase> {
	account: string;
	fiscalYearId: number;
	proposals: P[];
	gaps: ProviderFinding[];
	toReview: ProviderFinding[];
	counts?: Record<string, number>;
	/** Story 110-4 — les montants identiques déjà comptabilisés (liste vide quand rien). */
	sameAmountReceived?: SameAmountReceived[];
}

/** Un refus par proposition (*Pattern batch*). */
export interface ProviderFailedProposal {
	bankTransactionId: number;
	errorCode: string;
	details: unknown;
}

/** Une proposition acceptée. */
export interface ProviderAccepted {
	type: string;
	bankTransactionIds: number[];
	journalEntryIds: number[];
	/**
	 * Story 82-5b (AC-4) — les avertissements de TVA de l'écriture (82-5a AC-8, forme de la
	 * saisie, 81-4b ; `line` : rang 1-based dans l'écriture écrite), omis vides.
	 */
	warnings?: VatEntryWarning[];
}

/** Réponse de `POST /api/v1/<prestataire>/accept`. */
export interface ProviderAcceptResponse {
	accepted: ProviderAccepted[];
	failed: ProviderFailedProposal[];
}

/** Le compte rendu d'une devise de l'import d'un prestataire. */
export interface ProviderCurrencyReport {
	currency: string;
	bankAccountId: number;
	/** `null` quand toutes les lignes de la devise étaient déjà connues. */
	importId: number | null;
	/** Transactions insérées (une ligne à frais en compte deux). */
	inserted: number;
	duplicates: number;
}

/**
 * Ce que tout compte rendu d'import porte : le compte et, pour PayPal et
 * Stripe, ses devises. Story 39-11d : Wise rend un compte rendu **par fichier**
 * (`files`) et non par devise ; sa page le montre par `importReportMain`.
 */
export interface ProviderImportResponseBase {
	account: string;
	currencies?: ProviderCurrencyReport[];
}

/** Une erreur de ligne d'un lecteur de prestataire (`details.lines[]` du refus du CSV). */
export interface ProviderLineError {
	line: number;
	field: string | null;
	code: string;
	value: string | null;
}

// ---------------------------------------------------------------------------
// La page commune (`ProviderReviewPage.svelte`)
// ---------------------------------------------------------------------------

/** Les textes propres au prestataire, déjà traduits par sa page. */
export interface ProviderPageTexts {
	title: string;
	subtitle: string;
	noAccount: string;
	accountLabel: string;
	importButton: string;
	/** Story 39-11d — la consigne d'export, sous le bouton d'import (facultative). */
	importHelp?: string;
	/** En-tête de la colonne de l'identifiant chez le prestataire (« TXN », « Identifiant »). */
	idColumn: string;
	/** Rappel affiché sous les sélecteurs, facultatif. */
	hint?: string;
}

/**
 * Le client d'API du prestataire. Story 39-11d : `importFiles` remplace
 * `importFile` quand la page prend plusieurs fichiers d'un geste (Wise) ; sans
 * `getReview` ni `accept`, la page n'a que l'import (pas d'exercice, pas de revue).
 */
export interface ProviderPageApi<P extends ProviderProposalBase, B, R> {
	importFile?(file: File, account: string): Promise<R>;
	importFiles?(files: File[], account: string): Promise<R>;
	getReview?(account: string, fiscalYearId: number): Promise<ProviderReview<P>>;
	accept?(account: string, proposals: B[]): Promise<ProviderAcceptResponse>;
}
