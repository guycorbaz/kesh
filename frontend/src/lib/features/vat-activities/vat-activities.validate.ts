/**
 * Story 86-2 (AC-3, AC-5) — validation, avant l'envoi, d'une activité et d'un taux net.
 * Fonctions pures ; le serveur reste l'autorité (86-1a, 86-1b), son message s'affiche pour
 * tout refus que cette validation n'a pas devancé.
 */

import { decimalOf, type NumberInputValue } from '$lib/shared/utils/number-input';
import { validateRateInput, type RateError } from '$lib/features/vat-rates/vat-rates.validate';

/** Longueur maximale du libellé d'une activité — miroir de la borne du serveur (`VARCHAR(128)`, 86-1a AC-2). */
export const ACTIVITY_LABEL_MAX_LEN = 128;

/** Longueur maximale de la référence de la décision de l'AFC — miroir du serveur (86-1a AC-3). */
export const AFC_REFERENCE_MAX_LEN = 64;

/** Numéro de l'AFC : cinq chiffres, ou `T` suivi de quatre chiffres (code technique). */
const NUMERO = /^\d{5}$|^T\d{4}$/;

export type ActivityFormError = 'number-required' | 'number-invalid' | 'label-required' | 'label-too-long';

/** Le numéro envoyé : sans espaces de tête et de queue. */
export function activityNumberOf(texte: string): string {
	return texte.trim();
}

/** `null` si l'activité peut partir ; sinon la première cause de refus. */
export function validateActivityForm(f: { activityNumber: string; label: string }): ActivityFormError | null {
	const numero = activityNumberOf(f.activityNumber);
	if (numero === '') return 'number-required';
	if (!NUMERO.test(numero)) return 'number-invalid';
	const libelle = f.label.trim();
	if (libelle === '') return 'label-required';
	if ([...libelle].length > ACTIVITY_LABEL_MAX_LEN) return 'label-too-long';
	return null;
}

/** Refus d'un taux net : ceux d'un taux de TVA, plus « strictement positif ». */
export type NetRateError = RateError | 'positive';

/** `validateRateInput` (vide, non nombre, hors `[0, 100]`, plus de deux décimales), puis `0` refusé. */
export function validateNetRateInput(value: NumberInputValue): NetRateError | null {
	const err = validateRateInput(value);
	if (err) return err;
	return Number(decimalOf(value)) > 0 ? null : 'positive';
}

export type NetRateFormError = 'year-invalid' | `rate-${NetRateError}` | 'reference-too-long';

/** `null` si le panneau d'un taux peut partir ; sinon la première cause de refus. */
export function validateNetRateForm(f: {
	year: NumberInputValue;
	rate: NumberInputValue;
	afcReference: string;
}): NetRateFormError | null {
	const annee = decimalOf(f.year);
	if (!/^\d{4}$/.test(annee) || Number(annee) < 1000) return 'year-invalid';
	const taux = validateNetRateInput(f.rate);
	if (taux) return `rate-${taux}`;
	if ([...f.afcReference.trim()].length > AFC_REFERENCE_MAX_LEN) return 'reference-too-long';
	return null;
}
