/**
 * Story 83-2b (AC-4, AC-6, AC-9, AC-12) — les libellés et les nombres de structure de l'écran
 * *Décompte TVA*, traduits par `i18nMsg` (repli français égal à la valeur fr-CH).
 *
 * **Une table par sorte** (C-2-13) : un chiffre d'un code passe par `formBoxLabel` (clés
 * `vat-codes-box-<n>`, écran des codes) ; un total propre au formulaire par
 * `VAT_FORM_BOX_LABELS` (`vat-form-box-<n>`) ; une ligne 3xx/38x par la catégorie
 * (`vatCategoryLabel`) et son taux.
 *
 * ⚠️ **Forme imposée : un test Rust lit ce fichier** (G33 (e) et (f),
 * `crates/kesh-api/tests/textes_coherents.rs`). Les constantes de structure tiennent **chacune
 * sur une ligne** (`export const NOM = 399;`, `export const NOM: readonly number[] = [..];`,
 * sans `as const`) et égalent les constantes `CHIFFRE_*` de `kesh-core` et `kesh-report` ; les
 * trois tables gardées (`VAT_FORM_BOX_LABELS`, `VAT_FORM_WARNING_LABELS`,
 * `VAT_FORM_UNAVAILABLE_LABELS`) portent **une entrée par ligne**, clé littérale en début de
 * ligne, et **aucun commentaire dans le bloc** ; elles sont exportées aussi pour
 * `i18n-keys.test.ts` (cardinalité des familles à clé composée). Côté écran, aucun numéro de
 * chiffre ne s'écrit ailleurs que dans ces constantes et les clés de `VAT_FORM_BOX_LABELS`.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
import { formBoxLabel } from '$lib/features/vat-codes/vat-codes-labels';
import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import type { VatFormFigure } from './vat-form.types';

/** Total de l'impôt dû (miroir de `CHIFFRE_TOTAL_IMPOT_DU`, `kesh-report`). */
export const VAT_FORM_BOX_TAX_DUE = 399;
/** Total de l'impôt préalable (miroir de `CHIFFRE_TOTAL_IMPOT_PREALABLE`, `kesh-report`). */
export const VAT_FORM_BOX_INPUT_TAX = 479;
/** Montant à payer (miroir de `CHIFFRE_IMPOT_DU`). */
export const VAT_FORM_BOX_PAYABLE = 500;
/** Avoir de l'assujetti (miroir de `CHIFFRE_AVOIR`). */
export const VAT_FORM_BOX_CREDIT = 510;
/** Premier chiffre de la section II (miroir de `CHIFFRE_PREALABLE_CHARGES`). */
export const VAT_FORM_TAX_SECTION_FIRST_BOX = 400;
/** Les chiffres de la section III, autres flux de fonds (miroir de `CHIFFRE_SUBVENTIONS`, `CHIFFRE_AUTRES_FONDS`). */
export const VAT_FORM_OTHER_FLOWS_BOXES: readonly number[] = [900, 910];
/** Les totaux de `figures`, sans contribution : jamais des boutons (`CHIFFRE_DEDUCTIONS`, `CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE`, `CHIFFRE_IMPOT_DU`, `CHIFFRE_AVOIR`). */
export const VAT_FORM_TOTAL_BOXES: readonly number[] = [289, 299, 500, 510];

/** Total propre au formulaire → `[suffixe de clé, repli français]` (`vat-form-box-<n>`). */
export const VAT_FORM_BOX_LABELS: Record<string, [string, string]> = {
	'200': ['200', 'Total des contre-prestations convenues'],
	'289': ['289', 'Total des déductions'],
	'299': ['299', 'Chiffre d’affaires imposable'],
	'399': ['399', 'Total de l’impôt dû'],
	'479': ['479', 'Total de l’impôt préalable'],
	'500': ['500', 'Montant à payer'],
	'510': ['510', 'Avoir de l’assujetti'],
};

/**
 * Code d'avertissement → `[suffixe, repli français]`, dans l'ordre de
 * `CodeAvertissementFormulaire::ALL` ; le suffixe est celui de `cle_du_titre_d_avertissement`.
 */
export const VAT_FORM_WARNING_LABELS: Record<string, [string, string]> = {
	VAT_FORM_FOREIGN_LINE_IGNORED: ['foreign-line-ignored', 'Ligne d’une autre juridiction, non comptée'],
	VAT_FORM_DECLARED_BASE_IGNORED: ['declared-base-ignored', 'Base déclarée non comptée (le groupe porte une ligne de base)'],
	VAT_FORM_BOX_UNRESOLVED: ['box-unresolved', 'Chiffre du formulaire non résolu'],
	VAT_RATE_MISSING_AT_DATE: ['rate-missing-at-date', 'Aucun taux de la catégorie à la date de la ligne'],
	VAT_TAX_ON_UNTAXED_CODE: ['tax-on-untaxed-code', 'Ligne de TVA sur un code sans impôt'],
	VAT_FORM_LINE_OUTSIDE_REGISTRATION: ['line-outside-registration', 'Ligne de TVA d’un jour non inscrit au registre'],
	VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT: ['non-deductible-not-split', 'Impôt préalable déduit au-delà de la part déductible'],
	VAT_FORM_CORRECTION_NEGATIVE: ['correction-negative', 'Chiffre de correction de l’impôt préalable négatif'],
	VAT_FORM_RATE_OF_OTHER_PERIOD: ['rate-of-other-period', 'TVA au taux d’une autre période que la date de l’écriture'],
	VAT_FORM_PURCHASE_CODE_ON_REVENUE: ['purchase-code-on-revenue', 'Une ligne de produit porte un code d’achat ou d’acquisition : ce montant ne sera pas pris en compte au chiffre 200 ; un code d’acquisition modifie en outre la base des acquisitions (chiffres 382/383). Vérifiez le code avant de déposer.'],
};

/** Motif d'indisponibilité (`MotifFormulaireIndisponible::ALL`) → `[suffixe, repli français]`. */
export const VAT_FORM_UNAVAILABLE_LABELS: Record<string, [string, string]> = {
	year_not_set: ['year-not-set', 'Année non réglée dans les paramètres TVA'],
	not_registered: ['not-registered', 'Période non couverte par une inscription au registre'],
	method_not_served: ['method-not-served', 'Méthode de décompte que Kesh ne produit pas encore'],
	consideration_not_served: ['consideration-not-served', 'Mode de décompte que Kesh ne produit pas encore'],
};

/** Périodicité → `[suffixe, repli français]` du libellé d'une période (`vat-form-period-<kebab>`). */
export const VAT_FORM_PERIOD_LABELS: Record<VatPeriodicity, [string, string]> = {
	monthly: ['monthly', 'Mois { $number } de { $year }'],
	quarterly: ['quarterly', 'Trimestre { $number } de { $year }'],
	half_yearly: ['half-yearly', 'Semestre { $number } de { $year }'],
	yearly: ['yearly', 'Année { $year }'],
};

/** Le libellé d'un chiffre de `figures` ou d'un total : sa table, sinon `formBoxLabel`. */
export function vatFormBoxLabel(box: number): string {
	const entry = VAT_FORM_BOX_LABELS[String(box)];
	if (entry) return i18nMsg(`vat-form-box-${entry[0]}`, entry[1]);
	return formBoxLabel(box);
}

/** Le libellé d'une ligne 3xx (ventes imposables) ou 38x (acquisitions), par sa catégorie. */
export function vatFormRateLineLabel(kind: 'supply' | 'acquisition', category: string): string {
	return kind === 'supply'
		? i18nMsg('vat-form-supply-rate', 'Prestations imposables — { $category }', { category: vatCategoryLabel(category) })
		: i18nMsg('vat-form-acquisition-rate', 'Impôt sur les acquisitions — { $category }', {
				category: vatCategoryLabel(category),
			});
}

/**
 * Le titre d'un code d'avertissement (sans variable) ; le code brut s'il est inconnu, jamais
 * masqué. Réemployée par 83-3b.
 */
export function vatFormWarningTitle(code: string): string {
	const entry = VAT_FORM_WARNING_LABELS[code];
	if (!entry) return code;
	return i18nMsg(`vat-form-warning-${entry[0]}`, entry[1]);
}

/** Le libellé d'un motif d'indisponibilité ; le motif brut s'il est inconnu. */
export function vatFormUnavailableLabel(reason: string): string {
	const entry = VAT_FORM_UNAVAILABLE_LABELS[reason];
	if (!entry) return reason;
	return i18nMsg(`vat-form-unavailable-${entry[0]}`, entry[1]);
}

/**
 * Le libellé d'une période (« Trimestre 2 de 2025 ») : **seul site** du gabarit
 * `vat-form-period-` — option du sélecteur (AC-3) et titre de la période (AC-5).
 */
export function vatFormPeriodLabel(periodicity: VatPeriodicity, number: number, year: number): string {
	const entry = VAT_FORM_PERIOD_LABELS[periodicity];
	if (!entry) return `${year} / ${number}`;
	return i18nMsg(`vat-form-period-${entry[0]}`, entry[1], { number, year });
}

/** Vrai pour un montant décimal nul (`0`, `0.00`, `-0.0000`). */
export function isAmountZero(amount: string): boolean {
	return /^-?0+(?:\.0+)?$/.test(amount.trim());
}

/** Les `figures` réparties comme au PDF (83-2a AC-4) ; 500 et 510 hors de la section II. */
export interface VatFormSections {
	turnover: VatFormFigure[];
	tax: VatFormFigure[];
	other: VatFormFigure[];
}

/**
 * Répartit les `figures` : I = celles qui précèdent le premier chiffre de la section II, II = de
 * celui-ci aux autres flux exclus (sans 500 ni 510, rendus par {@link payableFigure}), III = les
 * autres flux de fonds. Aucun seuil numérique : les bornes sont les constantes ci-dessus.
 */
export function splitFigures(figures: readonly VatFormFigure[]): VatFormSections {
	const debut = figures.findIndex((f) => f.box === VAT_FORM_TAX_SECTION_FIRST_BOX);
	const fin = debut === -1 ? figures.length : debut;
	const autre = (f: VatFormFigure) => VAT_FORM_OTHER_FLOWS_BOXES.includes(f.box);
	const solde = (f: VatFormFigure) => f.box === VAT_FORM_BOX_PAYABLE || f.box === VAT_FORM_BOX_CREDIT;
	return {
		turnover: figures.slice(0, fin).filter((f) => !autre(f)),
		tax: figures.slice(fin).filter((f) => !autre(f) && !solde(f)),
		other: figures.filter(autre),
	};
}

/** Le solde du formulaire : 500 ou 510, celui qui n'est pas nul ; 500 à zéro si les deux le sont. */
export function payableFigure(figures: readonly VatFormFigure[]): VatFormFigure {
	const montant = (box: number) => figures.find((f) => f.box === box)?.amount ?? '0.00';
	const payable = montant(VAT_FORM_BOX_PAYABLE);
	const credit = montant(VAT_FORM_BOX_CREDIT);
	if (isAmountZero(payable) && !isAmountZero(credit)) return { box: VAT_FORM_BOX_CREDIT, amount: credit };
	return { box: VAT_FORM_BOX_PAYABLE, amount: payable };
}
