/**
 * Client API typé pour les fiches de bail (Story 80-1b) : routes de la 80-1a,
 * `docs/api-external.md` § *Fiches de bail*.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	LeaseRequestBody,
	LeaseResponse,
	LeaseListItem,
	ListLeasesQuery,
	ListResponse
} from './leases.types';

function buildQueryString(q: ListLeasesQuery): string {
	const params = new URLSearchParams();
	if (q.search) params.set('search', q.search);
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

export async function createLease(body: LeaseRequestBody): Promise<LeaseResponse> {
	return apiClient.post<LeaseResponse>('/api/v1/leases', body);
}

export async function updateLease(id: number, body: LeaseRequestBody): Promise<LeaseResponse> {
	return apiClient.put<LeaseResponse>(`/api/v1/leases/${id}`, body);
}

export async function archiveLease(id: number, version: number): Promise<LeaseResponse> {
	return apiClient.put<LeaseResponse>(`/api/v1/leases/${id}/archive`, { version });
}

export async function reactivateLease(id: number, version: number): Promise<LeaseResponse> {
	return apiClient.put<LeaseResponse>(`/api/v1/leases/${id}/reactivate`, { version });
}
