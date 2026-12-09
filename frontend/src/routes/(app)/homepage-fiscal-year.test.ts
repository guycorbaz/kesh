// Story 95-5 (#1950, #1951) — l'accueil : graphiques avant les tuiles, et l'exercice
// qu'on choisit. Les cinq sources sont mockées ; la synthèse l'est par des promesses
// retenues, pour que l'ordre des réponses soit celui du test.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	fetchHomepageSummary: vi.fn(),
	listFiscalYears: vi.fn(),
	fetchJournalEntries: vi.fn(),
	listDueDates: vi.fn(),
	listBankAccounts: vi.fn(),
	listReminders: vi.fn(),
}));

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args?.[k] ?? '')),
	i18nLocale: () => 'fr-CH',
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/bank-accounts/bank-accounts.api')>()),
	listBankAccounts: m.listBankAccounts,
}));
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	fetchJournalEntries: m.fetchJournalEntries,
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({ listDueDates: m.listDueDates }));
vi.mock('$lib/features/reminders/reminders.api', () => ({ listReminders: m.listReminders }));
vi.mock('$lib/features/homepage/homepage-summary.api', () => ({
	fetchHomepageSummary: m.fetchHomepageSummary,
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: m.listFiscalYears }));

import Page from './+page.svelte';

const fyList = [
	{ id: 3, name: 'Exercice 2027', startDate: '2027-01-01', endDate: '2027-12-31', status: 'Open' },
	{ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Closed' },
	{ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Closed' },
];

/** Une synthèse d'un exercice de la liste, un mois à `revenue`. */
function summaryOf(id: number, revenue = '100') {
	const f = fyList.find((x) => x.id === id)!;
	const y = f.startDate.slice(0, 4);
	return {
		state: 'open',
		asOf: '2027-02-01',
		fiscalYear: { id, name: f.name, startDate: f.startDate, endDate: f.endDate },
		months: Array.from({ length: 12 }, (_v, i) => {
			const mm = String(i + 1).padStart(2, '0');
			return { month: `${y}-${mm}`, from: `${y}-${mm}-01`, to: `${y}-${mm}-28`, revenues: i === 0 ? revenue : '0', expenses: '0' };
		}),
		totalRevenues: revenue,
		totalExpenses: '0',
		expensePosts: [],
		otherExpenses: null,
		expensePostsBase: '0',
		creditBalanceExpenseAccounts: 0,
	};
}

/** Une promesse qu'on résout à la main. */
function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

const select = () => screen.getByLabelText('Exercice affiché') as HTMLSelectElement;
const choose = (id: number) => fireEvent.change(select(), { target: { value: String(id) } });

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
	m.fetchJournalEntries.mockResolvedValue({ items: [], total: 0, offset: 0, limit: 5 });
	m.listDueDates.mockResolvedValue({
		items: [], total: 0, offset: 0, limit: 1,
		summary: { unpaidCount: 0, unpaidTotal: '0', overdueCount: 0, overdueTotal: '0' },
	});
	m.listBankAccounts.mockResolvedValue([]);
	m.listReminders.mockResolvedValue({ groups: [] });
	m.listFiscalYears.mockResolvedValue(fyList);
	m.fetchHomepageSummary.mockResolvedValue(summaryOf(2));
});
afterEach(() => vi.restoreAllMocks());

describe('AC1 — l’ordre du DOM', () => {
	it('titre, liste, graphiques, puis les trois tuiles', async () => {
		m.listBankAccounts.mockResolvedValue([
			{
				id: 1, bankName: 'Banque Exemple', description: null, iban: 'CH9300762011623852957', qrIban: null,
				accountKind: 'bank', cardLast4: null, provider: null, paypal: null, wise: null, stripe: null,
				isPrimary: true, journalAccountId: 7, version: 1, archived: false, closedOn: null,
				currentBalance: '1250.00', statementClosingBalance: null, statementDate: null, lastTransactionDate: null, ledgerBalanceAtStatement: null, statementGap: null,
			},
		] as never);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('homepage-card-monthly-bars')).toBeTruthy());
		await waitFor(() => expect(screen.getByTestId('homepage-card-recent-entries')).toBeTruthy());
		await waitFor(() => expect(screen.getByTestId('homepage-card-bank-accounts')).toBeTruthy());
		const h1 = document.querySelector('h1')!;
		const nodes = [
			h1,
			select(),
			screen.getByTestId('homepage-card-monthly-bars'),
			screen.getByTestId('homepage-card-expense-pie'),
			screen.getByTestId('homepage-card-recent-entries'),
			screen.getByTestId('homepage-card-open-invoices'),
			screen.getByTestId('homepage-card-bank-accounts'),
		];
		for (let i = 0; i < nodes.length - 1; i++) {
			expect(
				nodes[i].compareDocumentPosition(nodes[i + 1]) & Node.DOCUMENT_POSITION_FOLLOWING,
				`élément ${i} avant ${i + 1}`,
			).toBeTruthy();
		}
	});
});

describe('AC3 — le défaut est celui du serveur, rien n’est retenu', () => {
	it('un seul appel à l’ouverture, defaultFiscalYear, la liste porte l’exercice de la réponse', async () => {
		const setItem = vi.spyOn(Storage.prototype, 'setItem');
		const url = window.location.href;
		render(Page);
		await waitFor(() => expect(select().value).toBe('2'));
		expect(m.fetchHomepageSummary).toHaveBeenCalledTimes(1);
		expect(m.fetchHomepageSummary).toHaveBeenCalledWith({ defaultFiscalYear: true });
		await choose(1);
		await waitFor(() => expect(m.fetchHomepageSummary).toHaveBeenCalledTimes(2));
		expect(setItem).not.toHaveBeenCalled();
		expect(window.location.href).toBe(url);
	});
});

describe('AC4 — choisir remplace les graphiques, les tuiles ne bougent pas', () => {
	it('fiscalYearId dans l’appel, graphiques de l’exercice choisi, tuiles non rechargées', async () => {
		m.fetchHomepageSummary.mockImplementation(async (p: { fiscalYearId?: number }) =>
			summaryOf(p.fiscalYearId ?? 2, p.fiscalYearId === 1 ? '777' : '100'),
		);
		render(Page);
		await waitFor(() => expect(select().value).toBe('2'));
		await choose(1);
		await waitFor(() => expect(select().value).toBe('1'));
		await waitFor(() =>
			expect(screen.getByTestId('homepage-card-monthly-bars').textContent).toContain('2025 (Clôturé)'),
		);
		expect(m.fetchHomepageSummary).toHaveBeenLastCalledWith({ fiscalYearId: 1 });
		for (const f of [m.fetchJournalEntries, m.listDueDates, m.listBankAccounts]) {
			expect(f).toHaveBeenCalledTimes(1);
		}
	});

	it('les chargements des tuiles ne sont appelés qu’à l’ouverture', async () => {
		render(Page);
		await waitFor(() => expect(select().value).toBe('2'));
		const before = [m.fetchJournalEntries, m.listDueDates, m.listBankAccounts].map((f) => f.mock.calls.length);
		await choose(1);
		await choose(3);
		await waitFor(() => expect(m.fetchHomepageSummary).toHaveBeenCalledTimes(3));
		expect([m.fetchJournalEntries, m.listDueDates, m.listBankAccounts].map((f) => f.mock.calls.length)).toEqual(
			before,
		);
		expect(before).toEqual([1, 1, 1]);
	});
});

describe('AC6 — réponses tardives', () => {
	it('deux choix rapides, réponses dans l’ordre inverse : la dernière demande l’emporte', async () => {
		const first = deferred<ReturnType<typeof summaryOf>>();
		const a = deferred<ReturnType<typeof summaryOf>>();
		const b = deferred<ReturnType<typeof summaryOf>>();
		m.fetchHomepageSummary
			.mockReturnValueOnce(first.promise)
			.mockReturnValueOnce(a.promise)
			.mockReturnValueOnce(b.promise);
		render(Page);
		await waitFor(() => expect(select()).toBeTruthy());
		first.resolve(summaryOf(2));
		await waitFor(() => expect(select().value).toBe('2'));
		await choose(1);
		await choose(3);
		b.resolve(summaryOf(3, '333'));
		await waitFor(() =>
			expect(screen.getByTestId('homepage-card-monthly-bars').textContent).toContain('2027'),
		);
		a.resolve(summaryOf(1, '111'));
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.getByTestId('homepage-card-monthly-bars').textContent).toContain('2027');
		expect(select().value).toBe('3');
	});

	it('un choix fait pendant le chargement initial n’est pas écrasé par la réponse initiale', async () => {
		const initial = deferred<ReturnType<typeof summaryOf>>();
		const chosen = deferred<ReturnType<typeof summaryOf>>();
		m.fetchHomepageSummary.mockReturnValueOnce(initial.promise).mockReturnValueOnce(chosen.promise);
		render(Page);
		await waitFor(() => expect(select()).toBeTruthy());
		expect(select().value).toBe('');
		await choose(1);
		chosen.resolve(summaryOf(1, '555'));
		await waitFor(() =>
			expect(screen.getByTestId('homepage-card-monthly-bars').textContent).toContain('2025'),
		);
		initial.resolve(summaryOf(2));
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.getByTestId('homepage-card-monthly-bars').textContent).toContain('2025');
		expect(select().value).toBe('1');
	});
});

describe('AC7 — les états', () => {
	it('liste en échec : les graphiques de l’exercice de défaut s’affichent, la liste le dit', async () => {
		m.listFiscalYears.mockRejectedValue(new Error('réseau'));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('homepage-card-monthly-bars')).toBeTruthy());
		expect(screen.getByTestId('homepage-fiscal-years-unavailable')).toBeTruthy();
		expect(screen.queryByTestId('homepage-charts-no-fiscal-year')).toBeNull();
	});

	it('synthèse en échec : le message, la liste en place, les tuiles intactes', async () => {
		m.fetchHomepageSummary.mockRejectedValue(new Error('réseau'));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('homepage-charts-unavailable')).toBeTruthy());
		expect(select()).toBeTruthy();
		await waitFor(() => expect(screen.getByTestId('homepage-card-recent-entries')).toBeTruthy());
	});

	it('échec d’un changement : la liste reste active et garde le choix tenté', async () => {
		render(Page);
		await waitFor(() => expect(select().value).toBe('2'));
		m.fetchHomepageSummary.mockRejectedValueOnce(new Error('réseau'));
		await choose(1);
		await waitFor(() => expect(screen.getByTestId('homepage-charts-unavailable')).toBeTruthy());
		expect(select().disabled).toBe(false);
		expect(select().value).toBe('1');
	});

	it('la liste arrive avant la synthèse : jamais « aucun exercice » entre les deux', async () => {
		const pending = deferred<ReturnType<typeof summaryOf>>();
		m.fetchHomepageSummary.mockReturnValue(pending.promise);
		render(Page);
		await waitFor(() => expect(select()).toBeTruthy());
		expect(screen.getByTestId('homepage-charts-loading')).toBeTruthy();
		expect(screen.queryByTestId('homepage-charts-no-fiscal-year')).toBeNull();
	});
});
