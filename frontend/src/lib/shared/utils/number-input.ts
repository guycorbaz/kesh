/**
 * Lecture d'un `<input type="number">` lié par `bind:value` (#1761, extrait de la 64-1).
 *
 * Svelte 5 lie ce champ à un **nombre** (`null` si le champ est vidé), non à une chaîne :
 * appeler `.trim()` sur la valeur liée levait une `TypeError`, et `Number(null)` vaut `0`,
 * si bien qu'un champ vidé s'enregistrait comme 0. Ce module est le seul point de conversion.
 */

/** Valeur liée au champ : nombre, chaîne (champ jamais touché) ou `null` (champ vidé). */
export type NumberInputValue = string | number | null | undefined;

/** Le seul point de conversion : la valeur liée devient une chaîne décimale (`''` si vide). */
export function decimalOf(value: NumberInputValue): string {
	if (value === null || value === undefined) return '';
	// `-0 + 0` vaut `0` : `-0` s'écrit « 0 ».
	if (typeof value === 'number') return String(value + 0);
	return value.trim();
}

/**
 * Entier lu dans la valeur liée, ou `null` si le champ est vidé (`null`, `undefined`, `''`,
 * espaces seuls) ou ne s'écrit pas en chiffres décimaux (`0x10`, `1e3`, `1.0` refusés). `0` saisi explicitement est un entier valide.
 */
export function integerOf(value: NumberInputValue): number | null {
	const text = decimalOf(value);
	if (text === '') return null;
	// Chiffres décimaux seulement : `0x10`, `1e3` ou `1.0` ne sont pas lus (`Number` les accepterait).
	if (!/^-?\d+$/.test(text)) return null;
	const n = Number(text);
	return Number.isSafeInteger(n) ? n : null;
}
