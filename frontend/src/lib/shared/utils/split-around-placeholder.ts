/**
 * Story 56-3 (D7, AC-1) — couper un message traduit autour d'un marqueur.
 *
 * Un message Fluent qui nomme un compte (« …, passé au compte { $account }, … ») ne se découpe pas en
 * clés : l'ordre des mots change d'une langue à l'autre. On le rend donc **entier**, `MARKER` à la place
 * de la variable, puis on le coupe sur ce marqueur ; la page rend le compte (un lien) entre les deux
 * morceaux. Le texte affiché reste celui du message, dans les quatre langues.
 *
 * Les marques d'isolation de Fluent (FSI, PDI) qui entourent une variable sont consommées par `i18nMsg`
 * avec la variable : les morceaux n'en contiennent aucune.
 */

/** Le marqueur passé à `i18nMsg` comme valeur de la variable : un caractère de la zone privée d'Unicode. */
export const MARKER = '';

/**
 * Les deux morceaux de `text` autour de l'unique occurrence de `marker`, ou `null` si le marqueur est
 * absent (une traduction qui aurait perdu la variable) ou présent plus d'une fois. Sur `null`, l'appelant
 * rend le texte entier, le marqueur remplacé par le libellé (`text.replaceAll(marker, label)`).
 */
export function splitAroundPlaceholder(text: string, marker: string): { before: string; after: string } | null {
	const i = text.indexOf(marker);
	if (i < 0 || text.indexOf(marker, i + marker.length) >= 0) return null;
	return { before: text.slice(0, i), after: text.slice(i + marker.length) };
}
