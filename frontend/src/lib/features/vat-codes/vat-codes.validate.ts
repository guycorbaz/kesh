/**
 * Validation du dialogue d'un code TVA avant l'envoi (Story tva1-1b, #394, AC-1) —
 * fonctions pures. Elle devance les `400 VALIDATION_ERROR` du serveur, en français
 * littéral : code et libellé (rognés, comme `analyser`), genre, méthodes, part déductible,
 * règles du tableau (`vat-codes.rules.ts`). Le serveur reste l'autorité.
 *
 * La part déductible se lit par `decimalOf` (#1761) : Svelte 5 lie un champ numérique à un
 * nombre, `null` s'il est vidé, et `Number(null)` vaut 0 — un champ vidé est refusé, jamais
 * enregistré à 0 %. La virgule devient point **après** `decimalOf` : `Decimal::from_str` du
 * serveur ne la lit pas.
 */

import { decimalOf, type NumberInputValue } from '$lib/shared/utils/number-input';
import { categoryRule, hasDeductible, isFormBoxAllowed, proposedFormBoxes } from './vat-codes.rules';
import type { VatCodeKind, VatMethod } from './vat-codes.types';

/** Longueurs maximales, celles du serveur (`code VARCHAR(16)`, `label VARCHAR(128)`). */
export const CODE_MAX_LEN = 16;
export const LABEL_MAX_LEN = 128;

/** Les champs du dialogue, tels que saisis. */
export type VatCodeFormInput = {
	code: string;
	label: string;
	kind: VatCodeKind | '';
	formBox: number | null;
	rateCategory: string;
	methods: VatMethod[];
	deductible: NumberInputValue;
	/** Story 86-2 (AC-10) — l'activité choisie, `null` (ou absente) sans activité. */
	activityId?: number | null;
	/** Story 86-2 — la juridiction du code (`CH` si absente) : la règle d'activité ne vaut que pour `CH`. */
	jurisdiction?: string;
	/** Story 86-2 — le code lu (modification), `null` (ou absent) à la création : tolérance de l'existant. */
	original?: CodeLuPourLActivite | null;
};

/** Ce que la règle d'activité lit du code enregistré (86-1b, C-1-11). */
export type CodeLuPourLActivite = {
	kind: VatCodeKind;
	formBox: number | null;
	activityId: number | null;
	methods: readonly VatMethod[];
};

/** Refus de la part déductible. */
export type DeductibleError =
	| 'deductible-required'
	| 'deductible-invalid'
	| 'deductible-range'
	| 'deductible-decimals';

/** Cause d'un refus ; le dialogue la traduit. */
export type VatCodeFormError =
	| 'code-required'
	| 'code-too-long'
	| 'label-required'
	| 'label-too-long'
	| 'kind-required'
	| 'form-box-required'
	| 'form-box-not-allowed'
	| 'category-required'
	| 'category-forbidden'
	| 'methods-required'
	| 'activity-methods'
	| 'activity-form-box'
	| 'activity-required'
	| DeductibleError;

/** Le texte de la part déductible, virgule lue comme point (`''` si vide). */
function deductibleInput(value: NumberInputValue): string {
	return decimalOf(value).replace(',', '.');
}

/** `null` si la part déductible saisie est admise ; sinon la cause du refus. */
export function validateDeductible(value: NumberInputValue): DeductibleError | null {
	const text = deductibleInput(value);
	if (text === '') return 'deductible-required';
	const n = Number(text);
	if (!/^-?\d+([.]\d+)?$/.test(text) || !Number.isFinite(n)) return 'deductible-invalid';
	if (n < 0 || n > 100) return 'deductible-range';
	if (!/^\d+(\.\d{1,2})?$/.test(text)) return 'deductible-decimals';
	return null;
}

/**
 * La part déductible envoyée, au point ; `'100'` pour un genre qui n'en porte pas, ou un code
 * sans catégorie (l'achat sans impôt préalable, `formBox` `null`).
 */
export function deductiblePayload(
	kind: VatCodeKind | '',
	value: NumberInputValue,
	formBox?: number | null,
): string {
	return hasDeductible(kind, formBox) ? deductibleInput(value) : '100';
}

/**
 * Un chiffre absent, une catégorie posée, pour un genre dont d'autres chiffres exigent la
 * catégorie (l'achat : 400, 405) : c'est le chiffre qui manque, non la catégorie qui est de trop
 * (Story 85-7a, LOW-4) — miroir de `valider_code`.
 */
function chiffreOublie(kind: VatCodeKind, formBox: number | null, categorie: string): boolean {
	return (
		formBox === null &&
		categorie !== '' &&
		categoryRule(kind, null) === 'forbidden' &&
		proposedFormBoxes(kind).some((b) => b !== null && categoryRule(kind, b) === 'required')
	);
}

/** `null` si le dialogue peut partir ; sinon la première cause de refus. */
export function validateVatCodeForm(f: VatCodeFormInput): VatCodeFormError | null {
	const code = f.code.trim();
	if (code === '') return 'code-required';
	if ([...code].length > CODE_MAX_LEN) return 'code-too-long';
	const label = f.label.trim();
	if (label === '') return 'label-required';
	if ([...label].length > LABEL_MAX_LEN) return 'label-too-long';
	if (f.kind === '') return 'kind-required';
	if (!isFormBoxAllowed(f.kind, f.formBox)) {
		return f.formBox === null ? 'form-box-required' : 'form-box-not-allowed';
	}
	const regle = categoryRule(f.kind, f.formBox);
	const categorie = f.rateCategory.trim();
	if (chiffreOublie(f.kind, f.formBox, categorie)) return 'form-box-required';
	if (regle === 'required' && categorie === '') return 'category-required';
	if (regle === 'forbidden' && categorie !== '') return 'category-forbidden';
	if (f.methods.length === 0) return 'methods-required';
	const activite = regleDActivite(f, f.kind);
	if (activite) return activite;
	if (hasDeductible(f.kind, f.formBox)) return validateDeductible(f.deductible);
	return null;
}

/** La TDFN ou le taux forfaitaire parmi des méthodes. */
const auTauxNetOuForfaitaire = (m: readonly VatMethod[]) => m.includes('net_tax_rate') || m.includes('flat_rate');

/**
 * Story 86-2 (AC-10, C-2-10) — les règles d'un code d'activité, miroir de `valider_code` (86-1b,
 * AC-2), jugées **après** les règles précédentes comme au serveur :
 *
 * - un code d'activité est une vente sans chiffre (`activity-form-box`), qui n'est pas valide en
 *   méthode effective (`activity-methods`) ; sa catégorie est déjà exigée par le tableau ;
 * - une vente sans chiffre ni activité, valide en TDFN ou au taux forfaitaire, exige une activité
 *   (`activity-required`) — seulement pour un code `CH` (86-1b C-1-16), et, en modification, sauf
 *   pour un code lu **déjà** dans ce cas dont le formulaire n'ajoute ni la TDFN ni le taux
 *   forfaitaire (tolérance de l'existant, C-1-11 : miroir de `regle_toleree`).
 */
function regleDActivite(f: VatCodeFormInput, kind: VatCodeKind): VatCodeFormError | null {
	const venteImposable = kind === 'sale' && f.formBox === null;
	const activite = f.activityId ?? null;
	if (activite !== null) {
		if (!venteImposable) return 'activity-form-box';
		if (f.methods.includes('effective')) return 'activity-methods';
		return null;
	}
	if (!venteImposable || !auTauxNetOuForfaitaire(f.methods)) return null;
	if ((f.jurisdiction ?? 'CH') !== 'CH') return null;
	const lu = f.original ?? null;
	const tolere =
		lu !== null &&
		lu.kind === 'sale' &&
		lu.formBox === null &&
		lu.activityId === null &&
		auTauxNetOuForfaitaire(lu.methods) &&
		(!f.methods.includes('net_tax_rate') || lu.methods.includes('net_tax_rate')) &&
		(!f.methods.includes('flat_rate') || lu.methods.includes('flat_rate'));
	return tolere ? null : 'activity-required';
}
