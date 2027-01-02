/**
 * Story 105-4 (#2117) : l'échéancier qui ne se charge pas affiche un avis d'erreur avec *Réessayer*, jamais
 * « Aucune facture à afficher. » ni des totaux à zéro (motif de la 101-3 et de la 105-2).
 *
 * Le mock d'`i18nMsg` rend le **repli français** : l'AC2 (texte de repli) ne se vérifie pas autrement.
 * Chaque test nomme la mutation de la fiche qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { DueDateItem, DueDatesResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: {}, url: new URL('http://localhost/invoices/due-dates') }
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn()
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
const listDueDatesMock = vi.hoisted(() => vi.fn());
const settleMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/invoices/invoices.api', () => ({
	listDueDates: (q: unknown) => listDueDatesMock(q),
	settleInvoice: (id: number, p: unknown) => settleMock(id, p),
	exportDueDatesCsv: vi.fn()
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 1, number: '1000', name: 'Caisse', accountType: 'Asset', active: true, postable: true, role: null }
	])
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn(async () => [])
}));
const getContactMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: (id: number) => getContactMock(id),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 20 }))
}));

import Page from './+page.svelte';
import { choisirCompte } from '$lib/features/invoices/settle-panel.test-helper';
import { page } from '$app/state';

function item(partial: Partial<DueDateItem> = {}): DueDateItem {
	return {
		id: 5,
		companyId: 1,
		contactId: 1,
		contactName: 'Client SA',
		invoiceNumber: 'F-2026-005',
		status: 'validated',
		date: '2026-03-01',
		dueDate: '2026-03-31',
		paymentTerms: null,
		totalAmount: '100.00',
		totalTtc: '108.10',
		amountSettled: '40.00',
		amountDue: '68.10',
		paidAt: null,
		dunningPausedAt: null,
		dunningPausedNote: null,
		isOverdue: false,
		version: 3,
		createdAt: '2026-03-01T00:00:00',
		updatedAt: '2026-03-05T00:00:00',
		...partial
	};
}
const response = (items: DueDateItem[], unpaidCount = items.length): DueDatesResponse => ({
	items,
	total: items.length,
	offset: 0,
	limit: 20,
	summary: { unpaidCount, unpaidTotal: '68.10', overdueCount: 0, overdueTotal: '0.00' }
});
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
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const vide = () => nom('Aucune facture à afficher.');
const chargement = () => nom('Chargement…');
const settle = () => new Promise((r) => setTimeout(r, 30));
const onglet = (n: string) =>
	[...document.querySelectorAll('[role="tab"]')].find((b) => b.textContent?.trim() === n) as HTMLElement;
const urlParDefaut = page.url;
const adresse = (u: string) => new URL(u) as typeof page.url;

beforeEach(() => {
	vi.clearAllMocks();
});
afterEach(() => {
	cleanup();
	page.url = urlParDefaut;
});

describe('échéancier — erreur de chargement (105-4, #2117)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer ; ni vide, ni tableau, ni totaux, ni toast (M2, M7, M14)', async () => {
		listDueDatesMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		const avis = tid('due-dates-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('due-dates-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(document.querySelector('table')).toBeNull();
		expect(tid('due-dates-summary')).toBeNull();
		expect(nom('0 factures impayées') || nom('factures impayées')).toBe(false);
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli (M11)', async () => {
		listDueDatesMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		expect(tid('due-dates-load-error')!.textContent).toContain("L'échéancier n'a pas pu être chargé.");
		expect(tid('due-dates-load-error')!.textContent).not.toContain('boom');
		expect(notifyErrorMock).not.toHaveBeenCalled();
		cleanup();
		listDueDatesMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		expect(tid('due-dates-load-error')!.textContent).toContain("L'échéancier n'a pas pu être chargé.");
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois, avec TOUS les paramètres de l’adresse, et lève l’avis (M1, M4)', async () => {
		page.url = adresse(
			'http://localhost/invoices/due-dates?paymentStatus=overdue&sortBy=Date&sortDirection=Desc&offset=20&limit=10&search=dupont&dueBefore=2026-12-31&contactId=7'
		);
		getContactMock.mockResolvedValue({ id: 7, name: 'Dupont SA' });
		listDueDatesMock.mockRejectedValueOnce(apiError('Panne'));
		listDueDatesMock.mockResolvedValue(response([item()]));
		render(Page);
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		const avant = listDueDatesMock.mock.calls.length;
		const attendu = {
			search: 'dupont',
			contactId: 7,
			dueBefore: '2026-12-31',
			paymentStatus: 'overdue',
			sortBy: 'Date',
			sortDirection: 'Desc',
			limit: 10,
			offset: 20
		};
		expect(listDueDatesMock).toHaveBeenLastCalledWith(attendu);
		await fireEvent.click(tid('due-dates-retry')!);
		await waitFor(() => expect(tid('due-dates-load-error')).toBeNull());
		expect(listDueDatesMock.mock.calls.length).toBe(avant + 1);
		expect(listDueDatesMock).toHaveBeenLastCalledWith(attendu);
		expect(nom('F-2026-005')).toBe(true);
		// Un échec rend l'avis.
		listDueDatesMock.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(onglet('Payées'));
		await waitFor(() => expect(tid('due-dates-load-error')?.textContent).toContain('Encore'));
	});

	it('AC3 : sous l’état bloquant d’un règlement dont la relecture échoue, Réessayer réussi lève l’état comme Relire', async () => {
		listDueDatesMock.mockResolvedValue(response([item()]));
		settleMock.mockRejectedValue({ code: 'NETWORK_ERROR', status: 0, message: 'x' });
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('due-dates-settle-5'));
		listDueDatesMock.mockRejectedValue({ code: 'NETWORK_ERROR', status: 0, message: 'x' });
		await fireEvent.change(await r.findByTestId('settle-type'), {
			target: { value: 'internal_account' }
		});
		await choisirCompte();
		await fireEvent.click(r.getByTestId('settle-confirm'));
		await r.findByTestId('due-dates-settle-unknown-reread');
		// Angle mort (c) : les deux avis s'affichent ensemble.
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		listDueDatesMock.mockResolvedValue(response([item()]));
		await fireEvent.click(tid('due-dates-retry')!);
		await waitFor(() =>
			expect((r.getByTestId('due-dates-settle-5') as HTMLButtonElement).disabled).toBe(false)
		);
		expect(tid('due-dates-settle-unknown-reread')).toBeNull();
		expect(tid('due-dates-load-error')).toBeNull();
	});

	it('AC4 : une relecture en attente (après un succès puis un échec) montre « Chargement… » seul, sans totaux (M15, M19)', async () => {
		listDueDatesMock.mockResolvedValueOnce(response([item()]));
		render(Page);
		await waitFor(() => expect(nom('F-2026-005')).toBe(true));
		expect(tid('due-dates-summary')).not.toBeNull();
		listDueDatesMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(onglet('En retard'));
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		const d = deferred<DueDatesResponse>();
		listDueDatesMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('due-dates-retry')!);
		await waitFor(() => expect(tid('due-dates-load-error')).toBeNull());
		expect(chargement()).toBe(true);
		expect(tid('due-dates-summary')).toBeNull();
		expect(vide()).toBe(false);
		expect(nom('F-2026-005')).toBe(false);
		d.resolve(response([item({ invoiceNumber: 'F-2026-009' })]));
		await waitFor(() => expect(nom('F-2026-009')).toBe(true));
		expect(tid('due-dates-summary')).not.toBeNull();
	});

	it('AC9 (d) : pendant une relecture qui suit un succès, les derniers totaux restent', async () => {
		listDueDatesMock.mockResolvedValueOnce(response([item()], 7));
		render(Page);
		await waitFor(() => expect(tid('due-dates-summary')).not.toBeNull());
		expect(tid('due-dates-summary')!.textContent).toMatch(/\b7\s+factures impayées/);
		const d = deferred<DueDatesResponse>();
		listDueDatesMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(onglet('Payées'));
		await settle();
		expect(chargement()).toBe(true);
		expect(tid('due-dates-summary')).not.toBeNull();
		expect(tid('due-dates-summary')!.textContent).toMatch(/\b7\s+factures impayées/);
		d.resolve(response([], 0));
	});

	describe('AC4 — réponses périmées (jeton de séquence)', () => {
		async function deuxLectures() {
			const d1 = deferred<DueDatesResponse>();
			const d2 = deferred<DueDatesResponse>();
			listDueDatesMock.mockReturnValueOnce(Promise.resolve(response([item()])));
			render(Page);
			await waitFor(() => expect(nom('F-2026-005')).toBe(true));
			listDueDatesMock.mockReturnValueOnce(d1.promise).mockReturnValueOnce(d2.promise);
			await fireEvent.click(onglet('En retard'));
			await settle();
			await fireEvent.click(onglet('Payées'));
			await settle();
			expect(listDueDatesMock).toHaveBeenCalledTimes(3);
			return { d1, d2 };
		}

		it('(i) la plus ancienne rejette après la plus récente réussie : ni avis, liste intacte (M6)', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.resolve(response([item({ invoiceNumber: 'F-RECENTE' })]));
			await waitFor(() => expect(nom('F-RECENTE')).toBe(true));
			d1.reject(apiError('Vieille panne'));
			await settle();
			expect(tid('due-dates-load-error')).toBeNull();
			expect(nom('F-RECENTE')).toBe(true);
		});

		it('(ii) la plus ancienne réussit après la plus récente en échec : l’avis reste ; Réessayer en attente, « Chargement… » et pas de totaux (M5)', async () => {
			const { d1, d2 } = await deuxLectures();
			d2.reject(apiError('Panne récente'));
			await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
			d1.resolve(response([item({ invoiceNumber: 'F-ANCIENNE' })]));
			await settle();
			expect(tid('due-dates-load-error')).not.toBeNull();
			expect(nom('F-ANCIENNE')).toBe(false);
			expect(tid('due-dates-summary')).toBeNull();
			const d3 = deferred<DueDatesResponse>();
			listDueDatesMock.mockReturnValueOnce(d3.promise);
			await fireEvent.click(tid('due-dates-retry')!);
			await settle();
			expect(chargement()).toBe(true);
			expect(nom('F-ANCIENNE')).toBe(false);
			expect(tid('due-dates-summary')).toBeNull();
			d3.resolve(response([item({ invoiceNumber: 'F-NEUVE' })]));
			await waitFor(() => expect(nom('F-NEUVE')).toBe(true));
		});

		it('(iii) la plus ancienne résolue, la plus récente en attente : l’écran reste en chargement (M9)', async () => {
			const { d1 } = await deuxLectures();
			d1.resolve(response([item({ invoiceNumber: 'F-ANCIENNE' })]));
			await settle();
			expect(nom('F-ANCIENNE')).toBe(false);
			expect(chargement()).toBe(true);
			expect(vide()).toBe(false);
		});
	});

	it('AC5 : une réponse sans élément reste « Aucune facture à afficher. », et les totaux montrent les zéros réels', async () => {
		listDueDatesMock.mockResolvedValue(response([], 0));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(tid('due-dates-load-error')).toBeNull();
		expect(tid('due-dates-summary')).not.toBeNull();
		expect(tid('due-dates-summary')!.textContent).toMatch(/\b0\s+factures impayées/);
	});

	it('AC8 : sous l’avis, changer un filtre relit la liste et lève l’avis ; l’export CSV reste là', async () => {
		listDueDatesMock.mockRejectedValueOnce(apiError('Panne'));
		listDueDatesMock.mockResolvedValue(response([item()]));
		render(Page);
		await waitFor(() => expect(tid('due-dates-load-error')).not.toBeNull());
		expect(document.body.textContent).toContain('Exporter CSV');
		await fireEvent.click(onglet('Payées'));
		await waitFor(() => expect(nom('F-2026-005')).toBe(true));
		expect(tid('due-dates-load-error')).toBeNull();
	});

	it('AC9 (a) : à l’ouverture, avant toute lecture, ni totaux, ni « Aucune facture à afficher. » (M10, M14)', async () => {
		page.url = adresse('http://localhost/invoices/due-dates?contactId=7');
		const d = deferred<unknown>();
		getContactMock.mockReturnValue(d.promise);
		listDueDatesMock.mockResolvedValue(response([item()]));
		render(Page);
		await settle();
		expect(listDueDatesMock).not.toHaveBeenCalled();
		expect(chargement()).toBe(true);
		expect(tid('due-dates-summary')).toBeNull();
		expect(nom('factures impayées')).toBe(false);
		expect(vide()).toBe(false);
		d.resolve({ id: 7, name: 'Dupont SA' });
		await waitFor(() => expect(tid('due-dates-summary')).not.toBeNull());
	});
});
