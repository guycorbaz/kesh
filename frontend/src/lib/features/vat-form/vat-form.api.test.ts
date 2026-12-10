// Story 83-2b — le téléchargement de l'export : nom donné par le serveur, repli sans en-tête.

import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ getBlob: vi.fn(), triggerDownload: vi.fn() }));

vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: { getBlob: m.getBlob, get: vi.fn() } }));
vi.mock('$lib/shared/utils/download', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/download')>()),
	triggerDownload: m.triggerDownload,
}));

import { VAT_FORM_FALLBACK_FILENAME, downloadVatForm } from './vat-form.api';

function reponse(contentDisposition: string | null): Response {
	return new Response(new Blob(['x']), {
		headers: contentDisposition === null ? {} : { 'Content-Disposition': contentDisposition },
	});
}

beforeEach(() => {
	m.getBlob.mockReset();
	m.triggerDownload.mockReset();
});

describe('downloadVatForm', () => {
	it('enregistre sous le nom de Content-Disposition', async () => {
		m.getBlob.mockResolvedValue(reponse('attachment; filename="decompte-tva-2025-T2.pdf"'));
		await downloadVatForm(2025, 2, 'pdf');
		expect(m.getBlob).toHaveBeenCalledWith('/api/v1/vat-periods/2025/2/form/export?format=pdf');
		expect(m.triggerDownload.mock.calls[0][1]).toBe('decompte-tva-2025-T2.pdf');
	});

	it('sans en-tête : repli kesh-vat-form.<format>', async () => {
		m.getBlob.mockResolvedValue(reponse(null));
		await downloadVatForm(2025, 2, 'csv');
		expect(m.triggerDownload.mock.calls[0][1]).toBe(`${VAT_FORM_FALLBACK_FILENAME}.csv`);
	});
});
