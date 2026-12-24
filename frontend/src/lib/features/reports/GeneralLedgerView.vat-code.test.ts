// Story 81-5b (AC-2) — la colonne « Code TVA » du grand livre : absente sans
// ligne codée ; présente dès qu'une ligne du rapport rendu en porte un, après
// « Libellé » et « Justificatifs », avant « Contrepartie » ; chaque `colspan`
// dérivé (mécanique de « Justificatifs », 55-3b).

import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Consultation' } },
}));
const api = vi.hoisted(() => ({ getAccountSummary: vi.fn() }));
vi.mock('./reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('./reports.api')>();
	return { ...orig, getAccountSummary: api.getAccountSummary };
});

import GeneralLedgerView from './GeneralLedgerView.svelte';
import type { GeneralLedgerDto, LedgerLine, LedgerSection } from './reports.types';

function line(over: Partial<LedgerLine> = {}): LedgerLine {
	return {
		lineId: 1,
		entryId: 1,
		entryDate: '2026-03-04',
		fiscalYearId: 1,
		fiscalYearName: 'Exercice 2026',
		entryNumber: 12,
		journal: 'Ventes',
		description: 'Vente mars',
		counterpart: ['1100'],
		debit: '0.00',
		credit: '100.00',
		runningBalance: '-100.00',
		letteringCode: null,
		...over,
	};
}

function section(over: Partial<LedgerSection> = {}): LedgerSection {
	return {
		accountId: 30,
		accountNumber: '3000',
		accountName: 'Ventes',
		accountType: 'Revenue',
		active: true,
		balanceSide: 'credit',
		opening: '0.00',
		lines: [line()],
		totalDebit: '0.00',
		totalCredit: '100.00',
		closing: '100.00',
		unnaturalBalance: false,
		fiscalYearBreaks: [],
		lineCount: 1,
		...over,
	};
}

function dto(sections: LedgerSection[]): GeneralLedgerDto {
	return { period: { from: '2026-01-01', to: '2026-12-31' }, sections };
}

function headers(root: HTMLElement, accountNumber = '3000'): string[] {
	return Array.from(
		root.querySelector(`[data-testid="ledger-section-${accountNumber}"] thead`)!.querySelectorAll('th'),
	).map((th) => th.textContent?.trim() ?? '');
}

function span(tr: Element): number {
	return Array.from(tr.children).reduce((n, td) => n + Number(td.getAttribute('colspan') ?? '1'), 0);
}

/** Une section à rupture d'exercice, la seconde ligne codée. */
function sectionCodee(over: Partial<LedgerLine> = {}): LedgerSection {
	return section({
		lines: [
			line({ lineId: 1, fiscalYearId: 1 }),
			line({ lineId: 2, entryId: 2, fiscalYearId: 2, vatCode: 'V81', ...over }),
		],
		fiscalYearBreaks: [{ date: '2025-12-31', closingFiscalYearId: 1, closingBalance: '100.00' }],
		lineCount: 2,
	});
}

describe('GeneralLedgerView — colonne « Code TVA » (Story 81-5b, AC-2)', () => {
	it('sans ligne codée : 9 en-têtes, pas de « Code TVA » (mutation : colonne toujours présente)', () => {
		const { container, queryByTestId } = render(GeneralLedgerView, { dto: dto([section()]) });
		expect(headers(container)).toHaveLength(9);
		expect(headers(container)).not.toContain('Code TVA');
		expect(queryByTestId('ledger-vat-code-1')).toBeNull();
	});

	it('une ligne codée : « Code TVA » après « Libellé », avant « Contrepartie » ; le code sous son en-tête', () => {
		const { container, getByTestId } = render(GeneralLedgerView, { dto: dto([sectionCodee()]) });
		const ths = headers(container);
		expect(ths).toHaveLength(10);
		expect(ths.indexOf('Code TVA')).toBe(ths.indexOf('Libellé') + 1);
		expect(ths.indexOf('Contrepartie')).toBe(ths.indexOf('Code TVA') + 1);
		expect(ths.at(-1)).toBe('Lettrage');
		const cellule = getByTestId('ledger-vat-code-2');
		expect(cellule.textContent?.trim()).toBe('V81');
		const tr = cellule.closest('tr')!;
		expect(Array.from(tr.children).indexOf(cellule)).toBe(ths.indexOf('Code TVA'));
		expect(getByTestId('ledger-vat-code-1').textContent?.trim()).toBe('');
	});

	it('avec « Justificatifs » : « Code TVA » vient après lui (11 en-têtes)', () => {
		const { container } = render(GeneralLedgerView, {
			dto: dto([sectionCodee({ hasDocuments: true })]),
		});
		const ths = headers(container);
		expect(ths).toHaveLength(11);
		expect(ths.indexOf('Justificatifs')).toBe(ths.indexOf('Libellé') + 1);
		expect(ths.indexOf('Code TVA')).toBe(ths.indexOf('Justificatifs') + 1);
		expect(ths.indexOf('Contrepartie')).toBe(ths.indexOf('Code TVA') + 1);
	});

	it('chaque rangée du corps et du pied (ouverture, rupture, total, devise) couvre exactement les en-têtes', () => {
		const usd = section({
			accountId: 31,
			accountNumber: '1021',
			currency: 'USD',
			openingCurrency: '0.0000',
			lines: [
				line({
					lineId: 31,
					vatCode: 'V81',
					debitCurrency: '0.0000',
					creditCurrency: '200.0000',
					exchangeRate: '0.9500000000',
					rateSource: 'manual',
					runningBalanceCurrency: '1300.0000',
				}),
			],
			totalDebitCurrency: '0.0000',
			totalCreditCurrency: '200.0000',
			closingCurrency: '1300.0000',
		});
		for (const s of [sectionCodee(), sectionCodee({ hasDocuments: true }), usd]) {
			const { container, unmount } = render(GeneralLedgerView, { dto: dto([s]) });
			const table = container.querySelector(`[data-testid="ledger-section-${s.accountNumber}"] table`)!;
			const n = table.querySelectorAll('thead th').length;
			const rows = table.querySelectorAll('tbody tr, tfoot tr');
			expect(rows.length).toBeGreaterThan(3);
			for (const tr of rows) expect(span(tr)).toBe(n);
			unmount();
		}
	});

	it('deux sections, une seule codée : même nombre d’en-têtes (condition sur le rapport)', () => {
		const { container } = render(GeneralLedgerView, {
			dto: dto([sectionCodee(), section({ accountId: 11, accountNumber: '1100', lines: [line({ lineId: 9 })] })]),
		});
		expect(headers(container, '1100')).toEqual(headers(container, '3000'));
		expect(headers(container, '1100')).toContain('Code TVA');
	});
});
