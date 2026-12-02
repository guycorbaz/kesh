// Story v017-5 (#854, AC-6, T11) — le délai de l'import du dossier : l'écran attend cinq
// minutes (aligné sur le proxy documenté), sans rejeu, au lieu des 30 s par défaut.
import { describe, it, expect, vi, beforeEach } from 'vitest';

vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: { get: vi.fn(), post: vi.fn(), delete: vi.fn(), getBlob: vi.fn() },
}));

import { apiClient } from '$lib/shared/utils/api-client';
import {
	INBOX_IMPORT_TIMEOUT_MS,
	getImported,
	listImported,
	triggerInboxImport,
} from './imported-supplier-invoices.api';

const client = vi.mocked(apiClient);

// Story 48-12b (revue P2, P2-3) — la relecture de la complétion (E8) passe `{ retry: false }` :
// sans cette transmission, un `GET` coupé se rejouerait (~14 s) au lieu de rendre la main.
describe('listImported', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('transmet les options d’appel au client', async () => {
		client.get.mockResolvedValueOnce([]);
		await listImported('completed', { retry: false });
		expect(client.get).toHaveBeenCalledWith('/api/v1/imported-supplier-invoices?status=completed', {
			retry: false,
		});
	});

	it('sans options, le second argument reste indéfini', async () => {
		client.get.mockResolvedValueOnce([]);
		await listImported('to_complete');
		expect(client.get).toHaveBeenCalledWith(
			'/api/v1/imported-supplier-invoices?status=to_complete',
			undefined,
		);
	});
});

// Story 73-1b (#1404) — la lecture d'un document par identifiant : l'URL, les options
// d'appel transmises, et l'erreur propagée (aucun `catch` dans le client).
describe('getImported', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('lit le document par identifiant et transmet les options d’appel', async () => {
		client.get.mockResolvedValueOnce({ id: 7 });
		await getImported(7, { retry: false });
		expect(client.get).toHaveBeenCalledWith('/api/v1/imported-supplier-invoices/7', {
			retry: false,
		});
	});

	it('sans options, le second argument reste indéfini', async () => {
		client.get.mockResolvedValueOnce({ id: 7 });
		await getImported(7);
		expect(client.get).toHaveBeenCalledWith('/api/v1/imported-supplier-invoices/7', undefined);
	});

	it('propage un 404 tel quel', async () => {
		const err = { code: 'IMPORTED_INVOICE_NOT_FOUND', status: 404, message: 'x' };
		client.get.mockRejectedValueOnce(err);
		await expect(getImported(9)).rejects.toBe(err);
	});
});

describe('triggerInboxImport', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('attend cinq minutes', () => {
		expect(INBOX_IMPORT_TIMEOUT_MS).toBe(300_000);
	});

	it('passe le délai de cinq minutes et interdit le rejeu', async () => {
		client.post.mockResolvedValueOnce({ accepted: [], failed: [], warnings: [] });
		await triggerInboxImport();
		expect(client.post).toHaveBeenCalledWith(
			'/api/v1/inbox-import',
			{},
			{ timeoutMs: INBOX_IMPORT_TIMEOUT_MS, retry: false },
		);
	});
});
