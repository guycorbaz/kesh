// Story 8-4 — Types DTOs réconciliation (miroir kesh-api/routes/reconciliation.rs).

import type { VatProposalView } from '$lib/features/provider/provider-review.types';
import type { VatEntryWarning } from '$lib/features/journal-entries/journal-entries.types';
import type { VatReturnRef } from '$lib/features/vat-returns/vat-returns-labels';
import type { VatInstalmentRef } from '$lib/features/vat-instalments/vat-instalments.types';
import type { VatReturnNotice } from '$lib/features/vat-returns/vat-returns.types';
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';

export interface MatchScore {
	total: number;
	amountScore: number;
	referenceScore: number;
	contactScore: number;
}

export interface TransactionSummary {
	bookingDate: string;
	// P-M7 Pass 1 code review : `valueDate` exposé par GET /proposals
	// pour permettre au ManualMatchModal de pré-remplir le datepicker
	// avec la date de valeur (fallback bookingDate si absente).
	valueDate: string | null;
	amount: string;
	currency: string;
	counterpartyName: string | null;
	// Story 116-5 (#223) — la communication du virement, texte brut du relevé ; vide si absente.
	details: string;
}

// Story 8-5b — discriminator candidate_type. Les fields invoice/rule
// sont Some/None selon ce type. Story 30-1b (#686) : `supplier_invoice`, une
// facture fournisseur proposée pour un débit.
// Story tva4b-6 (AC-1) — `vat_liability`, le paiement (débit) ou le remboursement (crédit) d'une
// dette de TVA (tva4b-4). L'écran reçoit le genre comme une chaîne : un genre inconnu (serveur plus
// récent) se rend neutre et ne s'accepte pas (AC-7, C-6-15).
export type CandidateType = 'invoice' | 'rule' | 'supplier_invoice' | 'vat_liability';

/**
 * Story tva4b-6 (AC-1) — la cible d'un paiement de TVA (`{ kind, id }`, tva4b-4 AC-2), **générique** :
 * `vat_return` aujourd'hui, l'Epic 87 y ajoute `vat_instalment`. Typée `string` : l'écran ne code
 * aucune valeur de `kind` hors du `switch` de `vat-liability-label.ts`.
 */
export interface VatLiabilityTarget {
	kind: string;
	id: number;
}

/** Le décompte visé par une candidate (`vatLiability.vatReturn`, tva4b-4 AC-5). */
export interface VatLiabilityCandidateVatReturn extends VatReturnRef {
	status: string;
	/**
	 * Story tva4b-6 (revue de code P1 puis P2, Q-0-5, M1) — cette version attend-elle sa
	 * comptabilisation, le geste lui étant ouvert (déposée, méthode servie, sans écriture de
	 * décompte) ? Règle du serveur, la même que `settlementPending` du détail du décompte. `true` :
	 * la ligne l'avertit et renvoie à *Comptabiliser* ; la candidate reste proposée dans tous les cas.
	 * Facultatif pour un serveur antérieur (absent : rien n'est dit).
	 */
	settlementPending?: boolean;
}

/**
 * Story tva4b-6 (AC-1, AC-2) — l'objet `vatLiability` d'une candidate `vat_liability` (tva4b-4,
 * AC-5). `amountDue` est signé (positif : à payer ; négatif : à recevoir) ; `amountGap` vaut
 * `|transaction| − |amountDue|`, `null` sans écart. `vatReturn` vaut `null` pour une cible qui
 * n'est pas un décompte.
 */
export interface VatLiabilityCandidate {
	target: VatLiabilityTarget;
	direction: 'payment' | 'refund' | string;
	rfReference: string | null;
	amountDue: string;
	amountGap: string | null;
	referenceMatched: boolean;
	vatReturn: VatLiabilityCandidateVatReturn | null;
	/**
	 * Story 87-5b (AC-9) — l'acompte visé (`vatLiability.vatInstalment`, 87-5a AC-12), frère de
	 * `vatReturn` ; `null` pour un décompte. Facultatif pour un serveur antérieur.
	 */
	vatInstalment?: VatInstalmentRef | null;
	/**
	 * Story 87-6a2 (AC-7) — les notices servies (87-5a, revue P1 M-1) : pour un acompte proposé avec
	 * un `amountGap`, `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS`. Omis vide par le serveur.
	 */
	notices?: VatReturnNotice[];
}

/**
 * Story tva4b-6 (AC-6) — l'objet `vatLiability` de `GET …/transactions/{id}` et de la réponse de
 * `POST …/cancel` (tva4b-4 AC-15) ; `direction` lue au sens de la transaction (C-4-21).
 */
export interface VatLiabilityView {
	target: VatLiabilityTarget;
	direction: 'payment' | 'refund' | string;
	vatReturn: VatReturnRef | null;
	/** Story 87-5b (AC-9) — l'acompte visé, frère de `vatReturn` ; `null` pour un décompte. */
	vatInstalment?: VatInstalmentRef | null;
}

/** Story tva4b-6 (AC-4) — l'objet `vatLiability` d'un élément d'`accepted[]` (tva4b-4 AC-9). */
export interface AcceptedVatLiability {
	target: VatLiabilityTarget;
	direction: 'payment' | 'refund' | string;
	amountGap: string | null;
	referenceMatched: boolean;
	/** Story 87-6a2 (AC-7) — la notice d'écart d'un acompte payé pour un autre montant ; omis vide. */
	notices?: VatReturnNotice[];
}

/** Story 116-2b (#223, AC-5) — un loyer ouvert du locataire ; `amountDue` : au centime, sans les frais de rappel. */
export interface OpenRent {
	invoiceId: number;
	invoiceNumber: string | null;
	leaseId: number;
	unitLabel: string;
	buildingName: string;
	periodStart: string;
	periodEnd: string;
	amountDue: string;
	dueDate: string | null;
}

export interface ReconciliationCandidate {
	candidateType: CandidateType;
	// Invoice candidate fields
	/** La facture client ; `null` pour une facture fournisseur et une règle. */
	invoiceId: number | null;
	/** Story 30-1b — la facture fournisseur ; `null` sinon. */
	supplierInvoiceId: number | null;
	/** Story 30-1b — le nom du client ou du fournisseur ; `null` pour une règle. */
	contactName: string | null;
	invoiceNumber: string | null;
	/** Story 33-1b (#926) — le numéro interne d'une facture fournisseur ; `null` sinon. */
	internalNumber: string | null;
	/** Montant à régler : le reste dû de la facture (Story 25-4-c, #420). */
	invoiceAmount: string | null;
	/** TTC, présent seulement si la facture est déjà réglée en partie (Story 25-4-c). */
	invoiceTotalTtc: string | null;
	invoiceDate: string | null;
	/**
	 * Story 101-9c (#2050) — les frais de rappel non encaissés de la facture client, au centime
	 * (`"0.00"` sans frais) ; `null` pour une facture fournisseur et une règle. Facultatif : un
	 * serveur antérieur ne l'envoie pas (zéro).
	 */
	unpaidReminderFees?: string | null;
	/**
	 * Story 116-6 (#223) — l'échéance, le client, son numéro et sa localité, pour choisir entre des
	 * factures client ; `null` si la donnée manque et hors facture client. Facultatifs : un serveur
	 * antérieur ne les envoie pas.
	 */
	dueDate?: string | null;
	contactId?: number | null;
	clientNumber?: string | null;
	contactCity?: string | null;
	/**
	 * Story 116-2a (#223) — pour une facture née d'un bail : son genre (`rent`, `statement`) et sa
	 * période ; `null` hors bail. `leaseAbandonedCount`, pour un loyer seulement : les loyers de ce bail
	 * dont une différence a été abandonnée sur douze mois. Facultatifs : un serveur antérieur ne les
	 * envoie pas.
	 */
	leaseKind?: string | null;
	leasePeriodStart?: string | null;
	leasePeriodEnd?: string | null;
	leaseAbandonedCount?: number | null;
	/**
	 * Story 116-2b (#223) — le bail d'une facture de bail (`null` hors bail), et, pour un loyer, tous les
	 * loyers ouverts du même locataire, lui compris, du plus tôt exigible au plus tard (vide sinon).
	 * Facultatifs : un serveur antérieur ne les envoie pas.
	 */
	leaseId?: number | null;
	openRents?: OpenRent[];
	// Story 8-5b — Rule candidate fields
	ruleId: number | null;
	ruleLabel: string | null;
	ruleMatchType: string | null;
	counterpartyAccountId: number | null;
	counterpartyAccountName: string | null;
	score: MatchScore;
	/**
	 * Story 82-5b (AC-3) — le code TVA proposé pour la contrepartie d'un candidat de règle
	 * (82-5a AC-7) ; **omis** quand aucun code n'est proposé et pour une facture.
	 */
	vat?: VatProposalView;
	/** Story tva4b-6 — la cible d'une candidate `vat_liability` ; omis pour les autres genres. */
	vatLiability?: VatLiabilityCandidate;
}

/**
 * Pourquoi une ligne ne propose rien, selon `code` :
 *
 * - `supplier_invoice_in_payment_batch` (Story 30-1b, #686, AC-b5) : une facture fournisseur
 *   validée du montant exact du débit est dans un lot de paiement en cours sur ce compte ;
 * - `invoice_designated_by_reference` (Story 120-1, #2092) : la référence QR du crédit désigne
 *   une facture client de la société, quel que soit son état ; aucune règle ne s'applique.
 */
export type ProposalNotice =
	| {
			code: 'supplier_invoice_in_payment_batch';
			supplierInvoiceId: number;
			supplierInvoiceNumber: string | null;
			internalNumber: string | null;
			paymentBatchId: number;
	  }
	| {
			code: 'invoice_designated_by_reference';
			invoiceId: number;
			/** `null` pour un brouillon jamais validé : l'écran affiche `#id`. */
			invoiceNumber: string | null;
			invoiceState: 'open' | 'paid' | 'draft' | 'cancelled';
	  };

/**
 * Story 34-4 (#828, AC-1, AC-2) — ce qui, aux livres, ressemble déjà à la transaction. Chaque
 * nombre vaut au plus 50 (le plafond des listes du dialogue de rattachement).
 *
 * - `settlementCount` : les règlements de factures clients par virement sur ce compte bancaire,
 *   non rapprochés, que le dialogue *Rattacher à une écriture existante* proposerait ;
 * - `entryCount` : les écritures que ce même dialogue proposerait — non rapprochées, ou, depuis
 *   la Story 34-11b, l'écriture d'un virement déjà rapprochée de l'autre côté ;
 * - `matchedElsewhereCount` : **parmi** ces candidates (`≤ entryCount`), celles déjà rapprochées —
 *   forcément d'une transaction de sens contraire d'un autre compte bancaire : l'écriture d'un
 *   virement dont la transaction est le second côté probable (Story 34-11b, AC-10) ;
 * - `providerPostedCount` (Story 74-2, #1596, D5) : **parmi** ces dernières
 *   (`≤ matchedElsewhereCount`), celles rapprochées d'une transaction d'un compte de
 *   **prestataire** (PayPal, Stripe, Wise) — l'écriture d'un versement passée par la revue de son
 *   prestataire. `> 0` si et seulement si le serveur **refuse** les gestes qui passeraient une
 *   écriture sur la transaction (écriture manuelle, éclatement, acceptation de tout genre,
 *   règlement groupé : `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`) ; le rattachement reste ouvert.
 *   Les trois autres nombres font demander une confirmation ;
 * - `journalEntryIds` (#2370, D1) : les écritures semblables elles-mêmes, de la plus récente à la
 *   plus ancienne, 50 au plus. L'écran les renvoie avec le geste (`acknowledgedEntryIds`) : le
 *   serveur refuse d'écrire s'il en trouve une autre
 *   (`RECONCILIATION_POSSIBLY_ALREADY_BOOKED`).
 */
export interface AlreadyBooked {
	settlementCount: number;
	entryCount: number;
	matchedElsewhereCount: number;
	providerPostedCount: number;
	journalEntryIds: number[];
}

/**
 * Story 116-6 (#223, AC-4) — ce que la ligne demande avant d'être acceptée : choisir une facture
 * (le nom du payeur correspond à plusieurs clients), ou confirmer le client (nom douteux). Story 116-2b :
 * un loyer n'est pas la seule facture possible, ou un ancien loyer dont le payeur n'est pas reconnu.
 * Story 116-2c : le nom du payeur désigne plutôt un client étranger au bail (`payerCustomerName`).
 */
export type ProposalReview =
	| { kind: 'choose'; reason: 'several_customers' | 'rent_uncertain' }
	| { kind: 'confirm'; reason: 'doubtful_name' | 'old_rent_unknown_payer' | 'rent_other_customer' };

export interface ReconciliationProposal {
	bankTransactionId: number;
	transaction: TransactionSummary;
	candidates: ReconciliationCandidate[];
	/** Story 30-1b — posée, elle va de pair avec `candidates` vide. */
	notice: ProposalNotice | null;
	/** Story 116-6 — `null` si rien ne fait doute ; facultatif : un serveur antérieur ne l'envoie pas. */
	review?: ProposalReview | null;
	/**
	 * Story 116-2c (#223) — le client que nomme la raison `rent_other_customer`, `null` pour toute autre ;
	 * facultatif : un serveur antérieur ne l'envoie pas.
	 */
	payerCustomerName?: string | null;
	/**
	 * Story 116-2a (#223) — trop de loyers ouverts dépassent ce paiement pour être tous comparés, et
	 * aucune facture client n'est sûrement identifiée ; facultatif : un serveur antérieur ne l'envoie pas.
	 */
	rentsTruncated?: boolean;
	/**
	 * Story 34-4 (#828) — `null` quand la transaction n'a rien à quoi se rattacher (hors CHF,
	 * montant nul) ou que le compte bancaire n'est relié à aucun compte du grand livre.
	 */
	alreadyBooked: AlreadyBooked | null;
}

/**
 * Story 38-11d (AC-5) — ce que lit la modale *Rattacher à une écriture existante* : la
 * transaction et son identifiant, rien d'autre de la proposition. La réconciliation CHF passe
 * sa proposition, la page PayPal une transaction construite depuis une ligne « à examiner ».
 */
export type LinkTarget = Pick<ReconciliationProposal, 'bankTransactionId' | 'transaction'>;

export interface GetProposalsResponse {
	proposals: ReconciliationProposal[];
	// H6 Pass 1 code review — pagination indicator. true si la query
	// SQL a renvoyé `limit + 1` lignes côté backend.
	// Story 29-9 (#649) — l'écran le lit : sous la liste, un avis dit qu'il en
	// reste et un bouton demande le plafond (`PROPOSALS_MAX_LIMIT`, 500) ; au
	// plafond, l'avis reste, sans bouton. Pas de pagination au-delà.
	hasMore: boolean;
}

// Story 8-5a-bis Q2 — breaking change : discriminated union sur `type`.
// 'invoice' (8-4 héritée) et 'split' (8-5a-bis FR48). 'manual' réservé v0.2,
// 'rule' réservé 8-5b.
// #2370 (D2) — `acknowledgedEntryIds` : les écritures semblables que la ligne a montrées, quel que
// soit le genre ; omis s'il n'y en a pas (`acknowledgment`, `already-booked.ts`).
export type AcceptProposalInput = AcceptProposalKind & { acknowledgedEntryIds?: number[] };

type AcceptProposalKind =
	| { type: 'invoice'; bankTransactionId: number; invoiceId: number }
	| {
			type: 'split';
			bankTransactionId: number;
			splits: SplitProposalLine[];
			valueDate?: string;
	  }
	| {
			type: 'rule';
			bankTransactionId: number;
			ruleId: number;
			counterpartyAccountId: number;
			/**
			 * Story 82-5b (AC-3, C-82-5-31) — toujours présent depuis l'écran : le code montré, ou
			 * `null` (sans code) ; le serveur traite l'absence comme sa proposition (82-5a AC-5).
			 */
			vatCodeId: number | null;
	  }
	// Story 30-1b (#686) — régler une facture fournisseur par un débit.
	| { type: 'supplier_invoice'; bankTransactionId: number; supplierInvoiceId: number }
	// Story 43-3 (#823) — une transaction au crédit règle plusieurs factures clients (43-2).
	// `differenceAccountId` : le compte de l'écart au centime, obligatoire dès qu'il est non nul.
	| {
			type: 'invoice_group';
			bankTransactionId: number;
			invoiceIds: number[];
			differenceAccountId?: number;
	  }
	// Story 43-3 (#823, D6) — une transaction au débit règle plusieurs factures fournisseur.
	| {
			type: 'supplier_invoice_group';
			bankTransactionId: number;
			supplierInvoiceIds: number[];
			differenceAccountId?: number;
	  }
	// Story tva4b-6 (AC-3) — le paiement d'une dette de TVA : la cible recopiée de la candidate.
	| { type: 'vat_liability'; bankTransactionId: number; target: VatLiabilityTarget };

export interface SplitProposalLine {
	counterpartyAccountId: number;
	amount: string;
	description: string;
	/** Projet analytique de cette ligne de ventilation (Story 19-5). */
	projectId?: number | null;
}

export interface AcceptedProposal {
	bankTransactionId: number;
	/** `0` hors d'une facture client. */
	invoiceId: number;
	/** Story 30-1b — la facture fournisseur réglée ; `null` sinon. */
	supplierInvoiceId: number | null;
	journalEntryId: number;
	score: MatchScore;
	// Story 43-3 (#823) — les cinq champs d'un règlement groupé (43-2, M1), absents pour les
	// autres types. Invariant du serveur : `difference = roundingDifference + gap`.
	/** `d = |montant| − Σ restes bruts`, signé, à quatre décimales. */
	difference?: string;
	/** `r`, la fraction sous le centime passée au compte d'arrondi, signée, à quatre décimales. */
	roundingDifference?: string;
	/** `e`, l'écart au centime passé au compte choisi, signé (`"0.00"` sans écart). */
	gap?: string;
	/** Le compte de l'écart ; `null` quand `gap` est nul. */
	differenceAccountId?: number | null;
	/** Les factures réglées, montant brut. */
	settledInvoices?: GroupSettledInvoice[];
	/**
	 * Story 67-1b (#401) — le total des frais de rappel encaissés par le groupe, au centime
	 * (`"0.00"` sans frais et pour un groupe fournisseur). `difference` en est net.
	 */
	fees?: string;
	/**
	 * Story 82-5b (AC-4) — les avertissements de TVA de l'écriture d'une règle à ligne codée
	 * (82-5a AC-8, forme de la saisie), omis vides.
	 */
	warnings?: VatEntryWarning[];
	/** Story tva4b-6 (AC-4) — le paiement d'une dette de TVA accepté ; omis pour les autres types. */
	vatLiability?: AcceptedVatLiability;
}

/** Story 43-3 — une facture réglée par un groupe (`accepted[].settledInvoices`). */
export interface GroupSettledInvoice {
	invoiceId?: number;
	supplierInvoiceId?: number;
	/** Le montant soldé, brut, à quatre décimales. */
	amount: string;
	/** Story 67-1b (#401) — la part de frais de rappel encaissée, au centime. */
	feeAmount?: string;
}

/**
 * Story 43-3 (#823) — une facture candidate d'un règlement groupé
 * (`GET …/group-candidates`, Story 43-2). `amountDue` est le reste dû au centime (affichage),
 * `amountDueRaw` le reste dû brut, à quatre décimales, sur lequel l'écart se calcule (C-43-21).
 */
export type GroupCandidate =
	| {
			kind: 'invoice';
			id: number;
			number: string | null;
			contactName: string;
			date: string;
			dueDate: string | null;
			totalTtc: string;
			amountDue: string;
			amountDueRaw: string;
			/**
			 * Story 67-1b (#401) — les frais de rappel non encaissés, au centime (`"0.00"` sans
			 * rappel) : la part d'un excédent du groupe qui irait au produit des frais.
			 */
			unpaidReminderFees?: string;
			/** Story 116-2a (#223) — les mêmes champs de bail que `ReconciliationCandidate`. */
			leaseKind?: string | null;
			leasePeriodStart?: string | null;
			leasePeriodEnd?: string | null;
			leaseAbandonedCount?: number | null;
	  }
	| {
			kind: 'supplier_invoice';
			id: number;
			internalNumber: string | null;
			supplierInvoiceNumber: string | null;
			contactName: string;
			date: string;
			dueDate: string | null;
			paymentReference: string | null;
			amountDue: string;
			amountDueRaw: string;
	  };

/** Story 43-3 — `GET /api/v1/reconciliation/transactions/{id}/group-candidates`. */
export interface GroupCandidatesResponse {
	/**
	 * La famille cherchée : `client` pour un crédit, `supplier` pour un débit ; `null` pour un
	 * montant nul ou une transaction hors CHF — la liste est alors vide.
	 */
	direction: 'client' | 'supplier' | null;
	/** Le montant de la transaction, signé, à deux décimales. */
	transactionAmount: string;
	/** Le plafond de l'écart, réglage de la société (43-7), à deux décimales. */
	maxDifference: string;
	candidates: GroupCandidate[];
	/** Vrai s'il reste des factures au-delà de la liste rendue. */
	hasMore: boolean;
	/**
	 * Revue P4 de la 43-2 (P4-1) — pour un débit, le lot de paiement `generated` de ce compte qui
	 * retient ce montant (la liste est alors vide : tout groupe y serait refusé) ; `null` sinon.
	 * Facultatif : absent d'un serveur antérieur.
	 */
	heldByPaymentBatch?: { supplierInvoiceId: number; paymentBatchId: number } | null;
}

export interface FailedProposal {
	bankTransactionId: number;
	errorCode: string;
	details: unknown | null;
}

export interface AcceptResponse {
	accepted: AcceptedProposal[];
	failed: FailedProposal[];
}

export interface RejectedProposal {
	bankTransactionId: number;
	rejectedAt: string;
}

export interface RejectResponse {
	rejected: RejectedProposal[];
	failed: FailedProposal[];
}

// Story 8-5a-base FR45 — écriture manuelle (geste rebaptisé par la 34-3).
export interface ManualMatchResponse {
	bankTransactionId: number;
	journalEntryId: number;
}

// Story 8-5a-bis FR48 — éclatement de transaction (split).
export interface SplitResponse {
	bankTransactionId: number;
	journalEntryId: number;
}

// Story 25-3-b (#418) — annuler un rapprochement.

/** Les dix motifs qui refusent l'annulation, dans l'ordre de précédence du serveur. */
export type ReconciliationCancelCode =
	| 'BANK_TRANSACTION_NOT_RECONCILED'
	| 'INVOICE_CREDITED'
	// Story 25-4-d2a (#384) : un solde existe sur la facture.
	| 'INVOICE_WRITTEN_OFF'
	| 'FISCAL_YEAR_CLOSED'
	// Story 15-1a2-0 (#518) : rang 2 bis, le lettrage de pièce figé par la période.
	| 'LETTERING_ALL_LINES_IN_CLOSED_PERIODS'
	| 'MATCHED_BANK_TRANSACTION'
	| 'ACCOUNT_ARCHIVED'
	// Story 53-6a (#1674) : l'écriture est sous la borne du verrou de période — la
	// contre-passation, datée d'elle, serait refusée.
	| 'PERIOD_LOCKED'
	// Story 85-5 (revue de code P3, M1) : l'écriture porte de la TVA codée dans une période de
	// TVA déposée — la contre-passation, qui la recopie, serait refusée.
	| 'VAT_PERIOD_FILED'
	// Inatteignable pour le dé-rapprochement depuis la Story 53-6a (datée de l'écriture),
	// gardé : le type reste celui des codes que le serveur peut rendre.
	| 'FISCAL_YEAR_INVALID';

/** `GET /api/v1/reconciliation/transactions/{id}` — lu au clic, pour une transaction. */
export interface ReconciliationTransactionResponse {
	id: number;
	status: string;
	amount: string;
	currency: string;
	bookingDate: string;
	matchedEntryId: number | null;
	/**
	 * `invoice_settlement`, `supplier_settlement` (Story 30-1a, un règlement fournisseur) ou
	 * `entry` ; `null` si la transaction n'est pas rapprochée.
	 */
	kind:
		| 'invoice_settlement'
		| 'supplier_settlement'
		| 'grouped_settlement'
		// Story tva4b-6 (AC-6) — le paiement d'une dette de TVA (tva4b-4).
		| 'vat_liability'
		| 'entry'
		| null;
	/** Story tva4b-6 (AC-6) — la cible d'un paiement de TVA rapproché ; absent ou `null` sinon. */
	vatLiability?: VatLiabilityView | null;
	invoiceId: number | null;
	invoiceNumber: string | null;
	/** Story 30-1a — la facture fournisseur réglée, si `kind = supplier_settlement`. */
	supplierInvoiceId: number | null;
	supplierInvoiceNumber: string | null;
	internalNumber: string | null;
	cancellable: boolean;
	/**
	 * Story 34-11b (#972, AC-4b) — `true` quand l'écriture est aussi rapprochée de l'**autre
	 * côté** d'un virement entre deux comptes propres : l'annulation ne retire que le lien de
	 * cette transaction, sans contre-passer l'écriture.
	 */
	unlinkOnly: boolean;
	cancelBlockedBy: ReconciliationCancelCode | null;
	/**
	 * Numéro du compte archivé (rang 4), ou la borne du verrou de période (`AAAA-MM-JJ`, motif
	 * `PERIOD_LOCKED`, Story 53-6a).
	 */
	cancelBlockedLabel: string | null;
	/** L'AUTRE transaction qui pointe la même écriture (rang 3). */
	cancelBlockedDocumentId: number | null;
	/**
	 * Story 53-6a (#1674, D4) — la date dont la contre-passation serait datée : celle de
	 * l'écriture du rapprochement (`AAAA-MM-JJ`) ; `null` pour un retrait seul. Facultatif : une
	 * vue rendue par un serveur antérieur ne le porte pas.
	 */
	reversalDate?: string | null;
	/** Story 53-6a — l'exercice de cette écriture, où l'inverse serait passée. */
	reversalFiscalYearName?: string | null;
	// Story 43-3 (#823) — les champs d'un règlement groupé (43-2, « Vue et annulation »),
	// facultatifs ici : une vue rendue par un serveur antérieur ne les porte pas.
	/** Les factures du groupe, montant brut ; vide hors groupe. */
	groupedInvoices?: GroupedInvoiceRef[];
	/** L'écart au centime `e` du groupe, signé, recalculé par le serveur ; `null` hors groupe. */
	gap?: string | null;
	/** Le compte de l'écart ; `null` sans écart ou hors groupe. */
	differenceAccount?: { id: number; number: string; name: string } | null;
	/** La facture du groupe qui porte le premier motif d'un refus d'annulation ; `null` sinon. */
	cancelBlockedInvoice?: GroupedPieceRef | null;
}

/** Story 43-3 — une pièce d'un règlement groupé, nommée. */
export interface GroupedPieceRef {
	kind: 'invoice' | 'supplier_invoice';
	id: number;
	number: string | null;
}

/** Story 43-3 — une facture d'un règlement groupé dans la vue, avec son montant brut. */
export interface GroupedInvoiceRef extends GroupedPieceRef {
	amount: string;
	/**
	 * Story 67-1b (#401) — la part de frais de rappel encaissée par le groupe pour cette
	 * facture, au centime (`"0.00"` sans frais) ; absente des versions antérieures.
	 */
	feeAmount?: string;
}

/** `POST /api/v1/reconciliation/transactions/{id}/cancel`. */
export interface CancelReconciliationResponse {
	bankTransaction: { id: number; status: string; matchedEntryId: number | null };
	/**
	 * L'écriture inverse, datée de l'écriture du rapprochement, dans son exercice (Story 53-6a)
	 * — `null` quand seul le lien a été retiré (Story 34-11b : l'autre côté d'un virement reste
	 * rapproché de l'écriture).
	 */
	reversalJournalEntryId: number | null;
	invoiceId: number | null;
	/** Story 30-1a — la facture fournisseur dont le paiement a été retiré. */
	supplierInvoiceId: number | null;
	/** Story 43-3 (#823, 43-2 M5) — le genre du rapprochement défait (absent d'un serveur antérieur). */
	kind?: string;
	/** Story 43-3 — les factures d'un règlement groupé défait ; vide hors groupe. */
	cancelledInvoices?: GroupedPieceRef[];
	/** Story tva4b-6 (AC-6) — le paiement de TVA défait ; absent ou `null` sinon. */
	vatLiability?: VatLiabilityView | null;
	/**
	 * Story 87-6c (AC-3, AC-4) — les avertissements du dé-rapprochement, tableau vide si rien (absent
	 * d'un serveur antérieur) : `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, une entrée par côté,
	 * `details { tax, year, period, side }`.
	 */
	warnings?: DocumentWarning[];
}

// Story 29-8 (#670) — rattacher une transaction au règlement saisi depuis la fiche.

/** Un règlement client par virement auquel la transaction se rattache. */
export interface LinkCandidate {
	settlementId: number;
	invoiceId: number;
	invoiceNumber: string | null;
	contactName: string;
	settledOn: string;
	/** Le mouvement du règlement sur le compte de la banque, à deux décimales. */
	amount: string;
	/** `transaction − règlement`, à deux décimales, entre 0.00 et 0.05. */
	gap: string;
	/** Jours entre le règlement et le paiement (toujours positif). */
	daysApart: number;
	journalEntryId: number;
}

/** `GET /api/v1/reconciliation/transactions/{id}/link-candidates`. */
export interface LinkCandidatesResponse {
	bankTransactionId: number;
	candidates: LinkCandidate[];
	/**
	 * #2370 (D5) — les écritures semblables à la transaction, comme `alreadyBooked.journalEntryIds`,
	 * lues à l'instant de l'appel ; vide sur le compte d'un prestataire.
	 */
	similarEntryIds: number[];
}

/** `POST /api/v1/reconciliation/transactions/{id}/link`. */
export interface LinkResponse {
	bankTransactionId: number;
	journalEntryId: number;
	invoiceId: number;
	settlementId: number;
}

// Story v017-3a (#671) — rattacher une transaction à une écriture déjà passée.

/** Une écriture déjà passée à laquelle la transaction se rattache. */
export interface EntryCandidate {
	journalEntryId: number;
	entryNumber: number;
	fiscalYearId: number;
	entryDate: string;
	/** Le code du journal (`Achats`, `Ventes`, `Banque`, `Caisse`, `OD`). */
	journal: string;
	description: string;
	/** Le mouvement de l'écriture sur le compte de la banque, signé, à deux décimales. */
	amount: string;
	/** Jours entre l'écriture et le paiement (toujours positif). */
	daysApart: number;
	/**
	 * Le motif qui, AU MOMENT DE LA LECTURE, empêcherait d'annuler ce rattachement — un
	 * instantané —, ou `null`. Les codes fournisseur de tête ne sortent pas pour une candidate.
	 */
	cancelBlockedBy: ReconciliationCancelCode | null;
	/** Numéro du compte archivé (rang 4), ou la borne du verrou (`PERIOD_LOCKED`, Story 53-6a). */
	cancelBlockedLabel: string | null;
	/**
	 * Story 34-11b (#972, AC-4b) — l'écriture d'un virement déjà rapprochée de l'**autre côté**
	 * (transaction de sens contraire d'un autre compte bancaire) : annuler ce rattachement ne
	 * retirerait que son lien. `cancelBlockedBy` est alors `null`.
	 */
	unlinkOnly: boolean;
}

/** `GET /api/v1/reconciliation/transactions/{id}/entry-candidates`. */
export interface EntryCandidatesResponse {
	bankTransactionId: number;
	candidates: EntryCandidate[];
}

/** `POST /api/v1/reconciliation/transactions/{id}/link-entry`. */
export interface LinkEntryResponse {
	bankTransactionId: number;
	journalEntryId: number;
}
