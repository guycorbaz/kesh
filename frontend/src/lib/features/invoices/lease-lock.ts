/**
 * Le brouillon d'une facture de loyer (Story 80-5c, AC-14) : ce que l'écran éteint, d'après ce que le
 * serveur refuse (`champ_verrouille`, `LEASE_INVOICE_FIELD_LOCKED`). Tout vient de la fiche de bail,
 * sauf la désignation et le prix des lignes ; une ligne enregistrée **sans** code TVA peut en recevoir
 * un.
 */
import type { InvoiceResponse } from './invoices.types';
import type { LigneFormulaire } from './invoice-lines';

export interface Verrous {
	/**
	 * L'en-tête, l'ajout, le retrait et l'ordre des lignes, et sur chaque ligne la quantité, le taux et
	 * le compte.
	 */
	facture: boolean;
	/** Le code TVA de la ligne : verrouillé s'il était enregistré. */
	code: boolean;
}

/** Les verrous d'un brouillon, et ceux de sa ligne si elle est donnée. */
export function champsVerrouilles(
	invoice: Pick<InvoiceResponse, 'leaseId'> | null | undefined,
	ligne?: Pick<LigneFormulaire, '_codeSource'>
): Verrous {
	const facture = (invoice?.leaseId ?? null) !== null;
	return { facture, code: facture && ligne?._codeSource === 'read' };
}
