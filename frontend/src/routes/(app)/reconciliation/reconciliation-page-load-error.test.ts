/**
 * Story 105-5 (#2125) : la page de réconciliation dont la lecture des comptes bancaires échoue affiche un
 * avis d'erreur avec *Réessayer*, jamais « Aucun compte bancaire configuré. » (motif des 101-3 et 105-2).
 *
 * Le mock d'`i18nMsg` rend le **repli français** : l'AC2 (texte de repli) ne se vérifie pas autrement.
 * Pas de jeton de séquence à la page : un seul déclencheur (le montage), et *Réessayer* disparaît sous le
 * chargement dès le premier clic ; deux lectures ne peuvent pas se croiser (AC4 compte les lectures).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: vi.fn(),
}));

const getMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/api-client')>()),
	apiClient: { get: (...a: unknown[]) => getMock(...a) },
}));

vi.mock('$lib/features/reconciliation/ReconciliationProposals.svelte', async () => ({
	default: (await import('./ReconciliationProposalsStub.test.svelte')).default,
}));

import Page from './+page.svelte';

const compte = (id: number, bankName: string) => ({
	id,
	bankName,
	description: null,
	iban: 'CH9300762011623852957',
	qrIban: null,
	isPrimary: id === 1,
	provider: null,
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
const VIDE = 'Aucun compte bancaire configuré.';
const REPLI = "Les comptes bancaires n'ont pas pu être chargés.";
const settle = () => new Promise((r) => setTimeout(r, 30));

beforeEach(() => {
	vi.clearAllMocks();
	getMock.mockReset();
});
afterEach(() => cleanup());

describe('réconciliation — erreur de chargement (105-5, #2125)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer ; ni « aucun compte », ni choix du compte, ni propositions, ni toast', async () => {
		getMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('reconciliation-load-error')).not.toBeNull());
		const avis = tid('reconciliation-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('reconciliation-retry')).not.toBeNull();
		expect(tid('reconciliation-no-account')).toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(texte('Aucune organisation configurée')).toBe(false);
		expect(tid('bank-account-select')).toBeNull();
		expect(tid('proposals-stub')).toBeNull();
		expect(tid('reconciliation-page-loading')).toBeNull();
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		getMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('reconciliation-load-error')).not.toBeNull());
		expect(tid('reconciliation-load-error')!.textContent).toContain(REPLI);
		expect(tid('reconciliation-load-error')!.textContent).not.toContain('boom');
		cleanup();
		getMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('reconciliation-load-error')).not.toBeNull());
		expect(tid('reconciliation-load-error')!.textContent).toContain(REPLI);
		expect(texte(VIDE)).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois ; succès : le premier compte et ses propositions, l’avis levé', async () => {
		getMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('reconciliation-retry')).not.toBeNull());
		expect(getMock).toHaveBeenCalledTimes(1);
		getMock.mockResolvedValueOnce({ company: {}, bankAccounts: [compte(4, 'UBS'), compte(9, 'BCV')] });
		await fireEvent.click(tid('reconciliation-retry')!);
		await waitFor(() => expect(tid('bank-account-select')).not.toBeNull());
		expect(getMock).toHaveBeenCalledTimes(2);
		expect(getMock).toHaveBeenLastCalledWith('/api/v1/companies/current');
		expect(tid('reconciliation-load-error')).toBeNull();
		expect((tid('bank-account-select') as HTMLSelectElement).value).toBe('4');
		expect(tid('proposals-stub')!.textContent).toBe('4');
	});

	it('AC3 : Réessayer en échec : l’avis revient ; réussi sans compte : « aucun compte », réellement', async () => {
		getMock.mockRejectedValueOnce(apiError('Panne 1'));
		render(Page);
		await waitFor(() => expect(tid('reconciliation-retry')).not.toBeNull());
		getMock.mockRejectedValueOnce(apiError('Panne 2'));
		await fireEvent.click(tid('reconciliation-retry')!);
		await waitFor(() => expect(tid('reconciliation-load-error')?.textContent).toContain('Panne 2'));
		expect(getMock).toHaveBeenCalledTimes(2);
		getMock.mockResolvedValueOnce({ company: {}, bankAccounts: [] });
		await fireEvent.click(tid('reconciliation-retry')!);
		await waitFor(() => expect(tid('reconciliation-no-account')).not.toBeNull());
		expect(tid('reconciliation-load-error')).toBeNull();
		expect(getMock).toHaveBeenCalledTimes(3);
	});

	it('AC4 : pendant la relecture, le chargement seul ; ni avis, ni Réessayer, ni « aucun compte », ni contenu', async () => {
		getMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('reconciliation-retry')).not.toBeNull());
		const d = deferred<unknown>();
		getMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('reconciliation-retry')!);
		await settle();
		expect(tid('reconciliation-page-loading')).not.toBeNull();
		expect(tid('reconciliation-load-error')).toBeNull();
		expect(tid('reconciliation-retry')).toBeNull();
		expect(tid('reconciliation-no-account')).toBeNull();
		expect(tid('bank-account-select')).toBeNull();
		expect(tid('proposals-stub')).toBeNull();
		expect(getMock).toHaveBeenCalledTimes(2);
		d.resolve({ company: {}, bankAccounts: [compte(1, 'UBS')] });
		await waitFor(() => expect(tid('proposals-stub')).not.toBeNull());
		expect(tid('reconciliation-page-loading')).toBeNull();
		expect(getMock).toHaveBeenCalledTimes(2);
	});

	it('AC7 : une réponse sans compte reste « aucun compte », sans avis ni chargement', async () => {
		getMock.mockResolvedValue({ company: {}, bankAccounts: [] });
		render(Page);
		await waitFor(() => expect(tid('reconciliation-no-account')).not.toBeNull());
		expect(tid('reconciliation-load-error')).toBeNull();
		expect(tid('reconciliation-page-loading')).toBeNull();
	});
});
