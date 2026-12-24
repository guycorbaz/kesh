// Story 74-4b (AC-3 bis) — la bulle « i » du compte de charge d'une ligne de facture fournisseur : rien sans
// compte ; le compte choisi, sa « i », date = date de la facture, liens en nouvel onglet.
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn(), notifyWarning: vi.fn() }));
vi.mock('./supplier-invoices.api', () => ({ scanQrSupplierInvoice: vi.fn() }));
vi.mock('./supplier-invoice-scan', () => ({ decodeQrFromImageFile: vi.fn(), scanToPrefill: vi.fn() }));
vi.mock('$lib/features/contacts/contacts.api', () => ({ createContact: vi.fn(), listContacts: vi.fn() }));
// Story tva1-2b (#395) : le formulaire recharge ses taux à la date par le store (fichier).
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => []),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Comptable' } },
}));
const summaryMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('$lib/features/reports/reports.api')>();
	return { ...orig, getAccountSummary: summaryMock };
});

import SupplierInvoiceForm from './SupplierInvoiceForm.svelte';

const ACCOUNT = { id: 40, number: '4000', name: 'Achats', accountType: 'Expense', active: true, postable: true };

/** Revue P1 (A4, B3) — une lecture réussie, avec un mouvement : la bulle a des liens dont on lit `target`. */
const SUMMARY = {
	accountId: 40,
	number: '4000',
	name: 'Achats',
	accountType: 'Expense',
	active: true,
	date: '2026-05-20',
	fiscalYear: null,
	from: '2026-05-20',
	balanceSide: 'debit',
	opening: '0',
	balance: '12.00',
	movementCount: 1,
	lastMovements: [
		{
			lineId: 5,
			entryId: 3,
			entryDate: '2026-05-20',
			entryNumber: 1,
			fiscalYearName: '2026',
			description: 'Fournitures',
			debit: '12.00',
			credit: '0.00',
			amount: '12.00',
		},
	],
};

describe('SupplierInvoiceForm — bulle « i » (74-4b, AC-3 bis)', () => {
	it('rien sans compte ; le compte choisi, sa « i » à la date de la facture, en nouvel onglet', async () => {
		summaryMock.mockResolvedValue(SUMMARY);
		const { getAllByTestId, getByTestId, queryByTestId } = render(SupplierInvoiceForm, {
			props: {
				suppliers: [],
				expenseAccounts: [ACCOUNT as never],
				vatRates: [],
				projects: [],
				document: null,
				proposals: [],
				onSubmit: vi.fn(async () => {}),
			},
		});
		// Mutation : « i » rendue sans compte → rouge.
		expect(queryByTestId('supplier-invoice-line-account-info-0')).toBeNull();
		await fireEvent.input(getByTestId('supplier-invoice-date'), { target: { value: '2026-05-20' } });
		const select = getAllByTestId('supplier-invoice-line-account')[0] as HTMLSelectElement;
		select.value = '40';
		await fireEvent.change(select);
		const btn = getByTestId('supplier-invoice-line-account-info-0');
		expect(btn.getAttribute('title')).toBe('Achats');
		await fireEvent.click(btn);
		await new Promise((r) => setTimeout(r, 0));
		expect(summaryMock).toHaveBeenLastCalledWith(40, '2026-05-20');
		// Mutation : `newTab` retiré du site → la saisie se perdrait en suivant un lien, rouge.
		for (const id of ['movement-5', 'ledger']) {
			const a = getByTestId(`supplier-invoice-line-account-info-0-${id}`);
			expect(a.getAttribute('target')).toBe('_blank');
			expect(a.getAttribute('rel')).toBe('noopener');
		}
	});
});
