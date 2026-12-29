// Story 41-5 (#235, AC11) — « Écriture enregistrée » porte, à la création, le lien vers les pièces (M13).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({ create: vi.fn(), update: vi.fn(), success: vi.fn(), goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: (_k: string, f: string) => f }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({ i18nMsg: (_k: string, f: string) => f }));
vi.mock('./journal-entries.api', () => ({ createJournalEntry: m.create, updateJournalEntry: m.update }));
vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), warning: vi.fn(), success: m.success } }));
vi.mock('$app/navigation', () => ({ goto: m.goto, beforeNavigate: vi.fn(), afterNavigate: vi.fn() }));

import JournalEntryForm from './JournalEntryForm.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

const account = (id: number, number: string) =>
	({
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
		updatedAt: '2026-01-01T00:00:00',
	}) as AccountResponse;

async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number))!;
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

async function creer() {
	const onSuccess = vi.fn();
	render(JournalEntryForm, {
		props: {
			accounts: [account(1, '1000'), account(2, '2000')],
			accountsLoadError: false,
			onRetryAccounts: () => {},
			onSuccess,
			onCancel: vi.fn(),
			onStale: vi.fn(),
		},
	});
	await fireEvent.input(document.getElementById('entry-description')!, { target: { value: 'Loyer' } });
	await pick(0, '1000');
	await pick(1, '2000');
	const montants = screen.getAllByPlaceholderText('0.00');
	await fireEvent.input(montants[0], { target: { value: '100.00' } });
	await fireEvent.input(montants[3], { target: { value: '100.00' } });
	await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
	await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
}

describe('JournalEntryForm — joindre une pièce à l’écriture enregistrée', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		authState.login({ userId: '1', username: 'x', role: 'Comptable', expiresIn: 3600 });
	});
	afterEach(async () => await authState.logout());

	it('dix secondes, et l’action ouvre la fiche au bloc des pièces', async () => {
		m.create.mockResolvedValue({ id: 42 });
		await creer();
		const [message, options] = m.success.mock.calls[0];
		expect(message).toBe('Écriture enregistrée');
		expect(options.duration).toBe(10_000);
		expect(options.action.label).toBe('Joindre une pièce');
		expect(m.goto).not.toHaveBeenCalled();
		options.action.onClick();
		expect(m.goto).toHaveBeenCalledWith('/journal-entries/42#pieces');
	});

	it('en Consultation : le message seul', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'y', role: 'Consultation', expiresIn: 3600 });
		m.create.mockResolvedValue({ id: 42 });
		await creer();
		expect(m.success.mock.calls).toEqual([['Écriture enregistrée']]);
	});

	it('à la modification : le message seul, même si la réponse porte un identifiant', async () => {
		const ligne = (id: number, accountId: number, debit: string, credit: string) => ({
			id,
			accountId,
			lineOrder: id,
			debit,
			credit,
			projectId: null,
			letteringKey: null,
			letteringCode: null,
			letteringOrigin: null,
		});
		const entree = {
			id: 42,
			companyId: 1,
			fiscalYearId: 7,
			entryNumber: 3,
			entryDate: '2026-04-10',
			journal: 'OD' as const,
			description: 'Loyer',
			version: 1,
			reversesEntryId: null,
			lines: [ligne(1, 1, '100.0000', '0.0000'), ligne(2, 2, '0.0000', '100.0000')],
			createdAt: '2026-04-10T10:00:00',
			updatedAt: '2026-04-10T10:00:00',
		};
		m.update.mockResolvedValue(entree);
		const onSuccess = vi.fn();
		render(JournalEntryForm, {
			props: {
				accounts: [account(1, '1000'), account(2, '2000')],
				accountsLoadError: false,
				onRetryAccounts: () => {},
				initialEntry: entree,
				entryFiscalYear: { startDate: '2026-01-01', endDate: '2026-12-31' },
				onSuccess,
				onCancel: vi.fn(),
				onStale: vi.fn(),
			},
		});
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		expect(m.success.mock.calls).toEqual([['Écriture enregistrée']]);
	});

	it('réponse sans identifiant : le message seul', async () => {
		m.create.mockResolvedValue({});
		await creer();
		expect(m.success.mock.calls).toEqual([['Écriture enregistrée']]);
	});
});
