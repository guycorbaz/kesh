/**
 * Story 82-4b — client des routes de l'appariement (Story 82-4a). La société vient de la
 * session : aucun identifiant de société ne part (AC-9).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import { DELAI_DU_LOT_MS } from './vat-recoding.api';
import type { CorpsAppariement, PageAppariement, ReponseAppariement, RequeteAppariement } from './vat-pairing.types';

/** L'adresse de `GET /vat-recoding/pairings` pour ces paramètres. */
export function adresseDesAppariements(q: RequeteAppariement): string {
	const p = new URLSearchParams({ from: q.from, to: q.to });
	if (q.cursor) p.set('cursor', q.cursor);
	if (q.limit !== undefined) p.set('limit', String(q.limit));
	return `/api/v1/vat-recoding/pairings?${p.toString()}`;
}

/** Une page d'écritures à lignes de TVA sans code, avec les paires proposées et les raisons. */
export function listVatPairings(q: RequeteAppariement): Promise<PageAppariement> {
	return apiClient.get<PageAppariement>(adresseDesAppariements(q));
}

/**
 * Un lot d'appariement (`{ accepted, failed }`) : même délai que le lot du recodage, jamais
 * rejoué par le client (`retry: false`) ; un délai dépassé reste une « réponse perdue ».
 */
export function applyVatPairings(corps: CorpsAppariement): Promise<ReponseAppariement> {
	return apiClient.post<ReponseAppariement>('/api/v1/vat-recoding/pairings/apply', corps, {
		timeoutMs: DELAI_DU_LOT_MS,
		retry: false,
	});
}
