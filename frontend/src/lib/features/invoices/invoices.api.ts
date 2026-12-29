/**
 * Client API typé pour les factures brouillon (Story 5.1).
 */

import { ENTRY_PIECE_UPLOAD_TIMEOUT_MS } from '$lib/features/journal-entries/entry-pieces.api';
import { apiClient, EMAIL_SEND_TIMEOUT_MS, type CallOptions } from '$lib/shared/utils/api-client';
import type {
	CreateInvoiceRequest,
	DueDatesQuery,
	DueDatesResponse,
	EmailPreviewResponse,
	InvoiceListItemResponse,
	InvoiceResponse,
	InvoiceSettingsResponse,
	ListInvoicesQuery,
	ListResponse,
	OriginalPdfResponse,
	SettleInvoiceRequest,
	SendInvoiceEmailRequest,
	SettleInvoiceResponse,
	InvoiceSettlementResponse,
	CancelSettlementResponse,
	UpdateInvoiceRequest,
	UpdateInvoiceSettingsRequest,
	WriteOffInvoiceRequest,
	WriteOffInvoiceResponse,
} from './invoices.types';

function buildQueryString(q: ListInvoicesQuery): string {
	const p = new URLSearchParams();
	if (q.search) p.set('search', q.search);
	if (q.status) p.set('status', q.status);
	if (q.contactId !== undefined) p.set('contactId', String(q.contactId));
	if (q.dateFrom) p.set('dateFrom', q.dateFrom);
	if (q.dateTo) p.set('dateTo', q.dateTo);
	// Story 21-6a : `all` est le défaut backend (no-op) → jamais sérialisé,
	// cohérent avec la convention « on n'écrit que le non-défaut » de syncUrl.
	if (q.paused && q.paused !== 'all') p.set('paused', q.paused);
	// Story 99-4 (#1984) : même convention, `all` (Toutes) n'est jamais écrit.
	if (q.paymentStatus && q.paymentStatus !== 'all') p.set('paymentStatus', q.paymentStatus);
	if (q.sortBy) p.set('sortBy', q.sortBy);
	if (q.sortDirection) p.set('sortDirection', q.sortDirection);
	if (q.limit !== undefined) p.set('limit', String(q.limit));
	if (q.offset !== undefined) p.set('offset', String(q.offset));
	const s = p.toString();
	return s ? `?${s}` : '';
}

export async function listInvoices(
	query: ListInvoicesQuery = {},
): Promise<ListResponse<InvoiceListItemResponse>> {
	return apiClient.get(`/api/v1/invoices${buildQueryString(query)}`);
}

/** Lit une facture. `call` : options d'appel, `{ retry: false }` pour la relecture d'après un refus. */
export async function getInvoice(id: number, call?: CallOptions): Promise<InvoiceResponse> {
	return apiClient.get(`/api/v1/invoices/${id}`, call);
}

export async function createInvoice(req: CreateInvoiceRequest): Promise<InvoiceResponse> {
	return apiClient.post('/api/v1/invoices', req);
}

export async function updateInvoice(
	id: number,
	req: UpdateInvoiceRequest,
): Promise<InvoiceResponse> {
	return apiClient.put(`/api/v1/invoices/${id}`, req);
}

export async function deleteInvoice(id: number): Promise<void> {
	return apiClient.delete(`/api/v1/invoices/${id}`);
}

// --- Story 5.2 : validation + config ---

/**
 * Valide une facture. `acknowledgeVatStatus` (Story 87-8) : `false` demande au serveur de
 * refuser (`409 VAT_STATUS_TO_CONFIRM`) si le statut TVA de la date appelle une confirmation ;
 * `true` la donne.
 */
export async function validateInvoice(
	id: number,
	acknowledgeVatStatus: boolean,
): Promise<InvoiceResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/validate`, { acknowledgeVatStatus });
}

/**
 * Dévalide une facture (Story 25-2-b-1, #440) : elle repasse en brouillon,
 * **garde son numéro**, et son écriture comptable est supprimée.
 *
 * ⚠️ Prend un `version` là où {@link validateInvoice} n'en prend pas :
 * la dévalidation porte le verrou optimiste. Rend la facture à jour, lignes
 * comprises — l'appelant n'a pas à la relire.
 */
export async function unvalidateInvoice(
	id: number,
	version: number,
): Promise<InvoiceResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/unvalidate`, { version });
}

/**
 * Refige le PDF d'une facture dont le fichier a disparu (Story 25-6-b, #387) —
 * **Admin**. Produit un nouveau document, pas l'original. Rend la facture à jour.
 */
export async function refreezeInvoicePdf(id: number): Promise<InvoiceResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/pdf/refreeze`, {});
}

export async function getInvoiceSettings(): Promise<InvoiceSettingsResponse> {
	return apiClient.get('/api/v1/company/invoice-settings');
}

export async function updateInvoiceSettings(
	req: UpdateInvoiceSettingsRequest,
): Promise<InvoiceSettingsResponse> {
	return apiClient.put('/api/v1/company/invoice-settings', req);
}

// --- Story 5.4 : échéancier ---

function buildDueDatesQueryString(q: DueDatesQuery): string {
	const p = new URLSearchParams();
	if (q.search) p.set('search', q.search);
	if (q.contactId !== undefined) p.set('contactId', String(q.contactId));
	if (q.dateFrom) p.set('dateFrom', q.dateFrom);
	if (q.dateTo) p.set('dateTo', q.dateTo);
	if (q.dueBefore) p.set('dueBefore', q.dueBefore);
	if (q.paymentStatus) p.set('paymentStatus', q.paymentStatus);
	if (q.sortBy) p.set('sortBy', q.sortBy);
	if (q.sortDirection) p.set('sortDirection', q.sortDirection);
	if (q.limit !== undefined) p.set('limit', String(q.limit));
	if (q.offset !== undefined) p.set('offset', String(q.offset));
	const s = p.toString();
	return s ? `?${s}` : '';
}

export async function listDueDates(query: DueDatesQuery = {}): Promise<DueDatesResponse> {
	return apiClient.get(`/api/v1/invoices/due-dates${buildDueDatesQueryString(query)}`);
}

/**
 * Enregistre un règlement — Story 24-3 (#372).
 *
 * ⛔ **Remplace `markInvoicePaid` / `unmarkInvoicePaid`, supprimés avec leurs
 * routes.** Un marquage qui n'écrivait rien s'annulait gratuitement ; un
 * règlement qui produit son écriture s'annule par **contre-passation** —
 * `cancelInvoiceSettlement` (Story 25-3-a-1).
 *
 * ⛔ **La `version` de la facture est exigée** (Story 34-5, #951) : le serveur la
 * compare sous verrou et refuse en `409 OPTIMISTIC_LOCK_CONFLICT` un règlement
 * lancé sur une facture qui a changé sans relecture — corps renvoyé après une
 * réponse perdue, second onglet, relance d'une intégration. L'appelant relit alors
 * la facture avant tout nouvel essai ; un envoi à la version relue est un nouveau
 * règlement, accepté. Le refus du trop-perçu reste le garde de la somme.
 */
export async function settleInvoice(
	id: number,
	req: SettleInvoiceRequest,
): Promise<SettleInvoiceResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/settlements`, req);
}

/**
 * Solde le reste d'une facture, imputé au compte de sa nature — Story 25-4-d2b
 * (API : 25-4-d2a). La réponse porte la facture relue.
 */
export async function writeOffInvoice(
	id: number,
	req: WriteOffInvoiceRequest,
): Promise<WriteOffInvoiceResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/write-off`, req);
}

/** Les règlements d'une facture, avec ce qui empêche de les annuler — Story 25-3-a-1 (#414). */
export async function listInvoiceSettlements(id: number): Promise<InvoiceSettlementResponse[]> {
	return apiClient.get(`/api/v1/invoices/${id}/settlements`);
}

/**
 * Annule un règlement par **contre-passation** datée du jour — Story 25-3-a-1 (#414).
 * La réponse porte la facture relue (`paidAt`, `amountDue` à jour).
 */
export async function cancelInvoiceSettlement(
	id: number,
	settlementId: number,
): Promise<CancelSettlementResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/settlements/${settlementId}/cancel`, {});
}

// Story 20-3b2 — Envoi de facture par e-mail (#224)

/** Preview pré-remplie (template rendu dans la langue du contact, destinataire verrouillé). */
export async function getInvoiceEmailPreview(id: number): Promise<EmailPreviewResponse> {
	return apiClient.get(`/api/v1/invoices/${id}/email-preview`);
}

/** Envoie la facture (PDF QR joint) au contact. Retourne la facture marquée (`emailedAt`/`emailedTo`). */
export async function sendInvoiceEmail(
	id: number,
	req: SendInvoiceEmailRequest,
): Promise<InvoiceResponse> {
	return apiClient.post(`/api/v1/invoices/${id}/send-email`, req, {
		timeoutMs: EMAIL_SEND_TIMEOUT_MS,
	});
}

/**
 * Télécharge l'export CSV échéancier (BOM UTF-8, `;`, CRLF, montants suisses).
 * Passe par `apiClient.getBlob()` pour conserver l'auth JWT + le refresh 401.
 */
export async function exportDueDatesCsv(query: DueDatesQuery = {}): Promise<Blob> {
	const res = await apiClient.getBlob(
		`/api/v1/invoices/due-dates/export.csv${buildDueDatesQueryString(query)}`,
	);
	return res.blob();
}

/**
 * Story 55-3b (AC-3, D12) — le PDF d'une facture, en `Blob`.
 *
 * ⚠️ `GET /invoices/{id}/pdf` **fige** une facture qui ne l'est pas encore. Avec `{ freeze: false }`
 * (Story 115-2a, #1713), rien ne s'écrit : le serveur rend un PDF déjà figé, ou refuse
 * (`409 INVOICE_PDF_NOT_FROZEN`). C'est la lecture des justificatifs d'une écriture.
 */
export async function fetchInvoicePdf(invoiceId: number, options: { freeze?: false } = {}): Promise<Blob> {
	const query = options.freeze === false ? '?freeze=false' : '';
	const response = await apiClient.getBlob(`/api/v1/invoices/${invoiceId}/pdf${query}`);
	return response.blob();
}

/**
 * Story 115-2b (#1609) — joint à la facture le PDF que le client a reçu ; `replace` remplace celui qu'elle a déjà.
 * Sans rejeu et avec le délai d'une pièce jointe. Renvoyer le même fichier est sans danger (`duplicate: true`).
 */
export function attachOriginalPdf(invoiceId: number, file: File, replace: boolean): Promise<OriginalPdfResponse> {
	const form = new FormData();
	form.append('file', file, file.name);
	return apiClient.putFormData<OriginalPdfResponse>(
		`/api/v1/invoices/${invoiceId}/original-pdf${replace ? '?replace=true' : ''}`,
		form,
		{ retry: false, timeoutMs: ENTRY_PIECE_UPLOAD_TIMEOUT_MS },
	);
}
