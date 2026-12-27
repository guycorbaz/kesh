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
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));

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
const closeBankAccountMock = vi.fn<(id: number, version: number, date: string) => Promise<unknown>>();
const reopenBankAccountMock = vi.fn<(id: number, version: number) => Promise<unknown>>();
const createBankAccountMock = vi.fn<(payload: unknown) => Promise<unknown>>();
const linkMock = vi.fn<(id: number, accountId: number | null, version: number) => Promise<unknown>>();
const enterOpeningBalanceMock = vi.fn<(id: number, payload: unknown) => Promise<unknown>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	enterOpeningBalance: (id: number, payload: unknown) => enterOpeningBalanceMock(id, payload),
	listBankAccounts: (includeArchived?: boolean, includeClosed?: boolean) =>
		listBankAccountsMock(includeArchived, includeClosed),
	createBankAccount: (payload: unknown) => createBankAccountMock(payload),
	updateBankAccount: (id: number, payload: unknown) => updateBankAccountMock(id, payload),
	archiveBankAccount: (id: number, version: number) => archiveBankAccountMock(id, version),
	closeBankAccount: (id: number, version: number, date: string) =>
		closeBankAccountMock(id, version, date),
	reopenBankAccount: (id: number, version: number) => reopenBankAccountMock(id, version),
	updateBankAccountJournalLink: (id: number, accountId: number | null, version: number) =>
		linkMock(id, accountId, version),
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
function closed409() {
	return { code: 'BANK_ACCOUNT_CLOSED', message: 'Le compte est clos', status: 409 };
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

// L'envoi est fini quand les bascules « archivés » et « clos » se réactivent (Story 96-4 : elles
// restent inactives pendant l'envoi, relecture comprise) : on ne compte les relectures qu'après.
async function envoiTermine(r: Rendered) {
	await waitFor(() => expect((r.getByTestId('toggle-archived') as HTMLButtonElement).disabled).toBe(false));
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

describe('modification — BANK_ACCOUNT_CLOSED (Story 108-5, AC5)', () => {
	// Story 108-5 (#1820, AC5) — cas que l'écran n'atteint pas aujourd'hui (le serveur ne rend ce code
	// qu'à une version à jour d'un compte clos), mais que la même fonction traite.
	it('409 BANK_ACCOUNT_CLOSED à la modification : relit, le formulaire se referme sur l\'avis (M2)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		updateBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('edit-form-submit'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		await envoiTermine(r);
		expect(r.queryByTestId('edit-bank-account-form')).toBeNull();
		expect(listCalls()).toBe(avant + 1);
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

	// Story 108-5 (#1820) — `BANK_ACCOUNT_CLOSED` à l'archivage : le compte a été clos ailleurs, le
	// serveur le refuse AVANT la comparaison de version ; sans relecture le même refus se rejouait.
	it('409 BANK_ACCOUNT_CLOSED, comptes clos masqués : relit une fois, le dialogue se referme sur l\'avis (M1)', async () => {
		const r = render(Page);
		await openArchive(r);
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		archiveBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		await envoiTermine(r);
		expect(r.queryByTestId('archive-confirm')).toBeNull();
		expect(listCalls()).toBe(avant + 1);
		expect(toast.error).not.toHaveBeenCalled();
		expect(archiveBankAccountMock).toHaveBeenCalledTimes(1);
	});

	it('409 BANK_ACCOUNT_CLOSED, comptes clos affichés, compte relu clos : même fermeture (M3, M4)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-closed'));
		await openArchive(r);
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([{ ...BA, closedOn: '2026-12-01', version: 6 }, AUTRE_COMPTE]);
		archiveBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		await envoiTermine(r);
		expect(r.queryByTestId('archive-confirm')).toBeNull();
		expect(listCalls()).toBe(avant + 1);
		expect(toast.error).not.toHaveBeenCalled();
		expect(archiveBankAccountMock).toHaveBeenCalledTimes(1);
	});

	it('409 BANK_ACCOUNT_CLOSED dont le compte relu est ouvert : le dialogue reste ouvert avec le message du serveur, la liste est relue (M5)', async () => {
		const r = render(Page);
		await openArchive(r);
		const avant = listCalls();
		archiveBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect((await r.findByTestId('archive-error')).textContent).toContain('clos');
		// L'envoi est fini quand le bouton se réactive (`submitting` retombe après la relecture).
		await waitFor(() =>
			expect((r.getByTestId('archive-confirm-button') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(r.getByTestId('archive-confirm')).toBeTruthy();
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
		expect(listCalls()).toBe(avant + 1);
		expect(toast.error).not.toHaveBeenCalled();
	});

	it('un autre 409 à l\'archivage (sonde : PROVIDER_ACCOUNT_IN_USE, code que la route ne rend pas) : message du serveur, aucune relecture (M7)', async () => {
		const r = render(Page);
		await openArchive(r);
		const avant = listCalls();
		archiveBankAccountMock.mockRejectedValueOnce(conflict409('PROVIDER_ACCOUNT_IN_USE'));
		await fireEvent.click(r.getByTestId('archive-confirm-button'));

		expect((await r.findByTestId('archive-error')).textContent).toContain('Conflit de version');
		await waitFor(() =>
			expect((r.getByTestId('archive-confirm-button') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(listCalls()).toBe(avant);
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	it('le message d\'un refus précédent ne reste pas à la réouverture du dialogue', async () => {
		const r = render(Page);
		await openArchive(r);
		archiveBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('archive-confirm-button'));
		await r.findByTestId('archive-error');
		await fireEvent.click(r.getByTestId('archive-cancel-button'));
		await openArchive(r);
		expect(r.queryByTestId('archive-error')).toBeNull();
	});
});

// Story 108-5 (#1820, D1) — la clôture et la réouverture ne relisent pas sur `BANK_ACCOUNT_CLOSED` :
// le compte qu'elles visent est légitimement clos ou archivé (`closeIfStale` faux).
describe('clôture et réouverture — BANK_ACCOUNT_CLOSED ne relit rien (Story 108-5, D1)', () => {
	it('clôture : 409 BANK_ACCOUNT_CLOSED garde le message dans le dialogue, sans relecture ni avis (M6)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-5'));
		await r.findByTestId('close-confirm');
		const avant = listCalls();
		closeBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('close-confirm-button'));

		await waitFor(() => expect(closeBankAccountMock).toHaveBeenCalledTimes(1));
		await waitFor(() =>
			expect((r.getByTestId('close-confirm-button') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(r.getByTestId('close-error').textContent).toContain('clos');
		expect(listCalls()).toBe(avant);
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	it('réouverture (sonde : la route rend BANK_ACCOUNT_NOT_CLOSED, ce code teste la condition closeIfStale) : aucune relecture (M6)', async () => {
		listBankAccountsMock.mockResolvedValue([
			{ ...BA, closedOn: '2026-12-01', version: 6 },
			AUTRE_COMPTE,
		]);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-closed'));
		await fireEvent.click(await r.findByTestId('reopen-5'));
		await r.findByTestId('reopen-confirm');
		const avant = listCalls();
		reopenBankAccountMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('reopen-confirm-button'));

		await waitFor(() => expect(reopenBankAccountMock).toHaveBeenCalledTimes(1));
		await waitFor(() =>
			expect((r.getByTestId('reopen-confirm-button') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(r.getByTestId('reopen-error').textContent).toContain('clos');
		expect(listCalls()).toBe(avant);
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});
});

// Story 119-2 (#2183) — le solde d'ouverture d'un compte clos ou archivé ailleurs rejouait le même
// refus à chaque essai : il relit et ferme l'action, comme l'archivage.
describe('solde d’ouverture — compte clos ou archivé ailleurs (Story 119-2, #2183)', () => {
	async function saisirLeSolde(r: Rendered) {
		await fireEvent.click(await r.findByTestId('opening-balance-button-5'));
		await fill(await r.findByTestId('row-opening-amount'), '100');
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		await waitFor(() => expect(enterOpeningBalanceMock).toHaveBeenCalledTimes(1));
	}

	it.each([
		['409 BANK_ACCOUNT_CLOSED', closed409],
		['404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND', notFound404],
	])('%s : une relecture, le dialogue se referme sur « n’est plus affiché »', async (_nom, refus) => {
		const r = render(Page);
		await r.findByTestId('opening-balance-button-5');
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		enterOpeningBalanceMock.mockRejectedValueOnce(refus());
		await saisirLeSolde(r);

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		await envoiTermine(r);
		expect(r.queryByTestId('opening-balance-dialog')).toBeNull();
		expect(listCalls()).toBe(avant + 1);
	});

	it('OPENING_COMPLEMENT_ACCOUNT_MOVED : dialogue et message gardés, aucune relecture', async () => {
		const r = render(Page);
		await r.findByTestId('opening-balance-button-5');
		const avant = listCalls();
		enterOpeningBalanceMock.mockRejectedValueOnce({
			code: 'OPENING_COMPLEMENT_ACCOUNT_MOVED',
			message: 'Ce compte porte déjà une écriture',
			status: 409,
		});
		await saisirLeSolde(r);

		expect((await r.findByTestId('opening-error')).textContent).toContain('déjà une écriture');
		await envoiTermine(r);
		expect(r.getByTestId('opening-balance-dialog')).toBeTruthy();
		expect(listCalls()).toBe(avant);
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});
});

// Story 119-2 (#1361) — *Lier* et *Délier* gardaient la version lue à l'ouverture : chaque clic
// rendait le même 409.
describe('Lier et Délier — conflit de version (Story 119-2, #1361)', () => {
	const CAISSE = account({ id: 42, number: '1000', name: 'Caisse' });
	const RELU = 'Conflit de version : le compte a été relu. La liste montre le lien enregistré';

	beforeEach(() => {
		fetchAccountsMock.mockResolvedValue([BANQUE, AUTRE, CAISSE]);
		linkMock.mockImplementation(async () => ({ ...BA, version: 9 }));
	});

	async function ouvrir(r: Rendered) {
		await fireEvent.click(await r.findByTestId('link-button-5'));
		await r.findByTestId('bank-account-journal-link-form');
	}
	const selecteur = (r: Rendered) => r.getByTestId('journal-account-select') as HTMLSelectElement;
	const choisir = (r: Rendered, compte: AccountResponse) =>
		fireEvent.change(selecteur(r), { target: { value: String(compte.id) } });

	it('Lier, lien changé ailleurs : le lien relu est montré et dit, le clic suivant part à la version relue', async () => {
		const r = render(Page);
		await ouvrir(r);
		await choisir(r, CAISSE);
		const avant = listCalls();
		listBankAccountsMock.mockResolvedValue([
			{ ...BA, version: 3, journalAccountId: AUTRE.id },
			AUTRE_COMPTE,
		]);
		linkMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('submit-link'));

		expect((await r.findByTestId('form-error')).textContent).toContain(RELU);
		expect(linkMock.mock.calls).toEqual([[5, CAISSE.id, 2]]);
		expect(listCalls()).toBe(avant + 1);
		expect(selecteur(r).value).toBe(String(AUTRE.id));

		await choisir(r, CAISSE);
		await fireEvent.click(r.getByTestId('submit-link'));
		await waitFor(() => expect(linkMock).toHaveBeenLastCalledWith(5, CAISSE.id, 3));
	});

	it('Lier, seul le nom a changé ailleurs : le choix non enregistré revient au lien enregistré', async () => {
		const r = render(Page);
		await ouvrir(r);
		await choisir(r, CAISSE);
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3, bankName: 'BCV bis' }, AUTRE_COMPTE]);
		linkMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('submit-link'));

		expect((await r.findByTestId('form-error')).textContent).toContain(RELU);
		expect(selecteur(r).value).toBe(String(BANQUE.id));
		expect((r.getByTestId('submit-link') as HTMLButtonElement).disabled).toBe(true);
	});

	it('Délier : le même message, et le clic suivant part à la version relue', async () => {
		const r = render(Page);
		await ouvrir(r);
		listBankAccountsMock.mockResolvedValue([{ ...BA, version: 3 }, AUTRE_COMPTE]);
		linkMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('unlink-button'));

		expect((await r.findByTestId('form-error')).textContent).toContain(RELU);
		await fireEvent.click(r.getByTestId('unlink-button'));
		await waitFor(() => expect(linkMock).toHaveBeenLastCalledWith(5, null, 3));
	});

	it('compte relu clos : le formulaire se referme sur « n’est plus affiché »', async () => {
		const r = render(Page);
		await ouvrir(r);
		await choisir(r, CAISSE);
		listBankAccountsMock.mockResolvedValue([AUTRE_COMPTE]);
		linkMock.mockRejectedValueOnce(closed409());
		await fireEvent.click(r.getByTestId('submit-link'));

		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(r.queryByTestId('bank-account-journal-link-form')).toBeNull();
	});

	it('relecture en échec : le message du serveur, jamais « relu », et le choix reste', async () => {
		const r = render(Page);
		await ouvrir(r);
		await choisir(r, CAISSE);
		listBankAccountsMock.mockRejectedValue({ code: 'NETWORK_ERROR', message: 'coupé', status: 0 });
		linkMock.mockRejectedValueOnce(conflict409());
		await fireEvent.click(r.getByTestId('submit-link'));

		const erreur = await r.findByTestId('form-error');
		expect(erreur.textContent).toContain('Conflit de version — la ressource a été modifiée');
		expect(erreur.textContent).not.toContain('relu');
		expect(selecteur(r).value).toBe(String(CAISSE.id));
	});
});

// Story 96-4 (#1856) — pendant un envoi (`submitting`), les deux bascules sont inactives : aucune
// autre lecture ne peut supplanter la relecture d'un conflit de version, ni celles de l'archivage,
// de la clôture, de la réouverture, de la création et du solde d'ouverture.
describe('bascules « archivés » et « clos » inactives pendant un envoi (Story 96-4, #1856)', () => {
	function deferred<T>() {
		let resolve!: (v: T) => void;
		let reject!: (e: unknown) => void;
		const promise = new Promise<T>((res, rej) => {
			resolve = res;
			reject = rej;
		});
		return { promise, resolve, reject };
	}
	const BASCULES = ['toggle-archived', 'toggle-closed'] as const;

	function bascules(r: Rendered) {
		return BASCULES.map((id) => r.getByTestId(id) as HTMLButtonElement);
	}
	async function expectInactives(r: Rendered) {
		await waitFor(() => expect(bascules(r).map((b) => b.disabled)).toEqual([true, true]));
	}
	async function expectActives(r: Rendered) {
		await waitFor(() => expect(bascules(r).map((b) => b.disabled)).toEqual([false, false]));
	}
	// Un clic sur un bouton désactivé : `fireEvent.click` (événement synthétique) atteint le gestionnaire
	// délégué de Svelte (`events.js:291`), pas `HTMLElement.click()` natif, qui respecte `disabled`
	// comme un navigateur ; seul ce dernier simule un vrai clic.
	// L'assertion dit l'effet (aucune lecture), mais ne peut rougir que si `disabled` tombe :
	// la preuve reste `expectInactives`.
	function cliquerLesBascules(r: Rendered, avant: number) {
		for (const b of bascules(r)) b.click();
		expect(listCalls()).toBe(avant);
	}

	it('conflit de version : bascules inactives pendant la relecture, actives ensuite (AC1, AC2)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		const lecture = deferred<BankAccountSummary[]>();
		listBankAccountsMock.mockImplementation(async (a, c) =>
			a && c ? [BA, AUTRE_COMPTE] : lecture.promise,
		);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		const avant = listCalls();
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(listCalls()).toBe(avant + 1)); // la relecture du conflit est partie
		await expectInactives(r);
		cliquerLesBascules(r, avant + 1);

		lecture.resolve([{ ...BA, version: 3, description: 'Épargne' }, AUTRE_COMPTE]);
		expect((await r.findByTestId('edit-conflict-merged-description')).textContent).toContain('Épargne');
		expect(r.queryByTestId('edit-conflict-reload-failed')).toBeNull();
		await expectActives(r);
	});

	it('conflit de version dont la relecture échoue : avis « impossible », bascules actives de nouveau (AC2)', async () => {
		const r = render(Page);
		await openEdit(r);
		await fill(r.getByTestId('edit-bank-name'), 'BCV 2');
		const lecture = deferred<BankAccountSummary[]>();
		listBankAccountsMock.mockImplementation(async (a, c) =>
			a && c ? [BA, AUTRE_COMPTE] : lecture.promise,
		);
		updateBankAccountMock.mockRejectedValueOnce(conflict409());
		const avant = listCalls();
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(listCalls()).toBe(avant + 1));
		await expectInactives(r);

		lecture.reject(new Error('réseau coupé'));
		expect((await r.findByTestId('edit-conflict-reload-failed')).textContent).toContain('relecture impossible');
		await expectActives(r);
	});

	const GESTES: {
		nom: string;
		mock: { mockReturnValueOnce: (p: Promise<unknown>) => unknown };
		lancer: (r: Rendered) => Promise<void>;
		reussite: unknown;
		avantEnvoi?: (r: Rendered) => Promise<void>;
	}[] = [
		{
			nom: 'création',
			mock: createBankAccountMock,
			lancer: async (r) => {
				await fireEvent.click(await r.findByTestId('create-bank-account-button'));
				await fill(await r.findByTestId('form-bank-name'), 'Raiffeisen');
				await fill(await r.findByTestId('form-iban'), 'CH9300762011623852957');
				await fireEvent.change(await r.findByTestId('form-journal-account'), {
					target: { value: String(BANQUE.id) },
				});
				await fireEvent.click(await r.findByTestId('form-submit'));
			},
			reussite: {},
		},
		{
			nom: 'solde d’ouverture',
			mock: enterOpeningBalanceMock,
			lancer: async (r) => {
				await fireEvent.click(await r.findByTestId('opening-balance-button-5'));
				await fill(await r.findByTestId('row-opening-amount'), '100');
				await fireEvent.click(await r.findByTestId('opening-confirm-button'));
			},
			reussite: { entryNumber: 1, entryDate: '2026-01-01' },
		},
		{
			nom: 'archivage',
			mock: archiveBankAccountMock,
			lancer: async (r) => {
				await fireEvent.click(await r.findByTestId('archive-button-5'));
				await fireEvent.click(await r.findByTestId('archive-confirm-button'));
			},
			reussite: {},
		},
		{
			nom: 'clôture',
			mock: closeBankAccountMock,
			lancer: async (r) => {
				await fireEvent.click(await r.findByTestId('close-5'));
				await fireEvent.click(await r.findByTestId('close-confirm-button'));
			},
			reussite: {},
		},
		{
			nom: 'réouverture',
			mock: reopenBankAccountMock,
			avantEnvoi: async (r) => {
				listBankAccountsMock.mockResolvedValue([{ ...BA, closedOn: '2026-09-30' }, AUTRE_COMPTE]);
				await fireEvent.click(await r.findByTestId('toggle-closed'));
			},
			lancer: async (r) => {
				await fireEvent.click(await r.findByTestId('reopen-5'));
				await fireEvent.click(await r.findByTestId('reopen-confirm-button'));
			},
			reussite: {},
		},
	];

	it.each(GESTES.flatMap((g) => [[g.nom, 'accepté', g] as const, [g.nom, 'refusé', g] as const]))(
		'%s (%s par le serveur) : bascules inactives pendant l’envoi, actives ensuite (AC4)',
		async (_nom, issue, g) => {
			const r = render(Page);
			await r.findByTestId('edit-button-5');
			await g.avantEnvoi?.(r);
			const envoi = deferred<unknown>();
			g.mock.mockReturnValueOnce(envoi.promise);
			if (!g.avantEnvoi) await expectActives(r);
			await g.lancer(r);
			await expectInactives(r);
			cliquerLesBascules(r, listCalls());

			if (issue === 'accepté') envoi.resolve(g.reussite);
			else envoi.reject({ code: 'INTERNAL', message: 'refus du serveur', status: 500 });
			await expectActives(r);
		},
	);
});
