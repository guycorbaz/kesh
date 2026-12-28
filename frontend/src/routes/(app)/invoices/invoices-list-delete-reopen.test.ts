// Story 105-1 (#2107) — la fenêtre « Supprimer » de la liste des factures n'affiche plus, à la
// réouverture, le refus de la fois précédente : l'ouvreur efface l'erreur (motif de la 101-4).
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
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
	listInvoices: vi.fn(),
	deleteInvoice: vi.fn(),
}));

import Page from './+page.svelte';
import { listInvoices, deleteInvoice } from '$lib/features/invoices/invoices.api';
import { notifyError } from '$lib/shared/utils/notify';

const REFUS = 'Refus simulé 105-1';

function facture(id: number): InvoiceListItemResponse {
	return {
		id,
		companyId: 1,
		contactId: id,
		contactName: `Client ${id}`,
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
	} as InvoiceListItemResponse;
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

async function demarrer() {
	vi.mocked(listInvoices).mockResolvedValue({
		items: [facture(1), facture(2)],
		total: 2,
		offset: 0,
		limit: 20,
	});
	const r = render(Page);
	await waitFor(() => expect(r.getAllByTestId('invoice-list-delete-open')).toHaveLength(2));
	return r;
}

const ouvrir = async (r: Awaited<ReturnType<typeof demarrer>>, i: number) => {
	await fireEvent.click(r.getAllByTestId('invoice-list-delete-open')[i]);
	await waitFor(() => expect(document.querySelector('[data-testid="invoice-list-delete-dialog"]')).not.toBeNull());
};
const dialogue = () => document.querySelector('[data-testid="invoice-list-delete-dialog"]');
const erreur = () => document.querySelector('[data-testid="invoice-list-delete-dialog-error"]');
const bouton = (id: string) => document.querySelector(`[data-testid="${id}"]`) as HTMLElement;

describe('liste des factures — Supprimer rouvert sans ancien refus (105-1, #2107)', () => {
	it('AC4 — un refus tout juste reçu reste visible dans le dialogue ouvert (M3 : $effect qui efface)', async () => {
		vi.mocked(deleteInvoice).mockRejectedValue(new Error(REFUS));
		const r = await demarrer();
		await ouvrir(r, 0);
		await fireEvent.click(bouton('invoice-list-delete-confirm'));
		await waitFor(() => expect(deleteInvoice).toHaveBeenCalledWith(1));
		await tick();
		await tick();
		expect(dialogue()).not.toBeNull();
		expect(erreur()?.textContent).toContain('Erreur lors de la suppression');
	});

	it('AC1 — refus, Annuler, réouverture sur la même facture : pas d’avis (M1)', async () => {
		vi.mocked(deleteInvoice).mockRejectedValue(new Error(REFUS));
		const r = await demarrer();
		await ouvrir(r, 0);
		await fireEvent.click(bouton('invoice-list-delete-confirm'));
		await waitFor(() => expect(erreur()).not.toBeNull());
		await fireEvent.click(bouton('invoice-list-delete-cancel'));
		await waitFor(() => expect(dialogue()).toBeNull());
		await ouvrir(r, 0);
		await tick();
		expect(erreur()).toBeNull();
	});

	it('AC2 — réouverture sur une autre facture : pas d’avis, et le dialogue nomme l’autre (M1)', async () => {
		vi.mocked(deleteInvoice).mockRejectedValue(new Error(REFUS));
		const r = await demarrer();
		await ouvrir(r, 0);
		expect(dialogue()?.textContent).toContain('Client 1');
		await fireEvent.click(bouton('invoice-list-delete-confirm'));
		await waitFor(() => expect(erreur()).not.toBeNull());
		await fireEvent.click(bouton('invoice-list-delete-cancel'));
		await waitFor(() => expect(dialogue()).toBeNull());
		await ouvrir(r, 1);
		await tick();
		expect(dialogue()?.textContent).toContain('Client 2');
		expect(dialogue()?.textContent).not.toContain('Client 1');
		expect(erreur()).toBeNull();
	});

	it('AC3 — refus tardif : Échap pendant l’envoi, rejet dialogue fermé, réouverture sans avis (M1, M2)', async () => {
		let rejeter: (e: unknown) => void = () => {};
		vi.mocked(deleteInvoice).mockReturnValue(new Promise((_, rej) => (rejeter = rej)));
		const r = await demarrer();
		await ouvrir(r, 0);
		await fireEvent.click(bouton('invoice-list-delete-confirm'));
		await waitFor(() => expect(deleteInvoice).toHaveBeenCalledWith(1));
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		// Sans cette assertion, le test passerait sans exercer le scénario.
		await waitFor(() => expect(dialogue()).toBeNull());
		rejeter(new Error(REFUS));
		await tick();
		await tick();
		await ouvrir(r, 0);
		await tick();
		expect(erreur()).toBeNull();
	});

	// 112-4 (#2161) — la suppression réussit, la relecture qui suit échoue : l'échec est celui de la
	// liste (avis de chargement), jamais un refus de la suppression. M1 : retirer le `try`/`catch` de
	// `load()` ; M2 : ne plus ôter la facture de `items` avant `load()`.
	it('#2161 — suppression réussie, relecture en échec : avis de chargement, aucun refus de suppression (M1, M2)', async () => {
		vi.mocked(deleteInvoice).mockResolvedValue(undefined as never);
		const r = await demarrer();
		await ouvrir(r, 0);
		// La relecture suivante reste en attente : on regarde la liste avant qu'elle échoue.
		let echouer: (e: unknown) => void = () => {};
		vi.mocked(listInvoices).mockReturnValue(new Promise((_, rej) => (echouer = rej)));
		await fireEvent.click(bouton('invoice-list-delete-confirm'));
		await waitFor(() => expect(deleteInvoice).toHaveBeenCalledWith(1));
		await waitFor(() => expect(dialogue()).toBeNull());
		// (3) la facture supprimée a déjà quitté la liste affichée, avant l'issue de la relecture.
		await waitFor(() => expect(r.getAllByTestId('invoice-list-delete-open')).toHaveLength(1));
		expect(r.queryByText('Client 1')).toBeNull();
		expect(r.queryByText('Client 2')).not.toBeNull();
		echouer(new Error('Relecture simulée en échec'));
		// (1) l'avis de chargement est affiché…
		await waitFor(() => expect(r.queryByTestId('invoice-list-load-error')).not.toBeNull());
		// (2) …et la suppression, elle, n'est pas annoncée en échec. Le dialogue est démonté : son avis
		// `invoice-list-delete-dialog-error` ne pourrait pas paraître, seul `notifyError` prouve (M1b).
		expect(notifyError).not.toHaveBeenCalled();
	});
});

describe('le numéro à la suppression (Story 115-4, #1609)', () => {
	async function texte(p: Partial<InvoiceListItemResponse>): Promise<string> {
		vi.mocked(listInvoices).mockResolvedValue({ items: [{ ...facture(1), ...p }], total: 1, offset: 0, limit: 20 });
		const r = render(Page);
		await waitFor(() => expect(r.getAllByTestId('invoice-list-delete-open')).toHaveLength(1));
		await ouvrir(r, 0);
		return dialogue()?.textContent ?? '';
	}

	it('émise ailleurs : il redevient libre, sans trou annoncé (mutation : champ ignoré)', async () => {
		const t = await texte({ invoiceNumber: 'WEB-77', createdAsExternal: true });
		expect(t).toContain('Son numéro redevient libre');
		expect(t).not.toContain('trou');
	});

	it('brouillon de Kesh numéroté : l’avertissement reste (mutation : le numéro seul)', async () => {
		const t = await texte({ invoiceNumber: 'F-2026-005', createdAsExternal: false });
		expect(t).toContain('trou');
		expect(t).not.toContain('redevient libre');
	});
});
