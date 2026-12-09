/**
 * Client API des codes TVA (Story tva1-1b, #394) — routes de tva1-1a.
 *
 * - `GET /api/v1/vat-codes?includeInactive=true` : tous les codes, une seule lecture ;
 *   l'écran filtre les inactifs côté client.
 * - `POST`, `PUT /{id}` (corps plein et `version`), `DELETE /{id}` (corps `{ version }`),
 *   `POST /swiss-set` (sans corps) : Administrateur.
 *
 * ⚠️ **Le `PUT` remplace tout** : un enregistrement sans dialogue (désactivation,
 * réactivation) renvoie les valeurs reçues telles quelles (`payloadOf`) — `label` brut
 * (clé du jeu, jamais son texte traduit), `deductiblePct` en chaîne, méthodes et
 * équivalences. Un champ oublié effacerait ou réinitialiserait la valeur.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	SwissSetReport,
	UpdateVatCodePayload,
	VatCodePayload,
	VatCodeProposal,
	VatCodeResponse,
} from './vat-codes.types';

const BASE = '/api/v1/vat-codes';

/**
 * Tous les codes de la société, actifs et inactifs. Avec `date` (`AAAA-MM-JJ`, Story 81-1c,
 * AC-12), chaque code porte `atDate` : taux et chiffre du formulaire à cette date.
 */
export async function listVatCodes(date?: string): Promise<VatCodeResponse[]> {
	const suffixe = date ? `&date=${encodeURIComponent(date)}` : '';
	return apiClient.get<VatCodeResponse[]>(`${BASE}?includeInactive=true${suffixe}`);
}

/**
 * Story 81-5a (AC-3) — le code proposé pour le compte `accountId` à la date `date`
 * (`AAAA-MM-JJ`), route de 81-4b ouverte à tous les rôles. Lecture seule.
 */
export async function proposeVatCode(accountId: number, date: string): Promise<VatCodeProposal> {
	return apiClient.get<VatCodeProposal>(
		`${BASE}/proposal?accountId=${encodeURIComponent(String(accountId))}&date=${encodeURIComponent(date)}`,
	);
}

/** Crée un code (Administrateur). */
export async function createVatCode(payload: VatCodePayload): Promise<VatCodeResponse> {
	return apiClient.post<VatCodeResponse>(BASE, payload);
}

/** Remplace un code, verrou optimiste (Administrateur). */
export async function updateVatCode(
	id: number,
	payload: UpdateVatCodePayload,
): Promise<VatCodeResponse> {
	return apiClient.put<VatCodeResponse>(`${BASE}/${id}`, payload);
}

/** Supprime un code sans emploi, verrou optimiste (Administrateur). `204`. */
export async function deleteVatCode(id: number, version: number): Promise<void> {
	await apiClient.delete<void>(`${BASE}/${id}`, { version });
}

/** Installe le jeu suisse : n'ajoute que ce qui manque, ne modifie rien. */
export async function installSwissSet(): Promise<SwissSetReport> {
	return apiClient.post<SwissSetReport>(`${BASE}/swiss-set`);
}

/** Le corps d'un code reçu, valeurs telles quelles (sans `id`, `version`, `inUse`). */
export function payloadOf(c: VatCodeResponse): VatCodePayload {
	return {
		code: c.code,
		label: c.label,
		kind: c.kind,
		formBox: c.formBox,
		rateCategory: c.rateCategory,
		methods: [...c.methods],
		deductiblePct: c.deductiblePct,
		active: c.active,
		equivalences: c.equivalences.map((e) => ({ ...e })),
	};
}

