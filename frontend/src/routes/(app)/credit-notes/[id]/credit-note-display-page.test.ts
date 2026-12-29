// Story v0171 (#866, #879) — la fiche d'un avoir : la quantité d'une ligne lisible
// (`1.0000` → `1`, `readableAmount`) et la date en forme suisse (`02.03.2026`,
// `formatSwissDate`). Mutations M4/M5 : retirer le helper d'un site rougit le test qui
// le nomme.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { CreditNoteResponse } from '$lib/features/credit-notes/credit-notes.types';
import Big from 'big.js';
import { formatSwissAmount } from '$lib/features/journal-entries/balance';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: { id: '3' }, url: new URL('http://localhost/credit-notes/3') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
// Story 85-5 : les libellés des codes et la date de la facture, lus en complément.
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(async () => []) }));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoice: vi.fn(async () => ({ date: '2026-03-01' })),
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn() }));
// Story 87-1b (site 3) — le statut TVA aux dates de l'avoir et de sa vente ; convenu par défaut.
const getVatStatusMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (d?: string) => getVatStatusMock(d),
}));
const getMock = vi.fn();
vi.mock('$lib/features/credit-notes/credit-notes.api', () => ({
	getCreditNote: (id: number) => getMock(id),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => []),
}));
// Story 56-2 (AC-3) — la période du lien de compte, résolue par `AccountLink` (cache de la 56-1), et
// l'utilisateur connecté dont dépend ce cache.
const listFiscalYearsMock = vi.hoisted(() => vi.fn(async () => [] as unknown[]));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: () => listFiscalYearsMock(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Admin' } },
}));

import Page from './+page.svelte';

function ligne(position: number, quantity: string) {
	return {
		position,
		description: `Ligne ${position}`,
		quantity,
		unitPrice: '10.00',
		vatRate: '8.10',
		lineTotal: '10.00',
		revenueAccountId: null,
	};
}

function avoir(over: Partial<CreditNoteResponse> = {}): CreditNoteResponse {
	return {
		id: 3,
		contactId: 1,
		invoiceId: 5,
		creditNoteNumber: 'AV-2026-003',
		status: 'issued',
		date: '2026-03-02',
		totalAmount: '10.00',
		totalTtc: '10.80',
		journalEntryId: 9,
		version: 1,
		createdAt: '2026-03-02T09:00:00',
		lines: [],
		...over,
	};
}

function statutTva(date: string, consideration: 'agreed' | 'received') {
	return {
		date,
		subject: true,
		reason: null,
		registration: { id: 1, registeredFrom: '2026-01-01', registeredTo: null },
		setting: { year: Number(date.slice(0, 4)), method: 'effective', periodicity: 'quarterly', consideration, receivedAuthorizedOn: null, afcReference: null, pricesIncludeVat: false, roundPayableTo5ct: false },
	};
}

beforeEach(() => {
	getVatStatusMock.mockImplementation(async (d: string) => statutTva(d, 'agreed'));
});

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

// Story 87-1b (AC-6, site 3) — la mention de l'avoir, lue à sa date et à celle de sa vente.
describe('fiche d’un avoir — mention du mode reçu (87-1b)', () => {
	it('avoir daté d’une année en reçu : la mention de l’avoir', async () => {
		getVatStatusMock.mockImplementation(async (d: string) => statutTva(d, d === '2026-03-02' ? 'received' : 'agreed'));
		getMock.mockResolvedValue(avoir());
		const r = render(Page);
		const m = await r.findByTestId('vat-received-notice');
		expect(m.dataset.piece).toBe('credit_note');
		expect(m.textContent).toContain("la TVA encore en attente n'est plus due");
		expect(getVatStatusMock).toHaveBeenCalledWith('2026-03-02');
	});

	it('vente en reçu, avoir en convenu : la mention, par la vente (décision C-0-21)', async () => {
		getVatStatusMock.mockImplementation(async (d: string) => statutTva(d, d === '2026-03-01' ? 'received' : 'agreed'));
		getMock.mockResolvedValue(avoir());
		const r = render(Page);
		await r.findByTestId('vat-received-notice');
		expect(getVatStatusMock).toHaveBeenCalledWith('2026-03-01');
	});

	it('les deux dates en convenu : aucune mention', async () => {
		getMock.mockResolvedValue(avoir());
		const r = render(Page);
		await r.findByTestId('credit-note-date');
		await waitFor(() => expect(getVatStatusMock).toHaveBeenCalledTimes(2));
		await new Promise((res) => setTimeout(res, 0));
		expect(r.queryByTestId('vat-received-notice')).toBeNull();
	});
});

describe('fiche d’un avoir — affichage (v0171)', () => {
	it('quantité `1.0000` ⇒ `1`, `2.5000` ⇒ `2.5`, `33.3333` gardé (mutation M4)', async () => {
		getMock.mockResolvedValue(
			avoir({ lines: [ligne(1, '1.0000'), ligne(2, '2.5000'), ligne(3, '33.3333')] }),
		);
		const { findAllByTestId, container } = render(Page);
		const cells = await findAllByTestId('credit-note-line-quantity');
		expect(cells.map((c) => c.textContent?.trim())).toEqual(['1', '2.5', '33.3333']);
		expect(container.textContent).not.toContain('1.0000');
	});

	// #2227 — comme la fiche d'une facture : la fraction de centime ne s'arrondit pas à l'affichage.
	it('prix unitaire `0.1250` ⇒ `0.1250`, `12.5000` ⇒ `12.50` (mutation : `formatCreditNoteTotal`)', async () => {
		getMock.mockResolvedValue(
			avoir({
				lines: [
					{ ...ligne(1, '100.0000'), unitPrice: '0.1250', lineTotal: '12.5000' },
					{ ...ligne(2, '1.0000'), unitPrice: '12.5000', lineTotal: '12.5000' },
				],
			}),
		);
		const { findAllByTestId } = render(Page);
		const prix = await findAllByTestId('credit-note-line-unit-price');
		expect(prix.map((c) => c.textContent?.trim())).toEqual(['0.1250', '12.50']);
	});

	it('date `02.03.2026`, jamais l’ISO (mutation M5 : site `creditNote.date`)', async () => {
		getMock.mockResolvedValue(avoir());
		const { findByTestId, container } = render(Page);
		expect((await findByTestId('credit-note-date')).textContent?.trim()).toBe('02.03.2026');
		expect(container.textContent).not.toContain('2026-03-02');
	});
});

// Story 49-1c (#1242, T9, AC5) — un commentaire repris de la facture : une cellule sur
// toutes les colonnes, sans montant ni compte ; la ligne chiffrée voisine est inchangée.
describe('fiche d’un avoir — ligne de commentaire (49-1c)', () => {
	function texte(position: number, lineType: 'comment' | 'heading', description: string) {
		return {
			...ligne(position, '0.0000'),
			lineType,
			description,
			unitPrice: '0.0000',
			vatRate: '0.00',
			lineTotal: '0.0000',
		};
	}

	// Story 85-5 : sept colonnes, la colonne *Code TVA* comprise.
	it('le commentaire et le titre tiennent une cellule colspan 7 ; la ligne chiffrée garde ses sept cellules', async () => {
		getMock.mockResolvedValue(
			avoir({
				lines: [
					{ ...ligne(1, '1.0000'), lineType: 'priced' },
					texte(2, 'comment', 'Merci\nà bientôt'),
					texte(3, 'heading', 'Travaux'),
				],
			}),
		);
		const { findAllByTestId } = render(Page);
		const cellules = await findAllByTestId('credit-note-line-comment');
		expect(cellules.map((c) => c.textContent)).toEqual(['Merci\nà bientôt', 'Travaux']);
		for (const c of cellules) {
			expect(c.getAttribute('colspan')).toBe('7');
			expect(c.className).toContain('whitespace-pre-line');
			const rangee = c.parentElement!;
			expect(rangee.querySelectorAll(':scope > td')).toHaveLength(1);
			expect(rangee.textContent).not.toContain('0.00');
		}
		const quantites = await findAllByTestId('credit-note-line-quantity');
		expect(quantites).toHaveLength(1);
		expect(quantites[0].parentElement!.querySelectorAll(':scope > td')).toHaveLength(7);
	});
});

// Story 85-5 (AC-11 a, c) — la colonne *Code TVA* (« — » sans code, `VatCodeLabel` sinon), le
// taux par `formatSwissRate` et le gabarit `common-vat-rate`, le pied sous les colonnes dérivées
// (mutation : `colspan="5"` en dur), le bandeau des avertissements retenus sous `credit-note:<id>`.
describe('fiche d’un avoir — code TVA, taux et avertissements (85-5)', () => {
	it('« — » pour une ligne sans code, « #id » pour un code hors de la liste, taux « 8,1 % »', async () => {
		getMock.mockResolvedValue(
			avoir({
				lines: [
					{ ...ligne(1, '1.0000'), lineType: 'priced', vatCodeId: null },
					{ ...ligne(2, '1.0000'), lineType: 'priced', vatCodeId: 99 },
				],
			}),
		);
		const { findByTestId } = render(Page);
		expect((await findByTestId('credit-note-line-vat-code-0')).textContent?.trim()).toBe('—');
		expect((await findByTestId('credit-note-line-vat-code-1')).textContent?.trim()).toBe('#99');
		expect((await findByTestId('credit-note-line-vat-rate-0')).textContent?.trim()).toBe('8,1 %');
		const pied = (await findByTestId('credit-note-total')).previousElementSibling!;
		expect(pied.getAttribute('colspan')).toBe('6');
	});

	it('le bandeau retenu sous `credit-note:<id>` s’affiche une fois, puis plus après un nouvel affichage', async () => {
		const { clePiece, retenir } = await import('$lib/features/invoices/invoice-warnings.svelte');
		retenir(clePiece('credit-note', 3), [
			{ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason: 'origin_not_coded' } },
		]);
		getMock.mockResolvedValue(avoir({ lines: [{ ...ligne(1, '1.0000'), lineType: 'priced' }] }));
		const r = render(Page);
		expect((await r.findByTestId('invoice-warnings')).textContent).toContain('n’est pas codée');
		cleanup();
		const r2 = render(Page);
		await r2.findByTestId('credit-note-total');
		expect(r2.queryByTestId('invoice-warnings')).toBeNull();
	});
});

// Story 49-5 (#1466, T3, AC-B1) — « TVA % » (alignée à droite) et « Compte de produit »
// (à gauche) ne se touchent plus : chaque cellule du tableau porte `pr-2`, comme sur la
// fiche de facture (`invoices/[id]/+page.svelte`). Mutation M3 : retirer `pr-2` de la seule
// cellule du taux rougit ce test. Un test vérifie qu'une classe existe, non qu'on voit l'écart :
// les captures de la recette visuelle (T4) font foi du rendu.
describe('fiche d’un avoir — marge des cellules (49-5, #1466)', () => {
	it('chaque th et td de l’en-tête, d’une ligne chiffrée, d’un commentaire et du pied porte pr-2', async () => {
		getMock.mockResolvedValue(
			avoir({
				lines: [
					{ ...ligne(1, '1.0000'), lineType: 'priced', revenueAccountId: 4 },
					{
						...ligne(2, '0.0000'),
						lineType: 'comment',
						description: 'Merci',
						unitPrice: '0.0000',
						vatRate: '0.00',
						lineTotal: '0.0000',
					},
				],
			}),
		);
		const { findByTestId, container } = render(Page);
		await findByTestId('credit-note-total');
		const sansMarge = (selecteur: string, attendu: number) => {
			const cellules = Array.from(container.querySelectorAll(selecteur));
			expect(cellules, selecteur).toHaveLength(attendu);
			return cellules.filter((c) => !c.classList.contains('pr-2')).map((c) => c.outerHTML);
		};
		expect(sansMarge('table thead th', 7)).toEqual([]);
		expect(sansMarge('table tbody tr:not([data-testid="credit-note-line-comment-row"]) td', 7)).toEqual([]);
		expect(sansMarge('table tbody tr[data-testid="credit-note-line-comment-row"] td', 1)).toEqual([]);
		// Story 90-1 : le pied porte deux lignes, « Total HT » puis « Total TTC ».
		expect(sansMarge('table tfoot td', 4)).toEqual([]);
	});
});

// Story 56-2 (F2, AC-3) — le compte de produit de l'avoir en lien vers son grand livre, sur l'exercice de
// la date de l'avoir ; un avoir émis ou annulé porte son écriture, surlignée. « — » reste du texte.
describe('fiche d’un avoir — le compte de produit en lien (56-2, AC-3)', () => {
	const FY = { id: 1, companyId: 1, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' };
	const BASE = '/reports?tab=general-ledger&accountId=32&from=2026-01-01&to=2026-12-31';

	beforeEach(async () => {
		const { resetLinkPeriodCache } = await import('$lib/features/reports/link-period');
		resetLinkPeriodCache();
		const { fetchAccounts } = await import('$lib/features/accounts/accounts.api');
		vi.mocked(fetchAccounts).mockResolvedValue([{ id: 32, number: '3200', name: 'Honoraires' }] as never);
		listFiscalYearsMock.mockResolvedValue([FY]);
	});

	async function rendu(over: Partial<CreditNoteResponse>, revenueAccountId: number | null = 32) {
		getMock.mockResolvedValue(
			avoir({ lines: [{ ...ligne(1, '1.0000'), lineType: 'priced', revenueAccountId }], ...over } as Partial<CreditNoteResponse>),
		);
		return render(Page);
	}
	async function estLien(r: { getByTestId: (id: string) => HTMLElement }) {
		return waitFor(() => {
			const el = r.getByTestId('credit-note-line-revenue-account-link-0');
			expect(el.tagName).toBe('A');
			return el;
		});
	}

	it('émis : lien, écriture surlignée (mutations : `entryId` omis, autre période)', async () => {
		const a = await estLien(await rendu({}));
		expect(a.getAttribute('href')).toBe(`${BASE}&entryId=9`);
		await waitFor(() => expect(a.textContent).toBe('3200 — Honoraires'));
	});

	it('annulé : l’écriture est surlignée', async () => {
		const a = await estLien(await rendu({ status: 'cancelled' }));
		expect(a.getAttribute('href')).toBe(`${BASE}&entryId=9`);
	});

	it('« — » : du texte, sans lien', async () => {
		const r = await rendu({}, null);
		await waitFor(() => expect(r.getByTestId('credit-note-line-revenue-account-link-0').textContent).toBe('—'));
		await new Promise((res) => setTimeout(res, 0));
		expect(r.getByTestId('credit-note-line-revenue-account-link-0').tagName).toBe('SPAN');
	});

	it('`journalEntryId` nul : un lien sans surlignage', async () => {
		const a = await estLien(await rendu({ journalEntryId: null }));
		expect(a.getAttribute('href')).toBe(BASE);
	});

	it('exercices en échec : le libellé en texte', async () => {
		// Revue P1 (R3) : le contrôle du `SPAN` attend que le rejet ait été consommé.
		const rejet = Promise.reject(new Error('500'));
		rejet.catch(() => {});
		listFiscalYearsMock.mockReturnValue(rejet);
		const r = await rendu({});
		await waitFor(() =>
			expect(r.getByTestId('credit-note-line-revenue-account-link-0').textContent).toBe('3200 — Honoraires'),
		);
		await waitFor(() => expect(listFiscalYearsMock).toHaveBeenCalled());
		await rejet.catch(() => {});
		await new Promise((res) => setTimeout(res, 0));
		expect(r.getByTestId('credit-note-line-revenue-account-link-0').tagName).toBe('SPAN');
	});
});

// Story 90-1 (#1874, AC 9) — le pied du détail garde son « Total HT » et gagne, en dessous,
// le « Total TTC » de l'avoir : celui que la liste reprend.
describe('fiche d’un avoir — Total HT puis Total TTC au pied (90-1, #1874)', () => {
	it('le pied lit « Total HT » (totalAmount) et « Total TTC » (totalTtc) (mutation : ligne retirée ou `totalAmount` lu)', async () => {
		getMock.mockResolvedValue(avoir({ totalAmount: '1000.00', totalTtc: '1081.00' }));
		const { findByTestId, container } = render(Page);
		const ht = await findByTestId('credit-note-total');
		expect(ht.textContent?.trim()).toBe(formatSwissAmount(new Big('1000.00')));
		const ttc = await findByTestId('credit-note-total-ttc');
		expect(ttc.textContent?.trim()).toBe(formatSwissAmount(new Big('1081.00')));
		expect(ttc.textContent?.trim()).toBe('1’081.00');
		// Les libellés du pied, ligne par ligne, en correspondance exacte (l'en-tête de la
		// colonne par ligne dit aussi « Total HT » : on ne lit que le `tfoot`).
		const libelles = Array.from(container.querySelectorAll('table tfoot tr')).map((tr) =>
			tr.querySelector('td')?.textContent?.trim(),
		);
		expect(libelles).toEqual(['Total HT', 'Total TTC']);
	});
});
