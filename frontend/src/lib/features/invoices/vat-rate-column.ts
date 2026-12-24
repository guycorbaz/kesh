/**
 * Story fix-2218 (#2218) — la colonne du taux TVA d'une facture et le taux par défaut d'une
 * ligne neuve, pour une société **hors inscription**.
 *
 * **Miroir** de la règle du serveur (`kesh_core::accounting::mentions_tva::colonne_tva_imprimee`,
 * qui décide de la colonne TVA du PDF) : l'API ne change pas, la fiche ne lit que le statut TVA
 * de la date et les taux des lignes (précédent : `proposeeParLeMiroir`, 85-6b2). Les taux se
 * comparent en valeur (`big.js`), jamais en chaîne (`8.1` = `8.10`).
 */

import Big from 'big.js';
import type { VatRegistrationState } from '$lib/features/vat-codes/vat-code-visibility';

/** Le taux, s'il est lisible et strictement positif. */
function estPositif(taux: string): boolean {
	try {
		return new Big(taux.trim()).gt(0);
	} catch {
		return false;
	}
}

/** Le taux est-il lisible et égal à `valeur` ? */
function vaut(taux: string, valeur: string): boolean {
	try {
		return new Big(taux.trim()).eq(valeur);
	} catch {
		return false;
	}
}

/**
 * La colonne *TVA %* s'affiche-t-elle ? `false` **seulement** si la société est hors inscription
 * (`not_registered`) et qu'aucun taux lisible n'est strictement positif. `registered` (une année
 * non réglée comprise), `pending` et `unknown` : `true` (comportement d'avant la story).
 *
 * @param registration l'inscription à la date de la facture
 * @param taux les taux des lignes chiffrées
 */
export function colonneTauxVisible(registration: VatRegistrationState, taux: string[]): boolean {
	if (registration !== 'not_registered') return true;
	return taux.some(estPositif);
}

/**
 * Le taux par défaut d'une **ligne libre neuve** d'une facture et d'un **article neuf** :
 * l'inscription est datée pour l'une (statut à la date de la facture), non datée pour l'autre
 * (« aucune inscription, de quelque période que ce soit », `registrationOf`).
 *
 * - Hors inscription (`not_registered`) : l'option de valeur 0, si la liste en a une.
 * - Sinon, ou sans option 0 (taux 0 désactivé à la date, Q3) : `'8.10'` s'il est dans la liste,
 *   sinon la première valeur ; liste vide : `'8.10'`.
 *
 * `pending` et `unknown` se traitent comme une société inscrite (défaut d'avant la story).
 * Cette fonction unifie l'ancienne règle double (`vatOptions[0]` à la création, `'8.10'` d'abord
 * au repli) sur celle du repli.
 *
 * @param options les valeurs des taux proposés (chaînes, `'8.10'`)
 * @param registration l'inscription (datée ou non selon l'appelant)
 */
export function tauxParDefautDeLigneNeuve(options: string[], registration: VatRegistrationState): string {
	if (registration === 'not_registered') {
		const zero = options.find((o) => vaut(o, '0'));
		if (zero !== undefined) return zero;
	}
	if (options.length === 0) return '8.10';
	return options.find((o) => vaut(o, '8.10')) ?? options[0];
}
