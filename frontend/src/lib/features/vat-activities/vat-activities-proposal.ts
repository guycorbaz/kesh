/**
 * Story 86-2 (C-2-6, C-2-7, AC-8, AC-9) — la proposition des codes d'une activité, côté écran :
 * état initial des cases **lu du serveur** (`selected`, `codeTaken`), puis corps de la
 * confirmation. Fonctions pures ; rien n'est écrit avant le clic sur *Créer les codes cochés*.
 *
 * Les noms de code et de catégorie viennent du serveur : l'écran n'en écrit aucun.
 */

import type { CodeProposal, ConfirmCodesPayload, ProposedCode } from './vat-activities.types';

/** L'état d'un code proposé dans le panneau. */
export type EtatCode = {
	coche: boolean;
	/** Code court, modifiable. */
	code: string;
	/** Libellé, modifiable. */
	label: string;
	/** Une case par entrée de `equivalences`. */
	equivalences: boolean[];
	/** Une case par entrée de `reverseEquivalences`. */
	reverseEquivalences: boolean[];
};

export type EtatProposition = { codes: EtatCode[] };

/** Cases initiales : celles du serveur ; un code déjà pris reste décoché ; équivalences cochées. */
export function etatInitial(p: CodeProposal): EtatProposition {
	return {
		codes: p.codes.map((c) => ({
			coche: c.selected && !c.codeTaken,
			code: c.code,
			label: c.label,
			equivalences: c.equivalences.map(() => true),
			reverseEquivalences: c.reverseEquivalences.map(() => true),
		})),
	};
}

/** Un code proposé peut-il partir avec ce code court ? Non s'il est vide, ou pris et inchangé. */
export function codeEnvoyable(proposition: ProposedCode, codeSaisi: string): boolean {
	const code = codeSaisi.trim();
	if (code === '') return false;
	return !(proposition.codeTaken && code === proposition.code);
}

/** Les indices des codes qui partiront : cochés et envoyables. */
function retenus(p: CodeProposal, e: EtatProposition): number[] {
	return p.codes.flatMap((c, i) => (e.codes[i]?.coche && codeEnvoyable(c, e.codes[i].code) ? [i] : []));
}

/** Le nombre de codes qui partiront (le bouton se désactive à zéro). */
export function nombreCoches(p: CodeProposal, e: EtatProposition): number {
	return retenus(p, e).length;
}

/**
 * Le corps de `POST …/codes` : les seuls codes cochés, avec leurs noms éventuellement modifiés,
 * et les seules équivalences cochées **de ces codes** — celles d'un code décoché ne partent
 * jamais.
 */
export function corpsDeConfirmation(p: CodeProposal, e: EtatProposition): ConfirmCodesPayload {
	return {
		codes: retenus(p, e).map((i) => {
			const c = p.codes[i];
			const etat = e.codes[i];
			return {
				code: etat.code.trim(),
				label: etat.label.trim(),
				rateCategory: c.rateCategory,
				equivalences: c.equivalences.filter((_, j) => etat.equivalences[j]).map((q) => ({ ...q })),
				reverseEquivalences: c.reverseEquivalences
					.filter((_, j) => etat.reverseEquivalences[j])
					.map((q) => ({ ...q })),
			};
		}),
	};
}
