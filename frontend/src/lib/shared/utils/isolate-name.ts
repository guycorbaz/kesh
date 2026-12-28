/**
 * Story 41-5 (#235) — un nom venu d'ailleurs (un fichier, d'abord) mis dans une phrase ou sur une ligne.
 *
 * Un nom qui porte une marque de direction (`U+202E`, par exemple), ou des lettres écrites de droite à gauche,
 * change l'ordre d'affichage de ce qui le suit : « facture<U+202E>fdp.exe » se lit « factureexe.pdf » et entraîne le
 * reste de la ligne. L'isoler borne cet effet au nom. `i18nMsg` retire les isolats que Fluent pose autour des
 * variables ; ceux d'ici sont dans la valeur, il les garde.
 */

const FSI = '\u2068';
const PDI = '\u2069';
/** Hébreu, arabe et formes voisines ; marques et contrôles de direction. */
const DIRECTION = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc\u200e\u200f\u202a-\u202e\u2066-\u2069]/;
/** Les isolats du nom lui-même : gardés, ils fermeraient le nôtre avant la fin du nom. */
const ISOLATS = /[\u2066-\u2069]/g;

/** `name` isolé pour l'affichage ; rendu tel quel s'il ne porte rien qui change l'ordre d'affichage. */
export function isolateName(name: string): string {
	return DIRECTION.test(name) ? `${FSI}${name.replace(ISOLATS, '')}${PDI}` : name;
}
