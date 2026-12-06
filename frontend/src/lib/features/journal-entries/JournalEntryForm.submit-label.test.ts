// Story 58-4 (#324, D6, AC1 d) — le bouton de l'écriture demande la clé de son MODE :
// `journal-entry-form-submit` à la création, `journal-entries-form-submit-edit` à la
// modification (`initialEntry` fourni). Un seul bouton, même `data-testid`, même repli
// « Valider » (les E2E et le manuel le citent dans les deux modes).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/svelte';

const { i18nSpy } = vi.hoisted(() => ({
	i18nSpy: vi.fn((_key: string, fallback: string) => fallback)
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	// Espion : rend le repli, et garde la clé demandée par chaque appel.
	i18nMsg: i18nSpy
}));
vi.mock('./journal-entries.api', () => ({
	createJournalEntry: vi.fn(),
	updateJournalEntry: vi.fn()
}));
vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyMissingFiscalYearOrFallback: vi.fn(() => false)
}));

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { JournalEntryResponse } from './journal-entries.types';

const COMPTES = [1, 2].map(
	(id) =>
		({
			id,
			companyId: 1,
			number: `${id}000`,
			name: `Compte ${id}000`,
			accountType: 'Asset',
			parentId: null,
			active: true,
			postable: true,
			version: 1,
			createdAt: '2026-01-01T00:00:00',
			updatedAt: '2026-01-01T00:00:00'
		}) as AccountResponse
);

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

/** Les clés demandées par les sites du bouton (`journal-entr…-form-submit…`). */
function clesDuBouton(): string[] {
	return i18nSpy.mock.calls
		.map((c) => c[0] as string)
		.filter((k) => k === 'journal-entry-form-submit' || k === 'journal-entries-form-submit-edit');
}

describe('JournalEntryForm — la clé du bouton suit le mode (#324)', () => {
	beforeEach(() => i18nSpy.mockClear());

	it('création : journal-entry-form-submit, jamais celle de la modification', () => {
		render(JournalEntryForm, {
			props: { accounts: COMPTES, accountsLoadError: false, onRetryAccounts: () => {}, onSuccess: vi.fn(), onCancel: vi.fn() }
		});
		expect(screen.getByTestId('journal-entry-submit').textContent?.trim()).toBe('Valider');
		expect(clesDuBouton()).toContain('journal-entry-form-submit');
		expect(clesDuBouton()).not.toContain('journal-entries-form-submit-edit');
	});

	it('modification (initialEntry fourni) : journal-entries-form-submit-edit, jamais celle de la création', () => {
		render(JournalEntryForm, {
			props: {
				accounts: COMPTES,
				accountsLoadError: false,
				onRetryAccounts: () => {},
				initialEntry: ENTRY,
				onSuccess: vi.fn(),
				onCancel: vi.fn()
			}
		});
		expect(screen.getByTestId('journal-entry-submit').textContent?.trim()).toBe('Valider');
		expect(clesDuBouton()).toContain('journal-entries-form-submit-edit');
		expect(clesDuBouton()).not.toContain('journal-entry-form-submit');
	});
});
