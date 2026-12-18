/**
 * Story 84-3b (AC-1) — qui écrit un décompte de TVA (préparer, déposer, supprimer) : le Comptable
 * et l'Administrateur (84-3a AC-1). **Seule** condition d'écriture du dossier `vat-returns/`,
 * réemployée par 84-4b, 84-5 et 84-6b ; le serveur reste juge.
 */

import type { Role } from '$lib/shared/types/user';

/** Vrai si le rôle (`Role`, ou la chaîne de la session) peut préparer, déposer ou supprimer un décompte. */
export function canWriteVatReturns(role: Role | string | null | undefined): boolean {
	return role === 'Admin' || role === 'Comptable';
}
