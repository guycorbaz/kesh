// Story 89-8 (#1938, AC4b) — la page « Conversion de devises » charge les comptes, puis monte
// l'assistant : si le chargement échoue, « Réessayer » ne relit que les comptes (jamais la société
// ni les exercices) et rouvre les champs de compte. Premier test de cette page.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback
}));
vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));

const fetchAccountsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (...a: unknown[]) => fetchAccountsMock(...a)
}));
const companyMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: () => companyMock()
}));
const fiscalYearsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: () => fiscalYearsMock()
}));
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	postConversion: vi.fn(),
	postFxConversion: vi.fn()
}));
vi.mock('$lib/features/fx-rates/fx-rates.api', async (importOriginal) => {
	const orig = await importOriginal<Record<string, unknown>>();
	return { ...orig, lookupRate: vi.fn(), fetchRates: vi.fn() };
});

import Page from './+page.svelte';

const COMPTE = {
	id: 1,
	companyId: 1,
	number: '1021',
	name: 'Banque EUR',
	accountType: 'Asset',
	parentId: null,
	active: true,
	postable: true,
	version: 1,
	createdAt: '',
	updatedAt: ''
} as AccountResponse;

beforeEach(() => {
	fetchAccountsMock.mockReset();
	companyMock.mockResolvedValue({
		company: { fxGainAccountId: 31, fxLossAccountId: 32, fxTransitAccountId: 30 }
	});
	fiscalYearsMock.mockResolvedValue([
		{ id: 1, startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' }
	]);
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('conversion — société ou exercices illisibles (#1324)', () => {
	for (const [name, mock] of [
		['la société', companyMock],
		['les exercices', fiscalYearsMock]
	] as const) {
		it(`${name} en échec : l'erreur remplace l'assistant ; Réessayer relit et l'affiche`, async () => {
			fetchAccountsMock.mockResolvedValue([COMPTE]);
			mock.mockRejectedValueOnce(new Error('réseau'));
			const { findByTestId, queryByTestId, getByRole } = render(Page);
			const erreur = await findByTestId('conversion-load-error');
			expect(erreur.getAttribute('role')).toBe('alert');
			expect(queryByTestId('conversion-assistant')).toBeNull();
			await fireEvent.click(getByRole('button', { name: 'Réessayer' }));
			await findByTestId('conversion-assistant');
			expect(queryByTestId('conversion-load-error')).toBeNull();
		});
	}
});

describe('conversion — liste des comptes en échec (Story 89-8)', () => {
	it('échec : champs en lecture seule ; Réessayer ne relit que les comptes ; un second échec laisse le motif ; un succès rouvre', async () => {
		fetchAccountsMock.mockRejectedValue(new Error('réseau'));
		const { container, queryAllByTestId, findAllByTestId } = render(Page);
		const champs = () =>
			Array.from(container.querySelectorAll<HTMLInputElement>('input[aria-autocomplete="list"]'));
		const boutons = await findAllByTestId('account-retry');
		expect(champs().length).toBeGreaterThanOrEqual(2);
		for (const c of champs()) expect(c.readOnly).toBe(true);

		const societeAvant = companyMock.mock.calls.length;
		const exercicesAvant = fiscalYearsMock.mock.calls.length;
		const appelsAvant = fetchAccountsMock.mock.calls.length;
		await fireEvent.click(boutons[0]);
		await waitFor(() => expect(fetchAccountsMock.mock.calls.length).toBe(appelsAvant + 1));
		await new Promise((r) => setTimeout(r, 0));
		for (const c of champs()) expect(c.readOnly).toBe(true);

		fetchAccountsMock.mockResolvedValue([COMPTE]);
		await fireEvent.click(queryAllByTestId('account-retry')[0]);
		await waitFor(() => expect(champs().every((c) => !c.readOnly)).toBe(true));
		expect(queryAllByTestId('account-retry').length).toBe(0);
		expect(fetchAccountsMock).toHaveBeenLastCalledWith(false);
		expect(companyMock.mock.calls.length).toBe(societeAvant);
		expect(fiscalYearsMock.mock.calls.length).toBe(exercicesAvant);
	});
});
