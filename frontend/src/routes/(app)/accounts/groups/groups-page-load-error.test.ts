/**
 * Story 105-3 (#2127) : la page *Créer des groupes* dont le plan ne se charge pas affiche un avis d'erreur avec
 * *Réessayer*, jamais une grille vide ; la sélection, le mode et les choix survivent à un échec de relecture.
 *
 * Le mock d'`i18nMsg` rend le **repli français** : l'AC2 ne se vérifie pas autrement.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import { toast } from 'svelte-sonner';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

const fetchAccountsMock = vi.fn<(includeArchived?: boolean) => Promise<AccountResponse[]>>();
const applyGroupsMock = vi.fn();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (includeArchived?: boolean) => fetchAccountsMock(includeArchived),
	applyGroups: (req: unknown) => applyGroupsMock(req),
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: () => Promise.resolve([]),
}));

import Page from './+page.svelte';

const account = (id: number, number: string, name: string, parentId: number | null): AccountResponse => ({
	id,
	companyId: 1,
	number,
	name,
	accountType: 'Asset',
	parentId,
	active: true,
	role: null,
	postable: true,
	letterable: false,
	currencyLocked: true,
	version: 2,
	createdAt: '2026-01-01T00:00:00',
	updatedAt: '2026-01-01T00:00:00',
});
const PLAN = [
	{ ...account(1, '10', 'Actifs circulants', null), currencyLocked: false },
	account(2, '1030', 'Banque A CHF', 1),
	account(3, '1031', 'Banque A EUR', 1),
];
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
const settle = () => new Promise((r) => setTimeout(r, 30));

beforeEach(() => {
	fetchAccountsMock.mockReset();
	applyGroupsMock.mockReset();
	vi.mocked(toast.error).mockReset();
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});
afterEach(async () => {
	await authState.logout();
});

/** Plan lu, deux comptes cochés, proposition acceptée, puis un refus du serveur : *Recharger le plan* s'offre. */
async function jusquAuRefus() {
	fetchAccountsMock.mockResolvedValueOnce(PLAN);
	applyGroupsMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'Conflit', status: 409 });
	render(Page);
	await fireEvent.click(await screen.findByTestId('account-groups-check-1030'));
	await fireEvent.click(screen.getByTestId('account-groups-check-1031'));
	const card = await screen.findByTestId('account-groups-proposal-digit:103');
	await fireEvent.click(card.querySelector('[data-testid="account-groups-accept"]')!);
	await fireEvent.click(screen.getByTestId('account-groups-confirm'));
	await screen.findByTestId('account-groups-reload');
}

describe('groupes de comptes — erreur de chargement (105-3, #2127)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer, ni grille, ni toast ; le pied reste, Confirmer inactif', async () => {
		fetchAccountsMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		expect(tid('account-groups-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('account-groups-load-error')!.textContent).toContain('Service indisponible');
		expect(tid('account-groups-retry')).not.toBeNull();
		expect(tid('account-groups-selection')).toBeNull();
		expect(toast.error).not.toHaveBeenCalled();
		expect(tid('account-groups-footer')).not.toBeNull();
		expect((tid('account-groups-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		fetchAccountsMock.mockRejectedValue(new Error('boom'));
		const { unmount } = render(Page);
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		expect(tid('account-groups-load-error')!.textContent).toContain("Le plan comptable n'a pas pu être chargé.");
		expect(tid('account-groups-load-error')!.textContent).not.toContain('boom');
		unmount();
		fetchAccountsMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		expect(tid('account-groups-load-error')!.textContent).toContain("Le plan comptable n'a pas pu être chargé.");
	});

	it('AC3 : Réessayer relit UNE fois (archivés compris) ; la grille revient, l’avis disparaît', async () => {
		fetchAccountsMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		const n = fetchAccountsMock.mock.calls.length;
		fetchAccountsMock.mockResolvedValueOnce(PLAN);
		await fireEvent.click(tid('account-groups-retry')!);
		await waitFor(() => expect(tid('account-groups-selection')).not.toBeNull());
		expect(fetchAccountsMock.mock.calls.length).toBe(n + 1);
		expect(fetchAccountsMock).toHaveBeenLastCalledWith(true);
		expect(tid('account-groups-load-error')).toBeNull();
	});

	it('AC3 : la sélection et la proposition survivent à un échec de relecture, puis à Réessayer', async () => {
		await jusquAuRefus();
		fetchAccountsMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		expect(tid('account-groups-selection')).toBeNull();
		fetchAccountsMock.mockResolvedValueOnce(PLAN);
		await fireEvent.click(tid('account-groups-retry')!);
		await waitFor(() => expect(tid('account-groups-selection')).not.toBeNull());
		expect((screen.getByTestId('account-groups-check-1030') as HTMLInputElement).checked).toBe(true);
		expect((screen.getByTestId('account-groups-check-1031') as HTMLInputElement).checked).toBe(true);
		expect(screen.getByTestId('account-groups-proposal-digit:103').getAttribute('data-state')).toBe('accepted');
	});

	it('AC4 : Réessayer en attente après un échec au montage : « Chargement… » seul', async () => {
		fetchAccountsMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		const d = deferred<AccountResponse[]>();
		fetchAccountsMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('account-groups-retry')!);
		await waitFor(() => expect(texte('Chargement…')).toBe(true));
		expect(tid('account-groups-load-error')).toBeNull();
		expect(tid('account-groups-selection')).toBeNull();
		d.resolve(PLAN);
		await waitFor(() => expect(tid('account-groups-selection')).not.toBeNull());
	});

	it('AC4 (i) : la plus ancienne rejette après la plus récente réussie : ni avis, grille intacte', async () => {
		await jusquAuRefus();
		const a = deferred<AccountResponse[]>();
		const b = deferred<AccountResponse[]>();
		fetchAccountsMock.mockReturnValueOnce(a.promise);
		await fireEvent.click(screen.getByTestId('account-groups-reload')); // lecture A (la grille reste)
		await fireEvent.click(screen.getByTestId('account-groups-confirm')); // nouveau refus
		await screen.findByTestId('account-groups-reload');
		fetchAccountsMock.mockReturnValueOnce(b.promise);
		await fireEvent.click(screen.getByTestId('account-groups-reload')); // lecture B
		b.resolve(PLAN);
		await settle();
		a.reject(apiError('Périmée'));
		await settle();
		expect(tid('account-groups-load-error')).toBeNull();
		expect(tid('account-groups-selection')).not.toBeNull();
	});

	it('AC4 (ii) : la plus ancienne réussit après la plus récente en échec : l’avis reste, la grille masquée', async () => {
		await jusquAuRefus();
		const a = deferred<AccountResponse[]>();
		const b = deferred<AccountResponse[]>();
		fetchAccountsMock.mockReturnValueOnce(a.promise);
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		await fireEvent.click(screen.getByTestId('account-groups-confirm'));
		await screen.findByTestId('account-groups-reload');
		fetchAccountsMock.mockReturnValueOnce(b.promise);
		await fireEvent.click(screen.getByTestId('account-groups-reload'));
		b.reject(apiError('Récente en échec'));
		await waitFor(() => expect(tid('account-groups-load-error')).not.toBeNull());
		a.resolve(PLAN);
		await settle();
		expect(tid('account-groups-load-error')!.textContent).toContain('Récente en échec');
		expect(tid('account-groups-selection')).toBeNull();

		// Réessayer en attente : « Chargement… », non l'ancienne grille posée par la lecture périmée (M5).
		fetchAccountsMock.mockReturnValueOnce(deferred<AccountResponse[]>().promise);
		await fireEvent.click(tid('account-groups-retry')!);
		await waitFor(() => expect(texte('Chargement…')).toBe(true));
		expect(tid('account-groups-selection')).toBeNull();
	});

	it('AC5 : un plan réellement vide rend la grille, sans avis ni « Chargement… »', async () => {
		fetchAccountsMock.mockResolvedValue([]);
		render(Page);
		await waitFor(() => expect(tid('account-groups-selection')).not.toBeNull());
		expect(tid('account-groups-load-error')).toBeNull();
		expect(texte('Chargement…')).toBe(false);
	});

	it('AC10 : non authentifié, l’écran dit « Chargement… » et ne montre pas la grille', async () => {
		await authState.logout();
		render(Page);
		await settle();
		expect(texte('Chargement…')).toBe(true);
		expect(tid('account-groups-selection')).toBeNull();
	});
});
