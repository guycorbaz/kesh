/**
 * Story 86-2 — types des activités TVA et de leurs taux nets (routes de 86-1b,
 * `crates/kesh-api/src/routes/vat_activities.rs`, « Formes JSON »).
 *
 * Une activité porte le numéro de l'AFC (`activityID` d'eCH-0217 : cinq chiffres, ou `T`
 * suivi de quatre chiffres pour un code technique) ; ses taux nets sont **annuels**, lus par
 * activité. Les taux sont des chaînes décimales au point (`"7.80"`), en pour-cent.
 */

import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

/** Méthode d'un taux net : TDFN ou taux forfaitaire (jamais `effective`). */
export type NetRateMethod = 'net_tax_rate' | 'flat_rate';

/** Une activité, telle que le serveur la rend (`ActivityResponse`). */
export type VatActivity = {
	id: number;
	activityNumber: string;
	label: string;
	active: boolean;
	/** `true` si un code TVA porte l'activité : elle ne se supprime pas, son numéro ne change pas. */
	inUse: boolean;
	version: number;
	createdAt: string;
	updatedAt: string;
};

/** Un avertissement (jamais bloquant), `params` propres au code. */
export type NetRateWarning = {
	code: string;
	params: Record<string, unknown>;
};

/** Un taux net d'une année (`NetRateResponse`). */
export type VatNetRate = {
	id: number;
	activityId: number;
	year: number;
	method: NetRateMethod;
	/** Chaîne décimale en pour-cent, au point (`"7.80"`). */
	rate: string;
	ownRate: boolean;
	/** `AAAA-MM-JJ` ou `null`. */
	grantedOn: string | null;
	afcReference: string | null;
	version: number;
	createdAt: string;
	updatedAt: string;
};

/** Un taux net lu par `GET …/net-rates`, avec ses avertissements. */
export type VatNetRateWithWarnings = VatNetRate & { warnings: NetRateWarning[] };

/** Réponse de `PUT …/net-rates/{year}`. */
export type PutNetRateResponse = { netRate: VatNetRate; warnings: NetRateWarning[] };

/** Corps de `POST /vat-activities`. */
export type CreateActivityPayload = { activityNumber: string; label: string; active?: boolean };

/** Corps de `PUT /vat-activities/{id}` : corps plein et `version`. */
export type UpdateActivityPayload = { activityNumber: string; label: string; active: boolean; version: number };

/** Corps de `PUT …/net-rates/{year}` ; `version` au remplacement seulement. */
export type PutNetRatePayload = {
	method: NetRateMethod;
	rate: string;
	ownRate: boolean;
	grantedOn: string | null;
	afcReference: string | null;
	version?: number;
};

/** Une équivalence d'un code proposé : pour `method`, le code `equivalentCodeId`. */
export type ProposedEquivalence = { method: string; equivalentCodeId: number };

/** Une équivalence posée sur un code existant (`codeId` reçoit `method → code proposé`). */
export type ProposedReverseEquivalence = { codeId: number; method: string };

/** Un code d'activité proposé (86-1b, AC-6). */
export type ProposedCode = {
	code: string;
	label: string;
	kind: string;
	rateCategory: string;
	methods: string[];
	activityId: number;
	/** Case cochée d'office (le serveur décide : `normal` cochée, les autres non). */
	selected: boolean;
	/** Le code court est déjà pris : la case reste décochée tant qu'il n'est pas changé. */
	codeTaken: boolean;
	equivalences: ProposedEquivalence[];
	reverseEquivalences: ProposedReverseEquivalence[];
	/** Plusieurs codes de vente possibles : aucune équivalence proposée. */
	equivalenceCandidates: number[];
	/** Équivalences déjà posées (une autre activité) : inchangées. */
	existingEquivalences: ProposedReverseEquivalence[];
};

/** La proposition des codes d'une activité (vide pour une activité inactive). */
export type CodeProposal = { codes: ProposedCode[] };

/** Réponse `201` de `POST /vat-activities`. */
export type CreateActivityResponse = { activity: VatActivity; codeProposal: CodeProposal };

/** Une entrée de la confirmation des codes. */
export type ConfirmedCode = {
	code: string;
	label: string;
	rateCategory: string;
	equivalences: ProposedEquivalence[];
	reverseEquivalences: ProposedReverseEquivalence[];
};

/** Corps de `POST …/{id}/codes` (1 à 3 codes). */
export type ConfirmCodesPayload = { codes: ConfirmedCode[] };

/** Réponse `201` de `POST …/{id}/codes` : codes créés et codes de vente mis à jour. */
export type ConfirmCodesResponse = { codes: VatCodeResponse[]; updatedCodes: VatCodeResponse[] };

// --- Story 86-3 (AC-11, AC-12) : les parts des activités ---------------------

/** Une année du tableau des parts (`years[]`). Montants en chaînes au point. */
export type VatShareYear = {
	year: number;
	method: 'effective' | 'net_tax_rate' | 'flat_rate' | null;
	provisional: boolean;
	/** L'année compte dans la chaîne des trois années (close, TDFN, total positif). */
	counted: boolean;
	activitiesTurnover: string;
	exemptTurnover: string;
	unallocatedExemptTurnover: string;
	notificationProcedureTurnover: string;
	total: string;
};

/** Le chiffre et la part d'une activité pour une année ; `sharePct` nul si le total n'est pas positif. */
export type VatActivityShare = { year: number; turnover: string; sharePct: string | null };

/** Une activité du tableau des parts. */
export type VatActivityShares = {
	activityId: number;
	activityNumber: string;
	label: string;
	active: boolean;
	netRate: { rate: string; method: NetRateMethod; ownRate: boolean } | null;
	/** Une entrée par élément de `years`, même ordre. */
	shares: VatActivityShare[];
};

/**
 * Un avertissement annuel (TDFN seulement) : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` porte
 * `rateRequiredFrom`, `VAT_NET_RATE_LAPSED` porte `lapsedFrom`.
 */
export type VatShareWarning = {
	code: string;
	activityId: number;
	firstYear: number;
	lastYear: number;
	rateRequiredFrom?: number;
	lapsedFrom?: number;
};

/** Réponse de `GET /api/v1/vat-activities/shares?year=`. */
export type VatActivitySharesResponse = {
	year: number;
	method: 'effective' | 'net_tax_rate' | 'flat_rate' | null;
	provisional: boolean;
	/** Seuil en pour-cent, chaîne au point (`"10.00"`). */
	thresholdPct: string;
	periodsBeforeLapse: number;
	years: VatShareYear[];
	activities: VatActivityShares[];
	warnings: VatShareWarning[];
};
