/**
 * Story 99-4 (#1984) — règles pures du filtre de paiement de la liste des
 * factures clients : lecture de l'adresse, cohérence Statut / Paiement, options
 * permises. Aucun calcul de paiement ni de retard ici : le serveur seul le fait
 * (`push_where_clauses` du dépôt).
 *
 * Une facture brouillon ou annulée n'a pas de paiement : « Brouillon + Payées »
 * ne désigne rien. Le serveur refuse cette combinaison (400) ; l'écran ne
 * l'envoie jamais.
 */
import type { InvoiceStatus, PaymentStatusFilter } from './invoices.types';

/** Les quatre choix de paiement, dans l'ordre de l'écran. */
export const PAYMENT_FILTERS: PaymentStatusFilter[] = ['all', 'unpaid', 'overdue', 'paid'];

/** Un statut qui n'a pas de paiement. */
function sansPaiement(status: InvoiceStatus | ''): boolean {
	return status === 'draft' || status === 'cancelled';
}

/**
 * Lit le paramètre `paymentStatus` d'une adresse : une valeur inconnue (`bogus`,
 * `PAID`, vide) ou absente donne `all`.
 */
export function parsePaymentParam(raw: string | null): PaymentStatusFilter {
	return (PAYMENT_FILTERS as string[]).includes(raw ?? '') ? (raw as PaymentStatusFilter) : 'all';
}

/**
 * Le statut et le paiement qu'on peut envoyer ensemble : quand le paiement n'est
 * pas `all` et que le statut est `draft` ou `cancelled`, **le paiement l'emporte**
 * (même règle que le dépôt) et le statut retombe sur « Tous les statuts ».
 */
export function reconcileStatusAndPayment(
	status: InvoiceStatus | '',
	payment: PaymentStatusFilter,
): { status: InvoiceStatus | ''; payment: PaymentStatusFilter } {
	if (payment !== 'all' && sansPaiement(status)) return { status: '', payment };
	return { status, payment };
}

/** L'option de statut est-elle permise avec ce paiement ? */
export function statusOptionAllowed(option: InvoiceStatus | '', payment: PaymentStatusFilter): boolean {
	return payment === 'all' || !sansPaiement(option);
}

/** L'option de paiement est-elle permise avec ce statut ? */
export function paymentOptionAllowed(option: PaymentStatusFilter, status: InvoiceStatus | ''): boolean {
	return option === 'all' || !sansPaiement(status);
}
