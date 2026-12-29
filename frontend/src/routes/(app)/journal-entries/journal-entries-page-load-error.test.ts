/**
 * Story 105-3 (#2119) : la liste des écritures qui ne se charge pas affiche un avis d'erreur avec *Réessayer*,
 * jamais « Aucune écriture saisie pour l'instant » (motif de la 101-3 et de la 105-2).
 *
 * Les deux modules d'`i18nMsg` sont mockés en **repli français** (la page importe celui d'`onboarding.svelte`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';

const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/journal-entries') }));
vi.mock('$app/state', () => ({
	page: {
		get url() {
			return adresse.url;
		},
	},
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn() }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH',
}));
const fetchEntriesMock = vi.fn();
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	fetchJournalEntries: (q: unknown) => fetchEntriesMock(q),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: vi.fn(async () => ({ defaultVatRecoverableAccountId: null })),
}));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: () => Promise.resolve({ company: { booksLockedThrough: null } }),
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: () => Promise.resolve([]) }));
// Fusion de l'Epic 105 dans release/2026-12-18 : la page lit aussi les codes TVA (81-5a) et les
// réglages de TVA (82-3c, bouton « Recoder la TVA ») ; mockés comme dans journal-entries-list-page.test.ts.
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(async () => []), proposeVatCode: vi.fn() }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatSettings: vi.fn(async () => ({ registrations: [], years: [], rules: [] })),
}));

// Story 41-5 (#235) — le bandeau « Pièces à rattacher », vide ici.
vi.mock('$lib/features/journal-entries/entry-pieces.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/journal-entries/entry-pieces.api')>()),
	listUnattachedPieces: () => Promise.resolve([]),
}));

import Page from './+page.svelte';

const entry = (id: number) => ({
	id,
	companyId: 1,
	fiscalYearId: 1,
	entryNumber: id,
	entryDate: '2026-01-29',
	journal: 'Achats',
	description: `Écriture ${id}`,
	version: 1,
	reversesEntryId: null,
	lines: [],
	createdAt: '2026-01-01T00:00:00',
	updatedAt: '2026-01-01T00:00:00',
});
const liste = (ids: number[], total = ids.length, offset = 0) => ({
	items: ids.map(entry),
	total,
	offset,
	limit: 50,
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
const VIDE = "Aucune écriture saisie pour l'instant";
const settle = () => new Promise((r) => setTimeout(r, 30));
const bouton = (re: RegExp) =>
	[...document.querySelectorAll('button')].find((b) => re.test(b.textContent ?? '')) as HTMLElement;
const date = (id: 'filter-date-from' | 'filter-date-to', v: string) =>
	fireEvent.change(document.querySelector(`#${id}`) as HTMLInputElement, { target: { value: v } });

beforeEach(() => {
	fetchEntriesMock.mockReset();
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});
afterEach(async () => {
	cleanup();
	await authState.logout();
});

describe('écritures — erreur de chargement (105-3, #2119)', () => {
	it('AC1 : le rejet des seules écritures montre l’avis avec SON message, ni vide, ni tableau, ni Suivant', async () => {
		fetchEntriesMock.mockRejectedValue(apiError('Écritures indisponibles'));
		render(Page);
		await waitFor(() => expect(tid('journal-entries-load-error')).not.toBeNull());
		expect(tid('journal-entries-load-error')!.getAttribute('role')).toBe('alert');
		expect(tid('journal-entries-load-error')!.textContent).toContain('Écritures indisponibles');
		expect(tid('journal-entries-retry')).not.toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(document.querySelector('table')).toBeNull();
		expect(bouton(/Suivant/)).toBeUndefined();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli', async () => {
		fetchEntriesMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('journal-entries-load-error')).not.toBeNull());
		expect(tid('journal-entries-load-error')!.textContent).toContain("Les écritures n'ont pas pu être chargées.");
		expect(tid('journal-entries-load-error')!.textContent).not.toContain('boom');
		cleanup();
		fetchEntriesMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('journal-entries-load-error')).not.toBeNull());
		expect(tid('journal-entries-load-error')!.textContent).toContain("Les écritures n'ont pas pu être chargées.");
		expect(texte(VIDE)).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois la même requête (page 2) et lève l’avis', async () => {
		fetchEntriesMock.mockResolvedValue(liste([1], 120));
		render(Page);
		await waitFor(() => expect(texte('Écriture 1')).toBe(true));
		fetchEntriesMock.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(bouton(/Suivant/));
		await waitFor(() => expect(tid('journal-entries-load-error')).not.toBeNull());
		const n = fetchEntriesMock.mock.calls.length;
		const requete = fetchEntriesMock.mock.calls[n - 1][0];
		expect(requete).toEqual(expect.objectContaining({ offset: 50, limit: 50 }));

		fetchEntriesMock.mockResolvedValueOnce(liste([51], 120, 50));
		await fireEvent.click(tid('journal-entries-retry')!);
		await waitFor(() => expect(texte('Écriture 51')).toBe(true));
		expect(fetchEntriesMock.mock.calls.length).toBe(n + 1);
		expect(fetchEntriesMock).toHaveBeenLastCalledWith(requete);
		expect(tid('journal-entries-load-error')).toBeNull();
	});

	it('AC4 : un changement de filtre après l’erreur relit UNE fois et lève l’avis ; Réessayer en attente : « Chargement… » seul', async () => {
		fetchEntriesMock.mockResolvedValueOnce(liste([1]));
		render(Page);
		await waitFor(() => expect(texte('Écriture 1')).toBe(true));
		fetchEntriesMock.mockRejectedValueOnce(apiError('Panne'));
		await date('filter-date-from', '2026-01-01');
		await waitFor(() => expect(tid('journal-entries-load-error')).not.toBeNull());

		const d = deferred<ReturnType<typeof liste>>();
		const n = fetchEntriesMock.mock.calls.length;
		fetchEntriesMock.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('journal-entries-retry')!);
		await waitFor(() => expect(texte('Chargement…')).toBe(true));
		expect(tid('journal-entries-load-error')).toBeNull();
		expect(texte(VIDE)).toBe(false);
		expect(document.querySelector('table')).toBeNull();
		expect(fetchEntriesMock.mock.calls.length).toBe(n + 1);
		d.reject(apiError('Encore'));
		await waitFor(() => expect(tid('journal-entries-load-error')!.textContent).toContain('Encore'));

		fetchEntriesMock.mockResolvedValueOnce(liste([2]));
		await date('filter-date-to', '2026-12-31');
		await waitFor(() => expect(texte('Écriture 2')).toBe(true));
		expect(fetchEntriesMock.mock.calls.length).toBe(n + 2);
		expect(tid('journal-entries-load-error')).toBeNull();
	});

	it('AC4 (i) : la plus ancienne rejette après la plus récente réussie : ni avis, liste intacte', async () => {
		fetchEntriesMock.mockResolvedValueOnce(liste([1]));
		render(Page);
		await waitFor(() => expect(texte('Écriture 1')).toBe(true));
		const a = deferred<ReturnType<typeof liste>>();
		fetchEntriesMock.mockReturnValueOnce(a.promise);
		fetchEntriesMock.mockResolvedValueOnce(liste([2]));
		await date('filter-date-from', '2026-01-01');
		await date('filter-date-to', '2026-12-31');
		await waitFor(() => expect(texte('Écriture 2')).toBe(true));
		a.reject(apiError('Périmée'));
		await settle();
		expect(tid('journal-entries-load-error')).toBeNull();
		expect(texte('Écriture 2')).toBe(true);
	});

	it('AC4 (ii) : la plus ancienne réussit après la plus récente en échec : l’avis reste, la liste masquée', async () => {
		fetchEntriesMock.mockResolvedValueOnce(liste([1]));
		render(Page);
		await waitFor(() => expect(texte('Écriture 1')).toBe(true));
		const a = deferred<ReturnType<typeof liste>>();
		fetchEntriesMock.mockReturnValueOnce(a.promise);
		fetchEntriesMock.mockRejectedValueOnce(apiError('Récente en échec'));
		await date('filter-date-from', '2026-01-01');
		await date('filter-date-to', '2026-12-31');
		await waitFor(() => expect(tid('journal-entries-load-error')).not.toBeNull());
		a.resolve(liste([7]));
		await settle();
		expect(tid('journal-entries-load-error')!.textContent).toContain('Récente en échec');
		expect(texte('Écriture 7')).toBe(false);
	});

	it('AC4 (iii) : la plus ancienne résolue, la plus récente en attente : toujours « Chargement… »', async () => {
		fetchEntriesMock.mockResolvedValueOnce(liste([1]));
		render(Page);
		await waitFor(() => expect(texte('Écriture 1')).toBe(true));
		const a = deferred<ReturnType<typeof liste>>();
		const b = deferred<ReturnType<typeof liste>>();
		fetchEntriesMock.mockReturnValueOnce(a.promise);
		fetchEntriesMock.mockReturnValueOnce(b.promise);
		await date('filter-date-from', '2026-01-01');
		await date('filter-date-to', '2026-12-31');
		a.resolve(liste([7]));
		await settle();
		expect(texte('Chargement…')).toBe(true);
		expect(texte('Écriture 7')).toBe(false);
		b.resolve(liste([8]));
		await waitFor(() => expect(texte('Écriture 8')).toBe(true));
	});

	it('AC5 : une liste réellement vide dit « Aucune écriture saisie pour l’instant », sans avis', async () => {
		fetchEntriesMock.mockResolvedValue(liste([]));
		render(Page);
		await waitFor(() => expect(texte(VIDE)).toBe(true));
		expect(tid('journal-entries-load-error')).toBeNull();
	});

	it('précaution, non probant (M10 survit : état initial non observable aux écritures) : juste après le rendu, la liste n’est pas déclarée vide', () => {
		fetchEntriesMock.mockReturnValue(new Promise(() => {}));
		render(Page);
		expect(texte(VIDE)).toBe(false);
	});
});
