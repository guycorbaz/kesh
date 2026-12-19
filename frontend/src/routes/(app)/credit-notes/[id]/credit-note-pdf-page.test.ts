// #1742 / #438 — le téléchargement du PDF d'un avoir : un PDF vide est refusé, un refus du
// serveur est annoncé, un succès donne `avoir-<numéro>.pdf` par `triggerDownload` partagé.
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import type { CreditNoteResponse } from '$lib/features/credit-notes/credit-notes.types';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: { id: '3' }, url: new URL('http://localhost/credit-notes/3') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: (m: string) => notifyErrorMock(m) }));
const getBlobMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => {
	const real = await importOriginal<typeof import('$lib/shared/utils/api-client')>();
	return { ...real, apiClient: { ...real.apiClient, getBlob: (u: string) => getBlobMock(u) } };
});
const triggerDownloadMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/download', () => ({
	triggerDownload: (b: Blob, n: string) => triggerDownloadMock(b, n),
	parseContentDispositionFilename: vi.fn(),
}));
const getMock = vi.hoisted(() => vi.fn());
// `importOriginal` : `fetchCreditNotePdf` reste le vrai, et lit par `apiClient.getBlob`.
vi.mock('$lib/features/credit-notes/credit-notes.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/credit-notes/credit-notes.api')>()),
	getCreditNote: (id: number) => getMock(id),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: vi.fn(async () => []),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Admin' } },
}));

import Page from './+page.svelte';

function avoir(over: Partial<CreditNoteResponse> = {}): CreditNoteResponse {
	return {
		id: 3,
		contactId: 1,
		invoiceId: 5,
		creditNoteNumber: 'AV-2026-003',
		status: 'issued',
		date: '2026-03-02',
		totalAmount: '10.00',
		totalTtc: '10.80',
		journalEntryId: 9,
		version: 1,
		createdAt: '2026-03-02T09:00:00',
		lines: [],
		...over,
	};
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

async function cliquer(over: Partial<CreditNoteResponse> = {}) {
	getMock.mockResolvedValue(avoir(over));
	const r = render(Page);
	await fireEvent.click(await r.findByText('Imprimer / Télécharger PDF'));
}

describe('fiche d’un avoir — téléchargement du PDF (#1742)', () => {
	it('succès : le blob lu est remis à triggerDownload sous `avoir-<numéro>.pdf`', async () => {
		const blob = new Blob(['%PDF-1.7']);
		getBlobMock.mockResolvedValue({ blob: async () => blob });
		await cliquer();
		await waitFor(() => expect(triggerDownloadMock).toHaveBeenCalledOnce());
		expect(getBlobMock).toHaveBeenCalledWith('/api/v1/credit-notes/3/pdf');
		expect(triggerDownloadMock).toHaveBeenCalledWith(blob, 'avoir-AV-2026-003.pdf');
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('sans numéro : `avoir-<id>.pdf`', async () => {
		getBlobMock.mockResolvedValue({ blob: async () => new Blob(['%PDF']) });
		await cliquer({ creditNoteNumber: null });
		await waitFor(() => expect(triggerDownloadMock).toHaveBeenCalledOnce());
		expect(triggerDownloadMock.mock.calls[0][1]).toBe('avoir-3.pdf');
	});

	it('PDF vide (0 octet) : refusé, rien n’est téléchargé (mutation : contrôle `blob.size` retiré)', async () => {
		getBlobMock.mockResolvedValue({ blob: async () => new Blob([]) });
		await cliquer();
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Le PDF reçu est vide.'));
		expect(triggerDownloadMock).not.toHaveBeenCalled();
	});

	it('refus du serveur : annoncé, rien n’est téléchargé', async () => {
		getBlobMock.mockRejectedValue(new Error('réseau'));
		await cliquer();
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledOnce());
		expect(triggerDownloadMock).not.toHaveBeenCalled();
	});
});
