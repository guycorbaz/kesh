/**
 * Story 87-3b (AC-2, C-3b-10) — l'état d'affichage de la transition, fonction pure.
 *
 * `posted` l'emporte sur `reason` : une transition active reste visible, avec un signal, quand le
 * mode a été changé de nouveau depuis ; sinon `reason` dit pourquoi rien ne se propose ; sinon la
 * proposition. Une vue sans aucun des trois, contraire au contrat, rend `invalid`.
 */
import type { VatModeTransition } from './vat-mode-transition.types';

export type EtatDeLaTransition = 'posted' | 'not_applicable' | 'proposed' | 'invalid';

export function etatDeLaTransition(vue: VatModeTransition): EtatDeLaTransition {
	if (vue.posted) return 'posted';
	if (vue.reason !== null && vue.reason !== undefined) return 'not_applicable';
	if (vue.proposal) return 'proposed';
	return 'invalid';
}

/** Vrai si la transition est proposée avec au moins une pièce à corriger (signal de l'AC-10). */
export function aCorrigerSansEtrePassee(vue: VatModeTransition): boolean {
	return etatDeLaTransition(vue) === 'proposed' && (vue.proposal?.pieces.length ?? 0) > 0;
}
