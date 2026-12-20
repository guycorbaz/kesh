/**
 * Story 85-4b (AC-8, C-4b-5) — **le mécanisme d'avertissements de l'écran** : retenir les
 * avertissements d'une écriture le temps d'un passage de page.
 *
 * Les avertissements (`warnings`) ne sont rendus que par la réponse d'une écriture (85-4a AC-6) :
 * le formulaire de facture navigue vers la fiche après l'enregistrement (`goto`), et la validation
 * relit la facture par un `GET` — tous deux les perdraient. Le geste qui écrit les **retient** ici
 * sous la clé de sa pièce, la fiche les **prend** (une fois) et les affiche en bandeau
 * (`InvoiceWarnings.svelte`) tant qu'on ne quitte pas la page.
 *
 * Clés : `invoice:<id>` (facture client, ici), `credit-note:<id>` (avoir, 85-5),
 * `supplier-invoice:<id>` (facture fournisseur, 85-7b) — par `clePiece`.
 *
 * Limite écrite (C-4b-5) : un rechargement de la page les efface. Ils sont une information du
 * geste, non une donnée de la pièce.
 */

import type { DocumentWarning } from './invoice-warnings';

/** Les pièces dont un geste a retenu des avertissements. */
export type GenreDePiece = 'invoice' | 'credit-note' | 'supplier-invoice';

/** La clé d'une pièce : `invoice:12`, `credit-note:3`, `supplier-invoice:7`. */
export function clePiece(genre: GenreDePiece, id: number): string {
	return `${genre}:${id}`;
}

const retenus = new Map<string, DocumentWarning[]>();

/** Retient les avertissements d'une écriture sous `cle` ; une liste vide ou absente efface. */
export function retenir(cle: string, warnings: readonly DocumentWarning[] | null | undefined): void {
	if (warnings && warnings.length > 0) retenus.set(cle, [...warnings]);
	else retenus.delete(cle);
}

/** Prend (et efface) les avertissements retenus sous `cle` ; `[]` s'il n'y en a aucun. */
export function prendre(cle: string): DocumentWarning[] {
	const w = retenus.get(cle) ?? [];
	retenus.delete(cle);
	return w;
}
