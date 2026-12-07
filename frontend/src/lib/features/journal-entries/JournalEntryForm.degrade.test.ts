// Story 89-8 (#1938, D1-bis) — liste des comptes en échec : le formulaire d'une écriture
// EXISTANTE (comme `journal-entries/[id]`) ne s'enregistre pas tant que les comptes manquent
// (bouton, Ctrl+S), garde les comptes de ses lignes, et se débloque quand la liste revient.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/svelte';
import { tick } from 'svelte';

const { updateMock } = vi.hoisted(() => ({ updateMock: vi.fn() }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: vi.fn(),
	updateJournalEntry: updateMock
}));
vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));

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
		createdAt: '',
		updatedAt: ''
	} as AccountResponse;
}

const COMPTES = [account(1, '1000'), account(2, '2000')];

const ENTRY: JournalEntryResponse = {
	id: 42,
	companyId: 1,
	fiscalYearId: 7,
	entryNumber: 3,
	entryDate: '2026-04-10',
	journal: 'OD',
	description: 'Soldes de départ',
	version: 1,
	reversesEntryId: null,
	lines: [
		{ id: 1, accountId: 1, lineOrder: 1, debit: '100.0000', credit: '0.0000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null },
		{ id: 2, accountId: 2, lineOrder: 2, debit: '0.0000', credit: '100.0000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null }
	],
	createdAt: '2026-04-10T10:00:00',
	updatedAt: '2026-04-10T10:00:00'
};

const submitBtn = () => screen.getByTestId('journal-entry-submit') as HTMLButtonElement;

function monter(over: { accountsLoadError: boolean; onRetryAccounts?: () => void }) {
	return render(JournalEntryForm, {
		props: {
			accounts: over.accountsLoadError ? [] : COMPTES,
			accountsLoadError: over.accountsLoadError,
			onRetryAccounts: over.onRetryAccounts ?? (() => {}),
			initialEntry: ENTRY,
			entryFiscalYear: { startDate: '2026-01-01', endDate: '2026-12-31' },
			onSuccess: vi.fn(),
			onCancel: vi.fn(),
			onStale: vi.fn()
		}
	});
}

describe('JournalEntryForm — liste des comptes en échec (Story 89-8, AC5 écriture)', () => {
	beforeEach(() => {
		updateMock.mockReset();
		updateMock.mockResolvedValue(ENTRY);
	});

	it('refus : bouton désactivé, Ctrl+S sans envoi, frappe forcée sans effet ; débloqué au retour, charge utile aux comptes d’origine', async () => {
		const { rerender, container } = monter({ accountsLoadError: true });

		expect(submitBtn().disabled).toBe(true);
		await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
		await new Promise((r) => setTimeout(r, 0));
		expect(updateMock).not.toHaveBeenCalled();

		// Les champs de ligne sont en lecture seule ; une frappe forcée n'altère rien.
		const champs = Array.from(
			container.querySelectorAll<HTMLInputElement>('input[aria-autocomplete="list"]')
		);
		expect(champs.length).toBe(2);
		for (const c of champs) expect(c.readOnly).toBe(true);
		await fireEvent.input(champs[0], { target: { value: '3200' } });
		expect(submitBtn().disabled).toBe(true);

		// Les comptes reviennent : bouton actif, Ctrl+S envoie, les comptes d'origine partent.
		await rerender({ accounts: COMPTES, accountsLoadError: false });
		await tick();
		expect(submitBtn().disabled).toBe(false);
		await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
		await new Promise((r) => setTimeout(r, 0));
		expect(updateMock).toHaveBeenCalledTimes(1);
		const charge = updateMock.mock.calls[0][1] as { lines: { accountId: number }[] };
		expect(charge.lines.map((l) => l.accountId)).toEqual([1, 2]);
	});

	it('Réessayer relayé : un clic sur le bouton d’une ligne appelle onRetryAccounts', async () => {
		const onRetryAccounts = vi.fn();
		monter({ accountsLoadError: true, onRetryAccounts });
		const boutons = screen.getAllByTestId('account-retry');
		expect(boutons.length).toBe(2);
		await fireEvent.click(boutons[0]);
		expect(onRetryAccounts).toHaveBeenCalledTimes(1);
	});
});
