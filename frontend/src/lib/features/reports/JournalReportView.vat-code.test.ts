// Story 81-5b (AC-2) — la cellule du code TVA au journal : absente sans ligne
// codée, posée sur toutes les lignes du rapport dès qu'une ligne en porte un
// (vide ailleurs), nommée elle-même (`title`, `sr-only`), et le `colspan` de la
// ligne en devise dérivé du nombre de cellules.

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

import JournalReportView from './JournalReportView.svelte';
import type { JournalEntryLineRow, JournalReportDto } from './reports.types';

function ligne(over: Partial<JournalEntryLineRow> = {}): JournalEntryLineRow {
	return {
		accountId: 1,
		accountNumber: '1100',
		accountName: 'Débiteurs',
		debit: '108.10',
		credit: '0.00',
		lineOrder: 0,
		...over,
	};
}

function makeDto(lines: JournalEntryLineRow[]): JournalReportDto {
	return {
		period: { fiscalYearId: 1, startDate: '2026-01-01', endDate: '2026-12-31' },
		journals: [
			{
				journal: 'Ventes',
				entries: [{ entryId: 1, entryNumber: 7, entryDate: '2026-02-10', description: 'Vente', lines }],
				sectionTotalDebit: '108.10',
				sectionTotalCredit: '108.10',
			},
		],
		grandTotalDebit: '108.10',
		grandTotalCredit: '108.10',
	};
}

const VENTE = ligne({
	accountId: 2,
	accountNumber: '3000',
	accountName: 'Ventes',
	debit: '0.00',
	credit: '100.00',
	lineOrder: 1,
});

describe('JournalReportView — code TVA de la ligne (Story 81-5b, AC-2)', () => {
	it('sans ligne codée : aucune cellule du code (mutation : cellule toujours posée)', () => {
		const { queryAllByTestId, container } = render(JournalReportView, { dto: makeDto([ligne(), VENTE]) });
		expect(queryAllByTestId('journal-line-vat-code')).toHaveLength(0);
		for (const tr of container.querySelectorAll('tbody tr')) expect(tr.children).toHaveLength(4);
	});

	it('une ligne codée : la cellule sur toutes les lignes, le code sur la sienne, nommée par title et sr-only', () => {
		const { getAllByTestId } = render(JournalReportView, {
			dto: makeDto([ligne(), { ...VENTE, vatCode: 'V81' }]),
		});
		const cellules = getAllByTestId('journal-line-vat-code');
		expect(cellules).toHaveLength(2);
		const [vide, codee] = cellules;
		expect(vide.textContent?.trim()).toBe('');
		expect(vide.getAttribute('title')).toBeNull();
		expect(codee.getAttribute('title')).toBe('Code TVA V81');
		expect(codee.querySelector('.sr-only')?.textContent?.trim()).toBe('Code TVA V81');
		expect(codee.querySelector('[aria-hidden="true"]')?.textContent?.trim()).toBe('V81');
		// Après « Crédit » : la dernière cellule de la ligne.
		const tr = codee.closest('tr')!;
		expect(tr.children).toHaveLength(5);
		expect(tr.lastElementChild).toBe(codee);
	});

	it('ligne en devise : son colspan couvre les cellules après la première, avec ou sans la cellule du code (mutation : `colspan="3"` en dur)', () => {
		const fx = ligne({
			currency: 'USD',
			amountCurrency: '100.0000',
			exchangeRate: '0.9100000000',
			rateSource: 'afc',
		});
		for (const [lignes, attendu] of [
			[[fx, VENTE], 3],
			[[fx, { ...VENTE, vatCode: 'V81' }], 4],
		] as const) {
			const { getByTestId, unmount } = render(JournalReportView, { dto: makeDto([...lignes]) });
			const tr = getByTestId('journal-fx-line');
			expect(tr.children[1].getAttribute('colspan')).toBe(String(attendu));
			expect(tr.previousElementSibling!.children).toHaveLength(attendu + 1);
			unmount();
		}
	});
});
