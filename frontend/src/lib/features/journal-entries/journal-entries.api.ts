/**
 * Client API pour les écritures comptables.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type {
	ConversionResponse,
	CreateConversionRequest,
	CreateJournalEntryBody,
	JournalEntryDetailResponse,
	JournalEntryListQuery,
	JournalEntryResponse,
	LineAttributesRequest,
	ListResponse,
	UpdateJournalEntryRequest,
	VatAssistantRequest,
	VatAssistantResponse
} from './journal-entries.types';
import { serializeQuery } from './query-helpers';

/**
 * Récupère les écritures selon les filtres/tri/pagination fournis.
 *
 * **Story 3.4** : le type de retour est une envelope `ListResponse<T>`
 * `{ items, total, offset, limit }`. Les appelants qui consommaient
 * un tableau direct doivent faire `result.items`.
 */
export async function fetchJournalEntries(
	query: JournalEntryListQuery = {}
): Promise<ListResponse<JournalEntryResponse>> {
	const params = serializeQuery(query);
	const qs = params.toString();
	const url = qs ? `/api/v1/journal-entries?${qs}` : '/api/v1/journal-entries';
	return apiClient.get<ListResponse<JournalEntryResponse>>(url);
}

/**
 * Récupère le détail d'une écriture (lignes incluses) par son id.
 * `404` si l'écriture n'existe pas ou appartient à une autre company.
 */
export async function getJournalEntry(id: number): Promise<JournalEntryDetailResponse> {
	return apiClient.get<JournalEntryDetailResponse>(`/api/v1/journal-entries/${id}`);
}

/**
 * Contre-passe une écriture (Story 24-4a, #380).
 *
 * ⛔ Crée l'écriture inverse et rend celle-ci ; de l'origine, ne touche qu'à la
 * marque de lettrage (ses lignes lettrables encore ouvertes sont lettrées avec
 * leur miroir, groupe `reversal` — Story 15-1a-ii). L'origine demeure dans ses
 * montants, comptes, date et libellé — c'est la correction qui doit se voir,
 * pas remplacer ce qu'elle corrige.
 */
export async function reverseJournalEntry(
	id: number,
	acknowledgeSettledTransition = false
): Promise<JournalEntryResponse> {
	return apiClient.post<JournalEntryResponse>(
		`/api/v1/journal-entries/${id}/reverse`,
		acknowledgeSettledTransition ? { acknowledgeSettledTransition: true } : {}
	);
}

/**
 * Contre-passe une écriture **au premier jour de l'exercice qui suit le sien**,
 * dans cet exercice (Story 29-1b, #232) — les transitoires de fin d'exercice.
 *
 * Même contre-passation que {@link reverseJournalEntry}, à la date près. Le
 * serveur reste l'autorité : `409 NEXT_FISCAL_YEAR_MISSING` (aucun exercice ne
 * suit), `409 NEXT_FISCAL_YEAR_CLOSED` (il est clôturé), et les refus de la
 * contre-passation, dont `PERIOD_LOCKED`.
 */
export async function reverseJournalEntryAtNextFiscalYearStart(
	id: number
): Promise<JournalEntryResponse> {
	return apiClient.post<JournalEntryResponse>(
		`/api/v1/journal-entries/${id}/reverse-at-next-fiscal-year-start`,
		{}
	);
}

/**
 * Story 82-1b (AC-3) — l'Assistant TVA : les lignes codées d'un achat ou d'une vente, calculées
 * par le serveur selon le réglage TVA de la date (route de 82-1a). **N'écrit rien.** Refus
 * `400` (`VAT_ASSISTANT_*`, `VAT_CODE_*`, refus de 81-4b) : message sans rang de ligne.
 */
export async function postVatAssistant(req: VatAssistantRequest): Promise<VatAssistantResponse> {
	return apiClient.post<VatAssistantResponse>('/api/v1/journal-entries/vat-assistant', req);
}

export async function createJournalEntry(
	req: CreateJournalEntryBody
): Promise<JournalEntryResponse> {
	return apiClient.post<JournalEntryResponse>('/api/v1/journal-entries', req);
}

/**
 * Story 37-3b (AC-2 bis) — passe une conversion entre devises : deux écritures
 * par le compte de conversion, dans une transaction (tout ou rien). Un refus
 * d'une écriture porte `details.entry` (1 ou 2).
 */
export async function createConversion(req: CreateConversionRequest): Promise<ConversionResponse> {
	return apiClient.post<ConversionResponse>('/api/v1/journal-entries/conversions', req);
}

/**
 * Modifie une écriture (Story 15-8a, #532) — tant que son exercice est ouvert ;
 * les refus sont nommés par le serveur.
 */
export async function updateJournalEntry(
	id: number,
	req: UpdateJournalEntryRequest
): Promise<JournalEntryResponse> {
	return apiClient.put<JournalEntryResponse>(`/api/v1/journal-entries/${id}`, req);
}

/**
 * Story 82-2b (AC-1) — le geste « attributs de ligne » (82-2a) : corrige les codes TVA, la
 * base déclarée, les projets et le libellé d'une écriture **sans réécrire ses lignes**. Le
 * corps ne porte que ce qui change (`lines` : les lignes changées seules) et la `version`
 * lue ; les refus sont nommés par le serveur (`409 LINE_ATTRIBUTES_CLOSED_PERIOD`, `403
 * LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`, refus de TVA d'une ligne, `409
 * OPTIMISTIC_LOCK_CONFLICT`…).
 */
export async function patchLineAttributes(
	id: number,
	body: LineAttributesRequest
): Promise<JournalEntryResponse> {
	return apiClient.patch<JournalEntryResponse>(`/api/v1/journal-entries/${id}/line-attributes`, body);
}

/**
 * Supprime une écriture (Story 15-8b, #532) — dans le cadre de la
 * modification : exercice ouvert, aucun exercice postérieur clos, aucune pièce,
 * hors période verrouillée, aucune ligne lettrée (Story 15-1a-ii). Les refus sont nommés par le serveur ; le numéro
 * n'est jamais réattribué. Appelée par la fiche (`journal-entries/[id]`).
 */
export async function deleteJournalEntry(id: number): Promise<void> {
	return apiClient.delete(`/api/v1/journal-entries/${id}`);
}
