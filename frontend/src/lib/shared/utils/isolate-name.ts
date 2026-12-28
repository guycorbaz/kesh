/**
 * Story 41-5 (#235), Story 120-7a (#2284) — un nom venu d'ailleurs (un fichier, d'abord) affiché, mis dans une
 * phrase ou proposé au téléchargement.
 *
 * Un contrôle de direction (`U+202E`, par exemple) change l'ordre d'affichage du nom : « facture<U+202E>fdp.exe » se
 * lit « factureexe.pdf » et cache sa vraie extension. Un nom n'en a pas besoin : on les **retire**, y compris d'un nom
 * enregistré avant que le serveur ne le fasse à l'envoi. Des **lettres** de droite à gauche, elles, se gardent ; le
 * nom est alors isolé, pour qu'il n'entraîne pas le reste de la ligne. `i18nMsg` retire les isolats que Fluent pose
 * autour des variables ; ceux d'ici sont dans la valeur, il les garde.
 *
 * Pour l'affichage seulement : un tri, une clé ou une valeur renvoyée au serveur prend le nom reçu.
 * `noms-de-fichiers-inventory.test.ts` tient la liste des sites.
 */

const FSI = '\u2068';
const PDI = '\u2069';
/** Marques, enchâssements, forçages et isolats de direction. */
const CONTROLES_DE_DIRECTION = /[\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/g;
/** Hébreu, arabe et formes voisines. */
const LETTRES_DE_DROITE_A_GAUCHE = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/;

/** `name` sans ses contrôles de direction : il se lit dans l'ordre de ses caractères. */
export function retirerLaDirection(name: string): string {
	return name.replace(CONTROLES_DE_DIRECTION, '');
}

/** `name` tel qu'il s'affiche ; un nom ordinaire est rendu tel quel. L'appliquer deux fois ne change rien. */
export function isolateName(name: string): string {
	const lisible = retirerLaDirection(name);
	return LETTRES_DE_DROITE_A_GAUCHE.test(lisible) ? `${FSI}${lisible}${PDI}` : lisible;
}
