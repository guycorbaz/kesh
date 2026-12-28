/**
 * Story 83-2b (AC-2) — l'état de l'écran *Décompte TVA* dans l'adresse : deux fonctions pures,
 * la lecture (`parseVatFormUrl`) et l'écriture (`buildVatFormSearch`), patron de
 * `lib/features/reports/reports-url.ts` (Epic 55). Aucun état, aucun `goto` : l'écran appelle ces
 * fonctions.
 *
 * **Ordre canonique** : `year`, `period`, `box`, `rate` ou `activity` (86-5b, exclusifs), puis `returnId` (84-4b). Chaque paramètre est jugé seul ; une
 * valeur invalide est traitée comme absente, et un paramètre dont le précédent manque est ignoré
 * (`rate` sans `box`, `box` sans `period`, `period` sans `year`). `rate` se garde **en chaîne**
 * (`8.10` ne devient pas `8.1`, sans quoi l'aller-retour casserait) et se compare **par valeur**
 * ({@link rateEquals}). `build(parse(u)) === u` pour toute adresse canonique.
 */

import { parsePositiveSafeInt } from '$lib/shared/navigation/positive-int';

/** L'état de l'écran porté par l'adresse. */
export interface VatFormUrlState {
	/** L'année de TVA (1000 à 9999). */
	year: number | null;
	/** Le numéro de la période dans l'année. */
	period: number | null;
	/** Le chiffre dont le détail est ouvert (100 à 999). */
	box: number | null;
	/** Le taux de la ligne 3xx/38x dont le détail est ouvert, tel qu'écrit. */
	rate: string | null;
	/**
	 * Story 84-4b (AC-14, C-4b-11) — l'identifiant du décompte déposé lu (`returnId`, jamais
	 * `version`, qui est le verrou optimiste). Indépendant de `year` : `/vat?returnId=<id>` seul est
	 * l'adresse du lien de la fiche d'écriture. Absent quand l'adresse n'en porte pas de valide.
	 */
	returnId?: number | null;
	/**
	 * Story 86-5b (AC-7, C-5b-4) — l'activité dont le détail est ouvert (ligne par activité d'une
	 * méthode simple) : lue seulement avec `box` et sans `rate` (les deux sont exclusifs : avec
	 * `rate`, `activity` est ignoré), écrite après `box`, à la place de `rate`.
	 */
	activity?: number | null;
}

const RATE = /^\d+(?:\.\d+)?$/;

/** Un entier positif sûr dans `[min, max]`, ou `null`. */
function entierDans(raw: string | null, min: number, max: number): number | null {
	const n = parsePositiveSafeInt(raw);
	return n !== null && n >= min && n <= max ? n : null;
}

/** Un taux décimal strictement positif (`8.10`, `8.1`, `100`), gardé tel qu'écrit, ou `null`. */
function taux(raw: string | null): string | null {
	if (raw === null || !RATE.test(raw)) return null;
	return /[1-9]/.test(raw) ? raw : null;
}

/** Lit l'adresse de l'écran ; chaque paramètre jugé seul, puis les dépendances appliquées. */
export function parseVatFormUrl(search: URLSearchParams): VatFormUrlState {
	const year = entierDans(search.get('year'), 1000, 9999);
	const period = year === null ? null : parsePositiveSafeInt(search.get('period'));
	const box = period === null ? null : entierDans(search.get('box'), 100, 999);
	const rate = box === null ? null : taux(search.get('rate'));
	// Story 86-5b (AC-7, C-5b-4) : `activity` exclusif de `rate`, lu seulement avec `box`.
	const activity = box === null || rate !== null ? null : parsePositiveSafeInt(search.get('activity'));
	const returnId = parsePositiveSafeInt(search.get('returnId'));
	const etat: VatFormUrlState = { year, period, box, rate };
	if (activity !== null) etat.activity = activity;
	if (returnId !== null) etat.returnId = returnId;
	return etat;
}

/**
 * Écrit la recherche canonique (sans `?`) ; un paramètre sans son précédent n'est pas écrit.
 * `returnId` (84-4b) se place en dernier et ne dépend d'aucun autre.
 */
export function buildVatFormSearch(state: VatFormUrlState): string {
	const sp = new URLSearchParams();
	if (state.year !== null) {
		sp.set('year', String(state.year));
		if (state.period !== null) {
			sp.set('period', String(state.period));
			if (state.box !== null) {
				sp.set('box', String(state.box));
				if (state.rate !== null) sp.set('rate', state.rate);
				else if (state.activity != null) sp.set('activity', String(state.activity));
			}
		}
	}
	if (state.returnId != null) sp.set('returnId', String(state.returnId));
	return sp.toString();
}

/** La forme normale d'un taux décimal : zéros de tête et de queue retirés (`08.10` → `8.1`). */
function normaliser(rate: string): string {
	const [entier, fraction = ''] = rate.trim().split('.');
	const e = entier.replace(/^0+(?=\d)/, '');
	const f = fraction.replace(/0+$/, '');
	return f === '' ? e : `${e}.${f}`;
}

/** Vrai si deux taux désignent la même valeur (`8.1` et `8.10`) ; deux absents sont égaux. */
export function rateEquals(a: string | null, b: string | null): boolean {
	if (a === null || b === null) return a === b;
	return normaliser(a) === normaliser(b);
}
