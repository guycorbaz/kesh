// Story 88-2 (AC-8) — le formulaire d'édition sous GEL DES MONTANTS : la date,
// les comptes, les montants et l'ajout ou le retrait de lignes sont figés, avec
// l'explication ; le journal, le libellé, le code TVA et les comptes analytiques
// restent modifiables, et le `PUT` d'attributs part. Sans gel, rien n'est figé.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/svelte';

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

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type {
	EditPermission,
	JournalEntryDetailResponse
} from './journal-entries.types';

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

const PERMIS = { verdict: 'allowed', cause: null } as const;

const GEL_MONTANTS: EditPermission = {
	amounts: {
		verdict: 'refused',
		cause: {
			code: 'ACCOUNT_FROZEN_AMOUNTS',
			label: '1000',
			details: { accountId: 1, accountNumber: '1000', through: '2026-06-30' }
		}
	},
	vatAttributes: PERMIS,
	otherAttributes: PERMIS,
	attachDocument: PERMIS,
	deleteDocument: PERMIS,
	freezes: [
		{
			code: 'ACCOUNT_FROZEN_AMOUNTS',
			label: '1000',
			details: { accountId: 1, accountNumber: '1000', through: '2026-06-30' }
		}
	]
};

const SANS_GEL: EditPermission = {
	amounts: PERMIS,
	vatAttributes: PERMIS,
	otherAttributes: PERMIS,
	attachDocument: PERMIS,
	deleteDocument: PERMIS,
	freezes: []
};

function entree(editPermission: EditPermission, lignes = 2): JournalEntryDetailResponse {
	return {
		id: 42,
		companyId: 1,
		fiscalYearId: 7,
		entryNumber: 3,
		entryDate: '2026-04-10',
		journal: 'OD',
		description: 'Écriture gelée',
		version: 1,
		reversesEntryId: null,
		lines: Array.from({ length: lignes }, (_, i) => ({
			id: i + 1,
			accountId: i === 0 ? 1 : 2,
			lineOrder: i + 1,
			debit: i === 0 ? '100.0000' : '0.0000',
			credit: i === 0 ? '0.0000' : i === 1 ? '100.0000' : '0.0000',
			projectId: null,
			letteringKey: null,
			letteringCode: null,
			letteringOrigin: null
		})),
		createdAt: '2026-04-10T10:00:00',
		updatedAt: '2026-04-10T10:00:00',
		reversedByEntryId: null,
		reversable: true,
		reversalBlockedBy: null,
		reversalBlockedLabel: null,
		modifiable: true,
		modificationBlockedBy: null,
		modificationBlockedLabel: null,
		sourceDocument: null,
		editPermission
	};
}

function monter(e: JournalEntryDetailResponse) {
	return render(JournalEntryForm, {
		props: {
			accounts: [account(1, '1000'), account(2, '2000')],
			accountsLoadError: false,
			onRetryAccounts: () => {},
			initialEntry: e,
			entryFiscalYear: { startDate: '2026-01-01', endDate: '2026-12-31' },
			onSuccess: vi.fn(),
			onCancel: vi.fn()
		}
	});
}

describe('JournalEntryForm — gel des montants (88-2, AC-8)', () => {
	beforeEach(() => updateMock.mockReset());

	it('date, comptes, montants et lignes figés, avec l’explication', () => {
		monter(entree(GEL_MONTANTS, 3));
		expect(screen.getByTestId('journal-entry-amounts-frozen').textContent).toContain(
			'le journal, le libellé, le code TVA et les comptes analytiques restent modifiables'
		);
		expect((document.getElementById('entry-date') as HTMLInputElement).disabled).toBe(true);
		for (const champ of document.querySelectorAll<HTMLInputElement>(
			'input[aria-autocomplete="list"]'
		)) {
			expect(champ.disabled).toBe(true);
		}
		for (const i of [0, 1, 2]) {
			expect((screen.getByTestId(`journal-entry-line-debit-${i}`) as HTMLInputElement).disabled).toBe(true);
			expect((screen.getByTestId(`journal-entry-line-credit-${i}`) as HTMLInputElement).disabled).toBe(true);
		}
		expect(screen.queryByRole('button', { name: 'Retirer cette ligne' })).toBeNull();
		expect(
			(screen.getByRole('button', { name: /Ajouter une ligne/ }) as HTMLButtonElement).disabled
		).toBe(true);
		// Le libellé reste modifiable.
		expect((document.getElementById('entry-description') as HTMLInputElement).disabled).toBe(false);
	});

	it('le PUT d’un libellé part, montants inchangés', async () => {
		updateMock.mockResolvedValueOnce(entree(GEL_MONTANTS));
		monter(entree(GEL_MONTANTS));
		const libelle = document.getElementById('entry-description') as HTMLInputElement;
		await fireEvent.input(libelle, { target: { value: 'Libellé corrigé' } });
		await fireEvent.click(screen.getByRole('button', { name: 'Valider' }));
		await new Promise((r) => setTimeout(r, 0));
		expect(updateMock).toHaveBeenCalledTimes(1);
		const payload = updateMock.mock.calls[0][1] as {
			description: string;
			entryDate: string;
			lines: Array<{ accountId: number; debit: string; credit: string }>;
		};
		expect(payload.description).toBe('Libellé corrigé');
		expect(payload.entryDate).toBe('2026-04-10');
		expect(payload.lines.map((l) => l.accountId)).toEqual([1, 2]);
	});

	it('sans gel : rien n’est figé, aucune explication', () => {
		monter(entree(SANS_GEL, 3));
		expect(screen.queryByTestId('journal-entry-amounts-frozen')).toBeNull();
		expect((document.getElementById('entry-date') as HTMLInputElement).disabled).toBe(false);
		expect((screen.getByTestId('journal-entry-line-debit-0') as HTMLInputElement).disabled).toBe(false);
		expect(screen.getAllByRole('button', { name: 'Retirer cette ligne' }).length).toBe(3);
	});
});
