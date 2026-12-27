/**
 * Story 80-5c (AC-15) — « Ce loyer est peut-être déjà facturé », sur la page d'un brouillon de loyer
 * **et** dans sa fenêtre de validation (M5). La remarque ne bloque rien ; une lecture en échec se dit,
 * jamais à côté de la remarque. Aucune lecture pour une autre facture.
 *
 * Patron : `invoice-validate-page.test.ts` — mocks hoistés AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: { id: '5' }, url: new URL('http://localhost/invoices/5') }
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
const getInvoiceMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoice: (id: number) => getInvoiceMock(id),
	listInvoiceSettlements: vi.fn(async () => []),
	cancelInvoiceSettlement: vi.fn(),
	deleteInvoice: vi.fn(),
	validateInvoice: vi.fn(),
	unvalidateInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	getInvoiceEmailPreview: vi.fn(),
	sendInvoiceEmail: vi.fn(),
	getInvoiceSettings: vi.fn(async () => ({})),
	writeOffInvoice: vi.fn()
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({ listBankAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/reminders/reminders.api', () => ({
	listReminderHistory: vi.fn(async () => []),
	pauseDunning: vi.fn(),
	resumeDunning: vi.fn()
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/credit-notes/credit-notes.api', () => ({ createCreditNote: vi.fn() }));
const moisMock = vi.fn();
vi.mock('$lib/features/leases/leases.api', () => ({ getLeaseMonth: (m: string) => moisMock(m) }));

import Page from './+page.svelte';
import { AUTRE, bail, facture } from '$lib/features/leases/lease-month.test-helper';
import type { MonthOtherInvoice } from '$lib/features/leases/leases.types';

const monterLaPage = () => render(Page);
type Vue = ReturnType<typeof monterLaPage>;

const brouillon = (over: Partial<InvoiceResponse> = {}): InvoiceResponse =>
	({
		id: 5,
		companyId: 1,
		contactId: 1,
		invoiceNumber: null,
		status: 'draft',
		date: '2027-01-01',
		dueDate: '2027-01-01',
		paymentTerms: null,
		totalAmount: '1500.00',
		totalTtc: '1500.00',
		vatBreakdown: [],
		roundingAmount: '0',
		roundingIsPreview: true,
		projectId: null,
		isOverdue: false,
		amountSettled: null,
		amountDue: null,
		leaseId: 3,
		leaseKind: 'rent',
		leasePeriodStart: '2027-01-01',
		leasePeriodEnd: '2027-03-31',
		version: 1,
		createdAt: '2027-01-01T00:00:00',
		updatedAt: '2027-01-01T00:00:00',
		lines: [],
		...over
	}) as unknown as InvoiceResponse;

const etat = (otherInvoices: MonthOtherInvoice[], invoiceId = 5) => ({
	month: '2027-01',
	vatYearNotSet: false,
	leases: [bail(9, { invoice: facture(90) }), bail(3, { invoice: facture(invoiceId), otherInvoices })]
});
const PAGE = 'invoice-lease';
const FENETRE = 'invoice-validate-lease';
const PANNE = { code: 'NETWORK_ERROR', status: 0, message: 'x' };

beforeEach(() => {
	getInvoiceMock.mockReset().mockResolvedValue(brouillon());
	moisMock.mockReset();
});
afterEach(() => cleanup());

const ouvrirLaFenetre = async (r: Vue) => {
	await fireEvent.click(r.getByTestId('invoice-validate-button'));
	return r.findByTestId('invoice-validate-dialog');
};

describe('un brouillon de loyer', () => {
	it('la remarque et ses liens, sur la page et dans la fenêtre, relue à l’ouverture ; Valider reste actif (M5)', async () => {
		moisMock.mockResolvedValue(etat([AUTRE, { id: 58, invoiceNumber: null, status: 'draft' }]));
		const r = monterLaPage();
		const remarque = await r.findByTestId(`${PAGE}-other-invoice`);
		expect(remarque.textContent?.trim()).toBe(
			'Ce loyer est peut-être déjà facturé : F-2027-0009, Brouillon. Contrôlez avant de valider.'
		);
		expect(moisMock.mock.calls).toEqual([['2027-01']]);
		await ouvrirLaFenetre(r);
		r.getByTestId(`${FENETRE}-other-invoice`);
		expect(r.getByTestId(`${FENETRE}-other-invoice-58`).getAttribute('href')).toBe('/invoices/58');
		// Même route : sans chargement complet, l'adresse changerait sous la facture de départ.
		for (const t of [PAGE, FENETRE])
			expect(r.getByTestId(`${t}-other-invoice-58`).closest('[data-sveltekit-reload]')).not.toBeNull();
		expect(moisMock).toHaveBeenCalledTimes(2);
		expect((r.getByTestId('invoice-validate-confirm') as HTMLButtonElement).disabled).toBe(false);
	});

	it('la fenêtre s’ouvre sans attendre la lecture', async () => {
		moisMock.mockReturnValue(new Promise(() => {}));
		const r = monterLaPage();
		await r.findByTestId('invoice-detail');
		await ouvrirLaFenetre(r);
		for (const t of [PAGE, FENETRE]) {
			expect(r.queryByTestId(`${t}-other-invoice`)).toBeNull();
			expect(r.queryByTestId(`${t}-other-unknown`)).toBeNull();
		}
		expect((r.getByTestId('invoice-validate-confirm') as HTMLButtonElement).disabled).toBe(false);
	});

	it('une lecture en échec se dit aux deux endroits ; une lecture réussie l’efface', async () => {
		moisMock.mockRejectedValueOnce(PANNE).mockRejectedValueOnce(PANNE).mockResolvedValue(etat([]));
		const r = monterLaPage();
		await r.findByTestId(`${PAGE}-other-unknown`);
		await ouvrirLaFenetre(r);
		await r.findByTestId(`${FENETRE}-other-unknown`);
		expect((r.getByTestId('invoice-validate-confirm') as HTMLButtonElement).disabled).toBe(false);
		await fireEvent.click(r.getByTestId('invoice-validate-cancel'));
		await fireEvent.click(r.getByTestId('invoice-validate-button'));
		await waitFor(() => expect(r.queryByTestId(`${PAGE}-other-unknown`)).toBeNull());
	});

	it('un échec ne remplace pas la remarque déjà affichée', async () => {
		moisMock.mockResolvedValueOnce(etat([AUTRE])).mockRejectedValue(PANNE);
		const r = monterLaPage();
		await r.findByTestId(`${PAGE}-other-invoice`);
		await ouvrirLaFenetre(r);
		await waitFor(() => expect(moisMock).toHaveBeenCalledTimes(2));
		await new Promise((ok) => setTimeout(ok, 20));
		r.getByTestId(`${FENETRE}-other-invoice`);
		expect(r.queryByTestId(`${FENETRE}-other-unknown`)).toBeNull();
		expect(r.queryByTestId(`${PAGE}-other-unknown`)).toBeNull();
	});

	it('une facture absente de l’état de son mois n’a pas été vérifiée', async () => {
		moisMock.mockResolvedValue(etat([], 777));
		const r = monterLaPage();
		await r.findByTestId(`${PAGE}-other-unknown`);
	});
});

it.each([
	['un brouillon ordinaire', { leaseId: null, leasePeriodStart: null }],
	['une facture de loyer validée', { status: 'validated' as const, invoiceNumber: 'F-1' }]
])('%s : aucune lecture', async (_nom, over) => {
	getInvoiceMock.mockResolvedValue(brouillon(over));
	const r = monterLaPage();
	await r.findByTestId('invoice-detail');
	await new Promise((ok) => setTimeout(ok, 20));
	expect(moisMock).not.toHaveBeenCalled();
	expect(r.queryByTestId(`${PAGE}-other-invoice`)).toBeNull();
});
