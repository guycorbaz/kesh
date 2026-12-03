/**
 * Story 64-1 (#1178, D1/D2) — conversion et validation du taux saisi dans le
 * formulaire des taux de TVA. Fonctions pures.
 *
 * Svelte 5 lie un `<input type="number">` à un **nombre** (`null` si le champ est
 * vidé), non à une chaîne : appeler `.trim()` sur la valeur liée levait une
 * `TypeError`. Le taux part au serveur en chaîne décimale (`rate: string`).
 *
 * Les attributs `min`/`max`/`step` du champ ne protègent rien (le bouton n'est pas
 * l'envoi d'un `<form>`) : ce validateur arrête, avant toute écriture, les cas
 * évidents que `validate_rate` du serveur refuserait (`vat.rs`).
 */

import { decimalOf, type NumberInputValue as RateInput } from '$lib/shared/utils/number-input';

export { decimalOf };

/** Valeur liée au champ : nombre, chaîne (champ jamais touché) ou `null` (champ vidé). */
export type { RateInput };

/** Cause d'un refus ; la page la traduit en message i18n. */
export type RateError = 'required' | 'invalid' | 'range' | 'decimals';

/** `null` si le taux est admis ; sinon la cause du refus. */
export function validateRateInput(value: RateInput): RateError | null {
	const text = decimalOf(value);
	if (text === '') return 'required';
	const n = Number(text);
	if (!Number.isFinite(n)) return 'invalid';
	if (n < 0 || n > 100) return 'range';
	// Au plus deux décimales, jugées sur le **texte** que le serveur recevra (`decimalOf`) et non
	// sur `n × 100` : le serveur compte l'échelle de la chaîne (`scale_within(rate, 2)`, `vat.rs`),
	// et une tolérance flottante laisserait passer `8.12000000001` ou `1e-12`.
	if (!/^\d+(\.\d{1,2})?$/.test(text)) return 'decimals';
	return null;
}

/** `null` si la date est saisie ; sinon `'required'`. */
export function validateDateInput(value: string | null | undefined): 'required' | null {
	return value ? null : 'required';
}
