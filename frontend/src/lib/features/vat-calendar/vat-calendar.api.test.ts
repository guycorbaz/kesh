// Story 87-4 (T-31) — le client de `GET /api/v1/vat-calendar`.

import { describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ get: vi.fn() }));
vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { get: m.get } }));

import { fetchVatCalendar } from './vat-calendar.api';
import { echeancier } from './vat-calendar.test-helper';

describe('fetchVatCalendar', () => {
	it('lit /api/v1/vat-calendar?year= et rend la réponse typée', async () => {
		const r = echeancier();
		m.get.mockResolvedValueOnce(r);
		const lu = await fetchVatCalendar(2027);
		expect(m.get).toHaveBeenCalledWith('/api/v1/vat-calendar?year=2027');
		expect(lu.periods[0].deadlineStatus).toBe('to_file');
		expect(lu).toBe(r);
	});
});
