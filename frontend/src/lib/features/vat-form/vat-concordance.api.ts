/**
 * Story 83-3b (AC-1) — client API de la section *Concordance* (tous rôles) :
 * `GET /api/v1/vat-periods/{year}/{period}/concordance`, qui écrit une trace
 * `report.generated` (`report_type` `vat-concordance`) : la section ne la relit qu'au
 * changement de période.
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type { VatConcordance } from './vat-concordance.types';

/** La concordance d'une période. */
export function getVatConcordance(year: number, period: number): Promise<VatConcordance> {
	return apiClient.get<VatConcordance>(`/api/v1/vat-periods/${year}/${period}/concordance`);
}
