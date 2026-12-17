/**
 * Le ton de la pastille d'état d'un décompte de TVA (fusion de la v0.26.0 dans l'Epic 84 :
 * la pastille commune de la Story 98-1 remplace celle faite à la main de 84-3b).
 */
import type { StatusTone } from '$lib/components/ui/status-badge';
import type { VatPaymentStatus, VatReturnStatus } from './vat-returns.types';

/** Un statut ajouté au type sans ton ici ne compile pas. */
const TONES: Record<VatReturnStatus, StatusTone> = {
	draft: 'neutral',
	filed: 'success',
	reopened: 'warning',
	superseded: 'neutral',
};

/** Le ton d'un statut ; `neutral` pour une valeur que l'interface ne connaît pas. */
export function vatReturnStatusTone(status: string): StatusTone {
	return Object.hasOwn(TONES, status) ? TONES[status as VatReturnStatus] : 'neutral';
}

/** Story tva4b-5 (AC-10) — le ton du statut de paiement servi ; un statut ajouté sans ton ne compile pas. */
const PAYMENT_TONES: Record<VatPaymentStatus, StatusTone> = {
	open: 'info',
	paid: 'success',
	overdue: 'danger',
	nothing_due: 'neutral',
};

/** Le ton d'un statut de paiement ; `neutral` pour une valeur que l'interface ne connaît pas. */
export function vatPaymentStatusTone(status: string): StatusTone {
	return Object.hasOwn(PAYMENT_TONES, status) ? PAYMENT_TONES[status as VatPaymentStatus] : 'neutral';
}
