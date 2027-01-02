/**
 * Fonctions pures des immeubles et de leurs objets (Story 80-4c) : la page d'un tableau, la lecture
 * d'une surface ou d'un volume, les contrôles et les corps des deux formulaires, la place de chaque
 * refus du serveur, et les textes partagés par les écrans.
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
// Couplage assumé (fiche 80-4c, AC-8) : la grammaire d'un nombre saisi est celle du prix d'un article,
// importée telle quelle ; `lireMesure` n'y ajoute que ses deux règles propres.
import { classifyPriceInput, normalizePriceInput } from '$lib/features/products/product-helpers';
import { lastPageOffset } from '$lib/features/leases/lease-helpers';
import type { BuildingBody, BuildingResponse, UnitBody, UnitResponse, UnitUsage } from './buildings.types';

/** Lignes par page (charte TA4). */
export const BUILDING_PAGE_SIZE = 50;

/**
 * La page d'une liste lue en entier : l'API ne pagine ni les immeubles ni les objets. Un `offset`
 * trop grand revient à la dernière page ; l'`offset` rendu est celui de la page montrée.
 */
export function pageDe<T>(items: readonly T[], offset: number): { items: T[]; offset: number } {
	const debut = Math.min(offset, lastPageOffset(items.length, BUILDING_PAGE_SIZE));
	return { items: items.slice(debut, debut + BUILDING_PAGE_SIZE), offset: debut };
}

// ---------------------------------------------------------------------------------------------
// Formulaires
// ---------------------------------------------------------------------------------------------

/**
 * Lit une surface ou un volume saisis : la grammaire des montants du dépôt (« 82,5 », « 1'250 » ;
 * « 1.250 », ambigu, est refusé), plus deux règles : au-dessus de zéro, deux décimales au plus.
 * Vide : `null`, la mesure est facultative.
 */
export function lireMesure(saisie: string): { ok: true; value: string | null } | { ok: false } {
	const classe = classifyPriceInput(saisie);
	if (classe === 'empty') return { ok: true, value: null };
	const valeur = classe === 'ok' ? normalizePriceInput(saisie) : null;
	if (valeur === null || /\.\d{3,}$/.test(valeur) || !new Big(valeur).gt(0)) return { ok: false };
	return { ok: true, value: valeur };
}

/** Nature d'un contrôle de l'écran ; `fieldErrorText` en donne le message. */
export type BuildingClientError = 'required' | 'number';

export interface BuildingFormValues {
	name: string;
	address: string;
}

export interface UnitFormValues {
	label: string;
	usage: UnitUsage;
	description: string;
	floorArea: string;
	volume: string;
}

/** Les valeurs du formulaire d'un immeuble ; `null` : un immeuble neuf. */
export function buildingFormValues(b: BuildingResponse | null): BuildingFormValues {
	return { name: b?.name ?? '', address: b?.address ?? '' };
}

/** Les valeurs du formulaire d'un objet ; `null` : un objet neuf, au premier usage de la liste. */
export function unitFormValues(u: UnitResponse | null): UnitFormValues {
	return {
		label: u?.label ?? '',
		usage: u?.usage ?? 'dwelling',
		description: u?.description ?? '',
		floorArea: u?.floorArea ?? '',
		volume: u?.volume ?? ''
	};
}

export function validateBuildingForm(v: BuildingFormValues): Record<string, BuildingClientError> {
	return v.name.trim() === '' ? { name: 'required' } : {};
}

export function validateUnitForm(v: UnitFormValues): Record<string, BuildingClientError> {
	const e: Record<string, BuildingClientError> = {};
	if (v.label.trim() === '') e.label = 'required';
	if (!lireMesure(v.floorArea).ok) e.floorArea = 'number';
	if (!lireMesure(v.volume).ok) e.volume = 'number';
	return e;
}

/** Les messages des contrôles de l'écran, par champ. */
export function clientErrorTexts(erreurs: Record<string, BuildingClientError>): Record<string, string> {
	return Object.fromEntries(
		Object.entries(erreurs).map(([champ, nature]) => [
			champ,
			nature === 'required'
				? i18nMsg('buildings-required', 'Ce champ est obligatoire.')
				: i18nMsg(
						'buildings-unit-number-error',
						'Saisissez un nombre supérieur à zéro, avec deux décimales au plus.'
					)
		])
	);
}

const texteOuNull = (s: string): string | null => (s.trim() === '' ? null : s.trim());

export function buildingBody(v: BuildingFormValues): BuildingBody {
	return { name: v.name.trim(), address: texteOuNull(v.address) };
}

/** Le corps d'un objet ; les mesures ont été contrôlées avant (`validateUnitForm`). */
export function unitBody(v: UnitFormValues): UnitBody {
	const mesure = (s: string): string | null => {
		const lue = lireMesure(s);
		return lue.ok ? lue.value : null;
	};
	return {
		label: v.label.trim(),
		usage: v.usage,
		description: texteOuNull(v.description),
		floorArea: mesure(v.floorArea),
		volume: mesure(v.volume)
	};
}

// ---------------------------------------------------------------------------------------------
// Refus du serveur → place à l'écran
// ---------------------------------------------------------------------------------------------

/**
 * Où montrer un refus. `field` : sous le champ ; `conflict` : *Recharger* au clic dans un formulaire,
 * relecture d'office ailleurs ; `reread` : l'état a changé, la fiche se relit et le message se montre ;
 * `dialog` : dans la fenêtre de suppression ; `notFound` : l'immeuble ou l'objet a disparu ;
 * `general` : le message, sans plus.
 */
export type BuildingRefusalPlace =
	| { kind: 'field'; key: string }
	| { kind: 'conflict' | 'reread' | 'dialog' | 'notFound' | 'general' };

/** Les champs que `BUILDING_FIELD_INVALID` et `BUILDING_UNIT_FIELD_INVALID` peuvent nommer. */
const CHAMPS_IMMEUBLE: readonly unknown[] = ['name', 'address'];
const CHAMPS_OBJET: readonly unknown[] = ['label', 'usage', 'description', 'floorArea', 'volume'];

function champNomme(connus: readonly unknown[], details?: Record<string, unknown>): BuildingRefusalPlace {
	const champ = details?.field;
	return connus.includes(champ) ? { kind: 'field', key: champ as string } : { kind: 'general' };
}

export function buildingRefusalPlace(code: string, details?: Record<string, unknown>): BuildingRefusalPlace {
	switch (code) {
		case 'BUILDING_NAME_TAKEN':
			return { kind: 'field', key: 'name' };
		case 'BUILDING_UNIT_LABEL_TAKEN':
			return { kind: 'field', key: 'label' };
		case 'BUILDING_FIELD_INVALID':
			return champNomme(CHAMPS_IMMEUBLE, details);
		case 'BUILDING_UNIT_FIELD_INVALID':
			return champNomme(CHAMPS_OBJET, details);
		case 'OPTIMISTIC_LOCK_CONFLICT':
			return { kind: 'conflict' };
		case 'BUILDING_ARCHIVED':
		case 'BUILDING_NOT_ARCHIVED':
		case 'BUILDING_UNIT_ARCHIVED':
		case 'BUILDING_UNIT_NOT_ARCHIVED':
			return { kind: 'reread' };
		case 'BUILDING_IN_USE':
		case 'BUILDING_UNIT_IN_USE':
			return { kind: 'dialog' };
		case 'NOT_FOUND':
			return { kind: 'notFound' };
		default:
			return { kind: 'general' };
	}
}

// ---------------------------------------------------------------------------------------------
// Textes partagés
// ---------------------------------------------------------------------------------------------

/** Le mot d'un usage ; une valeur inconnue s'affiche telle quelle. */
export function unitUsageLabel(usage: string): string {
	switch (usage) {
		case 'dwelling':
			return i18nMsg('buildings-usage-dwelling', 'Logement');
		case 'commercial':
			return i18nMsg('buildings-usage-commercial', 'Local commercial');
		case 'annex':
			return i18nMsg('buildings-usage-annex', 'Annexe (garage, cave, place de parc)');
		case 'other':
			return i18nMsg('buildings-usage-other', 'Autre');
		default:
			return usage;
	}
}

/** Une réponse perdue ne se dit pas en échec : le serveur a pu aller au bout. */
export function unknownOutcomeText(): string {
	return i18nMsg(
		'buildings-unknown-outcome',
		'La réponse du serveur n’est pas parvenue : le geste a peut-être été fait. Vérifiez avant de recommencer.'
	);
}
