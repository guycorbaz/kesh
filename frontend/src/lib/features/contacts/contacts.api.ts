/**
 * Client API typé pour les contacts (Story 4.1).
 */

import { apiClient, type CallOptions } from '$lib/shared/utils/api-client';
import type {
	ArchiveContactRequest,
	ContactResponse,
	CreateContactRequest,
	ListContactsQuery,
	ListResponse,
	ReactivateContactRequest,
	UpdateContactRequest
} from './contacts.types';

function buildQueryString(q: ListContactsQuery): string {
	const params = new URLSearchParams();
	if (q.search) params.set('search', q.search);
	if (q.contactType) params.set('contactType', q.contactType);
	if (q.isClient !== undefined) params.set('isClient', String(q.isClient));
	if (q.isSupplier !== undefined) params.set('isSupplier', String(q.isSupplier));
	if (q.includeArchived) params.set('includeArchived', 'true');
	if (q.sortBy) params.set('sortBy', q.sortBy);
	if (q.sortDirection) params.set('sortDirection', q.sortDirection);
	if (q.limit !== undefined) params.set('limit', String(q.limit));
	if (q.offset !== undefined) params.set('offset', String(q.offset));
	const s = params.toString();
	return s ? `?${s}` : '';
}

/** Une page de contacts. `call` : voir {@link getContact}. */
export async function listContacts(
	query: ListContactsQuery = {},
	call?: CallOptions
): Promise<ListResponse<ContactResponse>> {
	return apiClient.get<ListResponse<ContactResponse>>(
		`/api/v1/contacts${buildQueryString(query)}`,
		call
	);
}

/**
 * Un contact par son identifiant. `call` : `{ retry: false }` pour une relecture dont l'échec est
 * déjà traité par l'écran (Story 99-1, #1370 : la relecture après un conflit de version), sans
 * les ~14 s de rejeu. ⚠️ `retry: false` n'évite PAS le bandeau « service dégradé » : le client
 * l'allume au premier échec réseau, quel que soit `retry`.
 */
export async function getContact(id: number, call?: CallOptions): Promise<ContactResponse> {
	return apiClient.get<ContactResponse>(`/api/v1/contacts/${id}`, call);
}

export async function createContact(req: CreateContactRequest): Promise<ContactResponse> {
	return apiClient.post<ContactResponse>('/api/v1/contacts', req);
}

export async function updateContact(
	id: number,
	req: UpdateContactRequest
): Promise<ContactResponse> {
	return apiClient.put<ContactResponse>(`/api/v1/contacts/${id}`, req);
}

export async function archiveContact(
	id: number,
	req: ArchiveContactRequest
): Promise<ContactResponse> {
	return apiClient.put<ContactResponse>(`/api/v1/contacts/${id}/archive`, req);
}

/** Réactive un contact archivé (#2304) ; déjà actif, il est rendu tel quel. */
export async function reactivateContact(
	id: number,
	req: ReactivateContactRequest
): Promise<ContactResponse> {
	return apiClient.put<ContactResponse>(`/api/v1/contacts/${id}/reactivate`, req);
}
