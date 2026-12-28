/**
 * Story 87-5b (AC-1) — client de `/api/v1/vat-instalments` (routes de 87-5a). Les gestes qui écrivent
 * passent `{ retry: false }` : aucun rejeu sur une coupure, l'écran relit (issue inconnue).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	CreateVatInstalmentBody,
	UpdateVatInstalmentBody,
	VatInstalment,
	VatInstalmentsOfYear,
} from './vat-instalments.types';

const BASE = '/api/v1/vat-instalments';

/** Les acomptes de l'année (lecture sans trace). */
export function listVatInstalments(year: number): Promise<VatInstalmentsOfYear> {
	return apiClient.get<VatInstalmentsOfYear>(`${BASE}?year=${year}`);
}

/** Saisit un acompte (`201`, l'acompte et ses notices). */
export function createVatInstalment(body: CreateVatInstalmentBody): Promise<VatInstalment> {
	return apiClient.post<VatInstalment>(BASE, body, { retry: false });
}

/** Modifie un acompte (`200`, l'acompte et ses notices). */
export function updateVatInstalment(id: number, body: UpdateVatInstalmentBody): Promise<VatInstalment> {
	return apiClient.put<VatInstalment>(`${BASE}/${id}`, body, { retry: false });
}

/** Supprime un acompte non payé (`204`). */
export function deleteVatInstalment(id: number, version: number): Promise<void> {
	return apiClient.delete(`${BASE}/${id}`, { version }, { retry: false });
}
