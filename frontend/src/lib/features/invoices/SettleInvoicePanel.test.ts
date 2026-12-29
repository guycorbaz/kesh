/**
 * Le panneau de règlement, au centime — Story 25-4-c3-b (#476) ; dans la page depuis la Story 116-4a (#2277).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { tick } from 'svelte';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

// Story 36-18a (validation P2, V2-1) — le mock interpole, comme celui de
// `SupplierInvoiceForm.test.ts` : sans quoi `{ $max }` resterait invisible (M15).
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback,
}));
// Story 116-4a (AC-11) — la garde de départ : les rappels de `beforeNavigate`, gardés.
const nav = vi.hoisted(() => ({ before: [] as ((n: unknown) => void)[] }));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(),
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: { isAuthenticated: true } }));

import SettleInvoicePanel from './SettleInvoicePanel.svelte';
import SettleInvoicePanelHost from './SettleInvoicePanelHost.test.svelte';
import { champCompte, choisirCompte, comptesProposes, reglerParCompte } from './settle-panel.test-helper';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

const banque = {
	id: 1,
	bankName: 'Banque',
	description: null,
	iban: 'CH00',
	qrIban: null,
	isPrimary: true,
	journalAccountId: 10,
	version: 1,
	archived: false,
} as unknown as BankAccountSummary;
const CAISSE = {
	id: 1000,
	number: '1000',
	name: 'Caisse',
	accountType: 'Asset',
	active: true,
	postable: true,
	role: null,
} as unknown as AccountResponse;

const SCALE = 'Le montant ne peut avoir plus de deux décimales';
const OVER = 'Le montant dépasse ce qui reste dû sur cette facture';
const POSITIVE = 'Le montant doit être supérieur à zéro';
const AVANT_FACTURE = 'La date de règlement ne peut être antérieure à la date de facture';
const AMBIGU =
	"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'250 pour mille deux cent cinquante, ou 1.25 pour un franc vingt-cinq.";
const ILLISIBLE_2 =
	"Montant illisible : chiffres, apostrophe des milliers (1'250), point ou virgule décimale, 2 décimales au plus.";

afterEach(() => {
	cleanup();
	nav.before.length = 0;
	resetUnsavedChangesForTests();
});

const champ = (id: string) => document.getElementById(id) as HTMLInputElement;
const texte = (id: string) => document.getElementById(id)?.textContent?.trim() ?? null;
const confirmer = () => document.querySelector<HTMLButtonElement>('[data-testid="settle-confirm"]')!;
/** Tous les messages sous un champ. */
const messages = () =>
	['settle-type', 'settle-bank', 'settle-account', 'settle-amount', 'settle-date']
		.map((id) => texte(`${id}-error`))
		.filter((t) => t !== null);

function ouvrir(amountDue: string, props: Record<string, unknown> = {}) {
	const onConfirm = vi.fn();
	const onclose = vi.fn();
	const r = render(SettleInvoicePanel, {
		onclose,
		invoiceDate: '2026-01-01',
		amountDue,
		accounts: [],
		bankAccounts: [banque],
		onConfirm,
		...props,
	});
	return { ...r, onConfirm, onclose, input: () => champ('settle-amount') };
}

async function saisir(input: HTMLInputElement, v: string) {
	await fireEvent.input(input, { target: { value: v } });
}

/** L'action, puis le refus attendu : sous son champ seul, focus à ce champ, rien d'envoyé. */
async function refuse(
	r: { onConfirm: ReturnType<typeof vi.fn> },
	id: string,
	message: string,
) {
	await fireEvent.click(confirmer());
	await waitFor(() => expect(texte(`${id}-error`)).toBe(message));
	expect(messages()).toEqual([message]);
	expect(champ(id).getAttribute('aria-describedby')?.split(' ')).toContain(`${id}-error`);
	await waitFor(() => expect(document.activeElement).toBe(champ(id)));
	expect(r.onConfirm).not.toHaveBeenCalled();
}

describe('SettleInvoicePanel — dans la page (116-4a, #2277)', () => {
	it('un panneau titré, non une fenêtre ; le focus va au premier champ (AC-1)', async () => {
		const { getByTestId } = ouvrir('100.00');
		expect(document.querySelector('[role="dialog"]')).toBeNull();
		expect(getByTestId('settle-panel').querySelector('h2')?.textContent).toBe('Enregistrer un règlement');
		await waitFor(() => expect(document.activeElement).toBe(champ('settle-type')));
	});

	// MUTATION : jugement à la frappe.
	it('à l’ouverture et au changement de mode, aucun message, bouton actif (AC-3)', async () => {
		ouvrir('100.00', { accounts: [CAISSE], bankAccounts: [] });
		await tick();
		expect(messages()).toEqual([]);
		expect(confirmer().disabled).toBe(false);
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		await saisir(champ('settle-amount'), '1.250');
		await saisir(champ('settle-date'), '');
		expect(messages()).toEqual([]);
		expect(confirmer().disabled).toBe(false);
	});

	// MUTATION : l'ordre des refus changé (date, montant, compte) ; message sous un autre champ.
	it('un refus à la fois, dans l’ordre date, montant, compte (AC-4)', async () => {
		const r = ouvrir('100.00', { accounts: [CAISSE] });
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		await saisir(champ('settle-amount'), '');
		await saisir(champ('settle-date'), '');
		await refuse(r, 'settle-date', 'Date de règlement obligatoire');
		await saisir(champ('settle-date'), '2025-12-31');
		await refuse(r, 'settle-date', AVANT_FACTURE);
		await saisir(champ('settle-date'), '2026-01-02');
		await refuse(r, 'settle-amount', POSITIVE);
		await saisir(champ('settle-amount'), '40');
		await refuse(r, 'settle-account', 'Choisissez un compte');
		await choisirCompte();
		await fireEvent.click(confirmer());
		expect(r.onConfirm).toHaveBeenCalledExactlyOnceWith({
			settlementType: 'internal_account',
			bankAccountId: undefined,
			accountId: 1000,
			amount: expect.stringMatching(/^40(\.00)?$/),
			settledOn: '2026-01-02',
		});
	});

	it('aucun compte bancaire : le refus est sous ce champ, et part au changement de mode', async () => {
		const r = ouvrir('100.00', { accounts: [CAISSE], bankAccounts: [] });
		await refuse(r, 'settle-bank', 'Choisissez un compte bancaire');
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		await waitFor(() => expect(messages()).toEqual([]));
		await fireEvent.change(champ('settle-type'), { target: { value: 'bank_transfer' } });
		await tick();
		expect(messages()).toEqual([]);
	});

	// MUTATION : message gardé après correction ; message effacé à la sortie du champ.
	it('le message part dès que la valeur change, non à la sortie du champ (D3)', async () => {
		const r = ouvrir('100.00');
		await saisir(champ('settle-amount'), '1.250');
		await refuse(r, 'settle-amount', AMBIGU);
		expect(champ('settle-amount').getAttribute('aria-invalid')).toBe('true');
		await fireEvent.blur(champ('settle-amount'));
		await saisir(champ('settle-date'), '2026-01-03');
		expect(messages()).toEqual([AMBIGU]);
		await saisir(champ('settle-amount'), '1.25');
		await waitFor(() => expect(messages()).toEqual([]));
		expect(champ('settle-amount').getAttribute('aria-invalid')).toBeNull();
	});

	it('le reste dû proposé a sa forme, et part tel quel ; à la sortie du champ aussi (AC-5)', async () => {
		const { onConfirm } = ouvrir('1250.0000');
		expect(champ('settle-amount').value).toBe('1’250.00');
		expect(champ('settle-amount').className).toContain('text-right');
		await fireEvent.click(confirmer());
		expect(onConfirm).toHaveBeenLastCalledWith(expect.objectContaining({ amount: '1250.00' }));
		await saisir(champ('settle-amount'), '1200');
		await fireEvent.blur(champ('settle-amount'));
		expect(champ('settle-amount').value).toBe('1’200.00');
		await fireEvent.click(confirmer());
		expect(onConfirm).toHaveBeenLastCalledWith(expect.objectContaining({ amount: '1200.00' }));
	});

	it('*Compte* se cherche par numéro ou par nom ; Échap ferme la liste, non le panneau (AC-6, T2)', async () => {
		const POSTE = { ...CAISSE, id: 1010, number: '1010', name: 'Poste' } as AccountResponse;
		const { onclose } = ouvrir('100.00', { accounts: [CAISSE, POSTE] });
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		expect(await comptesProposes()).toEqual(['1000', '1010']);
		await fireEvent.input(champCompte()!, { target: { value: 'post' } });
		expect(document.querySelectorAll('[role="option"]')).toHaveLength(1);
		await fireEvent.keyDown(champCompte()!, { key: 'Escape' });
		expect(document.querySelector('[role="option"]')).toBeNull();
		expect(onclose).not.toHaveBeenCalled();
		await fireEvent.keyDown(champCompte()!, { key: 'Escape' });
		expect(onclose).toHaveBeenCalledTimes(1);
	});

	it('*Annuler* puis l’action, à droite (AC-7) ; Entrée n’envoie rien (D3)', async () => {
		const { getByTestId, onConfirm, onclose } = ouvrir('100.00');
		const boutons = [...getByTestId('settle-panel').querySelectorAll('button')];
		expect(boutons.map((b) => b.textContent?.trim())).toEqual(['Annuler', 'Enregistrer le règlement']);
		expect(boutons.every((b) => b.type === 'button')).toBe(true);
		expect(document.querySelector('form')).toBeNull();
		await fireEvent.keyDown(champ('settle-amount'), { key: 'Enter' });
		expect(onConfirm).not.toHaveBeenCalled();
		await fireEvent.click(boutons[0]);
		expect(onclose).toHaveBeenCalledTimes(1);
	});

	// MUTATION : Échap ou *Annuler* pendant l'envoi ; second clic admis.
	it('pendant l’envoi : « Enregistrement… », rien ne ferme ni ne renvoie (AC-7)', async () => {
		const onclose = vi.fn();
		const onConfirm = vi.fn();
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [],
			bankAccounts: [banque],
			onclose,
			onConfirm,
		});
		await waitFor(() => expect(champ('settle-bank').value).toBe('1'));
		// Deux clics avant tout rendu : la garde lit l'envoi, non le seul `disabled`.
		confirmer().click();
		confirmer().click();
		await waitFor(() => expect(confirmer().textContent?.trim()).toBe('Enregistrement…'));
		expect(confirmer().disabled).toBe(true);
		await fireEvent.keyDown(champ('settle-amount'), { key: 'Escape' });
		getByTestId('settle-cancel').click();
		expect(onclose).not.toHaveBeenCalled();
		expect(onConfirm).toHaveBeenCalledTimes(1);
	});

	// MUTATION : focus non rendu au bouton ; saisie remise à zéro au refus.
	it('refus du serveur : l’avis en tête, une fois, saisie gardée, focus au bouton ; parti à l’envoi suivant (AC-10)', async () => {
		const { getByTestId, queryByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [],
			bankAccounts: [banque],
		});
		await waitFor(() => expect(document.activeElement).toBe(champ('settle-type')));
		await saisir(champ('settle-amount'), '40.00');
		await fireEvent.click(confirmer());
		await waitFor(() => expect(confirmer().disabled).toBe(true));
		(document.activeElement as HTMLElement).blur();
		await fireEvent.click(getByTestId('host-refuse'));
		const avis = await waitFor(() => getByTestId('settle-error'));
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.compareDocumentPosition(champ('settle-type')) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(document.body.textContent?.split('Refus du serveur')).toHaveLength(2);
		expect(champ('settle-amount').value).toBe('40.00');
		await waitFor(() => expect(document.activeElement).toBe(confirmer()));
		await fireEvent.click(confirmer());
		await waitFor(() => expect(queryByTestId('settle-error')).toBeNull());
	});

	// Revue P1, LOW 2. MUTATIONS : l'avis masqué seulement ; jugé contre la valeur envoyée, non contre celle au refus.
	it('refus du serveur : effacé dès qu’un champ change, il ne reparaît pas ; un champ changé pendant l’envoi ne le cache pas', async () => {
		const { getByTestId, queryByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [],
			bankAccounts: [banque],
		});
		await saisir(champ('settle-amount'), '40.00');
		await fireEvent.click(confirmer());
		await saisir(champ('settle-amount'), '45.00');
		await fireEvent.click(getByTestId('host-refuse'));
		await waitFor(() => getByTestId('settle-error'));
		await saisir(champ('settle-amount'), '0');
		await waitFor(() => expect(queryByTestId('settle-error')).toBeNull());
		await fireEvent.click(confirmer());
		await waitFor(() => expect(messages()).toEqual([POSITIVE]));
		await saisir(champ('settle-amount'), '45.00');
		await waitFor(() => expect(messages()).toEqual([]));
		expect(queryByTestId('settle-error')).toBeNull();
	});

	it('un compte choisi qui quitte la liste est remis à vide, jamais remplacé (D5)', async () => {
		const POSTE = { ...CAISSE, id: 1010, number: '1010', name: 'Poste' } as AccountResponse;
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [CAISSE, POSTE],
			bankAccounts: [banque],
		});
		await fireEvent.click(getByTestId('host-load-accounts'));
		await reglerParCompte('1000');
		expect(champCompte()!.value).toBe('1000 — Caisse');
		await fireEvent.click(getByTestId('host-drop-accounts'));
		await waitFor(() => expect(champCompte()!.value).toBe(''));
		await fireEvent.click(getByTestId('host-load-accounts'));
		await tick();
		expect(champCompte()!.value).toBe('');
		await fireEvent.click(confirmer());
		await waitFor(() => expect(messages()).toEqual(['Choisissez un compte']));
	});
});

// Story 116-4a (AC-11, D6) — quitter la page avec une saisie, ou pendant l'envoi.
describe('SettleInvoicePanel — la garde de départ (116-4a)', () => {
	/** Un départ par un lien : retenu, ou non. */
	function partir(): boolean {
		const cancel = vi.fn();
		for (const fn of nav.before) {
			fn({ type: 'link', to: { url: new URL('http://localhost/contacts') }, cancel });
		}
		return cancel.mock.calls.length > 0;
	}

	// MUTATION : garde retirée ; montant comparé au reste dû relu.
	it('saisie intacte : rien n’est retenu, relecture et présélection tardive comprises', async () => {
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [],
			bankAccounts: [],
			lateBankAccounts: [banque],
			amountDue: '1250.0000',
			rereadDue: '30.00',
		});
		await tick();
		expect(nav.before).toHaveLength(1);
		expect(partir()).toBe(false);
		await fireEvent.click(getByTestId('host-load-banks'));
		await waitFor(() => expect(champ('settle-bank').value).toBe('1'));
		await fireEvent.click(getByTestId('host-reread'));
		await fireEvent.focus(champ('settle-amount'));
		await fireEvent.blur(champ('settle-amount'));
		expect(partir()).toBe(false);
	});

	it.each([
		['le montant', () => saisir(champ('settle-amount'), '40')],
		['la date', () => saisir(champ('settle-date'), '2026-01-03')],
		['le mode', () => fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } })],
		['le compte bancaire', () => fireEvent.change(champ('settle-bank'), { target: { value: '2' } })],
	])('%s changé : le départ est retenu ; panneau fermé, il ne l’est plus', async (_nom, changer) => {
		const { unmount } = ouvrir('100.00', { bankAccounts: [banque, { ...banque, id: 2, isPrimary: false }] });
		await waitFor(() => expect(champ('settle-bank').value).toBe('1'));
		await changer();
		expect(partir()).toBe(true);
		unmount();
		expect(partir()).toBe(false);
	});

	// MUTATION : départ pendant l'envoi non retenu.
	it('pendant l’envoi, saisie intacte : le départ est retenu', async () => {
		ouvrir('100.00', { submitting: true });
		await tick();
		expect(partir()).toBe(true);
	});
});

describe('SettleInvoicePanel — le reste dû au centime', () => {
	it('le 10.01 pré-rempli sur un reste brut de 10.0050 est accepté (mutation : comparaison au brut)', async () => {
		const { input, onConfirm } = ouvrir('10.0050');
		await waitFor(() => expect(input().value).toBe('10.01'));
		await fireEvent.click(confirmer());
		expect(messages()).toEqual([]);
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '10.01' }));
	});

	// Story 36-18a (C-36-18-5) — « 10.008 » et « 10.000 » sont AMBIGUS (dix francs, ou
	// dix mille ?), « 1e-3 » illisible ; le refus d'échelle se constate sur « 10.0081 », et la
	// règle des zéros de fin (#476) sur « 10.0100 » et « 1250.0000 » (tests suivants).
	it.each([
		['10.02', OVER],
		['10.0081', SCALE],
		['10.008', AMBIGU],
		['10.000', AMBIGU],
		['1e-3', ILLISIBLE_2],
	])('« %s » sur 10.0050 est refusé, à l’envoi (mutation : contrôle d’échelle retiré)', async (raw, message) => {
		const r = ouvrir('10.0050');
		await saisir(r.input(), raw);
		expect(messages()).toEqual([]);
		await refuse(r, 'settle-amount', message);
		// La sortie du champ n'y change rien : le refus porte sur ce qui est écrit.
		await fireEvent.blur(r.input());
		expect(r.input().value).toBe(raw);
	});

	it.each([
		['10.0100', '10.0100'],
		['2000', '1250.0000'],
	])('reste dû %s, « %s » : zéros de fin non comptés, envoyé tel quel (#476, mutation M16)', async (du, raw) => {
		const { input, onConfirm } = ouvrir(du);
		await saisir(input(), raw);
		await fireEvent.click(confirmer());
		expect(messages()).toEqual([]);
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: raw }));
	});

	it('10.00 sur un reste brut de 10.004 est accepté (arrondi au-dessous du brut)', async () => {
		const { input, onConfirm } = ouvrir('10.004');
		await waitFor(() => expect(input().value).toBe('10.00'));
		await fireEvent.click(confirmer());
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '10.00' }));
	});
});

// Story 36-18a (#1174 ; D3, D8 ; AC5, AC6) — le montant d'un règlement se lit comme celui
// d'une écriture : « 1.250 » refusé comme ambigu, « 1'250 » et « 1,25 » acceptés.
describe('SettleInvoicePanel — le montant « 1.250 » (Story 36-18a, #1174)', () => {
	it.each([
		['1.250', AMBIGU],
		["12'34", ILLISIBLE_2],
		['10.01000', ILLISIBLE_2],
		['0', POSITIVE],
		['   ', POSITIVE],
	])('« %s » sur 2000 : refusé, le champ marqué (M13, M15, AC6)', async (raw, message) => {
		const r = ouvrir('2000');
		await saisir(r.input(), raw);
		await refuse(r, 'settle-amount', message);
		expect(r.input().getAttribute('aria-invalid')).toBe('true');
	});

	it.each([
		['1.25', '1.25'],
		['1250', '1250'],
		["1'250.50", '1250.50'],
		["1'250", '1250'],
		['1’250', '1250'],
		['1,25', '1.25'],
		['0.50', '0.50'],
		['  1250  ', '1250'],
	])('« %s » : aucun message, envoyé %s (AC6, M14, M17)', async (raw, sent) => {
		const { input, onConfirm } = ouvrir('2000');
		await saisir(input(), raw);
		await fireEvent.click(confirmer());
		expect(messages()).toEqual([]);
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: sent }));
	});
});

// Story 15-6b (#474, AC8, AC9 ; test 18) — le compte débiteurs n'est pas une contrepartie.
describe('SettleInvoicePanel — la contrepartie n’est pas le compte débiteurs', () => {
	const DEBITEURS = {
		id: 1100,
		number: '1100',
		name: 'Débiteurs',
		accountType: 'Asset',
		active: true,
		postable: true,
		role: 'Receivable',
	} as unknown as AccountResponse;
	function compte(id: number, journalAccountId: number | null, isPrimary = false) {
		return {
			...banque,
			id,
			bankName: `Banque ${id}`,
			isPrimary,
			journalAccountId,
		} as BankAccountSummary;
	}
	const EMPTY =
		'Aucun compte bancaire utilisable : le seul compte lié est le compte débiteurs de cette facture. Reliez un compte bancaire à son propre compte de banque, ou réglez par un compte interne.';

	const monter = (accounts: AccountResponse[], bankAccounts: BankAccountSummary[], errorMsg = '') =>
		ouvrir('100.00', { accounts, bankAccounts, errorMsg });
	const optionsBanque = () =>
		Array.from((champ('settle-bank') as unknown as HTMLSelectElement).options).map((o) => o.value);

	// Story 26-2b (#622, AC9, site D6) — l'option nomme le compte décrit.
	it('l’option du compte bancaire porte sa description, et garde « banque — IBAN » sans', async () => {
		monter([CAISSE], [{ ...compte(2, 1020, true), description: 'Personnel' }, compte(3, 1021)]);
		const labels = () =>
			Array.from((champ('settle-bank') as unknown as HTMLSelectElement).options).map(
				(o) => o.textContent?.trim() ?? '',
			);
		await waitFor(() => expect(labels()).toContain('Banque 2 — Personnel — CH00'));
		expect(labels()).toContain('Banque 3 — CH00');
	});

	it('1100, inactif, non imputable ou en devise : absents de *Compte* (AC-6 ; mutation : filtre retiré)', async () => {
		const autre = (n: number, p: object) =>
			({ ...CAISSE, id: n, number: String(n), ...p }) as unknown as AccountResponse;
		monter(
			[
				CAISSE,
				DEBITEURS,
				autre(1030, { active: false }),
				autre(9000, { postable: false }),
				autre(1025, { currency: 'EUR' }),
			],
			[],
		);
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		expect(await comptesProposes()).toEqual(['1000']);
	});

	it('un compte bancaire lié au 1100 est absent, et la présélection tombe sur un autre', async () => {
		monter([CAISSE, DEBITEURS], [compte(1, 1100, true), compte(2, 1020)]);
		await waitFor(() => expect(optionsBanque()).toEqual(['2']));
		expect(champ('settle-bank').value).toBe('2');
	});

	// Story 34-11a2 (#972, C-e341-32, M7) — un client ne paie pas sur la carte du titulaire.
	it('une carte de crédit n’est pas proposée au règlement client, sans accuser le compte débiteurs (mutation M7 : filtre des cartes retiré)', async () => {
		const carte = {
			...compte(3, 2030),
			accountKind: 'credit_card',
			iban: null,
			cardLast4: '4821',
		} as BankAccountSummary;
		monter([CAISSE, DEBITEURS], [compte(2, 1020, true), carte]);
		await waitFor(() => expect(optionsBanque()).toEqual(['2']));
		cleanup();
		monter([CAISSE, DEBITEURS], [carte]);
		await waitFor(() => expect(optionsBanque()).toEqual([]));
		expect(document.body.textContent).not.toContain(EMPTY);
	});

	// Story 38-11d (revue P1, M2) — une facture client ne se règle pas sur un solde PayPal
	// par cet écran (son encaissement se rattache par la page PayPal).
	it('un compte de prestataire (PayPal) n’est pas proposé au règlement client (mutation : filtre retiré)', async () => {
		const paypal = {
			...compte(3, 1031),
			iban: null,
			provider: 'paypal',
			paypal: { account: 'PayPal www', feeAccountId: null },
		} as BankAccountSummary;
		monter([CAISSE, DEBITEURS], [compte(2, 1020, true), paypal]);
		await waitFor(() => expect(optionsBanque()).toEqual(['2']));
	});

	// Story 40-7d (AC-1) — de même un compte Stripe ou Wise (`withoutProviders`).
	it.each(['stripe', 'wise'] as const)('un compte %s n’est pas proposé au règlement client', async (provider) => {
		const autre = {
			...compte(3, 1031),
			iban: null,
			provider,
			stripe: provider === 'stripe' ? { account: 'Stripe boutique', feeAccountId: null, payoutBankAccountId: null } : null,
		} as BankAccountSummary;
		monter([CAISSE, DEBITEURS], [compte(2, 1020, true), autre]);
		await waitFor(() => expect(optionsBanque()).toEqual(['2']));
	});

	it('`accounts` arrivé APRÈS l’ouverture ne réinitialise pas la saisie (mutation : présélection qui remet la saisie à zéro)', async () => {
		// Hôte qui passe les props une à une (cf. son en-tête : `rerender` les changerait toutes).
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(1, 1100, true), compte(2, 1020)],
		});
		await waitFor(() => expect(champ('settle-amount').value).toBe('100.00'));
		await waitFor(() => expect(champ('settle-bank').value).toBe('1'));
		await saisir(champ('settle-amount'), '40.00');
		await fireEvent.click(getByTestId('host-load-accounts'));
		await waitFor(() => expect(optionsBanque()).toEqual(['2']));
		expect(champ('settle-bank').value).toBe('2');
		expect(champ('settle-amount').value).toBe('40.00');
	});

	// Revue de code P1 (finding L6) — les ids se calculent AVANT le filtre
	// `active && postable` : un 1100 devenu non imputable écarte toujours la
	// banque qui y est liée.
	it('1100 non imputable : la banque qui y est liée reste absente (mutation : ids calculés après le filtre `active && postable`)', async () => {
		monter(
			[CAISSE, { ...DEBITEURS, postable: false } as AccountResponse],
			[compte(1, 1100, true), compte(2, 1020)],
		);
		await waitFor(() => expect(optionsBanque()).toEqual(['2']));
	});

	// Revue de code P1 (finding L7) — la réouverture repart du reste dû et de la
	// présélection DANS la liste filtrée.
	it('réouverture : saisie réinitialisée, présélection refaite dans la liste filtrée', async () => {
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(1, 1100, true), compte(2, 1020), compte(3, 1030)],
		});
		await fireEvent.click(getByTestId('host-load-accounts'));
		await waitFor(() => expect(optionsBanque()).toEqual(['2', '3']));
		await waitFor(() => expect(champ('settle-bank').value).toBe('2'));
		await fireEvent.change(champ('settle-bank'), { target: { value: '3' } });
		await saisir(champ('settle-amount'), '40.00');
		expect(champ('settle-bank').value).toBe('3');

		await fireEvent.click(getByTestId('host-toggle-open')); // fermer
		await fireEvent.click(getByTestId('host-toggle-open')); // rouvrir
		await waitFor(() => expect(champ('settle-amount').value).toBe('100.00'));
		await waitFor(() => expect(champ('settle-bank').value).toBe('2'));
	});

	// Revue de code P1 (finding L7) — un choix de l'utilisateur, encore éligible,
	// survit à l'arrivée tardive de `accounts`.
	it('un choix de l’utilisateur encore éligible survit à l’arrivée tardive de `accounts`', async () => {
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(1, 1100, true), compte(2, 1020), compte(3, 1030)],
		});
		await waitFor(() => expect(champ('settle-bank').value).toBe('1'));
		await fireEvent.change(champ('settle-bank'), { target: { value: '3' } });
		await fireEvent.click(getByTestId('host-load-accounts'));
		await waitFor(() => expect(optionsBanque()).toEqual(['2', '3']));
		expect(champ('settle-bank').value).toBe('3');
	});

	// Story 118-7 (revue de code P2, M1) — une relecture de la facture, panneau ouvert.
	// MUTATION : réinitialisation à la relecture.
	it('la facture relue, panneau ouvert : montant, date, mode et compte restent (118-7, M20)', async () => {
		const onConfirm = vi.fn();
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(2, 1020, true)],
			rereadDue: '30.00',
			onConfirm,
		});
		await fireEvent.click(getByTestId('host-load-accounts'));
		await saisir(champ('settle-amount'), '40.00');
		await saisir(champ('settle-date'), '2026-02-03');
		await reglerParCompte();

		await fireEvent.click(getByTestId('host-reread'));
		// La borne suit le reste dû relu : 40.00 dépasse désormais 30.00.
		await fireEvent.click(confirmer());
		await waitFor(() => expect(messages()).toEqual([OVER]));
		expect(onConfirm).not.toHaveBeenCalled();
		expect(champ('settle-amount').value).toBe('40.00');
		expect(champ('settle-date').value).toBe('2026-02-03');
		expect(champ('settle-type').value).toBe('internal_account');
		expect(champCompte()!.value).toBe('1000 — Caisse');
	});

	it('ouvert sans reste dû connu : la relecture ne remplit ni n’efface le montant (118-7, M20)', async () => {
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [],
			bankAccounts: [compte(2, 1020, true)],
			amountDue: null,
		});
		expect(champ('settle-amount').value).toBe('');
		await saisir(champ('settle-amount'), '40.00');
		await fireEvent.click(getByTestId('host-reread'));
		await new Promise((r) => setTimeout(r, 20));
		expect(champ('settle-amount').value).toBe('40.00');
	});

	it('le compte bancaire choisi disparaît de la liste : aucun autre ne le remplace (118-7, M21)', async () => {
		const onConfirm = vi.fn();
		const { getByTestId } = render(SettleInvoicePanelHost, {
			lateAccounts: [],
			bankAccounts: [compte(2, 1020, true), compte(3, 1030)],
			lateBankAccounts: [compte(2, 1020, true), compte(4, 1040)],
			onConfirm,
		});
		await waitFor(() => expect(champ('settle-bank').value).toBe('2'));
		await fireEvent.change(champ('settle-bank'), { target: { value: '3' } });
		await fireEvent.click(getByTestId('host-load-banks'));
		await waitFor(() => expect(optionsBanque()).toEqual(['2', '4']));
		expect(champ('settle-bank').value).toBe('');
		await fireEvent.click(confirmer());
		await waitFor(() => expect(messages()).toEqual(['Choisissez un compte bancaire']));
		expect(onConfirm).not.toHaveBeenCalled();

		// Rouvert, le panneau présélectionne de nouveau (M22).
		await fireEvent.click(getByTestId('host-toggle-open'));
		await fireEvent.click(getByTestId('host-toggle-open'));
		await waitFor(() => expect(champ('settle-bank').value).toBe('2'));
	});

	it('le seul compte bancaire lié au 1100 → le message de liste vide', async () => {
		const { findByText } = monter([CAISSE, DEBITEURS], [compte(1, 1100, true)]);
		expect(await findByText(EMPTY)).toBeTruthy();
	});

	it('aucun compte bancaire → PAS de message de liste vide (rien n’a été écarté)', async () => {
		const { queryByTestId } = monter([CAISSE, DEBITEURS], []);
		await waitFor(() => expect(champ('settle-bank')).not.toBeNull());
		expect(queryByTestId('settle-no-eligible-bank')).toBeNull();
	});
});

// Story v0174-correctifs-3 (#889, AC-3.6, site 2) — la date par défaut d'un règlement est
// celle du poste : à 00 h 30 le 5 novembre à Zurich, le 5.
describe('SettleInvoicePanel — date par défaut locale (#889)', () => {
	pinClock();
	it('le règlement est daté du 5 novembre', async () => {
		ouvrir('10.00');
		await waitFor(() => expect(champ('settle-date').value).toBe('2026-11-05'));
	});
});

// Story 67-1b (#401, AC 1, D9, D32) — les frais de rappel non encaissés élargissent la borne ;
// la part au-delà du reste dû est dite, avec son compte, et l'absence de compte avertie.
describe('SettleInvoicePanel — frais de rappel non encaissés (67-1b)', () => {
	const PRODUIT = {
		id: 77,
		companyId: 1,
		number: '3800',
		name: 'Frais de rappel',
		accountType: 'Revenue',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
	} as unknown as AccountResponse;
	const AVIS_PART = 'la part de frais sera refusée';

	const ouvrirFrais = (
		amountDue: string,
		unpaidReminderFees: string | null | undefined,
		feeIncomeAccountId: number | null | undefined,
		opts: Record<string, unknown> = {},
	) => ouvrir(amountDue, { unpaidReminderFees, feeIncomeAccountId, accounts: [PRODUIT], ...opts });

	// #2203 — le libellé du compte des frais se lit dans `labelAccounts` (la liste
	// complète, archivés compris) ; sans elle, dans `accounts`.
	it('compte des frais archivé, absent de `accounts`, présent dans `labelAccounts` : « numéro nom (archivé) » (mutation : prop ignorée)', async () => {
		const { input, findByTestId } = ouvrirFrais('100.00', '30.00', 77, {
			accounts: [],
			labelAccounts: [{ ...PRODUIT, active: false }],
		});
		await saisir(input(), '110.00');
		const part = (await findByTestId('settle-fee-part')).textContent ?? '';
		expect(part).toContain('3800 Frais de rappel');
		expect(part).toContain('(archivé)');
		expect(part).not.toContain('#77');
	});

	it('`labelAccounts` vide (liste complète non chargée) : le compte des frais actif se lit dans `accounts` (mutation : `labelAccounts ?? accounts`)', async () => {
		const { input, findByTestId } = ouvrirFrais('100.00', '30.00', 77, {
			labelAccounts: [],
		});
		await saisir(input(), '110.00');
		const part = (await findByTestId('settle-fee-part')).textContent ?? '';
		expect(part).toContain('3800 Frais de rappel');
		expect(part).not.toContain('#77');
	});

	it('borne exacte : reste dû + frais passe, un centime de plus est refusé (mutation : borne au reste dû seul)', async () => {
		const { input, onConfirm } = ouvrirFrais('100.00', '30.00', 77);
		await saisir(input(), '130.00');
		await fireEvent.click(confirmer());
		expect(messages()).toEqual([]);
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '130.00' }));
		await saisir(input(), '130.01');
		await fireEvent.click(confirmer());
		await waitFor(() => expect(messages()).toEqual([OVER]));
		expect(onConfirm).toHaveBeenCalledTimes(1);
	});

	it('le montant proposé reste le reste dû, jamais reste dû + frais (D9)', async () => {
		const { input } = ouvrirFrais('100.00', '30.00', 77);
		await waitFor(() => expect(input().value).toBe('100.00'));
	});

	it('`unpaidReminderFees` absent : la borne reste le reste dû, aucune ligne de frais', async () => {
		const r = ouvrirFrais('100.00', undefined, 77);
		expect(r.queryByTestId('settle-unpaid-fees')).toBeNull();
		await saisir(r.input(), '100.01');
		await refuse(r, 'settle-amount', OVER);
	});

	it('la ligne des frais non encaissés n’apparaît qu’avec des frais (AC 8 b)', async () => {
		const avec = ouvrirFrais('100.00', '30.00', 77);
		expect(avec.getByTestId('settle-unpaid-fees').textContent).toContain('30.00');
		cleanup();
		const sans = ouvrirFrais('100.00', '0.00', 77);
		expect(sans.queryByTestId('settle-unpaid-fees')).toBeNull();
	});

	it('compte désigné : la part portée au produit et le compte qui la reçoit', async () => {
		const { input, findByTestId, queryByTestId } = ouvrirFrais('100.00', '30.00', 77);
		await saisir(input(), '112.50');
		const part = await findByTestId('settle-fee-part');
		expect(part.textContent).toContain('12.50');
		expect(part.textContent).toContain('3800 Frais de rappel');
		expect(queryByTestId('settle-fee-account-missing')).toBeNull();
	});

	it('montant égal au reste dû : rien n’est dit des frais', async () => {
		const { input, queryByTestId } = ouvrirFrais('100.00', '30.00', null);
		await saisir(input(), '100.00');
		expect(queryByTestId('settle-fee-part')).toBeNull();
		expect(queryByTestId('settle-fee-account-missing')).toBeNull();
	});

	it('compte non désigné, Administrateur : avis avec le lien, Enregistrer actif (mutation : avis conditionné à montant ≤ reste dû)', async () => {
		const { input, findByTestId, getByTestId, queryByTestId } = ouvrirFrais('100.00', '30.00', null, {
			isAdmin: true,
		});
		await saisir(input(), '110.00');
		const avis = await findByTestId('settle-fee-account-missing');
		expect(avis.textContent).toContain(AVIS_PART);
		const lien = getByTestId('settle-fee-account-missing-link') as HTMLAnchorElement;
		expect(lien.getAttribute('href')).toBe('/settings/dunning');
		expect(queryByTestId('settle-fee-account-missing-ask-admin')).toBeNull();
		expect(confirmer().disabled).toBe(false);
		// L'avis disparaît quand le montant redescend au reste dû.
		await saisir(input(), '100.00');
		await waitFor(() => expect(queryByTestId('settle-fee-account-missing')).toBeNull());
	});

	it('compte non désigné, Comptable : la phrase, sans lien', async () => {
		const { input, findByTestId, queryByTestId } = ouvrirFrais('100.00', '30.00', null);
		await saisir(input(), '110.00');
		expect((await findByTestId('settle-fee-account-missing-ask-admin')).textContent).toContain(
			'Paramètres → Rappels débiteurs',
		);
		expect(queryByTestId('settle-fee-account-missing-link')).toBeNull();
	});

	it('réglages non lus : aucun avis, la part seule (le serveur tranche)', async () => {
		const { input, findByTestId, queryByTestId } = ouvrirFrais('100.00', '30.00', undefined);
		await saisir(input(), '110.00');
		expect((await findByTestId('settle-fee-part')).textContent).toContain('10.00');
		expect(queryByTestId('settle-fee-account-missing')).toBeNull();
	});
});

// Story 116-1 (#223, AC-10) — un loyer se règle jusqu'à un mois avant la date de sa facture.
describe('SettleInvoicePanel — un loyer réglé d’avance', () => {
	const ouvrirAu = (settlementAllowedFrom: string | null) =>
		ouvrir('1500.00', { invoiceDate: '2027-01-01', settlementAllowedFrom });
	const AIDE = 'Un loyer peut être réglé dès le 01.12.2026, un mois avant la date de sa facture.';

	it('la borne, la phrase reliée au champ et le règlement au premier jour admis', async () => {
		const { getByTestId, onConfirm } = ouvrirAu('2026-12-01');
		expect(champ('settle-date').min).toBe('2026-12-01');
		expect(getByTestId('settle-rent-advance').textContent).toContain(AIDE);
		const decrits = champ('settle-date').getAttribute('aria-describedby')!.split(' ');
		expect(decrits.map((id) => texte(id)).join(' ')).toContain(AIDE);
		await saisir(champ('settle-date'), '2026-12-01');
		await fireEvent.click(confirmer());
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ settledOn: '2026-12-01' }));
	});

	it('un jour de trop : l’erreur nomme le premier jour admis', async () => {
		const r = ouvrirAu('2026-12-01');
		await saisir(champ('settle-date'), '2026-11-30');
		await refuse(r, 'settle-date', 'La date de règlement ne peut être antérieure au 01.12.2026.');
	});

	it('une facture ordinaire garde la date de la facture, sans phrase', async () => {
		const r = ouvrirAu(null);
		expect(champ('settle-date').min).toBe('2027-01-01');
		expect(r.queryByTestId('settle-rent-advance')).toBeNull();
		await saisir(champ('settle-date'), '2026-12-31');
		await refuse(r, 'settle-date', AVANT_FACTURE);
	});
});

// Story 120-3 (#2138) — les comptes n'ont pas pu être lus : le panneau le dit, sans bloquer.
describe('SettleInvoicePanel — comptes non lus (120-3, #2138)', () => {
	it('avis d’erreur et un seul *Réessayer* ; *Enregistrer* reste offert si la contrepartie est là', async () => {
		const onRetryLists = vi.fn();
		const { getByTestId, onConfirm } = ouvrir('100.00', { listsError: true, onRetryLists });
		expect(getByTestId('settle-lists-error').getAttribute('role')).toBe('alert');
		await fireEvent.click(getByTestId('settle-lists-retry'));
		expect(onRetryLists).toHaveBeenCalledTimes(1);
		await fireEvent.click(confirmer());
		expect(onConfirm).toHaveBeenCalledTimes(1);
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		expect(document.querySelector('[data-testid="account-retry"]')).toBeNull();
	});

	it('sans erreur : aucun avis, même sans aucun compte', () => {
		const { queryByTestId } = ouvrir('100.00', { bankAccounts: [] });
		expect(queryByTestId('settle-lists-error')).toBeNull();
	});
});
