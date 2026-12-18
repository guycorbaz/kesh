// Story 84-3b (AC-1, AC-6) — le client de `/api/v1/vat-returns` : adresses, corps, `retry: false`
// sur les gestes qui écrivent, et le XML lu depuis le décompte (jamais depuis `/vat-periods/`),
// sous le nom du serveur, compte rendu décodé par la fonction de 83-5b.

import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({
	get: vi.fn(),
	post: vi.fn(),
	del: vi.fn(),
	getBlob: vi.fn(),
	trigger: vi.fn(),
}));

vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: { get: m.get, post: m.post, delete: m.del, getBlob: m.getBlob },
}));
vi.mock('$lib/shared/utils/download', async (orig) => ({
	...(await orig<typeof import('$lib/shared/utils/download')>()),
	triggerDownload: m.trigger,
}));

import {
	VAT_RETURN_XML_FALLBACK_FILENAME,
	createAnnualReconciliation,
	createVatReturn,
	getAnnualReconciliation,
	deleteVatReturn,
	downloadVatReturnXml,
	fileVatReturn,
	getVatReturn,
	listVatReturns,
	listVatReturnsOfPeriod,
	reopenVatReturn,
	createVatReturnCorrection,
} from './vat-returns.api';

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
});

function reponse(headers: Record<string, string>) {
	return { blob: async () => new Blob(['<x/>']), headers: new Headers(headers) };
}

describe('vat-returns.api', () => {
	it('lectures : liste de l’année et détail', async () => {
		m.get.mockResolvedValue({});
		await listVatReturns(2025);
		await getVatReturn(7);
		expect(m.get.mock.calls).toEqual([['/api/v1/vat-returns?year=2025'], ['/api/v1/vat-returns/7']]);
	});

	it('création : corps { year, period }, sans arrondi (C-3b-10), sans rejeu', async () => {
		await createVatReturn(2025, 4);
		expect(m.post).toHaveBeenCalledWith('/api/v1/vat-returns', { year: 2025, period: 4 }, { retry: false });
	});

	it('dépôt : sans accusé, puis avec `acknowledgeStale: true`', async () => {
		await fileVatReturn(7, 3, false);
		await fileVatReturn(7, 3, true);
		expect(m.post.mock.calls).toEqual([
			['/api/v1/vat-returns/7/file', { version: 3 }, { retry: false }],
			['/api/v1/vat-returns/7/file', { version: 3, acknowledgeStale: true }, { retry: false }],
		]);
	});

	it('Story 84-5 — concordance annuelle : lecture, création { year, period: 0, kind }, sans rejeu', async () => {
		m.get.mockResolvedValue({});
		await getAnnualReconciliation(2025);
		expect(m.get).toHaveBeenCalledWith('/api/v1/vat-returns/annual-reconciliation?year=2025');
		await createAnnualReconciliation(2025);
		expect(m.post).toHaveBeenCalledWith('/api/v1/vat-returns', { year: 2025, period: 0, kind: 'annual' }, { retry: false });
	});

	it('Story 84-5 — dépôt avec l’accusé d’irréversibilité, seul ou avec l’accusé du périmé', async () => {
		await fileVatReturn(30, 2, false, true);
		await fileVatReturn(30, 2, true, true);
		await fileVatReturn(30, 2, false, false);
		expect(m.post.mock.calls).toEqual([
			['/api/v1/vat-returns/30/file', { version: 2, acknowledgeIrreversible: true }, { retry: false }],
			['/api/v1/vat-returns/30/file', { version: 2, acknowledgeStale: true, acknowledgeIrreversible: true }, { retry: false }],
			['/api/v1/vat-returns/30/file', { version: 2 }, { retry: false }],
		]);
	});

	it('suppression : corps { version }', async () => {
		await deleteVatReturn(7, 2);
		expect(m.del).toHaveBeenCalledWith('/api/v1/vat-returns/7', { version: 2 });
	});

	it('XML : URL du décompte (jamais /vat-periods/), nom du serveur, compte rendu décodé', async () => {
		const rapport = { submissionType: 1, rounding: 'none', payableTax: '1', ledgerPayable: '1', warnings: [], notices: [], formWarnings: {}, matchesFiledSha256: false };
		m.getBlob.mockResolvedValue(
			reponse({
				'Content-Disposition': 'attachment; filename="decompte-tva-2025-T2.xml"',
				'Kesh-Vat-Xml-Report': encodeURIComponent(JSON.stringify(rapport)),
			}),
		);
		const r = await downloadVatReturnXml(8);
		expect(m.getBlob).toHaveBeenCalledWith('/api/v1/vat-returns/8/xml', { retry: false });
		expect(String(m.getBlob.mock.calls[0][0])).not.toContain('vat-periods');
		expect(m.trigger.mock.calls[0][1]).toBe('decompte-tva-2025-T2.xml');
		expect(r?.matchesFiledSha256).toBe(false);
	});

	it('XML : repli constant du nom si l’en-tête manque', async () => {
		m.getBlob.mockResolvedValue(reponse({}));
		const r = await downloadVatReturnXml(8);
		expect(m.trigger.mock.calls[0][1]).toBe(VAT_RETURN_XML_FALLBACK_FILENAME);
		expect(VAT_RETURN_XML_FALLBACK_FILENAME).toBe('kesh-vat-return.xml');
		expect(r).toBeNull();
	});

	// Story 84-4b (AC-3, AC-6, AC-12) — réouverture, rectificatif, versions d'une période.
	it('réouverture : corps { version, motif trimé }, jamais revision, sans rejeu', async () => {
		m.post.mockResolvedValue({});
		await reopenVatReturn(8, { version: 3, motif: '  Erreur de taux  ' });
		expect(m.post).toHaveBeenCalledWith('/api/v1/vat-returns/8/reopen', { version: 3, motif: 'Erreur de taux' }, { retry: false });
		expect(m.post.mock.calls[0][1]).not.toHaveProperty('revision');
	});

	it('rectificatif : corps { version }, sans rejeu ; versions d’une période', async () => {
		m.post.mockResolvedValue({});
		m.get.mockResolvedValue({});
		await createVatReturnCorrection(8, 4);
		expect(m.post).toHaveBeenCalledWith('/api/v1/vat-returns/8/corrections', { version: 4 }, { retry: false });
		await listVatReturnsOfPeriod(2025, 2);
		expect(m.get).toHaveBeenCalledWith('/api/v1/vat-returns?year=2025&period=2');
	});
});
