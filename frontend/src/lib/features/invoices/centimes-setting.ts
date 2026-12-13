/**
 * Story 101-9a (#2050, T6) — la lecture d'un **montant de réglage borné, au centime**, de
 * *Administration → Facturation* : le plafond de l'écart d'un règlement (0 à 100.00, Story 43-7)
 * et le seuil du compte d'arrondi (0 à 1.00, Story 101-9a). Un seul lecteur, la borne en
 * paramètre (règle DRY) ; `group-settlement-max.ts` l'emploie pour le plafond.
 *
 * Même grammaire que le journal (`readJournalAmount`) : « 1.250 » est ambigu, « 1'250 » et
 * « 1,25 » sont lus. Pas d'import de l'i18n ici : l'écran choisit les textes.
 */

import Big from 'big.js';
import { readJournalAmount } from '$lib/features/journal-entries/balance';

/** La borne haute du seuil du compte d'arrondi (la `CHECK` de la colonne). */
export const ROUNDING_THRESHOLD_CEILING = 1;

export type CentimesSettingReading =
	| { ok: true; payload: string }
	| { ok: false; problem: 'empty' | 'ambiguous' | 'unreadable' | 'scale' | 'range' };

/**
 * Lit la saisie rognée d'un réglage de 0 à `ceiling`, au centime ; `payload` est la chaîne
 * décimale à envoyer au serveur.
 */
export function readCentimesSetting(raw: string, ceiling: number): CentimesSettingReading {
	const trimmed = raw.trim();
	// Un montant négatif lisible est hors de l'intervalle (message de la borne), non « illisible ».
	if (trimmed.startsWith('-') && readJournalAmount(trimmed.slice(1).trim()).kind === 'clear') {
		return { ok: false, problem: 'range' };
	}
	const r = readJournalAmount(trimmed);
	if (r.kind !== 'clear') return { ok: false, problem: r.kind };
	// Les décimales se comptent sur la forme canonique : « 5.0000 » est un 5 au centime.
	const canonical = r.value.toFixed();
	const dot = canonical.indexOf('.');
	if (dot >= 0 && canonical.length - dot - 1 > 2) return { ok: false, problem: 'scale' };
	if (r.value.gt(ceiling)) return { ok: false, problem: 'range' };
	return { ok: true, payload: r.payload };
}

/**
 * La saisie `raw` change-t-elle la valeur que le serveur a rendue (`stored`) ? Les **valeurs**
 * se comparent (« 0,05 » contre « 0.05 » n'est pas un changement). Une saisie illisible, ou une
 * valeur rendue absente, compte pour un changement (l'écran refuse la saisie avant tout envoi).
 */
export function settingChanged(raw: string, stored: string | undefined, ceiling: number): boolean {
	const now = readCentimesSetting(raw, ceiling);
	if (!now.ok) return true;
	if (stored === undefined) return true;
	const before = readCentimesSetting(stored, ceiling);
	if (!before.ok) return true;
	return !new Big(now.payload).eq(new Big(before.payload));
}
