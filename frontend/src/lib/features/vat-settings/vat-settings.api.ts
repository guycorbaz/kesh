/**
 * Story tva1-3 — client API des réglages TVA.
 *
 * - `GET /api/v1/vat-settings` et `GET /api/v1/vat-settings/status` (tous rôles).
 * - Mutations (Administrateur) : toutes acceptent `dryRun` (simulation : mêmes
 *   contrôles, rien d'écrit, `200 { warnings }`) et `reason` (motif, exigé par
 *   la mutation réelle d'une exception).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	DeletePayload,
	RegistrationPayload,
	VatRegistration,
	VatSettingsResponse,
	VatStatusResponse,
	VatYear,
	WithWarnings,
	YearPayload,
} from './vat-settings.types';

const BASE = '/api/v1/vat-settings';

function avecSimulation(url: string, dryRun: boolean): string {
	return dryRun ? `${url}?dryRun=true` : url;
}

/** Inscriptions, années et règles de la société. */
export function getVatSettings(): Promise<VatSettingsResponse> {
	return apiClient.get<VatSettingsResponse>(BASE);
}

/** Le statut TVA à une date (`AAAA-MM-JJ`) ; sans date, le jour de Zurich. */
export function getVatStatus(date?: string): Promise<VatStatusResponse> {
	const url = date ? `${BASE}/status?date=${encodeURIComponent(date)}` : `${BASE}/status`;
	return apiClient.get<VatStatusResponse>(url);
}

/** Crée une inscription (ou la simule). */
export function createRegistration(
	body: RegistrationPayload,
	dryRun = false,
): Promise<(VatRegistration & WithWarnings) | WithWarnings> {
	return apiClient.post(avecSimulation(`${BASE}/registrations`, dryRun), body);
}

/** Remplace une inscription (ou simule), avec sa `version`. */
export function updateRegistration(
	id: number,
	body: RegistrationPayload,
	dryRun = false,
): Promise<(VatRegistration & WithWarnings) | WithWarnings> {
	return apiClient.put(avecSimulation(`${BASE}/registrations/${id}`, dryRun), body);
}

/** Supprime une inscription (ou simule). */
export function deleteRegistration(
	id: number,
	body: DeletePayload,
	dryRun = false,
): Promise<WithWarnings> {
	return apiClient.delete<WithWarnings>(avecSimulation(`${BASE}/registrations/${id}`, dryRun), body);
}

/** Crée (sans `version`) ou remplace (avec) le réglage d'une année, ou simule. */
export function putYear(
	year: number,
	body: YearPayload,
	dryRun = false,
): Promise<(VatYear & WithWarnings) | WithWarnings> {
	return apiClient.put(avecSimulation(`${BASE}/years/${year}`, dryRun), body);
}

/** Supprime le réglage d'une année (ou simule). */
export function deleteYear(year: number, body: DeletePayload, dryRun = false): Promise<WithWarnings> {
	return apiClient.delete<WithWarnings>(avecSimulation(`${BASE}/years/${year}`, dryRun), body);
}
