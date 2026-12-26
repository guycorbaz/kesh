/**
 * Libellé d'une méthode de décompte TVA (`effective`, `net_tax_rate`, `flat_rate`), par la clé
 * `vat-method-<méthode à tirets>`, repli français (Story 81-6, AC-5, AC-7). L'écran des
 * réglages TVA et celui des codes TVA l'emploient tous deux (DRY) : il remplace les deux
 * `methodLabel` qu'ils portaient, aux textes divergents.
 *
 * ⚠️ **Hors de `lib/features/`, et c'est voulu** : `lint-i18n-ownership.js` n'admet, dans un
 * dossier de feature à tiret (`vat-settings`, `vat-codes`), que les clés qui commencent par
 * son nom (patron de `vat-category-label.ts`).
 *
 * ⚠️ **Forme imposée : la garde G32 de `crates/kesh-api/tests/textes_coherents.rs` lit ce
 * fichier** et égale les clés de `VAT_METHOD_LABELS`, dans les deux sens, à `VatMethod::ALL`,
 * chacune sa clé dans les quatre catalogues : `export const VAT_METHOD_LABELS: Record<string,
 * [string, string]> = {`, **une entrée par ligne** `clé: ['suffixe', 'repli'],`, **aucun
 * commentaire dans le bloc**. Exportée aussi pour `i18n-keys.test.ts` (cardinalité de la
 * famille `vat-method-`).
 *
 * Le libellé est le **nom** de la méthode, au singulier (« Taux forfaitaire », choix C-6-2).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/** Méthode → `[suffixe de clé, repli français]`. */
export const VAT_METHOD_LABELS: Record<string, [string, string]> = {
	effective: ['effective', 'Méthode effective'],
	net_tax_rate: ['net-tax-rate', 'Taux de la dette fiscale nette (TDFN)'],
	flat_rate: ['flat-rate', 'Taux forfaitaire'],
};

/**
 * Story 86-5b (AC-4) — **le seul prédicat** de l'écran sur les méthodes simples : vrai pour la
 * méthode des taux de la dette fiscale nette et celle des taux forfaitaires (impôt calculé sur le
 * chiffre d'affaires TVA comprise, sans impôt préalable), faux pour la méthode effective et pour
 * toute valeur inconnue. Pendant frontend de `VatMethod::impot_au_decompte` (`kesh-core`).
 */
export function isSimpleVatMethod(method: string): boolean {
	return method === 'net_tax_rate' || method === 'flat_rate';
}

/** Libellé traduit d'une méthode ; la méthode brute si elle est inconnue. */
export function vatMethodLabel(method: string): string {
	const entry = VAT_METHOD_LABELS[method];
	if (entry) return i18nMsg(`vat-method-${entry[0]}`, entry[1]);
	return method;
}
