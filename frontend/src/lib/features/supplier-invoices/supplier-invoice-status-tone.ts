/** Le ton de la pastille d'état d'une facture fournisseur (Story 98-1, #1970). */
import type { StatusTone } from '$lib/components/ui/status-badge';
import type { SupplierInvoiceStatus } from './supplier-invoices.types';

/** Un état ajouté au type sans ton ici ne compile pas. `open` s'affiche « Validée ». */
const TONES: Record<SupplierInvoiceStatus, StatusTone> = {
	draft: 'neutral',
	open: 'info',
	paid: 'success',
	cancelled: 'danger',
};

/** Le ton d'un état ; `neutral` pour une valeur que l'interface ne connaît pas. */
export function supplierInvoiceStatusTone(status: string): StatusTone {
	return Object.hasOwn(TONES, status) ? TONES[status as SupplierInvoiceStatus] : 'neutral';
}
