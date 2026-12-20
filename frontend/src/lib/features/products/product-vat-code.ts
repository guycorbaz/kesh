/**
 * Story 85-4b (AC-12) — le **code TVA de l'article** à l'écran, en fonctions pures : le taux que
 * le code impose au jour de Zurich, et la valeur de `vatCodeId` qui part.
 *
 * Le code **décide** du taux (85-4a, AC-1, C-4a-1) : un code posé met le champ *Taux* en lecture,
 * au taux du code à la date de la liste (`atDate.rate`, `0` pour un code sans catégorie —
 * exportation, hors champ) ; le serveur le recalcule de même. **Exception** (85-4a AC-1 (b)) : la
 * catégorie du code n'a aucun taux actif ce jour (`rateCategory` posée, `atDate.rate` nul) — le
 * champ reste saisissable, et la garde du taux désactivé (89-7) s'y applique inchangée.
 */

import Big from 'big.js';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

/**
 * Le champ *Taux* de l'article selon son code :
 * - `libre` : aucun code — le champ d'avant ;
 * - `du-code` : le taux du code au jour (`taux`, deux décimales), en lecture ;
 * - `sans-taux` : la catégorie du code n'a aucun taux ce jour — saisissable ;
 * - `inconnu` : code absent de la liste (liste en vol ou en échec) — le taux de l'article reste,
 *   en lecture ; le serveur le recalcule.
 */
export type TauxDeLArticle =
	| { etat: 'libre' }
	| { etat: 'du-code'; taux: string }
	| { etat: 'sans-taux' }
	| { etat: 'inconnu' };

/** Le taux que le code `codeId` impose à l'article, d'après la liste datée `codes`. */
export function tauxDuCodeDeLArticle(codeId: number | null, codes: readonly VatCodeResponse[]): TauxDeLArticle {
	if (codeId === null) return { etat: 'libre' };
	const code = codes.find((c) => c.id === codeId);
	if (!code || !code.atDate) return { etat: 'inconnu' };
	const taux = code.atDate.rate;
	if (taux === null && code.rateCategory !== null) return { etat: 'sans-taux' };
	return { etat: 'du-code', taux: new Big(taux ?? '0').toFixed(2) };
}

/**
 * La valeur de `vatCodeId` qui part (`PUT` en remplacement complet, 85-4a AC-1) : celle du champ
 * s'il est rendu ; sinon (société non inscrite sans code porté, codes ou réglages en vol ou en
 * échec) la **valeur enregistrée** de l'article (`null` à la création) — jamais `null` par défaut,
 * ce qui effacerait le code.
 */
export function vatCodeIdAEnvoyer(champRendu: boolean, choisi: number | null, enregistre: number | null): number | null {
	return champRendu ? choisi : enregistre;
}
