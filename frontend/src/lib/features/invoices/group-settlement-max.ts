/**
 * Story 43-7 (#823) — la lecture du champ « Écart admis » de *Administration → Facturation* :
 * un montant de 0 à 100.00, au centime. Depuis la Story 101-9a (#2050), la lecture passe par
 * le lecteur partagé des montants de réglage (`centimes-setting.ts`), borne 100.
 */

import {
	readCentimesSetting,
	settingChanged,
	type CentimesSettingReading,
} from './centimes-setting';

/** Le plafond le plus haut que le serveur admet (la `CHECK` de la colonne). */
export const GROUP_MAX_CEILING = 100;

export type GroupMaxReading = CentimesSettingReading;

/** Lit la saisie rognée du champ ; `payload` est la chaîne décimale à envoyer au serveur. */
export function readGroupMax(raw: string): GroupMaxReading {
	return readCentimesSetting(raw, GROUP_MAX_CEILING);
}

/**
 * Revue P2 (B2-1) — la saisie `raw` change-t-elle le plafond que le serveur a rendu
 * (`stored`) ? Les **valeurs** se comparent : « 5,01 » contre « 5.01 », « 5,00 » contre
 * « 5.00 » ne sont pas des changements. Une saisie illisible compte pour un changement (l'écran
 * la refuse avant tout envoi).
 */
export function groupMaxChanged(raw: string, stored: string | undefined): boolean {
	return settingChanged(raw, stored, GROUP_MAX_CEILING);
}
