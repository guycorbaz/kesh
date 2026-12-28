/**
 * Client API typé pour les fiches de bail (Stories 80-1b et 80-4c-bis) : routes des 80-1a et 80-4b,
 * `docs/api-external.md` § *Fiches de bail*.
 */

import { apiClient, LONG_OPERATION_TIMEOUT_MS } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename } from '$lib/shared/utils/download';
import type {
	LeaseCreateBody,
	LeaseListItem,
	LeaseMonthResponse,
	LeasePdfContents,
	LeaseResponse,
	LeaseUpdateBody,
	ListLeasesQuery,
	ListResponse,
	PrepareLeaseInvoicesResponse,
	ValidateLeaseInvoicesResponse
} from './leases.types';

function buildQueryString(q: ListLeasesQuery): string {
	const params = new URLSearchParams();
	if (q.buildingId) params.set('buildingId', String(q.buildingId));
	if (q.unitId) params.set('unitId', String(q.unitId));
	if (q.includeArchived) params.set('includeArchived', 'true');
	if (q.limit !== undefined) params.set('limit', String(q.limit));
	if (q.offset !== undefined) params.set('offset', String(q.offset));
	const s = params.toString();
	return s ? `?${s}` : '';
}

export async function listLeases(
	query: ListLeasesQuery = {}
): Promise<ListResponse<LeaseListItem>> {
	return apiClient.get<ListResponse<LeaseListItem>>(`/api/v1/leases${buildQueryString(query)}`);
}

export async function getLease(id: number): Promise<LeaseResponse> {
	return apiClient.get<LeaseResponse>(`/api/v1/leases/${id}`);
}

export async function createLease(body: LeaseCreateBody): Promise<LeaseResponse> {
	return apiClient.post<LeaseResponse>('/api/v1/leases', body);
}

export async function updateLease(id: number, body: LeaseUpdateBody): Promise<LeaseResponse> {
	return apiClient.put<LeaseResponse>(`/api/v1/leases/${id}`, body);
}

export async function archiveLease(id: number, version: number): Promise<LeaseResponse> {
	return apiClient.put<LeaseResponse>(`/api/v1/leases/${id}/archive`, { version });
}

export async function reactivateLease(id: number, version: number): Promise<LeaseResponse> {
	return apiClient.put<LeaseResponse>(`/api/v1/leases/${id}/reactivate`, { version });
}

// ---------------------------------------------------------------------------------------------
// Les loyers d'un mois (Story 80-5c)
// ---------------------------------------------------------------------------------------------

const MONTH_ROUTE = '/api/v1/leases/invoices';

/** Un geste du mois peut durer (500 factures, 500 PDF) et ne se rejoue jamais seul (AC-9, AC-13). */
const LONG_WITHOUT_RETRY = { timeoutMs: LONG_OPERATION_TIMEOUT_MS, retry: false } as const;

/** L'état des loyers d'un mois (`AAAA-MM`). N'écrit rien. */
export async function getLeaseMonth(month: string): Promise<LeaseMonthResponse> {
	return apiClient.get<LeaseMonthResponse>(`${MONTH_ROUTE}?month=${encodeURIComponent(month)}`);
}

/** Prépare les brouillons du mois. */
export async function prepareLeaseInvoices(month: string): Promise<PrepareLeaseInvoicesResponse> {
	return apiClient.post<PrepareLeaseInvoicesResponse>(`${MONTH_ROUTE}/prepare`, { month }, LONG_WITHOUT_RETRY);
}

/** Valide des brouillons de loyer, chacun à la version **affichée**. */
export async function validateLeaseInvoices(
	invoices: { invoiceId: number; version: number }[]
): Promise<ValidateLeaseInvoicesResponse> {
	return apiClient.post<ValidateLeaseInvoicesResponse>(`${MONTH_ROUTE}/validate`, { invoices }, LONG_WITHOUT_RETRY);
}

/**
 * Le sommaire du PDF du mois. ⚠️ À lire **avant** le fichier, et jamais d'office : il fige les PDF
 * des factures qui ne le sont pas encore.
 */
export async function getLeaseMonthPdfContents(month: string): Promise<LeasePdfContents> {
	return apiClient.get<LeasePdfContents>(
		`${MONTH_ROUTE}/pdf/contents?month=${encodeURIComponent(month)}`,
		LONG_WITHOUT_RETRY
	);
}

/**
 * Le fichier du mois, avec le nom que lui donne le serveur (`null` si l'en-tête manque).
 * `doubleSided` le prépare pour l'impression des deux côtés (Story 80-7).
 */
export async function getLeaseMonthPdf(
	month: string,
	doubleSided = false
): Promise<{ blob: Blob; filename: string | null }> {
	const requete = `month=${encodeURIComponent(month)}${doubleSided ? '&doubleSided=true' : ''}`;
	const res = await apiClient.getBlob(`${MONTH_ROUTE}/pdf?${requete}`, LONG_WITHOUT_RETRY);
	return {
		blob: await res.blob(),
		filename: parseContentDispositionFilename(res.headers.get('Content-Disposition'))
	};
}
