/**
 * Story 86-2 — client des activités TVA et de leurs taux nets (routes de 86-1b).
 *
 * - Lectures (tout rôle) : la liste (`includeInactive=true` partout dans l'écran : sans le
 *   paramètre, le serveur ne rend que les actives), une activité, ses taux nets, la
 *   proposition de ses codes.
 * - Écritures (Administrateur) : activité (`POST`, `PUT` plein avec `version`, `DELETE` avec
 *   `{ version }`), taux net d'une année (`PUT …/net-rates/{year}`, `DELETE` avec `{ version }`),
 *   confirmation des codes proposés (`POST …/codes`, tout ou rien).
 *
 * Aucun identifiant de société n'est envoyé : la société est celle de la session.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	CodeProposal,
	ConfirmCodesPayload,
	ConfirmCodesResponse,
	CreateActivityPayload,
	CreateActivityResponse,
	PutNetRatePayload,
	PutNetRateResponse,
	UpdateActivityPayload,
	VatActivity,
	VatActivitySharesResponse,
	VatNetRateWithWarnings,
} from './vat-activities.types';

const BASE = '/api/v1/vat-activities';

/** Toutes les activités de la société, actives et inactives, triées par numéro. */
export async function listVatActivities(): Promise<VatActivity[]> {
	return apiClient.get<VatActivity[]>(`${BASE}?includeInactive=true`);
}

/** Une activité. */
export async function getVatActivity(id: number): Promise<VatActivity> {
	return apiClient.get<VatActivity>(`${BASE}/${id}`);
}

/** Crée une activité ; la réponse porte la proposition de ses codes (rien n'est créé d'autre). */
export async function createVatActivity(payload: CreateActivityPayload): Promise<CreateActivityResponse> {
	return apiClient.post<CreateActivityResponse>(BASE, payload);
}

/** Remplace une activité (corps plein), verrou optimiste. */
export async function updateVatActivity(id: number, payload: UpdateActivityPayload): Promise<VatActivity> {
	return apiClient.put<VatActivity>(`${BASE}/${id}`, payload);
}

/** Supprime une activité sans emploi, verrou optimiste. `204`. */
export async function deleteVatActivity(id: number, version: number): Promise<void> {
	await apiClient.delete<void>(`${BASE}/${id}`, { version });
}

/** Les taux nets d'une activité, année décroissante, chacun avec ses avertissements. */
export async function listNetRates(activityId: number): Promise<VatNetRateWithWarnings[]> {
	return apiClient.get<VatNetRateWithWarnings[]>(`${BASE}/${activityId}/net-rates`);
}

/** Crée (`version` omise) ou remplace (`version` exigée) le taux net d'une année. */
export async function putNetRate(
	activityId: number,
	year: number,
	payload: PutNetRatePayload,
): Promise<PutNetRateResponse> {
	return apiClient.put<PutNetRateResponse>(`${BASE}/${activityId}/net-rates/${year}`, payload);
}

/** Supprime le taux net d'une année, verrou optimiste. `204`. */
export async function deleteNetRate(activityId: number, year: number, version: number): Promise<void> {
	await apiClient.delete<void>(`${BASE}/${activityId}/net-rates/${year}`, { version });
}

/** La proposition des codes d'une activité (vide pour une activité inactive). N'écrit rien. */
export async function getCodeProposal(activityId: number): Promise<CodeProposal> {
	return apiClient.get<CodeProposal>(`${BASE}/${activityId}/code-proposal`);
}

/** Confirme les codes cochés : un seul appel, tout ou rien. */
export async function confirmCodes(
	activityId: number,
	payload: ConfirmCodesPayload,
): Promise<ConfirmCodesResponse> {
	return apiClient.post<ConfirmCodesResponse>(`${BASE}/${activityId}/codes`, payload);
}

/**
 * Story 86-3 (AC-11, AC-12) — les parts des activités de l'année `year` sur trois années civiles,
 * et les avertissements annuels de la TDFN. Réemployé par le formulaire de la période (86-5b).
 */
export async function getVatActivityShares(year: number): Promise<VatActivitySharesResponse> {
	return apiClient.get<VatActivitySharesResponse>(`${BASE}/shares?year=${year}`);
}
