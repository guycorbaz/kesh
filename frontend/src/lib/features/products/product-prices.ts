/**
 * Règle du prix à une date (Story 70-1b-1, miroir de la règle du serveur, 70-1a, DP4).
 *
 * Fonctions pures : l'écran n'a aucune horloge à lui. « Aujourd'hui » est la `priceDate`
 * rendue par le serveur (le jour de Zurich) ; les dates sont des `AAAA-MM-JJ`, comparées
 * comme des chaînes (l'ordre lexicographique est l'ordre chronologique à cette forme).
 */

import type { ProductPriceEntry } from './products.types';

/** Les entrées triées par date de validité croissante (copie, l'argument n'est pas modifié). */
function parDate(entrees: readonly ProductPriceEntry[]): ProductPriceEntry[] {
	return [...entrees].sort((a, b) => (a.validFrom < b.validFrom ? -1 : a.validFrom > b.validFrom ? 1 : 0));
}

/**
 * L'entrée en vigueur à la date `date` : la plus récente dont `validFrom ≤ date` ; si aucune
 * n'existe (toutes futures), **la plus ancienne** (une facture datée avant le premier prix
 * reçoit ce premier prix, DP4). `null` pour une liste vide.
 */
export function entreeEnVigueur(
	entrees: readonly ProductPriceEntry[],
	date: string
): ProductPriceEntry | null {
	const triees = parDate(entrees);
	if (triees.length === 0) return null;
	let retenue: ProductPriceEntry | null = null;
	for (const e of triees) {
		if (e.validFrom <= date) retenue = e;
	}
	return retenue ?? triees[0];
}

/**
 * Le prochain prix annoncé : l'entrée **la plus proche** parmi celles qui commencent après
 * `date`, l'entrée en vigueur exclue (si toutes sont futures, la plus ancienne est en
 * vigueur : le prochain est la suivante). `null` sans prix futur.
 */
export function prochainPrix(
	entrees: readonly ProductPriceEntry[],
	date: string
): ProductPriceEntry | null {
	const enVigueur = entreeEnVigueur(entrees, date);
	const futures = parDate(entrees).filter((e) => e.validFrom > date && e.id !== enVigueur?.id);
	return futures[0] ?? null;
}
