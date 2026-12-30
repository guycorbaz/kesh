// Story 121-5 (#1317) — quitter le formulaire d'écriture avec une saisie en cours (lien
// « Conversion », menu, *Retour*) demande confirmation, par la garde partagée.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const h = vi.hoisted(() => ({
	before: [] as Array<(n: unknown) => void>,
	create: vi.fn(),
	update: vi.fn()
}));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(),
	beforeNavigate: (cb: (n: unknown) => void) => h.before.push(cb)
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('./journal-entries.api', () => ({ createJournalEntry: h.create, updateJournalEntry: h.update }));
vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), warning: vi.fn() } }));

import JournalEntryForm from './JournalEntryForm.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests, stayOnPage, unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { JournalEntryResponse } from './journal-entries.types';

const account = (id: number, number: string): AccountResponse => ({
	id,
	companyId: 1,
	number,
	name: `Compte ${number}`,
	accountType: 'Asset',
	parentId: null,
	active: true,
	role: null,
	postable: true,
	letterable: false,
	version: 1,
	createdAt: '2026-01-01T00:00:00',
	updatedAt: '2026-01-01T00:00:00'
});

function entry(): JournalEntryResponse {
	const line = (id: number, accountId: number, debit: string, credit: string) => ({
		id,
		accountId,
		lineOrder: id,
		debit,
		credit,
		projectId: null
	});
	return {
		id: 42,
		companyId: 1,
		fiscalYearId: 7,
		entryNumber: 1,
		entryDate: '2026-05-01',
		journal: 'Banque',
		description: 'Frais bancaires',
		version: 3,
		createdAt: '2026-05-01T00:00:00',
		updatedAt: '2026-05-01T00:00:00',
		lines: [line(1, 1, '10.00', '0.00'), line(2, 2, '0.00', '10.00')]
	} as unknown as JournalEntryResponse;
}

function mount(initialEntry: JournalEntryResponse | null = null) {
	const onSuccess = vi.fn();
	const view = render(JournalEntryForm, {
		props: {
			accounts: [account(1, '1000'), account(2, '1020')],
			accountsLoadError: false,
			onRetryAccounts: () => {},
			initialEntry,
			onSuccess,
			onCancel: vi.fn()
		}
	});
	return { ...view, onSuccess };
}

/** Suit un lien : vrai si la garde a retenu la navigation. */
function leave(): boolean {
	const cancel = vi.fn();
	const n = { type: 'link', to: { url: new URL('/journal-entries/conversion', location.origin) }, cancel };
	for (const cb of h.before) cb(n);
	return cancel.mock.calls.length > 0;
}

const describeEntry = (value: string) =>
	fireEvent.input(document.getElementById('entry-description')!, { target: { value } });

beforeEach(() => {
	h.before.length = 0;
	h.create.mockReset();
	h.update.mockReset();
	resetUnsavedChangesForTests();
	authState.login({ userId: '1', username: 'c', role: 'Comptable', expiresIn: 3600 });
});

describe('JournalEntryForm — saisie non enregistrée (#1317)', () => {
	it('formulaire neuf, rien de saisi : le lien passe', () => {
		mount();
		expect(leave()).toBe(false);
	});

	it('une saisie en cours retient le lien ; revenue à l’état de départ, elle ne retient plus rien', async () => {
		mount();
		await describeEntry('Écriture');
		expect(leave()).toBe(true);
		expect(unsavedChanges.pending).not.toBeNull();
		await describeEntry('');
		expect(leave()).toBe(false);
	});

	it('un montant seul retient aussi le lien', async () => {
		mount();
		await fireEvent.input(screen.getAllByPlaceholderText('0.00')[0], { target: { value: '12' } });
		expect(leave()).toBe(true);
	});

	it('en modification : rien de changé, le lien passe ; un libellé changé, il est retenu', async () => {
		mount(entry());
		expect(leave()).toBe(false);
		await describeEntry('Autre libellé');
		expect(leave()).toBe(true);
	});

	it('écriture enregistrée : plus rien n’est retenu, même avant que la page se referme', async () => {
		h.create.mockResolvedValue({ warnings: [] });
		const { onSuccess } = mount();
		await describeEntry('Écriture');
		for (const [i, number] of [
			[0, '1000'],
			[1, '1020']
		] as const) {
			const input = screen.getAllByRole('textbox', { name: 'Compte' })[i];
			await fireEvent.focus(input);
			const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number))!;
			await fireEvent.mouseDown(option);
			await fireEvent.blur(input);
		}
		const amounts = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(amounts[0], { target: { value: '10' } });
		await fireEvent.input(amounts[amounts.length - 1], { target: { value: '10' } });
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		expect(leave()).toBe(false);
	});

	/** Une écriture de 10 CHF, prête à partir. */
	async function complete() {
		await describeEntry('Écriture');
		for (const [i, number] of [
			[0, '1000'],
			[1, '1020']
		] as const) {
			const input = screen.getAllByRole('textbox', { name: 'Compte' })[i];
			await fireEvent.focus(input);
			await fireEvent.mouseDown(screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number))!);
			await fireEvent.blur(input);
		}
		const amounts = screen.getAllByPlaceholderText('0.00');
		await fireEvent.input(amounts[0], { target: { value: '10' } });
		await fireEvent.input(amounts[amounts.length - 1], { target: { value: '10' } });
	}

	it('relecture L1 : requête partie, le dialogue parle d’une issue inconnue ; enregistrée, il se ferme', async () => {
		let answer: (v: unknown) => void = () => {};
		h.create.mockReturnValue(new Promise((r) => (answer = r)));
		const { onSuccess, unmount } = mount();
		await complete();
		expect(leave()).toBe(true);
		expect(unsavedChanges.unknownOutcome).toBeNull();
		stayOnPage();
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		expect(leave()).toBe(true);
		expect(unsavedChanges.unknownOutcome).toContain('a peut-être abouti');
		answer({ warnings: [] });
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		unmount(); // ce que fait la page à la réussite
		expect(unsavedChanges.pending).toBeNull();
	});

	it('relecture L1 : réponse perdue, à la création comme à la modification', async () => {
		h.create.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'x' });
		const created = mount();
		await complete();
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await screen.findByTestId('journal-entry-unknown-outcome');
		expect(leave()).toBe(true);
		expect(unsavedChanges.unknownOutcome).toContain('a peut-être abouti');
		created.unmount();

		h.before.length = 0;
		h.update.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'x' });
		mount(entry());
		await describeEntry('Autre libellé');
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await waitFor(() => expect(h.update).toHaveBeenCalledTimes(1));
		await waitFor(() => {
			leave();
			expect(unsavedChanges.unknownOutcome).toContain('a peut-être été enregistrée');
		});
	});

	it('relecture L2 : Ctrl+S n’envoie rien sous le dialogue de sortie', async () => {
		h.create.mockResolvedValue({ warnings: [] });
		mount();
		await complete();
		expect(leave()).toBe(true);
		await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
		expect(h.create).not.toHaveBeenCalled();
		stayOnPage();
		await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
		await waitFor(() => expect(h.create).toHaveBeenCalledTimes(1));
	});

	it('relecture L3 : une ligne vide ajoutée ne retient rien', async () => {
		mount();
		await fireEvent.click(screen.getByRole('button', { name: '+ Ajouter une ligne' }));
		expect(leave()).toBe(false);
	});

	it('relecture L3 : un montant saisi dans l’Assistant TVA, non inséré, retient', async () => {
		mount();
		await fireEvent.click(within(screen.getByTestId('vat-assistant')).getAllByRole('button')[0]);
		await fireEvent.input(screen.getByTestId('vat-assistant').querySelector('input[inputmode="decimal"]')!, {
			target: { value: '100' }
		});
		expect(leave()).toBe(true);
	});
});
