/**
 * Client API pour les taux TVA (Story 7.2 — KF-003 ; CRUD admin Story 11-1).
 *
 * - `GET /api/v1/vat-rates` (tous rôles) : taux actifs. `?history=true` →
 *   liste complète (actifs + expirés) pour la vue admin.
 * - `POST`/`PUT`/`DELETE` : Administrateur uniquement (guard backend
 *   `require_admin_role`, FR54). `DELETE` = désactivation soft.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	VatRateResponse,
	NewVatRatePayload,
	UpdateVatRatePayload,
} from './vat-rates.types';

export type {
	VatRateResponse,
	NewVatRatePayload,
	UpdateVatRatePayload,
} from './vat-rates.types';

const BASE = '/api/v1/vat-rates';

/**
 * Liste les taux. Sans argument : les taux actifs non échus (liste par défaut).
 * `history=true` → actifs + expirés (vue admin). Story tva1-2b (#395, AC-1) : `date`
 * (`AAAA-MM-JJ`) → les taux actifs valides à cette date (`?date=`, tva1-1a).
 *
 * `history` et `date` ne se combinent jamais (le serveur rendrait `400`) : c'est une erreur
 * de programmation, refusée ici sans requête (promesse rejetée).
 */
export async function listVatRates(history = false, date?: string): Promise<VatRateResponse[]> {
	if (history && date !== undefined) {
		throw new Error('listVatRates : `history` et `date` ne se combinent pas');
	}
	const url = history
		? `${BASE}?history=true`
		: date !== undefined
			? `${BASE}?date=${encodeURIComponent(date)}`
			: BASE;
	return apiClient.get<VatRateResponse[]>(url);
}

/** Crée un taux (Administrateur). Retourne le taux créé. */
export async function createVatRate(payload: NewVatRatePayload): Promise<VatRateResponse> {
	return apiClient.post<VatRateResponse>(BASE, payload);
}

/** Modifie un taux (label/validTo/active) avec verrou optimiste (Administrateur). */
export async function updateVatRate(
	id: number,
	payload: UpdateVatRatePayload,
): Promise<VatRateResponse> {
	return apiClient.put<VatRateResponse>(`${BASE}/${id}`, payload);
}

/** Désactive (soft-delete) un taux avec verrou optimiste (Administrateur). */
export async function deactivateVatRate(id: number, version: number): Promise<VatRateResponse> {
	return apiClient.delete<VatRateResponse>(`${BASE}/${id}`, { version });
}
