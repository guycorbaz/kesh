/**
 * Correctif 1828 (D5) — la facture relue contre la saisie que le formulaire vient d'envoyer.
 *
 * La comparaison porte sur les seuls champs que le corps du `PUT` fixe, **sous la forme que le serveur range**
 * (`routes/invoices.rs`). Une valeur illisible est « différente » : le doute ne dit jamais « déjà enregistrée ».
 * L'article d'une ligne (`productId`) n'est pas relu par l'API : il ne se compare pas.
 */
import { sameDecimal, trimmedOrNull } from '$lib/features/supplier-invoices/supplier-invoice-form';
import type {
	CreateInvoiceLineRequest,
	InvoiceLineResponse,
	InvoiceResponse,
	UpdateInvoiceRequest,
} from './invoices.types';

/** Un champ qui diffère ; pour les lignes, leurs rangs (dès 1), ou `null` si leur nombre diffère. */
export type InvoiceDifference =
	| { field: 'contact' | 'date' | 'dueDate' | 'paymentTerms' | 'reverseCharge' | 'project' }
	| { field: 'lines'; ranks: number[] | null };

/** Un texte rangé comme le serveur : rogné, en NFC, vide ⇔ `null` (`normalize_optional`). */
const asStored = (raw: string | null | undefined) => trimmedOrNull(raw)?.normalize('NFC') ?? null;

/** Deux décimaux présents et égaux en valeur. */
const sameAmount = (a: string | null | undefined, b: string | null | undefined) =>
	trimmedOrNull(a) !== null && sameDecimal(a, b);

function sameLine(stored: InvoiceLineResponse, sent: CreateInvoiceLineRequest): boolean {
	// Un type absent d'une réponse ancienne vaut `priced`.
	if ((stored.lineType ?? 'priced') !== sent.lineType) return false;
	if (asStored(stored.description) !== asStored(sent.description)) return false;
	if (sent.lineType !== 'priced') return true;
	return (
		sameAmount(stored.quantity, sent.quantity) &&
		sameAmount(stored.unitPrice, sent.unitPrice) &&
		sameAmount(stored.vatRate, sent.vatRate) &&
		(stored.vatCodeId ?? null) === (sent.vatCodeId ?? null) &&
		(stored.revenueAccountId ?? null) === (sent.revenueAccountId ?? null) &&
		(stored.priceType ?? 'net') === (sent.priceType ?? 'net')
	);
}

/** Les champs qui diffèrent, dans l'ordre du formulaire ; liste vide : la facture porte déjà la saisie. */
export function invoiceDifferences(stored: InvoiceResponse, sent: UpdateInvoiceRequest): InvoiceDifference[] {
	const out: InvoiceDifference[] = [];
	if (stored.contactId !== sent.contactId) out.push({ field: 'contact' });
	if (stored.date !== sent.date) out.push({ field: 'date' });
	// Une échéance laissée vide se range à la date de la facture.
	if (stored.dueDate !== (sent.dueDate || sent.date)) out.push({ field: 'dueDate' });
	if (asStored(stored.paymentTerms) !== asStored(sent.paymentTerms)) out.push({ field: 'paymentTerms' });
	// `null` (suivre la proposition) est une valeur rangée telle quelle, jamais l'égale de vrai ou de faux.
	if ((stored.reverseCharge ?? null) !== sent.reverseCharge) out.push({ field: 'reverseCharge' });
	if ((stored.projectId ?? null) !== (sent.projectId ?? null)) out.push({ field: 'project' });

	const lines = [...stored.lines].sort((a, b) => a.position - b.position);
	if (lines.length !== sent.lines.length) {
		out.push({ field: 'lines', ranks: null });
	} else {
		const ranks = lines.flatMap((line, i) => (sameLine(line, sent.lines[i]) ? [] : [i + 1]));
		if (ranks.length > 0) out.push({ field: 'lines', ranks });
	}
	return out;
}
