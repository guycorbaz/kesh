// Story v0171 (#879) — la liste des avoirs affiche la date en forme suisse
// (`02.03.2026`, jamais `2026-03-02`). Mutation M5 : retirer `formatSwissDate` du site
// rougit ce test.
//
// Story 90-1 (#1874, AC 9) — la colonne « Total TTC » montre le total TVA comprise de
// l'avoir (`totalTtc`), jamais le hors taxe (`totalAmount`).
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import Big from 'big.js';
import type { CreditNoteListItemResponse } from '$lib/features/credit-notes/credit-notes.types';
import { formatSwissAmount } from '$lib/features/journal-entries/balance';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
vi.mock('$lib/features/credit-notes/credit-notes.api', () => ({
	listCreditNotes: () =>
		Promise.resolve({
			items: [
				{
					id: 3,
					contactId: 1,
					invoiceId: 5,
					creditNoteNumber: 'AV-2026-003',
					status: 'issued',
					date: '2026-03-02',
					totalAmount: '1000.00',
					totalTtc: '1081.00',
				} satisfies CreditNoteListItemResponse,
			],
			total: 1,
			offset: 0,
			limit: 100,
		}),
}));

import Page from './+page.svelte';

describe('liste des avoirs — date (v0171)', () => {
	it('`2026-03-02` s’affiche `02.03.2026` (mutation M5)', async () => {
		const { findByTestId, container } = render(Page);
		const row = await findByTestId('credit-note-row');
		expect(row.textContent).toContain('02.03.2026');
		expect(container.textContent).not.toContain('2026-03-02');
	});
});

describe('liste des avoirs — la colonne Total TTC (90-1, #1874)', () => {
	it('la cellule lit le TTC, jamais le HT (mutation : `cn.totalAmount` remis)', async () => {
		const { findByTestId } = render(Page);
		const cellule = await findByTestId('credit-note-row-total');
		const ttc = formatSwissAmount(new Big('1081.00'));
		expect(ttc).toBe('1’081.00');
		expect(cellule.textContent?.trim()).toBe(ttc);
		expect(cellule.textContent).not.toContain(formatSwissAmount(new Big('1000.00')));
	});

	it('l’en-tête se lit « Total TTC » en correspondance exacte', async () => {
		const { findByTestId, getByText, queryByText } = render(Page);
		await findByTestId('credit-note-row');
		expect(getByText('Total TTC', { exact: true }).tagName).toBe('TH');
		expect(queryByText('Total HT', { exact: true })).toBeNull();
	});
});
