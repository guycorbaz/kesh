/**
 * Story 85-4b (AC-4, AC-5, C-4b-11) — le code TVA d'une ligne de facture à l'écran, en fonctions
 * pures : ce que fait l'écran d'une proposition reçue (`GET /vat-codes/proposal?context=
 * sale_document`), et le taux d'une ligne codée à la date de la facture.
 *
 * - **Compatibilité** (C-4b-11, symétrique de C-4a-17 au serveur) : une proposition se **place**
 *   si le taux du code à la date (`atDate.rate`, `0` sans catégorie) égale le taux de la ligne, ou
 *   si sa catégorie n'a aucun taux à cette date ; sinon elle reste **non posée**, montrée sous la
 *   ligne avec « Appliquer ». Une proposition ne change jamais d'elle-même le montant saisi.
 * - Le rang « article » (ou son équivalent pour la méthode, 85-4a C-4a-9 révisé) arrive sous la
 *   source `article` : l'écran le place tel quel, **sans comparer au code de l'article** ni
 *   chercher une équivalence ; la condition de taux vaut comme pour tout code proposé.
 */

import Big from 'big.js';
import { tauxDuCodeDeLArticle } from '$lib/features/products/product-vat-code';
import type { ProvenanceDuCode } from '$lib/features/vat-codes/vat-code-select';
import type { VatCodeProposal, VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';

/** Ce que l'écran fait d'une réponse de proposition. */
export type DecisionDeProposition =
	| { genre: 'placer'; vatCodeId: number; provenance: Exclude<ProvenanceDuCode, null> }
	| { genre: 'non-posee'; vatCodeId: number; rate: string }
	| { genre: 'aucune' };

/** Deux taux décimaux égaux en valeur (`8.1` = `8.10`) ; illisible : faux. */
function memeTaux(a: string, b: string): boolean {
	try {
		return new Big(a).eq(new Big(b));
	} catch {
		return false;
	}
}

/**
 * La décision pour une réponse de proposition (`null` sur un échec) et le taux de la ligne.
 * Un code proposé absent de la liste datée (liste périmée) ne se place pas : `aucune`.
 */
export function decisionDeProposition(
	r: VatCodeProposal | null,
	codes: readonly VatCodeResponse[],
	tauxDeLaLigne: string,
): DecisionDeProposition {
	if (!r || r.vatCodeId === null || r.source === null) return { genre: 'aucune' };
	const taux = tauxDuCodeDeLArticle(r.vatCodeId, codes);
	if (taux.etat === 'sans-taux') return { genre: 'placer', vatCodeId: r.vatCodeId, provenance: r.source };
	if (taux.etat !== 'du-code') return { genre: 'aucune' };
	if (memeTaux(taux.taux, tauxDeLaLigne)) return { genre: 'placer', vatCodeId: r.vatCodeId, provenance: r.source };
	return { genre: 'non-posee', vatCodeId: r.vatCodeId, rate: taux.taux };
}

/**
 * Le taux d'une ligne codée à la date de la facture (AC-5) : `du-code` (en lecture, le taux du
 * code), `sans-taux` (catégorie sans taux à la date : saisissable), `inconnu` (liste non chargée :
 * le taux de la ligne reste, en lecture), `libre` (aucun code : le champ d'avant).
 */
export { tauxDuCodeDeLArticle as tauxDuCodeALaDate };
