/**
 * Story 105-5 (#2126) : les Paramètres dont la lecture de la société échoue affichent un avis d'erreur avec
 * *Réessayer*, jamais « Aucune organisation configurée. Complétez l'onboarding. » (branche retirée avec sa
 * clé `settings-no-company`, décision de Guy du 2026-12-16 : le serveur ne rend jamais 404 sur cette route).
 *
 * Mêmes mocks que `settings-page.test.ts` ; `i18nMsg` (d'`onboarding.svelte` et de `i18n.svelte`, que lit
 * `errorMessageOf`) rend le **repli français**.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { CompanyCurrentResponse } from '$lib/features/settings/settings.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: vi.fn(),
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
}));
const fetchCompanyCurrentMock = vi.hoisted(() => vi.fn<() => Promise<CompanyCurrentResponse>>());
vi.mock('$lib/features/settings/settings.api', () => ({
	updateCompanyIde: vi.fn(),
	updateCompanyName: vi.fn(),
	fetchCompanyCurrent: () => fetchCompanyCurrentMock(),
	updateCompanyAddress: vi.fn(),
	updateCompanyContactDetails: vi.fn(),
	updateCompanyEmail: vi.fn(),
	lockBooks: vi.fn(),
	releaseBooksLock: vi.fn(),
	fetchSessionSettings: vi.fn(),
	updateSessionSettings: vi.fn(),
	updateCurrencySettings: vi.fn(),
	sendTestEmail: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: () => Promise.resolve([]),
}));
vi.mock('$app/navigation', () => ({
	beforeNavigate: () => {},
	afterNavigate: () => {},
	goto: async () => {},
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: async () => [] }));

import Page from './+page.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

function societe(): CompanyCurrentResponse {
	return {
		company: {
			id: 1,
			name: 'Test SA',
			address: 'Rue Test 1\n1000 Lausanne',
			ideNumber: null,
			orgType: 'Pme',
			accountingLanguage: 'FR',
			instanceLanguage: 'FR',
			version: 1,
		} as unknown as CompanyCurrentResponse['company'],
		bankAccounts: [],
	};
}
const apiError = (message: string, status = 503, code = 'SERVICE_UNAVAILABLE') => ({ code, message, status });

function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const texte = (t: string) => document.body.textContent?.includes(t) ?? false;
const REPLI = "Les paramètres de l'organisation n'ont pas pu être chargés.";
const settle = () => new Promise((r) => setTimeout(r, 30));

beforeEach(() => {
	vi.resetAllMocks();
	authState.login({ userId: '2', username: 'u', role: 'Comptable', expiresIn: 900 }, { broadcast: false });
});
afterEach(() => {
	cleanup();
	authState.clearSession({ broadcast: false });
	resetUnsavedChangesForTests();
});

describe('Paramètres — erreur de chargement (105-5, #2126)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer ; ni « aucune organisation », ni la page, ni toast', async () => {
		fetchCompanyCurrentMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('settings-company-load-error')).not.toBeNull());
		const avis = tid('settings-company-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('settings-company-retry')).not.toBeNull();
		expect(texte('Aucune organisation configurée')).toBe(false);
		expect(tid('settings-books-lock')).toBeNull();
		expect(texte('Chargement…')).toBe(false);
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		fetchCompanyCurrentMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('settings-company-load-error')).not.toBeNull());
		expect(tid('settings-company-load-error')!.textContent).toContain(REPLI);
		expect(tid('settings-company-load-error')!.textContent).not.toContain('boom');
		cleanup();
		fetchCompanyCurrentMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('settings-company-load-error')).not.toBeNull());
		expect(tid('settings-company-load-error')!.textContent).toContain(REPLI);
	});

	it('AC3 : Réessayer relit UNE fois ; échec : l’avis revient ; succès : la page, l’avis levé', async () => {
		fetchCompanyCurrentMock.mockRejectedValueOnce(apiError('Panne 1'));
		render(Page);
		await waitFor(() => expect(tid('settings-company-retry')).not.toBeNull());
		expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(1);
		fetchCompanyCurrentMock.mockRejectedValueOnce(apiError('Panne 2'));
		await fireEvent.click(tid('settings-company-retry')!);
		await waitFor(() => expect(tid('settings-company-load-error')?.textContent).toContain('Panne 2'));
		expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2);
		fetchCompanyCurrentMock.mockResolvedValueOnce(societe());
		await fireEvent.click(tid('settings-company-retry')!);
		await waitFor(() => expect(tid('settings-books-lock')).not.toBeNull());
		expect(tid('settings-company-load-error')).toBeNull();
		expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(3);
	});

	it('AC4 : pendant la relecture, « Chargement… » seul ; ni avis, ni Réessayer, ni page', async () => {
		fetchCompanyCurrentMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('settings-company-retry')).not.toBeNull());
		const d = deferred<CompanyCurrentResponse>();
		fetchCompanyCurrentMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('settings-company-retry')!);
		await settle();
		expect(texte('Chargement…')).toBe(true);
		expect(tid('settings-company-load-error')).toBeNull();
		expect(tid('settings-company-retry')).toBeNull();
		expect(tid('settings-books-lock')).toBeNull();
		expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2);
		d.resolve(societe());
		await waitFor(() => expect(tid('settings-books-lock')).not.toBeNull());
		expect(fetchCompanyCurrentMock).toHaveBeenCalledTimes(2);
	});

	it.each([
		[404, 'NOT_FOUND'],
		[500, 'INTERNAL_ERROR'],
	])('AC6 : un %i donne l’avis comme toute erreur, jamais « aucune organisation »', async (status, code) => {
		fetchCompanyCurrentMock.mockRejectedValue(apiError('x', status, code));
		render(Page);
		await waitFor(() => expect(tid('settings-company-load-error')).not.toBeNull());
		expect(tid('settings-company-load-error')!.textContent).toContain('x');
		expect(tid('settings-company-retry')).not.toBeNull();
		expect(texte('Aucune organisation configurée')).toBe(false);
	});

	it('AC6 / AC9 : la clé settings-no-company n’existe plus dans aucun des quatre catalogues', () => {
		for (const locale of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			const ftl = readFileSync(join('../crates/kesh-i18n/locales', locale, 'messages.ftl'), 'utf8');
			expect(ftl, locale).toContain('settings-company-load-error =');
			expect(/^settings-no-company\s*=/m.test(ftl), locale).toBe(false);
		}
	});

	it('AC7 : société lue : la page, sans avis', async () => {
		fetchCompanyCurrentMock.mockResolvedValue(societe());
		render(Page);
		await waitFor(() => expect(tid('settings-books-lock')).not.toBeNull());
		expect(tid('settings-company-load-error')).toBeNull();
	});
});
