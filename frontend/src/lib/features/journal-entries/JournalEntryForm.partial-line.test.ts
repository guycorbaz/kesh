// Story 71-4 (#1183) — « Ligne incomplète » ne s'ajoute plus au message d'un montant
// refusé (ambigu, illisible). Une ligne sans compte, au montant lisible, ou sans montant,
// l'affiche encore ; sans compte ET à montant refusé, seul le message du montant
// s'affiche (choix assumé de la D1).

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: vi.fn(),
	updateJournalEntry: vi.fn()
}));
vi.mock('svelte-sonner', () => ({
	toast: { error: vi.fn(), success: vi.fn() }
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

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

async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen
		.getAllByRole('option')
		.find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

function monter() {
	render(JournalEntryForm, {
		props: {
			accounts: [account(1, '1000'), account(2, '2000')],
			accountsLoadError: false,
			onRetryAccounts: () => {},
			onSuccess: vi.fn(),
			onCancel: vi.fn(),
			onStale: vi.fn()
		}
	});
}

const INCOMPLETE = 'Ligne incomplète';

describe('JournalEntryForm — Ligne incomplète et montant refusé (Story 71-4, #1183)', () => {
	it('compte choisi, débit ambigu : le message du montant seul', async () => {
		monter();
		await pick(0, '1000');
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[0], { target: { value: '1.234' } });
		expect(screen.getAllByTestId('journal-entry-line-amount-ambiguous')).toHaveLength(1);
		expect(screen.queryByText(INCOMPLETE)).toBeNull();
	});

	it('compte choisi, débit illisible : le message du montant seul', async () => {
		monter();
		await pick(0, '1000');
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[0], { target: { value: 'abc' } });
		expect(screen.getAllByTestId('journal-entry-line-amount-unreadable')).toHaveLength(1);
		expect(screen.queryByText(INCOMPLETE)).toBeNull();
	});

	it('compte choisi, aucun montant : « Ligne incomplète »', async () => {
		monter();
		await pick(0, '1000');
		expect(screen.getAllByText(INCOMPLETE).length).toBeGreaterThan(0);
	});

	it('sans compte, montant lisible : « Ligne incomplète »', async () => {
		monter();
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[0], { target: { value: '100.00' } });
		expect(screen.getAllByText(INCOMPLETE).length).toBeGreaterThan(0);
	});

	it('sans compte ET montant ambigu : seul le message du montant (choix assumé D1)', async () => {
		monter();
		const montants = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(montants[0], { target: { value: '1.234' } });
		expect(screen.getAllByTestId('journal-entry-line-amount-ambiguous')).toHaveLength(1);
		expect(screen.queryByText(INCOMPLETE)).toBeNull();
	});
});
