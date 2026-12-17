/**
 * La lecture d'une date saisie à la forme suisse (Story 98-6, #1978) : le pendant de `formatSwissDate`
 * (`swiss-date.ts`, qui n'importe rien et n'écrit que). Fonction pure, sans horloge : l'année se tape
 * toujours en entier, sur quatre chiffres (décision de Guy du 2026-12-11).
 *
 * Règles (toutes écrites au manuel) : vide ; `J`, `M`, `A` séparés par un MÊME séparateur (point,
 * barre, tiret) ; jour et mois sur un ou deux chiffres ; année sur quatre chiffres, de 1000 à 9999
 * (plage du serveur, `estDateStockable`) ; la forme ISO `AAAA-MM-JJ` est acceptée telle quelle ;
 * une date qui n'existe pas au calendrier est refusée. Rien d'autre n'est deviné.
 */
import { estDateStockable } from './date-filtre';

/** Le repli du message « format de date », unique pour tous les sites (clé `common-err-date-format`). */
export const REPLI_ERR_DATE_FORMAT = 'Saisissez une date au format 04.12.2026.';

/** Le résultat de la lecture d'un texte de date. */
export type LectureDate = { sorte: 'vide' } | { sorte: 'ok'; iso: string } | { sorte: 'invalide' };

/** `J`, `M`, `A` : un même séparateur (référence arrière `\2`), chiffres ASCII seulement. */
const FORME_SUISSE = /^([0-9]{1,2})([./-])([0-9]{1,2})\2([0-9]{4})$/;
/** La forme ISO stricte, collée depuis un export. */
const FORME_ISO = /^([0-9]{4})-([0-9]{2})-([0-9]{2})$/;

const sur2 = (n: number): string => String(n).padStart(2, '0');

/** Lit un texte saisi : `vide`, `ok` (avec la date `AAAA-MM-JJ`) ou `invalide`. */
export function lireDateSuisse(texte: string): LectureDate {
	const t = texte.trim();
	if (t === '') return { sorte: 'vide' };
	let iso: string | null = null;
	const iso8601 = FORME_ISO.exec(t);
	if (iso8601) {
		iso = t;
	} else {
		const m = FORME_SUISSE.exec(t);
		if (m) iso = `${m[4]}-${sur2(Number(m[3]))}-${sur2(Number(m[1]))}`;
	}
	// Le contrôle du calendrier et de la plage d'année est celui du serveur, non réécrit.
	return iso !== null && estDateStockable(iso) ? { sorte: 'ok', iso } : { sorte: 'invalide' };
}
