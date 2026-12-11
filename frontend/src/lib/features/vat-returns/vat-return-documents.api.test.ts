// Story 84-6b (AC-6, AC-9) — le client des pièces d'un dépôt : la liste, l'envoi (`FormData` à deux
// champs, `retry: false` et délai de cinq minutes) et le téléchargement (nom de l'en-tête, repli sur
// le nom d'origine, fonctions partagées de `download.ts`).

import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({
	get: vi.fn(),
	getBlob: vi.fn(),
	postFormData: vi.fn(),
	triggerDownload: vi.fn(),
}));

vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: { get: m.get, getBlob: m.getBlob, postFormData: m.postFormData },
}));
vi.mock('$lib/shared/utils/download', async (orig) => {
	const vrai = await orig<typeof import('$lib/shared/utils/download')>();
	return { ...vrai, triggerDownload: m.triggerDownload };
});

import { addVatReturnDocument, downloadVatReturnDocument, listVatReturnDocuments } from './vat-return-documents.api';
import { VAT_DOCUMENT_UPLOAD_TIMEOUT_MS } from './vat-return-documents';
import type { VatReturnDocument } from './vat-return-documents.types';

const PIECE: VatReturnDocument = {
	id: 7,
	kind: 'portal_pdf',
	originalFilename: 'Quittance été.pdf',
	mimeType: 'application/pdf',
	sizeBytes: 1234,
	sha256: 'b'.repeat(64),
	uploadedAt: '2026-01-20T09:00:00',
	uploadedBy: { id: 1, username: 'admin' },
	xmlMatchesSnapshot: null,
};

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
});

describe('listVatReturnDocuments', () => {
	it('lit le tableau nu de …/documents', async () => {
		m.get.mockResolvedValue([PIECE]);
		await expect(listVatReturnDocuments(42)).resolves.toEqual([PIECE]);
		expect(m.get).toHaveBeenCalledWith('/api/v1/vat-returns/42/documents');
	});
});

describe('AC-9 — addVatReturnDocument', () => {
	it('FormData exact (kind, file avec son nom d’origine), retry: false, délai de cinq minutes', async () => {
		m.postFormData.mockResolvedValue({ document: PIECE, duplicate: false, xmlMatchesSnapshot: null, warnings: [] });
		const fichier = new File([new Uint8Array([37, 80, 68, 70])], 'Quittance été.pdf', { type: 'application/pdf' });
		await addVatReturnDocument(42, 'portal_pdf', fichier);
		expect(m.postFormData).toHaveBeenCalledTimes(1);
		const [url, form, options] = m.postFormData.mock.calls[0] as [string, FormData, unknown];
		expect(url).toBe('/api/v1/vat-returns/42/documents');
		expect([...form.keys()]).toEqual(['kind', 'file']);
		expect(form.get('kind')).toBe('portal_pdf');
		const envoye = form.get('file') as File;
		expect(envoye.name).toBe('Quittance été.pdf');
		expect(envoye.size).toBe(4);
		expect(options).toEqual({ retry: false, timeoutMs: VAT_DOCUMENT_UPLOAD_TIMEOUT_MS });
	});
});

describe('AC-6 — downloadVatReturnDocument', () => {
	function reponse(disposition: string | null) {
		return {
			headers: { get: (h: string) => (h.toLowerCase() === 'content-disposition' ? disposition : null) },
			blob: async () => new Blob(['%PDF']),
		};
	}

	it('le nom tiré de l’en-tête Content-Disposition', async () => {
		m.getBlob.mockResolvedValue(reponse("attachment; filename=\"x.pdf\"; filename*=UTF-8''Re%C3%A7u.pdf"));
		await downloadVatReturnDocument(42, PIECE);
		expect(m.getBlob).toHaveBeenCalledWith('/api/v1/vat-returns/42/documents/7');
		expect(m.triggerDownload).toHaveBeenCalledWith(expect.any(Blob), 'Reçu.pdf');
	});

	it('repli sur le nom d’origine sans en-tête', async () => {
		m.getBlob.mockResolvedValue(reponse(null));
		await downloadVatReturnDocument(42, PIECE);
		expect(m.triggerDownload).toHaveBeenCalledWith(expect.any(Blob), 'Quittance été.pdf');
	});

	it('rejette l’erreur du serveur sans rien remettre au navigateur', async () => {
		m.getBlob.mockRejectedValue({ code: 'VAT_RETURN_DOCUMENT_GONE', status: 410, message: 'disparu' });
		await expect(downloadVatReturnDocument(42, PIECE)).rejects.toMatchObject({ code: 'VAT_RETURN_DOCUMENT_GONE' });
		expect(m.triggerDownload).not.toHaveBeenCalled();
	});
});
