/**
 * Story 87-4 (AC-13) — client de `GET /api/v1/vat-calendar?year=` (lecture sans trace).
 */

import { apiClient } from '$lib/shared/utils/api-client';
import type { VatCalendar } from './vat-calendar.types';

/** L'échéancier de l'année. */
export function fetchVatCalendar(year: number): Promise<VatCalendar> {
	return apiClient.get<VatCalendar>(`/api/v1/vat-calendar?year=${year}`);
}
