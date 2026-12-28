/**
 * Story 86-4b — avis de méthode du formulaire de facture (AC-1).
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 3000, number: '3000', name: 'Ventes', companyId: 1, accountType: 'Revenue', active: true, role: null, postable: true, parentId: null, version: 1, createdAt: '', updatedAt: '' },
	]),
}));
const updateInvoiceMock = vi.fn();
const createInvoiceMock = vi.fn();
const getInvoiceMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: async () => ({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000, roundTo5Centimes: false }),
	getInvoice: (id: number) => getInvoiceMock(id),
	createInvoice: (req: unknown) => createInvoiceMock(req),
	updateInvoice: (id: number, req: unknown) => updateInvoiceMock(id, req),
}));
const getContactMock = vi.fn();
const listContactsMock = vi.fn();
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: (id: number) => getContactMock(id),
	listContacts: (q: unknown) => listContactsMock(q),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => [{ rate: '8.10' }, { rate: '2.60' }, { rate: '0.00' }]),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: vi.fn(async () => ({ items: [], total: 0, limit: 20, offset: 0 })),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
const getVatStatusMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (d: string) => getVatStatusMock(d),
}));
const listVatCodesMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (d?: string) => listVatCodesMock(d),
	proposeVatCode: vi.fn(async () => ({ vatCodeId: null, source: null, method: null })),
}));

import InvoiceForm from './InvoiceForm.svelte';

/**
 * Story 86-4b (AC-1, mutation M9) — l'avis de méthode du formulaire de facture : visible à une date
 * en TDFN convenue, absent en effective, en reçu, pour une société non assujettie ; lu sur le statut
 * de LA DATE DU CHAMP (`statusNow`), jamais sur `vat.status` brut, qui garde la date d'avant.
 */
const setting = (method: string, consideration = 'agreed') => ({
	year: 2027,
	method,
	periodicity: 'half_yearly',
	consideration,
	receivedAuthorizedOn: null,
	afcReference: null,
	pricesIncludeVat: false,
	roundPayableTo5ct: false,
});
const TDFN = { subject: true, reason: null, registration: null, setting: setting('net_tax_rate') };
const EFFECTIVE = { subject: true, reason: null, registration: null, setting: setting('effective') };
const RECU = { subject: true, reason: null, registration: null, setting: setting('net_tax_rate', 'received') };
const NON_ASSUJETTI = { subject: false, reason: 'not_registered', registration: null, setting: null };

async function settle() {
	await new Promise((r) => setTimeout(r, 60));
}
const avis = (c: HTMLElement) => c.querySelector('[data-testid="vat-method-notice-sale"]');
const champDate = (c: HTMLElement) => c.querySelector('#invoice-date') as HTMLInputElement;

beforeEach(() => {
	vi.clearAllMocks();
	listVatCodesMock.mockResolvedValue([]);
	listContactsMock.mockResolvedValue({ items: [], total: 0, offset: 0, limit: 50 });
});

describe('InvoiceForm — avis de méthode (Story 86-4b, AC-1)', () => {
	it('date en TDFN convenue : l’avis « sale » est affiché', async () => {
		getVatStatusMock.mockResolvedValue(TDFN);
		const { container } = render(InvoiceForm, {});
		await settle();
		await settle();
		expect(avis(container)?.textContent).toContain('sans ligne de TVA');
	});

	it.each([
		['effective', EFFECTIVE],
		['reçu', RECU],
		['non assujetti', NON_ASSUJETTI],
	])('%s : aucun avis', async (_n, statut) => {
		getVatStatusMock.mockResolvedValue(statut);
		const { container } = render(InvoiceForm, {});
		await settle();
		await settle();
		expect(avis(container)).toBeNull();
	});

	it('changement de date en vol : l’avis suit la date du champ, non le statut d’avant (M9)', async () => {
		getVatStatusMock.mockResolvedValue(TDFN);
		const { container } = render(InvoiceForm, {});
		await settle();
		await settle();
		expect(avis(container)).not.toBeNull();
		// Nouvelle date : lecture en vol. `vat.status` garde la réponse TDFN de la date d'avant ;
		// l'avis ne doit plus s'afficher tant que la réponse de la nouvelle date n'est pas reçue.
		let resoudre!: (v: unknown) => void;
		getVatStatusMock.mockReturnValueOnce(new Promise((r) => (resoudre = r)));
		await fireEvent.input(champDate(container), { target: { value: '2028-02-01' } });
		await settle();
		expect(avis(container)).toBeNull();
		resoudre(TDFN);
		await settle();
		expect(avis(container)).not.toBeNull();
	});

	// Revue de code P1 (temps A, LOW-1) : ce sens ne garde PAS la mutation M9 (le statut d'avant est
	// effectif : aucun avis, statut gardé ou brut) ; il garde l'attente de la réponse de la date
	// nouvelle. M9 est gardée par le seul test précédent (TDFN → date en vol).
	it('date effective puis date en TDFN en vol : aucun avis avant la réponse, l’avis à la réponse', async () => {
		getVatStatusMock.mockResolvedValue(EFFECTIVE);
		const { container } = render(InvoiceForm, {});
		await settle();
		await settle();
		let resoudre!: (v: unknown) => void;
		getVatStatusMock.mockReturnValueOnce(new Promise((r) => (resoudre = r)));
		await fireEvent.input(champDate(container), { target: { value: '2028-02-01' } });
		await settle();
		expect(avis(container)).toBeNull();
		resoudre(TDFN);
		await settle();
		expect(avis(container)).not.toBeNull();
	});
});
