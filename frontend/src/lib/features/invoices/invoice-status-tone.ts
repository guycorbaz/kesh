/** Le ton de la pastille d'état d'une facture (Story 98-1, #1970). */
import type { StatusTone } from '$lib/components/ui/status-badge';
import type { InvoiceStatus } from './invoices.types';

/** Un état ajouté au type sans ton ici ne compile pas. */
const TONES: Record<InvoiceStatus, StatusTone> = {
	draft: 'neutral',
	validated: 'info',
	cancelled: 'danger',
};

/** Le ton d'un état ; `neutral` pour une valeur que l'interface ne connaît pas. */
export function invoiceStatusTone(status: string): StatusTone {
	return Object.hasOwn(TONES, status) ? TONES[status as InvoiceStatus] : 'neutral';
}
