// Story 107-2 (#1891, #1892) — saisie d'écriture : chaque champ de montant porte un nom
// accessible (sens, ligne, devise), les en-têtes de colonne portent `scope="col"`, et un
// montant refusé est annoncé (`aria-invalid`, `aria-describedby` vers son message).
// Le mock d'`i18nMsg` rend le texte de repli : ce fichier ne prouve rien des catalogues
// (la garde `i18n-keys.test.ts` et le grep des clés dans les quatre `.ftl` s'en chargent).

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, screen, waitFor } from '@testing-library/svelte';

// Fusion de la PR #1997 (colonne « Code TVA ») dans release/2026-12-18 : le statut TVA et la
// liste des codes sont lus au montage dès qu'un code est actif ; une société inscrite les reçoit.
const { statusMock, listMock } = vi.hoisted(() => ({ statusMock: vi.fn(), listMock: vi.fn() }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m: string, k: string) => String(args?.[k] ?? ''))
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m: string, k: string) => String(args?.[k] ?? ''))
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
vi.mock('$lib/shared/utils/local-date', () => ({ todayLocal: () => '2026-03-15', todayInZurich: () => '2026-03-15' }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatStatus: statusMock }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: listMock, proposeVatCode: vi.fn() }));

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { createRateLookupCache } from './rate-lookup';
import { jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';

function account(id: number, number: string, extra: Partial<AccountResponse> = {}): AccountResponse {
	return {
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
		updatedAt: '2026-01-01T00:00:00',
		...extra
	};
}

const CHF = account(1, '1000');
const USD = account(10, '1022', { currency: 'USD' });
const ACCOUNTS = [CHF, USD, account(31, '6840', { accountType: 'Revenue' }), account(32, '6940', { accountType: 'Expense' })];

function monter(extra: Record<string, unknown> = {}) {
	return render(JournalEntryForm, {
		props: {
			accounts: ACCOUNTS,
			accountsLoadError: false,
			onRetryAccounts: () => {},
			onSuccess: vi.fn(),
			onCancel: vi.fn(),
			...extra
		}
	});
}

function monterFx() {
	const rateLookup = createRateLookupCache({
		lookup: vi.fn(async (currency: string, date: string) => ({
			currency,
			kind: 'month',
			rateDate: date,
			effectiveRate: '0.8846',
			source: 'afc',
			publishedRate: null,
			publishedUnit: null,
			sourceDate: null
		})) as unknown as Parameters<typeof createRateLookupCache>[0]['lookup'],
		fetch: vi.fn(),
		canFetch: () => true,
		today: () => '2026-03-15'
	});
	return monter({
		multiCurrency: true,
		companyFx: { fxGainAccountId: 31, fxLossAccountId: 32 },
		rateLookup
	});
}

async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
}

const champ = (id: string) => screen.getByTestId(id) as HTMLInputElement;

describe('JournalEntryForm — noms accessibles des montants (#1891)', () => {
	it('AC1 : Débit et Crédit de chaque ligne CHF portent « Sens, ligne N »', () => {
		monter();
		expect(screen.getByRole('textbox', { name: 'Débit, ligne 1' })).toBe(
			champ('journal-entry-line-debit-0')
		);
		expect(screen.getByRole('textbox', { name: 'Crédit, ligne 1' })).toBe(
			champ('journal-entry-line-credit-0')
		);
		expect(screen.getByRole('textbox', { name: 'Débit, ligne 2' })).toBe(
			champ('journal-entry-line-debit-1')
		);
		expect(screen.getByRole('textbox', { name: 'Crédit, ligne 2' })).toBe(
			champ('journal-entry-line-credit-1')
		);
	});

	it('AC2 : chaque <th> à intitulé porte scope="col", la cellule vide non', async () => {
		// `showProjectColumn` est un `$derived` interne (projets actifs ou ligne taguée) : on fournit un projet.
		// `showVatColumn` (PR #1997) : un code actif et une société inscrite à la date (`showVatCodeField`).
		statusMock.mockResolvedValue({
			date: '2026-03-15',
			subject: true,
			reason: null,
			registration: { id: 1, registeredFrom: '2020-01-01', registeredTo: null },
			setting: null
		});
		const jeu = jeuSuisse();
		listMock.mockResolvedValue(jeu);
		monter({
			vatCodes: jeu,
			projects: [{ id: 5, parentId: null, code: 'P1', name: 'Projet', description: null, archived: false, startDate: null, endDate: null, version: 1, createdAt: '2026-01-01T00:00:00' }]
		});
		await waitFor(() => expect(screen.getByRole('columnheader', { name: 'Code TVA' })).toBeTruthy());
		const ths = Array.from(document.querySelectorAll('table thead th'));
		const avecTexte = ths.filter((th) => (th.textContent ?? '').trim() !== '');
		// Compte, Débit, Crédit, Compte analytique, Code TVA : exactement cinq.
		expect(avecTexte.map((th) => (th.textContent ?? '').trim())).toEqual(
			expect.arrayContaining(['Compte analytique', 'Code TVA'])
		);
		expect(avecTexte.length).toBe(5);
		for (const th of avecTexte) {
			expect(th.getAttribute('scope'), (th.textContent ?? '').trim()).toBe('col');
		}
		for (const th of ths.filter((t) => (t.textContent ?? '').trim() === '')) {
			expect(th.hasAttribute('scope')).toBe(false);
		}
	});

	it('AC3 : les deux champs d’une ligne en devise ont des noms distincts', async () => {
		monterFx();
		await pick(0, '1022');
		const debit = screen.getByRole('textbox', { name: 'Débit, ligne 1 (USD)' });
		const credit = screen.getByRole('textbox', { name: 'Crédit, ligne 1 (USD)' });
		expect(debit).toBe(champ('journal-entry-line-fx-debit-0'));
		expect(credit).toBe(champ('journal-entry-line-fx-credit-0'));
		// AC5 : aucun champ de la ligne en devise ne désigne le message de montant CHF.
		expect(debit.hasAttribute('aria-describedby')).toBe(false);
		expect(credit.hasAttribute('aria-describedby')).toBe(false);
	});
});

describe('JournalEntryForm — montant refusé annoncé (#1892)', () => {
	async function saisir(id: string, valeur: string) {
		await fireEvent.input(champ(id), { target: { value: valeur } });
	}

	it('AC4/AC5/AC6 : ambigu puis illisible puis corrigé', async () => {
		monter();
		const debit = champ('journal-entry-line-debit-0');
		const credit = champ('journal-entry-line-credit-0');

		// Vide : rien.
		expect(debit.getAttribute('aria-invalid')).toBeNull();
		expect(debit.hasAttribute('aria-describedby')).toBe(false);

		// Ambigu.
		await saisir('journal-entry-line-debit-0', '1.234');
		await waitFor(() => expect(debit.getAttribute('aria-invalid')).toBe('true'));
		const message = screen.getByTestId('journal-entry-line-amount-ambiguous');
		expect(message.id).toBe('journal-entry-line-amount-problem-0');
		expect(debit.getAttribute('aria-describedby')).toBe(message.id);
		expect(document.getElementById(debit.getAttribute('aria-describedby')!)).toBe(message);
		// Le champ lisible (vide) de la même ligne ne désigne pas le message.
		expect(credit.getAttribute('aria-invalid')).toBeNull();
		expect(credit.hasAttribute('aria-describedby')).toBe(false);
		// AC6 : l'alignement est conservé.
		expect(debit.classList.contains('tabular-nums')).toBe(true);
		expect(debit.classList.contains('text-right')).toBe(true);

		// Illisible.
		await saisir('journal-entry-line-debit-0', '12x4');
		await waitFor(() => screen.getByTestId('journal-entry-line-amount-unreadable'));
		const illisible = screen.getByTestId('journal-entry-line-amount-unreadable');
		expect(illisible.id).toBe('journal-entry-line-amount-problem-0');
		expect(debit.getAttribute('aria-invalid')).toBe('true');
		expect(debit.getAttribute('aria-describedby')).toBe(illisible.id);
		expect(debit.classList.contains('text-right')).toBe(true);

		// Le crédit refusé aussi.
		await saisir('journal-entry-line-debit-0', '');
		await saisir('journal-entry-line-credit-0', 'abc');
		await waitFor(() => expect(credit.getAttribute('aria-invalid')).toBe('true'));
		expect(credit.getAttribute('aria-describedby')).toBe('journal-entry-line-amount-problem-0');
		expect(credit.classList.contains('text-right')).toBe(true);
		expect(debit.getAttribute('aria-invalid')).toBeNull();

		// Corrigé : l'attribut disparaît.
		await saisir('journal-entry-line-credit-0', '12.50');
		await waitFor(() => expect(credit.getAttribute('aria-invalid')).toBeNull());
		expect(credit.hasAttribute('aria-describedby')).toBe(false);
		expect(document.getElementById('journal-entry-line-amount-problem-0')).toBeNull();
	});

	it('la ligne 2 : l’id suit la ligne', async () => {
		monter();
		await saisir('journal-entry-line-debit-1', '1.234');
		await waitFor(() =>
			expect(champ('journal-entry-line-debit-1').getAttribute('aria-describedby')).toBe(
				'journal-entry-line-amount-problem-1'
			)
		);
		expect(champ('journal-entry-line-debit-0').hasAttribute('aria-describedby')).toBe(false);
	});
});
