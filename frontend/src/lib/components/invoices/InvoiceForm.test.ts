// Story 16-1b — sélecteur de compte de produit par ligne dans le formulaire de
// facture (AC14). Premier test de ce composant : il n'en avait aucun.
//
// Pattern projet : mocks i18n + API définis AVANT l'import du composant
// (hoisting Vitest), render via `@testing-library/svelte` (Svelte 5).
//
// ⚠️ Le mock i18n reproduit l'INTERPOLATION du vrai `i18nMsg`. Le mock habituel
// du dépôt, `(_key, fallback) => fallback`, ferait porter les assertions sur le
// littéral `{ $lines }` au lieu des numéros de lignes — le test passerait en
// n'observant rien.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

// Story 70-1b-3 (T0) : `i18nMsg` et `loadI18nMessages` sont ceux du module RÉEL (qu'exigent (b) et
// (b') du bouton « Prix du catalogue »). Dictionnaire vide : le vrai `i18nMsg` rend le repli,
// interpolé comme l'ancien mock le faisait.
// Story 85-9 (#2053) : la locale se change par test (taux dans les quatre langues) ; fr-CH sinon.
// Reprise de main (v0.29.0) dans l'Epic 70 : mock partiel, seule `i18nLocale` est remplacée.
const localeTest = vi.hoisted(() => ({ value: 'fr-CH' }));

vi.mock('$lib/shared/utils/i18n.svelte', async (importOriginal) => {
	const reel = await importOriginal<typeof import('$lib/shared/utils/i18n.svelte')>();
	return { ...reel, i18nLocale: () => localeTest.value };
});

const fetchAccountsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
}));

const getInvoiceSettingsMock = vi.fn();
const getInvoiceMock = vi.fn();
const updateInvoiceMock = vi.fn();
const createInvoiceMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
	getInvoice: (id: number) => getInvoiceMock(id),
	createInvoice: (req: unknown) => createInvoiceMock(req),
	updateInvoice: (id: number, req: unknown) => updateInvoiceMock(id, req),
}));

vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(async () => ({ id: 1, name: 'Client' })),
	// v0190-correction (#1162, AC2) : la frappe dans le champ client lance une recherche.
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 50 })),
}));

// Story tva1-2b (#395, AC-7, validation P6, M-2) : le formulaire charge ses taux par le
// chargeur daté, qui importe le FICHIER du store ; un mock de l'index ne l'intercepterait pas.
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async (_date?: string) => [{ rate: '8.10' }, { rate: '2.60' }]),
}));

vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: vi.fn(async () => []),
}));

// Story 85-4b (AC-3) — le statut TVA et les codes à la date de la facture : société non inscrite,
// aucun code (ce fichier teste l'écran d'avant ; la colonne *Code* a son propre fichier,
// `InvoiceForm.vat-codes.test.ts`).
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: vi.fn(async () => ({ subject: false, reason: 'not_registered', setting: null })),
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: vi.fn(async () => []),
	proposeVatCode: vi.fn(async () => ({ vatCodeId: null, source: null, method: null })),
}));

// Story 16-2b (#144) — le catalogue, consommé par `ProductPicker`.
const listProductsMock = vi.fn();
// 70-1b-3 : `getProduct` reçoit sa règle datée (`beforeEach` du fichier) ; le troisième argument,
// `{ retry: false }` du bouton « Prix du catalogue à cette date », est transmis tel quel.
const getProductMock = vi.fn();
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: (q?: unknown) => listProductsMock(q),
	getProduct: (id: number, d?: string, call?: unknown) => getProductMock(id, d, call),
}));

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

import InvoiceForm from './InvoiceForm.svelte';
import { goto } from '$app/navigation';
import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';
import * as contactsApi from '$lib/features/contacts/contacts.api';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';
import { apiClient } from '$lib/shared/utils/api-client';
import { loadI18nMessages } from '$lib/shared/utils/i18n.svelte';

const MARKER = /Compte invalide/;
const BLOCK_MSG = /Compte de produit invalide sur les lignes suivantes/;

function acc(
	partial: Partial<AccountResponse> & { id: number; number: string; name: string }
): AccountResponse {
	return {
		companyId: 1,
		accountType: 'Revenue',
		active: true,
		role: null,
		postable: true,
		parentId: null,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...partial,
	} as AccountResponse;
}

/** Compte de produit par défaut de la société — cible du repli D9. */
const DEFAULT_REVENUE = acc({ id: 3000, number: '3000', name: 'Ventes' });
const SERVICES = acc({ id: 3200, number: '3200', name: 'Honoraires' });
const ARCHIVED = acc({ id: 3900, number: '3900', name: 'Ventes closes', active: false });
const COLLECTIVE = acc({ id: 3800, number: '3800', name: 'Groupe produits', postable: false });
const EXPENSE = acc({ id: 4000, number: '4000', name: 'Achats', accountType: 'Expense' });

const ALL_ACCOUNTS = [DEFAULT_REVENUE, SERVICES, ARCHIVED, COLLECTIVE, EXPENSE];

function line(position: number, revenueAccountId: number | null) {
	return {
		id: position,
		invoiceId: 7,
		position,
		description: `Ligne ${position}`,
		quantity: '1',
		unitPrice: '100.00',
		vatRate: '8.10',
		lineTotal: '100.00',
		revenueAccountId,
		createdAt: '',
	};
}

function invoiceWith(accountIds: (number | null)[]): InvoiceResponse {
	return {
		id: 7,
		companyId: 1,
		contactId: 1,
		invoiceNumber: null,
		status: 'draft',
		date: '2026-06-15',
		dueDate: null,
		paymentTerms: null,
		projectId: null,
		totalAmount: '100.00',
		version: 1,
		lines: accountIds.map((a, i) => line(i + 1, a)),
	} as unknown as InvoiceResponse;
}

/**
 * Les champs de COMPTE uniquement.
 *
 * `getAllByRole('textbox')` ramasserait aussi description / quantité / prix.
 * `aria-autocomplete="list"` est porté par le seul `AccountAutocomplete`.
 */
function accountInputs(container: HTMLElement): HTMLInputElement[] {
	return Array.from(container.querySelectorAll('input[aria-autocomplete="list"]'));
}

/** `disabled` en propriété DOM — le projet n'installe pas `jest-dom`. */
function isDisabled(el: HTMLElement): boolean {
	return (el as HTMLButtonElement).disabled;
}

/** Laisse passer les `$effect` asynchrones (comptes, réglages, TVA, projets). */
async function settle() {
	await new Promise((r) => setTimeout(r, 50));
}

/**
 * Ouvre le picker, choisit le premier article proposé, et **vérifie qu'une
 * ligne a bien été ajoutée** — en rendant le décompte avant/après.
 *
 * ⚠️ Rendre le décompte n'est pas une commodité : c'est ce qui empêche le
 * test négatif de passer à vide. Si le picker cesse d'émettre sa sélection,
 * aucune ligne n'est ajoutée, la dernière ligne préexistante est vide, et
 * une assertion `value === ''` **passe** sur un pré-remplissage qui n'a pas
 * eu lieu. *(Passe 1 de revue.)*
 */
async function pickFirstProduct(
	container: HTMLElement,
	getByText: (t: string) => HTMLElement,
	name?: string,
) {
	const before = accountInputs(container).length;
	await fireEvent.click(getByText('Depuis catalogue'));
	await settle();
	// Le dialog du picker est rendu en PORTAL, hors du conteneur du
	// composant : le chercher dans `container` ne rendrait jamais rien.
	//
	// ⚠️ Ancré sur `[role="dialog"]` : un `document.querySelector('ul li
	// button')` global ramasserait le premier `<ul>` monté n'importe où —
	// menu, liste de suggestions d'un autre champ — et cliquerait à côté.
	const picker = document.querySelector('[role="dialog"]');
	expect(picker, 'le dialog du picker doit être monté').toBeTruthy();
	// 70-1b-2 : `name` choisit l'entrée dont le nom (`div.font-medium`) est ce nom ; absent,
	// la première entrée, comme avant.
	const entries = Array.from(picker!.querySelectorAll<HTMLElement>('ul li button'));
	const entry =
		name === undefined
			? (entries[0] ?? null)
			: (entries.find((b) => b.querySelector('div.font-medium')?.textContent === name) ?? null);
	expect(entry, 'le picker doit proposer au moins un article').toBeTruthy();
	await fireEvent.click(entry!);
	await settle();

	const after = accountInputs(container).length;
	expect(after, 'le choix dans le catalogue doit AJOUTER une ligne').toBe(before + 1);
	return { before, after };
}

beforeEach(() => {
	vi.clearAllMocks();
	localeTest.value = 'fr-CH';
	fetchAccountsMock.mockResolvedValue(ALL_ACCOUNTS);
	getInvoiceSettingsMock.mockResolvedValue({
		defaultReceivableAccountId: 1100,
		defaultRevenueAccountId: DEFAULT_REVENUE.id,
	});
	listProductsMock.mockResolvedValue({ items: [], total: 0, limit: 20, offset: 0 });
	// 70-1b-3 : la règle datée de `getProduct` (celle de `listProducts`, DP4) ; `vi.clearAllMocks` ne
	// retire pas une implémentation, mais la reposer à chaque test évite toute fuite d'un test à l'autre.
	getProductMock.mockReset();
	getProductMock.mockImplementation(async (id: number, d?: string) => articleRelu(id, d));
});

// ── Aides remontées au niveau du fichier (70-1b-3, T1) : le gel de la 75-2 et le bouton « Prix du
// catalogue à cette date » les emploient ensemble. Les fonctions et constantes ne servent que dans
// des `it`, jamais à la collecte.
const listContactsMock = vi.mocked(contactsApi.listContacts);
const CLIENT = { id: 1, name: 'Client' } as ContactResponse;
const AUTRE = { id: 2, name: 'Autre client' } as ContactResponse;

/** Choix SANS frappe : focus du champ (recherche vide), puis clic sur l'option. */
async function choisir(container: HTMLElement, c: ContactResponse) {
	const champ = container.querySelector('input[role="combobox"]') as HTMLInputElement;
	listContactsMock.mockResolvedValueOnce({ items: [c], total: 1, offset: 0, limit: 50 });
	await fireEvent.focus(champ);
	await settle();
	const option = container.querySelector('[role="option"]') as HTMLElement | null;
	expect(option, 'la liste doit proposer le client').toBeTruthy();
	await fireEvent.mouseDown(option!);
	await settle();
	return champ;
}

const rangs = (c: HTMLElement) =>
	Array.from(c.querySelectorAll<HTMLElement>('[data-testid="invoice-lines-table"] tbody > tr'));

/** Une facture neuve, client « Client » choisi, une ligne libre décrite. */
async function monter() {
	const r = render(InvoiceForm);
	await settle();
	const champ = await choisir(r.container, CLIENT);
	const description = rangs(r.container)[0].querySelector('input[type="text"]') as HTMLInputElement;
	await fireEvent.input(description, { target: { value: 'Prestation A' } });
	const form = r.container.querySelector('form') as HTMLFormElement;
	return { ...r, champ, form };
}

async function soumettre(form: HTMLFormElement) {
	await fireEvent.submit(form);
	await settle();
}

/** Toutes les valeurs saisies du formulaire, dans l'ordre du DOM (client, dates, lignes). */
const valeurs = (form: HTMLFormElement) =>
	Array.from(
		form.querySelectorAll<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>(
			'input, textarea, select',
		),
	).map((e) => e.value);
/** `:disabled` tient compte du `fieldset` ancêtre ; `.disabled` l'ignore (le projet n'a pas `jest-dom`). */
const gele = (el: Element) => el.matches(':disabled');

// ── Le catalogue de la 70-1b-2, remonté : les articles A (501) et B (502), la règle du prix à une
// date (DP4) et les aides qui lisent les lignes.
const JOUR_SERVEUR = '2026-11-06';
const PRIX: Record<number, [string, string][]> = {
	501: [
		['2026-11-01', '1000.0000'],
		['2027-01-01', '1100.0000'],
	],
	502: [
		['2026-11-01', '500.0000'],
		['2027-01-01', '550.0000'],
	],
};
const NOMS: Record<number, string> = { 501: 'Loyer, objet A', 502: 'Loyer, objet B' };

function prixA(id: number, date: string): string {
	const entrees = PRIX[id];
	let rendu = entrees[0][1];
	for (const [depuis, prix] of entrees) if (depuis <= date) rendu = prix;
	return rendu;
}

function article(id: number, priceDate: string | undefined) {
	return {
		id,
		companyId: 1,
		name: NOMS[id],
		description: null,
		unitPrice: prixA(id, priceDate ?? JOUR_SERVEUR),
		vatRate: '8.10',
		defaultRevenueAccountId: null,
		// Reprise de main (v0.29.0) : les champs de la 85-4b (sans code, prix net) et du type d'article.
		vatCodeId: null,
		priceType: 'net',
		productType: 'rent',
		active: true,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...(priceDate === undefined ? {} : { priceDate }),
	};
}

/**
 * L'article tel que le relit `getProduct` : le prix à la date demandée, mais un **nom**, un **compte
 * par défaut** et un **taux** distincts de ceux de la ligne (taux `8.10` contre le `2.60` posé sur la
 * ligne, compte `DEFAULT_REVENUE` contre `SERVICES`) : un code qui réécrirait autre chose que le prix
 * depuis l'article ne passerait pas inaperçu (AC-1 (b), N16 à N16-quater).
 */
function articleRelu(id: number, priceDate: string | undefined) {
	return {
		...article(id, priceDate),
		name: `Nom relu de l'article ${id}`,
		vatRate: '8.10',
		defaultRevenueAccountId: DEFAULT_REVENUE.id,
	};
}

/** Les prix des lignes « Loyer, objet A », dans l'ordre. */
function prixDesLignes(c: HTMLElement): string[] {
	return rangs(c)
		.map((r) => Array.from(r.querySelectorAll<HTMLInputElement>('input[type="text"]')))
		.filter((i) => i[0]?.value === NOMS[501])
		.map((i) => i[2].value);
}

/** Le prix de la ligne de rang `rang` (troisième champ texte), quelle que soit sa description. */
function prixDeLaLigne(c: HTMLElement, rang: number): string {
	return rangs(c)[rang].querySelectorAll<HTMLInputElement>('input[type="text"]')[2].value;
}

async function dater(c: HTMLElement, valeur: string) {
	const champ = c.querySelector('#invoice-date') as HTMLInputElement;
	await fireEvent.input(champ, { target: { value: valeur } });
	await fireEvent.change(champ, { target: { value: valeur } });
	await settle();
}

const dernierAppel = () =>
	listProductsMock.mock.calls[listProductsMock.mock.calls.length - 1][0] as Record<string, unknown>;

// Story 90-1 (#1874, AC 8) — le pied du formulaire nommait le hors taxe « Total HT ». Story 85-4b
// (AC-6, AC-7) : il est remplacé par le pied commun, calculé par le miroir frontal — Net, TVA par
// taux, Brut, Total à payer ; aucun « Total » ambigu ne nomme le hors taxe.
describe('InvoiceForm — le pied commun (85-4b, AC-6 ; remplace « Total HT » de la 90-1)', () => {
	it('Net, TVA 8,1 %, Brut, Total à payer, montants du miroir (mutation : ancien pied laissé)', async () => {
		const { getByTestId, container } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		const tfoot = container.querySelector('tfoot') as HTMLElement;
		expect(tfoot.textContent).not.toContain('Total HT');
		expect(getByTestId('invoices-footer-net').textContent).toContain('100.00');
		expect(getByTestId('invoices-footer-vat-8.10').textContent).toContain('TVA 8,1 %');
		expect(getByTestId('invoices-footer-vat-8.10').textContent).toContain('8.10');
		expect(getByTestId('invoices-footer-gross').textContent).toContain('108.10');
		expect(getByTestId('invoices-footer-total').textContent).toContain('Total à payer');
	});
});

describe('InvoiceForm — chargement des comptes (Story 16-1b, AC5 / D11)', () => {
	it('charge la liste AVEC les comptes archivés — le piège n°1 de la story', async () => {
		render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();

		// `fetchAccounts()` sans argument compile et marche… jusqu'au jour où un
		// compte est archivé : son libellé ne se résout plus et le champ paraît
		// vide. C'est ce test qui tombe si quelqu'un « simplifie » l'appel.
		expect(fetchAccountsMock).toHaveBeenCalledWith(true);
	});

	it('AC5-bis : un compte archivé référencé garde son libellé, hors du dropdown', async () => {
		const { container, queryByText } = render(InvoiceForm, {
			invoice: invoiceWith([ARCHIVED.id]),
		});
		await settle();

		expect(accountInputs(container).map((b) => b.value)).toContain('3900 — Ventes closes');

		// Résolu sur la liste complète, mais jamais re-sélectionnable — il faut
		// OUVRIR le dropdown pour l'éprouver. Sans ce `focus`, l'assertion serait
		// vraie même si le compte archivé y était proposé à tort : les items ne
		// sont simplement pas rendus tant que la liste est fermée.
		// (Assertion morte relevée en passe 1 de revue, Blind Hunter.)
		// Vider la requête pour que le dropdown propose la liste complète : le
		// filtre porte sur le texte du champ, qui vaut ici « 3900 — Ventes closes »
		// et ne matcherait aucun compte proposable.
		const field = accountInputs(container)[0];
		await fireEvent.focus(field);
		await fireEvent.input(field, { target: { value: '' } });

		expect(queryByText('Honoraires')).not.toBeNull(); // proposable
		expect(queryByText('Ventes closes')).toBeNull(); // archivé -> jamais proposé
	});

	// Story 89-8 (#1938, D1-bis) : règle de la 16-1b (AC7/D10) REMPLACÉE par la décision de Guy
	// du 2026-12-06 — tant que la liste des comptes n'est pas chargée, la facture ne s'enregistre pas.
	it('89-8 AC5 : comptes en suspens puis en échec : bouton désactivé, envoi refusé sans message, Réessayer débloque', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		// 1. Attente : la liste ne répond pas encore.
		let echouer: (e: Error) => void = () => {};
		fetchAccountsMock.mockReturnValueOnce(new Promise<AccountResponse[]>((_, rej) => (echouer = rej)));
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(queryByTestId('invoice-form-error')).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
		// 2. La liste échoue : le refus demeure, toujours sans message d'erreur de formulaire.
		echouer(new Error('réseau'));
		await settle();
		expect(queryByTestId('account-load-failed')).not.toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(queryByTestId('invoice-form-error')).toBeNull();
		// 3. Réessayer : la liste arrive, le bouton se débloque.
		await fireEvent.click(getByTestId('account-retry'));
		await settle();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
	});

	it('89-8 AC5 : comptes en suspens puis chargés : bouton désactivé, envoi refusé sans message, débloqué à l’arrivée', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		let resoudre: (v: AccountResponse[]) => void = () => {};
		fetchAccountsMock.mockReturnValueOnce(new Promise<AccountResponse[]>((r) => (resoudre = r)));
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(queryByTestId('invoice-form-error')).toBeNull();
		resoudre(ALL_ACCOUNTS);
		await settle();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
	});

	it('89-8 AC4b/AC5 : échec de chargement : champ en lecture seule, bouton désactivé, Réessayer rouvre le champ et débloque', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		fetchAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
			invoice: invoiceWith([DEFAULT_REVENUE.id]),
		});
		await settle();

		const champ = accountInputs(container)[0];
		expect(champ.readOnly).toBe(true);
		expect(champ.value).toBe('');
		expect(queryByTestId('account-load-failed')).not.toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(queryByTestId('invoice-form-error')).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
		// Une frappe forcée (jsdom passe outre `readonly`) ne pose aucun identifiant : le
		// compte de la ligne partira inchangé (vérifié sur la charge utile plus bas).
		await fireEvent.input(champ, { target: { value: '3200' } });

		// Réessayer : un second échec laisse le champ en lecture seule.
		fetchAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		await fireEvent.click(getByTestId('account-retry'));
		await settle();
		expect(accountInputs(container)[0].readOnly).toBe(true);
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(true);

		// Réessayer réussit : champ utilisable, libellé du compte gardé, envoi permis.
		await fireEvent.click(getByTestId('account-retry'));
		await settle();
		expect(fetchAccountsMock).toHaveBeenCalledWith(true);
		const apres = accountInputs(container)[0];
		expect(apres.readOnly).toBe(false);
		expect(apres.value).toBe('3000 — Ventes');
		expect(queryByTestId('account-load-failed')).toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
		await fireEvent.submit(container.querySelector('form')!);
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalled();
		const charge = updateInvoiceMock.mock.calls[0][1] as { lines: { revenueAccountId: number | null }[] };
		expect(charge.lines[0].revenueAccountId).toBe(DEFAULT_REVENUE.id);
	});
});

describe('InvoiceForm — repli sur le défaut société (Story 16-1b, AC6 / D9)', () => {
	it('une ligne sans compte nomme le compte par défaut en placeholder', async () => {
		const { container } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();

		const hinted = accountInputs(container).filter(
			(b) => b.placeholder === '3000 — Ventes (défaut société)'
		);
		expect(hinted).toHaveLength(1);
	});

	it("le placeholder n'est PAS persisté : la ligne reste à null", async () => {
		const { container } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();

		const hinted = accountInputs(container).find(
			(b) => b.placeholder === '3000 — Ventes (défaut société)'
		);
		// Placeholder ≠ valeur : le champ est vide, la ligne restera `NULL`.
		expect(hinted?.value).toBe('');
	});
});

describe('InvoiceForm — blocage global (Story 16-1b, AC8)', () => {
	it('2 lignes invalides sur 4 : le message les nomme TOUTES LES DEUX', async () => {
		const { getByTestId, getAllByText } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id, ARCHIVED.id, SERVICES.id, EXPENSE.id]),
		});
		await settle();

		// Seules les lignes fautives portent un marqueur (2 sur 4).
		expect(getAllByText(MARKER)).toHaveLength(2);

		const btn = getByTestId('create-invoice-button');
		expect(isDisabled(btn)).toBe(true);
		expect(btn.getAttribute('title')).toMatch(BLOCK_MSG);
		expect(btn.getAttribute('title')).toContain('2, 4');

		// AC8 exige que le message soit ATTEIGNABLE. Un bouton `disabled` porte
		// `pointer-events-none` : son `title` ne s'affiche jamais et l'élément
		// n'est pas focusable. Le message doit donc être rendu. (Passe 2 de revue.)
		const rendered = getByTestId('invoice-lines-invalid-error');
		expect(rendered.textContent).toMatch(BLOCK_MSG);
		expect(rendered.textContent).toContain('2, 4');
		expect(rendered.getAttribute('role')).toBe('alert');
	});

	it("corriger UNE ligne laisse bloqué, avec un message ne nommant plus que l'autre", async () => {
		const { getByTestId, getAllByLabelText, getAllByText } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id, ARCHIVED.id, SERVICES.id, EXPENSE.id]),
		});
		await settle();

		// Les 4 lignes portent un compte, donc 4 boutons d'effacement : l'index
		// correspond à l'index de ligne. On remet la ligne 2 au défaut société.
		await fireEvent.click(getAllByLabelText(/Effacer le compte/)[1]);
		await settle();

		expect(getAllByText(MARKER)).toHaveLength(1);
		const btn = getByTestId('create-invoice-button');
		expect(isDisabled(btn)).toBe(true);
		expect(btn.getAttribute('title')).toMatch(/\b4\b/);
		expect(btn.getAttribute('title')).not.toContain('2, 4');
	});

	it('aucune ligne invalide : le bouton est actif', async () => {
		const { getByTestId, queryByText } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id, null]),
		});
		await settle();

		expect(queryByText(MARKER)).toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
	});
});

describe('InvoiceForm — exemption du défaut société (Story 16-1b, D11 / miroir 16-1a D3-bis)', () => {
	it('un défaut société non-postable, désigné explicitement, ne bloque PAS', async () => {
		// Le backend accepte ce cas (16-1a D3-bis). Si le frontend le refusait,
		// l'utilisateur serait ENFERMÉ : incapable d'enregistrer son brouillon.
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: 1100,
			defaultRevenueAccountId: COLLECTIVE.id,
		});
		const { getByTestId, queryByText } = render(InvoiceForm, {
			invoice: invoiceWith([COLLECTIVE.id]),
		});
		await settle();

		expect(queryByText(MARKER)).toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
	});

	it("…et le BANDEAU global ne s'affiche pas non plus pour ce défaut non-postable", async () => {
		// Le backend accepte ce compte (16-1a D3-bis). Annoncer « ne pourront pas
		// être validées » serait FAUX — et contredirait la ligne qui désigne le
		// même compte sans marqueur. C'est l'incohérence que la passe 1 a créée en
		// oubliant l'exemption sur le bandeau. (Passe 2 de revue.)
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: 1100,
			defaultRevenueAccountId: COLLECTIVE.id,
		});
		const { queryByTestId } = render(InvoiceForm, { invoice: invoiceWith([COLLECTIVE.id]) });
		await settle();
		expect(queryByTestId('invoice-default-account-warning')).toBeNull();
	});

	it("l'exemption ne couvre QUE `postable` : un défaut archivé reste bloquant", async () => {
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: 1100,
			defaultRevenueAccountId: ARCHIVED.id,
		});
		const { getByTestId, queryByText } = render(InvoiceForm, {
			invoice: invoiceWith([ARCHIVED.id]),
		});
		await settle();

		expect(queryByText(MARKER)).not.toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(true);
	});
});

describe('InvoiceForm — le CRITICAL de la passe 2 : vider puis enregistrer', () => {
	it("vider un compte puis enregistrer IMMÉDIATEMENT persiste `null`, pas l'ancien compte", async () => {
		// L'ancienne conception différait la réconciliation de 150 ms. Séquence
		// réelle : `blur` (timer armé) -> `click` -> `onSubmit` lit les lignes DANS
		// LA MÊME TÂCHE, où le compte valait encore l'ancien. Le `PUT` partait avec
		// l'ancienne valeur pendant que l'écran affichait « suit le défaut
		// société », et la redirection démontait le composant avant l'échéance du
		// timer. Écriture comptable fausse, en silence.
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id]),
		});
		await settle();

		const field = accountInputs(container)[0];
		expect(field.value).toBe('3200 — Honoraires');

		// Pas de `settle()` entre le blur et le clic : c'est tout l'enjeu.
		await fireEvent.input(field, { target: { value: '' } });
		await fireEvent.blur(field);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();

		expect(updateInvoiceMock).toHaveBeenCalled();
		const payload = updateInvoiceMock.mock.calls[0][1] as {
			lines: { revenueAccountId: number | null }[];
		};
		expect(payload.lines[0].revenueAccountId).toBeNull();
	});
});

describe('InvoiceForm — réglages indisponibles (Story 16-1b, passe 1 de revue)', () => {
	it("un échec de chargement des réglages ne bloque PAS l'enregistrement", async () => {
		// Régression introduite par la passe d'implémentation : sans réglages,
		// l'exemption `postable` du défaut société est absente, la ligne était
		// marquée invalide, le bouton désactivé — et `onSubmit`, seul chemin qui
		// rafraîchit les réglages, ne pouvait plus s'exécuter. Utilisateur ENFERMÉ.
		getInvoiceSettingsMock.mockRejectedValue(new Error('réseau'));
		const { getByTestId } = render(InvoiceForm, {
			invoice: invoiceWith([COLLECTIVE.id]),
		});
		await settle();

		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
		// Et l'échec est VISIBLE : il était affecté mais rendu nulle part.
		expect(getByTestId('invoice-settings-error')).toBeTruthy();
	});

	it('marqueur et blocage se taisent ENSEMBLE quand les réglages manquent', async () => {
		// La passe 1 n'avait désarmé que le blocage : le champ criait « Compte
		// invalide » pendant que le bouton restait actif — l'incohérence que
		// `account-validity.ts` déclare pire que l'absence de fonctionnalité.
		getInvoiceSettingsMock.mockRejectedValue(new Error('réseau'));
		const { queryByText, getByTestId } = render(InvoiceForm, {
			invoice: invoiceWith([COLLECTIVE.id]),
		});
		await settle();

		expect(queryByText(MARKER)).toBeNull();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
	});

	it("après un échec de réglages, un clic sur Enregistrer ABOUTIT", async () => {
		// La garde de la passe 1 débloquait le bouton mais l'enfermement survivait
		// dans `onSubmit` : `freshSettings.X !== invoiceSettings?.X` avec
		// `invoiceSettings` à `null` compare à `undefined`, donc TOUJOURS vrai —
		// tout submit retournait « Rechargez la page ». Le test de la passe 1
		// s'arrêtait au bouton cliquable, sans jamais vérifier qu'un clic aboutit.
		getInvoiceSettingsMock.mockRejectedValue(new Error('réseau'));
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { getByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();

		// Le rafraîchissement des réglages dans `onSubmit` réussit cette fois.
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: 1100,
			defaultRevenueAccountId: DEFAULT_REVENUE.id,
		});
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();

		expect(updateInvoiceMock).toHaveBeenCalled();
	});
});

describe('InvoiceForm — défaut société inutilisable (Story 16-1b, passe 1 de revue)', () => {
	it('un défaut société archivé est SIGNALÉ, sans bloquer', async () => {
		// Les lignes à `null` le suivent sans le nommer : elles échappaient au
		// contrôle par ligne, et l'utilisateur ne découvrait le problème qu'à la
		// validation, rejetée par le backend. On signale ; on ne bloque pas, car
		// le backend accepte l'enregistrement du brouillon.
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: 1100,
			defaultRevenueAccountId: ARCHIVED.id,
		});
		const { getByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();

		expect(getByTestId('invoice-default-account-warning')).toBeTruthy();
		expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
	});

	it('un défaut société sain ne déclenche aucun avertissement', async () => {
		const { queryByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		expect(queryByTestId('invoice-default-account-warning')).toBeNull();
	});
});

describe('InvoiceForm — cycle de vie des lignes (Story 16-1b, AC9 / AC9-bis)', () => {
	it("ajouter une ligne libre n'altère pas le compte des lignes existantes", async () => {
		const { getByText, container } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id]),
		});
		await settle();

		await fireEvent.click(getByText('Ligne libre'));
		await settle();

		const values = accountInputs(container).map((b) => b.value);
		// Le compte de la ligne d'origine survit, la nouvelle ligne naît à `null`.
		expect(values).toContain('3200 — Honoraires');
		expect(values.filter((v) => v === '3200 — Honoraires')).toHaveLength(1);
	});

	it("supprimer une ligne n'altère pas le compte des lignes restantes (AC9)", async () => {
		const { getAllByLabelText, container } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id, null, ARCHIVED.id]),
		});
		await settle();

		// Supprimer la ligne du MILIEU : c'est le cas où un keying par index
		// ferait glisser les comptes d'un cran.
		await fireEvent.click(getAllByLabelText('Supprimer la ligne 2')[0]);
		await settle();

		const values = accountInputs(container).map((b) => b.value);
		expect(values).toEqual(['3200 — Honoraires', '3900 — Ventes closes']);
	});

	it('AC9-bis : après « Recharger », les comptes viennent du SERVEUR', async () => {
		// LE site le plus dangereux des 4 : un oubli dans `reloadFromServer` n'est
		// visible qu'APRÈS un conflit de version. Chemin complet exercé ici —
		// conflit optimiste → modale → « Recharger » → remappage des lignes. Sans
		// la recopie de `revenueAccountId`, les ventilations retombent à `NULL` en
		// silence et le ré-enregistrement les efface en base ; `stripUiKey` étant
		// un spread, rien ne le signale.
		updateInvoiceMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'conflit',
		});
		getInvoiceMock.mockResolvedValue(invoiceWith([ARCHIVED.id, SERVICES.id]));

		const { getByTestId, getByText, container, getAllByText } = render(InvoiceForm, {
			invoice: invoiceWith([null, null]),
		});
		await settle();

		// Départ : aucun champ de compte n'est renseigné.
		expect(accountInputs(container).map((b) => b.value)).toEqual(['', '']);

		// Le PUT part et échoue en 409 → la modale de conflit s'ouvre.
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalled();

		await fireEvent.click(getByText('Recharger'));
		await settle();

		const values = accountInputs(container).map((b) => b.value);
		expect(values).toContain('3900 — Ventes closes');
		expect(values).toContain('3200 — Honoraires');
		// Et le compte archivé rechargé est bien signalé.
		expect(getAllByText(MARKER)).toHaveLength(1);
	});
});

describe('InvoiceForm — pré-remplissage depuis le catalogue (Story 16-2b, AC-B3)', () => {
	/** Article du catalogue, avec ou sans compte de produit. */
	function product(id: number, name: string, account: number | null) {
		return {
			id,
			companyId: 1,
			name,
			description: null,
			unitPrice: '250.00',
			vatRate: '8.10',
			defaultRevenueAccountId: account,
			active: true,
			version: 1,
			createdAt: '2026-01-01T00:00:00',
			updatedAt: '2026-01-01T00:00:00',
		};
	}

	it("la ligne créée porte le compte de l'article", async () => {
		listProductsMock.mockResolvedValue({
			items: [product(1, 'Prestation conseil', SERVICES.id)],
			total: 1,
			limit: 20,
			offset: 0,
		});
		const { container, getByText } = render(InvoiceForm, { invoice: invoiceWith([]) });
		await settle();

		await pickFirstProduct(container, getByText);

		const inputs = accountInputs(container);
		// C'est la valeur du compte de l'ARTICLE qui doit apparaître, pas un
		// champ vide retombé en silence sur le défaut société.
		expect(inputs[inputs.length - 1].value).toContain(SERVICES.number);
	});

	it("un article SANS compte laisse la ligne au défaut société, sans rien inventer", async () => {
		listProductsMock.mockResolvedValue({
			items: [product(2, 'Article neutre', null)],
			total: 1,
			limit: 20,
			offset: 0,
		});
		const { container, getByText } = render(InvoiceForm, { invoice: invoiceWith([]) });
		await settle();

		await pickFirstProduct(container, getByText);

		const inputs = accountInputs(container);
		const last = inputs[inputs.length - 1];
		// `null` = suivre le défaut société : le champ reste vide de valeur, et
		// c'est le placeholder qui nomme le compte par défaut (D9 de 16-1b).
		expect(last.value).toBe('');
	});
});

// Story v0171 (#878, AC-11) — les champs quantité et prix unitaire d'une ligne de facture
// cliente portent la forme lisible de la valeur du serveur (`DECIMAL(19,4)`) : quantité
// `readableAmount(q, 0)` (`1.0000` ⇒ `1`), prix `readableAmount(p, 2)` (`100.0000` ⇒
// `100.00`), sans perte de précision (`33.3333` gardé). Trois sites : `initLines`
// (ouverture d'un brouillon), `reloadInvoice` (« Recharger » après un conflit de
// version), `onProductSelect` (ajout depuis un article). Mutations M6 / M6-ter : retirer
// le helper d'un site rougit le seul test de ce site.
describe('InvoiceForm — quantité et prix lisibles (v0171, #878)', () => {
	function ligneServeur(position: number, quantity: string, unitPrice: string) {
		return { ...line(position, null), quantity, unitPrice };
	}

	function brouillon(lignes: ReturnType<typeof ligneServeur>[]): InvoiceResponse {
		return { ...invoiceWith([]), lines: lignes } as unknown as InvoiceResponse;
	}

	/** Les champs quantité et prix, dans l'ordre des lignes : `[[q, p], …]`. */
	function champs(container: HTMLElement): [string, string][] {
		const inputs = Array.from(
			container.querySelectorAll<HTMLInputElement>(
				'[data-testid="invoice-lines-table"] input[inputmode="decimal"]',
			),
		).map((i) => i.value);
		const paires: [string, string][] = [];
		for (let k = 0; k < inputs.length; k += 2) paires.push([inputs[k], inputs[k + 1]]);
		return paires;
	}

	function payloadLines(): { quantity: string; unitPrice: string }[] {
		return (updateInvoiceMock.mock.calls.at(-1)![1] as { lines: { quantity: string; unitPrice: string }[] })
			.lines;
	}

	it('ouverture d’un brouillon : `1.0000` ⇒ `1`, `100.0000` ⇒ `100.00`, `100.2000` ⇒ `100.20`, `33.3333` gardé (mutation M6 / M6-ter : `initLines`)', async () => {
		const { container } = render(InvoiceForm, {
			invoice: brouillon([
				ligneServeur(1, '1.0000', '100.0000'),
				ligneServeur(2, '2.5000', '100.2000'),
				ligneServeur(3, '33.3333', '33.3333'),
				ligneServeur(4, '0.0125', '0.0100'),
			]),
		});
		await settle();
		expect(champs(container)).toEqual([
			['1', '100.00'],
			['2.5', '100.20'],
			['33.3333', '33.3333'],
			['0.0125', '0.01'],
		]);
	});

	it('après « Recharger » sur conflit de version : `1` et `100.00` (mutation M6 / M6-ter : `reloadInvoice`)', async () => {
		updateInvoiceMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'conflit',
		});
		getInvoiceMock.mockResolvedValue(
			brouillon([ligneServeur(1, '1.0000', '100.0000'), ligneServeur(2, '33.3333', '33.3333')]),
		);
		// Départ déjà lisible : seul `reloadInvoice` peut produire la forme brute.
		const { container, getByTestId, getByText } = render(InvoiceForm, {
			invoice: brouillon([ligneServeur(1, '1', '100.00')]),
		});
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		await fireEvent.click(getByText('Recharger'));
		await settle();
		expect(champs(container)).toEqual([
			['1', '100.00'],
			['33.3333', '33.3333'],
		]);
	});

	it('ajout d’une ligne depuis un article de prix `100.0000` ⇒ prix `100.00` (mutation M6-ter : `onProductSelect`)', async () => {
		listProductsMock.mockResolvedValue({
			items: [
				{
					id: 1,
					companyId: 1,
					name: 'Article à quatre décimales',
					description: null,
					unitPrice: '100.0000',
					vatRate: '8.10',
					defaultRevenueAccountId: null,
					active: true,
					version: 1,
					createdAt: '2026-01-01T00:00:00',
					updatedAt: '2026-01-01T00:00:00',
				},
			],
			total: 1,
			limit: 20,
			offset: 0,
		});
		const { container, getByText } = render(InvoiceForm, { invoice: invoiceWith([]) });
		await settle();
		await fireEvent.click(getByText('Depuis catalogue'));
		await settle();
		const picker = document.querySelector('[role="dialog"]');
		const entry = picker?.querySelector('ul li button') as HTMLElement | null;
		expect(entry, 'le picker doit proposer l’article').toBeTruthy();
		await fireEvent.click(entry!);
		await settle();
		expect(champs(container).at(-1)).toEqual(['1', '100.00']);
	});

	it('aller-retour : enregistrer sans toucher envoie `"1"` et `"100.00"`, le total ne change pas', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, {
			invoice: brouillon([ligneServeur(1, '1.0000', '100.0000')]),
		});
		await settle();
		const total = () => container.querySelector('tfoot')?.textContent ?? '';
		const avant = total();
		expect(avant).toContain('100.00');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(payloadLines()[0]).toMatchObject({ quantity: '1', unitPrice: '100.00' });
		expect(total()).toBe(avant);
	});

	it('aller-retour : `33.3333` part tel quel, aucune précision perdue', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { getByTestId } = render(InvoiceForm, {
			invoice: brouillon([ligneServeur(1, '33.3333', '33.3333')]),
		});
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(payloadLines()[0]).toMatchObject({ quantity: '33.3333', unitPrice: '33.3333' });
	});

	it('aller-retour : saisir `2.5` dans la quantité l’envoie `"2.5"`', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, {
			invoice: brouillon([ligneServeur(1, '1.0000', '10.0000')]),
		});
		await settle();
		const qte = container.querySelectorAll<HTMLInputElement>(
			'[data-testid="invoice-lines-table"] input[inputmode="decimal"]',
		)[0];
		await fireEvent.input(qte, { target: { value: '2.5' } });
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(payloadLines()[0]).toMatchObject({ quantity: '2.5' });
	});
});

// v0172-correctifs (#882, C-v0172b-9, C-v0172b-27) — une ligne dont le taux de TVA a été
// désactivé : le `<select>` le propose, libellé « (désactivé) », le refus dit de choisir
// un taux actif, et le repli `8.10` ne touche plus que les lignes neuves.
describe('InvoiceForm — taux de TVA désactivé (v0172, #882)', () => {
	const ACTIFS = [{ rate: '8.10' }, { rate: '2.60' }, { rate: '0.00' }];

	function brouillonAuTaux(rate: string): InvoiceResponse {
		return { ...invoiceWith([null]), lines: [{ ...line(1, null), vatRate: rate }] } as unknown as InvoiceResponse;
	}
	function selects(container: HTMLElement): HTMLSelectElement[] {
		return Array.from(container.querySelectorAll('[data-testid="invoice-line-vat-rate"]'));
	}
	function optionLabels(s: HTMLSelectElement): string[] {
		return Array.from(s.options).map((o) => o.textContent?.trim() ?? '');
	}
	// tva1-2b (#395, AC-2) : un taux désactivé n'est valide à aucune date ; la règle est celle
	// du taux hors de la date de la facture (`2026-06-15`, `invoiceWith`).
	const DISABLED_MSG =
		'Ligne 1 : le taux de TVA 7,7 % n’est pas en vigueur au 15.06.2026. Choisissez un taux valide à cette date.';

	beforeEach(async () => {
		const { getVatRates } = await import('$lib/features/vat-rates/vat-rates.store.svelte');
		vi.mocked(getVatRates).mockImplementation(async () => ACTIFS as never);
	});
	afterEach(async () => {
		const { getVatRates } = await import('$lib/features/vat-rates/vat-rates.store.svelte');
		vi.mocked(getVatRates).mockImplementation(async () => [{ rate: '8.10' }, { rate: '2.60' }] as never);
	});

	it('AC-B7 — un brouillon à 7.70 s’ouvre sur `7,7 % (non valide au …)` ; Enregistrer refuse en le disant (rouge avant correctif)', async () => {
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonAuTaux('7.70') });
		await settle();
		const [s] = selects(container);
		expect(s.value).toBe('7.70');
		expect(optionLabels(s)).toContain('7,7 % (non valide au 15.06.2026)');
		// Revue P1 (M-1) : la marque, tronquée dans le `<select>` fermé, se lit sous le champ.
		const hint = getByTestId('invoice-line-vat-hint');
		expect(hint.textContent?.trim()).toBe('7,7 % (non valide au 15.06.2026)');
		expect(s.getAttribute('aria-describedby')).toBe(hint.id);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(container.textContent).toContain(DISABLED_MSG);
		expect(container.textContent).not.toContain('taux TVA invalide');
	});

	it('AC-B7 — choisir 8.10 retire le libellé et le refus ; l’envoi porte `vatRate: "8.10"`', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonAuTaux('7.70') });
		await settle();
		const [s] = selects(container);
		await fireEvent.change(s, { target: { value: '8.10' } });
		await settle();
		expect(optionLabels(selects(container)[0]).some((l) => l.includes('(non valide au'))).toBe(false);
		expect(container.querySelector('[data-testid="invoice-line-vat-hint"]')).toBeNull();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(container.textContent).not.toContain(DISABLED_MSG);
		const sent = updateInvoiceMock.mock.calls.at(-1)![1] as { lines: Record<string, unknown>[] };
		expect(sent.lines[0].vatRate).toBe('8.10');
		expect(Object.keys(sent.lines[0]).filter((k) => k.startsWith('_')), 'aucune marque d’interface envoyée').toEqual([]);
	});

	it('AC-B7 — après « Recharger » (conflit de version), la ligne à 7.70 garde son taux, désactivé', async () => {
		updateInvoiceMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' });
		getInvoiceMock.mockResolvedValue(brouillonAuTaux('7.70'));
		const { container, getByTestId, getByText } = render(InvoiceForm, {
			invoice: brouillonAuTaux('8.10'),
		});
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		await fireEvent.click(getByText('Recharger'));
		await settle();
		const [s] = selects(container);
		expect(s.value).toBe('7.70');
		expect(optionLabels(s)).toContain('7,7 % (non valide au 15.06.2026)');
	});

	it('AC-B7 — une ligne ajoutée depuis un article à 7.70 propose `7,7 % (non valide au …)` (MB4)', async () => {
		listProductsMock.mockResolvedValue({
			items: [
				{
					id: 1,
					companyId: 1,
					name: 'Article à l’ancien taux',
					description: null,
					unitPrice: '10.00',
					vatRate: '7.70',
					defaultRevenueAccountId: null,
					active: true,
					version: 1,
					createdAt: '2026-01-01T00:00:00',
					updatedAt: '2026-01-01T00:00:00',
				},
			],
			total: 1,
			limit: 20,
			offset: 0,
		});
		const { container, getByText } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		await fireEvent.click(getByText('Depuis catalogue'));
		await settle();
		const entry = document.querySelector('[role="dialog"] ul li button') as HTMLElement | null;
		expect(entry, 'le picker doit proposer l’article').toBeTruthy();
		await fireEvent.click(entry!);
		await settle();
		const s = selects(container).at(-1)!;
		expect(s.value).toBe('7.70');
		expect(optionLabels(s)).toContain('7,7 % (non valide au 15.06.2026)');
	});

	// Story 85-9 (#2053) : les options du taux de la ligne s'écrivent avec une espace avant
	// « % » dans les quatre langues (le `{v}%` d'origine collait le signe). Rouge si le signe est
	// recollé dans le formateur unique (`libelleTaux`).
	it.each([
		['fr-CH', ['8,1 %', '2,6 %', '0 %']],
		['de-CH', ['8.1 %', '2.6 %', '0 %']],
		['it-CH', ['8.1 %', '2.6 %', '0 %']],
		['en-CH', ['8.1 %', '2.6 %', '0 %']],
	])('85-9 — options du taux en %s : une espace avant « % »', async (locale, attendu) => {
		localeTest.value = locale;
		const { container } = render(InvoiceForm, { invoice: brouillonAuTaux('2.60') });
		await settle();
		const [s] = selects(container);
		expect(optionLabels(s)).toEqual(attendu);
	});

	it('AC-B8 — une ligne à taux actif : aucune option « (désactivé) »', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonAuTaux('2.60') });
		await settle();
		const [s] = selects(container);
		expect(s.value).toBe('2.60');
		expect(optionLabels(s)).toEqual(['8,1 %', '2,6 %', '0 %']);
	});

	it('AC-B8 — cas 8.10 : un brouillon à 8.10, taux désactivé, n’est PAS réécrit en 2.60 (MB9 ; rouge avant correctif)', async () => {
		const { getVatRates } = await import('$lib/features/vat-rates/vat-rates.store.svelte');
		vi.mocked(getVatRates).mockImplementation(async () => [{ rate: '2.60' }, { rate: '0.00' }] as never);
		const { container } = render(InvoiceForm, { invoice: brouillonAuTaux('8.10') });
		await settle();
		const [s] = selects(container);
		expect(s.value).toBe('8.10');
		expect(optionLabels(s)).toContain('8,1 % (non valide au 15.06.2026)');
	});

	it('AC-B8 — cas 8.10 : une ligne NEUVE créée avant la résolution des taux est repointée sur 2.60', async () => {
		const { getVatRates } = await import('$lib/features/vat-rates/vat-rates.store.svelte');
		let resolve: (v: unknown) => void = () => {};
		vi.mocked(getVatRates).mockImplementation(
			() => new Promise((r) => (resolve = r as (v: unknown) => void)) as never,
		);
		const { container } = render(InvoiceForm, {});
		await settle();
		resolve([{ rate: '2.60' }, { rate: '0.00' }]);
		await settle();
		const [s] = selects(container);
		expect(s.value).toBe('2.60');
		expect(optionLabels(s).some((l) => l.includes('(non valide au'))).toBe(false);
	});
});

// Story tva1-2b (#395, AC-2) — la liste des taux est celle de la DATE de la facture : chargée
// à la date, rechargée quand la date change et devient valide ; un taux de ligne hors de la
// liste est gardé et marqué « (non valide au …) », à la date de la liste affichée ; le refus
// client ne s'applique que si la date du champ est celle de la liste affichée.
describe('InvoiceForm — taux à la date de la facture (tva1-2b, #395)', () => {
	const LISTE_2026 = [{ rate: '8.10' }, { rate: '2.60' }, { rate: '0.00' }];
	const LISTE_2023 = [{ rate: '7.70' }, { rate: '2.50' }, { rate: '0.00' }];

	function brouillonDate(date: string, rate: string): InvoiceResponse {
		return {
			...invoiceWith([null]),
			date,
			lines: [{ ...line(1, null), vatRate: rate }],
		} as unknown as InvoiceResponse;
	}
	const select = (container: HTMLElement) =>
		container.querySelector('[data-testid="invoice-line-vat-rate"]') as HTMLSelectElement;
	const labels = (s: HTMLSelectElement) => Array.from(s.options).map((o) => o.textContent?.trim() ?? '');
	const champDate = (container: HTMLElement) => container.querySelector('#invoice-date') as HTMLInputElement;
	async function store() {
		return vi.mocked((await import('$lib/features/vat-rates/vat-rates.store.svelte')).getVatRates);
	}
	const MSG_2023 = (rate: string) =>
		`Ligne 1 : le taux de TVA ${rate} % n’est pas en vigueur au 15.06.2023. Choisissez un taux valide à cette date.`;

	beforeEach(async () => {
		(await store()).mockImplementation(async (d?: string) =>
			(d && d < '2024-01-01' ? LISTE_2023 : LISTE_2026) as never,
		);
	});
	afterEach(async () => {
		(await store()).mockImplementation(async () => [{ rate: '8.10' }, { rate: '2.60' }] as never);
	});

	it('charge la liste à la date de la facture', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonDate('2023-06-15', '7.70') });
		await settle();
		expect(await store()).toHaveBeenCalledWith('2023-06-15');
		expect(labels(select(container))).toEqual(['7,7 %', '2,5 %', '0 %']);
		expect(select(container).value).toBe('7.70');
	});

	it('date passée en 2026 : la liste est rechargée, la ligne garde 7.70, marquée et refusée', async () => {
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonDate('2023-06-15', '7.70') });
		await settle();
		await fireEvent.input(champDate(container), { target: { value: '2026-06-15' } });
		await settle();
		expect(await store()).toHaveBeenCalledWith('2026-06-15');
		const s = select(container);
		expect(s.value).toBe('7.70');
		expect(labels(s)).toContain('7,7 % (non valide au 15.06.2026)');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(getByTestId('invoice-form-error').textContent).toBe(
			'Ligne 1 : le taux de TVA 7,7 % n’est pas en vigueur au 15.06.2026. Choisissez un taux valide à cette date.',
		);
	});

	it('pendant la frappe d’une date incomplète : aucun chargement, la liste reste à sa date', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonDate('2023-06-15', '7.70') });
		await settle();
		(await store()).mockClear();
		await fireEvent.input(champDate(container), { target: { value: '0202-06-15' } });
		await settle();
		expect(await store()).not.toHaveBeenCalled();
		expect(labels(select(container))).toEqual(['7,7 %', '2,5 %', '0 %']);
	});

	it('champ de date non valide : aucun refus client pour le taux (le serveur tranche)', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonDate('2026-06-15', '7.70') });
		await settle();
		expect(labels(select(container))).toContain('7,7 % (non valide au 15.06.2026)');
		await fireEvent.input(champDate(container), { target: { value: '0202-06-15' } });
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
	});

	it('pendant un rechargement : la liste précédente reste, marquée à sa date, sans refus client', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonDate('2026-06-15', '7.70') });
		await settle();
		(await store()).mockImplementation(() => new Promise(() => {}) as never);
		await fireEvent.input(champDate(container), { target: { value: '2023-06-15' } });
		await settle();
		const s = select(container);
		expect(s.disabled).toBe(false);
		expect(labels(s)).toContain('7,7 % (non valide au 15.06.2026)');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
	});

	it('réponse périmée ignorée : la plus ancienne revient après la plus récente', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonDate('2026-06-15', '8.10') });
		await settle();
		let resoudreAncienne: (v: unknown) => void = () => {};
		(await store())
			.mockImplementationOnce(() => new Promise((r) => (resoudreAncienne = r)) as never)
			.mockImplementationOnce(async () => LISTE_2026 as never);
		await fireEvent.input(champDate(container), { target: { value: '2023-06-15' } });
		await fireEvent.input(champDate(container), { target: { value: '2026-07-01' } });
		await settle();
		resoudreAncienne(LISTE_2023);
		await settle();
		expect(labels(select(container))).toEqual(['8,1 %', '2,6 %', '0 %']);
	});

	it('liste vide à la date : le taux de la ligne est gardé, marqué, et l’enregistrement refusé', async () => {
		(await store()).mockImplementation(async () => [] as never);
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonDate('2023-06-15', '7.70') });
		await settle();
		const s = select(container);
		expect(s.disabled).toBe(false);
		expect(s.value).toBe('7.70');
		expect(labels(s)).toEqual(['7,7 % (non valide au 15.06.2023)']);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(getByTestId('invoice-form-error').textContent).toBe(MSG_2023('7,7'));
	});

	it('bandeau du refus de taux retiré quand la date passe à une date où le taux est valide', async () => {
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
			invoice: brouillonDate('2026-06-15', '7.70'),
		});
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('n’est pas en vigueur au 15.06.2026');
		await fireEvent.input(champDate(container), { target: { value: '2023-06-15' } });
		await settle();
		expect(queryByTestId('invoice-form-error')).toBeNull();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
	});

	it('refus serveur `VAT_RATE_NOT_VALID_AT_DATE` à la modification : son message affiché', async () => {
		const msg = 'Taux de TVA hors vigueur au 15.06.2026 : 7,7 %. Choisissez un taux valide à cette date.';
		updateInvoiceMock.mockRejectedValue({ code: 'VAT_RATE_NOT_VALID_AT_DATE', status: 400, message: msg });
		const { getByTestId } = render(InvoiceForm, { invoice: brouillonDate('2026-06-15', '8.10') });
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toBe(msg);
	});

	// Le refus serveur à la CRÉATION est éprouvé dans le bloc de la Story 75-2 (son montage
	// choisit un client), « refus serveur `VAT_RATE_NOT_VALID_AT_DATE` à la création ».
});

// Story v0174-correctifs-3 (#889, AC-3.6, site 1) — la date par défaut d'une facture neuve
// est celle du poste : à 00 h 30 le 5 novembre à Zurich, le 5, non la veille (UTC).
describe('InvoiceForm — date par défaut locale (#889)', () => {
	pinClock();
	it('une facture neuve est datée du 5 novembre', async () => {
		const { container } = render(InvoiceForm, {});
		await settle();
		expect((container.querySelector('#invoice-date') as HTMLInputElement).value).toBe(
			'2026-11-05',
		);
	});
});

// Story 36-1 (#1095, #1165, AC3) — la touche Entrée dans le champ « Compte de
// produit » d'une ligne. jsdom n'implémente pas la soumission implicite d'un
// `<form>` : `entreeSimulee` la rejoue comme le navigateur — si l'événement
// n'a pas été empêché, le formulaire est soumis.
describe('InvoiceForm — Entrée dans le compte de produit (Story 36-1)', () => {
	/** *Entrée* dans `champ`, puis la soumission implicite si rien ne l'a empêchée. */
	async function entreeSimulee(champ: HTMLInputElement): Promise<boolean> {
		const nonEmpechee = await fireEvent.keyDown(champ, { key: 'Enter' });
		if (nonEmpechee) champ.form!.requestSubmit();
		await settle();
		return nonEmpechee;
	}

	function compteEnvoye(i: number): number | null | undefined {
		const payload = updateInvoiceMock.mock.calls[0][1] as {
			lines: { revenueAccountId: number | null }[];
		};
		return payload.lines[i].revenueAccountId;
	}

	it('a. (#1095) texte sans correspondance, Entrée : rien ne part, le champ montre la saisie', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container } = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
		await settle();
		const field = accountInputs(container)[0];
		expect(field.value).toBe('3200 — Honoraires');

		await fireEvent.input(field, { target: { value: 'zzz' } });
		const nonEmpechee = await entreeSimulee(field);

		// L'envoi d'abord : c'est lui, le défaut (#1095) — l'ancien compte partait.
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(nonEmpechee).toBe(false);
		expect(field.value).toBe('zzz');
	});

	it('b. numéro exact, Entrée (choisit), Entrée (envoie) : le compte choisi part', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container } = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
		await settle();
		const field = accountInputs(container)[0];

		await fireEvent.input(field, { target: { value: '3000' } });
		expect(await entreeSimulee(field)).toBe(false);
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(field.value).toBe('3000 — Ventes');

		expect(await entreeSimulee(field)).toBe(true);
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		expect(compteEnvoye(0)).toBe(DEFAULT_REVENUE.id);
	});

	it('c. (#1165) ligne sans compte, focus, Entrée : le formulaire part avec `null`, non le premier compte', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		const field = accountInputs(container)[0];
		expect(field.value).toBe('');

		await fireEvent.focus(field);
		const nonEmpechee = await entreeSimulee(field);

		// L'envoi d'abord (#1165) : aujourd'hui, la première Entrée choisit le
		// premier compte de produit et rien ne part.
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		expect(compteEnvoye(0)).toBeNull();
		expect(nonEmpechee).toBe(true);
		expect(field.value).toBe('');
	});
});

// Story v0190-correction (#1162, AC2 et AC7) — D4, décision de Guy du 2026-11-17 : dans
// le formulaire de facture, un texte tapé dans le champ client et non choisi n'est PAS
// jeté au départ du champ ; l'enregistrement est refusé tant qu'il est affiché, par le
// bouton comme par la soumission implicite (*Entrée*), avec « Choisissez le client dans
// la liste ». Un brouillon blanc, lui, est jeté au départ (D1) : le champ remontre X.
describe('InvoiceForm — le client affiché est celui qui part (v0190-correction, #1162)', () => {
	async function monterFacture() {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const r = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
		await settle();
		const champ = r.container.querySelector('input[role="combobox"]') as HTMLInputElement;
		expect(champ.value).toBe('Client');
		return { ...r, champ };
	}

	it('AC7 — « zzz » tapé, champ quitté, Enregistrer : rien ne part, le message le dit, le texte reste', async () => {
		const { champ, getByTestId, container } = await monterFacture();
		await fireEvent.input(champ, { target: { value: 'zzz' } });
		// En jsdom le clic ne déplace pas le focus : le départ du champ est explicite.
		await fireEvent.blur(champ);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();

		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(container.textContent).toContain('Choisissez le client dans la liste');
		expect(champ.value).toBe('zzz');
	});

	it('AC7 — même refus par la soumission implicite (Entrée dans un autre champ du formulaire)', async () => {
		const { champ } = await monterFacture();
		await fireEvent.input(champ, { target: { value: 'zzz' } });
		await fireEvent.blur(champ);
		champ.form!.requestSubmit();
		await settle();

		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(champ.value).toBe('zzz');
	});

	it('AC2 — champ vidé au clavier puis quitté : le brouillon blanc est jeté, le client X part et s’affiche', async () => {
		const { champ, getByTestId } = await monterFacture();
		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.blur(champ);
		expect(champ.value).toBe('Client');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();

		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		expect((updateInvoiceMock.mock.calls[0][1] as { contactId: number }).contactId).toBe(1);
	});

	it('F1 — après le refus, le texte tapé tombe (champ vidé puis quitté) : le bandeau du refus se retire', async () => {
		const { champ, getByTestId, queryByTestId } = await monterFacture();
		await fireEvent.input(champ, { target: { value: 'zzz' } });
		await fireEvent.blur(champ);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('Choisissez le client dans la liste');

		await fireEvent.input(champ, { target: { value: '' } });
		await fireEvent.blur(champ);
		await settle();
		expect(champ.value).toBe('Client');
		expect(queryByTestId('invoice-form-error')).toBeNull();
	});

	it('F2 — un texte tapé pendant l’attente des réglages arrête l’envoi', async () => {
		const { champ, getByTestId } = await monterFacture();
		let tenir!: (v: unknown) => void;
		getInvoiceSettingsMock.mockImplementationOnce(
			() => new Promise((res) => (tenir = res)),
		);
		await fireEvent.click(getByTestId('create-invoice-button'));
		// L'envoi attend les réglages ; le champ client est encore éditable.
		await fireEvent.input(champ, { target: { value: 'zzz' } });
		await settle();
		tenir({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: DEFAULT_REVENUE.id });
		await settle();

		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(getByTestId('invoice-form-error').textContent).toContain('Choisissez le client dans la liste');
		expect(champ.value).toBe('zzz');
	});
});

// Story 36-3b (#1171) — le prix unitaire d'une ligne de facture client se lit comme le
// montant d'une écriture (`readJournalAmount`) : « 1.250 » est refusé comme ambigu,
// « 1'250 » accepté et envoyé `1250` ; un prix enregistré au millième se rouvre sur
// quatre décimales (`1.2340`) et n'est pas refusé à tort. `describe` à part, en fin de
// fichier (fichier commun avec la 36-1).
describe('InvoiceForm — prix unitaire ambigu (36-3b, #1171)', () => {
	const AMBIGU = 'Ligne 1 : prix unitaire ambigu';
	const ILLISIBLE = 'Ligne 1 : prix unitaire illisible';

	function ligneAuPrix(position: number, unitPrice: string, quantity = '1') {
		return { ...line(position, null), quantity, unitPrice };
	}
	function brouillonAuxPrix(lignes: ReturnType<typeof ligneAuPrix>[]): InvoiceResponse {
		return { ...invoiceWith([]), lines: lignes } as unknown as InvoiceResponse;
	}
	function decimaux(container: HTMLElement): HTMLInputElement[] {
		return Array.from(
			container.querySelectorAll<HTMLInputElement>(
				'[data-testid="invoice-lines-table"] input[inputmode="decimal"]',
			),
		);
	}
	const prix = (container: HTMLElement, i = 0) => decimaux(container)[2 * i + 1];
	const quantite = (container: HTMLElement, i = 0) => decimaux(container)[2 * i];
	/** La classe `border-destructive` elle-même : la classe de base de `Input` porte
	 *  `aria-invalid:border-destructive`, qu'un `toContain` sur `className` confondrait. */
	const borde = (el: HTMLElement) => el.classList.contains('border-destructive');
	const ambigus = (container: HTMLElement) =>
		container.querySelectorAll('[data-testid="invoice-line-unit-price-ambiguous"]').length;
	const prixAffiches = (container: HTMLElement) =>
		decimaux(container)
			.filter((_, k) => k % 2 === 1)
			.map((i) => i.value);
	const totauxDeLigne = (container: HTMLElement) =>
		Array.from(container.querySelectorAll('[data-testid="invoice-lines-table"] tbody td.font-mono')).map(
			(td) => td.textContent?.trim() ?? '',
		);
	const totalFacture = (container: HTMLElement) =>
		container.querySelector('[data-testid="invoice-lines-table"] tfoot')?.textContent ?? '';
	/** Les prix de la dernière charge envoyée ; `[]` si aucune n'est partie (une assertion
	 *  qui compare rougit alors en le disant, au lieu de lever). */
	const prixEnvoyes = () =>
		(
			updateInvoiceMock.mock.calls.at(-1)?.[1] as { lines: { unitPrice: string }[] } | undefined
		)?.lines.map((l) => l.unitPrice) ?? [];

	async function taper(el: HTMLInputElement, value: string) {
		await fireEvent.input(el, { target: { value } });
		await settle();
	}

	describe('AC2 — saisie et refus', () => {
		it('« 1.250 » : message ambigu sous le champ, bordure, total 0.00 ; Enregistrer refuse en nommant la ligne', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(prix(container), '1.250');

			expect(queryByTestId('invoice-line-unit-price-ambiguous')).not.toBeNull();
			expect(queryByTestId('invoice-line-unit-price-unreadable')).toBeNull();
			expect(borde(prix(container))).toBe(true);
			expect(totauxDeLigne(container)[0]).toBe('0.00');

			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain(AMBIGU);
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		it('la rangée du message couvre les sept colonnes du tableau (V1-1)', async () => {
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(prix(container), '1.250');
			const cell = getByTestId('invoice-line-unit-price-ambiguous') as HTMLTableCellElement;
			expect(cell.tagName).toBe('TD');
			expect(cell.colSpan).toBe(7);
			const enTetes = container.querySelectorAll('[data-testid="invoice-lines-table"] thead th');
			expect(enTetes.length).toBe(7);
		});

		it('« 1.250 » puis Entrée (soumission du formulaire) : même refus, aucune requête', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(prix(container), '1.250');
			await fireEvent.submit(container.querySelector('form')!);
			await settle();
			expect(container.textContent).toContain(AMBIGU);
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		it("« 12'34 » : message illisible sous le champ, bordure ; Enregistrer refuse « prix unitaire illisible »", async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(prix(container), "12'34");

			expect(queryByTestId('invoice-line-unit-price-unreadable')).not.toBeNull();
			expect(queryByTestId('invoice-line-unit-price-ambiguous')).toBeNull();
			expect(borde(prix(container))).toBe(true);

			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain(ILLISIBLE);
			expect(container.textContent).not.toContain(AMBIGU);
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		it('prix vidé : aucun message sous le champ, refus « valeurs numériques invalides » (inchangé)', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(prix(container), '');

			expect(queryByTestId('invoice-line-unit-price-ambiguous')).toBeNull();
			expect(queryByTestId('invoice-line-unit-price-unreadable')).toBeNull();
			expect(borde(prix(container))).toBe(false);

			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain('Ligne 1 : valeurs numériques invalides');
			expect(container.textContent).not.toContain(ILLISIBLE);
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		// Revue P1, B1 / E2 — le refus nomme la ligne en cause, non la première.
		it.each([
			['1.250', 'Ligne 2 : prix unitaire ambigu'],
			["12'34", 'Ligne 2 : prix unitaire illisible'],
		])('deux lignes, la seconde au prix « %s » : le bandeau dit « %s »', async (saisie, attendu) => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000'), ligneAuPrix(2, '100.0000')]),
			});
			await settle();
			await taper(prix(container, 1), saisie);
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain(attendu);
			expect(container.textContent).not.toContain('Ligne 1 : prix unitaire');
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		// Revue P1, E3 — l'ordre de `validateClient` : description, puis prix, puis quantité
		// (C-36-3b-9).
		it('quantité 0 et prix « 1.250 » : le prix est refusé avant la quantité', async () => {
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(quantite(container), '0');
			await taper(prix(container), '1.250');
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain(AMBIGU);
			expect(container.textContent).not.toContain('quantité > 0');
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		it('description vide et prix « 1.250 » : la description est refusée avant le prix', async () => {
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			const description = container.querySelector<HTMLInputElement>(
				'[data-testid="invoice-lines-table"] tbody tr input[type="text"]:not([inputmode])',
			)!;
			await taper(description, '');
			await taper(prix(container), '1.250');
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain('Ligne 1 : description requise');
			expect(container.textContent).not.toContain(AMBIGU);
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});

		it('quantité 0 et prix clair : la quantité reste refusée « quantité > 0 »', async () => {
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(quantite(container), '0');
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(container.textContent).toContain('Ligne 1 : quantité > 0');
			expect(updateInvoiceMock).not.toHaveBeenCalled();
		});
	});

	describe('AC3 — accepté et normalisé', () => {
		it("« 1'250 » × 2 : aucun message, total de ligne et de facture 2’500.00 ; part `1250`", async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(quantite(container), '2');
			await taper(prix(container), "1'250");

			expect(queryByTestId('invoice-line-unit-price-ambiguous')).toBeNull();
			expect(queryByTestId('invoice-line-unit-price-unreadable')).toBeNull();
			expect(borde(prix(container))).toBe(false);
			expect(totauxDeLigne(container)[0]).toBe('2’500.00');
			expect(totalFacture(container)).toContain('2’500.00');

			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
			expect(prixEnvoyes()).toEqual(['1250']);
		});

		it('« 1,25 » part `1.25`', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await taper(prix(container), '1,25');
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(prixEnvoyes()).toEqual(['1.25']);
		});
	});

	// Revue P1, A1 — assertions `expect.soft` : sous une mutation des sites de chargement
	// (M3 à M5), la forme rougit, mais aussi « aucun message ambigu », « aucun refus » et
	// « la charge part » — le refus à tort que D2 prévient, chacun nommé au journal.
	describe('AC4 — un prix enregistré n’est pas refusé à tort', () => {
		const PRIX_SERVEUR = ['1.2340', '1.2500', '12.3450'];
		const ROUVERTS = ['1.2340', '1.25', '12.3450'];

		it('ouverture d’un brouillon : `1.2340`, `1.25`, `12.3450`, aucun message ; renvoyés tels quels (M3 : `initLines`)', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix(PRIX_SERVEUR.map((p, k) => ligneAuPrix(k + 1, p))),
			});
			await settle();
			expect.soft(prixAffiches(container), 'forme rouverte').toEqual(ROUVERTS);
			// `querySelectorAll` : sous mutation, plusieurs lignes portent le message, et
			// `queryByTestId` lèverait au lieu d'asserter.
			expect.soft(ambigus(container), 'message sous le champ').toBe(0);
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect.soft(container.textContent, 'bandeau').not.toContain('prix unitaire ambigu');
			expect.soft(updateInvoiceMock, 'charge partie').toHaveBeenCalledTimes(1);
			expect(prixEnvoyes(), 'charge envoyée').toEqual(ROUVERTS);
		});

		it('après « Recharger » sur conflit de version : mêmes formes, aucun message (M4 : `reloadFromServer`)', async () => {
			updateInvoiceMock.mockRejectedValueOnce({
				code: 'OPTIMISTIC_LOCK_CONFLICT',
				status: 409,
				message: 'conflit',
			});
			getInvoiceMock.mockResolvedValue(
				brouillonAuxPrix(PRIX_SERVEUR.map((p, k) => ligneAuPrix(k + 1, p))),
			);
			const { container, getByTestId, getByText } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.00')]),
			});
			await settle();
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			await fireEvent.click(getByText('Recharger'));
			await settle();
			expect.soft(prixAffiches(container), 'forme rouverte').toEqual(ROUVERTS);
			// `querySelectorAll` : sous mutation, plusieurs lignes portent le message, et
			// `queryByTestId` lèverait au lieu d'asserter.
			expect.soft(ambigus(container), 'message sous le champ').toBe(0);
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect.soft(container.textContent, 'bandeau').not.toContain('prix unitaire ambigu');
			expect.soft(updateInvoiceMock, 'charge partie').toHaveBeenCalledTimes(2);
			expect(prixEnvoyes(), 'charge envoyée').toEqual(ROUVERTS);
		});

		it('ligne ajoutée depuis un article au prix `1.2340` : `1.2340`, aucun message (M5 : `onProductSelect`)', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			listProductsMock.mockResolvedValue({
				items: [
					{
						id: 1,
						companyId: 1,
						name: 'Article au millième',
						description: null,
						unitPrice: '1.2340',
						vatRate: '8.10',
						defaultRevenueAccountId: null,
						active: true,
						version: 1,
						createdAt: '2026-01-01T00:00:00',
						updatedAt: '2026-01-01T00:00:00',
					},
				],
				total: 1,
				limit: 20,
				offset: 0,
			});
			// Un brouillon à une ligne complète : `invoiceWith([])` ouvrirait une ligne neuve
			// sans description, que la validation refuserait avant le prix.
			const { container, getByText, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			await fireEvent.click(getByText('Depuis catalogue'));
			await settle();
			const entry = document.querySelector('[role="dialog"] ul li button') as HTMLElement | null;
			expect(entry, 'le picker doit proposer l’article').toBeTruthy();
			await fireEvent.click(entry!);
			await settle();
			expect.soft(prixAffiches(container).at(-1), 'forme rouverte').toBe('1.2340');
			// `querySelectorAll` : sous mutation, plusieurs lignes portent le message, et
			// `queryByTestId` lèverait au lieu d'asserter.
			expect.soft(ambigus(container), 'message sous le champ').toBe(0);
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect.soft(container.textContent, 'bandeau').not.toContain('prix unitaire ambigu');
			expect.soft(updateInvoiceMock, 'charge partie').toHaveBeenCalledTimes(1);
			expect(prixEnvoyes(), 'charge envoyée').toEqual(['100.00', '1.2340']);
		});
	});

	describe('AC5 — un prix retapé pendant l’attente des réglages', () => {
		/** Le second appel (celui de l'envoi) retape le prix avant de résoudre. */
		function retaperPendantLAttente(container: HTMLElement, valeur: string) {
			const reglages = { defaultReceivableAccountId: 1100, defaultRevenueAccountId: DEFAULT_REVENUE.id };
			getInvoiceSettingsMock.mockImplementationOnce(async () => {
				await fireEvent.input(prix(container), { target: { value: valeur } });
				return reglages;
			});
		}

		it('« 1.250 » tapé pendant l’attente : aucune requête, bandeau « prix unitaire ambigu », bouton de nouveau actif', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			retaperPendantLAttente(container, '1.250');
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(updateInvoiceMock).not.toHaveBeenCalled();
			expect(container.textContent).toContain(AMBIGU);
			expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
		});

		it('prix vidé pendant l’attente : aucune requête, jamais un prix à zéro (V1-2)', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			retaperPendantLAttente(container, '');
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(updateInvoiceMock).not.toHaveBeenCalled();
			expect(container.textContent).toContain('Ligne 1 : valeurs numériques invalides');
			expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
		});

		// Revue P1, E4 — illisible pendant l'attente : arrêt ; clair pendant l'attente :
		// la charge porte la valeur relue, non celle validée avant l'attente.
		it("« 12'34 » tapé pendant l’attente : aucune requête, bandeau « prix unitaire illisible »", async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			retaperPendantLAttente(container, "12'34");
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(updateInvoiceMock).not.toHaveBeenCalled();
			expect(container.textContent).toContain(ILLISIBLE);
			expect(isDisabled(getByTestId('create-invoice-button'))).toBe(false);
		});

		it("« 1'250 » tapé pendant l’attente : la charge part `1250`, non `100.00`", async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container, getByTestId } = render(InvoiceForm, {
				invoice: brouillonAuxPrix([ligneAuPrix(1, '100.0000')]),
			});
			await settle();
			retaperPendantLAttente(container, "1'250");
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
			expect(prixEnvoyes()).toEqual(['1250']);
		});
	});
});

// Story 48-13 (#1233) — le client d'un brouillon ouvert en modification se charge après
// l'ouverture (`getContact`). Sa réponse, quand elle arrive APRÈS un geste de
// l'utilisateur dans le champ client (choix, texte tapé), est jetée : elle ne remplace plus
// le client choisi, ne réécrit plus le bandeau « Impossible de charger le contact », et
// n'efface plus le texte tapé (D1, D10). Sans geste, elle s'applique comme avant.
describe('InvoiceForm — le client choisi n’est plus écrasé par un chargement tardif (Story 48-13, #1233)', () => {
	const getContactMock = vi.mocked(contactsApi.getContact);
	const listContactsMock = vi.mocked(contactsApi.listContacts);
	const ORIGINE = { id: 1, name: 'Client' } as ContactResponse;
	const CHOISI = { id: 2, name: 'Autre client' } as ContactResponse;
	const SERVEUR = { id: 3, name: 'Client du serveur' } as ContactResponse;

	/** Une réponse de `getContact` tenue à la main. */
	function differe() {
		let resolve!: (c: ContactResponse) => void;
		let reject!: (e: unknown) => void;
		const promise = new Promise<ContactResponse>((res, rej) => {
			resolve = res;
			reject = rej;
		});
		return { promise, resolve, reject };
	}

	/** Le chargement du client d'origine (id 1) attend ; les autres répondent tout de suite. */
	function retarderOrigine() {
		const d = differe();
		getContactMock.mockImplementation((id: number) =>
			id === ORIGINE.id ? d.promise : Promise.resolve(id === SERVEUR.id ? SERVEUR : CHOISI),
		);
		return d;
	}

	async function monter() {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const r = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
		await settle();
		const champ = r.container.querySelector('input[role="combobox"]') as HTMLInputElement;
		return { ...r, champ };
	}

	/** Choix SANS frappe : focus du champ (recherche vide), puis clic sur l'option. */
	async function choisirSansTaper(container: HTMLElement, champ: HTMLInputElement) {
		listContactsMock.mockResolvedValueOnce({ items: [CHOISI], total: 1, offset: 0, limit: 50 });
		await fireEvent.focus(champ);
		await settle();
		const option = container.querySelector('[role="option"]') as HTMLElement | null;
		expect(option, 'la liste doit proposer le client').toBeTruthy();
		await fireEvent.mouseDown(option!);
		await settle();
	}

	function contactEnvoye(): number {
		return (updateInvoiceMock.mock.calls.at(-1)![1] as { contactId: number }).contactId;
	}

	afterEach(() => {
		getContactMock.mockImplementation(async () => ORIGINE);
	});

	it('AC1 — client choisi avant la réponse : la réponse tardive ne le remplace pas, il part (M1, M3)', async () => {
		const d = retarderOrigine();
		const { champ, container, getByTestId } = await monter();
		expect(champ.value).toBe('');

		await choisirSansTaper(container, champ);
		expect(champ.value).toBe('Autre client');

		d.resolve(ORIGINE);
		await settle();
		expect(champ.value).toBe('Autre client');

		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		expect(contactEnvoye()).toBe(CHOISI.id);
	});

	it('AC1 — client choisi avant un échec tardif : aucun bandeau « Impossible de charger le contact » (M2)', async () => {
		const d = retarderOrigine();
		const { champ, container, queryByTestId } = await monter();
		await choisirSansTaper(container, champ);

		d.reject({ code: 'INTERNAL_ERROR', message: 'panne', status: 500 });
		await settle();
		expect(queryByTestId('invoice-form-error')).toBeNull();
		expect(container.textContent).not.toContain('Impossible de charger le contact');
		expect(champ.value).toBe('Autre client');
	});

	it('AC1 — sans geste, la réponse tardive s’applique comme avant (le client d’origine s’affiche et part)', async () => {
		const d = retarderOrigine();
		const { champ, getByTestId } = await monter();
		d.resolve(ORIGINE);
		await settle();
		expect(champ.value).toBe('Client');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(contactEnvoye()).toBe(ORIGINE.id);
	});

	it('AC1 — sans geste, un échec tardif s’affiche comme avant', async () => {
		const d = retarderOrigine();
		const { getByTestId } = await monter();
		d.reject({ code: 'INTERNAL_ERROR', message: 'panne', status: 500 });
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('sélectionnez-le manuellement (panne)');
	});

	// D2 : filet de non-régression, sans preuve du rouge. La modale de conflit ne s'ouvre
	// qu'après un envoi, qui exige un client : pendant le chargement initial, il n'y en a
	// un que par un choix, qui jette déjà la réponse initiale (D1).
	it('AC2 — une réponse initiale arrivée après « Recharger » ne remplace pas le client rechargé', async () => {
		const d = retarderOrigine();
		updateInvoiceMock.mockRejectedValueOnce({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'conflit',
		});
		getInvoiceMock.mockResolvedValue({ ...invoiceWith([SERVICES.id]), contactId: SERVEUR.id, version: 2 });
		const { champ, container, getByTestId, getByText } = await monter();
		await choisirSansTaper(container, champ);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		await fireEvent.click(getByText('Recharger'));
		await settle();
		expect(champ.value).toBe('Client du serveur');

		d.resolve(ORIGINE);
		await settle();
		expect(champ.value).toBe('Client du serveur');
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(contactEnvoye()).toBe(SERVEUR.id);
	});

	it('AC13 — un texte tapé avant la réponse est gardé, et l’envoi refusé (M8)', async () => {
		const d = retarderOrigine();
		const { champ, getByTestId } = await monter();
		await fireEvent.input(champ, { target: { value: 'Mar' } });
		await settle();

		d.resolve(ORIGINE);
		await settle();
		expect(champ.value).toBe('Mar');

		await fireEvent.blur(champ);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(getByTestId('invoice-form-error').textContent).toContain('Choisissez le client dans la liste');
		expect(champ.value).toBe('Mar');
	});

	// AC9 a (contrainte de Guy du 2026-11-18, factures réelles) : non-régression, ne
	// rougit pas. Un brouillon ouvert puis enregistré sans aucun geste envoie ce qui a été
	// chargé, champ pour champ.
	it('AC9 a — ouvert puis enregistré sans geste : le corps envoyé est celui du brouillon chargé', async () => {
		const brouillon = {
			...invoiceWith([SERVICES.id, null]),
			dueDate: '2026-07-15',
			paymentTerms: '30 jours net',
		} as unknown as InvoiceResponse;
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillon });
		await settle();
		const champ = container.querySelector('input[role="combobox"]') as HTMLInputElement;
		expect(champ.value).toBe('Client');
		// Revue P1 (A2) : le total affiché est celui du brouillon chargé (2 × 100.00),
		// non le total comparé à lui-même.
		const total = () => container.querySelector('tfoot')?.textContent ?? '';
		expect(total()).toContain('200.00');

		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		expect(updateInvoiceMock.mock.calls[0]).toEqual([
			7,
			{
				contactId: 1,
				date: '2026-06-15',
				dueDate: '2026-07-15',
				paymentTerms: '30 jours net',
				projectId: null,
				version: 1,
				// Story 85-6b2 (AC-1) : la case d'autoliquidation, non touchée, part `null`.
				reverseCharge: null,
				lines: [
					{
						lineType: 'priced',
						description: 'Ligne 1',
						quantity: '1',
						unitPrice: '100.00',
						vatRate: '8.10',
						revenueAccountId: SERVICES.id,
						// Story 85-4b (AC-5) : le code (aucun) et le type partent.
						vatCodeId: null,
						priceType: 'net',
					},
					{
						lineType: 'priced',
						description: 'Ligne 2',
						quantity: '1',
						unitPrice: '100.00',
						vatRate: '8.10',
						revenueAccountId: null,
						vatCodeId: null,
						priceType: 'net',
					},
				],
			},
		]);
		expect(total()).toContain('200.00');
	});
});

// Story 49-1c (#1242, T8) — la ligne de commentaire dans le formulaire : saisie, envoi,
// et relecture typée du brouillon, à l'ouverture comme après un conflit de version.
describe('InvoiceForm — ligne de commentaire (Story 49-1c)', () => {
	/** Une ligne de commentaire telle que l'API la rend (valeurs neutres). */
	function commentaire(position: number, description: string) {
		return {
			id: 100 + position,
			invoiceId: 7,
			position,
			lineType: 'comment' as const,
			description,
			quantity: '0.0000',
			unitPrice: '0.0000',
			vatRate: '0.00',
			lineTotal: '0.0000',
			revenueAccountId: null,
			createdAt: '',
		};
	}

	/** Brouillon `[chiffrée, commentaire]` : la ligne chiffrée porte un compte. */
	function brouillonAvecCommentaire(texte = 'Merci de votre confiance'): InvoiceResponse {
		return {
			...invoiceWith([SERVICES.id]),
			lines: [{ ...line(1, SERVICES.id), lineType: 'priced' }, commentaire(2, texte)],
		} as unknown as InvoiceResponse;
	}

	const LIGNES_ATTENDUES = [
		{
			lineType: 'priced',
			description: 'Ligne 1',
			quantity: '1',
			unitPrice: '100.00',
			vatRate: '8.10',
			revenueAccountId: SERVICES.id,
			// Story 85-4b (AC-5) : le code (aucun, ligne relue sans code) et le type partent.
			vatCodeId: null,
			priceType: 'net',
		},
		{ lineType: 'comment', description: 'Merci de votre confiance' },
	];

	function commentFields(container: HTMLElement): HTMLTextAreaElement[] {
		return Array.from(container.querySelectorAll('[data-testid="invoice-line-comment"]'));
	}

	it('AC3 — « Commentaire » ajoute en fin de tableau un champ multiligne, sans taux, compte ni total ; le total ne change pas', async () => {
		const { container, getByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		const total = () => container.querySelector('tfoot')?.textContent ?? '';
		expect(total()).toContain('100.00');
		const tauxAvant = container.querySelectorAll('[data-testid="invoice-line-vat-rate"]').length;
		const comptesAvant = accountInputs(container).length;

		await fireEvent.click(getByTestId('invoice-add-comment-line'));
		await settle();

		const [champ] = commentFields(container);
		expect(champ.tagName).toBe('TEXTAREA');
		expect(champ.getAttribute('aria-label')).toBe('Commentaire — ligne 2');
		const rangees = container.querySelectorAll('[data-testid="invoice-lines-table"] tbody > tr');
		expect(rangees[rangees.length - 1].getAttribute('data-testid')).toBe('invoice-line-comment-row');
		// La rangée du commentaire : une cellule de texte sur six colonnes, puis la suppression.
		const cellules = rangees[rangees.length - 1].querySelectorAll(':scope > td');
		expect(cellules).toHaveLength(2);
		// Le colspan couvre toutes les colonnes de l'en-tête rendu sauf la dernière (la suppression).
		const nbEntetes = container.querySelectorAll('[data-testid="invoice-lines-table"] thead th').length;
		expect(Number(cellules[0].getAttribute('colspan'))).toBe(nbEntetes - 1);
		expect(container.querySelectorAll('[data-testid="invoice-line-vat-rate"]')).toHaveLength(tauxAvant);
		expect(accountInputs(container)).toHaveLength(comptesAvant);

		await fireEvent.input(champ, { target: { value: 'Merci\nà bientôt' } });
		await settle();
		expect(total()).toContain('100.00');
	});

	it('AC3 — un commentaire vide bloque l’envoi en nommant la ligne', async () => {
		const { container, getByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		await fireEvent.click(getByTestId('invoice-add-comment-line'));
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(getByTestId('invoice-form-error').textContent).toContain(
			'Ligne 2 : le texte du commentaire est obligatoire',
		);
		expect(commentFields(container)).toHaveLength(1);
	});

	it('AC3, AC4 — brouillon [chiffrée, commentaire] ouvert puis enregistré : chaque ligne part avec son type', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonAvecCommentaire() });
		await settle();
		expect(commentFields(container).map((c) => c.value)).toEqual(['Merci de votre confiance']);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: unknown[] };
		expect(sent.lines).toEqual(LIGNES_ATTENDUES);
	});

	it('AC4 — de même après « Recharger » sur un conflit de version', async () => {
		updateInvoiceMock.mockRejectedValueOnce({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'conflit',
		});
		getInvoiceMock.mockResolvedValue(brouillonAvecCommentaire());
		// Départ : un brouillon chiffré seulement ; le serveur, lui, porte le commentaire.
		const { container, getByTestId, getByText } = render(InvoiceForm, {
			invoice: invoiceWith([SERVICES.id]),
		});
		await settle();
		expect(commentFields(container)).toHaveLength(0);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		await fireEvent.click(getByText('Recharger'));
		await settle();
		expect(commentFields(container).map((c) => c.value)).toEqual(['Merci de votre confiance']);

		updateInvoiceMock.mockResolvedValue({ id: 7 });
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(2);
		const sent = updateInvoiceMock.mock.calls[1][1] as { lines: unknown[] };
		expect(sent.lines).toEqual(LIGNES_ATTENDUES);
	});

	it('AC4 — une ligne heading relue repart heading', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const brouillon = {
			...invoiceWith([null]),
			lines: [line(1, null), { ...commentaire(2, 'Travaux'), lineType: 'heading' }],
		} as unknown as InvoiceResponse;
		const { getByTestId } = render(InvoiceForm, { invoice: brouillon });
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: unknown[] };
		expect(sent.lines[1]).toEqual({ lineType: 'heading', description: 'Travaux' });
	});

	// Story 120-3 (#1465) — un titre de section n'est pas un commentaire : nommé tel, en lecture
	// seule, avec la marche à suivre. Son type au renvoi ne change pas (test ci-dessus).
	it('un titre de section est nommé tel, en lecture seule, et dit de le supprimer ; supprimé, l’envoi part sans lui (mutation : rangée de commentaire commune)', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const brouillon = {
			...invoiceWith([null]),
			lines: [line(1, null), { ...commentaire(2, 'Travaux'), lineType: 'heading' }],
		} as unknown as InvoiceResponse;
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, { invoice: brouillon });
		await settle();
		expect(commentFields(container)).toHaveLength(0);
		const titre = getByTestId('invoice-line-heading') as HTMLTextAreaElement;
		expect(titre.getAttribute('aria-label')).toBe('Titre de section — ligne 2');
		expect(titre.readOnly).toBe(true);
		expect(titre.value).toBe('Travaux');
		expect(titre.getAttribute('placeholder')).toBeNull();
		const phrase = getByTestId('invoice-line-heading-unsupported');
		expect(phrase.textContent?.trim()).toBe(
			'Kesh ne sait pas encore enregistrer un titre de section : supprimez cette ligne.',
		);
		expect(titre.getAttribute('aria-describedby')).toBe(phrase.id);

		await fireEvent.click(getByTestId('invoice-line-remove-1'));
		await settle();
		expect(queryByTestId('invoice-line-heading')).toBeNull();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: { lineType: string }[] };
		expect(sent.lines.map((l) => l.lineType)).toEqual(['priced']);
	});

	it('témoin : un commentaire reste modifiable, sans la phrase du titre', async () => {
		const { container, queryByTestId } = render(InvoiceForm, {
			invoice: brouillonAvecCommentaire(),
		});
		await settle();
		const [champ] = commentFields(container);
		expect(champ.readOnly).toBe(false);
		expect(champ.getAttribute('placeholder')).toContain('Texte imprimé');
		expect(queryByTestId('invoice-line-heading-unsupported')).toBeNull();
	});

	it('AC3 — taux désactivé : le refus ne nomme que la ligne chiffrée, jamais le commentaire', async () => {
		const brouillon = {
			...invoiceWith([null]),
			lines: [commentaire(1, 'Préambule'), { ...line(2, null), vatRate: '7.70' }],
		} as unknown as InvoiceResponse;
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillon });
		await settle();
		// Un seul sélecteur de taux : celui de la ligne chiffrée.
		expect(container.querySelectorAll('[data-testid="invoice-line-vat-rate"]')).toHaveLength(1);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(getByTestId('invoice-form-error').textContent).toBe(
			'Ligne 2 : le taux de TVA 7,7 % n’est pas en vigueur au 15.06.2026. Choisissez un taux valide à cette date.',
		);
	});
});

// Story 49-2 (#1756, #1242, T2) — réordonner les lignes d'un brouillon : boutons ↑ / ↓,
// focus, annonce, états désactivés, ordre envoyé et ordre rechargé.
describe('InvoiceForm — réordonner les lignes (Story 49-2)', () => {
	/** Brouillon `[A chiffrée (compte 3200), C commentaire, B chiffrée (sans compte)]`. */
	function brouillonABC(texteCommentaire = 'Merci de votre confiance'): InvoiceResponse {
		return {
			...invoiceWith([SERVICES.id]),
			lines: [
				{ ...line(1, SERVICES.id), lineType: 'priced', description: 'Prestation A' },
				{
					id: 102,
					invoiceId: 7,
					position: 2,
					lineType: 'comment',
					description: texteCommentaire,
					quantity: '0.0000',
					unitPrice: '0.0000',
					vatRate: '0.00',
					lineTotal: '0.0000',
					revenueAccountId: null,
					createdAt: '',
				},
				{ ...line(3, null), lineType: 'priced', description: 'Article B', unitPrice: '50.00' },
			],
		} as unknown as InvoiceResponse;
	}

	const monter = (c: HTMLElement, n: number) =>
		c.querySelector(`button[aria-label="Monter la ligne ${n}"]`) as HTMLButtonElement;
	const descendre = (c: HTMLElement, n: number) =>
		c.querySelector(`button[aria-label="Descendre la ligne ${n}"]`) as HTMLButtonElement;
	const actif = () => (document.activeElement as HTMLElement | null)?.getAttribute('aria-label');

	/** Les descriptions des lignes, de haut en bas (commentaire : son texte). */
	function ordre(c: HTMLElement): string[] {
		const rows = Array.from(c.querySelectorAll('tbody > tr'));
		const out: string[] = [];
		for (const r of rows) {
			const t = r.querySelector('textarea');
			const i = r.querySelector('input[type="text"]') as HTMLInputElement | null;
			if (t) out.push((t as HTMLTextAreaElement).value);
			else if (i) out.push(i.value);
		}
		return out;
	}

	async function cliquer(el: HTMLElement) {
		await fireEvent.click(el);
		await settle();
	}

	const corps = () =>
		(updateInvoiceMock.mock.calls[0][1] as { lines: Record<string, unknown>[] }).lines;

	it('AC1 — ↑ désactivé sur la première ligne, ↓ sur la dernière, chaque ligne en porte deux', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		expect(isDisabled(monter(container, 1))).toBe(true);
		expect(isDisabled(descendre(container, 1))).toBe(false);
		expect(isDisabled(monter(container, 2))).toBe(false);
		expect(isDisabled(descendre(container, 2))).toBe(false);
		expect(isDisabled(monter(container, 3))).toBe(false);
		expect(isDisabled(descendre(container, 3))).toBe(true);
		expect(monter(container, 2).getAttribute('title')).toBe('Monter la ligne 2');
	});

	it("AC1 — une facture d'une seule ligne : les deux boutons désactivés", async () => {
		const { container } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		expect(isDisabled(monter(container, 1))).toBe(true);
		expect(isDisabled(descendre(container, 1))).toBe(true);
	});

	it('AC2, AC3 — ↓ deux fois sur A : corps envoyé [C, B, A], chacune avec son type, son compte, son total', async () => {
		updateInvoiceMock.mockResolvedValue({ id: 7 });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		const total = () => container.querySelector('tfoot')?.textContent ?? '';
		const avant = total();
		expect(avant).toContain('150.00');

		await cliquer(descendre(container, 1));
		expect(ordre(container)).toEqual(['Merci de votre confiance', 'Prestation A', 'Article B']);
		await cliquer(descendre(container, 2));
		expect(ordre(container)).toEqual(['Merci de votre confiance', 'Article B', 'Prestation A']);
		expect(total()).toBe(avant);
		// L'`AccountAutocomplete` de A, déplacée, montre toujours SON compte.
		expect(accountInputs(container).map((b) => b.value)).toEqual(['', '3200 — Honoraires']);

		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(corps()).toEqual([
			{ lineType: 'comment', description: 'Merci de votre confiance' },
			{
				lineType: 'priced',
				description: 'Article B',
				quantity: '1',
				unitPrice: '50.00',
				vatRate: '8.10',
				revenueAccountId: null,
				// Story 85-4b (AC-5) : le code (aucun) et le type partent avec chaque ligne chiffrée.
				vatCodeId: null,
				priceType: 'net',
			},
			{
				lineType: 'priced',
				description: 'Prestation A',
				quantity: '1',
				unitPrice: '100.00',
				vatRate: '8.10',
				revenueAccountId: SERVICES.id,
				vatCodeId: null,
				priceType: 'net',
			},
		]);
	});

	it('AC2 — ↑ du commentaire : il passe en tête, le prix illisible de la ligne suivante la suit', async () => {
		const b = brouillonABC();
		(b.lines[0] as { unitPrice: string }).unitPrice = '1,5,5';
		const { container, queryAllByTestId } = render(InvoiceForm, { invoice: b });
		await settle();
		expect(queryAllByTestId('invoice-line-unit-price-unreadable')).toHaveLength(1);
		await cliquer(monter(container, 2));
		expect(ordre(container)).toEqual(['Merci de votre confiance', 'Prestation A', 'Article B']);
		// Le message est dans le même bloc que sa ligne : il la suit, sans être perdu.
		const rows = Array.from(container.querySelectorAll('tbody > tr'));
		const iMsg = rows.findIndex((r) => r.querySelector('[data-testid="invoice-line-unit-price-unreadable"]'));
		const iA = rows.findIndex((r) => (r.querySelector('input[type="text"]') as HTMLInputElement | null)?.value === 'Prestation A');
		expect(iMsg).toBe(iA + 1);
	});

	it('AC4 — le nom accessible suit le rang ; focus sur le même bouton, ou sur l’autre à la borne', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		// A (1re) descend : elle devient la 2e, son bouton ↓ garde le focus.
		await cliquer(descendre(container, 1));
		expect(actif()).toBe('Descendre la ligne 2');
		// A descend encore : 3e et dernière, ↓ désactivé, le focus passe à ↑ de la même ligne.
		await cliquer(descendre(container, 2));
		expect(isDisabled(descendre(container, 3))).toBe(true);
		expect(actif()).toBe('Monter la ligne 3');
		// A remonte : 2e, ↑ garde le focus.
		await cliquer(monter(container, 3));
		expect(actif()).toBe('Monter la ligne 2');
	});

	it('AC4 — à la borne haute, le focus passe à ↓ de la même ligne (le rappel du focus est nécessaire)', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		// Le commentaire (2e) monte en tête : ↑ devient désactivé.
		await cliquer(monter(container, 2));
		expect(isDisabled(monter(container, 1))).toBe(true);
		expect(actif()).toBe('Descendre la ligne 1');
	});

	it('AC4 — la zone aria-live existe avant tout déplacement, annonce la position, et ré-annonce', async () => {
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		const zone = getByTestId('invoice-lines-move-status');
		expect(zone.getAttribute('aria-live')).toBe('polite');
		expect(zone.closest('table')).toBeNull();
		expect(zone.textContent?.trim()).toBe('');
		await cliquer(descendre(container, 1));
		expect(zone.textContent?.trim()).toBe('Ligne déplacée en position 2 sur 3');
		await cliquer(monter(container, 2));
		expect(zone.textContent?.trim()).toBe('Ligne déplacée en position 1 sur 3');
	});

	it('AC5 — un déplacement efface le bandeau d’erreur', async () => {
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
			invoice: brouillonABC(''),
		});
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('Ligne 2 :');
		await cliquer(descendre(container, 1));
		expect(queryByTestId('invoice-form-error')).toBeNull();
	});

	it('AC5 — pendant un envoi, les boutons de déplacement sont désactivés', async () => {
		updateInvoiceMock.mockReturnValue(new Promise(() => {}));
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		for (let n = 1; n <= 3; n++) {
			expect(isDisabled(monter(container, n))).toBe(true);
			expect(isDisabled(descendre(container, n))).toBe(true);
		}
	});

	it('AC5, AC6 — modale de conflit : boutons désactivés ; « Recharger » rend l’ordre du serveur', async () => {
		updateInvoiceMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'conflit',
		});
		getInvoiceMock.mockResolvedValue({ ...brouillonABC(), version: 2 });
		const { container, getByTestId, getByText } = render(InvoiceForm, {
			invoice: brouillonABC(),
		});
		await settle();
		await cliquer(descendre(container, 1));
		expect(ordre(container)).toEqual(['Merci de votre confiance', 'Prestation A', 'Article B']);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalled();
		for (let n = 1; n <= 3; n++) {
			expect(isDisabled(monter(container, n))).toBe(true);
			expect(isDisabled(descendre(container, n))).toBe(true);
		}
		await fireEvent.click(getByText('Recharger'));
		await settle();
		expect(ordre(container)).toEqual(['Prestation A', 'Merci de votre confiance', 'Article B']);
		expect(isDisabled(descendre(container, 1))).toBe(false);
	});

	it('AC4 (L7) — deux déplacements qui aboutissent au même texte : la zone est vidée entre les deux, donc ré-annoncée', async () => {
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		const zone = getByTestId('invoice-lines-move-status');
		await cliquer(descendre(container, 1)); // A passe en 2e : « position 2 sur 3 »
		const annonce = 'Ligne déplacée en position 2 sur 3';
		expect(zone.textContent?.trim()).toBe(annonce);

		// Les valeurs successives de la zone pendant le 2e déplacement (ancienne valeur de chaque mutation).
		const anciennes: string[] = [];
		const obs = new MutationObserver((records) => {
			for (const r of records) anciennes.push((r.oldValue ?? '').trim());
		});
		obs.observe(zone, { subtree: true, childList: true, characterData: true, characterDataOldValue: true });
		await cliquer(monter(container, 3)); // B passe en 2e : le MÊME texte
		obs.disconnect();

		expect(zone.textContent?.trim()).toBe(annonce);
		// Texte → vide → texte : sans le vidage, la zone ne change pas et rien n'est ré-annoncé.
		expect(anciennes).toEqual([annonce, '']);
	});

	it('AC4 (L8) — une répétition de touche sur ↑ ou ↓ est neutralisée, la première frappe ne l’est pas', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		for (const bouton of [descendre(container, 1), monter(container, 3)]) {
			// `fireEvent` rend `false` quand l'événement a été annulé (`preventDefault`).
			expect(await fireEvent.keyDown(bouton, { key: 'Enter' })).toBe(true);
			expect(await fireEvent.keyDown(bouton, { key: 'Enter', repeat: true })).toBe(false);
		}
	});

	it('la poubelle est verrouillée pendant un envoi, et son nom porte le rang de la ligne', async () => {
		updateInvoiceMock.mockReturnValue(new Promise(() => {}));
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillonABC() });
		await settle();
		const poubelle = (n: number) =>
			container.querySelector(`button[aria-label="Supprimer la ligne ${n}"]`) as HTMLButtonElement;
		for (let n = 1; n <= 3; n++) expect(isDisabled(poubelle(n))).toBe(false);
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		for (let n = 1; n <= 3; n++) expect(isDisabled(poubelle(n))).toBe(true);
		await fireEvent.click(poubelle(2));
		await settle();
		expect(ordre(container)).toEqual(['Prestation A', 'Merci de votre confiance', 'Article B']);
	});

	it('AC5 (L10) — fenêtre fermée de force pendant un rechargement (« Annuler » y est inactif depuis le correctif 1828) : ↑, ↓ et poubelle restent verrouillés, la réponse rend l’ordre du serveur', async () => {
		updateInvoiceMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			status: 409,
			message: 'conflit',
		});
		let repondre!: (v: InvoiceResponse) => void;
		// La relecture d'avant la fenêtre (correctif 1828), puis celle de « Recharger », qui tarde.
		getInvoiceMock.mockResolvedValueOnce({ ...brouillonABC(), version: 2 }).mockReturnValueOnce(
			new Promise<InvoiceResponse>((r) => {
				repondre = r;
			}),
		);
		const { container, getByTestId, getByText } = render(InvoiceForm, {
			invoice: brouillonABC(),
		});
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		await fireEvent.click(getByText('Recharger')); // la réponse tarde
		await settle();
		const dialogue = document.querySelector('[role="dialog"]') as HTMLElement;
		const annuler = Array.from(dialogue.querySelectorAll('button')).find(
			(b) => b.textContent?.trim() === 'Annuler',
		) as HTMLButtonElement;
		// `fireEvent` atteint l'écouteur d'un bouton inactif ; un vrai clic n'y peut rien.
		expect(isDisabled(annuler)).toBe(true);
		await fireEvent.click(annuler);
		await settle();

		const poubelle = (n: number) =>
			container.querySelector(`button[aria-label="Supprimer la ligne ${n}"]`) as HTMLButtonElement;
		for (let n = 1; n <= 3; n++) {
			expect(isDisabled(monter(container, n))).toBe(true);
			expect(isDisabled(descendre(container, n))).toBe(true);
			expect(isDisabled(poubelle(n))).toBe(true);
		}
		repondre({ ...brouillonABC(), version: 2 });
		await settle();
		expect(ordre(container)).toEqual(['Prestation A', 'Merci de votre confiance', 'Article B']);
		expect(isDisabled(descendre(container, 1))).toBe(false);
		expect(isDisabled(poubelle(1))).toBe(false);
	});
});

describe('InvoiceForm — taux de TVA de même valeur (revue 64-1, R1-1)', () => {
	it('deux taux actifs de même valeur : la liste « TVA % » reste montée, une option par valeur', async () => {
		// Deux taux à 8.10 (autre date de début) : sans dédoublonnage, la clé du `{#each}` est
		// en double, Svelte lève `each_key_duplicate` et la liste est vide.
		const { getVatRates } = await import('$lib/features/vat-rates/vat-rates.store.svelte');
		vi.mocked(getVatRates).mockImplementation(
			async () => [{ rate: '8.10' }, { rate: '8.10' }, { rate: '2.60' }] as never
		);
		const { getAllByTestId } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();

		const select = getAllByTestId('invoice-line-vat-rate')[0] as HTMLSelectElement;
		expect([...select.options].map((o) => o.value)).toEqual(['8.10', '2.60']);
		// La ligne existante garde son taux.
		expect(select.value).toBe('8.10');
		vi.mocked(getVatRates).mockImplementation(async () => [{ rate: '8.10' }, { rate: '2.60' }] as never);
	});
});

// Story 71-4 (#1191) — le bandeau d'erreur né du contrôle du client se recalcule quand
// l'utilisateur corrige la ligne ; un refus du serveur, lui, reste jusqu'à l'envoi suivant.
describe('InvoiceForm — bandeau d’erreur recalculé (71-4, #1191)', () => {
	function lignePrix(position: number, unitPrice: string) {
		return { ...line(position, null), unitPrice };
	}
	function brouillon(prix: string[]): InvoiceResponse {
		return {
			...invoiceWith([]),
			lines: prix.map((p, i) => lignePrix(i + 1, p)),
		} as unknown as InvoiceResponse;
	}
	const champsPrix = (container: HTMLElement) =>
		Array.from(
			container.querySelectorAll<HTMLInputElement>(
				'[data-testid="invoice-lines-table"] input[inputmode="decimal"]',
			),
		).filter((_, k) => k % 2 === 1);
	async function taper(el: HTMLInputElement, value: string) {
		await fireEvent.input(el, { target: { value } });
		await settle();
	}

	it('refus « prix ambigu » puis correction du prix : le bandeau disparaît sans nouvel envoi', async () => {
		const { container, getByTestId, queryByTestId } = render(InvoiceForm, {
			invoice: brouillon(['100.0000']),
		});
		await settle();
		await taper(champsPrix(container)[0], '1.250');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('Ligne 1 : prix unitaire ambigu');

		await taper(champsPrix(container)[0], '125');
		expect(queryByTestId('invoice-form-error')).toBeNull();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
	});

	it('deux lignes fautives, une corrigée : le bandeau nomme l’autre', async () => {
		const { container, getByTestId } = render(InvoiceForm, {
			invoice: brouillon(['100.0000', '100.0000']),
		});
		await settle();
		await taper(champsPrix(container)[0], '1.250');
		await taper(champsPrix(container)[1], '1.250');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('Ligne 1 : prix unitaire ambigu');

		await taper(champsPrix(container)[0], '125');
		expect(getByTestId('invoice-form-error').textContent).toContain('Ligne 2 : prix unitaire ambigu');
		expect(getByTestId('invoice-form-error').textContent).not.toContain('Ligne 1');
	});

	it('refus du serveur (réglages changés) : le bandeau reste à la frappe', async () => {
		const { container, getByTestId } = render(InvoiceForm, {
			invoice: brouillon(['100.0000']),
		});
		await settle();
		getInvoiceSettingsMock.mockResolvedValueOnce({
			defaultReceivableAccountId: 9999,
			defaultRevenueAccountId: DEFAULT_REVENUE.id,
		});
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(getByTestId('invoice-form-error').textContent).toContain('Les paramètres de facturation ont changé');

		await taper(champsPrix(container)[0], '125');
		expect(getByTestId('invoice-form-error').textContent).toContain('Les paramètres de facturation ont changé');
	});
});

// Story 71-4 (#1232) — le libellé « Contact » du formulaire désigne son champ.
describe('InvoiceForm — libellé Contact relié au champ (71-4, #1232)', () => {
	it('getByLabelText(« Contact ») désigne le champ client (id invoice-contact)', async () => {
		const { getByLabelText } = render(InvoiceForm, { invoice: invoiceWith([null]) });
		await settle();
		const champ = getByLabelText('Contact') as HTMLInputElement;
		expect(champ.id).toBe('invoice-contact');
	});
});

// Story 75-2 (#1354) — une réponse perdue à « Créer la facture » ne laisse plus créer une seconde
// facture : l'écran se fige, avertit que la facture a peut-être été créée, mène à la liste du
// client et ne renvoie rien avant la vérification. `describe` à part, en fin de fichier.
describe('InvoiceForm — création : une réponse perdue (75-2, #1354)', () => {
	const gotoMock = vi.mocked(goto);
	// `listContactsMock`, `CLIENT`, `AUTRE`, `choisir`, `rangs`, `monter`, `soumettre`, `valeurs` et
	// `gele` sont au niveau du fichier (70-1b-3, T1) : le bouton « Prix du catalogue » les réemploie.
	const LIEN_CLIENT = '/invoices?contactId=1&sortBy=CreatedAt&sortDirection=Desc';

	const erreur = (code: string, status: number) => ({ code, status, message: `message ${code}` });
	/** Les issues inconnues : tout 5xx, un délai, une coupure, une erreur qui n'est pas une `ApiError`. */
	const INCONNUES: [string, unknown][] = [
		['500', erreur('INTERNAL_ERROR', 500)],
		['502', erreur('BAD_GATEWAY', 502)],
		['503', erreur('SERVICE_UNAVAILABLE', 503)],
		['504', erreur('GATEWAY_TIMEOUT', 504)],
		['TIMEOUT', erreur('TIMEOUT', 0)],
		['NETWORK_ERROR', erreur('NETWORK_ERROR', 0)],
		['erreur brute', new Error('boum')],
	];

	afterEach(() => {
		gotoMock.mockReset();
		vi.mocked(notifySuccess).mockReset();
		createInvoiceMock.mockReset();
	});

	it('AC1 — deux soumissions dans le même tour d’événements : un seul createInvoice', async () => {
		createInvoiceMock.mockResolvedValue({ id: 9 });
		const { form } = await monter();
		const a = fireEvent.submit(form);
		const b = fireEvent.submit(form);
		await Promise.all([a, b]);
		await settle();
		expect(createInvoiceMock).toHaveBeenCalledTimes(1);
	});

	// Story tva1-2b (#395, AC-7, validation P6, M-3) — le refus du taux à la date par le serveur,
	// à la création d'une facture : son `message`, tel quel, au bandeau.
	it('refus serveur `VAT_RATE_NOT_VALID_AT_DATE` à la création : son message affiché', async () => {
		const msg = 'Taux de TVA hors vigueur au 15.06.2026 : 7,7 %. Choisissez un taux valide à cette date.';
		vi.mocked(createInvoiceMock).mockRejectedValueOnce({
			code: 'VAT_RATE_NOT_VALID_AT_DATE',
			status: 400,
			message: msg,
		});
		const { form, getByTestId } = await monter();
		await soumettre(form);
		expect(createInvoiceMock).toHaveBeenCalledTimes(1);
		expect(getByTestId('invoice-form-error').textContent).toBe(msg);
	});

	describe('AC2 et AC3 — issue inconnue', () => {
		it.each(INCONNUES)(
			'rejet %s : avis, lien, reprise ; bouton absent ; ni message ni notification ; Entrée sans effet',
			async (_nom, rejet) => {
				createInvoiceMock.mockRejectedValueOnce(rejet);
				const { form, container, queryByTestId, getByTestId } = await monter();
				await soumettre(form);

				expect(createInvoiceMock).toHaveBeenCalledTimes(1);
				expect(getByTestId('invoice-unknown-outcome-text').textContent).toContain('peut-être abouti');
				const lien = getByTestId('invoice-unknown-outcome-link') as HTMLAnchorElement;
				expect(lien.getAttribute('href')).toBe(LIEN_CLIENT);
				expect(lien.getAttribute('target')).toBe('_blank');
				expect(lien.getAttribute('rel')).toBe('noopener');
				expect(getByTestId('invoice-resume-entry')).toBeTruthy();
				expect(queryByTestId('create-invoice-button')).toBeNull();
				expect(queryByTestId('invoice-form-error')).toBeNull();
				expect(container.textContent).not.toContain('message ');
				expect(notifyError).not.toHaveBeenCalled();

				// Ce qu'Entrée produirait : un événement `submit` sur le formulaire gelé.
				await soumettre(form);
				expect(createInvoiceMock).toHaveBeenCalledTimes(1);
			},
		);

		it('client changé pendant l’envoi : le lien porte le client ENVOYÉ, non celui d’à présent', async () => {
			let rejeter!: (e: unknown) => void;
			createInvoiceMock.mockImplementationOnce(
				() => new Promise((_res, rej) => (rejeter = rej)),
			);
			const { form, container, getByTestId } = await monter();
			await fireEvent.submit(form);
			await settle();
			expect(createInvoiceMock).toHaveBeenCalledTimes(1);

			await choisir(container, AUTRE);
			rejeter(erreur('GATEWAY_TIMEOUT', 504));
			await settle();

			expect((createInvoiceMock.mock.calls[0][0] as { contactId: number }).contactId).toBe(CLIENT.id);
			expect(getByTestId('invoice-unknown-outcome-link').getAttribute('href')).toBe(LIEN_CLIENT);
		});
	});

	describe('AC4 — reprise', () => {
		it('lève le gel sans rien envoyer ni vider ; un seul envoi ensuite', async () => {
			createInvoiceMock.mockRejectedValueOnce(erreur('GATEWAY_TIMEOUT', 504));
			const { form, container, getByTestId, queryByTestId, getByRole } = await monter();

			// Une saisie variée : échéance, conditions, une ligne libre au prix saisi, un commentaire.
			await fireEvent.input(container.querySelector('#invoice-due-date')!, { target: { value: '2099-01-31' } });
			await fireEvent.input(container.querySelector('#invoice-payment-terms')!, { target: { value: '30 jours net' } });
			await fireEvent.click(getByRole('button', { name: 'Ligne libre' }));
			const ligne2 = rangs(container)[1];
			await fireEvent.input(ligne2.querySelectorAll('input[type="text"]')[0], { target: { value: 'Prestation B' } });
			await fireEvent.input(ligne2.querySelectorAll('input[inputmode="decimal"]')[1], { target: { value: '12.50' } });
			await fireEvent.click(getByTestId('invoice-add-comment-line'));
			await fireEvent.input(getByTestId('invoice-line-comment'), { target: { value: 'Merci' } });
			const avant = valeurs(form);
			expect(avant).toContain('12.50');
			expect(avant).toContain('Merci');

			await soumettre(form);
			expect(getByTestId('invoice-unknown-outcome')).toBeTruthy();
			expect(valeurs(form)).toEqual(avant);

			await fireEvent.click(getByTestId('invoice-resume-entry'));
			await settle();
			expect(queryByTestId('invoice-unknown-outcome')).toBeNull();
			expect(createInvoiceMock).toHaveBeenCalledTimes(1);
			expect(valeurs(form)).toEqual(avant);
			expect(gele(container.querySelector('#invoice-payment-terms')!)).toBe(false);
			expect(getByTestId('create-invoice-button')).toBeTruthy();

			createInvoiceMock.mockResolvedValueOnce({ id: 9 });
			await fireEvent.click(getByTestId('create-invoice-button'));
			await settle();
			expect(createInvoiceMock).toHaveBeenCalledTimes(2);
			expect(createInvoiceMock.mock.calls[1][0]).toEqual(createInvoiceMock.mock.calls[0][0]);
		});
	});

	describe('AC5 — refus ordinaire', () => {
		it.each([
			['400', erreur('VALIDATION_ERROR', 400)],
			['404', erreur('NOT_FOUND', 404)],
			['409', erreur('CONFLICT', 409)],
			['422', erreur('UNPROCESSABLE', 422)],
		])('rejet %s : message affiché, formulaire modifiable, aucun avis', async (_nom, rejet) => {
			createInvoiceMock.mockRejectedValueOnce(rejet);
			const { form, container, queryByTestId, getByTestId } = await monter();
			await soumettre(form);

			expect(getByTestId('invoice-form-error').textContent).toContain('message ');
			expect(queryByTestId('invoice-unknown-outcome')).toBeNull();
			expect(notifyError).toHaveBeenCalledTimes(1);
			expect(gele(container.querySelector('#invoice-payment-terms')!)).toBe(false);
			const bouton = getByTestId('create-invoice-button') as HTMLButtonElement;
			expect(bouton.disabled).toBe(false);
		});
	});

	describe('AC6 — le succès ferme l’envoi', () => {
		it('succès puis second submit : un seul createInvoice, bouton inactif', async () => {
			createInvoiceMock.mockResolvedValue({ id: 9 });
			const { form, getByTestId } = await monter();
			await soumettre(form);
			expect(gotoMock).toHaveBeenCalledWith('/invoices/9');
			expect((getByTestId('create-invoice-button') as HTMLButtonElement).disabled).toBe(true);
			await soumettre(form);
			expect(createInvoiceMock).toHaveBeenCalledTimes(1);
		});

		it('M8 — après le succès, les gestes de ligne restent verrouillés jusqu’au départ de la page', async () => {
			createInvoiceMock.mockResolvedValue({ id: 9 });
			const { form, container, getByRole } = await monter();
			await fireEvent.click(getByRole('button', { name: 'Ligne libre' }));
			expect(gele(getByRole('button', { name: 'Supprimer la ligne 1' }))).toBe(false);
			const description2 = rangs(container)[1].querySelector('input[type="text"]') as HTMLInputElement;
			await fireEvent.input(description2, { target: { value: 'Prestation B' } });
			await soumettre(form);
			expect(createInvoiceMock).toHaveBeenCalledTimes(1);
			expect((getByRole('button', { name: 'Supprimer la ligne 1' }) as HTMLButtonElement).disabled).toBe(true);
		});

		it.each([
			[
				'goto',
				() =>
					gotoMock.mockImplementationOnce(() => {
						throw new Error('goto');
					}),
			],
			[
				'notifySuccess',
				() =>
					vi.mocked(notifySuccess).mockImplementationOnce(() => {
						throw new Error('notif');
					}),
			],
		])('%s lève de façon synchrone après la création : pas d’avis, pas de second envoi', async (_nom, armer) => {
			const trace = vi.spyOn(console, 'error').mockImplementation(() => {});
			try {
				createInvoiceMock.mockResolvedValue({ id: 9 });
				armer();
				const { form, queryByTestId, getByTestId } = await monter();
				await soumettre(form);
				expect(queryByTestId('invoice-unknown-outcome')).toBeNull();
				expect(queryByTestId('invoice-form-error')).toBeNull();
				expect((getByTestId('create-invoice-button') as HTMLButtonElement).disabled).toBe(true);
				expect(trace).toHaveBeenCalled();
				await soumettre(form);
				expect(createInvoiceMock).toHaveBeenCalledTimes(1);
			} finally {
				trace.mockRestore();
			}
		});
	});

	describe('AC7 — la modification a son propre chemin', () => {
		it('un 504 montre l’avis d’une réponse perdue, sans message d’erreur (correctif 1828)', async () => {
			updateInvoiceMock.mockRejectedValueOnce(erreur('GATEWAY_TIMEOUT', 504));
			const { container, queryByTestId, getByTestId } = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
			await settle();
			await soumettre(container.querySelector('form')!);
			expect(getByTestId('invoice-edit-lost-reply')).toBeTruthy();
			expect(queryByTestId('invoice-form-error')).toBeNull();
			expect(queryByTestId('invoice-unknown-outcome')).toBeNull();
			expect((getByTestId('create-invoice-button') as HTMLButtonElement).disabled).toBe(false);
		});

		it('un 409 de version ouvre la modale de conflit', async () => {
			updateInvoiceMock.mockRejectedValueOnce(erreur('OPTIMISTIC_LOCK_CONFLICT', 409));
			getInvoiceMock.mockResolvedValue({ ...invoiceWith([null]), version: 2 });
			const { container } = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
			await settle();
			await soumettre(container.querySelector('form')!);
			expect(document.body.textContent).toContain('Conflit de version');
		});

		it('modification réussie puis second submit : un seul updateInvoice', async () => {
			updateInvoiceMock.mockResolvedValue({ id: 7 });
			const { container } = render(InvoiceForm, { invoice: invoiceWith([SERVICES.id]) });
			await settle();
			const form = container.querySelector('form')!;
			await soumettre(form);
			await soumettre(form);
			expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		});
	});

	describe('AC8 — gelé, aucun geste n’écrit la saisie', () => {
		/** Une facture à deux lignes (libre, puis commentaire), puis l'issue inconnue. */
		async function figer() {
			createInvoiceMock.mockRejectedValueOnce(erreur('GATEWAY_TIMEOUT', 504));
			const r = await monter();
			await fireEvent.click(r.getByTestId('invoice-add-comment-line'));
			await fireEvent.input(r.getByTestId('invoice-line-comment'), { target: { value: 'Merci' } });
			await soumettre(r.form);
			expect(r.getByTestId('invoice-unknown-outcome')).toBeTruthy();
			return r;
		}

		it('M7 — un champ libre que seul le fieldset gèle est gelé', async () => {
			const { container } = await figer();
			expect(gele(container.querySelector('#invoice-payment-terms')!)).toBe(true);
		});

		it('suppression, déplacement, ajouts, catalogue et choix du client sont sans effet', async () => {
			const { container, form, getByRole, getByTestId, champ } = await figer();
			const avant = valeurs(form);
			expect(rangs(container).length).toBe(2);

			// La cible est le bouton lui-même (jamais son icône) : `fireEvent` n'écarte pas un `disabled`.
			const supprimer = getByRole('button', { name: 'Supprimer la ligne 1' });
			const descendre = getByRole('button', { name: 'Descendre la ligne 1' });
			expect(gele(supprimer)).toBe(true);
			await fireEvent.click(supprimer);
			await fireEvent.click(descendre);
			await fireEvent.click(getByRole('button', { name: 'Ligne libre' }));
			await fireEvent.click(getByTestId('invoice-add-comment-line'));
			await fireEvent.click(getByRole('button', { name: 'Depuis catalogue' }));
			await settle();
			expect(rangs(container).length).toBe(2);
			expect(valeurs(form)).toEqual(avant);
			expect(listProductsMock).not.toHaveBeenCalled();

			// Le choix d'un autre client : la liste du sélecteur s'ouvre (le focus atteint un `disabled`).
			await choisir(container, AUTRE);
			expect(champ.value).toBe('Client');
			expect(valeurs(form)).toEqual(avant);
		});
	});
});

// Story 120-3 (#2047) — les trois champs d'une ligne chiffrée ont un nom accessible, avec leur rang.
describe('InvoiceForm — nom accessible des champs d’une ligne (120-3, #2047)', () => {
	it('description, quantité et prix unitaire de chaque ligne (mutation : `aria-label` retiré, rang oublié)', async () => {
		const { getByRole } = render(InvoiceForm, { invoice: invoiceWith([null, null]) });
		await settle();
		for (const n of [1, 2]) {
			const champ = (nom: string) =>
				getByRole('textbox', { name: `${nom}, ligne ${n}` }) as HTMLInputElement;
			expect(champ('Description').value).toBe(`Ligne ${n}`);
			expect(champ('Quantité').value).toBe('1');
			expect(champ('Prix unitaire').value).toBe('100.00');
		}
	});
});

// Story 70-1b-2 (#1832, E1/E2, AC-2 et AC-3) — la ligne reprise du catalogue prend le prix en
// vigueur à la date de la facture ; changer la date ensuite ne change aucun prix.
//
// Le mock de `listProducts` applique la règle du prix à une date (DP4 : avant le premier prix, le
// premier prix) et rend la `priceDate` DEMANDÉE ; sans date, la règle s'applique au 2026-11-06, le
// jour du SERVEUR simulé, distinct du jour client simulé (2026-11-05, `pinClock`) : sans quoi une
// étiquette lue de `todayLocal()` passerait.
describe('InvoiceForm — prix à la date de la facture (70-1b-2)', () => {
	pinClock();

	// Les articles A et B, `prixA`, `article`, `prixDesLignes`, `dater`, `dernierAppel` et `rangs` sont
	// au niveau du fichier (70-1b-3, T1).
	beforeEach(() => {
		listProductsMock.mockImplementation(async (q?: { priceDate?: string }) => {
			const date = q?.priceDate ?? JOUR_SERVEUR;
			return {
				items: [article(501, date), article(502, date)],
				total: 2,
				limit: 50,
				offset: 0,
			};
		});
	});

	const etiquettes = () =>
		Array.from(document.querySelectorAll('[data-testid="product-picker-price-date"]')).map(
			(e) => e.textContent ?? '',
		);

	/** Le bouton « Fermer » du pied du dialogue (la croix en porte un second, en `sr-only`). */
	async function fermerLeSelecteur() {
		const bouton = Array.from(document.querySelectorAll<HTMLElement>('[role="dialog"] button')).find(
			(b) => b.textContent?.trim() === 'Fermer' && !b.querySelector('.sr-only'),
		);
		expect(bouton, 'le bouton Fermer du pied du dialogue').toBeTruthy();
		await fireEvent.click(bouton!);
		await settle();
	}

	async function ouvrirLeSelecteur(getByText: (t: string) => HTMLElement) {
		await fireEvent.click(getByText('Depuis catalogue'));
		await settle();
	}

	describe('le sélecteur (E1, AC-2)', () => {
		it('(a) facture du 2027-01-15 : la ligne prend 1100.00, la date part dans la requête', async () => {
			const { container, getByText } = render(InvoiceForm, {});
			await settle();
			await dater(container, '2027-01-15');
			await pickFirstProduct(container, getByText, NOMS[501]);
			expect(prixDesLignes(container)).toEqual(['1100.00']);
			expect(dernierAppel().priceDate).toBe('2027-01-15');
		});

		it('(b) facture du 2026-12-20 : 1000.00 ; du 2026-10-15, avant le premier prix : 1000.00', async () => {
			const { container, getByText } = render(InvoiceForm, {});
			await settle();
			await dater(container, '2026-12-20');
			await pickFirstProduct(container, getByText, NOMS[501]);
			await dater(container, '2026-10-15');
			await pickFirstProduct(container, getByText, NOMS[501]);
			expect(prixDesLignes(container)).toEqual(['1000.00', '1000.00']);
			expect(dernierAppel().priceDate).toBe('2026-10-15');
		});

		it("(c) date incomplète ou vide : le paramètre priceDate est absent de l'appel, aucun toast", async () => {
			const { container, getByText } = render(InvoiceForm, {});
			await settle();
			for (const valeur of ['0202-01-15', '']) {
				await dater(container, valeur);
				await ouvrirLeSelecteur(getByText);
				expect(dernierAppel()).not.toHaveProperty('priceDate');
				await fermerLeSelecteur();
			}
			expect(notifyError).not.toHaveBeenCalled();
		});

		it("(d) l'étiquette lit la priceDate de la réponse : 15.01.2027 ; date vide ou incomplète : 06.11.2026", async () => {
			const { container, getByText } = render(InvoiceForm, {});
			await settle();
			await dater(container, '2027-01-15');
			await ouvrirLeSelecteur(getByText);
			expect(etiquettes()).toEqual(['prix au 15.01.2027', 'prix au 15.01.2027']);
			await fermerLeSelecteur();
			for (const valeur of ['', '0202-01-15']) {
				await dater(container, valeur);
				await ouvrirLeSelecteur(getByText);
				expect(etiquettes()).toEqual(['prix au 06.11.2026', 'prix au 06.11.2026']);
				await fermerLeSelecteur();
			}
		});

		it("(e) article sans priceDate, même pour une date valide : pas d'étiquette, jamais la date de la facture", async () => {
			listProductsMock.mockResolvedValue({
				items: [{ ...article(501, undefined), id: 501 }],
				total: 1,
				limit: 50,
				offset: 0,
			});
			const { container, getByText } = render(InvoiceForm, {});
			await settle();
			await dater(container, '2027-01-15');
			await ouvrirLeSelecteur(getByText);
			expect(etiquettes()).toEqual([]);
			const dialogue = document.querySelector('[role="dialog"]')!;
			expect(dialogue.textContent).not.toContain('undefined');
			expect(dialogue.textContent).not.toContain('15.01.2027');
		});
	});

	describe('changer la date ne change aucun prix (E2, AC-3)', () => {
		it('(a) deux lignes prises le 2026-12-20, la date passe au 2027-01-15 : aucune relecture, prix gardés', async () => {
			const { container, getByText } = render(InvoiceForm, {});
			await settle();
			await dater(container, '2026-12-20');
			await pickFirstProduct(container, getByText, NOMS[501]);
			await pickFirstProduct(container, getByText, NOMS[501]);
			expect(prixDesLignes(container)).toEqual(['1000.00', '1000.00']);

			const appels = listProductsMock.mock.calls.length;
			await dater(container, '2027-01-15');
			expect(listProductsMock.mock.calls.length).toBe(appels);
			expect(getProductMock).not.toHaveBeenCalled();
			expect(prixDesLignes(container)).toEqual(['1000.00', '1000.00']);
		});

		it('(b) brouillon rouvert : le changement de date ne lit rien et ne change aucune ligne', async () => {
			const { container } = render(InvoiceForm, { invoice: invoiceWith([null, null]) });
			await settle();
			const avant = rangs(container).map((r) =>
				Array.from(r.querySelectorAll<HTMLInputElement>('input[type="text"]')).map((i) => i.value),
			);
			expect(avant.length).toBe(2);
			const appels = listProductsMock.mock.calls.length;
			await dater(container, '2027-01-15');
			expect(listProductsMock.mock.calls.length).toBe(appels);
			expect(getProductMock).not.toHaveBeenCalled();
			const apres = rangs(container).map((r) =>
				Array.from(r.querySelectorAll<HTMLInputElement>('input[type="text"]')).map((i) => i.value),
			);
			expect(apres).toEqual(avant);
		});

		it('(c) témoin du geste explicite : une ligne retirée puis reprise prend 1100.00, l’autre reste à 1000.00', async () => {
			const { container, getByText, getByRole } = render(InvoiceForm, {});
			await settle();
			await dater(container, '2026-12-20');
			await pickFirstProduct(container, getByText, NOMS[501]);
			await pickFirstProduct(container, getByText, NOMS[501]);
			await dater(container, '2027-01-15');
			expect(prixDesLignes(container)).toEqual(['1000.00', '1000.00']);

			// Les lignes : 1 vide (d'origine), 2 et 3 prises au catalogue ; on retire la 3.
			await fireEvent.click(getByRole('button', { name: 'Supprimer la ligne 3' }));
			await settle();
			expect(prixDesLignes(container)).toEqual(['1000.00']);
			await pickFirstProduct(container, getByText, NOMS[501]);
			expect(prixDesLignes(container)).toEqual(['1000.00', '1100.00']);
		});
	});
});

// Story 70-1b-3 (#1832, E2, AC-1) — le bouton « Prix du catalogue à cette date » (DP17) : au clic
// seulement, les lignes prises au catalogue et au prix non retapé reprennent le prix du catalogue à
// la date affichée ; tout ou rien ; lecture bloquante (DP17-bis) par le gel de la 75-2.
describe('InvoiceForm — bouton « Prix du catalogue à cette date » (70-1b-3)', () => {
	pinClock();

	beforeEach(() => {
		// Rejoué ici et non remonté : au niveau du fichier, il remplacerait la liste vide du
		// `beforeEach` global pour tous les `describe`.
		listProductsMock.mockImplementation(async (q?: { priceDate?: string }) => {
			const date = q?.priceDate ?? JOUR_SERVEUR;
			return { items: [article(501, date), article(502, date)], total: 2, limit: 50, offset: 0 };
		});
	});

	// Le dictionnaire tel que le sert le serveur : messages pré-résolus SANS arguments, la variable
	// non résolue entourée des marques d'isolation (`i18n.svelte.ts`). `_messages`, état du module,
	// est remis à vide après chaque test pour ne pas fuir vers les suivants du fichier.
	const FSI = '⁨';
	const PDI = '⁩';
	const DICTIONNAIRE = {
		'invoice-catalog-prices-updated-one': `1 ligne mise à jour au ${FSI}{ $date }${PDI}`,
		'invoice-catalog-prices-updated-other': `${FSI}{ $count }${PDI} lignes mises à jour au ${FSI}{ $date }${PDI}`,
	};
	let espionGet: ReturnType<typeof vi.spyOn> | null = null;
	async function servirLeDictionnaire() {
		espionGet = vi
			.spyOn(apiClient, 'get')
			.mockResolvedValue({ locale: 'fr-CH', messages: DICTIONNAIRE } as never);
		await loadI18nMessages();
	}
	afterEach(async () => {
		if (espionGet) {
			espionGet.mockResolvedValue({ locale: 'fr-CH', messages: {} } as never);
			await loadI18nMessages();
			espionGet.mockRestore();
			espionGet = null;
		}
	});

	function differe<T>() {
		let resolve!: (v: T) => void;
		let reject!: (e: unknown) => void;
		const promise = new Promise<T>((a, b) => {
			resolve = a;
			reject = b;
		});
		return { promise, resolve, reject };
	}

	/** Ce que ces aides lisent d'un `render` : des requêtes par identifiant de test. */
	type Rendu = {
		getByTestId: (id: string) => HTMLElement;
		queryByTestId: (id: string) => HTMLElement | null;
	};
	const boutonDe = (r: Rendu) => r.getByTestId('invoice-catalog-prices-button') as HTMLButtonElement;
	const zoneDe = (r: Rendu) => r.getByTestId('invoice-catalog-prices-status') as HTMLElement;
	const messageDe = (r: Rendu) => (zoneDe(r).textContent ?? '').replace(/\s+/g, ' ').trim();
	const indicateurDe = (r: Rendu) => r.queryByTestId('invoice-catalog-prices-reading');
	const ECHEC = /Impossible de lire les prix du catalogue/;

	async function cliquer(r: Rendu) {
		await fireEvent.click(boutonDe(r));
		await settle();
	}

	/** Facture neuve : la ligne vide d'origine, puis `n` lignes A prises au catalogue à `date`. */
	async function lignesA(n: number, date = '2026-12-20') {
		const r = render(InvoiceForm, {});
		await settle();
		await dater(r.container, date);
		for (let k = 0; k < n; k++) await pickFirstProduct(r.container, r.getByText, NOMS[501]);
		return r;
	}

	async function retaper(c: HTMLElement, rang: number, valeur: string) {
		const champ = rangs(c)[rang].querySelectorAll<HTMLInputElement>('input[type="text"]')[2];
		await fireEvent.input(champ, { target: { value: valeur } });
		await settle();
	}

	/** Ce que le bouton ne doit jamais toucher, lu par rang de ligne. */
	function champsDe(c: HTMLElement, rang: number) {
		const rang_ = rangs(c)[rang];
		const textes = rang_.querySelectorAll<HTMLInputElement>('input[type="text"]');
		return {
			description: textes[0].value,
			quantity: textes[1].value,
			vat: (rang_.querySelector('select[data-testid="invoice-line-vat-rate"]') as HTMLSelectElement)
				.value,
			compte: (rang_.querySelector('input[aria-autocomplete="list"]') as HTMLInputElement).value,
		};
	}

	/** Les contrôles du formulaire actifs à cet instant, hors « Annuler » (qui reste actif, AC-1 (j')). */
	function controlesActifs(c: HTMLElement): HTMLElement[] {
		const form = c.querySelector('form') as HTMLFormElement;
		return Array.from(form.querySelectorAll<HTMLElement>('input, select, textarea, button')).filter(
			(el) => !gele(el) && el.getAttribute('data-testid') !== 'invoice-form-cancel',
		);
	}

	describe('AC-1 (a) : changer la date ne déclenche rien', () => {
		it('(a) aucune lecture, zone de message vide ; (a\') le bouton et la zone se retrouvent par leur identifiant', async () => {
			const r = await lignesA(2);
			expect(boutonDe(r)).toBeTruthy();
			expect(messageDe(r)).toBe('');
			await dater(r.container, '2027-01-15');
			expect(getProductMock).not.toHaveBeenCalled();
			expect(messageDe(r)).toBe('');
			expect(indicateurDe(r)).toBeNull();
		});
	});

	describe('AC-1 (b) : le clic', () => {
		it('(b) une lecture par article distinct, avec { retry: false } ; seul le prix change ; message au pluriel ; retour à la date d’origine', async () => {
			await servirLeDictionnaire();
			// Le compte de l'article du catalogue : celui de la ligne, distinct de celui que rend `getProduct`.
			listProductsMock.mockImplementation(async (q?: { priceDate?: string }) => {
				const date = q?.priceDate ?? JOUR_SERVEUR;
				return {
					items: [{ ...article(501, date), defaultRevenueAccountId: SERVICES.id }],
					total: 1,
					limit: 50,
					offset: 0,
				};
			});
			const r = await lignesA(2);
			for (const rang of [1, 2]) {
				const textes = rangs(r.container)[rang].querySelectorAll<HTMLInputElement>('input[type="text"]');
				await fireEvent.input(textes[1], { target: { value: '3' } });
				const taux = rangs(r.container)[rang].querySelector(
					'select[data-testid="invoice-line-vat-rate"]',
				) as HTMLSelectElement;
				await fireEvent.change(taux, { target: { value: '2.60' } });
			}
			await settle();
			const avant = [champsDe(r.container, 1), champsDe(r.container, 2)];
			for (const a of avant) {
				expect(a).toMatchObject({ quantity: '3', vat: '2.60' });
				expect(a.compte, 'la ligne porte le compte de l’article du catalogue').not.toBe('');
			}
			expect(prixDesLignes(r.container)).toEqual(['1000.00', '1000.00']);

			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(getProductMock).toHaveBeenCalledTimes(1);
			expect(getProductMock).toHaveBeenCalledWith(501, '2027-01-15', { retry: false });
			expect(prixDesLignes(r.container)).toEqual(['1100.00', '1100.00']);
			expect([champsDe(r.container, 1), champsDe(r.container, 2)]).toEqual(avant);
			expect(messageDe(r)).toBe('2 lignes mises à jour au 15.01.2027');

			// Retour à la date d'origine, sans retoucher les prix : `_pickedPrice` a suivi.
			await dater(r.container, '2026-12-20');
			await cliquer(r);
			expect(prixDesLignes(r.container)).toEqual(['1000.00', '1000.00']);
			expect(messageDe(r)).toBe('2 lignes mises à jour au 20.12.2026');
		});

		it('(b\') une seule ligne : « 1 ligne mise à jour » (une seule clé afficherait « 1 lignes »)', async () => {
			await servirLeDictionnaire();
			const r = await lignesA(1);
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(messageDe(r)).toBe('1 ligne mise à jour au 15.01.2027');
			expect(messageDe(r)).not.toContain('1 lignes');
		});
	});

	describe('AC-1 (c) à (h) : quelles lignes', () => {
		it('(c) une ligne retapée n’est pas touchée ; remise à la valeur d’origine, elle redevient éligible', async () => {
			const r = await lignesA(2);
			await retaper(r.container, 1, '1050');
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect([prixDeLaLigne(r.container, 1), prixDeLaLigne(r.container, 2)]).toEqual(['1050', '1100.00']);
			expect(messageDe(r)).toBe('1 ligne mise à jour au 15.01.2027');

			await retaper(r.container, 1, '1000.00');
			await cliquer(r);
			expect(prixDeLaLigne(r.container, 1)).toBe('1100.00');
			expect(messageDe(r)).toBe('1 ligne mise à jour au 15.01.2027');
		});

		it('(c\') le même montant écrit autrement (« 1\'000 ») reste éligible', async () => {
			const r = await lignesA(1);
			await retaper(r.container, 1, "1'000");
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(prixDeLaLigne(r.container, 1)).toBe('1100.00');
		});

		it('(d) seule la description a changé : la ligne est mise à jour, sa description reste', async () => {
			const r = await lignesA(1);
			const description = rangs(r.container)[1].querySelector('input[type="text"]') as HTMLInputElement;
			await fireEvent.input(description, { target: { value: 'Loyer janvier' } });
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(prixDeLaLigne(r.container, 1)).toBe('1100.00');
			expect(champsDe(r.container, 1).description).toBe('Loyer janvier');
		});

		it('(e) ligne libre et commentaire seuls : bouton inactif ; avec une ligne A, le clic ne touche qu’elle', async () => {
			const r = render(InvoiceForm, {});
			await settle();
			await fireEvent.click(r.getByTestId('invoice-add-comment-line'));
			await settle();
			expect(gele(boutonDe(r))).toBe(true);
			await fireEvent.click(boutonDe(r));
			expect(getProductMock).not.toHaveBeenCalled();

			await dater(r.container, '2026-12-20');
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			expect(gele(boutonDe(r))).toBe(false);
			const libre = prixDeLaLigne(r.container, 0);
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(getProductMock).toHaveBeenCalledTimes(1);
			expect(getProductMock).toHaveBeenCalledWith(501, '2027-01-15', { retry: false });
			expect(prixDeLaLigne(r.container, 0)).toBe(libre);
			// Les rangs : 0 libre, 1 commentaire, 2 la ligne A.
			expect(prixDeLaLigne(r.container, 2)).toBe('1100.00');
		});

		it('(g) date vide ou incomplète : bouton inactif, aucun appel', async () => {
			const r = await lignesA(2);
			expect(gele(boutonDe(r))).toBe(false);
			for (const valeur of ['0202-01-15', '']) {
				await dater(r.container, valeur);
				expect(gele(boutonDe(r)), valeur).toBe(true);
				await fireEvent.click(boutonDe(r));
				await settle();
			}
			expect(getProductMock).not.toHaveBeenCalled();
		});

		it('(h) aucun écart : lignes inchangées, « Aucune ligne à mettre à jour »', async () => {
			const r = await lignesA(2);
			await cliquer(r);
			expect(getProductMock).toHaveBeenCalledTimes(1);
			expect(prixDesLignes(r.container)).toEqual(['1000.00', '1000.00']);
			expect(messageDe(r)).toBe('Aucune ligne à mettre à jour');
		});
	});

	describe('AC-1 (f) : un brouillon rouvert', () => {
		it('(f) lignes enregistrées : bouton inactif, aucun getProduct, à l’ouverture et après un changement de date', async () => {
			const r = render(InvoiceForm, { invoice: invoiceWith([null, null]) });
			await settle();
			expect(gele(boutonDe(r))).toBe(true);
			await dater(r.container, '2027-01-15');
			expect(gele(boutonDe(r))).toBe(true);
			await fireEvent.click(boutonDe(r));
			await settle();
			expect(getProductMock).not.toHaveBeenCalled();
		});

		it('(f\') une ligne ajoutée depuis le catalogue : bouton actif, seule elle est relue et changée', async () => {
			const r = render(InvoiceForm, { invoice: invoiceWith([null, null]) });
			await settle();
			await dater(r.container, '2026-12-20');
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			expect(gele(boutonDe(r))).toBe(false);
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(getProductMock).toHaveBeenCalledTimes(1);
			expect(getProductMock).toHaveBeenCalledWith(501, '2027-01-15', { retry: false });
			expect([0, 1, 2].map((k) => prixDeLaLigne(r.container, k))).toEqual(['100.00', '100.00', '1100.00']);
		});

		it('(f\'\') après un « Recharger » (reloadFromServer ne pose aucun lien) : mêmes règles', async () => {
			updateInvoiceMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' });
			getInvoiceMock.mockResolvedValue({ ...invoiceWith([null, null]), version: 2 });
			const r = render(InvoiceForm, { invoice: invoiceWith([null, null]) });
			await settle();
			await dater(r.container, '2026-12-20');
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			expect(gele(boutonDe(r))).toBe(false);
			await fireEvent.click(r.getByTestId('create-invoice-button'));
			await settle();
			await fireEvent.click(r.getByText('Recharger'));
			await settle();
			// Les lignes sont celles du serveur : aucune n'est liée à un article.
			expect(rangs(r.container).length).toBe(2);
			expect(gele(boutonDe(r))).toBe(true);
			await fireEvent.click(boutonDe(r));
			await settle();
			expect(getProductMock).not.toHaveBeenCalled();
			// Une ligne prise au catalogue après le rechargement l'est.
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			expect(gele(boutonDe(r))).toBe(false);
		});
	});

	describe('AC-1 (i) : tout ou rien', () => {
		it('(i) la lecture de B échoue : aucune ligne ne change, message d’échec dans la zone, aucun toast', async () => {
			const r = render(InvoiceForm, {});
			await settle();
			await dater(r.container, '2026-12-20');
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			await pickFirstProduct(r.container, r.getByText, NOMS[502]);
			expect([prixDeLaLigne(r.container, 1), prixDeLaLigne(r.container, 2)]).toEqual(['1000.00', '500.00']);
			// La date change AVANT le clic : sans écart de prix, une mutation qui appliquerait les
			// lectures réussies resterait invisible.
			await dater(r.container, '2027-01-15');
			getProductMock.mockImplementation(async (id: number, d?: string) => {
				if (id === 502) throw { code: 'INTERNAL_ERROR', status: 500, message: 'boum' };
				return articleRelu(id, d);
			});
			await cliquer(r);
			expect(getProductMock).toHaveBeenCalledTimes(2);
			expect([prixDeLaLigne(r.container, 1), prixDeLaLigne(r.container, 2)]).toEqual(['1000.00', '500.00']);
			expect(messageDe(r)).toMatch(ECHEC);
			expect(notifyError).not.toHaveBeenCalled();
		});
	});

	describe('AC-1 (j) : pendant la lecture, le formulaire est gelé (DP17-bis)', () => {
		/** Deux lignes A, un premier clic abouti (message), puis un second clic dont la lecture traîne. */
		async function lectureEnCours() {
			const r = await lignesA(2);
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(messageDe(r)).toBe('2 lignes mises à jour au 15.01.2027');
			await dater(r.container, '2026-12-20');
			const lecture = differe<ReturnType<typeof articleRelu>>();
			getProductMock.mockReset();
			getProductMock.mockImplementation(() => lecture.promise);
			const avant = controlesActifs(r.container);
			await fireEvent.click(boutonDe(r));
			await settle();
			return { r, lecture, avant };
		}

		it('(j) le bouton est gelé, l’indicateur est là, le message du clic précédent a disparu', async () => {
			const { r } = await lectureEnCours();
			expect(getProductMock).toHaveBeenCalledTimes(1);
			expect(gele(boutonDe(r))).toBe(true);
			expect(indicateurDe(r)).not.toBeNull();
			expect(zoneDe(r).contains(indicateurDe(r))).toBe(true);
			expect(messageDe(r)).not.toContain('lignes mises à jour');
		});

		it('(j\') tout ce qui était actif (hors « Annuler ») est gelé ; « Annuler » reste actif', async () => {
			const { r, avant } = await lectureEnCours();
			expect(avant.length).toBeGreaterThan(0);
			expect(avant).toContain(r.getByTestId('create-invoice-button'));
			expect(avant).toContain(r.container.querySelector('#invoice-date'));
			expect(avant).toContain(
				rangs(r.container)[1].querySelectorAll<HTMLInputElement>('input[type="text"]')[2],
			);
			expect(avant).toContain(r.getByRole('button', { name: 'Supprimer la ligne 2' }));
			expect(avant).toContain(r.getByRole('button', { name: 'Descendre la ligne 2' }));
			for (const el of avant) expect(gele(el), el.outerHTML.slice(0, 120)).toBe(true);
			expect(controlesActifs(r.container)).toEqual([]);
			expect(gele(r.getByTestId('invoice-form-cancel'))).toBe(false);
		});

		it('(j\'\') la réponse résolue : tout se réactive, l’indicateur disparaît, le focus revient sur le bouton, les lignes changent', async () => {
			const { r, lecture, avant } = await lectureEnCours();
			lecture.resolve(articleRelu(501, '2026-12-20'));
			await settle();
			for (const el of avant) expect(gele(el), el.outerHTML.slice(0, 120)).toBe(false);
			expect(indicateurDe(r)).toBeNull();
			expect(document.activeElement).toBe(boutonDe(r));
			expect(prixDesLignes(r.container)).toEqual(['1000.00', '1000.00']);
		});

		it('(j\'\') la lecture échoue : contrôles réactivés, focus sur le bouton, lignes inchangées, message d’échec dans la zone, aucun toast', async () => {
			const { r, lecture, avant } = await lectureEnCours();
			lecture.reject({ code: 'INTERNAL_ERROR', status: 500, message: 'boum' });
			await settle();
			for (const el of avant) expect(gele(el), el.outerHTML.slice(0, 120)).toBe(false);
			expect(indicateurDe(r)).toBeNull();
			expect(document.activeElement).toBe(boutonDe(r));
			expect(prixDesLignes(r.container)).toEqual(['1100.00', '1100.00']);
			expect(messageDe(r)).toMatch(ECHEC);
			expect(notifyError).not.toHaveBeenCalled();
			// La couleur : l'échec est en rouge ; un succès qui suit repasse en neutre.
			expect(zoneDe(r).classList.contains('text-destructive')).toBe(true);
			getProductMock.mockReset();
			getProductMock.mockImplementation(async (id: number, d?: string) => articleRelu(id, d));
			await cliquer(r);
			expect(messageDe(r)).not.toMatch(ECHEC);
			expect(zoneDe(r).classList.contains('text-destructive')).toBe(false);
		});

		it('(j\'\') le composant démonté pendant la lecture : aucune exception non rattrapée à la réponse (N51)', async () => {
			const erreurs: unknown[] = [];
			const ecoute = (e: unknown) => erreurs.push(e);
			process.on('unhandledRejection', ecoute);
			try {
				const r = await lignesA(1);
				await dater(r.container, '2027-01-15');
				const lecture = differe<ReturnType<typeof articleRelu>>();
				getProductMock.mockReset();
				getProductMock.mockImplementation(() => lecture.promise);
				await fireEvent.click(boutonDe(r));
				await settle();
				expect(getProductMock).toHaveBeenCalledTimes(1);
				// `goto` est un `vi.fn()` : rien ne navigue, on démonte à la main.
				r.unmount();
				lecture.resolve(articleRelu(501, '2027-01-15'));
				await settle();
				// Un rejet non géré se déclare à la boucle d'événements, après le tour courant.
				await new Promise((fin) => setTimeout(fin, 20));
				expect(erreurs).toEqual([]);
			} finally {
				process.off('unhandledRejection', ecoute);
			}
		});
	});

	describe('AC-1 (j\'\'\') : les gardes de fonction, sans retirer aucun attribut', () => {
		it('(1) à (5) suppression, déplacement, catalogue, ajouts et seconde lecture sont sans effet pendant la lecture', async () => {
			const r = await lignesA(2);
			await dater(r.container, '2027-01-15');
			const lecture = differe<ReturnType<typeof articleRelu>>();
			getProductMock.mockImplementation(() => lecture.promise);
			await fireEvent.click(boutonDe(r));
			await settle();
			expect(gele(boutonDe(r))).toBe(true);
			const form = r.container.querySelector('form') as HTMLFormElement;
			const avant = valeurs(form);
			const nbRangs = rangs(r.container).length;
			const appelsListe = listProductsMock.mock.calls.length;

			// La cible est le bouton lui-même (jamais son icône) : `fireEvent` n'écarte pas un `disabled`.
			await fireEvent.click(r.getByRole('button', { name: 'Supprimer la ligne 2' })); // (1) removeLine
			// (2) moveLine : la ligne 1 (libre) descend sous une ligne A. Les lignes 2 et 3 étant deux lignes A
			// identiques, un échange entre elles ne se verrait pas (N41 survivait).
			await fireEvent.click(r.getByRole('button', { name: 'Descendre la ligne 1' }));
			await fireEvent.click(r.getByRole('button', { name: 'Depuis catalogue' })); // (3)
			await fireEvent.click(r.getByRole('button', { name: 'Ligne libre' })); // (4)
			await fireEvent.click(r.getByTestId('invoice-add-comment-line')); // (4)
			await fireEvent.click(boutonDe(r)); // (5) la garde du gestionnaire
			await settle();
			expect(rangs(r.container).length).toBe(nbRangs);
			expect(valeurs(form)).toEqual(avant);
			expect(listProductsMock.mock.calls.length).toBe(appelsListe);
			expect(document.querySelector('[role="dialog"]')).toBeNull();
			expect(getProductMock).toHaveBeenCalledTimes(1);
			lecture.resolve(articleRelu(501, '2027-01-15'));
			await settle();
		});

		it('(6) un submit envoyable est annulé et n’envoie rien, puis part après la lecture ; (7) le choix d’un contact est sans effet', async () => {
			createInvoiceMock.mockResolvedValue({ id: 9 });
			const r = await monter();
			await dater(r.container, '2026-12-20');
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			await dater(r.container, '2027-01-15');
			const lecture = differe<ReturnType<typeof articleRelu>>();
			getProductMock.mockImplementation(() => lecture.promise);
			await fireEvent.click(boutonDe(r));
			await settle();
			expect(gele(boutonDe(r))).toBe(true);

			getInvoiceSettingsMock.mockClear();
			createInvoiceMock.mockClear();
			updateInvoiceMock.mockClear();
			// `fireEvent` rend le résultat de `dispatchEvent` : faux si `preventDefault` a été appelé.
			expect(await fireEvent.submit(r.form)).toBe(false);
			await settle();
			expect(getInvoiceSettingsMock).not.toHaveBeenCalled();
			expect(createInvoiceMock).not.toHaveBeenCalled();
			expect(updateInvoiceMock).not.toHaveBeenCalled();

			// (7) la liste s'ouvre sur un champ `disabled`, le contact ne change pas.
			await choisir(r.container, AUTRE);
			expect(r.champ.value).toBe('Client');

			lecture.resolve(articleRelu(501, '2027-01-15'));
			await settle();
			// Témoin positif : sans lui, un formulaire non envoyable rendrait (6) vert à vide.
			await fireEvent.submit(r.form);
			await settle();
			expect(getInvoiceSettingsMock).toHaveBeenCalled();
			expect(createInvoiceMock).toHaveBeenCalledTimes(1);
		});
	});

	describe('AC-1 (k) : les états que le gel de la lecture ne couvre pas', () => {
		/** Un brouillon rouvert, une ligne A prise au catalogue, la date changée, un clic abouti. */
		async function brouillonAvecMessage() {
			const r = render(InvoiceForm, { invoice: invoiceWith([null]) });
			await settle();
			await dater(r.container, '2026-12-20');
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			expect(messageDe(r)).toBe('1 ligne mise à jour au 15.01.2027');
			expect(gele(boutonDe(r))).toBe(false);
			return r;
		}

		it('pendant un enregistrement (submitting), le bouton est inactif (N24)', async () => {
			updateInvoiceMock.mockReturnValue(new Promise(() => {}));
			const r = await brouillonAvecMessage();
			await fireEvent.click(r.getByTestId('create-invoice-button'));
			await settle();
			expect(gele(boutonDe(r))).toBe(true);
		});

		it('modale de conflit (N25), rechargement (N26) puis réponse : le message est effacé (N27)', async () => {
			updateInvoiceMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' });
			const rechargement = differe<InvoiceResponse>();
			// Correctif 1828 : une première lecture compare la facture enregistrée à la saisie, puis la modale s'ouvre.
			getInvoiceMock
				.mockResolvedValueOnce({ ...invoiceWith([null]), version: 2 })
				.mockReturnValue(rechargement.promise);
			const r = await brouillonAvecMessage();
			await fireEvent.click(r.getByTestId('create-invoice-button'));
			await settle();
			// La modale est ouverte : `conflictOpen` seul (l'envoi est terminé, aucun rechargement).
			expect(document.querySelector('[role="dialog"]')).not.toBeNull();
			expect(gele(boutonDe(r))).toBe(true);

			await fireEvent.click(r.getByText('Recharger')); // la réponse tarde
			await settle();
			expect(gele(boutonDe(r))).toBe(true);

			// Correctif 1828 : pendant le rechargement, la modale ne se ferme pas.
			expect((r.getByTestId('invoice-conflict-cancel') as HTMLButtonElement).disabled).toBe(true);

			rechargement.resolve({ ...invoiceWith([null]), version: 2 });
			await settle();
			expect(messageDe(r)).toBe('');
			expect(document.querySelector('[role="dialog"]')).toBeNull();
		});

		it('réponse perdue d’une modification (1828) : la saisie reste ouverte, le bouton aussi', async () => {
			updateInvoiceMock.mockRejectedValue({ code: 'GATEWAY_TIMEOUT', status: 504, message: 'délai' });
			const r = await brouillonAvecMessage();
			await fireEvent.click(r.getByTestId('create-invoice-button'));
			await settle();
			expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
			expect(gele(boutonDe(r))).toBe(false);
		});

		it('modification déjà enregistrée (1828) : le formulaire est clos, le bouton est inactif', async () => {
			updateInvoiceMock.mockImplementation(async (_id: number, envoi: InvoiceResponse) => {
				// La facture relue porte ce qui vient d'être envoyé, prix du catalogue compris.
				getInvoiceMock.mockResolvedValue({
					...invoiceWith([null]),
					...envoi,
					dueDate: envoi.dueDate || envoi.date,
					version: 2,
					lines: envoi.lines.map((l, i) => ({ ...l, id: i + 1, position: i + 1 })),
				});
				throw { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' };
			});
			const r = await brouillonAvecMessage();
			await fireEvent.click(r.getByTestId('create-invoice-button'));
			await settle();
			expect(r.getByTestId('invoice-edit-notice')).toBeTruthy();
			expect(gele(boutonDe(r))).toBe(true);
		});
	});

	describe('Réunion avec la facture établie par un autre outil (0.32.0)', () => {
		it('la case cochée, le bouton relit les prix ; la facture part au prix de la date, avec son bloc', async () => {
			createInvoiceMock.mockResolvedValue({ id: 9 });
			const r = await monter();
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			await fireEvent.click(r.getByTestId('invoice-external'));
			for (const [sel, v] of [
				['#invoice-external-number', 'EXT-1'],
				['#invoice-external-total', '1050.00'],
				['#invoice-external-vat', '0.00'],
			]) {
				await fireEvent.input(r.container.querySelector(sel)!, { target: { value: v } });
			}
			const avant = prixDesLignes(r.container);
			await dater(r.container, '2027-01-15');
			await cliquer(r);
			const apres = prixDesLignes(r.container);
			expect(apres).not.toEqual(avant);
			await soumettre(r.form);
			const envoi = createInvoiceMock.mock.calls[0][0] as { external?: unknown; lines: { unitPrice: string }[] };
			expect(envoi.external).toBeTruthy();
			expect(envoi.lines.some((l) => l.unitPrice === apres[0])).toBe(true);
		});
	});

	describe('AC-1 (l) : issue inconnue (75-2)', () => {
		it('le bouton est inactif sous unknownOutcome, sans indicateur, et se réactive à « reprendre la saisie »', async () => {
			createInvoiceMock.mockRejectedValueOnce({ code: 'GATEWAY_TIMEOUT', status: 504, message: 'délai' });
			const r = await monter();
			await pickFirstProduct(r.container, r.getByText, NOMS[501]);
			expect(gele(boutonDe(r))).toBe(false);
			await soumettre(r.form);
			expect(r.getByTestId('invoice-unknown-outcome')).toBeTruthy();
			expect(gele(boutonDe(r))).toBe(true);
			expect(indicateurDe(r)).toBeNull();
			await fireEvent.click(r.getByTestId('invoice-resume-entry'));
			await settle();
			expect(gele(boutonDe(r))).toBe(false);
		});
	});
});
