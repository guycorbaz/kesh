/**
 * Le ton de la pastille d'état d'un bail (Story 80-1b, patron d'`invoice-status-tone.ts`).
 *
 * - à venir : `neutral` (pas encore en vigueur) ;
 * - en cours : `info` (en vigueur) ;
 * - terminé : `neutral` — un bail terminé n'est pas un succès, et `success` est réservé à
 *   « terminé (payée) » dans `status-badge/tones.ts` ;
 * - archivé : `neutral`.
 *
 * La couleur n'est jamais seule : le mot de l'état est écrit (`leaseStateLabel`).
 */
import type { StatusTone } from '$lib/components/ui/status-badge';
import type { LeaseState } from './leases.types';

/** Un état ajouté au type sans ton ici ne compile pas. */
const TONES: Record<LeaseState, StatusTone> = {
	upcoming: 'neutral',
	current: 'info',
	ended: 'neutral',
	archived: 'neutral'
};

/** Le ton d'un état ; `neutral` pour une valeur que l'interface ne connaît pas. */
export function leaseStateTone(state: string): StatusTone {
	return Object.hasOwn(TONES, state) ? TONES[state as LeaseState] : 'neutral';
}
