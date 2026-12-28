/**
 * Types DTO des factures fournisseurs & règlement binaire — Story 12.2 (#191).
 * Miroir camelCase des réponses backend (kesh-api routes/supplier_invoices.rs).
 */

import type { SupplierSettlementCancelCode } from './settlement-cancel';
import type { SupplierInvoiceCancelCode } from './invoice-cancel';
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';

/**
 * Statut d'une facture fournisseur. Story v017-4b (#849, AC-21) : `draft` — un
 * brouillon, sans écriture ; `open` est la valeur **stockée** de l'état « validée,
 * à payer », qui s'affiche « Validée » (décision Q4, C-v017-4-24).
 */
export type SupplierInvoiceStatus = 'draft' | 'open' | 'paid' | 'cancelled';
export type SettlementType = 'bank_transfer' | 'internal_account';

export interface SupplierInvoiceLineResponse {
	position: number;
	description: string;
	quantity: string;
	unitPrice: string;
	vatRate: string;
	/** Le montant saisi : net quand `pricesIncludeVat` vaut `false`, brut sinon (85-7a). */
	lineTotal: string;
	expenseAccountId: number;
	// Story 85-7b (AC-15) — les champs de 85-7a (AC-16). Toujours rendus par le serveur ;
	// facultatifs ici pour les réponses simulées antérieures (absent = `null`).
	/** Le code TVA de la ligne, `null` sans code. */
	vatCodeId?: number | null;
	/** La TVA facturée saisie ; `null` : la TVA attendue est retenue. */
	vatAmount?: string | null;
	/** La valeur déclarée d'une ligne de TVA seule (TVA d'importation) ; `null` sinon. */
	declaredBaseAmount?: string | null;
	/** Réponses d'écriture seulement : d'où vient le code (`entered`, `account`, `equivalence`). */
	vatCodeSource?: 'entered' | 'account' | 'equivalence';
	/** Réponses d'écriture seulement : l'acquisition de la famille du code proposé, jamais posée. */
	acquisitionCodeId?: number;
	/** Parts calculées à la date de la pièce, à chaque lecture (`null` si elles ne se calculent pas). */
	lineNet?: string | null;
	lineVat?: string | null;
	lineGross?: string | null;
	deductibleVat?: string | null;
	nonDeductibleVat?: string | null;
	acquisitionTax?: string | null;
}

export interface SupplierInvoiceResponse {
	id: number;
	contactId: number;
	supplierInvoiceNumber: string | null;
	/** Le numéro interne (Story 33-1a, #926) : `null` pour un brouillon jamais validé. */
	internalNumber: string | null;
	status: SupplierInvoiceStatus;
	invoiceDate: string;
	dueDate: string | null;
	totalAmount: string;
	creditorIban: string | null;
	creditorQrIban: string | null;
	paymentReference: string | null;
	expectedPaymentAmount: string | null;
	/** Projet analytique affecté (Epic 19, Story 19-3), ou `null`. */
	projectId: number | null;
	/** L'écriture d'achat ; `null` pour un brouillon (Story v017-4a, AC-4). */
	purchaseJournalEntryId: number | null;
	settlementType: SettlementType | null;
	settlementBankAccountId: number | null;
	settlementAccountId: number | null;
	settlementJournalEntryId: number | null;
	paidAt: string | null;
	version: number;
	createdAt: string;
	lines: SupplierInvoiceLineResponse[];
	/**
	 * Story 85-7b (AC-1, AC-15) — la convention de la pièce : `true`, les montants de ligne sont
	 * des bruts (TVA comprise). Toujours rendue par le serveur (85-7a) ; facultative ici pour les
	 * réponses simulées antérieures (absente = `false`).
	 */
	pricesIncludeVat?: boolean;
	/** Story 85-7b (AC-11) — le numéro TVA du fournisseur, lu au contact ; absent s'il n'en a pas. */
	supplierVatNumber?: string;
	/**
	 * Story 85-7b (AC-12) — les avertissements de l'écriture : réponses de `POST`, `PUT`, complétion
	 * et validation seulement, **jamais d'un `GET`**.
	 */
	warnings?: DocumentWarning[];
	/**
	 * Story 25-3-a-2 (#414) — le règlement peut-il être annulé ?
	 *
	 * ⚠️ **`null` veut dire « non calculé », jamais « non »** : seuls le GET et les
	 * neuf gestes qui écrivent le calculent (la création, non). Calculé par la fonction
	 * même qui refuse l'annulation ; ne tient pas compte du rôle.
	 */
	settlementCancellable: boolean | null;
	settlementCancelBlockedBy: SupplierSettlementCancelCode | null;
	/** Le numéro du compte archivé, quand c'est le motif. */
	settlementCancelBlockedLabel: string | null;
	/**
	 * Le lot de paiement **confirmé le plus récent** qui contient la facture.
	 * ⛔ **Historique** : il ne dit PAS d'où vient le règlement courant — il sert
	 * à prévenir un double paiement avant d'annuler.
	 */
	lastConfirmedBatch: { id: number; confirmedAt: string | null } | null;
	/**
	 * Story 89-1 (#1913, M-10) — le lot **confirmé** dont une ligne non libérée retient la
	 * facture (le plus récent), `null` sinon : la facture rouverte n'entrera dans un nouveau
	 * lot qu'après sa libération par un administrateur. C'est ce champ, et non
	 * `lastConfirmedBatch` (historique), qui ouvre le dialogue à case de l'annulation du
	 * règlement.
	 */
	heldByConfirmedBatchId: number | null;
	/**
	 * Story 96-10 (#1880) — le lot **« Créé »** (`generated`) dont une ligne non libérée engage
	 * la facture : `POST …/pay` la refuserait (`409 ILLEGAL_STATE_TRANSITION`). `null` : aucun
	 * lot de ce genre (lot confirmé ou annulé, ligne libérée, facture hors lot) ou non calculé.
	 */
	openPaymentBatch: { id: number; requestedExecutionDate: string } | null;
	/**
	 * Story 25-3-c (#454) — la **facture** peut-elle être annulée ?
	 *
	 * ⚠️ Même discipline que `settlementCancellable` : `null` = non calculé,
	 * jamais « non ». Calculé par la fonction même qui refuse ; ne tient pas
	 * compte du rôle.
	 */
	cancellable: boolean | null;
	cancelBlockedBy: SupplierInvoiceCancelCode | null;
	/** Le numéro du compte archivé, quand c'est le motif. */
	cancelBlockedLabel: string | null;
	/**
	 * Story 30-2c (AC18) — le document de la facture, à **trois états** :
	 * - champ **absent** (`undefined`) : non calculé (réponse de la création) ;
	 * - `null` : la facture n'a pas de document ;
	 * - l'objet : son nom, son type et sa taille.
	 *
	 * ⚠️ `undefined` ne veut jamais dire « sans document » : la fiche ne propose
	 * « Joindre un document » que sur `null`.
	 */
	sourceDocument?: SupplierInvoiceSourceDocument | null;
}

/** Le document d'une facture fournisseur (Story 30-2c, AC18). */
export interface SupplierInvoiceSourceDocument {
	/** Story v017-4a (contrat, F5) : l'identifiant du document importé. */
	importedSupplierInvoiceId: number;
	originalFilename: string;
	mimeType: string;
	byteSize: number;
	/**
	 * D'où vient le lien (Story v017-4a, C-v017-4-29) : `completion` — la facture est
	 * née de la complétion du document ; `attachment` — document joint après coup ;
	 * `null` — lien antérieur à la 0.17.0.
	 */
	linkOrigin: 'completion' | 'attachment' | null;
	/** Les données du QR du document, ou `null` pour un document sans QR. */
	qr: SupplierInvoiceSourceQr | null;
}

/**
 * Les données du QR d'un document, telles que le serveur les expose dans
 * `sourceDocument.qr` (Story v017-4a) — jamais le chemin de stockage ni l'empreinte.
 * Montant en `string` (parité `serde-str`).
 */
export interface SupplierInvoiceSourceQr {
	creditorIban: string | null;
	isQrIban: boolean | null;
	referenceType: string | null;
	referenceValue: string | null;
	amount: string | null;
	currency: string | null;
	creditorName: string | null;
	creditorAddressType: string | null;
	creditorLine1: string | null;
	creditorLine2: string | null;
	creditorPostalCode: string | null;
	creditorTown: string | null;
	creditorCountry: string | null;
}

export interface CancelSupplierSettlementResponse {
	invoice: SupplierInvoiceResponse;
	reversalJournalEntryId: number;
	/**
	 * Story 87-6c (AC-3, AC-5) — les avertissements de l'annulation, tableau vide si rien (absent d'un
	 * serveur antérieur) : `VAT_DEFERRED_RESTORED_AFTER_TRANSITION`, une entrée par côté.
	 */
	warnings?: DocumentWarning[];
}

export interface SupplierInvoiceListItemResponse {
	id: number;
	contactId: number;
	contactName: string;
	supplierInvoiceNumber: string | null;
	internalNumber: string | null;
	status: SupplierInvoiceStatus;
	invoiceDate: string;
	dueDate: string | null;
	totalAmount: string;
	/** Le lot `generated` qui porte la facture (ligne non libérée), sinon `null` ; toujours présent. */
	openPaymentBatchId: number | null;
}

export interface CreateSupplierInvoiceLineRequest {
	description: string;
	quantity: string;
	unitPrice: string;
	/** Requis (85-7a) : `0` pour une acquisition et une ligne de TVA seule. */
	vatRate: string;
	expenseAccountId: number;
	/** Story 85-7b (AC-15) — le code affiché (proposé et placé, ou choisi) ; `null` : colonne vide. */
	vatCodeId: number | null;
	/** La TVA facturée **saisie** (≥ 0, « 0 » compris) ; absente : le serveur retient l'attendue. */
	vatAmount?: string;
	/** La valeur déclarée d'une ligne de TVA seule (> 0) ; sa présence fait la forme. */
	declaredBaseAmount?: string;
}

export interface CreateSupplierInvoiceRequest {
	contactId: number;
	supplierInvoiceNumber?: string | null;
	invoiceDate: string;
	dueDate?: string | null;
	creditorIban?: string | null;
	creditorQrIban?: string | null;
	paymentReference?: string | null;
	expectedPaymentAmount?: string | null;
	/** Projet analytique (Epic 19, Story 19-3) — document-level, optionnel. */
	projectId?: number | null;
	/**
	 * Story 85-7b (AC-1, C-7b-4) — la convention de la pièce, **toujours envoyée** (création,
	 * complétion, édition) : ce qui s'affiche est ce qui part.
	 */
	pricesIncludeVat: boolean;
	lines: CreateSupplierInvoiceLineRequest[];
	/**
	 * Story 48-12a/48-12b (#975) — `true` lève le refus « doublon probable » (même date et
	 * même montant, sans numéro à comparer) ; jamais le refus du même numéro dans la même
	 * année. Envoyé seulement par la confirmation explicite de l'écran (E5). Hérité par le
	 * corps du `PUT` et transmis par la complétion.
	 */
	confirmNotDuplicate?: boolean;
}

/**
 * Story v017-4b (#849, AC-23) — le corps du `PUT` d'un brouillon : celui de la
 * création, plus la `version` lue (verrou optimiste).
 */
export interface UpdateSupplierInvoiceRequest extends CreateSupplierInvoiceRequest {
	version: number;
}

/**
 * Coordonnées extraites d'une QR-facture (Story 12.4) — pré-remplissage seul.
 * Exactement l'un de `creditorIban` / `creditorQrIban` est renseigné.
 * Montant en `string` (parité `serde-str` backend / big.js frontend).
 */
export interface ScanQrResponse {
	creditorIban: string | null;
	creditorQrIban: string | null;
	paymentReference: string | null;
	expectedPaymentAmount: string | null;
	currency: string;
	creditorName: string;
	creditorAddress: string | null;
	unstructuredMessage: string | null;
}

/** Règlement binaire : virement (bankAccountId) ou compte interne (accountId). */
export interface PaySupplierInvoiceRequest {
	settlementType: SettlementType;
	bankAccountId?: number;
	accountId?: number;
	paymentDate: string;
}

export interface ListSupplierInvoicesQuery {
	limit?: number;
	offset?: number;
	/**
	 * Story v017-4b (AC-15, AC-21, AC-27) — filtre serveur sur un ou plusieurs statuts
	 * (`?status=draft,open,paid`) ; absent ou vide : tous.
	 */
	status?: SupplierInvoiceStatus[];
	/** Story 33-1b (#926) — recherche : numéro interne, numéro et nom du fournisseur. */
	q?: string;
	/** Story 33-1b (#926) — tri ; absent : la date, de la plus récente à la plus ancienne. */
	sort?: 'internalNumber';
	order?: 'asc' | 'desc';
}

export interface ListResponse<T> {
	items: T[];
	total: number;
	offset: number;
	limit: number;
}
