/**
 * Types DTO des lots de paiement pain.001 — Story 12.3 (#191).
 * Miroir camelCase des réponses backend (kesh-api routes/payment_batches.rs).
 */

export type PaymentBatchStatus = 'generated' | 'confirmed' | 'cancelled';

/**
 * Story 89-1 (#1873, M-8) — l'état du fichier d'un lot : téléchargé au moins une fois,
 * jamais téléchargé (lot tracé), ou inconnu (lot d'avant la mise à jour ou restauré,
 * traité comme téléchargé).
 */
export type Pain001FileState = 'downloaded' | 'not_downloaded' | 'unknown';

/** Story 89-1 (M-5) — le motif d'une annulation par un administrateur. */
export type CancelDeclaration = 'payments_rejected' | 'debit_on_statement';

export interface PaymentBatchItemResponse {
	supplierInvoiceId: number;
	/** Story 33-1b (#926, C-e331-26) — les deux numéros de la facture du lot. */
	internalNumber: string | null;
	supplierInvoiceNumber: string | null;
	position: number;
	endToEndId: string;
	amount: string;
	/** Story 89-1 (M-4) — libération de la ligne par un administrateur. */
	releasedAt: string | null;
	/**
	 * Story 89-1 (revue de code P1, LOW-1) — la ligne se libérerait maintenant, selon la
	 * règle même de la libération (calculée par le serveur) ; l'écran n'offre « Libérer »
	 * qu'à elle.
	 */
	releasable: boolean;
}

/** Story 89-1 (M-8) — l'état du fichier, commun à la fiche et à la liste. */
export interface Pain001StateFields {
	pain001DownloadedAt: string | null;
	pain001FileState: Pain001FileState;
	cancelDeclaration: CancelDeclaration | null;
}

export interface PaymentBatchResponse extends Pain001StateFields {
	id: number;
	bankAccountId: number;
	status: PaymentBatchStatus;
	requestedExecutionDate: string;
	totalAmount: string;
	msgId: string;
	confirmedAt: string | null;
	version: number;
	createdAt: string;
	items: PaymentBatchItemResponse[];
}

export interface PaymentBatchListItemResponse extends Pain001StateFields {
	id: number;
	bankAccountId: number;
	status: PaymentBatchStatus;
	requestedExecutionDate: string;
	totalAmount: string;
	createdAt: string;
}

export interface PaymentBatchFailedItemResponse {
	supplierInvoiceId: number;
	errorCode: string;
	details: unknown | null;
}

export interface CreatePaymentBatchRequest {
	bankAccountId: number;
	requestedExecutionDate: string;
	supplierInvoiceIds: number[];
}

export interface CreatePaymentBatchResponse {
	/**
	 * `null` si aucune facture n'est acceptée, ou si le nom d'un fournisseur est trop long pour la
	 * banque (#2297) : les factures valides ne sont alors ni dans un lot ni dans `failed`.
	 */
	batch: PaymentBatchResponse | null;
	failed: PaymentBatchFailedItemResponse[];
}

export interface ConfirmPaymentBatchRequest {
	paymentDate: string;
}

export interface ListPaymentBatchesQuery {
	limit?: number;
	offset?: number;
}

export interface ListResponse<T> {
	items: T[];
	total: number;
	offset: number;
	limit: number;
}
