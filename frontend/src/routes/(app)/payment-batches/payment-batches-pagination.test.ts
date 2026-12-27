// Story 106-4 (#906) — la liste des lots de paiement se pagine : au-delà de cent lots, rien ne
// disparaît. Les tests contrôlent les ARGUMENTS de `listPaymentBatches` (offset 0, 50, 100) :
// l'union de trois pages sur un simulacre qui découpe lui-même la liste serait vraie par
// construction.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
//
// Consigne jsdom (AC5) : sous un `fieldset` désactivé, `button.disabled` reste faux ; on lit
// `closest('fieldset').disabled` et l'on clique par `btn.click()` natif, jamais `fireEvent.click`
// (Svelte 5 délègue `onclick` et appellerait le gestionnaire d'un bouton désactivé).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { render, fireEvent } from '@testing-library/svelte';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
import type { PaymentBatchListItemResponse } from '$lib/features/payment-batches/payment-batches.types';

const pageSource = readFileSync(`${import.meta.dirname}/+page.svelte`, 'utf8');

const pageState = vi.hoisted(() => ({ url: new URL('http://localhost/payment-batches') }));
vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: pageState }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
const createPaymentBatchMock = vi.fn();
const listPaymentBatchesMock = vi.fn();
vi.mock('$lib/features/payment-batches/payment-batches.api', () => ({
	createPaymentBatch: (b: unknown) => createPaymentBatchMock(b),
	listPaymentBatches: (q: unknown) => listPaymentBatchesMock(q),
}));
const listSupplierInvoicesMock = vi.fn();
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	listSupplierInvoices: (q: unknown) => listSupplierInvoicesMock(q),
}));
const listBankAccountsMock = vi.fn<() => Promise<BankAccountSummary[]>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: () => listBankAccountsMock(),
}));

import { goto } from '$app/navigation';
import Page from './+page.svelte';

const gotoMock = vi.mocked(goto);

/** Un lot d'identifiant donné (identifiants seuls, aucune donnée réelle). */
function lot(id: number): PaymentBatchListItemResponse {
	return {
		id,
		bankAccountId: 1,
		status: 'created',
		requestedExecutionDate: '2026-06-30',
		totalAmount: '100.00',
		createdAt: '2026-06-01T08:00:00',
	} as unknown as PaymentBatchListItemResponse;
}

/** Les lots `from` à `to` inclus, du plus récent (identifiant le plus grand) au plus ancien. */
function descendant(from: number, to: number) {
	return Array.from({ length: from - to + 1 }, (_, i) => lot(from - i));
}

/** Une promesse dont l'issue se décide à la main. */
function differe<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

/** Un simulacre qui découpe `store` selon `limit` et `offset`, et enregistre les arguments. */
function serveur(store: { items: PaymentBatchListItemResponse[] }) {
	listPaymentBatchesMock.mockImplementation(async (q: { limit: number; offset: number }) => ({
		items: store.items.slice(q.offset, q.offset + q.limit),
		total: store.items.length,
		offset: q.offset,
		limit: q.limit,
	}));
}

const args = () => listPaymentBatchesMock.mock.calls.map((c) => c[0]);
const lignes = (c: HTMLElement) =>
	Array.from(c.querySelectorAll('[data-testid="payment-batch-row"] td:first-child')).map((e) =>
		e.textContent?.trim(),
	);

function facture(id: number) {
	return {
		id,
		contactId: 1,
		contactName: `Fournisseur ${id}`,
		supplierInvoiceNumber: `FF-${id}`,
		status: 'open' as const,
		invoiceDate: '2026-05-10',
		dueDate: null,
		totalAmount: '100.00',
		openPaymentBatchId: null,
	};
}

function compte(): BankAccountSummary {
	return {
		id: 1,
		bankName: 'UBS',
		description: 'Test',
		iban: 'CH9300762011623852957',
		qrIban: null,
		accountKind: 'bank',
		cardLast4: null,
		provider: null,
		paypal: null,
		wise: null,
		stripe: null,
		isPrimary: true,
		journalAccountId: 1020,
		version: 1,
		archived: false,
		closedOn: null,
		currentBalance: null,
		lastTransactionDate: null,
		statementClosingBalance: null,
		statementDate: null,
		ledgerBalanceAtStatement: null,
		statementGap: null,
	};
}

const perdue = { code: 'NETWORK_ERROR', status: 0, message: 'réseau' };
const panne = { code: 'INTERNAL', status: 500, message: 'panne de lecture' };
const RESULT = { batch: { id: 9 }, failed: [] };

beforeEach(() => {
	vi.clearAllMocks();
	createPaymentBatchMock.mockReset();
	listPaymentBatchesMock.mockReset();
	listSupplierInvoicesMock.mockReset();
	listSupplierInvoicesMock.mockResolvedValue({ items: [facture(1), facture(2)], total: 2 });
	listBankAccountsMock.mockResolvedValue([compte()]);
	pageState.url = new URL('http://localhost/payment-batches');
});

/** Monte la page ; attend la première lecture affichée. */
async function monter(testidAttendu = 'payment-batches-table') {
	const utils = render(Page);
	await utils.findByTestId(testidAttendu);
	return utils;
}

const bouton = (c: HTMLElement, id: string) =>
	c.querySelector(`[data-testid="payment-batches-${id}"]`) as HTMLButtonElement;

async function suivant(utils: Awaited<ReturnType<typeof monter>>) {
	bouton(utils.container, 'next').click();
}

/** Ouvre le formulaire, choisit compte, date et facture 1. */
async function remplir(utils: Awaited<ReturnType<typeof monter>>) {
	await fireEvent.click(await utils.findByTestId('payment-batch-new'));
	const form = await utils.findByTestId('payment-batch-form');
	const [box] = await utils.findAllByTestId('payment-batch-invoice-checkbox');
	const select = form.querySelector('select') as HTMLSelectElement;
	const date = form.querySelector('input[type="date"]') as HTMLInputElement;
	await fireEvent.change(select, { target: { value: '1' } });
	await fireEvent.input(date, { target: { value: '2026-06-30' } });
	await fireEvent.click(box);
	return form;
}
const soumettre = (form: HTMLElement) =>
	form.dispatchEvent(new Event('submit', { cancelable: true, bubbles: true }));

const plage = (c: HTMLElement) => c.querySelector('[role="status"]')?.textContent ?? '';
const compteur = (c: HTMLElement) =>
	c.querySelector('[data-testid="payment-batches-count"]')?.textContent ?? '';

describe('AC1 — au-delà de cent, rien ne disparaît', () => {
	it('120 lots : trois pages, offsets 0, 50, 100, jamais limit 100', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		expect(args()).toEqual([{ limit: 50, offset: 0 }]);
		expect(lignes(u.container)).toHaveLength(50);
		expect(lignes(u.container)[0]).toBe('#120');
		expect(lignes(u.container)[49]).toBe('#71');
		expect(compteur(u.container)).toBe('120 lots');
		expect(plage(u.container)).toBe('1–50 sur 120');

		await suivant(u);
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		expect(args()[1]).toEqual({ limit: 50, offset: 50 });
		expect(lignes(u.container)[49]).toBe('#21');
		expect(plage(u.container)).toBe('51–100 sur 120');

		await suivant(u);
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#20'));
		expect(args()[2]).toEqual({ limit: 50, offset: 100 });
		expect(lignes(u.container)).toHaveLength(20);
		expect(lignes(u.container)[19]).toBe('#1');
		expect(bouton(u.container, 'next').disabled).toBe(true);

		bouton(u.container, 'prev').click();
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		expect(args()[3]).toEqual({ limit: 50, offset: 50 });
	});
});

describe('AC2 — une seule page : pas de boutons', () => {
	it('30 lots : compteur seul', async () => {
		serveur({ items: descendant(30, 1) });
		const u = await monter();
		expect(lignes(u.container)).toHaveLength(30);
		expect(compteur(u.container)).toBe('30 lots');
		expect(plage(u.container)).toBe('');
		expect(bouton(u.container, 'prev')).toBeNull();
		expect(bouton(u.container, 'next')).toBeNull();
	});
	it('1 lot : « 1 lot »', async () => {
		serveur({ items: [lot(1)] });
		const u = await monter();
		expect(compteur(u.container)).toBe('1 lot');
	});
	it('0 lot : message existant, sans Pagination', async () => {
		serveur({ items: [] });
		const u = render(Page);
		await vi.waitFor(() => expect(u.container.textContent).toContain('Aucun lot de paiement'));
		expect(compteur(u.container)).toBe('');
		expect(bouton(u.container, 'next')).toBeNull();
	});
});

describe('AC3 — l’adresse porte la page', () => {
	it('?offset=50&limit=200 : première lecture à offset 50, limit ignoré', async () => {
		pageState.url = new URL('http://localhost/payment-batches?offset=50&limit=200');
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		expect(args()[0]).toEqual({ limit: 50, offset: 50 });
		expect(plage(u.container)).toBe('51–100 sur 120');
	});
	it.each(['-5', 'abc'])('?offset=%s : offset 0', async (v) => {
		pageState.url = new URL(`http://localhost/payment-batches?offset=${v}`);
		serveur({ items: descendant(120, 1) });
		await monter();
		expect(args()[0]).toEqual({ limit: 50, offset: 0 });
	});
	it('la lecture réussie écrit l’adresse par replaceState ; offset 0 : sans paramètre', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		expect(gotoMock).toHaveBeenLastCalledWith(
			'/payment-batches',
			expect.objectContaining({ replaceState: true }),
		);
		await suivant(u);
		await vi.waitFor(() =>
			expect(gotoMock).toHaveBeenLastCalledWith(
				'/payment-batches?offset=50',
				expect.objectContaining({ replaceState: true }),
			),
		);
		bouton(u.container, 'prev').click();
		await vi.waitFor(() =>
			expect(gotoMock).toHaveBeenLastCalledWith(
				'/payment-batches',
				expect.objectContaining({ replaceState: true }),
			),
		);
	});
	it('une lecture périmée n’écrit pas l’adresse', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		const d50 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d50.promise);
		await suivant(u);
		const d0 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d0.promise);
		// Une seconde lecture part sans passer par les boutons (réponse perdue) : voir AC6.
		// Ici : lecture 50 en attente, on la périme par un montage de lecture plus récente.
		const form = await remplir(u);
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		gotoMock.mockClear();
		soumettre(form);
		await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(3));
		gotoMock.mockClear(); // l'effacement d'`offset` de l'avis « figé » est écrit tout de suite
		d0.resolve({ items: descendant(120, 71), total: 120, offset: 0, limit: 50 });
		await vi.waitFor(() => expect(gotoMock).toHaveBeenCalledTimes(1));
		gotoMock.mockClear();
		d50.resolve({ items: descendant(70, 21), total: 120, offset: 50, limit: 50 });
		await new Promise((r) => setTimeout(r, 0));
		expect(gotoMock).not.toHaveBeenCalled();
	});
	it('garde de démontage : aucune écriture d’adresse après unmount (montage)', async () => {
		const d = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d.promise);
		const u = render(Page);
		await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(1));
		gotoMock.mockClear();
		u.unmount();
		d.resolve({ items: descendant(60, 11), total: 60, offset: 0, limit: 50 });
		await new Promise((r) => setTimeout(r, 0));
		expect(gotoMock).not.toHaveBeenCalled();
	});
	it('garde de démontage : réponse perdue et création réussie', async () => {
		for (const issue of ['perdue', 'reussie']) {
			vi.clearAllMocks();
			createPaymentBatchMock.mockReset();
			listPaymentBatchesMock.mockReset();
			serveur({ items: descendant(60, 1) });
			const u = await monter();
			const form = await remplir(u);
			const d = differe<unknown>();
			listPaymentBatchesMock.mockReturnValueOnce(d.promise);
			if (issue === 'perdue') createPaymentBatchMock.mockRejectedValueOnce(perdue);
			else createPaymentBatchMock.mockResolvedValueOnce(RESULT);
			soumettre(form);
			await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(2));
			gotoMock.mockClear();
			u.unmount();
			d.resolve({ items: descendant(60, 11), total: 60, offset: 0, limit: 50 });
			await new Promise((r) => setTimeout(r, 0));
			expect(gotoMock).not.toHaveBeenCalled();
		}
	});
	it('l’adresse ne relance aucune lecture', async () => {
		serveur({ items: descendant(120, 1) });
		await monter();
		const avant = listPaymentBatchesMock.mock.calls.length;
		pageState.url = new URL('http://localhost/payment-batches?offset=100');
		await new Promise((r) => setTimeout(r, 0));
		expect(listPaymentBatchesMock.mock.calls.length).toBe(avant);
		// `pageState` n'est pas réactif : l'absence de `$effect` se prouve aussi à la source
		// (lignes de code seulement : un commentaire qui cite le mot ne compte pas).
		expect(pageSource).not.toMatch(/^\s*\$effect(\.pre)?\s*\(/m);
	});
});

describe('AC4 — après toute création, la page 1 est relue', () => {
	const cas: Array<['réussie' | 'perdue', 1 | 2]> = [
		['réussie', 1],
		['réussie', 2],
		['perdue', 1],
		['perdue', 2],
	];
	it.each(cas)('création %s depuis la page %i', async (issue, depart) => {
		const store = { items: descendant(120, 1) };
		serveur(store);
		const u = await monter();
		if (depart === 2) {
			await suivant(u);
			await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		}
		const form = await remplir(u);
		const avant = listPaymentBatchesMock.mock.calls.length;
		store.items = [lot(121), ...store.items];
		if (issue === 'réussie') createPaymentBatchMock.mockResolvedValueOnce(RESULT);
		else createPaymentBatchMock.mockRejectedValueOnce(perdue);
		soumettre(form);
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#121'));
		expect(listPaymentBatchesMock.mock.calls.length).toBe(avant + 1);
		expect(args().at(-1)).toEqual({ limit: 50, offset: 0 });
		expect(plage(u.container)).toBe('1–50 sur 121');
	});
	it('réponse perdue, relecture en échec depuis la page 2 : avis et page 2 gardés', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		await suivant(u);
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		const form = await remplir(u);
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		soumettre(form);
		await u.findByTestId('payment-batch-unknown-outcome');
		await new Promise((r) => setTimeout(r, 0));
		expect(lignes(u.container)[0]).toBe('#70');
		expect(plage(u.container)).toBe('51–100 sur 120');
		expect(u.container.textContent).not.toContain('panne de lecture');
		expect(u.queryByTestId('payment-batch-form-error')).toBeNull();
		// Le rechargement (geste du manuel) doit ramener à la page 1 : l'adresse perd son offset.
		expect(gotoMock).toHaveBeenLastCalledWith('/payment-batches', expect.anything());
	});
});

// Story 119-4 § 1 (#2139) — la relecture qui suit une réponse perdue échoue : la liste est
// périmée, et l'écran le dit.
describe('réponse perdue, puis relecture en échec (#2139)', () => {
	it('les deux avis ; Réessayer relit la page 1 et lève celui de la liste ; le formulaire reste figé', async () => {
		const store = { items: descendant(120, 1) };
		serveur(store);
		const u = await monter();
		await suivant(u);
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		const form = await remplir(u);
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		soumettre(form);
		await u.findByTestId('payment-batch-unknown-outcome');
		const avis = await u.findByTestId('payment-batches-page-error');
		expect(avis.textContent).toContain(
			'La liste des lots n’a pas pu être relue : un lot créé peut ne pas y figurer.',
		);

		store.items = [lot(121), ...store.items];
		u.getByTestId('payment-batches-page-retry').click();
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#121'));
		expect(args().at(-1)).toEqual({ limit: 50, offset: 0 });
		expect(u.queryByTestId('payment-batches-page-error')).toBeNull();
		expect(u.queryByTestId('payment-batch-unknown-outcome')).not.toBeNull();
		expect(form.querySelector('fieldset')!.disabled).toBe(true);
		expect(createPaymentBatchMock).toHaveBeenCalledTimes(1);
	});

	/** Depuis la page 2 : réponse perdue, relecture en échec ; rend l'avis affiché. */
	async function relectureEnEchec() {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		await suivant(u);
		await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		const form = await remplir(u);
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		soumettre(form);
		await u.findByTestId('payment-batches-page-error');
		return u;
	}

	it('Réessayer reste affiché et garde le focus pendant la lecture, sans seconde lecture ; puis le focus passe à la liste', async () => {
		const u = await relectureEnEchec();
		const d = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d.promise);
		const lectures = args().length;
		const reessayer = u.getByTestId('payment-batches-page-retry') as HTMLButtonElement;
		reessayer.focus();
		reessayer.click();
		await vi.waitFor(() => expect(reessayer.getAttribute('aria-busy')).toBe('true'));
		expect(reessayer.isConnected).toBe(true);
		expect(reessayer.getAttribute('aria-disabled')).toBe('true');
		// `disabled` retirerait le focus dans un navigateur (jsdom ne le montre pas).
		expect(reessayer.disabled).toBe(false);
		expect(document.activeElement).toBe(reessayer);
		reessayer.click();
		expect(args().length).toBe(lectures + 1);

		d.resolve({ items: descendant(120, 71), total: 120, offset: 0, limit: 50 });
		await vi.waitFor(() => expect(u.queryByTestId('payment-batches-page-error')).toBeNull());
		await vi.waitFor(() =>
			expect(document.activeElement).toBe(u.getByTestId('payment-batches-table')),
		);
	});

	it('Réessayer échoue aussi, formulaire figé : l’avis dit encore qu’un lot peut manquer', async () => {
		const u = await relectureEnEchec();
		const d = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d.promise);
		u.getByTestId('payment-batches-page-retry').click();
		d.reject(panne);
		await vi.waitFor(() =>
			expect(u.queryByTestId('payment-batches-page-retry')?.getAttribute('aria-busy')).toBe('false'),
		);
		expect(u.getByTestId('payment-batches-page-error').textContent).toContain(
			'un lot créé peut ne pas y figurer',
		);
	});

	// Réunion du lot 2 (revue P2, L1) — l'avis « page 2 non lue » est déjà affiché quand la réponse du lot se
	// perd. Mutation : `pageErrorOffset = 0` posé seulement à l'échec de la relecture → la page 2, rouge.
	it('avis d’une page déjà affiché : Réessayer pendant la relecture automatique relit la page 1', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		await suivant(u);
		await u.findByTestId('payment-batches-page-error');
		const form = await remplir(u);
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		listPaymentBatchesMock.mockReturnValueOnce(differe<unknown>().promise);
		soumettre(form);
		await u.findByTestId('payment-batch-unknown-outcome');
		const lectures = args().length;
		expect(args().at(-1)).toEqual({ limit: 50, offset: 0 });
		u.getByTestId('payment-batches-page-retry').click();
		await vi.waitFor(() => expect(args().length).toBe(lectures + 1));
		expect(args().at(-1)).toEqual({ limit: 50, offset: 0 });
		await vi.waitFor(() => expect(u.queryByTestId('payment-batches-page-error')).toBeNull());
		expect(lignes(u.container)[0]).toBe('#120');
	});

	it('la liste, qui reçoit le focus, a un nom accessible', async () => {
		serveur({ items: descendant(3, 1) });
		const u = await monter();
		expect(u.getByRole('table', { name: 'Paiements fournisseurs' })).toBe(
			u.getByTestId('payment-batches-table'),
		);
	});
});

// Story 119-4 § 2 (#2229) — la page précédente et sa pagination restent affichées pendant la
// lecture : le bouton qui a le focus ne quitte pas l'écran.
describe('le focus au changement de page (#2229)', () => {
	const occupe = (c: HTMLElement) =>
		c.querySelector('[data-testid="payment-batches-table"]')?.getAttribute('aria-busy');

	it.each([
		['une page suivante existe : le focus reste sur Suivant', 120, 'next'],
		['dernière page, Suivant s’éteint : le focus passe à Précédent', 60, 'prev'],
	])('%s', async (_titre, nombre, attendu) => {
		serveur({ items: descendant(nombre, 1) });
		const u = await monter();
		expect(occupe(u.container)).toBe('false');
		const d = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d.promise);
		bouton(u.container, 'next').focus();
		await suivant(u);
		await vi.waitFor(() => expect(occupe(u.container)).toBe('true'));
		expect(lignes(u.container)[0]).toBe(`#${nombre}`);
		expect(document.activeElement).toBe(bouton(u.container, 'next'));
		d.resolve({
			items: descendant(nombre - 50, Math.max(1, nombre - 99)),
			total: nombre,
			offset: 50,
			limit: 50,
		});
		await vi.waitFor(() => expect(occupe(u.container)).toBe('false'));
		expect(lignes(u.container)[0]).toBe(`#${nombre - 50}`);
		expect(document.activeElement).toBe(bouton(u.container, attendu));
	});
});

describe('AC5 — sous l’avis « réponse perdue », la pagination est bloquée', () => {
	it.each([1, 2])('depuis la page %i', async (depart) => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		if (depart === 2) {
			await suivant(u);
			await vi.waitFor(() => expect(lignes(u.container)[0]).toBe('#70'));
		}
		const form = await remplir(u);
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		// Depuis la page 2, la relecture échoue : la page 2 reste, les deux boutons se jugent.
		if (depart === 2) listPaymentBatchesMock.mockRejectedValueOnce(panne);
		soumettre(form);
		await u.findByTestId('payment-batch-unknown-outcome');
		await new Promise((r) => setTimeout(r, 0));
		const prev = bouton(u.container, 'prev');
		const next = bouton(u.container, 'next');
		expect(prev.closest('fieldset')!.disabled).toBe(true);
		expect(next.closest('fieldset')!.disabled).toBe(true);
		expect(compteur(u.container)).toBe('120 lots');
		const lectures = listPaymentBatchesMock.mock.calls.length;
		prev.click();
		next.click();
		await new Promise((r) => setTimeout(r, 0));
		expect(listPaymentBatchesMock.mock.calls.length).toBe(lectures);

		await fireEvent.click(await u.findByTestId('payment-batch-resume-entry'));
		expect(bouton(u.container, 'next').closest('fieldset')!.disabled).toBe(false);
		if (depart === 2) expect(bouton(u.container, 'prev').closest('fieldset')!.disabled).toBe(false);
		bouton(u.container, 'next').click();
		await vi.waitFor(() => expect(listPaymentBatchesMock.mock.calls.length).toBe(lectures + 1));
	});
});

describe('AC6 — les réponses qui se croisent', () => {
	const page1 = { items: descendant(120, 71), total: 120, offset: 0, limit: 50 };
	const page2 = { items: descendant(70, 21), total: 120, offset: 50, limit: 50 };

	/** Page 1 affichée, formulaire rempli, envoi en vol (promesse différée). */
	async function enVol() {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		const form = await remplir(u);
		const dc = differe<unknown>();
		createPaymentBatchMock.mockReturnValueOnce(dc.promise);
		soumettre(form);
		await vi.waitFor(() => expect(createPaymentBatchMock).toHaveBeenCalledTimes(1));
		return { u, dc };
	}

	it('(i) réponse perdue : load(0) avant load(50) : la page 1, occupée jusqu’à la fin de load(50)', async () => {
		const { u, dc } = await enVol();
		const d50 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d50.promise);
		await suivant(u);
		const occupe = () => u.getByTestId('payment-batches-table').getAttribute('aria-busy');
		await vi.waitFor(() => expect(occupe()).toBe('true'));
		const d0 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d0.promise);
		dc.reject(perdue);
		await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(3));
		d0.resolve(page1);
		await new Promise((r) => setTimeout(r, 0));
		expect(occupe()).toBe('true');
		d50.resolve(page2);
		await vi.waitFor(() => expect(occupe()).toBe('false'));
		expect(plage(u.container)).toBe('1–50 sur 120');
		expect(lignes(u.container)[0]).toBe('#120');
	});

	it('(ii) load(50) avant load(0) : la page 1 à la fin', async () => {
		const { u, dc } = await enVol();
		const d50 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d50.promise);
		await suivant(u);
		const d0 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d0.promise);
		dc.reject(perdue);
		await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(3));
		d50.resolve(page2);
		d0.resolve(page1);
		await vi.waitFor(() => expect(plage(u.container)).toBe('1–50 sur 120'));
		expect(lignes(u.container)[0]).toBe('#120');
	});

	for (const ordre of ['50 puis 0', '0 puis 50']) {
		it(`(iii) création réussie : la page 2 reste (${ordre})`, async () => {
			const { u, dc } = await enVol();
			const d0 = differe<unknown>();
			listPaymentBatchesMock.mockReturnValueOnce(d0.promise);
			dc.resolve(RESULT);
			await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(2));
			const d50 = differe<unknown>();
			listPaymentBatchesMock.mockReturnValueOnce(d50.promise);
			await suivant(u);
			if (ordre === '50 puis 0') {
				d50.resolve(page2);
				d0.resolve(page1);
			} else {
				d0.resolve(page1);
				d50.resolve(page2);
			}
			await vi.waitFor(() => expect(plage(u.container)).toBe('51–100 sur 120'));
			expect(lignes(u.container)[0]).toBe('#70');
		});
	}

	it('(iv) lecture périmée qui rejette : ni errorMsg ni formError, loading levé', async () => {
		const { u, dc } = await enVol();
		const d50 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d50.promise);
		await suivant(u);
		const d0 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d0.promise);
		dc.reject(perdue);
		await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(3));
		d0.resolve(page1);
		d50.reject(panne);
		await vi.waitFor(() =>
			expect(u.getByTestId('payment-batches-table').getAttribute('aria-busy')).toBe('false'),
		);
		expect(u.container.textContent).not.toContain('panne de lecture');
		expect(u.queryByTestId('payment-batch-form-error')).toBeNull();
	});

	it('(iv bis) load(0) de la création qui rejette après un nouveau changement de page', async () => {
		const { u, dc } = await enVol();
		const d0 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d0.promise);
		dc.resolve(RESULT);
		await vi.waitFor(() => expect(listPaymentBatchesMock).toHaveBeenCalledTimes(2));
		const d50 = differe<unknown>();
		listPaymentBatchesMock.mockReturnValueOnce(d50.promise);
		await suivant(u);
		d50.resolve(page2);
		await vi.waitFor(() => expect(plage(u.container)).toBe('51–100 sur 120'));
		d0.reject(panne);
		await new Promise((r) => setTimeout(r, 0));
		expect(u.container.textContent).not.toContain('panne de lecture');
		expect(u.queryByTestId('payment-batch-form-error')).toBeNull();
		expect(plage(u.container)).toBe('51–100 sur 120');
	});

	it('(v) errorMsg d’un changement de page en échec, effacé par une création réussie', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		const form = await remplir(u);
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		await suivant(u);
		await vi.waitFor(() => expect(u.container.textContent).toContain('panne de lecture'));
		createPaymentBatchMock.mockResolvedValueOnce(RESULT);
		soumettre(form);
		// L'avis ne remplace plus la liste (M3) : on attend sa levée, non le retour du tableau.
		await vi.waitFor(() => expect(u.container.textContent).not.toContain('panne de lecture'));
		// La création relit la première page : c'est cet appel qui lève l'avis.
		expect(args().at(-1)).toEqual({ limit: 50, offset: 0 });
		expect(lignes(u.container)[0]).toBe('#120');
	});
});

describe('AC7 — les erreurs de lecture gardent leur sens', () => {
	it('(i) la liste rejette au montage : errorMsg', async () => {
		listPaymentBatchesMock.mockRejectedValue(panne);
		const u = render(Page);
		await vi.waitFor(() => expect(u.container.textContent).toContain('panne de lecture'));
	});
	it('(ii) la liste rejette au changement de page : errorMsg, loading levé', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		await suivant(u);
		await vi.waitFor(() => expect(u.container.textContent).toContain('panne de lecture'));
		expect(u.getByTestId('payment-batches-table').getAttribute('aria-busy')).toBe('false');
	});
	it('(ii bis) M3 : l’échec d’un changement de page affiche l’avis avec Réessayer, liste et pagination gardées ; Réessayer relit la page visée', async () => {
		serveur({ items: descendant(120, 1) });
		const u = await monter();
		listPaymentBatchesMock.mockRejectedValueOnce(panne);
		await suivant(u);
		const avis = await u.findByTestId('payment-batches-page-error');
		expect(avis.textContent).toContain('panne de lecture');
		expect(u.queryByTestId('payment-batches-page-retry')).not.toBeNull();
		// La liste de la page 1 et la pagination restent là.
		expect(lignes(u.container)[0]).toBe('#120');
		expect(plage(u.container)).toBe('1–50 sur 120');
		expect(bouton(u.container, 'next')).not.toBeNull();
		// Réessayer relit la page visée (offset 50) ; l'avis disparaît.
		await fireEvent.click(u.getByTestId('payment-batches-page-retry'));
		await vi.waitFor(() => expect(u.queryByTestId('payment-batches-page-error')).toBeNull());
		expect(args().at(-1)).toEqual({ limit: 50, offset: 50 });
		expect(lignes(u.container)[0]).toBe('#70');
		expect(plage(u.container)).toBe('51–100 sur 120');
	});
	it('(iii) les factures rejettent : le message s’affiche', async () => {
		serveur({ items: [] });
		listSupplierInvoicesMock.mockReset();
		listSupplierInvoicesMock.mockRejectedValue({ code: 'INTERNAL', status: 500, message: 'factures KO' });
		const u = render(Page);
		await vi.waitFor(() => expect(u.container.textContent).toContain('factures KO'));
	});
	it('(iii bis) les comptes rejettent : le message s’affiche', async () => {
		serveur({ items: [] });
		listBankAccountsMock.mockReset();
		listBankAccountsMock.mockRejectedValue({ code: 'INTERNAL', status: 500, message: 'comptes KO' });
		const u = render(Page);
		await vi.waitFor(() => expect(u.container.textContent).toContain('comptes KO'));
	});
});
