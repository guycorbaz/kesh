/**
 * Story 87-1b — les règles d'affichage des écrans du mode « contre-prestations reçues »,
 * fonctions pures (testées sans rendu).
 *
 * - `statutRetenu` : le statut TVA lu par un `VatEntry`, retenu seulement s'il est celui de la
 *   date demandée (même garde que le `statusNow` des formulaires de 85-4b et 85-7b : pendant une
 *   lecture, ou après un échec, `VatEntry.status` garde la date d'avant).
 * - `afficheMentionRecu` : le prédicat de la mention des pièces (AC-5).
 * - `estRefusCompteDiffere` : les deux refus de validation de 87-1a qu'accompagnent les liens
 *   vers le plan comptable et les réglages (AC-8).
 *
 * ⚠️ Aucune règle de choix du compte différé n'est recopiée ici (registre C-0-3) : l'état
 * (`ok`, `missing`, `ambiguous`) est celui du serveur.
 */

import type { VatStatusResponse } from './vat-settings.types';

/** La pièce dont la mention parle. */
export type PieceRecu = 'sale' | 'credit_note' | 'purchase';

/** Les deux refus de validation d'une pièce d'une année en reçu (87-1a, AC-12). */
export const CODES_REFUS_COMPTE_DIFFERE: readonly string[] = [
	'VAT_DEFERRED_ACCOUNT_MISSING',
	'VAT_DEFERRED_ACCOUNT_AMBIGUOUS',
];

/** Vrai pour les deux seuls codes qui appellent les liens de remède (AC-8). */
export function estRefusCompteDiffere(code: string | null | undefined): boolean {
	return typeof code === 'string' && CODES_REFUS_COMPTE_DIFFERE.includes(code);
}

/**
 * Le statut de `date`, s'il est reçu : `null` tant qu'aucune réponse de cette date n'est
 * arrivée, après un échec, ou pour une date absente.
 */
export function statutRetenu(
	state: 'pending' | 'ok' | 'error',
	status: VatStatusResponse | null,
	date: string | null | undefined,
): VatStatusResponse | null {
	if (!date || state !== 'ok' || status === null || status.date !== date) return null;
	return status;
}

/**
 * La mention s'affiche seulement si la date est assujettie et son année réglée en reçu.
 *
 * Pour une facture fournisseur (`purchase`), seulement en **méthode effective** : en TDFN ou
 * au taux forfaitaire, aucun impôt préalable ne se déduit (passe ciblée de l'étape 0, L-2) ;
 * pour une vente ou un avoir, la mention vaut pour le mode, quelle que soit la méthode (D-7).
 */
export function afficheMentionRecu(
	status: VatStatusResponse | null | undefined,
	piece: PieceRecu = 'sale',
): boolean {
	if (!status || status.subject !== true) return false;
	const setting = status.setting;
	if (!setting || setting.consideration !== 'received') return false;
	if (piece === 'purchase' && setting.method !== 'effective') return false;
	return true;
}
