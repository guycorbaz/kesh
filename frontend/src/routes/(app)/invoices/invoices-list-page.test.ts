// Story v0171 (#879) — la liste des factures clientes : la date d'une ligne et la date
// citée par la confirmation de suppression s'affichent en forme suisse (`02.03.2026`,
// jamais `2026-03-02`). Mutation M5 : retirer `formatSwissDate` d'un site rougit le
// test qui le nomme.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { readFileSync } from 'node:fs';
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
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
// 101-2 (#1986) : le rôle est posé par test (modifiable), Admin par défaut.
const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' },
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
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
import { listInvoices, deleteInvoice } from '$lib/features/invoices/invoices.api';
import { notifyError } from '$lib/shared/utils/notify';
import { getContact, listContacts } from '$lib/features/contacts/contacts.api';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';
import { page } from '$app/state';
import { goto } from '$app/navigation';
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
	auth.currentUser = { role: 'Admin', username: 'a', userId: '1' };
});

// 101-2 (#1986) — un rôle ne voit pas ce qu'il ne peut pas faire : `POST` et `PUT /invoices`
// sont Comptable+ ; le serveur refusait déjà, l'écran ne doit plus l'offrir au Consultation.
describe('liste des factures — gestes réservés au Comptable+ (101-2, #1986)', () => {
	const editLink = (c: HTMLElement) => c.querySelector('a[href$="/edit"]');
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} voit « Nouvelle facture » et l'icône Modifier d'un brouillon (M2 : critère réduit à Admin ; M4 : icône masquée à tous)`, async () => {
			auth.currentUser = { role, username: 'u', userId: '1' };
			const { findByTestId, container } = render(Page);
			await findByTestId('invoice-open');
			expect(container.querySelector('[data-testid="invoice-create-button"]')).not.toBeNull();
			expect(editLink(container)).not.toBeNull();
		});
	}
	it('Consultation ne voit ni « Nouvelle facture » ni Modifier, mais Voir (M1, M3 : {#if canWrite} retiré)', async () => {
		auth.currentUser = { role: 'Consultation', username: 'u', userId: '1' };
		const { findByTestId, container } = render(Page);
		await findByTestId('invoice-open');
		expect(container.querySelector('[data-testid="invoice-create-button"]')).toBeNull();
		expect(editLink(container)).toBeNull();
	});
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

// Story 33-4 (#606) puis 98-6 (#1978) — les filtres de date sont des `DateInput` à la forme suisse : le
// texte tapé n'interroge rien avant la sortie du champ (l'année `0002`, `0020`… n'existe plus), un texte
// illisible garde la dernière date et se signale sous le champ, la liste ne se relance pas tant qu'un des
// deux champs est illisible (C-9, variante A).
describe('liste des factures — les filtres de date à la forme suisse (98-6)', () => {
	const FORMAT = 'Saisissez une date au format 04.12.2026.';
	const POSTERIEURE = 'La date « Depuis » doit être antérieure ou égale à « Jusqu\'à »';
	const adresse = (u: string) => new URL(u) as typeof page.url;
	const appels = () => vi.mocked(listInvoices).mock.calls.length;
	const filtre = (id: string, r: { container: HTMLElement }) => r.container.querySelector(`#${id}`) as HTMLInputElement;
	const taper = (input: HTMLInputElement, v: string) => fireEvent.input(input, { target: { value: v } });
	const quitter = async (input: HTMLInputElement, v: string) => {
		await taper(input, v);
		await fireEvent.blur(input);
		await tick();
	};
	const message = (id: string) => document.getElementById(`${id}-error`);

	const parDefaut = async () => ({ items: [facture()], total: 1, offset: 0, limit: 20 });
	beforeEach(() => {
		page.url = adresse('http://localhost/invoices');
		vi.mocked(listInvoices).mockImplementation(parDefaut);
	});
	// Les tests qui suivent attendent le simulé d'origine : une implémentation posée ici ne fuit pas.
	afterEach(() => {
		vi.mocked(listInvoices).mockImplementation(parDefaut);
		page.url = adresse('http://localhost/invoices');
	});

	for (const id of ['invoice-date-from', 'invoice-date-to']) {
		const cle = id === 'invoice-date-from' ? 'dateFrom' : 'dateTo';

		it(`#${id} : la frappe n’interroge rien ; la date complète quittée filtre à 2026-12-04 et se réécrit 04.12.2026`, async () => {
			const r = render(Page);
			await r.findByTestId('invoice-row-date');
			const input = filtre(id, r);
			expect(input.type).toBe('text');
			const avant = appels();
			for (const v of ['4', '4.12', '4.12.20', '4.12.202']) {
				await taper(input, v);
				expect(input.value, 'le champ garde la frappe').toBe(v);
			}
			await tick();
			expect(appels()).toBe(avant);
			expect(notifyError).not.toHaveBeenCalled();
			expect((await r.findByTestId('invoice-row-date')).textContent?.trim()).toBe('02.03.2026');

			await taper(input, '4.12.2026');
			await fireEvent.blur(input);
			await waitFor(() =>
				expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ [cle]: '2026-12-04' })),
			);
			expect(input.value).toBe('04.12.2026');
			expect(appels()).toBe(avant + 1);
		});

		it(`#${id} : Entrée lit comme la sortie du champ`, async () => {
			const r = render(Page);
			await r.findByTestId('invoice-row-date');
			const input = filtre(id, r);
			await taper(input, '6.11.2026');
			await fireEvent.keyDown(input, { key: 'Enter' });
			await waitFor(() =>
				expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ [cle]: '2026-11-06' })),
			);
		});

		it.each(['4.12.26', '4.12', 'abc'])(
			`#${id} : « %s » ne change ni le filtre ni la liste, se signale sous le champ (Q2)`,
			async (texte) => {
				const r = render(Page);
				await r.findByTestId('invoice-row-date');
				const input = filtre(id, r);
				const avant = appels();
				await quitter(input, texte);
				expect(appels()).toBe(avant);
				expect(notifyError).not.toHaveBeenCalled();
				expect((await r.findByTestId('invoice-row-date')).textContent?.trim()).toBe('02.03.2026');
				expect(input.value).toBe(texte);
				const m = message(id);
				expect(m?.textContent?.trim()).toBe(FORMAT);
				expect(input.getAttribute('aria-describedby')).toBe(m?.id);
				expect(input.getAttribute('aria-invalid')).toBe('true');
			},
		);

		it(`#${id} : aucun message ni aria-invalid avant toute saisie`, async () => {
			const r = render(Page);
			await r.findByTestId('invoice-row-date');
			expect(message(id)).toBeNull();
			expect(filtre(id, r).hasAttribute('aria-invalid')).toBe(false);
		});
	}

	it('une adresse ?dateFrom=2026-12-04 affiche 04.12.2026 ; la liste est demandée avec l’ISO', async () => {
		page.url = adresse('http://localhost/invoices?dateFrom=2026-12-04&dateTo=2026-12-31');
		const r = render(Page);
		await r.findByTestId('invoice-row-date');
		expect(filtre('invoice-date-from', r).value).toBe('04.12.2026');
		expect(filtre('invoice-date-to', r).value).toBe('31.12.2026');
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
			expect.objectContaining({ dateFrom: '2026-12-04', dateTo: '2026-12-31' }),
		);
	});

	it('un texte corrigé et quitté retire le message et relance la liste une seule fois, aux filtres courants', async () => {
		const r = render(Page);
		await r.findByTestId('invoice-row-date');
		const input = filtre('invoice-date-from', r);
		await quitter(input, '4.12.26');
		expect(message('invoice-date-from')).not.toBeNull();
		const avant = appels();
		await quitter(input, '4.12.2026');
		await waitFor(() => expect(appels()).toBe(avant + 1));
		expect(message('invoice-date-from')).toBeNull();
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ dateFrom: '2026-12-04' }));
	});

	it('« Réinitialiser » vide les deux champs', async () => {
		page.url = adresse('http://localhost/invoices?dateFrom=2026-12-04&dateTo=2026-12-31');
		const r = render(Page);
		await r.findByTestId('invoice-row-date');
		await fireEvent.click(r.getByRole('button', { name: 'Réinitialiser' }));
		await tick();
		expect(filtre('invoice-date-from', r).value).toBe('');
		expect(filtre('invoice-date-to', r).value).toBe('');
	});

	it('Depuis après Jusqu’à, deux dates lisibles : l’erreur existante, la liste n’est pas demandée', async () => {
		const r = render(Page);
		await r.findByTestId('invoice-row-date');
		await quitter(filtre('invoice-date-from', r), '1.6.2026');
		await quitter(filtre('invoice-date-to', r), '1.3.2026');
		expect(r.getByText(POSTERIEURE)).toBeTruthy();
	});

	describe('un champ illisible gèle la liste (C-9, variante A)', () => {
		/** Depuis = 01.06.2026 posé, retapé illisible ; Jusqu'à = 01.03.2026 antérieur à l'ancienne valeur. */
		async function etatIllisible() {
			const r = render(Page);
			await r.findAllByTestId('invoice-row-date');
			await quitter(filtre('invoice-date-from', r), '1.6.2026');
			await waitFor(() =>
				expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ dateFrom: '2026-06-01' })),
			);
			await quitter(filtre('invoice-date-from', r), 'abc');
			return r;
		}

		it('Jusqu’à antérieur à l’ancienne valeur : ni bandeau de plage, ni requête, ni liste vidée', async () => {
			const r = await etatIllisible();
			const avant = appels();
			await quitter(filtre('invoice-date-to', r), '1.3.2026');
			expect(appels()).toBe(avant);
			for (const [, requete] of vi.mocked(listInvoices).mock.calls.map((c) => [0, c[0]] as const)) {
				const q = requete as { dateFrom?: string; dateTo?: string };
				if (q.dateFrom && q.dateTo) expect(q.dateFrom <= q.dateTo).toBe(true);
			}
			expect(r.queryByText(POSTERIEURE)).toBeNull();
			expect(message('invoice-date-from')?.textContent?.trim()).toBe(FORMAT);
			expect((await r.findByTestId('invoice-row-date')).textContent?.trim()).toBe('02.03.2026');
		});

		it('tri, page et recherche : aucune requête, l’adresse n’est pas écrite, la flèche du tri avance seule', async () => {
			// 21 factures : la pagination existe, « Suivant » est cliquable.
			const toutes = Array.from({ length: 21 }, (_, i) => i + 1);
			vi.mocked(listInvoices).mockImplementation(async (q) => {
				const { offset = 0, limit = 20 } = q ?? {};
				return { items: toutes.slice(offset, offset + limit).map((id) => facture({ id })), total: toutes.length, offset, limit };
			});
			const r = await etatIllisible();
			vi.mocked(goto).mockClear();
			const avant = appels();
			await fireEvent.click(await r.findByRole('button', { name: 'Suivant' }));
			await tick();
			await fireEvent.click(r.getByTestId('invoices-sort-total'));
			await tick();
			await taper(r.container.querySelector('#invoice-search') as HTMLInputElement, 'abc');
			await new Promise((ok) => setTimeout(ok, 350));
			expect(appels()).toBe(avant);
			expect(goto).not.toHaveBeenCalled();
			expect(r.getByTestId('invoices-sort-total').closest('th')?.getAttribute('aria-sort')).toBe('ascending');
		});

		it('suppression d’un brouillon : la facture quitte la liste, aucune requête, pas de notification, pas de « Chargement… »', async () => {
			const r = await etatIllisible();
			await fireEvent.click(await r.findByLabelText('Supprimer la facture Client Démo SA'));
			const confirmer = await waitFor(() => {
				const b = [...document.body.querySelectorAll('[role="dialog"] button')].find((x) => x.textContent?.trim() === 'Supprimer');
				expect(b).toBeTruthy();
				return b!;
			});
			vi.mocked(listInvoices).mockClear();
			await fireEvent.click(confirmer);
			await waitFor(() => expect(deleteInvoice).toHaveBeenCalled());
			await waitFor(() => expect(r.queryByTestId('invoice-row-date')).toBeNull());
			await tick();
			expect(vi.mocked(listInvoices)).not.toHaveBeenCalled();
			expect(notifyError).not.toHaveBeenCalled();
			expect(r.container.textContent).not.toContain('Chargement');
		});

		it('suppression de la dernière facture de la dernière page : pas de repli, pas de « Chargement… » (angle mort assumé)', async () => {
			const ids = Array.from({ length: 21 }, (_, i) => i + 1);
			vi.mocked(listInvoices).mockImplementation(async (q) => {
				const { offset = 0, limit = 20 } = q ?? {};
				return { items: ids.slice(offset, offset + limit).map((id) => facture({ id })), total: ids.length, offset, limit };
			});
			page.url = adresse('http://localhost/invoices?offset=20');
			const r = render(Page);
			await r.findByTestId('invoice-row-date');
			await quitter(filtre('invoice-date-from', r), 'abc');
			await fireEvent.click(await r.findByLabelText('Supprimer la facture Client Démo SA'));
			const confirmer = await waitFor(() => {
				const b = [...document.body.querySelectorAll('[role="dialog"] button')].find((x) => x.textContent?.trim() === 'Supprimer');
				expect(b).toBeTruthy();
				return b!;
			});
			vi.mocked(listInvoices).mockClear();
			await fireEvent.click(confirmer);
			await waitFor(() => expect(deleteInvoice).toHaveBeenCalled());
			await tick();
			expect(vi.mocked(listInvoices)).not.toHaveBeenCalled();
			expect(r.container.textContent).not.toContain('Chargement');
		});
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
		const { findByTestId, getByRole } = render(Page);
		await findByTestId('invoice-row-date');
		const entete = getByRole('button', { name: 'Total TTC' });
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

describe('liste des factures — le gabarit de page (98-3, #1973)', () => {
	/** 21 factures, page de 20 : la dernière page n'en porte qu'une. */
	let ids: number[] = [];
	const adresse = (u: string) => new URL(u) as typeof page.url;
	const serveur = () =>
		vi.mocked(listInvoices).mockImplementation(async (q) => {
			const { offset = 0, limit = 20 } = q ?? {};
			return {
				items: ids.slice(offset, offset + limit).map((id) => facture({ id })),
				total: ids.length,
				offset,
				limit,
			};
		});

	it('AC1 et AC2 — un seul <h1> dans un <header>, « Nouvelle facture » avec « + » dans le <header>', async () => {
		page.url = adresse('http://localhost/invoices');
		const { container, findByTestId } = render(Page);
		const bouton = await findByTestId('invoice-create-button');
		const h1 = container.querySelectorAll('h1');
		expect(h1.length).toBe(1);
		expect(h1[0].closest('header')).not.toBeNull();
		expect([...h1[0].classList].sort()).toEqual(['font-semibold', 'text-2xl', 'text-text']);
		expect(container.querySelector('header')?.contains(bouton)).toBe(true);
		expect(bouton.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
	});

	it('AC3 — 21 factures : plage 1–20 sur 21, Suivant demande offset 20, plage 21–21 sur 21', async () => {
		ids = Array.from({ length: 21 }, (_, i) => i + 1);
		serveur();
		page.url = adresse('http://localhost/invoices');
		const { container, findByRole } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('1–20 sur 21'));
		expect(container.querySelector('nav')?.getAttribute('aria-label')).toBe('Pagination');
		await fireEvent.click(await findByRole('button', { name: 'Suivant' }));
		await waitFor(() => expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 20 })));
		await waitFor(() => expect(container.textContent).toContain('21–21 sur 21'));
		expect((await findByRole('button', { name: 'Suivant' })).hasAttribute('disabled')).toBe(true);
	});

	it('AC4 — une facture : « 1 facture », ni plage ni boutons', async () => {
		ids = [1];
		serveur();
		page.url = adresse('http://localhost/invoices');
		const { container, findByTestId, queryByRole } = render(Page);
		await findByTestId('invoice-row-date');
		expect(container.textContent).toContain('1 facture');
		expect(container.textContent).not.toContain(' sur 1');
		expect(queryByRole('button', { name: 'Suivant' })).toBeNull();
		expect(queryByRole('button', { name: 'Précédent' })).toBeNull();
		expect(container.querySelector('nav')).toBeNull();
	});

	it('AC5 — supprimer la 21e facture de la page 2 ramène à la page 1, sans liste vide', async () => {
		ids = Array.from({ length: 21 }, (_, i) => i + 1);
		serveur();
		vi.mocked(deleteInvoice).mockImplementation(async (id) => {
			ids = ids.filter((x) => x !== id);
		});
		page.url = adresse('http://localhost/invoices?offset=20');
		const { container, findByLabelText, findAllByTestId } = render(Page);
		await fireEvent.click(await findByLabelText('Supprimer la facture Client Démo SA'));
		const confirmer = await waitFor(() => {
			// Dans le dialogue : chaque ligne porte aussi un bouton « Supprimer » (98-4).
			const b = [...document.body.querySelectorAll('[role="dialog"] button')].find((x) => x.textContent?.trim() === 'Supprimer');
			expect(b).toBeTruthy();
			return b!;
		});
		await fireEvent.click(confirmer);
		await waitFor(() => expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 0 })));
		expect(await findAllByTestId('invoice-row-date')).toHaveLength(20);
		expect(container.textContent).not.toContain('Aucune facture.');
	});

	it('L1 — page vide à l’offset de la dernière page (total 21, offset 20) : pas de repli, pas de « Chargement… » figé', async () => {
		vi.mocked(listInvoices).mockImplementation(async () => ({ items: [], total: 21, offset: 20, limit: 20 }));
		page.url = adresse('http://localhost/invoices?offset=20');
		const { container } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Aucune facture.'));
		expect(container.textContent).not.toContain('Chargement');
	});

	it('AC6 — la liste vide est un EmptyState, texte inchangé', async () => {
		ids = [];
		serveur();
		page.url = adresse('http://localhost/invoices');
		const { container } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Aucune facture.'));
		const vide = container.querySelector('.border-dashed') as HTMLElement;
		expect(vide.textContent?.trim()).toBe('Aucune facture.');
	});
});

// Story 98-4 (#1974, #1975) — le tableau commun : tri au clavier, focus gardé, actions de ligne (D3).
describe('liste des factures — le tableau commun (98-4)', () => {
	const adresse = (u: string) => new URL(u) as typeof page.url;
	const reponse = (items: InvoiceListItemResponse[], total = items.length) => ({ items, total, offset: 0, limit: 20 });
	/** Une réponse retenue : la lecture reste en cours jusqu'à `livrer`. */
	function retenir() {
		let livrer!: (r: ReturnType<typeof reponse>) => void;
		let refuser!: (e: unknown) => void;
		vi.mocked(listInvoices).mockImplementationOnce(
			() => new Promise((ok, ko) => ((livrer = ok as typeof livrer), (refuser = ko))) as never,
		);
		return { livrer: (r: ReturnType<typeof reponse>) => livrer(r), refuser: (e: unknown) => refuser(e) };
	}
	const demarrer = (u = 'http://localhost/invoices', items = [facture()]) => {
		page.url = adresse(u);
		vi.mocked(listInvoices).mockImplementation(async () => reponse(items) as never);
		return render(Page);
	};
	const sens = (c: HTMLElement) => [...c.querySelectorAll('th')].map((th) => th.getAttribute('aria-sort'));

	it('AC1 — chaque en-tête porte scope="col"', async () => {
		const { container, findByTestId } = demarrer();
		await findByTestId('invoice-row-date');
		expect([...container.querySelectorAll('th')].map((th) => th.getAttribute('scope'))).toEqual(Array(6).fill('col'));
	});

	it('AC2 — trois boutons de tri ; aria-sort dit la date décroissante, puis suit chaque tri', async () => {
		const { container, findByTestId, getByTestId } = demarrer();
		await findByTestId('invoice-row-date');
		expect([...container.querySelectorAll('th button')].map((b) => b.textContent?.trim())).toEqual([
			'Date',
			'Contact',
			'Total TTC',
		]);
		expect(sens(container)).toEqual(['descending', 'none', null, null, 'none', null]);
		await fireEvent.click(getByTestId('invoices-sort-contact'));
		expect(sens(container)).toEqual(['none', 'ascending', null, null, 'none', null]);
		await fireEvent.click(getByTestId('invoices-sort-contact'));
		expect(sens(container)).toEqual(['none', 'descending', null, null, 'none', null]);
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
				expect.objectContaining({ sortBy: 'ContactName', sortDirection: 'Desc', offset: 0 }),
			),
		);
	});

	it('AC2 — un tri sur une colonne non montrée (`CreatedAt`) : aucune des trois n’est dite triée', async () => {
		const { container, findByTestId } = demarrer('http://localhost/invoices?sortBy=CreatedAt');
		await findByTestId('invoice-row-date');
		expect(sens(container)).toEqual(['none', 'none', null, null, 'none', null]);
	});

	it('AC3 — le focus reste sur l’en-tête pendant la relecture et après elle', async () => {
		const { container, findByTestId, getByTestId } = demarrer();
		await findByTestId('invoice-row-date');
		const bouton = getByTestId('invoices-sort-total');
		bouton.focus();
		const lecture = retenir();
		await fireEvent.click(bouton);
		await tick();
		expect(document.activeElement).toBe(bouton);
		expect(container.textContent).not.toContain('Chargement');
		lecture.livrer(reponse([facture({ id: 9, date: '2026-05-09' })]));
		await waitFor(() => expect(getByTestId('invoice-row-date').textContent?.trim()).toBe('09.05.2026'));
		expect(document.activeElement).toBe(bouton);
	});

	it('AC3 — au premier chargement, « Chargement… » ; une lecture en échec vide la liste et dit l’erreur (101-3)', async () => {
		page.url = adresse('http://localhost/invoices');
		const premiere = retenir();
		const { container, findByTestId, getByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Chargement…'));
		premiere.livrer(reponse([facture()]));
		await findByTestId('invoice-row-date');
		const seconde = retenir();
		await fireEvent.click(getByTestId('invoices-sort-total'));
		seconde.refuser(new Error('panne'));
		// 101-3 (#1987) : la liste vidée par l'échec montre l'avis d'erreur, jamais « Aucune facture. ».
		await findByTestId('invoice-list-load-error');
		expect(container.textContent).not.toContain('Aucune facture.');
	});

	it('AC4 — la facture supprimée quitte la liste et le nombre avant la relecture', async () => {
		const trois = [1, 2, 3].map((id) => facture({ id, contactName: `Client ${id}` }));
		const { container, findByLabelText, getByRole, getAllByTestId } = demarrer(undefined, trois);
		await fireEvent.click(await findByLabelText('Supprimer la facture Client 2'));
		const lecture = retenir();
		await waitFor(() => getByRole('dialog'));
		const confirmer = [...document.querySelectorAll('[role="dialog"] button')].find(
			(b) => b.textContent?.trim() === 'Supprimer',
		) as HTMLElement;
		await fireEvent.click(confirmer);
		await waitFor(() => expect(getAllByTestId('invoice-row-date')).toHaveLength(2));
		expect(container.textContent).not.toContain('Client 2');
		expect(container.querySelector('[data-testid="invoice-pagination-count"]')?.textContent).toBe('2 factures');
		expect(deleteInvoice).toHaveBeenCalledWith(2);
		lecture.livrer(reponse([trois[0], trois[2]]));
	});

	it('AC8 — Voir et Modifier sont des liens à icône, Supprimer un bouton texte', async () => {
		const { findByLabelText, getByLabelText } = demarrer();
		const voir = await findByLabelText('Voir la facture Client Démo SA');
		expect(voir.tagName).toBe('A');
		expect(voir.getAttribute('href')).toBe('/invoices/5');
		const modifier = getByLabelText('Modifier la facture Client Démo SA');
		expect(modifier.tagName).toBe('A');
		expect(modifier.getAttribute('href')).toBe('/invoices/5/edit');
		const supprimer = getByLabelText('Supprimer la facture Client Démo SA');
		expect(supprimer.tagName).toBe('BUTTON');
		expect(supprimer.textContent?.trim()).toBe('Supprimer');
	});

	it('AC8 — une facture validée : Voir seulement', async () => {
		const { container, findByTestId } = demarrer(undefined, [facture({ status: 'validated', invoiceNumber: 'F-1' })]);
		await findByTestId('invoice-row-date');
		const actions = [...container.querySelectorAll('tbody a, tbody button')].map((e) => e.getAttribute('aria-label'));
		expect(actions).toEqual(['Voir la facture F-1']);
	});

	// WCAG 2.5.3 : le nom accessible contient le mot affiché, dans les quatre langues.
	it.each(['fr-CH', 'de-CH', 'en-CH', 'it-CH'])('C-6 — %s : le nom du bouton Supprimer contient son texte', (langue) => {
		const ftl = readFileSync(`../crates/kesh-i18n/locales/${langue}/messages.ftl`, 'utf8');
		const cle = (k: string) => new RegExp(`^${k} = (.+)$`, 'm').exec(ftl)![1].trim().toLowerCase();
		expect(cle('invoice-list-delete-aria')).toContain(cle('invoice-delete-button'));
	});
});

// Story 99-4 (#1984) — le filtre de paiement de la liste des factures clients.
describe('liste des factures — le filtre de paiement (99-4)', () => {
	const adresse = (u: string) => new URL(u) as typeof page.url;
	const reponse = (items: InvoiceListItemResponse[], total = items.length) => ({ items, total, offset: 0, limit: 20 });
	const demarrer = (u = 'http://localhost/invoices', items = [facture({ status: 'validated' })]) => {
		page.url = adresse(u);
		vi.mocked(listInvoices).mockImplementation(async () => reponse(items) as never);
		return render(Page);
	};
	const requetes = () => vi.mocked(listInvoices).mock.calls.map((c) => c[0] ?? {});
	const adressesEcrites = () => vi.mocked(goto).mock.calls.map((c) => String(c[0]));
	const options = (sel: HTMLElement) =>
		[...(sel as HTMLSelectElement).options].map((o) => ({ v: o.value, t: o.textContent?.trim(), d: o.disabled }));
	const choisir = async (sel: HTMLElement, valeur: string) => {
		await fireEvent.change(sel, { target: { value: valeur } });
		await tick();
	};

	it('AC7 — le contrôle est nommé par son label, quatre options dans l’ordre, valeur initiale all', async () => {
		const { findByTestId, getByLabelText } = demarrer();
		const sel = await findByTestId('invoice-payment-filter');
		expect(getByLabelText('Paiement')).toBe(sel);
		expect(options(sel).map((o) => [o.v, o.t])).toEqual([
			['all', 'Toutes'],
			['unpaid', 'Impayées'],
			['overdue', 'En retard'],
			['paid', 'Payées'],
		]);
		expect((sel as HTMLSelectElement).value).toBe('all');
	});

	it('99-4 — le contrôle est présent pendant le chargement, en erreur et sur liste vide ; même nœud avant et après un geste', async () => {
		page.url = adresse('http://localhost/invoices');
		let livrer!: (r: unknown) => void;
		vi.mocked(listInvoices).mockImplementationOnce(() => new Promise((ok) => (livrer = ok)) as never);
		const { container, findByTestId, getByTestId, queryByTestId } = render(Page);
		const sel = await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(container.textContent).toContain('Chargement'));
		expect(getByTestId('invoice-payment-filter')).toBe(sel);
		livrer(reponse([]));
		await waitFor(() => expect(container.textContent).toContain('Aucune facture.'));
		expect(getByTestId('invoice-payment-filter')).toBe(sel);
		vi.mocked(listInvoices).mockRejectedValueOnce(new Error('panne'));
		await choisir(sel, 'paid');
		// 101-3 (#1987) : l'erreur n'est plus une liste vide ; le contrôle reste le même nœud.
		await findByTestId('invoice-list-load-error');
		expect(queryByTestId('invoice-empty-list')).toBeNull();
		expect(container.textContent).not.toContain('Aucune facture.');
		expect(getByTestId('invoice-payment-filter')).toBe(sel);
	});

	it('AC8 — par défaut aucune requête ne porte paymentStatus', async () => {
		const { findByTestId } = demarrer();
		await findByTestId('invoice-row-date');
		for (const q of requetes()) expect(q.paymentStatus === undefined || q.paymentStatus === 'all').toBe(true);
	});

	it.each(['unpaid', 'overdue', 'paid'])('AC8 — ?paymentStatus=%s : la première requête le porte', async (v) => {
		const { findByTestId } = demarrer(`http://localhost/invoices?paymentStatus=${v}`);
		const sel = await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(requetes().length).toBeGreaterThan(0));
		expect(requetes()[0].paymentStatus).toBe(v);
		expect((sel as HTMLSelectElement).value).toBe(v);
	});

	it.each(['bogus', 'PAID', ''])('AC8 — ?paymentStatus=%s : Toutes, rien envoyé', async (v) => {
		const { findByTestId } = demarrer(`http://localhost/invoices?paymentStatus=${v}`);
		const sel = await findByTestId('invoice-payment-filter');
		await findByTestId('invoice-row-date');
		expect((sel as HTMLSelectElement).value).toBe('all');
		for (const q of requetes()) expect(q.paymentStatus === undefined || q.paymentStatus === 'all').toBe(true);
	});

	it('AC8 — paymentStatus répété : la première valeur', async () => {
		const { findByTestId } = demarrer('http://localhost/invoices?paymentStatus=paid&paymentStatus=unpaid');
		await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(requetes()[0].paymentStatus).toBe('paid'));
	});

	it('AC8 — choisir un paiement relit à offset 0 et écrit l’adresse ; all n’est pas écrit', async () => {
		const { findByTestId } = demarrer('http://localhost/invoices?offset=20');
		const sel = await findByTestId('invoice-payment-filter');
		await findByTestId('invoice-row-date');
		await choisir(sel, 'overdue');
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
				expect.objectContaining({ paymentStatus: 'overdue', offset: 0 }),
			),
		);
		expect(adressesEcrites().at(-1)).toBe('/invoices?paymentStatus=overdue');
		await choisir(sel, 'all');
		await waitFor(() => expect(adressesEcrites().at(-1)).toBe('/invoices'));
	});

	it('AC8 — plage de dates invalide : la branche d’erreur de syncUrl écrit quand même paymentStatus (M4)', async () => {
		const { findByTestId } = demarrer('http://localhost/invoices?dateFrom=2026-05-02&dateTo=2026-05-01');
		const sel = await findByTestId('invoice-payment-filter');
		await choisir(sel, 'paid');
		await waitFor(() => expect(adressesEcrites().some((a) => a.includes('paymentStatus=paid'))).toBe(true));
		expect(adressesEcrites().at(-1)).not.toContain('dateFrom');
	});

	it('AC8 — le lien du contrôle de clôture (?status=draft&dateFrom…) : Brouillon, Paiement Toutes', async () => {
		const { findByTestId } = demarrer(
			'http://localhost/invoices?status=draft&dateFrom=2026-01-01&dateTo=2026-12-31',
		);
		const sel = await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(requetes().length).toBeGreaterThan(0));
		expect(requetes()[0]).toEqual(expect.objectContaining({ status: 'draft', dateFrom: '2026-01-01' }));
		expect(requetes()[0].paymentStatus === undefined || requetes()[0].paymentStatus === 'all').toBe(true);
		expect((sel as HTMLSelectElement).value).toBe('all');
		expect((document.getElementById('invoice-status-filter') as HTMLSelectElement).value).toBe('draft');
	});

	it('AC9 (a) — Paiement = Payées : Brouillon et Annulée du Statut grisées, Validée et Tous non (M11)', async () => {
		const { findByTestId } = demarrer('http://localhost/invoices?paymentStatus=paid');
		await findByTestId('invoice-payment-filter');
		const statut = document.getElementById('invoice-status-filter') as HTMLElement;
		expect(options(statut).map((o) => [o.v, o.d])).toEqual([
			['', false],
			['draft', true],
			['validated', false],
			['cancelled', true],
		]);
	});

	it('AC9 (b) — Statut = Brouillon : les trois paiements grisés, Toutes non (M11)', async () => {
		const { findByTestId } = demarrer('http://localhost/invoices?status=draft');
		const sel = await findByTestId('invoice-payment-filter');
		expect(options(sel).map((o) => [o.v, o.d])).toEqual([
			['all', false],
			['unpaid', true],
			['overdue', true],
			['paid', true],
		]);
	});

	it.each([
		['draft', 'paid'],
		['cancelled', 'overdue'],
	])('AC9 (c, d) — ?status=%s&paymentStatus=%s : le paiement l’emporte, adresse réécrite sans status', async (st, pay) => {
		const { findByTestId } = demarrer(`http://localhost/invoices?status=${st}&paymentStatus=${pay}`);
		const sel = await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(requetes().length).toBeGreaterThan(0));
		expect((sel as HTMLSelectElement).value).toBe(pay);
		expect((document.getElementById('invoice-status-filter') as HTMLSelectElement).value).toBe('');
		expect(adressesEcrites().at(-1)).toBe(`/invoices?paymentStatus=${pay}`);
	});

	it('AC9 (e) — ?status=validated&paymentStatus=paid est gardé tel quel', async () => {
		const { findByTestId } = demarrer('http://localhost/invoices?status=validated&paymentStatus=paid');
		await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(requetes().length).toBeGreaterThan(0));
		expect(requetes()[0]).toEqual(expect.objectContaining({ status: 'validated', paymentStatus: 'paid' }));
		expect(adressesEcrites().at(-1)).toBe('/invoices?status=validated&paymentStatus=paid');
	});

	it('AC9 (f) — aucune requête ne porte à la fois un statut draft/cancelled et un paiement ≠ all (M10)', async () => {
		for (const u of [
			'http://localhost/invoices?status=draft&paymentStatus=paid',
			'http://localhost/invoices?status=cancelled&paymentStatus=unpaid',
			'http://localhost/invoices?status=draft',
			'http://localhost/invoices?paymentStatus=overdue',
		]) {
			vi.mocked(listInvoices).mockClear();
			const { findByTestId, unmount } = demarrer(u);
			const sel = await findByTestId('invoice-payment-filter');
			await findByTestId('invoice-row-date');
			await choisir(sel, 'all');
			await choisir(sel, 'paid');
			const tout = requetes();
			expect(tout.length).toBeGreaterThan(0);
			for (const q of tout) {
				const contradictoire =
					(q.status === 'draft' || q.status === 'cancelled') && q.paymentStatus && q.paymentStatus !== 'all';
				expect(contradictoire, `${u} : ${JSON.stringify(q)}`).toBeFalsy();
			}
			unmount();
		}
	});

	it('AC10 — deux choix rapprochés : la réponse de la première, arrivée après la seconde, ne s’affiche pas', async () => {
		const { findByTestId, container } = demarrer();
		const sel = await findByTestId('invoice-payment-filter');
		await findByTestId('invoice-row-date');
		let premiere!: (r: unknown) => void;
		vi.mocked(listInvoices).mockImplementationOnce(() => new Promise((ok) => (premiere = ok)) as never);
		await choisir(sel, 'unpaid');
		vi.mocked(listInvoices).mockImplementationOnce(
			async () => reponse([facture({ id: 8, contactName: 'Seconde SA', status: 'validated' })]) as never,
		);
		await choisir(sel, 'paid');
		await waitFor(() => expect(container.textContent).toContain('Seconde SA'));
		premiere(reponse([facture({ id: 7, contactName: 'Première SA', status: 'validated' })]));
		await tick();
		expect(container.textContent).not.toContain('Première SA');
	});

	it('AC10 — avec 21 factures impayées, Suivant garde le paiement', async () => {
		page.url = adresse('http://localhost/invoices?paymentStatus=unpaid');
		vi.mocked(listInvoices).mockImplementation(
			async (q) => ({ items: [facture({ id: 1, status: 'validated' })], total: 21, offset: q?.offset ?? 0, limit: 20 }) as never,
		);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('invoice-pagination-next'));
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
				expect.objectContaining({ paymentStatus: 'unpaid', offset: 20 }),
			),
		);
	});

	it('AC10 — la page au-delà du total ramène à la dernière page en gardant le paiement', async () => {
		page.url = adresse('http://localhost/invoices?paymentStatus=unpaid&offset=40');
		vi.mocked(listInvoices).mockImplementation(async (q) => {
			const offset = q?.offset ?? 0;
			return offset >= 20
				? ({ items: [], total: 21, offset, limit: 20 } as never)
				: ({ items: [facture({ id: 1, status: 'validated' })], total: 21, offset, limit: 20 } as never);
		});
		render(Page);
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
				expect.objectContaining({ paymentStatus: 'unpaid', offset: 20 }),
			),
		);
	});

	it('AC11 — Réinitialiser ne touche ni au paiement ni au statut', async () => {
		const { findByTestId, findByText } = demarrer(
			'http://localhost/invoices?paymentStatus=paid&status=validated&dateFrom=2026-01-01',
		);
		const sel = await findByTestId('invoice-payment-filter');
		await fireEvent.click(await findByText('Réinitialiser'));
		await tick();
		expect((sel as HTMLSelectElement).value).toBe('paid');
		expect((document.getElementById('invoice-status-filter') as HTMLSelectElement).value).toBe('validated');
	});

	it('AC12 — liste vide sous un filtre : « Aucune facture. »', async () => {
		page.url = adresse('http://localhost/invoices?paymentStatus=overdue');
		vi.mocked(listInvoices).mockImplementation(async () => reponse([]) as never);
		const { container } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Aucune facture.'));
	});
});

// Story 101-3 (#1987) — une erreur de chargement n'est plus une liste vide.
describe('liste des factures — l’erreur de chargement (101-3, #1987)', () => {
	const adresse = (u: string) => new URL(u) as typeof page.url;
	const reponse = (items: InvoiceListItemResponse[], total = items.length) => ({ items, total, offset: 0, limit: 20 });
	const erreurApi = (message = 'Service indisponible', status = 503) => ({ code: 'service-unavailable', message, status });
	const REPLI = 'Les factures n\'ont pas pu être chargées.';
	const parDefaut = async () => reponse([facture()]);
	const differee = () => {
		let ok!: (r: unknown) => void;
		let ko!: (e: unknown) => void;
		const p = new Promise((res, rej) => {
			ok = res;
			ko = rej;
		});
		return { p, ok, ko };
	};
	const choisir = async (sel: HTMLElement, valeur: string) => {
		await fireEvent.change(sel, { target: { value: valeur } });
		await tick();
	};
	const lectures = () => vi.mocked(listInvoices).mock.calls.length;
	beforeEach(() => {
		page.url = adresse('http://localhost/invoices');
		vi.mocked(listInvoices).mockImplementation(parDefaut as never);
	});
	afterEach(() => {
		vi.mocked(listInvoices).mockImplementation(parDefaut as never);
		vi.mocked(getContact).mockReset();
		page.url = adresse('http://localhost/invoices');
	});

	it('AC1 — erreur d’API : l’avis (role alert, icône, message du serveur, Réessayer), ni liste vide, ni tableau, ni pagination, aucun toast', async () => {
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi());
		const { findByTestId, queryByTestId, container } = render(Page);
		const avis = await findByTestId('invoice-list-load-error');
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.querySelector('svg[aria-hidden="true"]')).not.toBeNull();
		expect(avis.textContent).toContain('Service indisponible');
		expect((await findByTestId('invoice-list-retry')).textContent?.trim()).toBe('Réessayer');
		expect(queryByTestId('invoice-empty-list')).toBeNull();
		expect(container.querySelector('table')).toBeNull();
		expect(container.textContent).not.toContain('Aucune facture.');
		expect(queryByTestId('invoice-pagination-count')).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
	});

	it('AC2 — une exception ordinaire, ou une ApiError au message vide : l’avis de repli, jamais « Aucune facture. »', async () => {
		vi.mocked(listInvoices).mockRejectedValueOnce(new Error('boom'));
		const r = render(Page);
		expect((await r.findByTestId('invoice-list-load-error')).textContent).toContain(REPLI);
		expect(r.container.textContent).not.toContain('boom');
		expect(r.queryByTestId('invoice-empty-list')).toBeNull();
		cleanup();
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi('', 500));
		const r2 = render(Page);
		expect((await r2.findByTestId('invoice-list-load-error')).textContent).toContain(REPLI);
		expect(r2.queryByTestId('invoice-empty-list')).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
	});

	it('AC3 — Réessayer relit avec les mêmes paramètres, une seule lecture par clic ; succès : le tableau ; échec : l’avis revient', async () => {
		vi.mocked(getContact).mockResolvedValue({ id: 7, name: 'Client Démo SA' } as ContactResponse);
		page.url = adresse(
			'http://localhost/invoices?search=abc&status=validated&paymentStatus=unpaid&contactId=7&dateFrom=2026-01-01&dateTo=2026-12-31&paused=paused&sortBy=ContactName&sortDirection=Asc&limit=10&offset=10',
		);
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi());
		const { findByTestId, queryByTestId } = render(Page);
		await findByTestId('invoice-list-load-error');
		const avant = lectures();
		const attendu = vi.mocked(listInvoices).mock.calls.at(-1)![0];
		expect(attendu).toEqual(
			expect.objectContaining({
				search: 'abc',
				status: 'validated',
				contactId: 7,
				dateFrom: '2026-01-01',
				dateTo: '2026-12-31',
				paused: 'paused',
				paymentStatus: 'unpaid',
				sortBy: 'ContactName',
				sortDirection: 'Asc',
				limit: 10,
				offset: 10,
			}),
		);
		// Échec encore : l’avis revient.
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi('Encore indisponible'));
		await fireEvent.click(await findByTestId('invoice-list-retry'));
		await waitFor(async () =>
			expect((await findByTestId('invoice-list-load-error')).textContent).toContain('Encore indisponible'),
		);
		expect(lectures()).toBe(avant + 1);
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(attendu);
		// Succès : le tableau, plus d’avis.
		await fireEvent.click(await findByTestId('invoice-list-retry'));
		await findByTestId('invoice-row-date');
		expect(lectures()).toBe(avant + 2);
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(attendu);
		expect(queryByTestId('invoice-list-load-error')).toBeNull();
	});

	it('AC3 — Réessayer qui rend une liste réellement vide : « Aucune facture. », sans avis', async () => {
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi());
		const { findByTestId, queryByTestId } = render(Page);
		vi.mocked(listInvoices).mockImplementation(async () => reponse([]) as never);
		await fireEvent.click(await findByTestId('invoice-list-retry'));
		await findByTestId('invoice-empty-list');
		expect(queryByTestId('invoice-list-load-error')).toBeNull();
	});

	it('AC4 — après une erreur, changer un filtre relit la liste et lève l’avis (mutation 1 : loadError non remis à zéro)', async () => {
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi());
		const { findByTestId, queryByTestId } = render(Page);
		await findByTestId('invoice-list-load-error');
		// Les filtres restent affichés au-dessus de l’avis.
		await choisir(await findByTestId('invoice-payment-filter'), 'unpaid');
		await findByTestId('invoice-row-date');
		expect(queryByTestId('invoice-list-load-error')).toBeNull();
		expect(queryByTestId('invoice-empty-list')).toBeNull();
	});

	it('scénario imposé — tableau affiché, erreur sur un filtre, relecture en attente : « Chargement… », aucune ligne périmée (mutation 8)', async () => {
		const { findByTestId, queryByTestId, container } = render(Page);
		await findByTestId('invoice-row-date');
		const sel = await findByTestId('invoice-payment-filter');
		vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi());
		await choisir(sel, 'unpaid');
		await findByTestId('invoice-list-load-error');
		expect(queryByTestId('invoice-row-date')).toBeNull();
		const d = differee();
		vi.mocked(listInvoices).mockImplementationOnce(() => d.p as never);
		await choisir(sel, 'overdue');
		await waitFor(() => expect(container.textContent).toContain('Chargement'));
		expect(queryByTestId('invoice-row-date')).toBeNull();
		expect(container.querySelector('table')).toBeNull();
		expect(queryByTestId('invoice-list-load-error')).toBeNull();
		expect(queryByTestId('invoice-empty-list')).toBeNull();
		d.ok(reponse([facture()]));
		await findByTestId('invoice-row-date');
	});

	it('AC4 — une réponse périmée ne pose pas l’erreur (mutation 5)', async () => {
		const lente = differee();
		vi.mocked(listInvoices).mockImplementationOnce(() => lente.p as never);
		const { findByTestId, queryByTestId } = render(Page);
		const sel = await findByTestId('invoice-payment-filter');
		await waitFor(() => expect(lectures()).toBe(1));
		await choisir(sel, 'unpaid');
		await findByTestId('invoice-row-date');
		lente.ko(erreurApi('Tardive'));
		await new Promise((r) => setTimeout(r, 20));
		expect(queryByTestId('invoice-list-load-error')).toBeNull();
		expect(queryByTestId('invoice-row-date')).not.toBeNull();
	});

	it('AC4 — état initial : adresse à ?contactId=, getContact en attente : « Chargement… », ni liste vide ni tableau (mutation 9)', async () => {
		const c = differee();
		vi.mocked(getContact).mockImplementation(() => c.p as never);
		page.url = adresse('http://localhost/invoices?contactId=7');
		const { container, queryByTestId, findByTestId } = render(Page);
		await tick();
		expect(container.textContent).toContain('Chargement');
		expect(queryByTestId('invoice-empty-list')).toBeNull();
		expect(container.querySelector('table')).toBeNull();
		expect(container.textContent).not.toContain('Aucune facture.');
		c.ok({ id: 7, name: 'Client Démo SA' });
		await findByTestId('invoice-row-date');
	});

	describe('l’avis reste tant qu’aucune nouvelle lecture n’a eu lieu (gardes de date)', () => {
		const champ = (id: string, r: { container: HTMLElement }) => r.container.querySelector(`#${id}`) as HTMLInputElement;
		const quitter = async (input: HTMLInputElement, v: string) => {
			await fireEvent.input(input, { target: { value: v } });
			await fireEvent.blur(input);
			await tick();
		};

		it('échec de lecture, puis une date illisible : l’avis reste, « Aucune facture. » absent', async () => {
			vi.mocked(listInvoices).mockRejectedValueOnce(erreurApi());
			const r = render(Page);
			await r.findByTestId('invoice-list-load-error');
			await quitter(champ('invoice-date-from', r), 'abc');
			await tick();
			expect(r.queryByTestId('invoice-list-load-error')).not.toBeNull();
			expect(r.queryByTestId('invoice-empty-list')).toBeNull();
			expect(r.container.textContent).not.toContain('Aucune facture.');
			expect(r.container.textContent).toContain('Saisissez une date au format');
		});

		it('échec de lecture, puis une plage inversée : l’avis reste, « Aucune facture. » absent', async () => {
			vi.mocked(listInvoices).mockRejectedValue(erreurApi());
			const r = render(Page);
			await r.findByTestId('invoice-list-load-error');
			await quitter(champ('invoice-date-from', r), '02.05.2026');
			await quitter(champ('invoice-date-to', r), '01.05.2026');
			await waitFor(() => expect(r.container.textContent).toContain('antérieure ou égale'));
			expect(r.queryByTestId('invoice-list-load-error')).not.toBeNull();
			expect(r.queryByTestId('invoice-empty-list')).toBeNull();
		});

		it('sans échec préalable, une plage inversée garde la liste vide (comportement existant)', async () => {
			const r = render(Page);
			await r.findByTestId('invoice-row-date');
			await quitter(champ('invoice-date-from', r), '02.05.2026');
			await quitter(champ('invoice-date-to', r), '01.05.2026');
			await r.findByTestId('invoice-empty-list');
			expect(r.queryByTestId('invoice-list-load-error')).toBeNull();
		});
	});

	it('AC6 — une réponse 200 sans élément reste « Aucune facture. », sans avis', async () => {
		vi.mocked(listInvoices).mockImplementation(async () => reponse([]) as never);
		const { findByTestId, queryByTestId } = render(Page);
		expect((await findByTestId('invoice-empty-list')).textContent?.trim()).toBe('Aucune facture.');
		expect(queryByTestId('invoice-list-load-error')).toBeNull();
	});
});

// Story 119-3 (#2137) — le contact du filtre ne se lit pas : le filtre reste, l'écran le dit.
describe('liste des factures — filtre dont le contact ne se lit pas (119-3, #2137)', () => {
	const ouvrir = (u: string) => {
		page.url = new URL(u) as typeof page.url;
		vi.mocked(getContact).mockRejectedValueOnce({ code: 'INTERNAL_ERROR', status: 500, message: 'x' });
		vi.mocked(listInvoices).mockImplementation(
			async () => ({ items: [facture()], total: 41, offset: 0, limit: 20 }) as never,
		);
		return render(Page);
	};
	const adresse = () => String(vi.mocked(goto).mock.lastCall?.[0]);
	afterEach(() => {
		page.url = new URL('http://localhost/invoices') as typeof page.url;
	});

	// MUTATION : oublier l'identifiant dans la lecture ou dans l'adresse ; ne pas revenir à la première page.
	it('la lecture et l’adresse gardent le contact ; « Voir tous les contacts » le retire', async () => {
		const r = ouvrir('http://localhost/invoices?contactId=7&offset=20');
		expect((await r.findByTestId('invoice-contact-unread')).textContent).toContain(
			"Le contact du filtre n'a pas pu être lu. La liste reste limitée à ses factures.",
		);
		await r.findByTestId('invoice-row-date');
		expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ contactId: 7, offset: 20 }));
		expect(adresse()).toContain('contactId=7');
		await fireEvent.click(r.getByTestId('invoice-contact-unread-clear'));
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(
				expect.objectContaining({ contactId: undefined, offset: 0 }),
			),
		);
		expect(adresse()).not.toContain('contactId');
		expect(r.queryByTestId('invoice-contact-unread')).toBeNull();
		// MUTATION : ne pas rendre le focus au champ Contact (le bouton disparaît avec l'avis).
		expect(document.activeElement?.id).toBe('invoice-contact-filter');
	});

	// MUTATION : poser l'identifiant sans regarder si un contact a été choisi pendant la lecture.
	it('un contact choisi pendant la lecture de celui de l’adresse : aucun avis quand elle échoue', async () => {
		let echouer!: (e: unknown) => void;
		page.url = new URL('http://localhost/invoices?contactId=7') as typeof page.url;
		vi.mocked(getContact).mockReturnValueOnce(new Promise((_, ko) => (echouer = ko)) as never);
		vi.mocked(listContacts).mockResolvedValueOnce({
			items: [{ id: 9, name: 'Autre SA' }],
			total: 1,
			offset: 0,
			limit: 50,
		} as never);
		const r = render(Page);
		await fireEvent.focus(r.getByLabelText('Contact'));
		await fireEvent.mouseDown(await r.findByRole('option', { name: 'Autre SA' }));
		echouer({ code: 'INTERNAL_ERROR', status: 500, message: 'x' });
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ contactId: 9 })),
		);
		expect(r.queryByTestId('invoice-contact-unread')).toBeNull();
	});

	// MUTATION : l'autre branche de `syncUrl` (plage de dates inversée).
	it('une plage de dates inversée garde aussi le contact dans l’adresse', async () => {
		const r = ouvrir('http://localhost/invoices?contactId=7&dateFrom=2026-05-01&dateTo=2026-04-01');
		await r.findByTestId('invoice-date-range-error');
		expect(adresse()).toContain('contactId=7');
	});

	// MUTATION : *Réinitialiser* absent, ou sans effet sur ce filtre.
	it('« Réinitialiser » est offert et retire ce filtre', async () => {
		const r = ouvrir('http://localhost/invoices?contactId=7');
		await fireEvent.click(await r.findByText('Réinitialiser'));
		await waitFor(() =>
			expect(vi.mocked(listInvoices)).toHaveBeenLastCalledWith(expect.objectContaining({ contactId: undefined })),
		);
		expect(r.queryByTestId('invoice-contact-unread')).toBeNull();
	});
});
