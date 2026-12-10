// Story 83-3b (AC-1, AC-13) — le client de la concordance : URL, année, période.
import { describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ get: vi.fn() }));
vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { get: m.get } }));

import { getVatConcordance } from './vat-concordance.api';

describe('getVatConcordance', () => {
	it('lit GET /api/v1/vat-periods/{year}/{period}/concordance', async () => {
		m.get.mockResolvedValue({ status: 'balanced' });
		await expect(getVatConcordance(2024, 3)).resolves.toEqual({ status: 'balanced' });
		expect(m.get).toHaveBeenCalledWith('/api/v1/vat-periods/2024/3/concordance');
	});
});
