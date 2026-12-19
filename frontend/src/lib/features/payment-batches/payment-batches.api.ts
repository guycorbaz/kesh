/**
 * Client API typé pour les lots de paiement pain.001 — Story 12.3 (#191).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';
import type {
	CancelDeclaration,
	ConfirmPaymentBatchRequest,
	CreatePaymentBatchRequest,
	CreatePaymentBatchResponse,
	ListPaymentBatchesQuery,
	ListResponse,
	PaymentBatchListItemResponse,
	PaymentBatchResponse,
} from './payment-batches.types';

function buildQueryString(q: ListPaymentBatchesQuery): string {
	const p = new URLSearchParams();
	if (q.limit !== undefined) p.set('limit', String(q.limit));
	if (q.offset !== undefined) p.set('offset', String(q.offset));
	const s = p.toString();
	return s ? `?${s}` : '';
}

export async function listPaymentBatches(
	query: ListPaymentBatchesQuery = {},
): Promise<ListResponse<PaymentBatchListItemResponse>> {
	return apiClient.get(`/api/v1/payment-batches${buildQueryString(query)}`);
}

export async function getPaymentBatch(id: number): Promise<PaymentBatchResponse> {
	return apiClient.get(`/api/v1/payment-batches/${id}`);
}

/** Crée un lot (génération) ; retourne le lot créé + les factures refusées. */
export async function createPaymentBatch(
	req: CreatePaymentBatchRequest,
): Promise<CreatePaymentBatchResponse> {
	return apiClient.post('/api/v1/payment-batches', req);
}

/** Confirme un lot : poste les règlements et marque les factures payées. */
export async function confirmPaymentBatch(
	id: number,
	req: ConfirmPaymentBatchRequest,
): Promise<PaymentBatchResponse> {
	return apiClient.post(`/api/v1/payment-batches/${id}/confirm`, req);
}

/**
 * Annule un lot généré dont le fichier n'a jamais été téléchargé (déverrouille les
 * factures). Story 89-1 : un lot téléchargé ou inconnu est refusé
 * (`409 PAYMENT_BATCH_FILE_DOWNLOADED`).
 */
export async function cancelPaymentBatch(id: number): Promise<PaymentBatchResponse> {
	return apiClient.post(`/api/v1/payment-batches/${id}/cancel`, {});
}

/** URL de téléchargement du fichier pain.001. */
export function pain001DownloadUrl(id: number): string {
	return `/api/v1/payment-batches/${id}/pain001`;
}

/**
 * Story 89-1 (#1873, M-1, M-2) — télécharge le fichier pain.001 et le remet au
 * navigateur. Le premier téléchargement fige le fichier côté serveur ; les suivants
 * rendent les mêmes octets. Rejette l'`ApiError` du serveur (`409` d'un lot annulé ou
 * dont une ligne est libérée). Sans rejeu : chaque appel s'inscrit au journal.
 */
export async function downloadPain001(id: number): Promise<void> {
	const res = await apiClient.getBlob(pain001DownloadUrl(id), { retry: false });
	const blob = await res.blob();
	const filename =
		parseContentDispositionFilename(res.headers.get('Content-Disposition')) ?? `pain001-${id}.xml`;
	triggerDownload(blob, filename);
}

/**
 * Story 89-1 (#1873, #1913, M-4) — libère la facture `supplierInvoiceId` du lot
 * (Administrateur en session). `confirmed: true` atteste la vérification dans
 * l'e-banking.
 */
export async function releasePaymentBatchItem(
	id: number,
	supplierInvoiceId: number,
): Promise<PaymentBatchResponse> {
	return apiClient.post(`/api/v1/payment-batches/${id}/items/${supplierInvoiceId}/release`, {
		confirmed: true,
	});
}

/**
 * Story 89-1 (#1873, M-5) — annule un lot téléchargé, par un administrateur, avec
 * son motif.
 */
export async function cancelPaymentBatchDeclared(
	id: number,
	declaration: CancelDeclaration,
): Promise<PaymentBatchResponse> {
	return apiClient.post(`/api/v1/payment-batches/${id}/cancel-declared`, {
		declaration,
		confirmed: true,
	});
}
