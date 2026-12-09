/**
 * Story 83-2b (AC-7, C-2-34) — la somme décimale exacte du pied des détails d'un chiffre : la
 * **seule** du dossier, exportée pour 83-3b. Elle s'affiche à côté du chiffre qu'elle contrôle et
 * ne le remplace jamais.
 *
 * Faite en unités de 1/10 000 (`bigint`) par `parseUnits` et `formatUnits` de la réconciliation
 * (réemployées, jamais de flottant), et rendue **à quatre décimales** (`formatUnits(somme, 4)`) :
 * le défaut à deux décimales arrondit.
 */

import { formatUnits, parseUnits } from '$lib/features/reconciliation/group-settlement';

/**
 * La somme exacte de montants décimaux, à quatre décimales (`"0.0000"` pour une liste vide), ou
 * `null` si une valeur est illisible (plus de quatre décimales, texte).
 */
export function sumAmounts(valeurs: readonly string[]): string | null {
	let somme = 0n;
	for (const v of valeurs) {
		const u = parseUnits(v);
		if (u === null) return null;
		somme += u;
	}
	return formatUnits(somme, 4);
}
