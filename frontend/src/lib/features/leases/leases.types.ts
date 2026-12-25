/**
 * Types TS miroir des DTOs de la fiche de bail (Story 80-1b).
 *
 * Noms JSON figés par la 80-1a (`docs/api-external.md` § *Fiches de bail*, serde
 * `rename_all = "camelCase"`). Les montants voyagent en **chaînes** décimales ; le code TVA est un identifiant (Story 80-1c).
 */

// `ListResponse<T>` (`items`, `total`, `limit`, `offset`) vient du domaine des contacts, que
// l'écran emploie déjà (`getContact`) : l'interface existe en sept copies, on n'en ajoute pas.
import type { ListResponse } from '$lib/features/contacts/contacts.types';

export type { ListResponse };

/** Les quatre états d'une fiche, tels que l'API les rend (`archived` prime). */
export type LeaseState = 'upcoming' | 'current' | 'ended' | 'archived';

/** Les quatre états, dans l'ordre de la vie d'un bail. */
export const LEASE_STATES: readonly LeaseState[] = ['upcoming', 'current', 'ended', 'archived'];

/**
 * L'avertissement du code TVA d'un bail (Story 80-1c), jugé par le serveur à la date du prochain
 * loyer ; `null` quand rien n'est à revoir (et toujours pour un bail archivé ou terminé).
 */
export type LeaseVatCodeIssue =
	| 'inactive'
	| 'not_registered'
	| 'year_not_set'
	| 'not_valid_for_method'
	| 'code_required';

/** Le locataire tel que la fiche le désigne (`contact`, au lieu de `contactId`). */
export interface LeaseContactRef {
	id: number;
	name: string;
}

/** Une ligne de l'historique du loyer. */
export interface LeaseRent {
	/** Date ISO `AAAA-MM-JJ`. */
	validFrom: string;
	/** Chaîne décimale (« 1500.00 »). */
	rentAmount: string;
}

/** Un élément de `GET /leases`. */
export interface LeaseListItem {
	id: number;
	contact: LeaseContactRef;
	objectLabel: string;
	startDate: string;
	endDate: string | null;
	state: LeaseState;
	/** Le loyer en vigueur, hors taxe ; `null` avant l'entrée seulement. */
	currentRent: string | null;
	rentAccountId: number;
	/** Le code TVA de la fiche ; `null` sans code. */
	vatCodeId: number | null;
	vatCodeIssue: LeaseVatCodeIssue | null;
	createdAt: string;
	active: boolean;
	version: number;
}

/** `GET /leases/{id}` : la fiche entière. */
export interface LeaseResponse {
	id: number;
	contact: LeaseContactRef;
	objectLabel: string;
	objectAddress: string | null;
	startDate: string;
	fixedTerm: boolean;
	endDate: string | null;
	dueTerms: string | null;
	noticeMonths: number | null;
	terminationTerms: string | null;
	referenceRate: string | null;
	cpiAtSignature: string | null;
	lastAdjustmentDate: string | null;
	depositHeld: boolean;
	depositAmount: string | null;
	depositBank: string | null;
	depositDate: string | null;
	remark: string | null;
	rentAccountId: number;
	/** Le code TVA de la fiche ; `null` sans code. */
	vatCodeId: number | null;
	vatCodeIssue: LeaseVatCodeIssue | null;
	rents: LeaseRent[];
	state: LeaseState;
	currentRent: string | null;
	active: boolean;
	version: number;
	createdAt: string;
	updatedAt: string;
}

/** Corps de `POST /leases` et de `PUT /leases/{id}` (le `PUT` remplace la fiche entière). */
export interface LeaseRequestBody {
	contactId: number;
	objectLabel: string;
	objectAddress: string | null;
	startDate: string;
	fixedTerm: boolean;
	endDate: string | null;
	dueTerms: string | null;
	noticeMonths: number | null;
	terminationTerms: string | null;
	referenceRate: string | null;
	cpiAtSignature: string | null;
	lastAdjustmentDate: string | null;
	depositHeld: boolean;
	depositAmount: string | null;
	depositBank: string | null;
	depositDate: string | null;
	remark: string | null;
	rentAccountId: number;
	/** Toujours envoyé : absent ou `null` au `PUT`, le code s'efface (remplacement complet). */
	vatCodeId: number | null;
	rents: LeaseRent[];
	/** Obligatoire au `PUT`, absent au `POST`. */
	version?: number;
}

export interface ListLeasesQuery {
	includeArchived?: boolean;
	search?: string;
	limit?: number;
	offset?: number;
}
