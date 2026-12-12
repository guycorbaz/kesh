/**
 * Le ton de la pastille d'état d'un décompte de TVA (fusion de la v0.26.0 dans l'Epic 84 :
 * la pastille commune de la Story 98-1 remplace celle faite à la main de 84-3b).
 */
import type { StatusTone } from '$lib/components/ui/status-badge';
import type { VatReturnStatus } from './vat-returns.types';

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
