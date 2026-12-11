/** Le ton de la pastille d'état de paiement d'une facture (Story 98-2, #1972). */
import type { StatusTone } from '$lib/components/ui/status-badge';
import type { PaymentStatus } from './invoice-helpers';

/** Un état ajouté au type sans ton ici ne compile pas. */
export const PAYMENT_STATUS_TONES: Record<PaymentStatus, StatusTone> = {
	paid: 'success',
	unpaid: 'neutral',
	overdue: 'warning',
	partial: 'info',
};
