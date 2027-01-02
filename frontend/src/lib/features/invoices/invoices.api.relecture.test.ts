// Correctif 1828 (D4 bis) — `getInvoice` transmet les options d'appel ; sans option, l'appel d'avant.
import { beforeEach, expect, it, vi } from 'vitest';

const get = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { get } }));

import { getInvoice } from './invoices.api';

beforeEach(() => get.mockReset().mockResolvedValue({ id: 7 }));

it('`{ retry: false }` parvient au client ; absent, rien n’est ajouté', async () => {
	await getInvoice(7, { retry: false });
	await getInvoice(7);
	expect(get.mock.calls[0]).toEqual(['/api/v1/invoices/7', { retry: false }]);
	expect(get.mock.calls[1][1]).toBeUndefined();
});
