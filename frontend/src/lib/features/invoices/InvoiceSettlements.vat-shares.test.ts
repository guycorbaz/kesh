/**
 * Story 85-5 (AC-11 b, C-5-14) — le détail d'un solde : les parts de `vatShares` (code, taux,
 * TVA corrigée), le taux écrit par `formatSwissRate` et le gabarit `common-vat-rate` de chaque
 * locale : « 8,1 % » en français, « 8.1 % » en allemand, en italien et en anglais (espace
 * ordinaire avant « % » dans les quatre langues, Story 85-9, #2053).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

const etat = vi.hoisted(() => ({ locale: 'fr-CH' }));
const GABARITS: Record<string, string> = {
	'fr-CH': '{ $rate } %',
	'de-CH': '{ $rate } %',
	'it-CH': '{ $rate } %',
	'en-CH': '{ $rate } %',
};

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => etat.locale,
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		const brut = k === 'common-vat-rate' ? GABARITS[etat.locale] : fallback;
		return args ? brut.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : brut;
	},
}));

import InvoiceSettlements from './InvoiceSettlements.svelte';
import type { InvoiceSettlementResponse } from './invoices.types';
import { codeDeFixture } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const solde: InvoiceSettlementResponse = {
	id: 7,
	journalEntryId: 70,
	amount: '18.10',
	settledOn: '2026-03-05',
	settlementType: 'write_off',
	writeOffNature: 'discount',
	feeAmount: '0.00',
	cancellable: true,
	cancelBlockedBy: null,
	cancelBlockedLabel: null,
	cancelBlockedDocumentId: null,
	vatShares: [{ ratePercent: '8.10', baseHt: '16.74', vatAmount: '1.36', vatCodeId: 3 }],
};

afterEach(() => cleanup());

describe('InvoiceSettlements — parts de TVA d’un solde (85-5)', () => {
	it('le taux d’une part sans code, à la forme de chaque locale (mutation : taux brut « 8.10 »)', () => {
		const parTaux: InvoiceSettlementResponse = {
			...solde,
			vatShares: [{ ratePercent: '8.10', baseHt: '16.74', vatAmount: '1.36', vatCodeId: null }],
		};
		for (const [locale, attendu] of [
			['fr-CH', '8,1 %'],
			['de-CH', '8.1 %'],
			['it-CH', '8.1 %'],
			['en-CH', '8.1 %'],
		] as const) {
			etat.locale = locale;
			const r = render(InvoiceSettlements, { settlements: [parTaux], canManage: true, onCancel: vi.fn() });
			expect(r.getByTestId('invoice-settlement-vat-share-rate').textContent?.trim()).toBe(attendu);
			cleanup();
		}
		etat.locale = 'fr-CH';
	});

	it('le code de la part et sa TVA corrigée (mutation : code ou montant omis)', () => {
		const codes = [codeDeFixture({ id: 3, code: 'NORMAL', kind: 'sale', rateCategory: 'normal' })];
		const r = render(InvoiceSettlements, { settlements: [solde], canManage: true, onCancel: vi.fn(), codes });
		const part = r.getByTestId('invoice-settlement-vat-share');
		expect(part.textContent).toContain('TVA corrigée');
		expect(part.textContent).not.toContain('#3');
		expect(r.getByTestId('invoice-settlement-vat-share-amount').textContent).toContain('1.36');
		// Revue de code P1 (L1) : le taux n'est écrit qu'une fois, dans le libellé du code.
		expect(r.queryByTestId('invoice-settlement-vat-share-rate')).toBeNull();
		expect(part.textContent).toMatch(/:\s*1\.36/);
		// Revue de code P3 (L7) : « TVA corrigée » ne se colle pas au libellé du code.
		expect(part.textContent).toMatch(/TVA corrigée\s+—\s+\S/);
	});

	it('un règlement et un solde sans part ne montrent aucune TVA (mutation : liste vide rendue)', () => {
		const r = render(InvoiceSettlements, {
			settlements: [
				{ ...solde, id: 1, settlementType: 'internal_account', writeOffNature: null, vatShares: [] },
				{ ...solde, id: 2, writeOffNature: 'bank_fees', vatShares: [] },
			],
			canManage: true,
			onCancel: vi.fn(),
		});
		expect(r.queryByTestId('invoice-settlement-vat-shares')).toBeNull();
	});
});
