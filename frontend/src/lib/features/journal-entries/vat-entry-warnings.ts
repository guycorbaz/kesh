/**
 * Story 81-5a (AC-6 b) — les avertissements TVA de la réponse du `POST` / `PUT
 * /journal-entries` (81-4b), en texte : une ligne par avertissement, rang **du formulaire**
 * (`formIndexOfServerLine`, + 1), montants au format suisse, catégorie traduite.
 *
 * ⚠️ **Forme imposée par les gardes i18n** (patron de `vat-settings-labels.ts`) : une table
 * littérale code → `[suffixe de clé, repli français]`, un seul objet, **une entrée par
 * ligne**, résolue par un **seul** site de gabarit (`journal-entries-vat-warning-…`),
 * exportée pour la garde de cardinalité de `i18n-keys.test.ts`. Un code inconnu s'affiche
 * par son code.
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
import { formatSwissAmount } from './balance';
import { formIndexOfServerLine } from './fx-lines';
import type { VatEntryWarning } from './journal-entries.types';

/** Code d'avertissement → `[suffixe de clé, repli français]`. */
export const VAT_ENTRY_WARNING_LABELS: Record<string, [string, string]> = {
	VAT_AMOUNT_DEVIATION: ['amount-deviation', 'Ligne { $line } : TVA attendue { $expected }, saisie { $found }'],
	VAT_RATE_MISSING_AT_DATE: ['rate-missing-at-date', 'Ligne { $line } : aucun taux de la catégorie { $category } à cette date'],
	// Story 85-8a1 (AC-5, AC-8) — un code d'achat ou d'acquisition sur un compte de produit ; sert
	// aussi le recodage et l'appariement (`vatWarningText`), et l'acceptation d'un rapprochement.
	VAT_PURCHASE_CODE_ON_REVENUE: ['purchase-code-on-revenue', 'Ligne { $line } : un code d’achat ou d’acquisition sur un compte de produit — ce montant ne sera pas pris en compte au chiffre 200 du décompte ; un code d’acquisition modifie en outre la base des acquisitions (chiffres 382/383). Vérifiez le code.'],
};

/** Un montant décimal au format suisse ; la chaîne telle quelle si elle n'est pas lisible. */
function amount(v: string | undefined): string {
	if (v === undefined) return '';
	try {
		return formatSwissAmount(new Big(v));
	} catch {
		return v;
	}
}

/**
 * Le texte d'un avertissement ; `sentIndexes` traduit le rang du corps envoyé en rang du
 * formulaire (une ligne vide sautée ne décale pas le numéro affiché).
 */
export function vatWarningText(w: VatEntryWarning, sentIndexes: number[]): string {
	const entry = VAT_ENTRY_WARNING_LABELS[w.code];
	if (!entry) return w.code;
	const index = formIndexOfServerLine(sentIndexes, w.line);
	return i18nMsg(`journal-entries-vat-warning-${entry[0]}`, entry[1], {
		line: index === null ? w.line : index + 1,
		expected: amount(w.expected),
		found: amount(w.found),
		category: w.category === undefined ? '' : vatCategoryLabel(w.category),
	});
}
