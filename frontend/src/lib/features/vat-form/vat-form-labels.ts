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

import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
import { formBoxLabel } from '$lib/features/vat-codes/vat-codes-labels';
import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
import type { VatPeriodicity } from '$lib/features/vat-settings/vat-settings.types';
import type { VatFormFigure, VatFormWarning } from './vat-form.types';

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
/** Story 86-5b — les corrections du 415 (miroir de `CHIFFRE_CORRECTION_PREALABLE`) : en méthode simple, le chiffre du bloc « Crédit d'impôt ». */
export const VAT_FORM_BOX_INPUT_TAX_CORRECTION = 415;
/** Story 86-5b (AC-10) — le code de l'avertissement bloquant du taux net manquant : seul site qui le nomme hors des tables. */
export const VAT_FORM_NET_RATE_MISSING_CODE = 'VAT_NET_RATE_MISSING';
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
	VAT_FORM_CORRECTION_NEGATIVE: ['correction-negative', 'Chiffre de correction négatif'],
	VAT_FORM_RATE_OF_OTHER_PERIOD: ['rate-of-other-period', 'TVA au taux d’une autre période que la date de l’écriture'],
	VAT_FORM_PURCHASE_CODE_ON_REVENUE: ['purchase-code-on-revenue', 'Une ligne de produit porte un code d’achat ou d’acquisition : ce montant ne sera pas pris en compte au chiffre 200 ; un code d’acquisition modifie en outre la base des acquisitions (chiffres 382/383). Vérifiez le code avant de déposer.'],
	VAT_FORM_LINE_NOT_SERVED_BY_METHOD: ['line-not-served-by-method', 'Ligne que la méthode de décompte de l’année ne compte pas'],
	VAT_NET_RATE_MISSING: ['net-rate-missing', 'Aucun taux de la dette fiscale nette de l’année pour l’activité'],
	VAT_NET_RATE_METHOD_MISMATCH: ['net-rate-method-mismatch', 'Taux net de l’activité d’une autre méthode que l’année'],
};

/** Motif d'indisponibilité (`MotifFormulaireIndisponible::ALL`) → `[suffixe, repli français]`. */
export const VAT_FORM_UNAVAILABLE_LABELS: Record<string, [string, string]> = {
	year_not_set: ['year-not-set', 'Année non réglée dans les paramètres TVA'],
	not_registered: ['not-registered', 'Période non couverte par une inscription au registre'],
	method_not_served: ['method-not-served', 'Méthode de décompte que Kesh ne produit pas encore'],
	consideration_not_served: ['consideration-not-served', 'Mode de décompte que Kesh ne produit pas encore pour cette méthode'],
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
 *
 * Story 86-5b (AC-3 (a)) — la section II commence au **premier chiffre au moins égal** à
 * {@link VAT_FORM_TAX_SECTION_FIRST_BOX}, hors autres flux et hors solde (400 en méthode
 * effective, 415 en méthode simple, dont la liste n'a ni 400 ni 405, 410, 420) ; 500 et 510
 * n'entrent jamais en section I. Fonction pure, sans paramètre de méthode.
 */
export function splitFigures(figures: readonly VatFormFigure[]): VatFormSections {
	const autre = (f: VatFormFigure) => VAT_FORM_OTHER_FLOWS_BOXES.includes(f.box);
	const solde = (f: VatFormFigure) => f.box === VAT_FORM_BOX_PAYABLE || f.box === VAT_FORM_BOX_CREDIT;
	const debut = figures.findIndex((f) => f.box >= VAT_FORM_TAX_SECTION_FIRST_BOX && !autre(f) && !solde(f));
	const fin = debut === -1 ? figures.length : debut;
	return {
		turnover: figures.slice(0, fin).filter((f) => !autre(f) && !solde(f)),
		tax: figures.slice(fin).filter((f) => !autre(f) && !solde(f)),
		other: figures.filter(autre),
	};
}

/**
 * Story 86-5b (AC-3 (b), C-5b-15) — les deux en-têtes de la section II (taux, base) d'une
 * méthode : **seule** correspondance méthode → en-têtes de l'écran, un `switch` exhaustif (valeur
 * inconnue : ceux de la méthode effective). Les clés sont celles du PDF (`libelles_du_pdf`).
 */
export function vatFormRateColumnLabels(method: string): { rate: string; base: string } {
	const tvaComprise = () => i18nMsg('vat-form-column-turnover-gross', 'Chiffre d’affaires TVA comprise');
	switch (method) {
		case 'net_tax_rate':
			return { rate: i18nMsg('vat-form-column-net-rate', 'Taux net'), base: tvaComprise() };
		case 'flat_rate':
			return { rate: i18nMsg('vat-form-column-flat-rate', 'Taux forfaitaire'), base: tvaComprise() };
		case 'effective':
		default:
			return {
				rate: i18nMsg('vat-form-column-rate', 'Taux'),
				base: i18nMsg('vat-form-column-base', 'Prestations'),
			};
	}
}

/**
 * Story 86-5b (AC-3 (c), C-5b-3 amendé) — le libellé d'un chiffre selon la méthode : en méthode
 * simple, le 415 (« Corrections en cas de prise en charge dans le cadre de la procédure de
 * déclaration (art. 38) ») et le total 479 (« Total du crédit d'impôt ») prennent les libellés du
 * formulaire TDFN, jamais « impôt préalable » ; tout autre chiffre, et toute méthode effective,
 * gardent {@link vatFormBoxLabel}.
 */
export function vatFormBoxLabelFor(box: number, method: string): string {
	if (isSimpleVatMethod(method)) {
		if (box === VAT_FORM_BOX_INPUT_TAX_CORRECTION) {
			return i18nMsg(
				'vat-form-box-415-simple',
				'Corrections en cas de prise en charge dans le cadre de la procédure de déclaration (art. 38)',
			);
		}
		if (box === VAT_FORM_BOX_INPUT_TAX) return i18nMsg('vat-form-box-479-simple', 'Total du crédit d’impôt');
	}
	return vatFormBoxLabel(box);
}

/**
 * Story 86-5b (AC-5, C-5b-10) — le libellé d'une activité (« Activité 12345 — Conseil »), **seul
 * site** de la composition « numéro — libellé » à l'écran : section II, détail, avertissements,
 * delta, concordance annuelle, écarts d'un brouillon périmé. Le PDF emploie la même clé.
 */
export function vatFormActivityLineLabel(a: { activityNumber: string; label: string }): string {
	return i18nMsg('vat-form-activity-line', 'Activité { $number } — { $label }', {
		number: a.activityNumber,
		label: a.label,
	});
}

/**
 * Story 86-5b (AC-26, C-5b-24) — le taux net d'une activité, **déjà composé** : le taux par la
 * règle unique (`libelleTaux`, « 6,2 % » en `fr-CH`), ou « taux net manquant » s'il est `null`
 * (jamais d'appel au formateur sur `null`). Les gabarits neufs à `{ $rate }` le reçoivent tel quel.
 */
export function vatFormNetRateText(rate: string | null): string {
	if (rate === null) return i18nMsg('vat-form-net-rate-missing', 'taux net manquant');
	return libelleTaux(rate, i18nLocale());
}

/** Story 86-5b (AC-10) — les causes des avertissements bloquants du formulaire. */
export interface VatFormBlockingCauses {
	/** Un bloquant autre que le taux net manquant : des lignes ne sont pas comptées. */
	uncounted: boolean;
	/** Un bloquant de taux net manquant : le décompte n'est pas calculable. */
	netRateMissing: boolean;
}

/**
 * Story 86-5b (AC-10, C-5b-6) — **seule** fonction des causes bloquantes : `netRateMissing` vrai
 * s'il existe un bloquant `VAT_NET_RATE_MISSING`, `uncounted` vrai s'il existe un autre bloquant.
 * Gouverne le bandeau, les liens des groupes, la raison du bouton XML et celle de *Préparer le
 * dépôt*. Les avertissements des parts (route de 86-3) n'y passent jamais.
 */
export function vatFormBlockingCauses(warnings: readonly VatFormWarning[]): VatFormBlockingCauses {
	const bloquants = warnings.filter((w) => w.blocking);
	return {
		uncounted: bloquants.some((w) => w.code !== VAT_FORM_NET_RATE_MISSING_CODE),
		netRateMissing: bloquants.some((w) => w.code === VAT_FORM_NET_RATE_MISSING_CODE),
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
