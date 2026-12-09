// Story v0171 (#879) — la liste des factures clientes : la date d'une ligne et la date
// citée par la confirmation de suppression s'affichent en forme suisse (`02.03.2026`,
// jamais `2026-03-02`). Mutation M5 : retirer `formatSwissDate` d'un site rougit le
// test qui le nomme.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { InvoiceListItemResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: {}, url: new URL('http://localhost/invoices') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Admin', username: 'a', userId: '1' } },
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 20 })),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	listInvoices: vi.fn(async () => ({
		items: [facture()],
		total: 1,
		offset: 0,
		limit: 20,
	})),
	deleteInvoice: vi.fn(),
}));

import { tick } from 'svelte';
import Page from './+page.svelte';
import { listInvoices } from '$lib/features/invoices/invoices.api';
import { notifyError } from '$lib/shared/utils/notify';
import { listContacts } from '$lib/features/contacts/contacts.api';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';
import { page } from '$app/state';
import Big from 'big.js';
import { formatSwissAmount } from '$lib/features/journal-entries/balance';

function facture(over: Partial<InvoiceListItemResponse> = {}): InvoiceListItemResponse {
	return {
		id: 5,
		companyId: 1,
		contactId: 1,
		contactName: 'Client Démo SA',
		invoiceNumber: null,
		status: 'draft',
		date: '2026-03-02',
		dueDate: '2026-04-01',
		paymentTerms: null,
		totalAmount: '100.00',
		totalTtc: '100.00',
		amountSettled: '0.00',
		amountDue: '100.00',
		paidAt: null,
		dunningPausedAt: null,
		dunningPausedNote: null,
		version: 1,
		createdAt: '2026-03-02T09:00:00',
		...over,
	} as InvoiceListItemResponse;
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('liste des factures — dates (v0171)', () => {
	it('la date d’une ligne `02.03.2026` (mutation M5 : site `inv.date`)', async () => {
		const { findByTestId, container } = render(Page);
		expect((await findByTestId('invoice-row-date')).textContent?.trim()).toBe('02.03.2026');
		expect(container.textContent).not.toContain('2026-03-02');
	});

	it('la confirmation de suppression cite `02.03.2026` (mutation M5 : site `deleteTarget.date`)', async () => {
		const { findByLabelText } = render(Page);
		await fireEvent.click(await findByLabelText('Supprimer la facture Client Démo SA'));
		// Le dialogue est rendu en portail : le lire seul, sans la ligne de la liste (dont
		// la date est l'objet de l'autre test).
		const dialog = () => document.querySelector('[role="dialog"]')?.textContent ?? '';
		await waitFor(() =>
			expect(dialog()).toContain(
				'Confirmer la suppression de la facture du 02.03.2026 pour Client Démo SA',
			),
		);
		expect(dialog()).not.toContain('2026-03-02');
	});
});

describe('liste des factures — une date en cours de frappe (Story 33-4)', () => {
	const frappe = ['0002-11-06', '0020-11-06', '0202-11-06'];

	for (const id of ['invoice-date-from', 'invoice-date-to']) {
		it(`#${id} : l’année tapée n’interroge pas, ne notifie rien, ne vide pas la liste (mutation : valeur appliquée sans contrôle)`, async () => {
			const { findByTestId, container } = render(Page);
			await findByTestId('invoice-row-date');
			const input = container.querySelector(`#${id}`) as HTMLInputElement;
			const avant = vi.mocked(listInvoices).mock.calls.length;
			for (const v of frappe) {
				await fireEvent.input(input, { target: { value: v } });
				expect(input.value, 'le champ garde la frappe').toBe(v);
			}
			await tick();
			expect(vi.mocked(listInvoices).mock.calls.length).toBe(avant);
			expect(notifyError).not.toHaveBeenCalled();
			expect((await findByTestId('invoice-row-date')).textContent?.trim()).toBe('02.03.2026');

			await fireEvent.input(input, { target: { value: '2026-11-06' } });
			const cle = id === 'invoice-date-from' ? 'dateFrom' : 'dateTo';
			await waitFor(() =>
				expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
					expect.objectContaining({ [cle]: '2026-11-06' }),
				),
			);
		});
	}

	it('la sortie du champ restaure la dernière date valide', async () => {
		const { findByTestId, container } = render(Page);
		await findByTestId('invoice-row-date');
		const input = container.querySelector('#invoice-date-from') as HTMLInputElement;
		await fireEvent.input(input, { target: { value: '2026-01-31' } });
		await fireEvent.input(input, { target: { value: '0202-01-31' } });
		await fireEvent.blur(input);
		expect(input.value).toBe('2026-01-31');
	});
});

// Story v0190-correction (#1162, AC3) — le bouton *Réinitialiser* remet le filtre
// client à `null` : le champ doit le suivre et se vider (il gardait l'ancien nom).
describe('liste des factures — Réinitialiser vide le champ client (v0190-correction)', () => {
	it('un client choisi dans le filtre, Réinitialiser : le champ client est vide', async () => {
		const client = { id: 1, name: 'Client Démo SA', ideNumber: null } as unknown as ContactResponse;
		vi.mocked(listContacts).mockResolvedValueOnce({ items: [client], total: 1, offset: 0, limit: 50 });
		const { findByTestId, findByRole, getByRole, getByPlaceholderText } = render(Page);
		await findByTestId('invoice-row-date');
		const champ = getByPlaceholderText('Tous les contacts') as HTMLInputElement;

		await fireEvent.focus(champ);
		await fireEvent.mouseDown(await findByRole('option', { name: /Client Démo SA/ }));
		await waitFor(() => expect(champ.value).toBe('Client Démo SA'));

		await fireEvent.click(getByRole('button', { name: 'Réinitialiser' }));
		await tick();
		expect(champ.value).toBe('');
	});
});

// Story 90-1 (#1874) — la colonne « Total TTC » montre le total TVA comprise (`totalTtc`),
// comme la fiche et l'Échéancier, et son tri suit ce montant (`sortBy=TotalTtc`).
describe('liste des factures — la colonne Total TTC (90-1, #1874)', () => {
	const urlParDefaut = page.url;
	/** L'adresse simulée de la page (`page` est le double de `$app/state`). */
	const adresse = (u: string) => new URL(u) as typeof page.url;
	afterEach(() => {
		page.url = urlParDefaut;
	});

	it('la cellule lit le TTC, jamais le HT (mutation : `inv.totalAmount` remis)', async () => {
		vi.mocked(listInvoices).mockResolvedValueOnce({
			items: [facture({ totalAmount: '1000.00', totalTtc: '1081.00' })],
			total: 1,
			offset: 0,
			limit: 20,
		});
		const { findByTestId } = render(Page);
		const cellule = await findByTestId('invoice-row-total');
		const ttc = formatSwissAmount(new Big('1081.00'));
		expect(ttc).toBe('1’081.00');
		expect(cellule.textContent?.trim()).toBe(ttc);
		expect(cellule.textContent).not.toContain(formatSwissAmount(new Big('1000.00')));
	});

	it('l’en-tête se lit « Total TTC », et le clic trie sur `TotalTtc` (mutation : `toggleSort(\'TotalAmount\')`)', async () => {
		const { findByTestId, getByText } = render(Page);
		await findByTestId('invoice-row-date');
		const entete = getByText('Total TTC', { exact: true });
		await fireEvent.click(entete);
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
				expect.objectContaining({ sortBy: 'TotalTtc', sortDirection: 'Asc' }),
			),
		);
	});

	it('un favori `?sortBy=TotalAmount` retombe sur le tri par défaut (Date)', async () => {
		page.url = adresse('http://localhost/invoices?sortBy=TotalAmount');
		const { findByTestId } = render(Page);
		await findByTestId('invoice-row-date');
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
			expect.objectContaining({ sortBy: 'Date' }),
		);
	});

	it('un favori `?sortBy=TotalTtc` est conservé', async () => {
		page.url = adresse('http://localhost/invoices?sortBy=TotalTtc&sortDirection=Asc');
		const { findByTestId } = render(Page);
		await findByTestId('invoice-row-date');
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
			expect.objectContaining({ sortBy: 'TotalTtc', sortDirection: 'Asc' }),
		);
	});
});

// Story 71-4 (#1232) — le libellé « Contact » du filtre désigne son champ.
describe('liste des factures — libellé Contact relié au champ (71-4, #1232)', () => {
	it('getByLabelText(« Contact ») désigne le champ du filtre (le rouge se prouve en retirant l’`id`)', async () => {
		const { findByTestId, getByLabelText } = render(Page);
		await findByTestId('invoice-row-date');
		const champ = getByLabelText('Contact') as HTMLInputElement;
		expect(champ.id).toBe('invoice-contact-filter');
		expect(champ.getAttribute('placeholder')).toBe('Tous les contacts');
	});
});

// Story 98-1 (#1970) — l'état se lit à une pastille commune, le total passe par `Amount`.
describe('liste des factures — pastille d’état et montants (98-1, #1970)', () => {
	/** Rend la liste avec ces factures, et rend les pastilles d'état. */
	async function pastilles(items: InvoiceListItemResponse[]): Promise<HTMLElement[]> {
		vi.mocked(listInvoices).mockResolvedValueOnce({ items, total: items.length, offset: 0, limit: 20 });
		const { findAllByTestId } = render(Page);
		await findAllByTestId('invoice-row-total');
		return [...document.querySelectorAll<HTMLElement>('[data-testid="invoice-status-badge"]')];
	}

	it('brouillon gris, validée bleue, annulée rouge, le mot écrit (AC1 à AC3)', async () => {
		const badges = await pastilles([
			facture({ id: 1, status: 'draft' }),
			facture({ id: 2, status: 'validated' }),
			facture({ id: 3, status: 'cancelled' }),
		]);
		expect(badges.map((b) => b.textContent)).toEqual(['Brouillon', 'Validée', 'Annulée']);
		expect(badges.map((b) => b.dataset.status)).toEqual(['draft', 'validated', 'cancelled']);
		expect(badges.map((b) => [...b.classList].find((c) => c.startsWith('bg-')))).toEqual([
			'bg-badge-neutral',
			'bg-badge-info',
			'bg-badge-danger',
		]);
	});

	it('un état inconnu s’affiche en gris, avec son texte (AC6)', async () => {
		const [badge] = await pastilles([facture({ status: 'archived' as never })]);
		expect(badge?.textContent).toBe('archived');
		expect([...badge.classList]).toContain('bg-badge-neutral');
	});

	it('« Suspendu » reste à côté de la pastille d’état (AC7)', async () => {
		const [badge] = await pastilles([
			facture({ status: 'cancelled', dunningPausedAt: '2026-03-10T09:00:00' }),
		]);
		expect(badge?.textContent).toBe('Annulée');
		expect(badge.parentElement?.querySelector('[data-testid="invoice-paused-badge"]')).not.toBeNull();
	});

	it('le total : chiffres de même largeur, police du texte, texte inchangé (AC5)', async () => {
		await pastilles([facture({ totalTtc: '1081.00' })]);
		const cellule = document.querySelector<HTMLElement>('[data-testid="invoice-row-total"]')!;
		expect(cellule.textContent?.trim()).toBe('1’081.00');
		expect([...cellule.classList]).toContain('text-right');
		expect([...cellule.classList]).not.toContain('font-mono');
		expect(cellule.querySelector('.tabular-nums')?.textContent).toBe('1’081.00');
	});
});
