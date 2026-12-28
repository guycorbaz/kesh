/**
 * Le PDF d'origine d'une facture à l'écran — Story 115-2b (#1609) : ce que la page montre et offre, d'après la
 * facture et le `410` reçu au téléchargement.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { OriginalPdfGesture } from './OriginalPdfDialog.svelte';
import type { InvoiceResponse } from './invoices.types';

type PdfFields = Pick<InvoiceResponse, 'status' | 'pdfOrigin' | 'pdfFrozenAt' | 'emailedAt' | 'external'>;

export interface OriginalPdfState {
	/** Émise hors de Kesh : Kesh ne produit jamais son PDF. */
	external: boolean;
	/** `external`, sans son PDF : une correction l'a détaché. */
	missing: boolean;
	canDownload: boolean;
	/** Les gestes offerts à qui gère les factures. */
	gestures: OriginalPdfGesture[];
}

/** `gone` : le dernier téléchargement a rendu `410 INVOICE_PDF_GONE`. */
export function originalPdfState(invoice: PdfFields, gone: boolean): OriginalPdfState {
	const external = invoice.pdfOrigin === 'external';
	const present = !!invoice.pdfFrozenAt;
	const gestures: OriginalPdfGesture[] = [];
	if (invoice.status === 'validated' || invoice.status === 'cancelled') {
		// Envoyé par Kesh, un PDF ne se change plus ; un original perdu se rend, lui, toujours.
		if (!invoice.emailedAt) gestures.push(present ? 'replace' : 'attach');
		if (external && present && gone) gestures.push('reattach');
	} else if (invoice.external && !present) {
		// Story 115-4 : un brouillon créé comme émis ailleurs reçoit son original avant la validation. `pdfOrigin` ne
		// suffit pas : un brouillon de Kesh dont l'original s'est détaché le porte aussi.
		gestures.push('attach');
	}
	return {
		external,
		missing: external && !present,
		canDownload: external ? present : invoice.status === 'validated' || (invoice.status === 'cancelled' && present),
		gestures,
	};
}

export function originalPdfGestureLabel(gesture: OriginalPdfGesture): string {
	if (gesture === 'attach') return i18nMsg('invoices-original-pdf-attach', 'Joindre le PDF d’origine');
	if (gesture === 'replace') return i18nMsg('invoices-original-pdf-replace', 'Remplacer par le PDF d’origine');
	return i18nMsg('invoices-original-pdf-reattach', 'Joindre de nouveau le PDF d’origine');
}
