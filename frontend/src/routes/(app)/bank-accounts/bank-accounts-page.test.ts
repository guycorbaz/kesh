// Story 15-5b (AC13, choix C12 et C26) — tests Vitest de la page des comptes
// bancaires. Aucun test de page n'existait.
//
// Le défaut couvert est celui de #271, sur deux des trois surfaces du compte
// lié : un compte comptable lié AVANT de devenir non imputable (scindé en
// sous-comptes, règle 14-3a) disparaissait des options filtrées
// `active && postable`. Svelte 5 pose alors `selectedIndex = -1` — le champ
// s'affiche VIDE pour un lien qui existe — sans réécrire la variable.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe
// `+` dans `src/routes/` (patron des autres tests de page, `accounts-page.test.ts`).

import { describe, it, expect, vi, beforeEach, afterEach, type MockInstance } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

vi.mock('$app/environment', () => ({ browser: true }));
// Modifiable : la 120-5a change d'utilisateur pendant une relecture.
const auth = vi.hoisted(() => ({
	state: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth.state }));

// Story 28-4b — le repli est interpolé (`{ $date }`, `{ $amount }`), comme le
// ferait Fluent : le badge et l'avertissement de solde portent leur valeur.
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

// Story 28-4b (#642) — les deux booléens du filtre sont transmis au mock (T-b9).
const listBankAccountsMock =
	vi.fn<(includeArchived?: boolean, includeClosed?: boolean) => Promise<BankAccountSummary[]>>();
// Story 26-2a — les payloads de création et de modification sont inspectés.
const createBankAccountMock = vi.fn<(payload: unknown) => Promise<unknown>>();
const updateBankAccountMock = vi.fn<(id: number, payload: unknown) => Promise<unknown>>();
// Story 28-2 (revue P1 E-L5) — l'archivage est piloté pour le cas B4.
const archiveBankAccountMock = vi.fn<(id: number, version: number) => Promise<unknown>>();
// Story 28-4b (#642, AC11) — clôture et réouverture.
const closeBankAccountMock =
	vi.fn<(id: number, version: number, closedOn: string) => Promise<unknown>>();
const reopenBankAccountMock = vi.fn<(id: number, version: number) => Promise<unknown>>();
// Story 34-2 (#533) — la saisie du solde d'ouverture d'un compte existant.
const enterOpeningBalanceMock = vi.fn<(id: number, payload: unknown) => Promise<unknown>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	enterOpeningBalance: (id: number, payload: unknown) => enterOpeningBalanceMock(id, payload),
	listBankAccounts: (includeArchived?: boolean, includeClosed?: boolean) =>
		listBankAccountsMock(includeArchived, includeClosed),
	createBankAccount: (payload: unknown) => createBankAccountMock(payload),
	updateBankAccount: (id: number, payload: unknown) => updateBankAccountMock(id, payload),
	archiveBankAccount: (id: number, version: number) => archiveBankAccountMock(id, version),
	closeBankAccount: (id: number, version: number, closedOn: string) =>
		closeBankAccountMock(id, version, closedOn),
	reopenBankAccount: (id: number, version: number) => reopenBankAccountMock(id, version),
	updateBankAccountJournalLink: vi.fn(),
}));

// Story 15-6c (AC7) : la page lit les réglages pour écarter les comptes de
// créance désignés. Par défaut, aucun compte désigné : les tests de la 15-5b
// gardent leur sens.
const getInvoiceSettingsMock = vi.fn<() => Promise<Record<string, unknown>>>();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
}));

import { toast } from 'svelte-sonner';
import { providerMenu } from '$lib/features/bank-accounts/provider-menu.svelte';
import { formatChfBalance, formatChfExact } from '$lib/features/bank-accounts/format';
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

/** 1020 lié, puis devenu non imputable ; 1021 est son sous-compte imputable. */
const LINKED_NON_POSTABLE = account({ id: 20, number: '1020', name: 'Banque', postable: false });
const accounts: AccountResponse[] = [
	LINKED_NON_POSTABLE,
	account({ id: 21, number: '1021', name: 'Banque BCV', parentId: 20 }),
];

const bankAccount: BankAccountSummary = {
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
	journalAccountId: LINKED_NON_POSTABLE.id,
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

describe('page des comptes bancaires — compte lié devenu non imputable (Story 15-5b, AC13)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		fetchAccountsMock.mockResolvedValue(accounts);
		listBankAccountsMock.mockResolvedValue([bankAccount]);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
	});

	it('reste affiché et sélectionné dans le formulaire de modification', async () => {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('edit-button-5'));
		const select = (await findByTestId('edit-journal-account')) as HTMLSelectElement;
		expect(select.selectedIndex).toBeGreaterThan(-1);
		expect(select.value).toBe(String(LINKED_NON_POSTABLE.id));
		expect(select.selectedOptions[0].textContent).toContain('1020');
	});

	it('reste affiché et sélectionné dans le formulaire de lien', async () => {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('link-button-5'));
		const select = (await findByTestId('journal-account-select')) as HTMLSelectElement;
		expect(select.selectedIndex).toBeGreaterThan(-1);
		expect(select.selectedOptions[0].textContent).toContain('1020');
	});

	it("n'offre pas le compte non imputable quand il n'est pas la valeur en place", async () => {
		listBankAccountsMock.mockResolvedValue([{ ...bankAccount, journalAccountId: null }]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('edit-button-5'));
		const select = (await findByTestId('edit-journal-account')) as HTMLSelectElement;
		const labels = Array.from(select.options).map((o) => o.textContent ?? '');
		expect(labels.some((l) => l.includes('1020'))).toBe(false);
		expect(labels.some((l) => l.includes('1021'))).toBe(true);
	});
});

describe('page des comptes bancaires — comptes de créance désignés (Story 15-6c, AC7)', () => {
	const RECEIVABLE = account({ id: 30, number: '1100', name: 'Débiteurs' });
	const PAYABLE = account({ id: 31, number: '2000', name: 'Créanciers', accountType: 'Liability' });
	const BANK = account({ id: 32, number: '1020', name: 'Banque' });

	beforeEach(() => {
		vi.clearAllMocks();
		fetchAccountsMock.mockResolvedValue([BANK, RECEIVABLE, PAYABLE]);
		listBankAccountsMock.mockResolvedValue([{ ...bankAccount, journalAccountId: null }]);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: RECEIVABLE.id,
			defaultPayableAccountId: PAYABLE.id,
		});
	});

	/** Ouvre le formulaire `button` et rend son `<select>` (un rendu par formulaire : les modes s'excluent). */
	async function openSelect(button: string, select: string): Promise<HTMLSelectElement> {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId(button));
		return (await findByTestId(select)) as HTMLSelectElement;
	}

	function labelsOf(select: HTMLSelectElement): string[] {
		return Array.from(select.options).map((o) => o.textContent ?? '');
	}

	// Création : revue de code P1 (A3) — le select du formulaire de création de la
	// page, ajouté aux deux autres (modification ; lien, dans BankAccountJournalLinkForm).
	it.each([
		['création', 'create-bank-account-button', 'form-journal-account'],
		['modification', 'edit-button-5', 'edit-journal-account'],
		['lien', 'link-button-5', 'journal-account-select'],
	])("le <select> du formulaire de %s n'offre ni le compte débiteurs ni le compte créanciers", async (_cas, button, select) => {
		const labels = labelsOf(await openSelect(button, select));
		expect(labels.some((l) => l.includes('1020'))).toBe(true);
		expect(labels.some((l) => l.includes('1100'))).toBe(false);
		expect(labels.some((l) => l.includes('2000'))).toBe(false);
	});

	it.each([
		['modification', 'edit-button-5', 'edit-journal-account'],
		['lien', 'link-button-5', 'journal-account-select'],
	])('un lien existant vers le compte débiteurs reste affiché (formulaire de %s)', async (_cas, button, select) => {
		listBankAccountsMock.mockResolvedValue([{ ...bankAccount, journalAccountId: RECEIVABLE.id }]);
		const el = await openSelect(button, select);
		await waitFor(() => expect(el.selectedIndex).toBeGreaterThan(-1));
		expect(el.selectedOptions[0].textContent).toContain('1100');
	});

	it('réglages illisibles : menus non filtrés, page affichée', async () => {
		getInvoiceSettingsMock.mockRejectedValue(new Error('403'));
		const labels = labelsOf(await openSelect('edit-button-5', 'edit-journal-account'));
		expect(labels.some((l) => l.includes('1100'))).toBe(true);
		expect(labels.some((l) => l.includes('2000'))).toBe(true);
	});
});

describe('page des comptes bancaires — description (Story 26-2a, AC7)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		fetchAccountsMock.mockResolvedValue(accounts);
		listBankAccountsMock.mockResolvedValue([bankAccount]);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
		createBankAccountMock.mockResolvedValue({});
		updateBankAccountMock.mockResolvedValue({});
	});

	async function fill(el: HTMLElement, value: string) {
		await fireEvent.input(el, { target: { value } });
	}

	async function openCreateAndFill(description: string) {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('create-bank-account-button'));
		await fill(await r.findByTestId('form-bank-name'), 'UBS');
		await fill(await r.findByTestId('form-description'), description);
		await fill(await r.findByTestId('form-iban'), 'CH3908704016075473007');
		await fireEvent.click(await r.findByTestId('form-submit'));
		await waitFor(() => expect(createBankAccountMock).toHaveBeenCalledTimes(1));
		return createBankAccountMock.mock.calls[0][0] as Record<string, unknown>;
	}

	it('création avec description : le payload la porte', async () => {
		const payload = await openCreateAndFill('Épargne');
		expect(payload.description).toBe('Épargne');
	});

	it('création sans description : le champ est présent, à null', async () => {
		const payload = await openCreateAndFill('   ');
		expect('description' in payload).toBe(true);
		expect(payload.description).toBeNull();
	});

	it('le champ de création borne la saisie à 60 caractères et porte son aide', async () => {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('create-bank-account-button'));
		expect((await findByTestId('form-description')).getAttribute('maxlength')).toBe('60');
		expect((await findByTestId('form-description-help')).textContent).toContain(
			'60 caractères au plus',
		);
	});

	it('édition : préremplit la description, puis l’efface (payload null)', async () => {
		listBankAccountsMock.mockResolvedValue([{ ...bankAccount, description: 'Personnel' }]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('edit-button-5'));
		const input = (await findByTestId('edit-description')) as HTMLInputElement;
		expect(input.value).toBe('Personnel');
		expect(input.getAttribute('maxlength')).toBe('60');
		await fill(input, '');
		await fireEvent.click(await findByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(1));
		const [id, payload] = updateBankAccountMock.mock.calls[0] as [number, Record<string, unknown>];
		expect(id).toBe(5);
		expect('description' in payload).toBe(true);
		expect(payload.description).toBeNull();
	});

	it('édition qui garde la description : le payload la renvoie', async () => {
		listBankAccountsMock.mockResolvedValue([{ ...bankAccount, description: 'Personnel' }]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('edit-button-5'));
		await fireEvent.click(await findByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(1));
		const [, payload] = updateBankAccountMock.mock.calls[0] as [number, Record<string, unknown>];
		expect(payload.description).toBe('Personnel');
	});

	it('la cellule « Banque » nomme le compte avec sa description', async () => {
		listBankAccountsMock.mockResolvedValue([{ ...bankAccount, description: 'Personnel' }]);
		const { findByTestId } = render(Page);
		expect((await findByTestId('bank-account-name-5')).textContent).toBe('BCV — Personnel');
	});

	it('sans description, la cellule affiche la banque seule', async () => {
		const { findByTestId } = render(Page);
		expect((await findByTestId('bank-account-name-5')).textContent).toBe('BCV');
	});
});

// Story 28-2 (#520, AC9 — B1) — un rejet du chargement de la liste qui n'est pas
// une `ApiError` affiche le générique traduit, ni « Error: boom » ni
// « [object Object] » (site `Promise.allSettled`, `baResult.reason`).
describe('page des comptes bancaires — échec imprévu du chargement (Story 28-2, B1)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		vi.spyOn(console, 'error').mockImplementation(() => {});
		fetchAccountsMock.mockResolvedValue(accounts);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
	});

	it('rejet non-ApiError de listBankAccounts → le générique', async () => {
		listBankAccountsMock.mockRejectedValue(new Error('boom'));
		const { findByTestId } = render(Page);
		const erreur = await findByTestId('load-error');
		expect(erreur.textContent).toBe('Erreur inattendue.');
		expect(erreur.textContent).not.toContain('boom');
		expect(erreur.textContent).not.toContain('[object Object]');
	});

	it('rejet ApiError de listBankAccounts → son message', async () => {
		listBankAccountsMock.mockRejectedValue({ code: 'FORBIDDEN', message: 'Accès refusé.', status: 403 });
		const { findByTestId } = render(Page);
		expect((await findByTestId('load-error')).textContent).toBe('Accès refusé.');
	});
});

// Story 28-2 (revue P1 E-L5 — B2, B3, B4) — les trois autres sites du fichier, sur
// un rejet qui n'est pas une `ApiError` : création, modification, archivage.
describe('page des comptes bancaires — échec imprévu d’une écriture (Story 28-2, B2-B4)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		vi.spyOn(console, 'error').mockImplementation(() => {});
		fetchAccountsMock.mockResolvedValue(accounts);
		listBankAccountsMock.mockResolvedValue([bankAccount]);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
	});

	async function fill(el: HTMLElement, value: string) {
		await fireEvent.input(el, { target: { value } });
	}

	// Story 119-2 (#1359) — un rejet qui n'est pas une `ApiError` laisse l'issue inconnue : l'avis
	// remplace le message générique (détail dans `bank-accounts-create-unknown-page.test.ts`).
	it('B2 — création rejetée hors ApiError → l’avis d’issue inconnue, sans le texte de l’exception', async () => {
		createBankAccountMock.mockRejectedValue(new Error('boom'));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('create-bank-account-button'));
		await fill(await r.findByTestId('form-bank-name'), 'UBS');
		await fill(await r.findByTestId('form-iban'), 'CH3908704016075473007');
		await fireEvent.click(await r.findByTestId('form-submit'));
		await waitFor(() => expect(createBankAccountMock).toHaveBeenCalledTimes(1));
		const avis = await r.findByTestId('form-create-unknown');
		expect(avis.textContent).toContain('le compte a peut-être été créé');
		expect(avis.textContent).not.toContain('boom');
		expect(r.queryByTestId('form-error')).toBeNull();
	});

	it('B3 — modification rejetée hors ApiError → le générique dans le formulaire', async () => {
		updateBankAccountMock.mockRejectedValue(new TypeError('Failed to fetch'));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('edit-button-5'));
		await fireEvent.click(await r.findByTestId('edit-form-submit'));
		await waitFor(() => expect(updateBankAccountMock).toHaveBeenCalledTimes(1));
		const erreur = await r.findByTestId('edit-form-error');
		expect(erreur.textContent).toBe('Erreur inattendue.');
		expect(erreur.textContent).not.toContain('Failed to fetch');
	});

	// Story 73-1a (#984, D2) : le refus de l'archivage s'affiche dans le dialogue (`archive-error`),
	// non plus en toast — le toast disparaît, et le clic suivant doit se faire sur ce qui est lu.
	it('B4 — archivage rejeté hors ApiError → le générique dans le dialogue', async () => {
		archiveBankAccountMock.mockRejectedValue(new Error('boom'));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('archive-button-5'));
		await fireEvent.click(await r.findByTestId('archive-confirm-button'));
		await waitFor(() => expect(archiveBankAccountMock).toHaveBeenCalledWith(5, 2));
		expect((await r.findByTestId('archive-error')).textContent).toBe('Erreur inattendue.');
		expect(toast.error).not.toHaveBeenCalled();
	});
});

// Story 28-4b (#642, AC11) — clore et rouvrir un compte bancaire. T-b5 à T-b9 de la
// fiche. Trois comptes synthétiques : le principal (5), un compte ouvert (6), un
// compte clos (7). IBAN de test, aucune donnée réelle.
describe('page des comptes bancaires — clôture (Story 28-4b, AC11)', () => {
	const PRINCIPAL: BankAccountSummary = { ...bankAccount, id: 5, isPrimary: true, version: 2 };
	const OUVERT: BankAccountSummary = {
		...bankAccount,
		id: 6,
		bankName: 'UBS',
		iban: 'CH5604835012345678009',
		isPrimary: false,
		journalAccountId: null,
		version: 3,
		currentBalance: '125.50',
	};
	const CLOS: BankAccountSummary = {
		...bankAccount,
		id: 7,
		bankName: 'PostFinance',
		iban: 'CH4431999123000889012',
		isPrimary: false,
		journalAccountId: null,
		version: 4,
		closedOn: '2026-09-30',
	};

	/** La date locale du jour, `AAAA-MM-JJ` (ce que le champ doit préremplir). */
	function aujourdhui(): string {
		const d = new Date();
		return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
	}

	beforeEach(() => {
		vi.clearAllMocks();
		vi.spyOn(console, 'error').mockImplementation(() => {});
		fetchAccountsMock.mockResolvedValue(accounts);
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, OUVERT, CLOS]);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
		closeBankAccountMock.mockResolvedValue({});
		reopenBankAccountMock.mockResolvedValue({});
	});

	// T-b5 — une ligne close : badge daté au format suisse, seule action « Rouvrir ».
	it('une ligne close porte le badge daté et la seule action Rouvrir', async () => {
		const r = render(Page);
		const badge = await r.findByTestId('closed-badge-7');
		expect(badge.textContent?.trim()).toBe('Clos le 30.09.2026');
		expect(r.getByTestId('reopen-7')).toBeTruthy();
		for (const absent of ['close-7', 'link-button-7', 'edit-button-7', 'archive-button-7']) {
			expect(r.queryByTestId(absent)).toBeNull();
		}
		// Atténuée comme une archivée — ses cellules de données, non son action : « Rouvrir »
		// reste pleinement lisible (recette visuelle, C-28-4-46).
		expect(r.getByTestId('balance-cell-7').className).toContain('opacity-50');
		expect(r.getByTestId('reopen-7').closest('td')?.className).not.toContain('opacity-50');
		expect(r.getByTestId('bank-account-row-7').className).not.toContain('opacity-50');
		// Une ligne ouverte : « Clore », et pas « Rouvrir ».
		expect(r.getByTestId('close-6')).toBeTruthy();
		expect(r.queryByTestId('reopen-6')).toBeNull();
		expect(r.queryByTestId('closed-badge-6')).toBeNull();
	});

	// T-b6 — le principal : « Clore » désactivé, expliqué en `title` et en aide.
	it('sur le compte principal, Clore est désactivé et expliqué', async () => {
		const r = render(Page);
		const bouton = (await r.findByTestId('close-5')) as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);
		expect(bouton.getAttribute('title')).toContain("désignez d'abord un autre compte principal");
		expect(r.getByTestId('close-primary-hint-5').textContent).toContain(
			"désignez d'abord un autre compte principal",
		);
		expect((r.getByTestId('close-6') as HTMLButtonElement).disabled).toBe(false);
		expect(r.queryByTestId('close-primary-hint-6')).toBeNull();
	});

	// T-b7 — dialogue : date locale préremplie ; avertissement si solde ≠ 0.
	it('le dialogue préremplit la date du jour et avertit d’un solde non nul', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		const date = (await r.findByTestId('close-date')) as HTMLInputElement;
		expect(date.type).toBe('date');
		expect(date.value).toBe(aujourdhui());
		const avertissement = r.getByTestId('close-balance-warning');
		expect(avertissement.textContent).toContain('125.50');
		expect(avertissement.textContent).toContain('vérifiez-le avant de clore');
	});

	// Story 94-10 (#1953, AC-4) — la colonne solde et l'avertissement de clôture au-dessus de
	// mille : apostrophe des milliers, jamais l'espace fine.
	it('solde de plus de mille : tableau et avertissement de clôture à l’apostrophe', async () => {
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, { ...OUVERT, currentBalance: '18450.30' }]);
		const r = render(Page);
		const cellule = (await r.findByTestId('balance-cell-6')).textContent ?? '';
		expect(cellule).toContain('18\u2019450.30\u00a0CHF');
		await fireEvent.click(r.getByTestId('close-6'));
		const avertissement = (await r.findByTestId('close-balance-warning')).textContent ?? '';
		expect(avertissement).toContain('18\u2019450.30\u00a0CHF');
		expect(cellule + avertissement).not.toContain(String.fromCharCode(0x202f));
	});

	it.each([
		['nul', '0.00'],
		['nul négatif', '-0.00'],
		['absent', null],
	])('solde %s : aucun avertissement', async (_cas, solde) => {
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, { ...OUVERT, currentBalance: solde }]);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await r.findByTestId('close-confirm');
		expect(r.queryByTestId('close-balance-warning')).toBeNull();
	});

	// T-b3 côté écran — la date saisie part au serveur avec la version.
	it('confirmer envoie la version et la date choisie', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await fireEvent.input(await r.findByTestId('close-date'), { target: { value: '2026-08-31' } });
		await fireEvent.click(r.getByTestId('close-confirm-button'));
		await waitFor(() => expect(closeBankAccountMock).toHaveBeenCalledWith(6, 3, '2026-08-31'));
	});

	it('Annuler ferme le dialogue sans rien envoyer', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await fireEvent.click(await r.findByTestId('close-cancel-button'));
		expect(r.queryByTestId('close-confirm')).toBeNull();
		expect(closeBankAccountMock).not.toHaveBeenCalled();
	});

	// T-b8 — un refus du serveur s'affiche par son message, jamais « [object Object] ».
	it('un refus 412 s’affiche par le message du serveur', async () => {
		const message =
			// Story v016-2b (#816) : le message récrit par la 2a (`fr-CH`, relevés importés ou saisis).
			"Ce compte porte des transactions de relevés, importés ou saisis, qui ne sont pas rapprochées. Rapprochez-les, ou supprimez le relevé s'il ne contient aucune transaction rapprochée, avant de clore le compte.";
		closeBankAccountMock.mockRejectedValue({
			code: 'BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS',
			message,
			status: 412,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		const erreur = await r.findByTestId('close-error');
		expect(erreur.textContent).toBe(message);
		expect(erreur.textContent).not.toContain('[object Object]');
		// Le dialogue reste ouvert : l'utilisateur lit le refus là où il a agi.
		expect(r.getByTestId('close-confirm')).toBeTruthy();
	});

	it('un rejet hors ApiError s’affiche par le générique', async () => {
		closeBankAccountMock.mockRejectedValue(new Error('boom'));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		expect((await r.findByTestId('close-error')).textContent).toBe('Erreur inattendue.');
	});

	// T-b9 — la bascule des clos : masqués par défaut, demandés au clic.
	it('la bascule Afficher les comptes clos recharge la liste avec includeClosed', async () => {
		const r = render(Page);
		const bascule = await r.findByTestId('toggle-closed');
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenCalledWith(false, false));
		expect(bascule.textContent?.trim()).toBe('Afficher les comptes clos');
		await fireEvent.click(bascule);
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(false, true));
		expect((await r.findByTestId('toggle-closed')).textContent?.trim()).toBe('Masquer les comptes clos');
	});

	// Toast de succès : il dit où retrouver le compte quand les clos sont masqués.
	it('après clôture, clos masqués : le toast dit comment retrouver le compte', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		await waitFor(() =>
			expect(toast.success).toHaveBeenCalledWith(
				'Compte clos. Affichez les comptes clos pour le retrouver.',
			),
		);
	});

	it('après clôture, clos affichés : le toast simple', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-closed'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(false, true));
		await fireEvent.click(await r.findByTestId('close-6'));
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		await waitFor(() => expect(toast.success).toHaveBeenCalledWith('Compte bancaire clos.'));
	});

	// Réouverture : une phrase, Annuler / Rouvrir ; le geste part avec la version.
	it('rouvrir un compte clos envoie sa version', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('reopen-7'));
		expect((await r.findByTestId('reopen-confirm')).textContent).toContain('Rouvrir ce compte bancaire');
		await fireEvent.click(r.getByTestId('reopen-confirm-button'));
		await waitFor(() => expect(reopenBankAccountMock).toHaveBeenCalledWith(7, 4));
		await waitFor(() => expect(toast.success).toHaveBeenCalledWith('Compte bancaire rouvert.'));
	});

	it('un refus de la réouverture s’affiche par le message du serveur', async () => {
		reopenBankAccountMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'Le compte a été modifié entre-temps.',
			status: 409,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('reopen-7'));
		await fireEvent.click(await r.findByTestId('reopen-confirm-button'));
		expect((await r.findByTestId('reopen-error')).textContent).toBe(
			'Le compte a été modifié entre-temps.',
		);
	});

	// ── Revue de code P1 (2026-10-13) ────────────────────────────────────────────

	// B-1 = E-4, refait à la passe ciblée P2 (M1) — la classe « mode orphelin » se ferme
	// à la fin de `reload()` : un mode qui vise un compte absent de la liste relue se
	// referme, avec un message ; sans quoi les actions de TOUTES les lignes disparaissaient
	// (garde `mode.kind === 'none'`). Ici par une bascule qui masque le compte visé.
	it.each([['toggle-closed'], ['toggle-archived']])(
		'%s qui masque le compte d’un dialogue ouvert le referme, avec un message',
		async (bascule) => {
			const r = render(Page);
			await fireEvent.click(await r.findByTestId('reopen-7'));
			await r.findByTestId('reopen-confirm');
			listBankAccountsMock.mockResolvedValue([PRINCIPAL, OUVERT]);
			await fireEvent.click(r.getByTestId(bascule));
			await waitFor(() => expect(r.queryByTestId('reopen-confirm')).toBeNull());
			expect(await r.findByTestId('close-6')).toBeTruthy();
			expect((await r.findByTestId('bank-accounts-stale-notice')).textContent).toContain(
				"n'est plus affiché",
			);
		},
	);

	// P2 ciblée (C-28-4-51) — un geste RÉUSSI qui retire son compte de la liste (clôture,
	// clos masqués) n'est pas annoncé comme un changement survenu ailleurs.
	it('une clôture réussie, clos masqués, ne déclenche pas le message « n’est plus affiché »', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		listBankAccountsMock.mockResolvedValue([PRINCIPAL]);
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		await waitFor(() => expect(r.queryByTestId('bank-account-row-6')).toBeNull());
		expect(r.queryByTestId('close-confirm')).toBeNull();
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	// P3 ciblée (M1) — de même pour l'archivage : le compte archivé quitte la liste
	// (archivés masqués), sans message.
	it('un archivage réussi, archivés masqués, ne déclenche pas le message « n’est plus affiché »', async () => {
		archiveBankAccountMock.mockResolvedValue({});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('archive-button-6'));
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, CLOS]);
		await fireEvent.click(await r.findByTestId('archive-confirm-button'));
		await waitFor(() => expect(r.queryByTestId('bank-account-row-6')).toBeNull());
		expect(r.queryByTestId('archive-confirm')).toBeNull();
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	// P3 ciblée (L1) — le message s'efface à la relecture réussie suivante.
	it('le message « n’est plus affiché » s’efface au rechargement suivant', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('reopen-7'));
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, OUVERT]);
		await fireEvent.click(r.getByTestId('toggle-closed'));
		await r.findByTestId('bank-accounts-stale-notice');
		await fireEvent.click(r.getByTestId('toggle-closed'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(false, false));
		await r.findByTestId('close-6');
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	// P2 ciblée (L1) — une bascule ne referme plus un mode dont le compte reste visible,
	// ni un formulaire de création, qui ne vise aucun compte.
	it('une bascule conserve le formulaire de création et sa saisie', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('create-bank-account-button'));
		await fireEvent.input(await r.findByTestId('form-bank-name'), { target: { value: 'UBS' } });
		await fireEvent.click(r.getByTestId('toggle-closed'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(false, true));
		expect(((await r.findByTestId('form-bank-name')) as HTMLInputElement).value).toBe('UBS');
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	it('une bascule conserve un dialogue dont le compte reste visible', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		await r.findByTestId('close-confirm');
		await fireEvent.click(r.getByTestId('toggle-archived'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(true, false));
		expect(await r.findByTestId('close-confirm')).toBeTruthy();
		expect(r.queryByTestId('bank-accounts-stale-notice')).toBeNull();
	});

	// P2 ciblée (M1) — le conflit de version recharge la liste ; si le compte n'y est plus
	// (clos ailleurs, clos masqués ici), le dialogue se referme avec le message.
	it('un conflit de version dont le compte a disparu referme le dialogue, avec un message', async () => {
		closeBankAccountMock.mockRejectedValueOnce({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'Conflit de version — la ressource a été modifiée',
			status: 409,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		listBankAccountsMock.mockResolvedValue([PRINCIPAL]);
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		await waitFor(() => expect(r.queryByTestId('close-confirm')).toBeNull());
		expect(await r.findByTestId('bank-accounts-stale-notice')).toBeTruthy();
		expect(await r.findByTestId('edit-button-5')).toBeTruthy();
	});

	// B-2 — un conflit de version recharge la liste : le second essai part avec la
	// version relue, non avec la périmée.
	it('un conflit de version recharge la liste, et le second essai envoie la version relue', async () => {
		closeBankAccountMock.mockRejectedValueOnce({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'Conflit de version — la ressource a été modifiée',
			status: 409,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, { ...OUVERT, version: 9 }, CLOS]);
		await fireEvent.click(await r.findByTestId('close-confirm-button'));
		expect((await r.findByTestId('close-error')).textContent).toContain('Conflit de version');
		// Deux lectures de la liste de l'écran ; la lecture des destinations de versement
		// (`(true, true)`, revue P3 de 40-7d) n'est pas comptée.
		await waitFor(() =>
			expect(listBankAccountsMock.mock.calls.filter(([a, c]) => !(a && c))).toHaveLength(2),
		);
		await fireEvent.click(r.getByTestId('close-confirm-button'));
		await waitFor(() => expect(closeBankAccountMock).toHaveBeenLastCalledWith(6, 9, expect.any(String)));
	});

	// E-1 — la date préremplie est la date LOCALE : à 00:30 à Zurich, l'UTC dit encore la
	// veille. Horloge figée (seul `Date` est simulé, les attentes de testing-library
	// gardent leurs minuteries) et fuseau épinglé par `process.env.TZ`, que Node relit
	// à chaque calcul de date.
	it('la date préremplie est la date locale, non la date UTC (00:30 à Zurich)', async () => {
		const tz = process.env.TZ;
		process.env.TZ = 'Europe/Zurich';
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(new Date('2026-10-13T22:30:00Z'));
		try {
			// Le montage est-il celui que l'on croit ? 22:30 UTC = 00:30 le 14 à Zurich.
			expect(new Date().getDate()).toBe(14);
			expect(new Date().toISOString().slice(0, 10)).toBe('2026-10-13');
			const r = render(Page);
			await fireEvent.click(await r.findByTestId('close-6'));
			expect(((await r.findByTestId('close-date')) as HTMLInputElement).value).toBe('2026-10-14');
		} finally {
			vi.useRealTimers();
			if (tz === undefined) delete process.env.TZ;
			else process.env.TZ = tz;
		}
	});

	// E-2 — une date vidée désactive la confirmation.
	it('une date de clôture vidée désactive Clore le compte', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('close-6'));
		const bouton = (await r.findByTestId('close-confirm-button')) as HTMLButtonElement;
		expect(bouton.disabled).toBe(false);
		await fireEvent.input(r.getByTestId('close-date'), { target: { value: '' } });
		await waitFor(() => expect(bouton.disabled).toBe(true));
	});

	// E-3 — les deux bascules se composent.
	it('les deux bascules se composent : archivés puis clos → (true, true)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-archived'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(true, false));
		await fireEvent.click(await r.findByTestId('toggle-closed'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(true, true));
	});

	// E-3 — un compte archivé ET clos (base restaurée) : deux badges, aucune action.
	it('un compte archivé et clos porte les deux badges et aucune action', async () => {
		listBankAccountsMock.mockResolvedValue([PRINCIPAL, { ...CLOS, archived: true }]);
		const r = render(Page);
		expect(await r.findByTestId('archived-badge-7')).toBeTruthy();
		expect(r.getByTestId('closed-badge-7')).toBeTruthy();
		for (const absent of ['reopen-7', 'close-7', 'archive-button-7', 'edit-button-7']) {
			expect(r.queryByTestId(absent)).toBeNull();
		}
	});

	// A-L6 — liste vide, comptes clos ou archivés masqués : le message dit où les trouver.
	it('liste vide avec les clos masqués : le message renvoie aux bascules', async () => {
		listBankAccountsMock.mockResolvedValue([]);
		const r = render(Page);
		expect((await r.findByTestId('bank-accounts-empty')).textContent).toContain(
			'Les comptes clos ou archivés éventuels sont masqués',
		);
	});

	// P2 ciblée (L2) — une seule bascule active : le message ne nomme que ce qui est masqué.
	it.each([
		['toggle-closed', [false, true], 'Les comptes archivés éventuels sont masqués'],
		['toggle-archived', [true, false], 'Les comptes clos éventuels sont masqués'],
	] as const)(
		'liste vide après %s : le message ne nomme que ce qui reste masqué',
		async (bascule, appel, attendu) => {
			listBankAccountsMock.mockResolvedValue([]);
			const r = render(Page);
			await fireEvent.click(await r.findByTestId(bascule));
			await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(...appel));
			const texte = (await r.findByTestId('bank-accounts-empty')).textContent ?? '';
			expect(texte).toContain(attendu);
			expect(texte).not.toContain('clos ou archivés');
		},
	);

	it('liste vide, clos et archivés affichés : aucun compte configuré', async () => {
		listBankAccountsMock.mockResolvedValue([]);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('toggle-closed'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(false, true));
		await fireEvent.click(await r.findByTestId('toggle-archived'));
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenLastCalledWith(true, true));
		expect((await r.findByTestId('bank-accounts-empty')).textContent?.trim()).toBe(
			'Aucun compte bancaire configuré.',
		);
	});
});

// Story 34-2 (#533, AC-7) — le solde d'ouverture : au formulaire de création, dès
// qu'un compte du plan est lié ; puis par l'action de ligne d'un compte ouvert et lié.
// Comptes synthétiques : 1020 Banque (actif), 2100 Découvert (passif).
describe("page des comptes bancaires — solde d'ouverture (Story 34-2, AC-7)", () => {
	const BANQUE = account({ id: 40, number: '1020', name: 'Banque' });
	const DECOUVERT = account({ id: 41, number: '2100', name: 'Découvert', accountType: 'Liability' });
	const LIE: BankAccountSummary = { ...bankAccount, id: 8, journalAccountId: BANQUE.id, isPrimary: false };
	const NON_LIE: BankAccountSummary = { ...bankAccount, id: 9, journalAccountId: null, isPrimary: false };

	beforeEach(() => {
		vi.clearAllMocks();
		fetchAccountsMock.mockResolvedValue([BANQUE, DECOUVERT]);
		listBankAccountsMock.mockResolvedValue([LIE, NON_LIE]);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
		createBankAccountMock.mockResolvedValue({ account: LIE, openingEntry: null });
	});

	async function fill(el: HTMLElement, value: string) {
		await fireEvent.input(el, { target: { value } });
	}

	async function openCreate() {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('create-bank-account-button'));
		await fill(await r.findByTestId('form-bank-name'), 'UBS');
		await fill(await r.findByTestId('form-iban'), 'CH3908704016075473007');
		return r;
	}

	async function link(r: Awaited<ReturnType<typeof openCreate>>, id: number) {
		await fireEvent.change(r.getByTestId('form-journal-account'), { target: { value: String(id) } });
	}

	async function submitted(r: Awaited<ReturnType<typeof openCreate>>) {
		await fireEvent.click(r.getByTestId('form-submit'));
		await waitFor(() => expect(createBankAccountMock).toHaveBeenCalledTimes(1));
		return createBankAccountMock.mock.calls[0][0] as Record<string, unknown>;
	}

	it('sans compte lié, les champs sont masqués et rien n’est envoyé', async () => {
		const r = await openCreate();
		expect(r.queryByTestId('form-opening-amount')).toBeNull();
		const payload = await submitted(r);
		expect('openingBalance' in payload).toBe(false);
	});

	it('un compte d’actif lié : les champs, l’aide et la conséquence apparaissent, sens Avoir', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		expect(await r.findByTestId('form-opening-amount')).toBeTruthy();
		expect(((await r.findByTestId('form-opening-side')) as HTMLSelectElement).value).toBe('debit');
		expect(r.getByTestId('form-opening-help').textContent).toContain('premier jour du premier exercice');
		expect(r.getByTestId('form-opening-help').textContent).toContain('Bénéfice/perte reporté');
		expect(r.getByTestId('form-opening-consequence').textContent).toContain(
			'ce solde la retire',
		);
	});

	it('un compte de passif lié : sens Dette présélectionné, envoyé en crédit', async () => {
		const r = await openCreate();
		await link(r, DECOUVERT.id);
		await waitFor(() =>
			expect((r.getByTestId('form-opening-side') as HTMLSelectElement).value).toBe('credit'),
		);
		await fill(r.getByTestId('form-opening-amount'), "1'234.50");
		const payload = await submitted(r);
		expect(payload.journalAccountId).toBe(DECOUVERT.id);
		expect(payload.openingBalance).toEqual({ amount: '1234.50', side: 'credit' });
	});

	it('lié, montant vide : aucun solde envoyé', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		const payload = await submitted(r);
		expect('openingBalance' in payload).toBe(false);
	});

	it('le succès nomme l’écriture (numéro, date suisse) et le montant écrit', async () => {
		createBankAccountMock.mockResolvedValue({
			account: LIE,
			openingEntry: { id: 1, entryNumber: 12, entryDate: '2026-01-01', fiscalYearId: 3 },
		});
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), "1'234.50");
		// Revue P1 (B-1) — le montant tel qu'il sera écrit, avant le geste.
		expect((await r.findByTestId('form-opening-preview')).textContent).toContain(
			formatChfBalance('1234.50'),
		);
		await submitted(r);
		await waitFor(() =>
			expect(toast.success).toHaveBeenCalledWith(
				`Compte bancaire créé, avec l'écriture d'ouverture n° 12 du 01.01.2026 : ${formatChfBalance('1234.50')}.`,
			),
		);
	});

	// Revue P2 (A LOW-8) — l'avis dit le montant exact, quatre décimales comprises :
	// `formatChfBalance` l'arrondirait au centime (« 1.23 »).
	it('l’avis garde les quatre décimales du montant écrit', async () => {
		createBankAccountMock.mockResolvedValue({
			account: LIE,
			openingEntry: { id: 1, entryNumber: 7, entryDate: '2026-01-01', fiscalYearId: 3 },
		});
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1.2345');
		await submitted(r);
		await waitFor(() =>
			expect(toast.success).toHaveBeenCalledWith(
				`Compte bancaire créé, avec l'écriture d'ouverture n° 7 du 01.01.2026 : ${formatChfExact('1.2345')}.`,
			),
		);
		expect(formatChfExact('1.2345')).toContain('1.2345');
	});

	// Revue P1 (B-1 = E-6) — « 1,234 » : mille ou un franc ? Refusé, rien n'est envoyé.
	it('un montant ambigu (« 1,234 ») est refusé sans appeler le serveur', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1,234');
		expect(r.queryByTestId('form-opening-preview')).toBeNull();
		await fireEvent.click(r.getByTestId('form-submit'));
		expect((await r.findByTestId('form-error')).textContent).toContain('Montant ambigu');
		expect(createBankAccountMock).not.toHaveBeenCalled();
	});

	it('« 1,23 » et « 1,2345 » ne sont pas ambigus : virgule décimale', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1,23');
		const payload = await submitted(r);
		expect(payload.openingBalance).toEqual({ amount: '1.23', side: 'debit' });
	});

	it('un refus du serveur s’affiche dans le formulaire', async () => {
		const message = 'Le compte 1020 a déjà des mouvements : corrigez-le dans le journal.';
		createBankAccountMock.mockRejectedValue({
			code: 'OPENING_COMPLEMENT_ACCOUNT_MOVED',
			message,
			status: 409,
		});
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '100');
		await fireEvent.click(r.getByTestId('form-submit'));
		expect((await r.findByTestId('form-error')).textContent).toBe(message);
	});

	it('l’action de ligne n’est offerte qu’au compte lié', async () => {
		const r = render(Page);
		expect(await r.findByTestId('opening-balance-button-8')).toBeTruthy();
		expect(r.queryByTestId('opening-balance-button-9')).toBeNull();
	});

	// Revue P1 (E-5) — un compte du plan déjà mouvementé (`lastTransactionDate`) :
	// l'action n'est pas offerte, le serveur la refuserait.
	it('l’action de ligne n’est pas offerte quand le compte lié a déjà des mouvements', async () => {
		listBankAccountsMock.mockResolvedValue([
			{ ...LIE, lastTransactionDate: '2026-01-01' },
			NON_LIE,
		]);
		const r = render(Page);
		expect(await r.findByTestId('edit-button-8')).toBeTruthy();
		expect(r.queryByTestId('opening-balance-button-8')).toBeNull();
	});

	it('l’action de ligne envoie le montant et le sens, puis nomme l’écriture', async () => {
		enterOpeningBalanceMock.mockResolvedValue({
			id: 2,
			entryNumber: 5,
			entryDate: '2026-01-01',
			fiscalYearId: 3,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		expect((await r.findByTestId('row-opening-side') as HTMLSelectElement).value).toBe('debit');
		expect(r.getByTestId('row-opening-consequence')).toBeTruthy();
		// Revue P1 (B-7) — le dialogue nomme le compte.
		expect(r.getByTestId('opening-balance-dialog').textContent).toContain("Solde d'ouverture — BCV");
		await fill(r.getByTestId('row-opening-amount'), '75,25');
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		await waitFor(() =>
			expect(enterOpeningBalanceMock).toHaveBeenCalledWith(8, { amount: '75.25', side: 'debit' }),
		);
		await waitFor(() =>
			expect(toast.success).toHaveBeenCalledWith(
				`Écriture d'ouverture n° 5 du 01.01.2026 passée : ${formatChfBalance('75.25')}.`,
			),
		);
	});

	it('l’action de ligne refuse un montant ambigu sans appeler le serveur', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), "12,500");
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		expect((await r.findByTestId('opening-error')).textContent).toContain('Montant ambigu');
		expect(enterOpeningBalanceMock).not.toHaveBeenCalled();
	});

	it('l’action de ligne refuse un montant vide sans appeler le serveur', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fireEvent.click(await r.findByTestId('opening-confirm-button'));
		expect((await r.findByTestId('opening-error')).textContent).toBe('Saisissez un montant positif.');
		expect(enterOpeningBalanceMock).not.toHaveBeenCalled();
	});

	it('un refus de l’action de ligne s’affiche dans le dialogue, et s’efface à la frappe (D5, 71-4)', async () => {
		enterOpeningBalanceMock.mockRejectedValue({
			code: 'OPENING_COMPLEMENT_ACCOUNT_MOVED',
			message: 'Le compte 1020 a déjà des mouvements.',
			status: 409,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), '10');
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		expect((await r.findByTestId('opening-error')).textContent).toBe('Le compte 1020 a déjà des mouvements.');
		expect(r.getByTestId('opening-balance-dialog')).toBeTruthy();
		// D5 : le refus du serveur s'efface à la première frappe dans le montant.
		await fill(r.getByTestId('row-opening-amount'), '11');
		expect(r.queryByTestId('opening-error')).toBeNull();
		expect(r.getByTestId('opening-balance-dialog')).toBeTruthy();
	});

	// Story 35-6 (#1026, #1028, #1025, AC2 à AC4) — la saisie classée avant tout envoi,
	// dans les deux formulaires ; l'aperçu et l'avis formatent la charge, jamais « NaN ».
	const AMBIGU = 'Montant ambigu : ';
	const ILLISIBLE = "Montant illisible : écrivez un nombre positif, par exemple 1'234.50.";
	const POSITIF = 'Saisissez un montant positif.';
	const REFUS: [string, string][] = [
		['1.234', AMBIGU],
		['+1,234', AMBIGU],
		['1. 234', ILLISIBLE],
		['1e3', ILLISIBLE],
		['abc', ILLISIBLE],
		['-5', POSITIF],
	];

	it.each(REFUS)('création : « %s » est refusé à l’écran, sans appel au serveur', async (raw, message) => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), raw);
		expect(r.queryByTestId('form-opening-preview')).toBeNull();
		await fireEvent.click(r.getByTestId('form-submit'));
		expect((await r.findByTestId('form-error')).textContent).toContain(message);
		expect(createBankAccountMock).not.toHaveBeenCalled();
	});

	it.each(REFUS)('compte existant : « %s » est refusé à l’écran, sans appel au serveur', async (raw, message) => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), raw);
		expect(r.queryByTestId('row-opening-preview')).toBeNull();
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		expect((await r.findByTestId('opening-error')).textContent).toContain(message);
		expect(enterOpeningBalanceMock).not.toHaveBeenCalled();
	});

	it('création : un compte délié n’est pas classé — le montant saisi auparavant ne part pas', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1.234');
		await fireEvent.change(r.getByTestId('form-journal-account'), { target: { value: '' } });
		const payload = await submitted(r);
		expect('openingBalance' in payload).toBe(false);
	});

	it('création : « 1_000 » s’affiche et part 1000, l’avis dit 1’000.00 CHF (#1028)', async () => {
		createBankAccountMock.mockResolvedValue({
			account: LIE,
			openingEntry: { id: 1, entryNumber: 3, entryDate: '2026-01-01', fiscalYearId: 3 },
		});
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1_000');
		expect((await r.findByTestId('form-opening-preview')).textContent).toContain(
			formatChfBalance('1000'),
		);
		const payload = await submitted(r);
		expect(payload.openingBalance).toEqual({ amount: '1000', side: 'debit' });
		await waitFor(() =>
			expect(toast.success).toHaveBeenCalledWith(
				`Compte bancaire créé, avec l'écriture d'ouverture n° 3 du 01.01.2026 : ${formatChfBalance('1000')}.`,
			),
		);
		// Story 94-10 (#1953, D5) : la forme littérale, que la comparaison croisée ne prouve pas.
		expect(toast.success).toHaveBeenCalledWith(expect.stringContaining('1\u2019000.00\u00a0CHF'));
		expect(JSON.stringify(vi.mocked(toast.success).mock.calls)).not.toContain('NaN');
	});

	it("création : « 1'234,567 » et « 0,500 » passent, avec leur aperçu (#1025)", async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '0,500');
		expect((await r.findByTestId('form-opening-preview')).textContent).toContain(
			formatChfExact('0.500'),
		);
		await fill(r.getByTestId('form-opening-amount'), "1'234,567");
		expect((await r.findByTestId('form-opening-preview')).textContent).toContain(
			formatChfExact('1234.567'),
		);
		const payload = await submitted(r);
		expect(payload.openingBalance).toEqual({ amount: '1234.567', side: 'debit' });
	});

	it.each(['+0', '-0.00', '0,00', '-0'])('création : « %s » donne l’avis du montant nul', async (raw) => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), raw);
		expect((await r.findByTestId('form-opening-preview')).textContent).toContain('Montant nul');
	});

	it('compte existant : « 1_000 » part 1000, l’avis dit 1’000.00 CHF, jamais « NaN »', async () => {
		enterOpeningBalanceMock.mockResolvedValue({
			id: 2,
			entryNumber: 6,
			entryDate: '2026-01-01',
			fiscalYearId: 3,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), '1_000');
		expect((await r.findByTestId('row-opening-preview')).textContent).toContain(
			formatChfBalance('1000'),
		);
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		await waitFor(() =>
			expect(enterOpeningBalanceMock).toHaveBeenCalledWith(8, { amount: '1000', side: 'debit' }),
		);
		await waitFor(() =>
			expect(toast.success).toHaveBeenCalledWith(
				`Écriture d'ouverture n° 6 du 01.01.2026 passée : ${formatChfBalance('1000')}.`,
			),
		);
		expect(toast.success).toHaveBeenCalledWith(expect.stringContaining('1\u2019000.00\u00a0CHF'));
	});

	it('compte existant : « -0 » donne le refus du montant nul (Story 71-4, #1048)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), '-0');
		expect((await r.findByTestId('row-opening-preview')).textContent).toContain(
			'Le montant doit être non nul',
		);
	});

	// Story 71-4 (#1048, AC5) — au dialogue de ligne, la route dédiée refuse un montant nul :
	// l'écran le dit avant le geste ; à la création, l'aperçu du zéro est inchangé.
	const ZERO_LIGNE =
		"Le montant doit être non nul : un solde d'ouverture nul ne passe aucune écriture.";

	it.each(['0', '0,00', '+0', '-0.00'])(
		'dialogue de ligne : « %s » dit le refus, bouton désactivé, aucune requête (#1048)',
		async (raw) => {
			const r = render(Page);
			await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
			await fill(await r.findByTestId('row-opening-amount'), raw);
			expect((await r.findByTestId('row-opening-preview')).textContent).toContain(ZERO_LIGNE);
			expect(r.getByTestId('row-opening-preview').textContent).not.toContain('Montant nul');
			const bouton = r.getByTestId('opening-confirm-button') as HTMLButtonElement;
			expect(bouton.disabled).toBe(true);
			await fireEvent.click(bouton);
			expect(enterOpeningBalanceMock).not.toHaveBeenCalled();
		},
	);

	it('dialogue de ligne : le bouton se réactive quand le montant n’est plus nul (#1048)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), '0');
		expect((r.getByTestId('opening-confirm-button') as HTMLButtonElement).disabled).toBe(true);
		await fill(r.getByTestId('row-opening-amount'), '5');
		expect((r.getByTestId('opening-confirm-button') as HTMLButtonElement).disabled).toBe(false);
	});

	it('création : « 0 » garde l’aperçu d’origine (#1048)', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '0');
		expect((await r.findByTestId('form-opening-preview')).textContent).toContain(
			"Montant nul : aucune écriture d'ouverture ne sera passée.",
		);
	});

	// Story 71-4 (#1072, AC6) — l'erreur du montant disparaît quand on corrige la saisie.
	it('création : « 1.234 » refusé, puis « 1\'234 » : le message du montant disparaît (#1072)', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1.234');
		await fireEvent.click(r.getByTestId('form-submit'));
		expect((await r.findByTestId('form-error')).textContent).toContain('Montant ambigu');
		await fill(r.getByTestId('form-opening-amount'), "1'234");
		expect(r.queryByTestId('form-error')).toBeNull();
		expect(createBankAccountMock).not.toHaveBeenCalled();
	});

	it('création : le refus du montant disparaît aussi au changement du sens (#1072)', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '1.234');
		await fireEvent.click(r.getByTestId('form-submit'));
		await r.findByTestId('form-error');
		await fireEvent.change(r.getByTestId('form-opening-side'), { target: { value: 'credit' } });
		expect(r.queryByTestId('form-error')).toBeNull();
	});

	it('création : un refus de QR-IBAN reste à la frappe du montant (#1072)', async () => {
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-qr-iban'), 'CH3908704016075473007');
		await fireEvent.click(r.getByTestId('form-submit'));
		expect((await r.findByTestId('form-error')).textContent).toContain('n\'est pas un QR-IBAN');
		await fill(r.getByTestId('form-opening-amount'), '12');
		expect((r.getByTestId('form-error')).textContent).toContain('n\'est pas un QR-IBAN');
	});

	it('création : un refus du serveur reste à la frappe du montant (#1072)', async () => {
		createBankAccountMock.mockRejectedValue({
			code: 'ACCOUNT_REFUSED',
			message: 'Refus du serveur.',
			status: 409,
		});
		const r = await openCreate();
		await link(r, BANQUE.id);
		await fill(r.getByTestId('form-opening-amount'), '12');
		await fireEvent.click(r.getByTestId('form-submit'));
		expect((await r.findByTestId('form-error')).textContent).toBe('Refus du serveur.');
		await fill(r.getByTestId('form-opening-amount'), '13');
		expect(r.getByTestId('form-error').textContent).toBe('Refus du serveur.');
	});

	it('dialogue de ligne : « 1.234 » refusé, puis « 1\'234 » : le message disparaît (#1072)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), '1.234');
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		expect((await r.findByTestId('opening-error')).textContent).toContain('Montant ambigu');
		await fill(r.getByTestId('row-opening-amount'), "1'234");
		expect(r.queryByTestId('opening-error')).toBeNull();
		expect(enterOpeningBalanceMock).not.toHaveBeenCalled();
	});

	it('dialogue de ligne : le refus disparaît aussi au changement du sens (#1072)', async () => {
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('opening-balance-button-8'));
		await fill(await r.findByTestId('row-opening-amount'), '1.234');
		await fireEvent.click(r.getByTestId('opening-confirm-button'));
		await r.findByTestId('opening-error');
		await fireEvent.change(r.getByTestId('row-opening-side'), { target: { value: 'credit' } });
		expect(r.queryByTestId('opening-error')).toBeNull();
	});
});

// Story 120-5a (#1888) — après un geste sur un compte, le menu reçoit la liste relue, sans appel de plus.
describe('page des comptes bancaires — le menu des prestataires (Story 120-5a)', () => {
	/** Ce que l'écran montre (archivés et clos masqués) et ce que la lecture complète rend. */
	const MONTRES: BankAccountSummary[] = [bankAccount];
	const TOUS: BankAccountSummary[] = [bankAccount, { ...bankAccount, id: 9, provider: 'wise', closedOn: '2020-06-30' }];
	let recu: MockInstance<typeof providerMenu.set>;

	beforeEach(() => {
		vi.clearAllMocks();
		fetchAccountsMock.mockResolvedValue(accounts);
		listBankAccountsMock.mockResolvedValue(MONTRES);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
		createBankAccountMock.mockResolvedValue({});
		updateBankAccountMock.mockResolvedValue({});
		archiveBankAccountMock.mockResolvedValue({});
		recu = vi.spyOn(providerMenu, 'set');
	});

	/** La page est chargée : à partir d'ici, la relecture rend `TOUS` à la lecture complète. */
	async function chargee() {
		const r = render(Page);
		await r.findByTestId('edit-button-5');
		recu.mockClear();
		listBankAccountsMock.mockImplementation(async (includeArchived) => (includeArchived ? TOUS : MONTRES));
		return r;
	}

	it('après une création', async () => {
		const r = await chargee();
		await fireEvent.click(r.getByTestId('create-bank-account-button'));
		await fireEvent.input(await r.findByTestId('form-bank-name'), { target: { value: 'UBS' } });
		await fireEvent.input(r.getByTestId('form-iban'), { target: { value: 'CH3908704016075473007' } });
		await fireEvent.click(r.getByTestId('form-submit'));
		await waitFor(() => expect(recu).toHaveBeenLastCalledWith(TOUS));
	});

	it('après une modification', async () => {
		const r = await chargee();
		await fireEvent.click(r.getByTestId('edit-button-5'));
		await fireEvent.click(await r.findByTestId('edit-form-submit'));
		await waitFor(() => expect(recu).toHaveBeenLastCalledWith(TOUS));
	});

	it('après un archivage', async () => {
		const r = await chargee();
		await fireEvent.click(r.getByTestId('archive-button-5'));
		await fireEvent.click(await r.findByTestId('archive-confirm-button'));
		await waitFor(() => expect(recu).toHaveBeenLastCalledWith(TOUS));
	});
});

// Story 120-5a (#1888, revue P1 L1) — une relecture partie avant un changement d'utilisateur (autre
// onglet) ne donne pas sa liste au menu : elle écarterait la lecture du nouvel utilisateur.
describe('page des comptes bancaires — le menu et le changement d’utilisateur (Story 120-5a)', () => {
	const AVANT = auth.state.currentUser;

	beforeEach(() => {
		vi.clearAllMocks();
		auth.state.currentUser = AVANT;
		fetchAccountsMock.mockResolvedValue(accounts);
		getInvoiceSettingsMock.mockResolvedValue({
			defaultReceivableAccountId: null,
			defaultPayableAccountId: null,
		});
	});
	afterEach(() => {
		auth.state.currentUser = AVANT;
	});

	/** Monte la page, laisse `pendant` agir avant la réponse, puis attend la liste à l'écran. */
	async function relire(pendant: () => void) {
		const recu = vi.spyOn(providerMenu, 'set');
		recu.mockClear();
		const enVol: Array<(comptes: BankAccountSummary[]) => void> = [];
		listBankAccountsMock.mockImplementation(() => new Promise((resolve) => enVol.push(resolve)));
		const r = render(Page);
		await waitFor(() => expect(enVol.length).toBeGreaterThan(0));
		pendant();
		for (const rendre of enVol) rendre([bankAccount]);
		await r.findByTestId('edit-button-5');
		return recu;
	}

	it('autre utilisateur à l’arrivée : rien n’est donné au menu', async () => {
		const recu = await relire(() => {
			auth.state.currentUser = { ...AVANT, userId: '2' };
		});
		expect(recu).not.toHaveBeenCalled();
	});

	it('même utilisateur, objet neuf (renouvellement de session) : la liste est donnée', async () => {
		const recu = await relire(() => {
			auth.state.currentUser = { ...AVANT };
		});
		expect(recu).toHaveBeenCalledWith([bankAccount]);
	});
});
