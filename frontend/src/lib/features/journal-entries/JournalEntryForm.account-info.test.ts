// Story 74-4b (AC-1) — la bulle « i » du compte d'une ligne du formulaire d'écriture : paraît quand la ligne a un
// compte, survol = nom, date = celle saisie (le jour sinon), liens en nouvel onglet, saisie intacte après
// ouverture et fermeture ; en édition, la date de l'écriture relue.
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, vars?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k: string) => String(vars?.[k] ?? ''))
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: vi.fn(),
	updateJournalEntry: vi.fn()
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Comptable' } }
}));
const api = vi.hoisted(() => ({ getAccountSummary: vi.fn() }));
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('$lib/features/reports/reports.api')>();
	return { ...orig, getAccountSummary: api.getAccountSummary };
});

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { JournalEntryResponse } from './journal-entries.types';

function account(id: number, number: string): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		postable: true,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00'
	} as AccountResponse;
}

const SUMMARY = {
	accountId: 1,
	number: '1000',
	name: 'Compte 1000',
	accountType: 'Asset',
	active: true,
	date: '2026-03-15',
	fiscalYear: { id: 7, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31' },
	from: '2026-01-01',
	balanceSide: 'debit',
	opening: '0',
	balance: '100',
	movementCount: 1,
	lastMovements: [
		{
			lineId: 5,
			entryId: 9,
			entryDate: '2026-02-01',
			entryNumber: 1,
			fiscalYearName: '2026',
			description: 'Achat',
			debit: '100',
			credit: '0',
			amount: '100'
		}
	]
};

const pause = async () => {
	await new Promise((r) => setTimeout(r, 0));
	await tick();
};

/** Choisit le compte `number` dans le sélecteur d'indice `index`. */
async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

beforeEach(() => {
	api.getAccountSummary.mockReset();
	api.getAccountSummary.mockResolvedValue(SUMMARY);
});

describe('JournalEntryForm — bulle « i » (74-4b, AC-1)', () => {
	it('création : rien sans compte ; le compte choisi, sa « i », la date saisie, nouvel onglet, saisie intacte', async () => {
		render(JournalEntryForm, {
			props: { accounts: [account(1, '1000'), account(2, '2000')], accountsLoadError: false, onRetryAccounts: () => {}, onSuccess: vi.fn(), onCancel: vi.fn() }
		});
		expect(screen.queryByTestId('journal-entry-line-account-info-0')).toBeNull();
		await fireEvent.input(document.getElementById('entry-description')!, { target: { value: 'Loyer de mars' } });
		await pick(0, '1000');
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[0], { target: { value: '250.00' } });
		await fireEvent.input(document.getElementById('entry-date')!, { target: { value: '2026-03-15' } });

		const btn = screen.getByTestId('journal-entry-line-account-info-0');
		expect(btn.getAttribute('title')).toBe('Compte 1000');
		expect(screen.queryByTestId('journal-entry-line-account-info-1')).toBeNull();
		await fireEvent.click(btn);
		await pause();
		// Mutation : date ignorée (toujours le jour) → rouge.
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(1, '2026-03-15');
		// Mutation : `newTab` retiré → rouge.
		expect(screen.getByTestId('journal-entry-line-account-info-0-ledger').getAttribute('target')).toBe('_blank');
		expect(screen.getByTestId('journal-entry-line-account-info-0-movement-5').getAttribute('target')).toBe('_blank');
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await pause();
		expect(screen.queryByTestId('journal-entry-line-account-info-0-content')).toBeNull();
		expect((document.getElementById('entry-description') as HTMLInputElement).value).toBe('Loyer de mars');
		expect((screen.getAllByPlaceholderText('0.00')[0] as HTMLInputElement).value).toBe('250.00');
		expect(screen.getAllByRole('textbox', { name: 'Compte' })[0]).toHaveProperty('value', '1000 — Compte 1000');

		// Date effacée : le jour (aucune date envoyée).
		await fireEvent.input(document.getElementById('entry-date')!, { target: { value: '' } });
		await fireEvent.click(btn);
		await pause();
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(1, undefined);
	});

	it('édition : la « i » de chaque ligne relue, date = celle de l’écriture', async () => {
		const entry: JournalEntryResponse = {
			id: 42,
			companyId: 1,
			fiscalYearId: 7,
			entryNumber: 3,
			entryDate: '2026-04-10',
			journal: 'OD',
			description: 'Relue',
			version: 1,
			reversesEntryId: null,
			lines: [
				{ id: 1, accountId: 1, lineOrder: 1, debit: '100.0000', credit: '0.0000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null },
				{ id: 2, accountId: 2, lineOrder: 2, debit: '0.0000', credit: '100.0000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null }
			],
			createdAt: '2026-04-10T10:00:00',
			updatedAt: '2026-04-10T10:00:00'
		} as JournalEntryResponse;
		render(JournalEntryForm, {
			props: {
				accounts: [account(1, '1000'), account(2, '2000')],
				accountsLoadError: false,
				onRetryAccounts: () => {},
				initialEntry: entry,
				entryFiscalYear: { startDate: '2026-01-01', endDate: '2026-12-31' },
				onSuccess: vi.fn(),
				onCancel: vi.fn()
			}
		});
		expect(screen.getByTestId('journal-entry-line-account-info-1').getAttribute('title')).toBe('Compte 2000');
		await fireEvent.click(screen.getByTestId('journal-entry-line-account-info-0'));
		await pause();
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(1, '2026-04-10');
	});
});
