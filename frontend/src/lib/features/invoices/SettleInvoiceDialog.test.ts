/**
 * Le dialogue de règlement, au centime — Story 25-4-c3-b (#476).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

// Story 36-18a (validation P2, V2-1) — le mock interpole, comme celui de
// `SupplierInvoiceForm.test.ts` : sans quoi `{ $max }` resterait invisible (M15).
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback,
}));

import SettleInvoiceDialog from './SettleInvoiceDialog.svelte';
import SettleInvoiceDialogHost from './SettleInvoiceDialogHost.test.svelte';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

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

const SCALE = 'Le montant ne peut avoir plus de deux décimales';
const OVER = 'Le montant dépasse ce qui reste dû sur cette facture';
const POSITIVE = 'Le montant doit être supérieur à zéro';
const AMBIGU =
	"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'250 pour mille deux cent cinquante, ou 1.25 pour un franc vingt-cinq.";
const ILLISIBLE_2 =
	"Montant illisible : chiffres, apostrophe des milliers (1'250), point ou virgule décimale, 2 décimales au plus.";

afterEach(() => cleanup());

function ouvrir(amountDue: string) {
	const onConfirm = vi.fn();
	const r = render(SettleInvoiceDialog, {
		open: true,
		onOpenChange: vi.fn(),
		invoiceDate: '2026-01-01',
		amountDue,
		accounts: [],
		bankAccounts: [banque],
		onConfirm,
	});
	const input = () => document.getElementById('settle-amount') as HTMLInputElement;
	return { ...r, onConfirm, input };
}

async function saisir(input: HTMLInputElement, v: string) {
	await fireEvent.input(input, { target: { value: v } });
}

describe('SettleInvoiceDialog — le reste dû au centime', () => {
	it('le 10.01 pré-rempli sur un reste brut de 10.0050 est accepté (mutation : comparaison au brut)', async () => {
		const { input, getByTestId, onConfirm, queryByText } = ouvrir('10.0050');
		await waitFor(() => expect(input().value).toBe('10.01'));
		expect(queryByText(OVER)).toBeNull();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '10.01' }));
	});

	it('10.02 reste un trop-perçu', async () => {
		const { input, findByText } = ouvrir('10.0050');
		await saisir(input(), '10.02');
		expect(await findByText(OVER)).toBeTruthy();
	});

	// Story 36-18a (C-36-18-5) — « 10.008 » et « 10.000 » sont désormais AMBIGUS (dix francs, ou
	// dix mille ?), « 1e-3 » illisible ; le refus d'échelle se constate sur « 10.0081 », et la
	// règle des zéros de fin (#476) sur « 10.0100 » et « 1250.0000 » (tests suivants).
	it('10.0081 est refusé pour ses décimales, pas accepté comme partiel (mutation : contrôle d’échelle retiré)', async () => {
		const { input, findByText, queryByText } = ouvrir('10.0050');
		await saisir(input(), '10.0081');
		expect(await findByText(SCALE)).toBeTruthy();
		expect(queryByText(OVER)).toBeNull();
	});

	it('« 10.008 » est ambigu, et non un refus d’échelle', async () => {
		const { input, findByText, queryByText } = ouvrir('10.0050');
		await saisir(input(), '10.008');
		expect(await findByText(AMBIGU)).toBeTruthy();
		expect(queryByText(SCALE)).toBeNull();
	});

	it('« 1e-3 » est illisible', async () => {
		const { input, findByText } = ouvrir('10.0050');
		await saisir(input(), '1e-3');
		expect(await findByText(ILLISIBLE_2)).toBeTruthy();
	});

	it('« 10.000 » est ambigu : Confirmer sans effet', async () => {
		const { input, getByTestId, findByText, onConfirm } = ouvrir('10.0050');
		await saisir(input(), '10.000');
		expect(await findByText(AMBIGU)).toBeTruthy();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it('« 10.0100 » sur un reste dû de 10.0100 : zéros de fin non comptés, envoyé tel quel (#476, mutation M16)', async () => {
		const { input, getByTestId, queryByText, onConfirm } = ouvrir('10.0100');
		await saisir(input(), '10.0100');
		expect(queryByText(SCALE)).toBeNull();
		expect(queryByText(OVER)).toBeNull();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '10.0100' }));
	});

	it('« 1250.0000 » sur un reste dû de 2000 : envoyé tel quel (#476, mutation M16)', async () => {
		const { input, getByTestId, queryByText, onConfirm } = ouvrir('2000');
		await saisir(input(), '1250.0000');
		expect(queryByText(SCALE)).toBeNull();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '1250.0000' }));
	});

	it('10.00 sur un reste brut de 10.004 est accepté (arrondi au-dessous du brut)', async () => {
		const { input, queryByText } = ouvrir('10.004');
		await waitFor(() => expect(input().value).toBe('10.00'));
		expect(queryByText(OVER)).toBeNull();
		expect(queryByText(SCALE)).toBeNull();
	});
});

// Story 36-18a (#1174 ; D3, D8 ; AC5, AC6) — le montant d'un règlement se lit comme celui
// d'une écriture : « 1.250 » refusé comme ambigu, « 1'250 » et « 1,25 » acceptés.
describe('SettleInvoiceDialog — le montant « 1.250 » (Story 36-18a, #1174)', () => {
	it('« 1.250 » : message ambigu, champ marqué et décrit par le bandeau, Confirmer sans effet (M13)', async () => {
		const { input, getByTestId, findByText, onConfirm } = ouvrir('2000');
		await saisir(input(), '1.250');
		const bandeau = await findByText(AMBIGU);
		expect(input().getAttribute('aria-invalid')).toBe('true');
		expect(input().getAttribute('aria-describedby')).toBe(bandeau.id);
		expect(bandeau.id).not.toBe('');
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it("« 1'250 » sur un reste dû de 2000 → amount 1250 (M14)", async () => {
		const { input, getByTestId, queryByText, onConfirm } = ouvrir('2000');
		await saisir(input(), "1'250");
		expect(queryByText(POSITIVE)).toBeNull();
		expect(input().getAttribute('aria-invalid')).not.toBe('true');
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '1250' }));
	});

	// Revue P1 (E4 = B2) : une date antérieure à la facture passe avant le montant ; le bandeau
	// dit la date, et le champ du montant, marqué, ne le nomme pas pour description.
	it('date antérieure + « 1.250 » : bandeau de date, montant marqué sans aria-describedby ; date corrigée, il le nomme (M23)', async () => {
		const { input, findByText } = ouvrir('2000');
		await saisir(input(), '1.250');
		const date = document.getElementById('settle-date') as HTMLInputElement;
		await fireEvent.input(date, { target: { value: '2025-12-31' } });
		await findByText('La date de règlement ne peut être antérieure à la date de facture');
		expect(input().getAttribute('aria-invalid')).toBe('true');
		expect(input().getAttribute('aria-describedby')).toBeNull();
		await fireEvent.input(date, { target: { value: '2026-01-02' } });
		const bandeau = await findByText(AMBIGU);
		expect(input().getAttribute('aria-describedby')).toBe(bandeau.id);
	});

	it('« 1,25 » → amount 1.25', async () => {
		const { input, getByTestId, onConfirm } = ouvrir('2000');
		await saisir(input(), '1,25');
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '1.25' }));
	});

	it('« 12’34 » : illisible, « 2 décimales au plus » (M15)', async () => {
		const { input, findByText } = ouvrir('2000');
		await saisir(input(), "12'34");
		expect(await findByText(ILLISIBLE_2)).toBeTruthy();
	});

	it('« 10.01000 » (cinq décimales, accepté avant la story) : illisible (AC6)', async () => {
		const { input, findByText } = ouvrir('2000');
		await saisir(input(), '10.01000');
		expect(await findByText(ILLISIBLE_2)).toBeTruthy();
	});

	it('« 0 » et le vide : « supérieur à zéro »', async () => {
		const { input, findByText } = ouvrir('2000');
		await saisir(input(), '0');
		expect(await findByText(POSITIVE)).toBeTruthy();
		await saisir(input(), '   ');
		expect(await findByText(POSITIVE)).toBeTruthy();
	});

	it('le pré-rempli (10.01 pour 10.0050) : aucun message', async () => {
		const { input, queryByText } = ouvrir('10.0050');
		await waitFor(() => expect(input().value).toBe('10.01'));
		expect(queryByText(AMBIGU)).toBeNull();
		expect(input().getAttribute('aria-invalid')).not.toBe('true');
	});

	it.each([
		['1.25', '1.25'],
		['1250', '1250'],
		["1'250.50", '1250.50'],
		['1’250', '1250'],
		['1,25', '1.25'],
		['0.50', '0.50'],
		['  1250  ', '1250'],
	])('« %s » : aucun message, envoyé %s (AC6, M17)', async (raw, sent) => {
		const { input, getByTestId, onConfirm, queryByText } = ouvrir('2000');
		await saisir(input(), raw);
		expect(queryByText(AMBIGU)).toBeNull();
		expect(queryByText(ILLISIBLE_2)).toBeNull();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: sent }));
	});
});

// Story 15-6b (#474, AC8, AC9 ; test 18) — le compte débiteurs n'est pas une contrepartie.
describe('SettleInvoiceDialog — la contrepartie n’est pas le compte débiteurs', () => {
	const DEBITEURS = {
		id: 1100,
		number: '1100',
		name: 'Débiteurs',
		accountType: 'Asset',
		active: true,
		postable: true,
		role: 'Receivable',
	} as unknown as AccountResponse;
	const CAISSE = {
		id: 1000,
		number: '1000',
		name: 'Caisse',
		accountType: 'Asset',
		active: true,
		postable: true,
		role: null,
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

	function monter(accounts: AccountResponse[], bankAccounts: BankAccountSummary[], errorMsg = '') {
		return render(SettleInvoiceDialog, {
			open: true,
			onOpenChange: vi.fn(),
			invoiceDate: '2026-01-01',
			amountDue: '100.00',
			accounts,
			bankAccounts,
			errorMsg,
			onConfirm: vi.fn(),
		});
	}
	const options = (testId: string) =>
		Array.from(
			(document.querySelector(`[data-testid="${testId}"]`) as HTMLSelectElement).options,
		).map((o) => o.value);

	// Story 26-2b (#622, AC9, site D6) — l'option nomme le compte décrit.
	it('l’option du compte bancaire porte sa description, et garde « banque — IBAN » sans', async () => {
		monter([CAISSE], [{ ...compte(2, 1020, true), description: 'Personnel' }, compte(3, 1021)]);
		const labels = () =>
			Array.from(
				(document.querySelector('[data-testid="settle-bank"]') as HTMLSelectElement).options,
			).map((o) => o.textContent?.trim() ?? '');
		await waitFor(() => expect(labels()).toContain('Banque 2 — Personnel — CH00'));
		expect(labels()).toContain('Banque 3 — CH00');
	});

	it('1100 (rôle Receivable) est absent du menu « Compte interne » (mutation : filtre retiré)', async () => {
		const { getByTestId } = monter([CAISSE, DEBITEURS], []);
		await fireEvent.change(getByTestId('settle-type'), { target: { value: 'internal_account' } });
		await waitFor(() => expect(options('settle-account')).toContain('1000'));
		expect(options('settle-account')).not.toContain('1100');
	});

	it('un compte bancaire lié au 1100 est absent, et la présélection tombe sur un autre', async () => {
		monter([CAISSE, DEBITEURS], [compte(1, 1100, true), compte(2, 1020)]);
		await waitFor(() => expect(options('settle-bank')).toEqual(['2']));
		expect((document.getElementById('settle-bank') as HTMLSelectElement).value).toBe('2');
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
		await waitFor(() => expect(options('settle-bank')).toEqual(['2']));
		cleanup();
		monter([CAISSE, DEBITEURS], [carte]);
		await waitFor(() => expect(options('settle-bank')).toEqual([]));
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
		await waitFor(() => expect(options('settle-bank')).toEqual(['2']));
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
		await waitFor(() => expect(options('settle-bank')).toEqual(['2']));
	});

	it('`accounts` arrivé APRÈS l’ouverture ne réinitialise pas la saisie (mutation : présélection dans l’effet de réinitialisation)', async () => {
		// Hôte qui passe les props une à une (cf. son en-tête : `rerender` les changerait toutes).
		const { getByTestId } = render(SettleInvoiceDialogHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(1, 1100, true), compte(2, 1020)],
		});
		const input = document.getElementById('settle-amount') as HTMLInputElement;
		await waitFor(() => expect(input.value).toBe('100.00'));
		await waitFor(() =>
			expect((document.getElementById('settle-bank') as HTMLSelectElement).value).toBe('1'),
		);
		await fireEvent.input(input, { target: { value: '40.00' } });
		await fireEvent.click(getByTestId('host-load-accounts'));
		await waitFor(() => expect(options('settle-bank')).toEqual(['2']));
		expect((document.getElementById('settle-bank') as HTMLSelectElement).value).toBe('2');
		expect((document.getElementById('settle-amount') as HTMLInputElement).value).toBe('40.00');
	});

	// Revue de code P1 (finding L6) — les ids se calculent AVANT le filtre
	// `active && postable` : un 1100 devenu non imputable écarte toujours la
	// banque qui y est liée.
	it('1100 non imputable : la banque qui y est liée reste absente (mutation : ids calculés après le filtre `active && postable`)', async () => {
		monter(
			[CAISSE, { ...DEBITEURS, postable: false } as AccountResponse],
			[compte(1, 1100, true), compte(2, 1020)],
		);
		await waitFor(() => expect(options('settle-bank')).toEqual(['2']));
	});

	// Revue de code P1 (finding L7) — la réouverture : la réinitialisation remet
	// le compte bancaire à `null`, puis l'effet distinct présélectionne DANS la
	// liste filtrée ; le montant revient au reste dû.
	it('réouverture : saisie réinitialisée, présélection refaite dans la liste filtrée', async () => {
		const { getByTestId } = render(SettleInvoiceDialogHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(1, 1100, true), compte(2, 1020), compte(3, 1030)],
		});
		await fireEvent.click(getByTestId('host-load-accounts'));
		const bank = () => document.getElementById('settle-bank') as HTMLSelectElement;
		const amount = () => document.getElementById('settle-amount') as HTMLInputElement;
		await waitFor(() => expect(options('settle-bank')).toEqual(['2', '3']));
		await waitFor(() => expect(bank().value).toBe('2'));
		await fireEvent.change(bank(), { target: { value: '3' } });
		await fireEvent.input(amount(), { target: { value: '40.00' } });
		expect(bank().value).toBe('3');

		await fireEvent.click(getByTestId('host-toggle-open')); // fermer
		await fireEvent.click(getByTestId('host-toggle-open')); // rouvrir
		await waitFor(() => expect(amount().value).toBe('100.00'));
		await waitFor(() => expect(bank().value).toBe('2'));
	});

	// Revue de code P1 (finding L7) — un choix de l'utilisateur, encore éligible,
	// survit à l'arrivée tardive de `accounts`.
	it('un choix de l’utilisateur encore éligible survit à l’arrivée tardive de `accounts`', async () => {
		const { getByTestId } = render(SettleInvoiceDialogHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(1, 1100, true), compte(2, 1020), compte(3, 1030)],
		});
		const bank = () => document.getElementById('settle-bank') as HTMLSelectElement;
		await waitFor(() => expect(bank().value).toBe('1'));
		await fireEvent.change(bank(), { target: { value: '3' } });
		await fireEvent.click(getByTestId('host-load-accounts'));
		await waitFor(() => expect(options('settle-bank')).toEqual(['2', '3']));
		expect(bank().value).toBe('3');
	});

	// Story 118-7 (revue de code P2, M1) — une relecture de la facture, fenêtre ouverte.
	const champ = (id: string) => document.getElementById(id) as HTMLInputElement;
	const listeBanques = () => document.getElementById('settle-bank') as HTMLSelectElement;
	const confirmerBouton = () =>
		document.querySelector<HTMLButtonElement>('[data-testid="settle-confirm"]')!;

	it('la facture relue, fenêtre ouverte : montant, date, mode et compte restent (118-7, M20)', async () => {
		const { getByTestId } = render(SettleInvoiceDialogHost, {
			lateAccounts: [CAISSE, DEBITEURS],
			bankAccounts: [compte(2, 1020, true)],
			rereadDue: '30.00',
		});
		await fireEvent.click(getByTestId('host-load-accounts'));
		await waitFor(() => expect(champ('settle-amount').value).toBe('100.00'));
		await fireEvent.input(champ('settle-amount'), { target: { value: '40.00' } });
		await fireEvent.input(champ('settle-date'), { target: { value: '2026-02-03' } });
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		await waitFor(() => expect(champ('settle-account')).not.toBeNull());
		await fireEvent.change(champ('settle-account'), { target: { value: String(CAISSE.id) } });
		await waitFor(() => expect(confirmerBouton().disabled).toBe(false));

		await fireEvent.click(getByTestId('host-reread'));
		// La borne suit le reste dû relu : 40.00 dépasse désormais 30.00.
		await waitFor(() => expect(document.body.textContent).toContain('Le montant dépasse'));
		expect(confirmerBouton().disabled).toBe(true);
		expect(champ('settle-amount').value).toBe('40.00');
		expect(champ('settle-date').value).toBe('2026-02-03');
		expect(champ('settle-type').value).toBe('internal_account');
		expect(champ('settle-account').value).toBe(String(CAISSE.id));
	});

	it('ouverte sans reste dû connu : la relecture ne remplit ni n’efface le montant (118-7, M20)', async () => {
		const { getByTestId } = render(SettleInvoiceDialogHost, {
			lateAccounts: [],
			bankAccounts: [compte(2, 1020, true)],
			amountDue: null,
		});
		expect(champ('settle-amount').value).toBe('');
		await fireEvent.input(champ('settle-amount'), { target: { value: '40.00' } });
		await fireEvent.click(getByTestId('host-reread'));
		await new Promise((r) => setTimeout(r, 20));
		expect(champ('settle-amount').value).toBe('40.00');
	});

	it('le compte bancaire choisi disparaît de la liste : aucun autre ne le remplace (118-7, M21)', async () => {
		const { getByTestId } = render(SettleInvoiceDialogHost, {
			lateAccounts: [],
			bankAccounts: [compte(2, 1020, true), compte(3, 1030)],
			lateBankAccounts: [compte(2, 1020, true), compte(4, 1040)],
		});
		await waitFor(() => expect(listeBanques().value).toBe('2'));
		await fireEvent.change(listeBanques(), { target: { value: '3' } });
		await fireEvent.click(getByTestId('host-load-banks'));
		await waitFor(() => expect(options('settle-bank')).toEqual(['2', '4']));
		await waitFor(() => expect(document.body.textContent).toContain('Choisissez un compte bancaire'));
		expect(listeBanques().value).toBe('');
		expect(confirmerBouton().disabled).toBe(true);

		// Rouverte, la fenêtre présélectionne de nouveau (M22).
		await fireEvent.click(getByTestId('host-toggle-open'));
		await fireEvent.click(getByTestId('host-toggle-open'));
		await waitFor(() => expect(listeBanques().value).toBe('2'));
	});

	it('le seul compte bancaire lié au 1100 → le message de liste vide', async () => {
		const { findByText } = monter([CAISSE, DEBITEURS], [compte(1, 1100, true)]);
		expect(await findByText(EMPTY)).toBeTruthy();
	});

	it('aucun compte bancaire → PAS de message de liste vide (rien n’a été écarté)', async () => {
		const { queryByTestId } = monter([CAISSE, DEBITEURS], []);
		await waitFor(() => expect(document.getElementById('settle-bank')).not.toBeNull());
		expect(queryByTestId('settle-no-eligible-bank')).toBeNull();
	});

	it('la prop `errorMsg` s’affiche (AC9 — rendu seulement)', async () => {
		const refus = 'Le compte 1100 est le compte débiteurs de cette facture';
		const { findByText, getByTestId } = monter([CAISSE], [compte(2, 1020, true)], refus);
		await waitFor(() =>
			expect((getByTestId('settle-bank') as HTMLSelectElement).value).toBe('2'),
		);
		expect(await findByText(refus)).toBeTruthy();
	});
});

// Story v0174-correctifs-3 (#889, AC-3.6, site 2) — la date par défaut d'un règlement est
// celle du poste : à 00 h 30 le 5 novembre à Zurich, le 5.
describe('SettleInvoiceDialog — date par défaut locale (#889)', () => {
	pinClock();
	it('le règlement est daté du 5 novembre', async () => {
		ouvrir('10.00');
		await waitFor(() =>
			expect((document.getElementById('settle-date') as HTMLInputElement).value).toBe(
				'2026-11-05',
			),
		);
	});
});

// Story 67-1b (#401, AC 1, D9, D32) — les frais de rappel non encaissés élargissent la borne ;
// la part au-delà du reste dû est dite, avec son compte, et l'absence de compte avertie.
describe('SettleInvoiceDialog — frais de rappel non encaissés (67-1b)', () => {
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

	function ouvrirFrais(
		amountDue: string,
		unpaidReminderFees: string | null | undefined,
		feeIncomeAccountId: number | null | undefined,
		opts: {
			isAdmin?: boolean;
			errorMsg?: string;
			accounts?: AccountResponse[];
			labelAccounts?: AccountResponse[];
		} = {},
	) {
		const onConfirm = vi.fn();
		const r = render(SettleInvoiceDialog, {
			open: true,
			onOpenChange: vi.fn(),
			invoiceDate: '2026-01-01',
			amountDue,
			unpaidReminderFees,
			feeIncomeAccountId,
			isAdmin: opts.isAdmin ?? false,
			errorMsg: opts.errorMsg ?? '',
			accounts: opts.accounts ?? [PRODUIT],
			...(opts.labelAccounts ? { labelAccounts: opts.labelAccounts } : {}),
			bankAccounts: [banque],
			onConfirm,
		});
		const input = () => document.getElementById('settle-amount') as HTMLInputElement;
		return { ...r, onConfirm, input };
	}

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
		const { input, queryByText, findByText, getByTestId, onConfirm } = ouvrirFrais(
			'100.00',
			'30.00',
			77,
		);
		await saisir(input(), '130.00');
		expect(queryByText(OVER)).toBeNull();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ amount: '130.00' }));
		await saisir(input(), '130.01');
		expect(await findByText(OVER)).toBeTruthy();
	});

	it('le montant proposé reste le reste dû, jamais reste dû + frais (D9)', async () => {
		const { input } = ouvrirFrais('100.00', '30.00', 77);
		await waitFor(() => expect(input().value).toBe('100.00'));
	});

	it('`unpaidReminderFees` absent : la borne reste le reste dû, aucune ligne de frais', async () => {
		const { input, findByText, queryByTestId } = ouvrirFrais('100.00', undefined, 77);
		expect(queryByTestId('settle-unpaid-fees')).toBeNull();
		await saisir(input(), '100.01');
		expect(await findByText(OVER)).toBeTruthy();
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
		const { input, findByTestId, getByTestId, queryByTestId } = ouvrirFrais(
			'100.00',
			'30.00',
			null,
			{ isAdmin: true },
		);
		await saisir(input(), '110.00');
		const avis = await findByTestId('settle-fee-account-missing');
		expect(avis.textContent).toContain(AVIS_PART);
		const lien = getByTestId('settle-fee-account-missing-link') as HTMLAnchorElement;
		expect(lien.getAttribute('href')).toBe('/settings/dunning');
		expect(queryByTestId('settle-fee-account-missing-ask-admin')).toBeNull();
		expect((getByTestId('settle-confirm') as HTMLButtonElement).disabled).toBe(false);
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

	it('le refus du serveur s’affiche dans le dialogue, ouvert', async () => {
		const refus =
			'Aucun compte de produit des frais de rappel n’est désigné : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs.';
		const { findByText, getByTestId } = ouvrirFrais('100.00', '30.00', null, { errorMsg: refus });
		expect(await findByText(refus)).toBeTruthy();
		expect(getByTestId('settle-confirm')).toBeTruthy();
	});

	it('réglages non lus : aucun avis, la part seule (le serveur tranche)', async () => {
		const { input, findByTestId, queryByTestId } = ouvrirFrais('100.00', '30.00', undefined);
		await saisir(input(), '110.00');
		expect((await findByTestId('settle-fee-part')).textContent).toContain('10.00');
		expect(queryByTestId('settle-fee-account-missing')).toBeNull();
	});
});

// Story 116-1 (#223, AC-10) — un loyer se règle jusqu'à un mois avant la date de sa facture.
describe('SettleInvoiceDialog — un loyer réglé d’avance', () => {
	const AVANT_FACTURE = 'La date de règlement ne peut être antérieure à la date de facture';

	function ouvrirAu(settlementAllowedFrom: string | null) {
		const onConfirm = vi.fn();
		const r = render(SettleInvoiceDialog, {
			open: true,
			onOpenChange: vi.fn(),
			invoiceDate: '2027-01-01',
			settlementAllowedFrom,
			amountDue: '1500.00',
			accounts: [],
			bankAccounts: [banque],
			onConfirm,
		});
		const date = document.getElementById('settle-date') as HTMLInputElement;
		return { ...r, onConfirm, date };
	}

	it('la borne, la phrase et le règlement au premier jour admis', async () => {
		const { date, getByTestId, onConfirm } = ouvrirAu('2026-12-01');
		expect(date.min).toBe('2026-12-01');
		expect(getByTestId('settle-rent-advance').textContent).toContain(
			'Un loyer peut être réglé dès le 01.12.2026, un mois avant la date de sa facture.',
		);
		await saisir(date, '2026-12-01');
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ settledOn: '2026-12-01' }));
	});

	it('un jour de trop : l’erreur nomme le premier jour admis', async () => {
		const { date, getByTestId, findByText, queryByText, onConfirm } = ouvrirAu('2026-12-01');
		await saisir(date, '2026-11-30');
		expect(
			await findByText('La date de règlement ne peut être antérieure au 01.12.2026.'),
		).toBeTruthy();
		expect(queryByText(AVANT_FACTURE)).toBeNull();
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it('une facture ordinaire garde la date de la facture, sans phrase', async () => {
		const { date, findByText, queryByTestId } = ouvrirAu(null);
		expect(date.min).toBe('2027-01-01');
		expect(queryByTestId('settle-rent-advance')).toBeNull();
		await saisir(date, '2026-12-31');
		expect(await findByText(AVANT_FACTURE)).toBeTruthy();
	});
});

// Story 120-3 (#2138) — les comptes n'ont pas pu être lus : la fenêtre le dit, sans bloquer.
describe('SettleInvoiceDialog — comptes non lus (120-3, #2138)', () => {
	const props = {
		open: true,
		onOpenChange: vi.fn(),
		invoiceDate: '2026-01-01',
		amountDue: '100.00',
		accounts: [],
		bankAccounts: [banque],
	};

	it('avis d’erreur et *Réessayer* ; *Enregistrer* reste offert si la contrepartie est là', async () => {
		const onRetryLists = vi.fn();
		const onConfirm = vi.fn();
		const { getByTestId } = render(SettleInvoiceDialog, {
			...props,
			listsError: true,
			onRetryLists,
			onConfirm,
		});
		const avis = getByTestId('settle-lists-error');
		expect(avis.getAttribute('role')).toBe('alert');
		await fireEvent.click(getByTestId('settle-lists-retry'));
		expect(onRetryLists).toHaveBeenCalledTimes(1);
		await fireEvent.click(getByTestId('settle-confirm'));
		expect(onConfirm).toHaveBeenCalledTimes(1);
	});

	it('sans erreur : aucun avis, même sans aucun compte', () => {
		const { queryByTestId } = render(SettleInvoiceDialog, {
			...props,
			bankAccounts: [],
			onConfirm: vi.fn(),
		});
		expect(queryByTestId('settle-lists-error')).toBeNull();
	});
});
