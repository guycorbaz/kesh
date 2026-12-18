/**
 * Montants en notation suisse — module partagé (#1518).
 *
 * `formatSwissAmount` (déplacée de `features/journal-entries/balance.ts`, qui la
 * réexporte) et `formatAmountOr`, l'enveloppe unique « montant lu en chaîne ». Ce
 * module n'importe rien de `features/` : `shared/` ne dépend pas d'un domaine.
 */

import Big from 'big.js';

/**
 * Formate un montant Big.js en notation suisse avec apostrophe comme
 * séparateur de milliers et point comme séparateur décimal, à 2 décimales.
 *
 * P9 : passer par `Big.toFixed(2)` puis découper manuellement évite la
 * conversion `Number(string)` qui perd de la précision au-delà de
 * `Number.MAX_SAFE_INTEGER ≈ 9×10¹⁵`. Pour une application comptable,
 * l'affichage doit rester exact même pour des montants invraisemblables.
 *
 * Exemples :
 * - `new Big('1234.5')` → `"1'234.50"`
 * - `new Big('99999999999999.99')` → `"99'999'999'999'999.99"` (exact)
 * - `new Big('-1234567.89')` → `"-1'234'567.89"`
 */
export function formatSwissAmount(big: Big, decimals = 2): string {
	// Story 25-4-d2b : `decimals` (défaut 2) — un reste à fraction de centime
	// (0.0040) s'affiche aux quatre décimales plutôt qu'en « 0.00 ».
	const fixed = big.toFixed(decimals);
	const negative = fixed.startsWith('-');
	const unsigned = negative ? fixed.slice(1) : fixed;
	const [intPart, decPart] = unsigned.split('.');
	// Insérer une apostrophe tous les 3 chiffres en partant de la droite.
	const withSeparators = intPart.replace(/\B(?=(\d{3})+(?!\d))/g, '\u2019');
	// Story 33-3b : `toFixed(0)` n'a pas de point, donc pas de partie décimale.
	const fraction = decPart === undefined ? '' : `.${decPart}`;
	return `${negative ? '-' : ''}${withSeparators}${fraction}`;
}

/**
 * Formate un montant reçu en chaîne (un `DECIMAL` du serveur) en notation suisse ; une
 * valeur illisible rend `fallback`.
 *
 * - `null`, `undefined` ou `''` rendent toujours `''` (pas de montant), jamais le repli.
 * - **`fallback` est écrit par chaque appelant, et il diverge** : la chaîne brute pour une
 *   facture, un prix ou un rapport (la valeur lue du serveur reste visible), `''` pour un
 *   avoir, un lot, une facture fournisseur. Une valeur illisible ne vient pas du serveur
 *   (la colonne est un `DECIMAL`) : la divergence n'a pas d'effet visible, et n'est pas
 *   tranchée ici.
 * - `decimals` : un nombre (défaut 2), **ou une fonction de la chaîne**, évaluée dans le
 *   `try` — une règle qui lit la chaîne (`hasSubCentime`) ne lève donc pas hors de
 *   l'enveloppe.
 */
export function formatAmountOr(
	raw: string | null | undefined,
	fallback: string,
	decimals?: number | ((raw: string) => number),
): string {
	if (!raw) return '';
	try {
		const n = typeof decimals === 'function' ? decimals(raw) : decimals;
		return formatSwissAmount(new Big(raw), n);
	} catch {
		return fallback;
	}
}

/**
 * Un taux court, sans zéro final, au séparateur décimal de la langue — `"8.10"` →
 * `"8,1"` en `fr-CH`, `"8.1"` en `de-CH`, `it-CH` et `en-CH` (la forme que rendait
 * `Intl.NumberFormat` à ces locales, sans en dépendre : garde `montants-sans-intl.test.ts`) ;
 * `"100.00"` → `"100"`, `"0.00"` → `"0"`. Sans séparateur des milliers (un taux n'en a pas
 * besoin). Le « % » est l'affaire de l'appelant. Lu par `Big`, exact ; une chaîne illisible
 * lève, comme `new Big`. Décision du mainteneur (PR de la release des Epics 81 à 83) : la
 * virgule en français, le point dans les autres langues.
 */
export function formatSwissRate(rate: string, locale: string): string {
	const exact = new Big(rate);
	const texte = exact.toFixed();
	return locale.toLowerCase().startsWith('fr') ? texte.replace('.', ',') : texte;
}
