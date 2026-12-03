// Story 73-1a (#984) — le conflit de version d'un compte bancaire, à la modification et à
// l'archivage : l'écran relit, montre ce qui a changé, et ne renvoie qu'après l'avoir montré.
//
// Les tests rougissent sur `cf05d21f1` : le `catch` de `submitUpdateFull` ne relisait rien, et
// `confirmArchive` n'appelait pas `refreshAfterVersionConflict`.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

vi.mock('$app/environment', () => ({ browser: true }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

vi.mock('svelte-sonner', () => ({
	toast: { success: vi.fn(), error: vi.fn() },
}));

const fetchAccountsMock = vi.fn<() => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: () => fetchAccountsMock(),
}));

const listBankAccountsMock =
	vi.fn<(includeArchived?: boolean, includeClosed?: boolean) => Promise<BankAccountSummary[]>>();
const updateBankAccountMock = vi.fn<(id: number, payload: unknown) => Promise<unknown>>();
const archiveBankAccountMock = vi.fn<(id: number, version: number) => Promise<unknown>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	enterOpeningBalance: vi.fn(),
	listBankAccounts: (includeArchived?: boolean, includeClosed?: boolean) =>
		listBankAccountsMock(includeArchived, includeClosed),
	createBankAccount: vi.fn(),
	updateBankAccount: (id: number, payload: unknown) => updateBankAccountMock(id, payload),
	archiveBankAccount: (id: number, version: number) => archiveBankAccountMock(id, version),
	closeBankAccount: vi.fn(),
	reopenBankAccount: vi.fn(),
	updateBankAccountJournalLink: vi.fn(),
}));

const getInvoiceSettingsMock = vi.fn<() => Promise<Record<string, unknown>>>();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
}));

import { toast } from 'svelte-sonner';
import Page from './+page.svelte';

function account(overrides: Partial<AccountResponse>): AccountResponse {
	return {
		id: 0,
		companyId: 1,
		number: '',
		name: '',
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	};
}

const BANQUE = account({ id: 40, number: '1020', name: 'Banque' });
const AUTRE = account({ id: 41, number: '1021', name: 'Autre banque' });

const BA: BankAccountSummary = {
	id: 5,
	bankName: 'BCV',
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
	journalAccountId: BANQUE.id,
	version: 2,
	archived: false,
	closedOn: null,
	currentBalance: '0.00',
	lastTransactionDate: null,
	statementClosingBalance: null,
	statementDate: null,
	ledgerBalanceAtStatement: null,
	statementGap: null,
};
const AUTRE_COMPTE: BankAccountSummary = { ...BA, id: 6, bankName: 'UBS', isPrimary: true };

function conflict409(code = 'OPTIMISTIC_LOCK_CONFLICT') {
	return { code, message: 'Conflit de version — la ressource a été modifiée', status: 409 };
}
function notFound404() {
	return { code: 'BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND', message: 'Compte bancaire introuvable', status: 404 };
}

/** Les lectures de la liste de l'écran (la lecture des destinations `(true, true)` n'est pas comptée). */
function listCalls() {
	return listBankAccountsMock.mock.calls.filter(([a, c]) => !(a && c)).length;
}

async function fill(el: HTMLElement, value: string) {
	await fireEvent.input(el, { target: { value } });
}

const mount = () => render(Page);
type Rendered = ReturnType<typeof mount>;

async function openEdit(r: Rendered, id = 5) {
	await fireEvent.click(await r.findByTestId(`edit-button-${id}`));
	await r.findByTestId('edit-bank-account-form');
}

beforeEach(() => {
	vi.clearAllMocks();
	fetchAccountsMock.mockResolvedValue([BANQUE, AUTRE]);
	listBankAccountsMock.mockResolvedValue([BA, AUTRE_COMPTE]);
	getInvoiceSettingsMock.mockResolvedValue({
		defaultReceivableAccountId: null,
		defaultPayableAccountId: null,
	});
	updateBankAccountMock.mockResolvedValue({});
	archiveBankAccountMock.mockResolvedValue({});
});

describe('modification — 409 OPTIMISTIC_LOCK_CONFLICT (Story 73-1a, D1, AC1)', () => {
	it('relit, reprend le champ non touché, nomme la valeur, et le second clic part à la version fraîche', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV Nouvelle');
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, description: 'Épargne' }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect((await r.findByTestId('edit-conflict-merged-description')).textContent).toContain('Épargne');
		expect(updateBankAccountMock).toHaveBeenCalledTimes(1);
		expect((r.getByTestId('edit-description') as HTMLInputElement).value).toBe('Épargne');
		expect((r.getByTestId('edit-bank-name') as HTMLInputElement).value).toBe('BCV Nouvelle');

		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(2));
		expect(updateBankAccountMock.mock.calls[1][1]).toMatchObject({ version: 3, description: 'Épargne' });
	});

	it('champ modifié des deux côtés : la valeur enregistrée est nommée, l\'avis parle du compte', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-description'), 'Ma saisie');
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, description: 'Leur saisie' }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		const ligne = await r.findByTestId('edit-conflict-changed-description');
		expect(ligne.textContent).toContain('Leur saisie');
		expect((r.getByTestId('edit-description') as HTMLInputElement).value).toBe('Ma saisie');
		const avis = r.getByTestId('edit-conflict-notice').textContent ?? '';
		expect(avis).toContain('compte');
		expect(avis).not.toContain('société');
		expect(avis).toContain('remplacera');
	});

	it('second 409 jugé contre la copie renouvelée (M8)', async () => {
		listBankAccountsMock.mockResolvedValue([{ ...BA, description: 'D0' }, AUTRE_COMPTE]);
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'N1');
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, description: 'D1' }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await r.findByTestId('edit-conflict-merged-description');
		expect((r.getByTestId('edit-description') as HTMLInputElement).value).toBe('D1');

		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 4, description: 'D2' }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(2));
		const ligne = await r.findByTestId('edit-conflict-merged-description');
		expect(ligne.textContent).toContain('D2');
		expect(r.queryByTestId('edit-conflict-changed-description')).toBeNull();
	});

	it('aucun champ ne diffère : avis « relu », version fraîche au second envoi (P2-5)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3 }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect((await r.findByTestId('edit-conflict-notice')).textContent).toContain('relu');
		expect(r.queryByTestId('edit-conflict-changed-bank-name')).toBeNull();
		expect(r.queryByTestId('edit-conflict-merged-bank-name')).toBeNull();
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(2));
		expect(updateBankAccountMock.mock.calls[1][1]).toMatchObject({ version: 3 });
	});

	it('saisie déjà enregistrée : fermeture sur « déjà enregistré », sans second PUT (AC2)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-description'), 'Épargne');
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, description: 'Épargne' }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		await waitFor(() => expect(r.queryByTestId('edit-bank-account-form')).toBeNull());
		expect(updateBankAccountMock).toHaveBeenCalledTimes(1);
		expect(toast.success).toHaveBeenCalledWith(expect.stringContaining('déjà enregistré'));
	});

	it('relecture en échec : avis, formulaire et saisie conservés, même version au clic suivant (M9)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		listBankAccountsMock.mockRejectedValue(new Error('réseau coupé'));
		updateBankAccountMock.mockRejectedValue(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect((await r.findByTestId('edit-conflict-reload-failed')).textContent).toContain('relecture impossible');
		expect(r.queryByTestId('load-error')).toBeNull();
		expect((r.getByTestId('edit-bank-name') as HTMLInputElement).value).toBe('BCV 2');
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(2));
		expect(updateBankAccountMock.mock.calls[1][1]).toMatchObject({ version: 2 });
	});

	it('relecture silencieuse dont fetchAccounts échoue : le compte lié garde ses options et son libellé (P5-2)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		fetchAccountsMock.mockRejectedValue(new Error('plan illisible'));
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, journalAccountId: AUTRE.id }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		const ligne = await r.findByTestId('edit-conflict-merged-journal-account-id');
		expect(ligne.textContent).toBe('Repris de l’enregistrement entre-temps : 1021 — Autre banque');
		const select = r.getByTestId('edit-journal-account') as HTMLSelectElement;
		expect(select.options.length).toBe(3);
	});

	it('le compte lié et « principal » se lisent par leur libellé et « oui »/« non », jamais par un identifiant', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		listBankAccountsMock.mockResolvedValue([
			{ ...BA, version: 3, journalAccountId: AUTRE.id, isPrimary: true },
			AUTRE_COMPTE,
		]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect((await r.findByTestId('edit-conflict-merged-journal-account-id')).textContent).toContain(
			'1021 — Autre banque',
		);
		expect(r.getByTestId('edit-conflict-merged-is-primary').textContent).toContain('oui');
		expect(r.getByTestId('edit-conflict-merged-is-primary').textContent).not.toMatch(/true|41/);
	});

	it('un compte lié absent des listes lues se nomme « (compte introuvable) », jamais « #<id> » (L-5, M24)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, journalAccountId: 99 }, AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		const ligne = (await r.findByTestId('edit-conflict-merged-journal-account-id')).textContent ?? '';
		expect(ligne).toContain('(compte introuvable)');
		expect(ligne).not.toContain('#99');
	});

	it('409 PROVIDER_ACCOUNT_IN_USE : message du serveur, aucune relecture, aucun avis de conflit (M19)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		const avant = listCalls();
		updateBankAccountMock.mockRejectedValue({
			code: 'PROVIDER_ACCOUNT_IN_USE',
			message: 'Le compte est déjà mouvementé',
			status: 409,
		});
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect((await r.findByTestId('edit-form-error')).textContent).toContain('déjà mouvementé');
		expect(listCalls()).toBe(avant);
		expect(r.queryByTestId('edit-conflict-notice')).toBeNull();
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(2));
		expect(updateBankAccountMock.mock.calls[1][1]).toMatchObject({ version: 2 });
	});

	it('compte relu clos (comptes clos affichés) : le formulaire se referme sur « n\'est plus affiché » (M23)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-closed'));
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		listBankAccountsMock.mockResolvedValue([
			{ ...BA, version: 3, closedOn: '2026-11-30' },
			AUTRE_COMPTE,
		]);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(r.queryByTestId('edit-bank-account-form')).toBeNull();
		expect(r.queryByTestId('edit-conflict-notice')).toBeNull();
		expect(updateBankAccountMock).toHaveBeenCalledTimes(1);
	});
});

describe('modification — 404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND (Story 73-1a, D2, AC3)', () => {
	it('relit et referme sur « n\'est plus affiché », sans message « introuvable » (M21)', async () => {
		const r = render(Page);
		await openEdit(r);
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(notFound404());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(listCalls()).toBe(avant + 1);
		expect(r.queryByTestId('edit-bank-account-form')).toBeNull();
		expect(r.queryByTestId('edit-form-error')).toBeNull();
		expect(toast.error).not.toHaveBeenCalled();
	});

	it('compte relu ouvert : le formulaire reste ouvert avec le message du serveur (repli, M22)', async () => {
		const r = render(Page);
		await openEdit(r);
		const avant = listCalls();
		updateBankAccountMock.mockRejectedValueOnce(notFound404());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect((await r.findByTestId('edit-form-error')).textContent).toContain('introuvable');
		expect(listCalls()).toBe(avant + 1);
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
		expect(r.getByTestId('edit-bank-account-form')).toBeTruthy();
	});
});

describe('archivage (Story 73-1a, D2, AC3)', () => {
	async function openArchive(r: Rendered) {
		await fireEvent.click(await r.findByTestId('archive-button-5'));
		await r.findByTestId('archive-confirm');
	}

	it('409 OPTIMISTIC_LOCK_CONFLICT : relit, garde le message dans le dialogue, le clic suivant part à la version relue (M4)', async () => {
		const r = render(Page);
		await openArchive(r);
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 4 }, AUTRE_COMPTE]);
		archiveBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect((await r.findByTestId('archive-error')).textContent).toContain('Conflit de version');
		expect(listCalls()).toBe(avant + 1);
		expect(toast.error).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('archive-confirm-button'));
		await waitFor(() => expect(archiveBankAccountMock).toHaveBeenLastCalledWith(5, 4));
	});

	it('409 dont le compte relu est absent : le dialogue se referme sur « n\'est plus affiché »', async () => {
		const r = render(Page);
		await openArchive(r);
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		archiveBankAccountMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(r.queryByTestId('archive-confirm')).toBeNull();
	});

	it('404 : relit, referme sur l\'avis « n\'est plus affiché », aucun toast « introuvable » (M12)', async () => {
		const r = render(Page);
		await openArchive(r);
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		archiveBankAccountMock.mockRejectedValueOnce(notFound404());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(listCalls()).toBe(avant + 1);
		expect(r.queryByTestId('archive-confirm')).toBeNull();
		expect(toast.error).not.toHaveBeenCalled();
	});

	it('404 dont le compte relu est présent et archivé (archivés affichés) : même fermeture (M17)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-archived'));
		await openArchive(r);
		listBankAccountsMock.mockResolvedValue([{ ...BA, archived: true, version: 3 }, AUTRE_COMPTE]);
		archiveBankAccountMock.mockRejectedValueOnce(notFound404());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(r.queryByTestId('archive-confirm')).toBeNull();
		expect(toast.error).not.toHaveBeenCalled();
	});

	it('404 dont le compte relu est ouvert : le dialogue reste ouvert avec le message du serveur (repli, M22)', async () => {
		const r = render(Page);
		await openArchive(r);
		archiveBankAccountMock.mockRejectedValueOnce(notFound404());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect((await r.findByTestId('archive-error')).textContent).toContain('introuvable');
		expect(r.getByTestId('archive-confirm')).toBeTruthy();
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	it('409 BANK_ACCOUNT_CLOSED : message dans le dialogue, rien n\'est relu', async () => {
		const r = render(Page);
		await openArchive(r);
		const avant = listCalls();
		archiveBankAccountMock.mockRejectedValueOnce({
			code: 'BANK_ACCOUNT_CLOSED',
			message: 'Le compte est clos',
			status: 409,
		});
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect((await r.findByTestId('archive-error')).textContent).toContain('clos');
		expect(listCalls()).toBe(avant);
		expect(toast.error).not.toHaveBeenCalled();
	});

	it('le message d\'un refus précédent ne reste pas à la réouverture du dialogue', async () => {
		const r = render(Page);
		await openArchive(r);
		archiveBankAccountMock.mockRejectedValueOnce({
			code: 'BANK_ACCOUNT_CLOSED',
			message: 'Le compte est clos',
			status: 409,
		});
		await fireEvent.click(r.getByTestId('archive-confirm-button'));
		await r.findByTestId('archive-error');
		await fireEvent.click(r.getByTestId('archive-cancel-button'));
		await openArchive(r);
		expect(r.queryByTestId('archive-error')).toBeNull();
	});
});
