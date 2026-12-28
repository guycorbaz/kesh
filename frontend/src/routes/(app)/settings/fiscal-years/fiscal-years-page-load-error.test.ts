/**
 * Story 105-3 (#2124) : la liste des exercices comptables qui ne se charge pas affiche un avis d'erreur
 * avec *Réessayer*, jamais « Aucun exercice comptable. » ni l'ancien tableau (motif de la 101-3 et de la 105-2).
 *
 * Le mock d'`i18nMsg` rend le **repli français** (et non `⟦clé⟧`) : l'AC2 ne se vérifie pas autrement.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH',
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifySuccess: vi.fn(), notifyError: vi.fn() }));

const listMock = vi.fn<() => Promise<FiscalYearResponse[]>>();
const createMock = vi.fn();
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: () => listMock(),
	reopenFiscalYear: vi.fn(),
	closeFiscalYear: vi.fn(),
	createFiscalYear: (req: unknown) => createMock(req),
	updateFiscalYear: vi.fn(),
	getClosingChecks: vi.fn(),
	previewRevaluation: vi.fn(),
	postRevaluation: vi.fn(),
}));

// Story 41-5 (#235) — les pièces à rattacher, comptées à l'ouverture du dialogue de clôture.
vi.mock('$lib/features/journal-entries/entry-pieces.api', () => ({
	listUnattachedPieces: () => Promise.resolve([]),
}));

import Page from './+page.svelte';
import { notifyError, notifySuccess } from '$lib/shared/utils/notify';

const fy = (id: number, name: string): FiscalYearResponse => ({
	id,
	companyId: 1,
	name,
	startDate: '2026-01-01',
	endDate: '2026-12-31',
	status: 'Open',
	multiCurrency: false,
	openingRateKind: 'day',
	closingRateKind: 'day',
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
const VIDE = 'Aucun exercice comptable.';
const settle = () => new Promise((r) => setTimeout(r, 30));

/** Crée un exercice (le serveur accepte), ce qui relit la liste. */
async function creer() {
	await fireEvent.click(await screen.findByTestId('fiscal-year-create-button'));
	const nom = (await screen.findByLabelText('Nom')) as HTMLInputElement;
	await fireEvent.input(nom, { target: { value: 'Exercice 2027' } });
	await fireEvent.input(screen.getByLabelText('Début'), { target: { value: '2027-01-01' } });
	await fireEvent.input(screen.getByLabelText('Fin'), { target: { value: '2027-12-31' } });
	await fireEvent.submit(nom.closest('form') as HTMLFormElement);
}

beforeEach(() => {
	listMock.mockReset();
	createMock.mockReset();
	createMock.mockResolvedValue(fy(9, 'Exercice 2027'));
	vi.mocked(notifyError).mockReset();
	vi.mocked(notifySuccess).mockReset();
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});
afterEach(async () => {
	await authState.logout();
});

describe('exercices comptables — erreur de chargement (105-3, #2124)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer, ni vide, ni tableau, ni toast', async () => {
		listMock.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('fiscal-year-load-error')).not.toBeNull());
		expect(tid('fiscal-year-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('fiscal-year-load-error')!.textContent).toContain('Service indisponible');
		expect(tid('fiscal-year-retry')).not.toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(tid('fiscal-year-table')).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		listMock.mockRejectedValue(new Error('boom'));
		const { unmount } = render(Page);
		await waitFor(() => expect(tid('fiscal-year-load-error')).not.toBeNull());
		expect(tid('fiscal-year-load-error')!.textContent).toContain(
			"Les exercices comptables n'ont pas pu être chargés.",
		);
		expect(tid('fiscal-year-load-error')!.textContent).not.toContain('boom');
		unmount();
		listMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('fiscal-year-load-error')).not.toBeNull());
		expect(tid('fiscal-year-load-error')!.textContent).toContain(
			"Les exercices comptables n'ont pas pu être chargés.",
		);
		expect(texte(VIDE)).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois, le tableau revient, l’avis disparaît ; un échec le ramène', async () => {
		listMock.mockRejectedValueOnce(apiError('Panne'));
		render(Page);
		await waitFor(() => expect(tid('fiscal-year-load-error')).not.toBeNull());
		const n = listMock.mock.calls.length;
		listMock.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(tid('fiscal-year-retry')!);
		await waitFor(() => expect(tid('fiscal-year-load-error')!.textContent).toContain('Encore'));
		expect(listMock.mock.calls.length).toBe(n + 1);

		listMock.mockResolvedValueOnce([fy(1, 'Exercice 2026')]);
		await fireEvent.click(tid('fiscal-year-retry')!);
		await waitFor(() => expect(texte('Exercice 2026')).toBe(true));
		expect(listMock.mock.calls.length).toBe(n + 2);
		expect(tid('fiscal-year-load-error')).toBeNull();
	});

	it('AC4 : liste affichée, création, relecture en échec, Réessayer en attente : « Chargement… » seul', async () => {
		listMock.mockResolvedValueOnce([fy(1, 'Exercice 2026')]);
		render(Page);
		await waitFor(() => expect(texte('Exercice 2026')).toBe(true));
		listMock.mockRejectedValueOnce(apiError('Panne'));
		await creer();
		await waitFor(() => expect(tid('fiscal-year-load-error')).not.toBeNull());
		expect(notifySuccess).toHaveBeenCalled();
		expect(notifyError).not.toHaveBeenCalled();
		// L'ancien tableau et son ancien statut ne restent pas à l'écran.
		expect(texte('Exercice 2026')).toBe(false);
		expect(tid('fiscal-year-table')).toBeNull();

		const d = deferred<FiscalYearResponse[]>();
		const n = listMock.mock.calls.length;
		listMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('fiscal-year-retry')!);
		await waitFor(() => expect(texte('Chargement…')).toBe(true));
		expect(tid('fiscal-year-load-error')).toBeNull();
		expect(tid('fiscal-year-table')).toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(listMock.mock.calls.length).toBe(n + 1);
		d.resolve([fy(1, 'Exercice 2026'), fy(9, 'Exercice 2027')]);
		await waitFor(() => expect(texte('Exercice 2027')).toBe(true));
	});

	it('AC4 (i) : la plus ancienne rejette après la plus récente réussie : ni avis, liste intacte', async () => {
		const a = deferred<FiscalYearResponse[]>();
		listMock.mockReturnValueOnce(a.promise); // montage
		listMock.mockResolvedValueOnce([fy(9, 'Exercice récent')]); // après la création
		render(Page);
		await creer();
		await waitFor(() => expect(texte('Exercice récent')).toBe(true));
		a.reject(apiError('Périmée'));
		await settle();
		expect(tid('fiscal-year-load-error')).toBeNull();
		expect(texte('Exercice récent')).toBe(true);
	});

	it('AC4 (ii) : la plus ancienne réussit après la plus récente en échec : l’avis reste, la liste masquée', async () => {
		const a = deferred<FiscalYearResponse[]>();
		listMock.mockReturnValueOnce(a.promise);
		listMock.mockRejectedValueOnce(apiError('Récente en échec'));
		render(Page);
		await creer();
		await waitFor(() => expect(tid('fiscal-year-load-error')).not.toBeNull());
		a.resolve([fy(1, 'Exercice périmé')]);
		await settle();
		expect(tid('fiscal-year-load-error')!.textContent).toContain('Récente en échec');
		expect(texte('Exercice périmé')).toBe(false);
		expect(tid('fiscal-year-table')).toBeNull();
	});

	it('AC4 (iii) : la plus ancienne résolue, la plus récente en attente : toujours « Chargement… »', async () => {
		const a = deferred<FiscalYearResponse[]>();
		const b = deferred<FiscalYearResponse[]>();
		listMock.mockReturnValueOnce(a.promise);
		listMock.mockReturnValueOnce(b.promise);
		render(Page);
		await creer();
		await waitFor(() => expect(listMock.mock.calls.length).toBe(2));
		a.resolve([fy(1, 'Exercice périmé')]);
		await settle();
		expect(texte('Chargement…')).toBe(true);
		expect(tid('fiscal-year-table')).toBeNull();
		b.resolve([fy(9, 'Exercice récent')]);
		await waitFor(() => expect(texte('Exercice récent')).toBe(true));
	});

	it('AC5 : une liste réellement vide dit « Aucun exercice comptable. », sans avis', async () => {
		listMock.mockResolvedValue([]);
		render(Page);
		await waitFor(() => expect(texte(VIDE)).toBe(true));
		expect(tid('fiscal-year-load-error')).toBeNull();
	});
});
