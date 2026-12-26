/**
 * Story 87-6c (AC-4, AC-11, C-6c-6) — **une seule règle** pour ce que les deux écrans d'un
 * dé-rapprochement (le détail d'un import bancaire et la fiche de la facture client) montrent de
 * ses avertissements (`warnings` de `POST …/transactions/{id}/cancel`, tableau vide si rien).
 *
 * - **Unitaire** (un règlement client ou fournisseur) : les avertissements sont aussi **retenus**
 *   sous la clé de la pièce (`clePiece`), que sa fiche prend à l'ouverture.
 * - **Groupe** (`grouped_settlement`) : un total par côté pour l'écriture du groupe, sans
 *   répartition par pièce (un prorata serait deviné) ; les pièces du groupe sont listées sous
 *   l'avertissement, et **aucune fiche ne le retient**.
 * - **Le côté** (AC-11) se nomme quand l'avertissement concerne une facture fournisseur :
 *   `supplier_settlement`, ou un groupe dont les pièces sont des factures fournisseur.
 */
import type { DocumentWarning } from '$lib/features/invoices/invoice-warnings';
import { clePiece, retenir } from '$lib/features/invoices/invoice-warnings.svelte';
import type { CancelReconciliationResponse, GroupedPieceRef } from './reconciliation.types';

/** Ce qu'un écran montre après un dé-rapprochement. */
export interface AvertissementsDuDerapprochement {
	warnings: DocumentWarning[];
	/** `supplier-invoice` quand l'avertissement concerne une facture fournisseur (le côté se nomme). */
	piece?: 'supplier-invoice';
	/** Les pièces d'un groupe, listées sous l'avertissement ; vide hors groupe ou sans avertissement. */
	pieces: GroupedPieceRef[];
}

/**
 * Lit les avertissements d'un dé-rapprochement et, pour un règlement unitaire, les retient sous la
 * clé de sa pièce. Une réponse sans `warnings` (serveur antérieur) n'avertit de rien.
 */
export function avertissementsDuDerapprochement(
	result: CancelReconciliationResponse | null | undefined,
): AvertissementsDuDerapprochement {
	const warnings = result?.warnings ?? [];
	const groupe = result?.kind === 'grouped_settlement';
	const pieces = groupe ? (result?.cancelledInvoices ?? []) : [];
	const fournisseur =
		result?.kind === 'supplier_settlement' || pieces.some((p) => p.kind === 'supplier_invoice');
	if (!groupe && warnings.length > 0) {
		if (result?.supplierInvoiceId != null) retenir(clePiece('supplier-invoice', result.supplierInvoiceId), warnings);
		else if (result?.invoiceId != null) retenir(clePiece('invoice', result.invoiceId), warnings);
	}
	return {
		warnings,
		piece: fournisseur ? 'supplier-invoice' : undefined,
		pieces: warnings.length > 0 ? pieces : [],
	};
}
