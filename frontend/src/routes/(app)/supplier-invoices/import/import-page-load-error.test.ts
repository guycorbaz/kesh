/**
 * Story 105-4 (#2131) : la liste des documents à traiter qui ne se charge pas affiche un avis d'erreur
 * avec *Réessayer*, jamais « Aucun document à traiter. » ; *Importer le dossier* reste actif sous l'avis
 * (un import réussi relit la liste et lève l'avis), et ne croise jamais un *Réessayer*.
 * Le mock d'`i18nMsg` rend le **repli français**. Chaque test nomme la mutation de la fiche qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
	notifyWarning: vi.fn()
}));
const listImportedMock = vi.hoisted(() => vi.fn());
const triggerMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/imported-supplier-invoices/imported-supplier-invoices.api', () => ({
	listImported: (s: string) => listImportedMock(s),
	triggerInboxImport: () => triggerMock(),
	completeImport: vi.fn(),
	discardImport: vi.fn(),
	downloadImportedSourceDocument: vi.fn(),
	fetchImportedSourceDocument: vi.fn()
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: () => Promise.resolve({ items: [], total: 0, limit: 200, offset: 0 })
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: () => Promise.resolve([]) }));
vi.mock('$lib/features/vat-rates/vat-rates.api', () => ({ listVatRates: () => Promise.resolve([]) }));

import Page from './+page.svelte';

const doc = (id: number, originalFilename: string) => ({
	id,
	companyId: 1,
	status: 'to_complete',
	supplierInvoiceId: null,
	fileHash: 'h',
	storagePath: 'h.png',
	originalFilename,
	mimeType: 'image/png',
	byteSize: 10,
	creditorIban: null,
	isQrIban: null,
	creditorAddressType: null,
	creditorName: null,
	creditorLine1: null,
	creditorLine2: null,
	creditorPostalCode: null,
	creditorTown: null,
	creditorCountry: null,
	referenceType: null,
	referenceValue: null,
	amount: null,
	currency: null,
	unstructuredMessage: null,
	billingInformation: null,
	version: 1,
	createdAt: '2026-10-15T08:30:00.000',
	updatedAt: '2026-10-15T08:30:00.000'
});
const rapportVide = { accepted: [], failed: [], warnings: [], skipped: [], truncatedAt: null };
const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const btn = (id: string) => tid(id) as HTMLButtonElement;
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const vide = () => tid('imported-empty') !== null || nom('Aucun document à traiter.');

beforeEach(() => {
	listImportedMock.mockReset();
	triggerMock.mockReset();
	vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:x');
	vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
});
afterEach(() => {
	cleanup();
	vi.restoreAllMocks();
});

describe('documents à traiter — erreur de chargement (105-4, #2131)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer ; ni vide ni liste ; Importer reste présent (M2)', async () => {
		listImportedMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		expect(tid('imported-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('imported-load-error')!.textContent).toContain('Service indisponible');
		expect(tid('imported-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(tid('imported-list')).toBeNull();
		expect(tid('inbox-import-trigger')).not.toBeNull();
		expect(btn('inbox-import-trigger').disabled).toBe(false);
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli (M11)', async () => {
		listImportedMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		expect(tid('imported-load-error')!.textContent).toContain(
			"Les documents à traiter n'ont pas pu être chargés."
		);
		expect(tid('imported-load-error')!.textContent).not.toContain('boom');
		cleanup();
		listImportedMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		expect(tid('imported-load-error')!.textContent).toContain(
			"Les documents à traiter n'ont pas pu être chargés."
		);
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois (to_complete), succès : la liste, l’avis disparaît (M1)', async () => {
		listImportedMock.mockRejectedValueOnce(apiError('Panne'));
		listImportedMock.mockResolvedValue([doc(1, 'a.png')]);
		render(Page);
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		expect(listImportedMock).toHaveBeenCalledTimes(1);
		await fireEvent.click(tid('imported-retry')!);
		await waitFor(() => expect(tid('imported-list')).not.toBeNull());
		expect(listImportedMock).toHaveBeenCalledTimes(2);
		expect(listImportedMock).toHaveBeenLastCalledWith('to_complete');
		expect(tid('imported-load-error')).toBeNull();
	});

	it('AC4 : Réessayer en attente montre « Chargement… » seul ; Importer inactif ; double clic : une lecture (M18, M19)', async () => {
		listImportedMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		const d = deferred<unknown[]>();
		listImportedMock.mockReturnValueOnce(d.promise);
		const retry = tid('imported-retry')!;
		await fireEvent.click(retry);
		await fireEvent.click(retry);
		await waitFor(() => expect(tid('imported-load-error')).toBeNull());
		expect(listImportedMock).toHaveBeenCalledTimes(2);
		expect(nom('Chargement…')).toBe(true);
		expect(vide()).toBe(false);
		expect(tid('imported-list')).toBeNull();
		expect(btn('inbox-import-trigger').disabled).toBe(true);
		d.resolve([]);
		await waitFor(() => expect(vide()).toBe(true));
		expect(btn('inbox-import-trigger').disabled).toBe(false);
	});

	it('AC4 : pendant la lecture du montage, Importer reste actif ; pendant un import, Réessayer est inactif (M18)', async () => {
		const montage = deferred<unknown[]>();
		listImportedMock.mockReturnValueOnce(montage.promise);
		render(Page);
		await waitFor(() => expect(tid('inbox-import-trigger')).not.toBeNull());
		expect(btn('inbox-import-trigger').disabled).toBe(false);
		montage.reject(apiError('Panne'));
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		const imp = deferred<typeof rapportVide>();
		triggerMock.mockReturnValueOnce(imp.promise);
		await fireEvent.click(tid('inbox-import-trigger')!);
		await waitFor(() => expect(triggerMock).toHaveBeenCalledTimes(1));
		expect(btn('imported-retry').disabled).toBe(true);
		listImportedMock.mockResolvedValueOnce([doc(1, 'a.png')]);
		imp.resolve(rapportVide);
		await waitFor(() => expect(tid('imported-list')).not.toBeNull());
	});

	it('AC8 : un import réussi sous l’avis relit la liste et lève l’avis ; le rapport reste (M17)', async () => {
		listImportedMock.mockRejectedValueOnce(apiError('Panne'));
		listImportedMock.mockResolvedValue([doc(1, 'a.png')]);
		triggerMock.mockResolvedValue(rapportVide);
		render(Page);
		await waitFor(() => expect(tid('imported-load-error')).not.toBeNull());
		await fireEvent.click(tid('inbox-import-trigger')!);
		await waitFor(() => expect(tid('imported-load-error')).toBeNull());
		expect(listImportedMock).toHaveBeenCalledTimes(2);
		expect(tid('imported-list')).not.toBeNull();
		expect(tid('inbox-import-report')).not.toBeNull();
	});

	it('AC5 : une réponse sans élément reste « Aucun document à traiter. », à l’octet', async () => {
		listImportedMock.mockResolvedValue([]);
		render(Page);
		await waitFor(() => expect(tid('imported-empty')).not.toBeNull());
		expect(tid('imported-empty')!.textContent?.trim()).toBe('Aucun document à traiter.');
		expect(tid('imported-load-error')).toBeNull();
	});
});
