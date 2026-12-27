/**
 * Types TS miroir des DTOs des immeubles et de leurs objets (Story 80-4c) : routes de la 80-4a,
 * `docs/api-external.md` § *Immeubles et objets*. Surface et volume voyagent en **chaînes** décimales.
 */

/** Les quatre usages d'un objet, dans l'ordre de la liste de choix ; l'usage ne change aucun calcul. */
export const UNIT_USAGES = ['dwelling', 'commercial', 'annex', 'other'] as const;
export type UnitUsage = (typeof UNIT_USAGES)[number];

/** Un immeuble. */
export interface BuildingResponse {
	id: number;
	name: string;
	address: string | null;
	active: boolean;
	/** Tous ses objets, archivés compris. */
	unitCount: number;
	version: number;
	createdAt: string;
	updatedAt: string;
}

/** Un objet, avec son immeuble. */
export interface UnitResponse {
	id: number;
	building: { id: number; name: string; active: boolean };
	label: string;
	usage: UnitUsage;
	/** Ce que l'objet comprend (places de parc, cave, galetas). */
	description: string | null;
	/** Surface en m², chaîne décimale. */
	floorArea: string | null;
	/** Volume en m³, chaîne décimale. */
	volume: string | null;
	active: boolean;
	version: number;
	createdAt: string;
	updatedAt: string;
}

/** `GET /buildings/{id}` : l'immeuble et tous ses objets, archivés compris, triés par libellé. */
export interface BuildingDetail extends BuildingResponse {
	units: UnitResponse[];
}

/** Corps de `POST /buildings` ; le `PUT` y ajoute la version. */
export interface BuildingBody {
	name: string;
	address: string | null;
}

/** Corps de `POST /buildings/{id}/units` ; le `PUT` y ajoute la version. */
export interface UnitBody {
	label: string;
	usage: UnitUsage;
	description: string | null;
	floorArea: string | null;
	volume: string | null;
}
