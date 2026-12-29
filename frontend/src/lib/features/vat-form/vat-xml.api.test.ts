// Story 83-5b (AC-13) — le téléchargement du fichier XML : adresse selon la case, nom du serveur,
// `{ retry: false }`, compte rendu décodé (non ASCII compris).

import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ getBlob: vi.fn(), triggerDownload: vi.fn() }));

vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { getBlob: m.getBlob, get: vi.fn() } }));
vi.mock('$lib/shared/utils/download', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/download')>()),
	triggerDownload: m.triggerDownload,
}));

import {
	VAT_XML_FALLBACK_FILENAME,
	VAT_XML_REPORT_HEADER,
	decodeVatXmlReport,
	downloadVatXml,
	vatXmlUrl,
	type VatXmlReport,
} from './vat-xml.api';

const compteRendu: VatXmlReport = {
	submissionType: 2,
	rounding: 'cent',
	payableTax: '-12.30',
	ledgerPayable: '-12.31',
	warnings: [{ code: 'TVA-0003', message: 'Période « été » inhabituelle — œ', params: { from: '2025-04-15' } }],
	notices: [{ code: 'PORTAL_500_510_FALSE_DIFFERENCE', message: 'Le portail…', params: {} }],
	formWarnings: { VAT_FORM_CORRECTION_NEGATIVE: 2 },
};

function reponse(headers: Record<string, string>): Response {
	return new Response('<xml/>', { headers });
}

beforeEach(() => {
	m.getBlob.mockReset();
	m.triggerDownload.mockReset();
});

describe('vatXmlUrl', () => {
	it('type 1 sans la case, type 2 avec', () => {
		expect(vatXmlUrl(2025, 2, false)).toBe('/api/v1/vat-periods/2025/2/xml?submissionType=1');
		expect(vatXmlUrl(2025, 2, true)).toBe('/api/v1/vat-periods/2025/2/xml?submissionType=2');
		expect(vatXmlUrl(2025, 2, false, true)).toBe('/api/v1/vat-periods/2025/2/xml?submissionType=1&acknowledgeLinesNotCounted=true');
	});
});

describe('decodeVatXmlReport', () => {
	it('décode le JSON encodé en pourcent, caractères non ASCII compris', () => {
		const brut = encodeURIComponent(JSON.stringify(compteRendu));
		expect(/^[\x21-\x7e]+$/.test(brut)).toBe(true);
		expect(decodeVatXmlReport(brut)).toEqual(compteRendu);
	});

	it('rend null pour un en-tête absent ou illisible', () => {
		expect(decodeVatXmlReport(null)).toBeNull();
		expect(decodeVatXmlReport('%E0%A4%A')).toBeNull();
		expect(decodeVatXmlReport(encodeURIComponent('{"x":1}'))).toBeNull();
	});
});

describe('downloadVatXml', () => {
	it('enregistre sous le nom du serveur, sans rejeu, et rend le compte rendu', async () => {
		m.getBlob.mockResolvedValue(
			reponse({
				'Content-Disposition': "attachment; filename=\"x.xml\"; filename*=UTF-8''kesh-d%C3%A9compte.xml",
				[VAT_XML_REPORT_HEADER]: encodeURIComponent(JSON.stringify(compteRendu)),
			}),
		);
		const r = await downloadVatXml(2025, 2, true);
		expect(m.getBlob).toHaveBeenCalledWith('/api/v1/vat-periods/2025/2/xml?submissionType=2', { retry: false });
		expect(m.triggerDownload.mock.calls[0][1]).toBe('kesh-décompte.xml');
		expect(r).toEqual(compteRendu);
	});

	it('sans en-têtes : repli du nom, compte rendu null', async () => {
		m.getBlob.mockResolvedValue(reponse({}));
		const r = await downloadVatXml(2025, 2, false);
		expect(m.triggerDownload.mock.calls[0][1]).toBe(VAT_XML_FALLBACK_FILENAME);
		expect(r).toBeNull();
	});
});
