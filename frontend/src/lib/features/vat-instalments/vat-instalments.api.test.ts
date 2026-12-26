// Story 87-5b (T-4) — client de `/api/v1/vat-instalments` : URL, méthodes, `{ retry: false }` sur les gestes.

import { beforeEach, describe, expect, it, vi } from 'vitest';

const c = vi.hoisted(() => ({ get: vi.fn(), post: vi.fn(), put: vi.fn(), delete: vi.fn() }));
vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: c }));

import { createVatInstalment, deleteVatInstalment, listVatInstalments, updateVatInstalment } from './vat-instalments.api';

beforeEach(() => {
	for (const f of Object.values(c)) f.mockReset().mockResolvedValue({});
});

describe('vat-instalments.api', () => {
	it('lecture : GET ?year=', async () => {
		await listVatInstalments(2027);
		expect(c.get).toHaveBeenCalledWith('/api/v1/vat-instalments?year=2027');
	});

	it('saisie : POST, retry: false', async () => {
		const body = { year: 2027, sequence: 1, dueDate: '2027-05-30', amount: '1500', rfReference: null, note: null };
		await createVatInstalment(body);
		expect(c.post).toHaveBeenCalledWith('/api/v1/vat-instalments', body, { retry: false });
	});

	it('modification : PUT /{id}, retry: false', async () => {
		const body = { version: 2, dueDate: '2027-05-30', amount: '1500', rfReference: null, note: 'n' };
		await updateVatInstalment(7, body);
		expect(c.put).toHaveBeenCalledWith('/api/v1/vat-instalments/7', body, { retry: false });
	});

	it('suppression : DELETE /{id} avec { version }, retry: false', async () => {
		await deleteVatInstalment(7, 4);
		expect(c.delete).toHaveBeenCalledWith('/api/v1/vat-instalments/7', { version: 4 }, { retry: false });
	});
});
