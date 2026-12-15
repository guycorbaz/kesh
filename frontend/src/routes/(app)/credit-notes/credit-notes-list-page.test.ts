// Story v0171 (#879) — la liste des avoirs affiche la date en forme suisse
// (`02.03.2026`, jamais `2026-03-02`). Mutation M5 : retirer `formatSwissDate` du site
// rougit ce test.
//
// Story 90-1 (#1874, AC 9) — la colonne « Total TTC » montre le total TVA comprise de
// l'avoir (`totalTtc`), jamais le hors taxe (`totalAmount`).
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { goto } from '$app/navigation';
import { render, fireEvent } from '@testing-library/svelte';
import Big from 'big.js';
import type { CreditNoteListItemResponse } from '$lib/features/credit-notes/credit-notes.types';
import { formatSwissAmount } from '$lib/features/journal-entries/balance';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
const listMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/credit-notes/credit-notes.api', () => ({
	listCreditNotes: () => listMock(),
}));
const UN_AVOIR = {
	id: 3,
	contactId: 1,
	invoiceId: 5,
	creditNoteNumber: 'AV-2026-003',
	status: 'issued',
	date: '2026-03-02',
	totalAmount: '1000.00',
	totalTtc: '1081.00',
} satisfies CreditNoteListItemResponse;
beforeEach(() => {
	vi.mocked(goto).mockClear();
	listMock.mockResolvedValue({ items: [UN_AVOIR], total: 1, offset: 0, limit: 100 });
});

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

// Story 98-8 (#2061) — une ligne d'avoir s'ouvre au clavier par son lien « Voir ».
describe('liste des avoirs — la ligne au clavier (98-8, #2061)', () => {
	it('AC2/AC4 — un lien « Voir » par ligne, nommé par le numéro de l’avoir (mutation : lien retiré)', async () => {
		const { findByTestId } = render(Page);
		const lien = await findByTestId('credit-note-open');
		expect(lien.tagName).toBe('A');
		expect(lien.getAttribute('href')).toBe('/credit-notes/3');
		expect(lien.getAttribute('aria-label')).toBe('Voir l’avoir AV-2026-003');
	});

	it('AC4 — un avoir sans numéro est nommé par son #id', async () => {
		listMock.mockResolvedValue({
			items: [{ ...UN_AVOIR, id: 8, creditNoteNumber: null }],
			total: 1,
			offset: 0,
			limit: 100,
		});
		const { findByTestId } = render(Page);
		const lien = await findByTestId('credit-note-open');
		expect(lien.getAttribute('aria-label')).toBe('Voir l’avoir #8');
	});

	it('AC2 — la ligne s’ouvre une fois à la souris ; le lien et son icône n’appellent pas `goto` (mutation : garde `closest` retirée)', async () => {
		const { findByTestId, getByTestId } = render(Page);
		const lien = await findByTestId('credit-note-open');
		lien.addEventListener('click', (e) => e.preventDefault());
		await fireEvent.click(lien);
		await fireEvent.click(lien, { ctrlKey: true });
		await fireEvent.click(lien.querySelector('svg') as SVGElement);
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.click(getByTestId('credit-note-row-total'));
		expect(vi.mocked(goto).mock.calls).toEqual([['/credit-notes/3']]);
	});

	it('le lien est dans la dernière colonne, après les cellules de données', async () => {
		const { findByTestId } = render(Page);
		const lien = await findByTestId('credit-note-open');
		const cellule = lien.closest('td') as HTMLElement;
		expect(cellule.nextElementSibling).toBeNull();
		expect(cellule.previousElementSibling?.getAttribute('data-testid')).toBe('credit-note-row-total');
	});
});
