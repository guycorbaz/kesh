// Story 20-3b2 — tests Vitest des wrappers envoi de facture par e-mail.
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/api-client', async (importOriginal) => ({
	// Les constantes de délai (`EMAIL_SEND_*_TIMEOUT_MS`) restent les vraies.
	...(await importOriginal<typeof import('$lib/shared/utils/api-client')>()),
	apiClient: {
		get: vi.fn(),
		post: vi.fn(),
		put: vi.fn(),
		putFormData: vi.fn(),
		patch: vi.fn(),
		delete: vi.fn(),
		getBlob: vi.fn(),
	},
}));

import { ENTRY_PIECE_UPLOAD_TIMEOUT_MS } from '$lib/features/journal-entries/entry-pieces.api';
import { apiClient, EMAIL_SEND_TIMEOUT_MS } from '$lib/shared/utils/api-client';
import {
	attachOriginalPdf,
	cancelInvoiceSettlement,
	fetchInvoicePdf,
	getInvoiceEmailPreview,
	listInvoiceSettlements,
	listInvoices,
	sendInvoiceEmail,
} from './invoices.api';

describe('invoices.api — envoi par e-mail (20-3b2)', () => {
	it('getInvoiceEmailPreview GET le bon path', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue({
			to: 'pia@example.ch',
			language: 'FR',
			subject: 'Facture',
			body: 'Bonjour',
		});
		const preview = await getInvoiceEmailPreview(42);
		expect(apiClient.get).toHaveBeenCalledWith('/api/v1/invoices/42/email-preview');
		expect(preview.to).toBe('pia@example.ch');
	});

	it('sendInvoiceEmail POST subject/body au bon path (jamais de champ to)', async () => {
		(apiClient.post as ReturnType<typeof vi.fn>).mockResolvedValue({ id: 42, emailedAt: 'x' });
		await sendInvoiceEmail(42, { subject: 'Facture F-1', body: 'Bonjour' });
		expect(apiClient.post).toHaveBeenCalledWith(
			'/api/v1/invoices/42/send-email',
			{ subject: 'Facture F-1', body: 'Bonjour' },
			{ timeoutMs: EMAIL_SEND_TIMEOUT_MS },
		);
		const payload = (apiClient.post as ReturnType<typeof vi.fn>).mock.calls[0][1] as Record<
			string,
			unknown
		>;
		expect('to' in payload).toBe(false);
	});
});

// Story 21-6a (D10) — filtre « rappels suspendus » de la liste des factures.
describe('invoices.api — filtre paused (21-6a)', () => {
	const emptyList = { items: [], total: 0, offset: 0, limit: 20 };

	it('sérialise ?paused=paused', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({ paused: 'paused' });
		expect(apiClient.get).toHaveBeenCalledWith('/api/v1/invoices?paused=paused');
	});

	it('sérialise ?paused=not-paused', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({ paused: 'not-paused' });
		expect(apiClient.get).toHaveBeenCalledWith('/api/v1/invoices?paused=not-paused');
	});

	it("omet le param quand la valeur vaut 'all' (défaut backend, no-op)", async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({ paused: 'all' });
		expect(apiClient.get).toHaveBeenCalledWith('/api/v1/invoices');
	});

	it('omet le param quand il est absent', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({});
		expect(apiClient.get).toHaveBeenCalledWith('/api/v1/invoices');
	});

	it('cohabite avec les autres filtres sans les écraser', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({ status: 'validated', paused: 'paused', limit: 20 });
		expect(apiClient.get).toHaveBeenCalledWith(
			'/api/v1/invoices?status=validated&paused=paused&limit=20',
		);
	});
});

// Story 99-4 (#1984) — filtre de paiement de la liste des factures.
describe('invoices.api — filtre paymentStatus (99-4)', () => {
	const emptyList = { items: [], total: 0, offset: 0, limit: 20 };

	it.each(['unpaid', 'overdue', 'paid'] as const)('sérialise ?paymentStatus=%s', async (v) => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({ paymentStatus: v });
		expect(apiClient.get).toHaveBeenCalledWith(`/api/v1/invoices?paymentStatus=${v}`);
	});

	it("omet le param quand la valeur vaut 'all' ou est absente", async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({ paymentStatus: 'all' });
		expect(apiClient.get).toHaveBeenLastCalledWith('/api/v1/invoices');
		await listInvoices({});
		expect(apiClient.get).toHaveBeenLastCalledWith('/api/v1/invoices');
	});

	it('garde l’ordre des autres paramètres', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue(emptyList);
		await listInvoices({
			status: 'validated',
			paused: 'paused',
			paymentStatus: 'overdue',
			sortBy: 'Date',
			limit: 20,
		});
		expect(apiClient.get).toHaveBeenCalledWith(
			'/api/v1/invoices?status=validated&paused=paused&paymentStatus=overdue&sortBy=Date&limit=20',
		);
	});
});

describe('invoices.api — règlements (25-3-a-1)', () => {
	it('listInvoiceSettlements GET le bon path', async () => {
		(apiClient.get as ReturnType<typeof vi.fn>).mockResolvedValue([]);
		await listInvoiceSettlements(42);
		expect(apiClient.get).toHaveBeenCalledWith('/api/v1/invoices/42/settlements');
	});

	it('cancelInvoiceSettlement POST sur le règlement NOMMÉ (mutation : id de facture et de règlement inversés)', async () => {
		(apiClient.post as ReturnType<typeof vi.fn>).mockResolvedValue({});
		await cancelInvoiceSettlement(42, 7);
		expect(apiClient.post).toHaveBeenCalledWith('/api/v1/invoices/42/settlements/7/cancel', {});
	});
});

describe('invoices.api — le PDF d’une facture (#1742)', () => {
	it('fetchInvoicePdf lit GET /api/v1/invoices/{id}/pdf en Blob', async () => {
		const getBlob = apiClient.getBlob as ReturnType<typeof vi.fn>;
		getBlob.mockResolvedValue(new Response('%PDF'));
		expect((await fetchInvoicePdf(42)).size).toBe(4);
		expect(getBlob).toHaveBeenLastCalledWith('/api/v1/invoices/42/pdf');
	});

	// Story 115-2a (#1713) — mutation : option ignorée.
	it('fetchInvoicePdf avec `{ freeze: false }` lit sans figer', async () => {
		const getBlob = apiClient.getBlob as ReturnType<typeof vi.fn>;
		getBlob.mockResolvedValue(new Response('%PDF'));
		await fetchInvoicePdf(42, { freeze: false });
		expect(getBlob).toHaveBeenLastCalledWith('/api/v1/invoices/42/pdf?freeze=false');
	});
});

// Story 115-2b (#1609) — le PDF d'origine.
describe('invoices.api — PDF d’origine (115-2b)', () => {
	it.each([
		[false, '/api/v1/invoices/42/original-pdf'],
		[true, '/api/v1/invoices/42/original-pdf?replace=true'],
	])('replace=%s : un seul champ `file`, sans rejeu, avec le délai d’un dépôt', async (replace, url) => {
		const put = apiClient.putFormData as ReturnType<typeof vi.fn>;
		put.mockReset().mockResolvedValue({ duplicate: false });
		await attachOriginalPdf(42, new File(['%PDF'], 'facture.pdf'), replace);
		expect(put).toHaveBeenCalledWith(url, expect.any(FormData), {
			retry: false,
			timeoutMs: ENTRY_PIECE_UPLOAD_TIMEOUT_MS,
		});
		const form = put.mock.calls[0][1] as FormData;
		expect([...form.keys()]).toEqual(['file']);
		expect((form.get('file') as File).name).toBe('facture.pdf');
	});
});
