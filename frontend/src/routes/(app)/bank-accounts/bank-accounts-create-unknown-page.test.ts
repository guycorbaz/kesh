/**
 * Story 119-2 (#1359) — la création d'un compte bancaire dont la réponse se perd.
 *
 * Rien n'empêche deux comptes au même IBAN : un second envoi sans solde d'ouverture en crée
 * un second. Sur une issue inconnue (réponse perdue, 5xx, exception), l'écran relit la liste,
 * garde la saisie et demande de vérifier avant de recommencer. Un 4xx reste un refus certain.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: async () => [] }));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: async () => ({ defaultReceivableAccountId: null, defaultPayableAccountId: null }),
}));

const listMock = vi.fn<(a?: boolean, c?: boolean) => Promise<BankAccountSummary[]>>();
const createMock = vi.fn<(payload: unknown) => Promise<unknown>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: (a?: boolean, c?: boolean) => listMock(a, c),
	createBankAccount: (payload: unknown) => createMock(payload),
	updateBankAccount: vi.fn(),
	archiveBankAccount: vi.fn(),
	closeBankAccount: vi.fn(),
	reopenBankAccount: vi.fn(),
	updateBankAccountJournalLink: vi.fn(),
}));

import Page from './+page.svelte';

const CREE: BankAccountSummary = {
	id: 5,
	bankName: 'Banque Exemple',
	description: null,
	iban: 'CH9300762011623852957',
	qrIban: null,
	accountKind: 'bank',
	cardLast4: null,
	provider: null,
	paypal: null,
	wise: null,
	stripe: null,
	isPrimary: false,
	journalAccountId: null,
	version: 1,
	archived: false,
	closedOn: null,
	currentBalance: '0.00',
	lastTransactionDate: null,
	statementClosingBalance: null,
	statementDate: null,
	ledgerBalanceAtStatement: null,
	statementGap: null,
};

const PERDUE = { code: 'NETWORK_ERROR', message: 'Connexion coupée', status: 0 };
const PANNE = { code: 'INTERNAL_ERROR', message: 'Erreur interne', status: 500 };

/** Les lectures de la liste de l'écran (celle des destinations, `(true, true)`, n'est pas comptée). */
const lectures = () => listMock.mock.calls.filter(([a, c]) => !(a && c)).length;

type Rendu = ReturnType<typeof monter>;
const monter = () => render(Page);
const champ = (r: Rendu, id: string) => r.getByTestId(id) as HTMLInputElement;

/** Ouvre le formulaire de création, le remplit, et rend le nombre de lectures d'avant l'envoi. */
async function remplir(r: Rendu): Promise<number> {
	await fireEvent.click(await r.findByTestId('create-bank-account-button'));
	await fireEvent.input(await r.findByTestId('form-bank-name'), { target: { value: 'Banque Exemple' } });
	await fireEvent.input(champ(r, 'form-iban'), { target: { value: 'CH9300762011623852957' } });
	return lectures();
}

beforeEach(() => {
	vi.clearAllMocks();
	listMock.mockResolvedValue([]);
});

describe('création d’un compte bancaire — issue inconnue (Story 119-2, #1359)', () => {
	it.each([
		['réponse perdue', PERDUE],
		['500', PANNE],
	])('%s : liste relue, avis, saisie gardée, un seul envoi', async (_nom, rejet) => {
		const r = monter();
		const avant = await remplir(r);
		listMock.mockResolvedValue([CREE]);
		createMock.mockRejectedValueOnce(rejet);
		await fireEvent.click(r.getByTestId('form-submit'));

		const avis = await r.findByTestId('form-create-unknown');
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent?.trim()).toBe(
			"La réponse du serveur n'est pas parvenue : le compte a peut-être été créé. Vérifiez la liste ci-dessous avant de recommencer.",
		);
		expect(r.queryByTestId('form-error')).toBeNull();
		expect(lectures()).toBe(avant + 1);
		expect(r.getByTestId('iban-cell-5')).toBeTruthy();
		expect(champ(r, 'form-bank-name').value).toBe('Banque Exemple');
		expect(champ(r, 'form-iban').value).toBe('CH9300762011623852957');
		expect(createMock).toHaveBeenCalledTimes(1);
	});

	it('relecture en échec : l’avis demande de recharger la page, l’écran et la saisie restent', async () => {
		const r = monter();
		await remplir(r);
		listMock.mockRejectedValue(PERDUE);
		createMock.mockRejectedValueOnce(PERDUE);
		await fireEvent.click(r.getByTestId('form-submit'));

		expect((await r.findByTestId('form-create-unknown')).textContent?.trim()).toBe(
			"La réponse du serveur n'est pas parvenue : le compte a peut-être été créé. Rechargez la page pour vérifier avant de recommencer.",
		);
		expect(r.queryByTestId('load-error')).toBeNull();
		expect(champ(r, 'form-bank-name').value).toBe('Banque Exemple');
	});

	it('400 : le message du serveur, sans avis ni relecture', async () => {
		const r = monter();
		const avant = await remplir(r);
		createMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', message: 'IBAN refusé', status: 400 });
		await fireEvent.click(r.getByTestId('form-submit'));

		expect((await r.findByTestId('form-error')).textContent).toBe('IBAN refusé');
		expect(r.queryByTestId('form-create-unknown')).toBeNull();
		expect(lectures()).toBe(avant);
	});

	it('l’avis s’efface à l’envoi suivant, et à la fermeture du formulaire', async () => {
		const r = monter();
		await remplir(r);
		createMock.mockRejectedValueOnce(PERDUE);
		await fireEvent.click(r.getByTestId('form-submit'));
		await r.findByTestId('form-create-unknown');
		createMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', message: 'IBAN refusé', status: 400 });
		await fireEvent.click(r.getByTestId('form-submit'));
		await r.findByTestId('form-error');
		expect(r.queryByTestId('form-create-unknown')).toBeNull();

		createMock.mockRejectedValueOnce(PERDUE);
		await fireEvent.click(r.getByTestId('form-submit'));
		await r.findByTestId('form-create-unknown');
		await waitFor(() => expect((r.getByTestId('form-submit') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(r.getByTestId('form-cancel'));
		await fireEvent.click(await r.findByTestId('create-bank-account-button'));
		await r.findByTestId('form-bank-name');
		expect(r.queryByTestId('form-create-unknown')).toBeNull();
	});

	it('Annuler est inactif pendant l’envoi : l’avis ne peut pas se perdre', async () => {
		const r = monter();
		await remplir(r);
		let rejeter: (e: unknown) => void = () => {};
		createMock.mockReturnValueOnce(new Promise((_ok, ko) => (rejeter = ko)));
		await fireEvent.click(r.getByTestId('form-submit'));
		const annuler = r.getByTestId('form-cancel') as HTMLButtonElement;
		expect(annuler.disabled).toBe(true);
		rejeter(PERDUE);
		await r.findByTestId('form-create-unknown');
		await waitFor(() => expect(annuler.disabled).toBe(false));
	});
});
