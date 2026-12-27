/**
 * Client API typé des immeubles et de leurs objets (Story 80-4c) : routes de la 80-4a,
 * `docs/api-external.md` § *Immeubles et objets*. Aucune liste n'est paginée par le serveur.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type { BuildingBody, BuildingDetail, BuildingResponse, UnitBody, UnitResponse } from './buildings.types';

const BUILDINGS = '/api/v1/buildings';
const UNITS = '/api/v1/building-units';

/**
 * Les objets de la société, triés par immeuble puis par libellé ; `available` : les seuls objets actifs
 * d'un immeuble actif, ceux qu'un nouveau bail peut désigner, loués compris.
 */
export async function listUnits(available = false): Promise<UnitResponse[]> {
	return apiClient.get<UnitResponse[]>(`${UNITS}${available ? '?available=true' : ''}`);
}

/** Tous les immeubles de la société, archivés compris, triés par nom. */
export async function listBuildings(): Promise<BuildingResponse[]> {
	return apiClient.get<BuildingResponse[]>(`${BUILDINGS}?includeArchived=true`);
}

export async function getBuilding(id: number): Promise<BuildingDetail> {
	return apiClient.get<BuildingDetail>(`${BUILDINGS}/${id}`);
}

export async function createBuilding(body: BuildingBody): Promise<BuildingResponse> {
	return apiClient.post<BuildingResponse>(BUILDINGS, body);
}

export async function updateBuilding(
	id: number,
	body: BuildingBody & { version: number }
): Promise<BuildingResponse> {
	return apiClient.put<BuildingResponse>(`${BUILDINGS}/${id}`, body);
}

export async function archiveBuilding(id: number, version: number): Promise<BuildingResponse> {
	return apiClient.put<BuildingResponse>(`${BUILDINGS}/${id}/archive`, { version });
}

export async function reactivateBuilding(id: number, version: number): Promise<BuildingResponse> {
	return apiClient.put<BuildingResponse>(`${BUILDINGS}/${id}/reactivate`, { version });
}

export async function deleteBuilding(id: number, version: number): Promise<void> {
	return apiClient.delete<void>(`${BUILDINGS}/${id}`, { version });
}

export async function createUnit(buildingId: number, body: UnitBody): Promise<UnitResponse> {
	return apiClient.post<UnitResponse>(`${BUILDINGS}/${buildingId}/units`, body);
}

export async function updateUnit(id: number, body: UnitBody & { version: number }): Promise<UnitResponse> {
	return apiClient.put<UnitResponse>(`${UNITS}/${id}`, body);
}

export async function archiveUnit(id: number, version: number): Promise<UnitResponse> {
	return apiClient.put<UnitResponse>(`${UNITS}/${id}/archive`, { version });
}

export async function reactivateUnit(id: number, version: number): Promise<UnitResponse> {
	return apiClient.put<UnitResponse>(`${UNITS}/${id}/reactivate`, { version });
}

export async function deleteUnit(id: number, version: number): Promise<void> {
	return apiClient.delete<void>(`${UNITS}/${id}`, { version });
}
