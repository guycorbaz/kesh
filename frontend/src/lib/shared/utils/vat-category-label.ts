/**
 * Libellé d'une catégorie de taux de TVA (`normal`, `reduced`, `special`, …), par la clé
 * `vat-category-<catégorie>`, la catégorie elle-même pour repli (Story tva1-1b, #394, AC-2).
 *
 * ⚠️ **Hors de `lib/features/`, et c'est voulu** : `lint-i18n-ownership.js` lit aussi les
 * gabarits et n'admet, dans un dossier de feature à tiret (`vat-rates`, `vat-codes`), que
 * les clés qui commencent par son nom. L'écran des taux et celui des codes l'emploient tous
 * deux (DRY) ; il remplace le `categoryLabel` que la page des taux portait.
 *
 * La colonne `vat_rates.category` n'a pas de contrainte `CHECK` : une catégorie créée par un
 * administrateur n'a pas de clé et s'affiche telle quelle (angle mort assumé de
 * `MOTIFS_DYNAMIQUES`, `i18n-keys.test.ts`).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/** Libellé traduit d'une catégorie de taux ; la catégorie brute si sa clé manque. */
export function vatCategoryLabel(category: string): string {
	return i18nMsg(`vat-category-${category}`, category);
}
