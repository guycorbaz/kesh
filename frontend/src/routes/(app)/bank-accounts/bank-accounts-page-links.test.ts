// Story 56-3 — la page des comptes bancaires : le compte comptable lié ouvre le grand livre (AC-3, B1),
// *Retour* rend les bascules « clos » et « archivés » (`snapshot`, AC-3), une réponse périmée est ignorée
// (numéro de séquence de `reload()`), et un formulaire modifié demande confirmation avant de partir (AC-9).
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+` dans `src/routes/`.
//
// ⚠️ Chaque cas nomme la mutation qu'il tue ; « Non configuré » est un filet (texte d'aujourd'hui).

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';

vi.mock('$app/environment', () => ({ browser: true }));
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void>, goto: vi.fn(async () => {}) }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: (...a: unknown[]) => (nav.goto as (...x: unknown[]) => Promise<void>)(...a),
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
}));
const listBankAccountsMock =
	vi.fn<(includeArchived?: boolean, includeClosed?: boolean) => Promise<BankAccountSummary[]>>();
const updateBankAccountMock = vi.fn<(id: number, payload: unknown) => Promise<unknown>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	enterOpeningBalance: vi.fn(),
	listBankAccounts: (a?: boolean, c?: boolean) => listBankAccountsMock(a, c),
	createBankAccount: vi.fn(),
	updateBankAccount: (id: number, payload: unknown) => updateBankAccountMock(id, payload),
	archiveBankAccount: vi.fn(),
	closeBankAccount: vi.fn(),
	reopenBankAccount: vi.fn(),
	updateBankAccountJournalLink: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: async () => ({ defaultReceivableAccountId: null, defaultPayableAccountId: null }),
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(),
}));

import Page from './+page.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';
import { resetUnsavedChangesForTests, unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';

function account(o: Partial<AccountResponse>): AccountResponse {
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
		...o,
	};
}
const accounts = [account({ id: 20, number: '1020', name: 'Banque' }), account({ id: 21, number: '1021', name: 'Banque BCV' })];

function ba(o: Partial<BankAccountSummary>): BankAccountSummary {
	return {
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
		isPrimary: true,
		journalAccountId: 20,
		version: 2,
		archived: false,
		closedOn: null,
		currentBalance: '0.00',
		lastTransactionDate: null,
		statementClosingBalance: null,
		statementDate: null,
		ledgerBalanceAtStatement: null,
		statementGap: null,
		...o,
	};
}
const LIE = ba({ id: 5 });
const ARCHIVE_COMPTE = account({ id: 99, number: '1099', name: 'Ancienne banque', active: false });
const ARCHIVE_LIE = ba({ id: 6, bankName: 'UBS', isPrimary: false, journalAccountId: 99 });
const ABSENT = ba({ id: 9, bankName: 'Migros', isPrimary: false, journalAccountId: 98 });
const NON_CONFIGURE = ba({ id: 7, bankName: 'Raiffeisen', isPrimary: false, journalAccountId: null });
const CLOS = ba({ id: 8, bankName: 'PostFinance', isPrimary: false, journalAccountId: 21, closedOn: '2026-09-30' });

/** Une navigation simulée, passée à tous les rappels `beforeNavigate` ; rend son `cancel`. */
function naviguer(type = 'link'): ReturnType<typeof vi.fn> {
	const n = { type, to: { url: new URL('http://localhost/reports?tab=general-ledger') }, cancel: vi.fn() };
	for (const fn of [...nav.before]) fn(n);
	return n.cancel;
}

function deferred<T>() {
	let resolve!: (v: T) => void;
	const promise = new Promise<T>((r) => (resolve = r));
	return { promise, resolve };
}

beforeEach(() => {
	vi.clearAllMocks();
	nav.before.length = 0;
	resetUnsavedChangesForTests();
	resetLinkPeriodCache();
	authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
	vi.mocked(listFiscalYears).mockResolvedValue([
		{ id: 1, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' } as FiscalYearResponse,
	]);
	// Le plan actif d'abord ; avec `includeArchived`, le compte archivé 99 s'y ajoute (le 98 n'existe nulle part).
	fetchAccountsMock.mockImplementation(async (includeArchived) =>
		includeArchived ? [...accounts, ARCHIVE_COMPTE] : accounts,
	);
	listBankAccountsMock.mockResolvedValue([LIE, ARCHIVE_LIE, ABSENT, NON_CONFIGURE]);
});
afterEach(() => {
	cleanup();
	authState.clearSession({ broadcast: false });
});

/** La part du rendu que lisent les aides (le type générique de `render` ne se passe pas tel quel). */
type Rendu = { getByTestId: (id: string) => HTMLElement };

async function lienDe(r: Rendu, id: number): Promise<HTMLElement> {
	await waitFor(() => expect(r.getByTestId(`journal-account-link-${id}`).tagName).toBe('A'));
	return r.getByTestId(`journal-account-link-${id}`);
}

describe('B1 — le compte comptable lié ouvre le grand livre (Story 56-3, AC-3)', () => {
	it('href sur l’exercice en cours, libellé d’aujourd’hui (mutation : lien absent)', async () => {
		const r = render(Page);
		const a = await lienDe(r, 5);
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=20&from=2026-01-01&to=2026-12-31');
		expect(a.textContent).toBe('1020 — Banque');
		// Le lien garde la classe par défaut : l'atténuation est celle de la cellule.
		expect(a.className).not.toContain('opacity-50');
	});

	it('compte archivé du plan : « numéro — nom (archivé) », lié (D3)', async () => {
		const r = render(Page);
		const a = await lienDe(r, 6);
		expect(a.textContent).toBe('1099 — Ancienne banque (archivé)');
		expect(a.getAttribute('href')).toContain('accountId=99&');
	});

	it('compte réellement absent : « (compte introuvable) » (73-1a, L-5), lié', async () => {
		const r = render(Page);
		const a = await lienDe(r, 9);
		expect(a.textContent).toBe('(compte introuvable)');
		expect(a.getAttribute('href')).toContain('accountId=98&');
	});

	it('(filet) « Non configuré » reste du texte', async () => {
		const r = render(Page);
		await lienDe(r, 5);
		const cell = r.getByTestId('journal-account-cell-7');
		expect(cell.querySelector('a')).toBeNull();
		expect(cell.textContent?.trim()).toBe('Non configuré');
	});
});

describe('Retour rend les bascules — `snapshot` (Story 56-3, AC-3)', () => {
	it('capture rend les deux bascules', async () => {
		const r = render(Page);
		await r.findByTestId('bank-accounts-list');
		await fireEvent.click(r.getByTestId('toggle-closed'));
		const snap = (r.component as unknown as { snapshot: { capture: () => unknown } }).snapshot;
		expect(snap.capture()).toEqual({ includeArchived: false, includeClosed: true });
	});

	it('restore({ includeClosed: true }) recharge avec les comptes clos (mutation : restore sans rechargement)', async () => {
		listBankAccountsMock.mockImplementation(async (_a, c) => (c ? [LIE, CLOS] : [LIE]));
		const r = render(Page);
		await r.findByTestId('bank-account-row-5');
		const snap = (r.component as unknown as { snapshot: { restore: (v: unknown) => void } }).snapshot;
		snap.restore({ includeArchived: false, includeClosed: true });
		expect(await r.findByTestId('bank-account-row-8')).toBeTruthy();
		expect(listBankAccountsMock).toHaveBeenCalledWith(false, true);
		expect(r.getByTestId('toggle-closed').textContent?.trim()).toBe('Masquer les comptes clos');
	});

	it('restore des bascules par défaut : aucune seconde lecture (revue P1, R1-4)', async () => {
		listBankAccountsMock.mockImplementation(async () => [LIE]);
		const r = render(Page);
		await r.findByTestId('bank-account-row-5');
		const avant = listBankAccountsMock.mock.calls.length;
		const snap = (r.component as unknown as { snapshot: { restore: (v: unknown) => void } }).snapshot;
		snap.restore({ includeArchived: false, includeClosed: false });
		await new Promise((res) => setTimeout(res, 0));
		expect(listBankAccountsMock.mock.calls.length).toBe(avant);
	});

	it('la réponse du montage, arrivée APRÈS celle du restore, est ignorée (mutation : numéro de séquence retiré)', async () => {
		const montage = deferred<BankAccountSummary[]>();
		const retour = deferred<BankAccountSummary[]>();
		listBankAccountsMock.mockImplementation((a, c) => {
			if (a && c) return Promise.resolve([LIE, CLOS]); // destinations de versement
			return c ? retour.promise : montage.promise;
		});
		const r = render(Page);
		const snap = (r.component as unknown as { snapshot: { restore: (v: unknown) => void } }).snapshot;
		snap.restore({ includeArchived: false, includeClosed: true });
		retour.resolve([LIE, CLOS]);
		await r.findByTestId('bank-account-row-8');
		montage.resolve([LIE]);
		await new Promise((res) => setTimeout(res, 20));
		expect(r.queryByTestId('bank-account-row-8')).not.toBeNull();
		expect(r.queryByText('Chargement…')).toBeNull();
	});
});

describe('La garde des modifications non enregistrées sur /bank-accounts (Story 56-3, AC-9)', () => {
	async function ouvrirModification(r: Rendu) {
		await lienDe(r, 5);
		await fireEvent.click(r.getByTestId('edit-button-5'));
		return r.getByTestId('edit-bank-name') as HTMLInputElement;
	}

	it('formulaire ouvert sans changement : le lien part', async () => {
		const r = render(Page);
		await ouvrirModification(r);
		expect(naviguer()).not.toHaveBeenCalled();
		expect(unsavedChanges.pending).toBeNull();
	});

	it('un champ changé : le lien ne part pas, le dialogue est demandé (mutation : garde absente)', async () => {
		const r = render(Page);
		const champ = await ouvrirModification(r);
		await fireEvent.input(champ, { target: { value: 'BCV Lausanne' } });
		expect(naviguer()).toHaveBeenCalled();
		expect(unsavedChanges.pending).not.toBeNull();
	});

	it('le champ remis à sa valeur : le lien part (mutation : « touché » au lieu de « différent »)', async () => {
		const r = render(Page);
		const champ = await ouvrirModification(r);
		await fireEvent.input(champ, { target: { value: 'BCV Lausanne' } });
		await fireEvent.input(champ, { target: { value: 'BCV' } });
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('création : un champ saisi retient, Annuler lève la garde', async () => {
		const r = render(Page);
		await lienDe(r, 5);
		await fireEvent.click(r.getByTestId('create-bank-account-button'));
		await fireEvent.input(r.getByTestId('form-bank-name'), { target: { value: 'Migros Bank' } });
		expect(naviguer('goto')).toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('form-cancel'));
		expect(naviguer('goto')).not.toHaveBeenCalled();
	});

	it('« Lier » : un autre compte choisi retient, le compte lié remis lève la garde (garde du formulaire)', async () => {
		const r = render(Page);
		await lienDe(r, 5);
		await fireEvent.click(r.getByTestId('link-button-5'));
		const select = r.getByTestId('journal-account-select') as HTMLSelectElement;
		await fireEvent.change(select, { target: { value: '21' } });
		expect(naviguer()).toHaveBeenCalled();
		await fireEvent.change(select, { target: { value: '20' } });
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('après un enregistrement réussi : le lien part', async () => {
		updateBankAccountMock.mockResolvedValue({});
		const r = render(Page);
		const champ = await ouvrirModification(r);
		await fireEvent.input(champ, { target: { value: 'BCV Lausanne' } });
		await fireEvent.click(r.getByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalled());
		await waitFor(() => expect(r.queryByTestId('edit-bank-name')).toBeNull());
		expect(naviguer()).not.toHaveBeenCalled();
	});
});

// Story 114-6 (#1860) — un échec de relecture des comptes archivés ne vide plus la liste des
// libellés : le compte archivé lié garde son nom.
describe('le compte archivé lié reste nommé quand la relecture échoue (Story 114-6, #1860)', () => {
	it('bascule « archivés » avec `fetchAccounts(true)` en échec : « 1099 — Ancienne banque (archivé) » reste', async () => {
		const r = render(Page);
		const avant = await lienDe(r, 6);
		expect(avant.textContent).toBe('1099 — Ancienne banque (archivé)');
		fetchAccountsMock.mockImplementation(async (includeArchived) => {
			if (includeArchived) throw new Error('lecture impossible');
			return accounts;
		});
		// Signal observable de la relecture appliquée : la liste « archivés compris » porte un compte
		// de plus. `reload` applique la liste des comptes et celle des libellés dans le même bloc
		// synchrone : dès que ce compte paraît, le sort de `labelAccounts` est joué (revue P1, L2).
		const TEMOIN = ba({ id: 10, bankName: 'Valiant', isPrimary: false, journalAccountId: 20 });
		listBankAccountsMock.mockImplementation(async (a) =>
			a ? [LIE, ARCHIVE_LIE, ABSENT, NON_CONFIGURE, TEMOIN] : [LIE, ARCHIVE_LIE, ABSENT, NON_CONFIGURE],
		);
		await fireEvent.click(r.getByTestId('toggle-archived'));
		expect((await lienDe(r, 10)).textContent).toBe('1020 — Banque');
		expect(listBankAccountsMock).toHaveBeenCalledWith(true, false);
		expect(fetchAccountsMock).toHaveBeenCalledWith(true);
		expect(r.getByTestId('journal-account-link-6').textContent).toBe('1099 — Ancienne banque (archivé)');
	});
});
