import { apiClient } from '$lib/shared/utils/api-client';
import { parseContentDispositionFilename, triggerDownload } from '$lib/shared/utils/download';
import type {
	AccountResponse,
	CreateAccountRequest,
	UpdateAccountRequest,
	ArchiveAccountRequest,
	ReactivateAccountRequest,
	FreezeAccountRequest,
	UnfreezeAccountRequest,
	ApplyVatDefaultsRequest,
	ApplyVatDefaultsResponse,
	VatDefaultProposalsResponse,
} from './accounts.types';
import type { ApplyGroupsRequest, ApplyGroupsResponse } from './group-proposals';

export async function fetchAccounts(includeArchived = false): Promise<AccountResponse[]> {
	return apiClient.get<AccountResponse[]>(
		`/api/v1/accounts?includeArchived=${includeArchived}`
	);
}

export async function createAccount(req: CreateAccountRequest): Promise<AccountResponse> {
	return apiClient.post<AccountResponse>('/api/v1/accounts', req);
}

export async function updateAccount(
	id: number,
	req: UpdateAccountRequest
): Promise<AccountResponse> {
	return apiClient.put<AccountResponse>(`/api/v1/accounts/${id}`, req);
}

export async function archiveAccount(
	id: number,
	req: ArchiveAccountRequest
): Promise<AccountResponse> {
	return apiClient.put<AccountResponse>(`/api/v1/accounts/${id}/archive`, req);
}

/**
 * Réactive un compte archivé (Story 14-3a, #269).
 *
 * `PUT` par symétrie locale avec `archiveAccount` — la feature Projets utilise
 * `POST /unarchive`, mais on privilégie ici la cohérence de la ressource.
 *
 * Peut échouer en 409 : parent archivé, conflit de version, ou
 * `ACCOUNT_ROLE_ALREADY_ASSIGNED` si le rôle singleton du compte a été repris
 * par un autre compte pendant son archivage.
 */
export async function reactivateAccount(
	id: number,
	req: ReactivateAccountRequest
): Promise<AccountResponse> {
	return apiClient.put<AccountResponse>(`/api/v1/accounts/${id}/reactivate`, req);
}

/**
 * Story 100-1 (#2056) — l'adresse du plan comptable imprimé (PDF) ou exporté
 * (CSV) : `GET /api/v1/accounts/export`, ouvert à tous les rôles.
 */
export function accountsExportUrl(format: 'pdf' | 'csv', includeArchived: boolean): string {
	return `/api/v1/accounts/export?format=${format}&includeArchived=${includeArchived}`;
}

/**
 * Story 100-1 — télécharge le plan comptable (PDF ou CSV). Le nom du fichier est
 * celui que donne le serveur (`Content-Disposition`) ; à défaut, un nom neutre.
 * Un échec (réseau, refus) remonte tel quel à l'appelant, qui l'annonce.
 */
export async function downloadAccountsExport(
	format: 'pdf' | 'csv',
	includeArchived: boolean
): Promise<void> {
	const response = await apiClient.getBlob(accountsExportUrl(format, includeArchived));
	const blob = await response.blob();
	const filename =
		parseContentDispositionFilename(response.headers.get('Content-Disposition')) ??
		`kesh-plan-comptable.${format}`;
	triggerDownload(blob, filename);
}

/**
 * Story 46-5b — crée des comptes de groupe et y range des comptes, en une
 * transaction, tout ou rien (`POST /api/v1/accounts/groups`, Story 46-5a).
 * Un refus n'a rien écrit ; il porte `details.groupStep` (codes existants) ou
 * `details.groupIndex` (`ACCOUNT_GROUP_INVALID`). Fermée aux clés d'API.
 */
export async function applyGroups(req: ApplyGroupsRequest): Promise<ApplyGroupsResponse> {
	return apiClient.post<ApplyGroupsResponse>('/api/v1/accounts/groups', req);
}

/**
 * Story 82-3a — les codes TVA par défaut que Kesh propose pour les comptes sans défaut
 * (`GET /api/v1/accounts/vat-defaults/proposals`). N'écrit rien.
 */
export async function getVatDefaultProposals(): Promise<VatDefaultProposalsResponse> {
	return apiClient.get<VatDefaultProposalsResponse>('/api/v1/accounts/vat-defaults/proposals');
}

/**
 * Story 82-3a — pose en lot les défauts acceptés ou corrigés (`POST /api/v1/accounts/vat-defaults`,
 * 500 éléments au plus). Réponse `{ accepted, failed }` : un refus par compte n'annule pas les
 * autres. Fermée aux clés d'API.
 */
export async function applyVatDefaults(req: ApplyVatDefaultsRequest): Promise<ApplyVatDefaultsResponse> {
	return apiClient.post<ApplyVatDefaultsResponse>('/api/v1/accounts/vat-defaults', req);
}

/**
 * Story 88-1a — pose ou avance le gel d'un compte (Administrateur, Comptable).
 * Refus : `400 INVALID_INPUT` (message traduit), `409 ILLEGAL_STATE_TRANSITION`.
 */
export async function freezeAccount(
	id: number,
	req: FreezeAccountRequest
): Promise<AccountResponse> {
	return apiClient.post<AccountResponse>(`/api/v1/accounts/${id}/freeze`, req);
}

/** Story 88-1a — recule ou retire le gel d'un compte (Administrateur seul, motif obligatoire). */
export async function unfreezeAccount(
	id: number,
	req: UnfreezeAccountRequest
): Promise<AccountResponse> {
	return apiClient.post<AccountResponse>(`/api/v1/accounts/${id}/freeze/release`, req);
}
