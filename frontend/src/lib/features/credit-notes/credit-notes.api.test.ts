// #1742 — le lecteur du PDF d'un avoir, défini une fois (hors des rapports).
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { getBlob: vi.fn() } }));

import { apiClient } from '$lib/shared/utils/api-client';
import { fetchCreditNotePdf } from './credit-notes.api';

describe('credit-notes.api — le PDF d’un avoir (#1742)', () => {
	it('fetchCreditNotePdf lit GET /api/v1/credit-notes/{id}/pdf en Blob', async () => {
		const getBlob = apiClient.getBlob as ReturnType<typeof vi.fn>;
		getBlob.mockResolvedValue(new Response('%PDF'));
		expect((await fetchCreditNotePdf(3)).size).toBe(4);
		expect(getBlob).toHaveBeenLastCalledWith('/api/v1/credit-notes/3/pdf');
	});
});
