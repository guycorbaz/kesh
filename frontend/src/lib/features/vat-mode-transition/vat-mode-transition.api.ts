/**
 * Story 87-3b (AC-1) — client de la transition convenu ↔ reçu (routes de 87-3a).
 *
 * - `GET /api/v1/vat-transitions/{year}` : tout rôle ; aucune écriture.
 * - `POST /api/v1/vat-transitions/{year}` : Comptable et Administrateur ; corps
 *   `{ proposalFingerprint }` ; rend la vue relue (`201`, `posted` rempli ; `200` pour une
 *   proposition devenue vide).
 */
import { apiClient } from '$lib/shared/utils/api-client';
import type { VatModeTransition } from './vat-mode-transition.types';

export async function getVatModeTransition(year: number): Promise<VatModeTransition> {
	return apiClient.get<VatModeTransition>(`/api/v1/vat-transitions/${year}`);
}

export async function postVatModeTransition(
	year: number,
	body: { proposalFingerprint: string },
): Promise<VatModeTransition> {
	return apiClient.post<VatModeTransition>(`/api/v1/vat-transitions/${year}`, body);
}
