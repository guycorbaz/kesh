/**
 * Story 82-3c — client des routes du recodage (Story 82-3b). La société vient de la session :
 * aucun identifiant de société ne part (AC-11).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type { CorpsApplication, PageRecodage, ReponseApplication, RequeteLignes } from './vat-recoding.types';

/**
 * Délai d'un lot : un lot de 200 écritures peut dépasser les 30 s du client sans que le
 * serveur s'arrête (Dev Notes, *Délai du lot*). Le client ne rejoue jamais un `POST`, et
 * `retry: false` le dit ; un délai dépassé reste une « réponse perdue » (AC-6).
 */
export const DELAI_DU_LOT_MS = 120_000;

/** L'adresse de `GET /vat-recoding/lines` pour ces paramètres. */
export function adresseDesLignes(q: RequeteLignes): string {
	const p = new URLSearchParams({ from: q.from, to: q.to });
	if (q.accountIds && q.accountIds.length > 0) p.set('accountIds', q.accountIds.join(','));
	if (q.cursor) p.set('cursor', q.cursor);
	if (q.limit !== undefined) p.set('limit', String(q.limit));
	return `/api/v1/vat-recoding/lines?${p.toString()}`;
}

/** Une page de lignes sans code, avec les propositions et les verdicts. */
export function listRecodingLines(q: RequeteLignes): Promise<PageRecodage> {
	return apiClient.get<PageRecodage>(adresseDesLignes(q));
}

/** Un lot du recodage (`{ accepted, failed }`). */
export function applyRecoding(corps: CorpsApplication): Promise<ReponseApplication> {
	return apiClient.post<ReponseApplication>('/api/v1/vat-recoding/apply', corps, {
		timeoutMs: DELAI_DU_LOT_MS,
		retry: false,
	});
}
