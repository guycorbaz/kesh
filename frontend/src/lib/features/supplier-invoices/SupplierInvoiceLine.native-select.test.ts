/**
 * Reprise de `main` dans l'Epic 85 (règle D1 de la 98-5, #1977) : les deux listes d'une ligne de
 * facture fournisseur (taux de TVA, compte de charge) passent par `NativeSelect`. Ce test prouve que
 * le choix se fait comme avec l'ancien `<select>` brut, et que chaque liste garde son nom accessible.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup, screen } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { emptyLine } from './supplier-invoice-form';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, n) => String(args[n] ?? '')) : fallback,
}));

import SupplierInvoiceLine from './SupplierInvoiceLine.svelte';

const COMPTES = [
	{ id: 41, number: '4000', name: 'Achats de marchandises', currency: null },
	{ id: 62, number: '6200', name: 'Véhicules', currency: null },
] as unknown as AccountResponse[];

function monter(over: Partial<{ rateNotValidMarked: boolean }> = {}) {
	const line = emptyLine();
	const onAccountChange = vi.fn();
	render(SupplierInvoiceLine, {
		props: {
			line,
			idx: 0,
			codes: [],
			showCode: false,
			vatMethod: null,
			pricesIncludeVat: false,
			expenseAccounts: COMPTES,
			invoiceDate: '2026-12-01',
			rates: ['2.60', '8.10'],
			extraRates: [],
			ratesDate: '2026-12-01',
			serverError: null,
			rateNotValidMarked: over.rateNotValidMarked ?? false,
			declaredBaseRefused: false,
			canRemove: false,
			onRemove: vi.fn(),
			onAccountChange,
			onChooseCode: vi.fn(),
			onAmountInput: vi.fn(),
		},
	});
	return { line, onAccountChange };
}

afterEach(() => cleanup());

describe('ligne de facture fournisseur — les listes passent par NativeSelect', () => {
	it('le taux : liste nommée, NativeSelect, le choix est porté sur la ligne et marqué touché', async () => {
		const { line } = monter();
		const taux = screen.getByRole('combobox', { name: 'Taux de TVA, ligne 1' }) as HTMLSelectElement;
		expect(taux.getAttribute('data-slot')).toBe('native-select');
		expect(taux.getAttribute('data-testid')).toBe('supplier-invoice-line-vat');
		expect(taux.value).toBe('0');
		await fireEvent.change(taux, { target: { value: '8.10' } });
		expect(taux.value).toBe('8.10');
		expect(line.vatRate).toBe('8.10');
		expect(line._rateTouched).toBe(true);
	});

	it('le taux refusé à la date est marqué invalide (bord rouge par aria-invalid)', () => {
		monter({ rateNotValidMarked: true });
		const taux = screen.getByRole('combobox', { name: 'Taux de TVA, ligne 1' });
		expect(taux.getAttribute('aria-invalid')).toBe('true');
		expect(taux.className).toContain('aria-invalid:border-destructive');
	});

	it('le compte de charge : liste nommée, NativeSelect, le choix appelle onAccountChange avec l’id', async () => {
		const { onAccountChange } = monter();
		const compte = screen.getByRole('combobox', { name: 'Compte de charge, ligne 1' }) as HTMLSelectElement;
		expect(compte.getAttribute('data-slot')).toBe('native-select');
		expect(compte.getAttribute('data-testid')).toBe('supplier-invoice-line-account');
		expect([...compte.options].map((o) => o.textContent?.trim())).toEqual([
			'Compte',
			'4000 Achats de marchandises',
			'6200 Véhicules',
		]);
		await fireEvent.change(compte, { target: { value: '62' } });
		expect(onAccountChange).toHaveBeenCalledTimes(1);
		expect(onAccountChange).toHaveBeenCalledWith(62);
	});

	it('aucun <select> hors NativeSelect dans la ligne', () => {
		monter();
		for (const s of document.querySelectorAll('select')) {
			expect(s.getAttribute('data-slot')).toBe('native-select');
		}
		expect(document.querySelectorAll('select').length).toBe(2);
	});
});
