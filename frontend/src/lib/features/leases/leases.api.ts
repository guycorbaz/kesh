/**
 * Client API typé pour les fiches de bail (Stories 80-1b et 80-4c-bis) : routes des 80-1a et 80-4b,
 * `docs/api-external.md` § *Fiches de bail*.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	LeaseCreateBody,
	LeaseListItem,
	LeaseResponse,
	LeaseUpdateBody,
	ListLeasesQuery,
	ListResponse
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
