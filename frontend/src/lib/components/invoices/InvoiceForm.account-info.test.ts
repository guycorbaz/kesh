// Story 74-4b (AC-3) — la bulle « i » du compte de produit d'une ligne de facture : le compte choisi, sinon le
// compte par défaut des réglages ; rien sans l'un ni l'autre ; date = date de la facture ; liens en nouvel onglet.
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));
const fetchAccountsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
}));
const getInvoiceSettingsMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
	getInvoice: vi.fn(),
	createInvoice: vi.fn(),
	updateInvoice: vi.fn(),
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(async () => ({ id: 1, name: 'Client' })),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 50 })),
}));
// Story tva1-2b (#395) : le formulaire charge ses taux par le chargeur daté, qui importe le
// fichier du store.
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => [{ rate: '8.10' }]),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: vi.fn(async () => ({ items: [], total: 0, limit: 20, offset: 0 })),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Comptable' } },
}));
const summaryMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('$lib/features/reports/reports.api')>();
	return { ...orig, getAccountSummary: summaryMock };
});

import InvoiceForm from './InvoiceForm.svelte';

function acc(id: number, number: string, name: string): AccountResponse {
	return {
		id,
		number,
		name,
		companyId: 1,
		accountType: 'Revenue',
		active: true,
		role: null,
		postable: true,
		parentId: null,
		version: 1,
		createdAt: '',
		updatedAt: '',
	} as AccountResponse;
}
const DEFAULT_REVENUE = acc(3000, '3000', 'Ventes');
const SERVICES = acc(3200, '3200', 'Honoraires');

function invoiceWith(accountIds: (number | null)[]): InvoiceResponse {
	return {
		id: 7,
		companyId: 1,
		contactId: 1,
		invoiceNumber: null,
		status: 'draft',
		date: '2026-06-15',
		dueDate: null,
		paymentTerms: null,
		projectId: null,
		totalAmount: '100.00',
		version: 1,
		lines: accountIds.map((a, i) => ({
			id: i + 1,
			invoiceId: 7,
			position: i + 1,
			description: `Ligne ${i + 1}`,
			quantity: '1',
			unitPrice: '100.00',
			vatRate: '8.10',
			lineTotal: '100.00',
			revenueAccountId: a,
			createdAt: '',
		})),
	} as unknown as InvoiceResponse;
}

const settle = () => new Promise((r) => setTimeout(r, 50));

beforeEach(() => {
	vi.clearAllMocks();
	fetchAccountsMock.mockResolvedValue([DEFAULT_REVENUE, SERVICES]);
	summaryMock.mockResolvedValue({
		accountId: 3200,
		number: '3200',
		name: 'Honoraires',
		accountType: 'Revenue',
		active: true,
		date: '2026-06-15',
		fiscalYear: null,
		from: '2026-06-15',
		balanceSide: 'credit',
		opening: '0',
		balance: '0',
		movementCount: 0,
		lastMovements: [],
	});
});

describe('InvoiceForm — bulle « i » (74-4b, AC-3)', () => {
	it('compte choisi : sa « i », date = date de la facture, nouvel onglet', async () => {
		getInvoiceSettingsMock.mockResolvedValue({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000 });
		const { getByTestId } = render(InvoiceForm, { invoice: invoiceWith([3200]) });
		await settle();
		const btn = getByTestId('invoice-line-account-info-0');
		expect(btn.getAttribute('title')).toBe('Honoraires');
		await fireEvent.click(btn);
		await settle();
		expect(summaryMock).toHaveBeenLastCalledWith(3200, '2026-06-15');
		expect(getByTestId('invoice-line-account-info-0-ledger').getAttribute('target')).toBe('_blank');
	});

	it('compte `null` : la « i » du compte par défaut des réglages ; sans défaut connu, rien', async () => {
		getInvoiceSettingsMock.mockResolvedValue({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000 });
		const r = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		// Mutation : compte par défaut ignoré → rouge.
		const btn = r.getByTestId('invoice-line-account-info-0');
		expect(btn.getAttribute('title')).toBe('Ventes');
		r.unmount();
		getInvoiceSettingsMock.mockResolvedValue({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: null });
		const r2 = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		expect(r2.queryByTestId('invoice-line-account-info-0')).toBeNull();
	});
});
