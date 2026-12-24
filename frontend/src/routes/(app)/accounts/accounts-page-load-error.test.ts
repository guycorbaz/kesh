/**
 * Story 105-3 (#2120) : le plan comptable qui ne se charge pas affiche un avis d'erreur avec *Réessayer*,
 * jamais « Aucun élément trouvé. » ni l'ancien arbre (motif de la 101-3 et de la 105-2).
 *
 * Le mock d'`i18nMsg` rend le **repli français** (et non `⟦clé⟧`) : l'AC2 ne se vérifie pas autrement.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { toast } from 'svelte-sonner';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
	updateAccount: vi.fn(),
	createAccount: vi.fn(),
	archiveAccount: vi.fn(),
	reactivateAccount: vi.fn(),
	downloadAccountsExport: vi.fn(),
}));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: () => Promise.reject(new Error('non simulée')),
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: () => Promise.resolve([]) }));

import Page from './+page.svelte';

const compte = (id: number, number: string, name: string): AccountResponse => ({
	id,
	companyId: 1,
	number,
	name,
	accountType: 'Expense',
	parentId: null,
	active: true,
	role: null,
	postable: true,
	letterable: false,
	version: 1,
	createdAt: '2026-01-01T00:00:00',
	updatedAt: '2026-01-01T00:00:00',
});
const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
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
const VIDE = 'Aucun élément trouvé.';
const settle = () => new Promise((r) => setTimeout(r, 30));
const bascule = () => fireEvent.click(screen.getByTestId('account-show-archived-toggle'));

beforeEach(() => {
	fetchAccountsMock.mockReset();
	vi.mocked(toast.error).mockReset();
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});
afterEach(async () => {
	await authState.logout();
});

describe('plan comptable — erreur de chargement (105-3, #2120)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer, ni vide, ni arbre, ni toast', async () => {
		fetchAccountsMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		expect(tid('accounts-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('accounts-load-error')!.textContent).toContain('Service indisponible');
		expect(tid('accounts-retry')).not.toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(tid('account-table')).toBeNull();
		expect(toast.error).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		fetchAccountsMock.mockRejectedValue(new Error('boom'));
		const { unmount } = render(Page);
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		expect(tid('accounts-load-error')!.textContent).toContain("Le plan comptable n'a pas pu être chargé.");
		expect(tid('accounts-load-error')!.textContent).not.toContain('boom');
		unmount();
		fetchAccountsMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		expect(tid('accounts-load-error')!.textContent).toContain("Le plan comptable n'a pas pu être chargé.");
		expect(texte(VIDE)).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois avec les archivés cochés, et lève l’avis', async () => {
		fetchAccountsMock.mockResolvedValueOnce([compte(1, '6500', 'Frais de bureau')]);
		render(Page);
		await waitFor(() => expect(texte('Frais de bureau')).toBe(true));
		fetchAccountsMock.mockRejectedValueOnce(apiError('Panne'));
		await bascule();
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		expect(fetchAccountsMock).toHaveBeenLastCalledWith(true);
		const n = fetchAccountsMock.mock.calls.length;

		fetchAccountsMock.mockResolvedValueOnce([compte(2, '6600', 'Publicité')]);
		await fireEvent.click(tid('accounts-retry')!);
		await waitFor(() => expect(texte('Publicité')).toBe(true));
		expect(fetchAccountsMock.mock.calls.length).toBe(n + 1);
		expect(fetchAccountsMock).toHaveBeenLastCalledWith(true);
		expect(tid('accounts-load-error')).toBeNull();
	});

	it('AC4 : la case des archivés relit et lève l’avis ; Réessayer en attente : « Chargement… » seul', async () => {
		fetchAccountsMock.mockResolvedValueOnce([compte(1, '6500', 'Frais de bureau')]);
		render(Page);
		await waitFor(() => expect(texte('Frais de bureau')).toBe(true));
		fetchAccountsMock.mockRejectedValueOnce(apiError('Panne'));
		await bascule();
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		expect(texte('Frais de bureau')).toBe(false);

		const d = deferred<AccountResponse[]>();
		const n = fetchAccountsMock.mock.calls.length;
		fetchAccountsMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('accounts-retry')!);
		await waitFor(() => expect(texte('Chargement…')).toBe(true));
		expect(tid('accounts-load-error')).toBeNull();
		expect(tid('account-table')).toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(fetchAccountsMock.mock.calls.length).toBe(n + 1);
		d.resolve([compte(1, '6500', 'Frais de bureau')]);
		await waitFor(() => expect(tid('account-table')).not.toBeNull());

		// Un changement de la case, après une erreur, relit et lève l’avis.
		fetchAccountsMock.mockRejectedValueOnce(apiError('Panne bis'));
		await bascule();
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		fetchAccountsMock.mockResolvedValueOnce([compte(1, '6500', 'Frais de bureau')]);
		await bascule();
		await waitFor(() => expect(tid('accounts-load-error')).toBeNull());
		expect(tid('account-table')).not.toBeNull();
	});

	it('AC4 (i) : la plus ancienne rejette après la plus récente réussie : ni avis, arbre intact', async () => {
		const a = deferred<AccountResponse[]>();
		fetchAccountsMock.mockReturnValueOnce(a.promise); // montage, laissé en attente
		fetchAccountsMock.mockResolvedValueOnce([compte(2, '6600', 'Publicité')]);
		render(Page);
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(1));
		await bascule();
		await waitFor(() => expect(texte('Publicité')).toBe(true));
		a.reject(apiError('Périmée'));
		await settle();
		expect(tid('accounts-load-error')).toBeNull();
		expect(texte('Publicité')).toBe(true);
	});

	it('AC4 (ii) : la plus ancienne réussit après la plus récente en échec ; Réessayer en attente : « Chargement… », pas l’ancien arbre', async () => {
		const a = deferred<AccountResponse[]>();
		fetchAccountsMock.mockReturnValueOnce(a.promise);
		fetchAccountsMock.mockRejectedValueOnce(apiError('Récente en échec'));
		render(Page);
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(1));
		await bascule();
		await waitFor(() => expect(tid('accounts-load-error')).not.toBeNull());
		a.resolve([compte(1, '6500', 'Ancien arbre')]);
		await settle();
		expect(tid('accounts-load-error')!.textContent).toContain('Récente en échec');
		expect(texte('Ancien arbre')).toBe(false);

		fetchAccountsMock.mockReturnValueOnce(deferred<AccountResponse[]>().promise);
		await fireEvent.click(tid('accounts-retry')!);
		await waitFor(() => expect(texte('Chargement…')).toBe(true));
		expect(texte('Ancien arbre')).toBe(false);
		expect(tid('account-table')).toBeNull();
	});

	it('AC4 (iii) : la plus ancienne résolue, la plus récente en attente : toujours « Chargement… »', async () => {
		const a = deferred<AccountResponse[]>();
		const b = deferred<AccountResponse[]>();
		fetchAccountsMock.mockReturnValueOnce(a.promise);
		fetchAccountsMock.mockReturnValueOnce(b.promise);
		render(Page);
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(1));
		await bascule();
		await waitFor(() => expect(fetchAccountsMock).toHaveBeenCalledTimes(2));
		a.resolve([]);
		await settle();
		expect(texte('Chargement…')).toBe(true);
		expect(texte(VIDE)).toBe(false);
		b.resolve([compte(2, '6600', 'Publicité')]);
		await waitFor(() => expect(texte('Publicité')).toBe(true));
	});

	it('AC5 : un plan réellement vide dit « Aucun élément trouvé. », sans avis', async () => {
		fetchAccountsMock.mockResolvedValue([]);
		render(Page);
		await waitFor(() => expect(texte(VIDE)).toBe(true));
		expect(tid('accounts-load-error')).toBeNull();
	});

	it('AC10 : non authentifié, l’écran dit « Chargement… » et non « Aucun élément trouvé. »', async () => {
		await authState.logout();
		render(Page);
		await settle();
		expect(texte('Chargement…')).toBe(true);
		expect(texte(VIDE)).toBe(false);
		expect(fetchAccountsMock).not.toHaveBeenCalled();
	});
});
