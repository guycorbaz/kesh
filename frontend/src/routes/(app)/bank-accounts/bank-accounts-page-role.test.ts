/**
 * Story 108-3 (#2113) : au rôle Consultation, la page des comptes bancaires ne montre ni *Nouveau compte
 * bancaire* ni, sur aucune ligne, les boutons de rangée (*Rouvrir*, *Lier*, *Modifier*, *Saisir le solde
 * d'ouverture*, *Archiver*, *Clore* et son indication) ; la colonne *Actions*, devenue vide, disparaît.
 * Les filtres restent. Admin et Comptable gardent tout.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. `authState` est modifiable par test (`vi.hoisted`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: () => {},
	afterNavigate: () => {},
	goto: vi.fn(async () => {}),
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string; username: string; userId: string },
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

const fetchAccountsMock = vi.fn<() => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: () => fetchAccountsMock() }));
const listBankAccountsMock = vi.fn<() => Promise<BankAccountSummary[]>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	enterOpeningBalance: vi.fn(),
	listBankAccounts: () => listBankAccountsMock(),
	createBankAccount: vi.fn(),
	updateBankAccount: vi.fn(),
	archiveBankAccount: vi.fn(),
	closeBankAccount: vi.fn(),
	reopenBankAccount: vi.fn(),
	updateBankAccountJournalLink: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: async () => ({ defaultReceivableAccountId: null, defaultPayableAccountId: null }),
}));
// Le rôle est connecté : l'`AccountLink` du compte lié lit les exercices (link-period.ts).
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(),
}));

import Page from './+page.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';

const compte = (id: number, number: string): AccountResponse =>
	({
		id,
		companyId: 1,
		number,
		name: `Banque ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	}) as AccountResponse;

function banque(o: Partial<BankAccountSummary>): BankAccountSummary {
	return {
		id: 0,
		bankName: 'Banque',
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
		journalAccountId: 20,
		version: 1,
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

// ouvert (1), clos (2), de prestataire (3), principal (4)
const COMPTES = [
	banque({ id: 1, bankName: 'Ouverte SA' }),
	banque({ id: 2, bankName: 'Close SA', closedOn: '2026-06-30' }),
	banque({ id: 3, bankName: 'Prestataire SA', provider: 'paypal', paypal: { account: 'p', feeAccountId: 21 } as never }),
	banque({ id: 4, bankName: 'Principale SA', isPrimary: true }),
];

const nombre = (id: string) => document.querySelectorAll(`[data-testid="${id}"]`).length;
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const settle = () => new Promise((r) => setTimeout(r, 30));

async function rendre(role: string) {
	auth.currentUser = { role, username: 'u', userId: '1' };
	render(Page);
	await waitFor(() => expect(nom('Ouverte SA')).toBe(true));
	await settle();
}

beforeEach(() => {
	vi.clearAllMocks();
	resetLinkPeriodCache();
	vi.mocked(listFiscalYears).mockResolvedValue([]);
	fetchAccountsMock.mockResolvedValue([compte(20, '1020'), compte(21, '1021')]);
	listBankAccountsMock.mockResolvedValue(COMPTES);
});
afterEach(() => cleanup());

describe('comptes bancaires — rôles (108-3, #2113)', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : création et boutons de rangée dans les conditions d'avant (M8, M9, M13, M14)`, async () => {
			await rendre(role);
			expect(nombre('create-bank-account-button')).toBe(1);
			expect(nombre('reopen-2')).toBe(1);
			expect(nombre('link-button-1')).toBe(1);
			expect(nombre('link-button-3')).toBe(0); // prestataire : pas de « Lier » (comportement inchangé)
			for (const id of [1, 3, 4]) {
				expect(nombre(`edit-button-${id}`), `edit ${id}`).toBe(1);
				expect(nombre(`archive-button-${id}`), `archive ${id}`).toBe(1);
				expect(nombre(`close-${id}`), `close ${id}`).toBe(1);
				expect(nombre(`opening-balance-button-${id}`), `solde ${id}`).toBe(1);
			}
			expect(nombre('close-primary-hint-4')).toBe(1);
			expect(nombre('reopen-1')).toBe(0);
		});
	}

	it('Consultation : lignes et filtres lisibles, aucun bouton ni indication (M8, M9, M10, M13)', async () => {
		await rendre('Consultation');
		for (const n of ['Ouverte SA', 'Close SA', 'Prestataire SA', 'Principale SA']) expect(nom(n), n).toBe(true);
		expect(nombre('toggle-archived')).toBe(1);
		expect(nombre('toggle-closed')).toBe(1);
		expect(nombre('create-bank-account-button')).toBe(0);
		for (const id of [1, 2, 3, 4]) {
			for (const t of ['reopen', 'link-button', 'edit-button', 'opening-balance-button', 'archive-button'])
				expect(nombre(`${t}${t === 'reopen' ? '-' : '-'}${id}`), `${t} ${id}`).toBe(0);
			expect(nombre(`close-${id}`), `close ${id}`).toBe(0);
			expect(nombre(`close-primary-hint-${id}`), `hint ${id}`).toBe(0);
		}
	});

	it('colonnes : 4 au Consultation, 5 aux autres, en-têtes = cellules (M3, M9)', async () => {
		for (const [role, n] of [
			['Consultation', 4],
			['Comptable', 5],
			['Admin', 5],
		] as const) {
			await rendre(role);
			expect(document.querySelectorAll('thead th').length, role).toBe(n);
			for (const tr of document.querySelectorAll('tbody tr')) expect(tr.querySelectorAll('td').length, role).toBe(n);
			cleanup();
		}
	});
});
