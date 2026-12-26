/**
 * Story 80-1d (#2219) — la liste des baux à la charte : 50 lignes par page (TA4), case et page dans
 * l'adresse (TA10), erreur de chargement en `Notice` avec *Réessayer* (TA7), relecture sous
 * `aria-busy` (TA6), ligne archivée atténuée avec sa pastille (TA12).
 *
 * Patron des `*-page.test.ts` : mocks hoistés AVANT l'import du composant ; `page` réactif.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { LeaseListItem } from '$lib/features/leases/leases.types';

vi.mock('$app/state', async () => ({
	page: (await import('./page-state.test-helper.svelte')).pageState
}));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(async (cible: string) => {
		const m = await import('./page-state.test-helper.svelte');
		m.pageState.url = new URL(cible, m.pageState.url);
	}),
	beforeNavigate: () => {},
	afterNavigate: () => {}
}));
import { pageState } from './page-state.test-helper.svelte';
import { goto } from '$app/navigation';
import { notifyError } from '$lib/shared/utils/notify';
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
const listMock = vi.fn();
vi.mock('$lib/features/leases/leases.api', () => ({
	listLeases: (q: unknown) => listMock(q)
}));

import Page from './+page.svelte';

function item(id: number, over: Partial<LeaseListItem> = {}): LeaseListItem {
	return {
		id,
		contact: { id: 1, name: `Locataire ${id}` },
		objectLabel: `Objet ${id}`,
		startDate: '2026-01-01',
		endDate: null,
		state: 'current',
		currentRent: '1000.00',
		rentAccountId: 9,
		vatCodeId: null,
		vatCodeIssue: null,
		createdAt: '2026-01-01T00:00:00',
		active: true,
		version: 1,
		...over
	};
}
const page = (items: LeaseListItem[], total: number, offset = 0) => ({ items, total, limit: 50, offset });

beforeEach(() => {
	pageState.url = new URL('http://localhost/leases');
	vi.mocked(goto).mockClear();
	vi.mocked(notifyError).mockClear();
	listMock.mockReset();
	listMock.mockImplementation(async (q: { offset?: number }) =>
		page(Array.from({ length: 50 }, (_, i) => item((q.offset ?? 0) + i + 1)), 51, q.offset ?? 0)
	);
});
afterEach(() => cleanup());

describe('liste des baux à la charte (80-1d)', () => {
	it('un seul titre « Baux », celui du menu (80-6, AC-3)', async () => {
		const r = render(Page);
		await r.findByTestId('leases-table');
		const titres = [...r.container.querySelectorAll('h1, h2, h3')].map((h) => h.textContent?.trim());
		expect(titres).toEqual(['Baux']);
		expect(document.title).toBe('Baux — Kesh');
		// Aucune région ne vise un titre retiré.
		for (const s of r.container.querySelectorAll('[aria-labelledby]')) {
			expect(document.getElementById(s.getAttribute('aria-labelledby') ?? '')).not.toBeNull();
		}
	});

	it('demande 50 fiches par page (AC 10)', async () => {
		render(Page);
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(1));
		expect(listMock.mock.calls[0][0]).toMatchObject({ limit: 50, offset: 0, includeArchived: false });
	});

	it('lit la case et la page dans l’adresse (AC 12)', async () => {
		pageState.url = new URL('http://localhost/leases?includeArchived=true&offset=50');
		const r = render(Page);
		await waitFor(() => expect(listMock).toHaveBeenCalled());
		expect(listMock.mock.calls[0][0]).toMatchObject({ limit: 50, offset: 50, includeArchived: true });
		expect((r.getByTestId('leases-include-archived') as HTMLInputElement).checked).toBe(true);
	});

	it('changer de page écrit l’adresse, sans entrée d’historique (AC 12)', async () => {
		const r = render(Page);
		await r.findByTestId('leases-table');
		await fireEvent.click(r.getByTestId('leases-pagination-next'));
		await waitFor(() => expect(goto).toHaveBeenCalled());
		const [cible, options] = vi.mocked(goto).mock.calls[0];
		expect(cible).toBe('/leases?offset=50');
		expect(options).toMatchObject({ replaceState: true, keepFocus: true, noScroll: true });
		await waitFor(() => expect(listMock.mock.calls.at(-1)?.[0]).toMatchObject({ offset: 50 }));
	});

	it('page vidée (signet ?offset=100, 51 fiches) : retour à la dernière page, écrite dans l’adresse (AC 12)', async () => {
		pageState.url = new URL('http://localhost/leases?offset=100');
		listMock.mockImplementation(async (q: { offset?: number }) =>
			(q.offset ?? 0) >= 51
				? page([], 51, q.offset)
				: page([item(51)], 51, q.offset ?? 0)
		);
		const r = render(Page);
		await waitFor(() => expect(goto).toHaveBeenCalled());
		const [cible, options] = vi.mocked(goto).mock.calls[0];
		expect(cible).toBe('/leases?offset=50');
		expect(options).toMatchObject({ replaceState: true });
		await waitFor(() => expect(listMock.mock.calls.at(-1)?.[0]).toMatchObject({ offset: 50 }));
		await r.findByTestId('lease-row-51');
		expect(r.queryByTestId('leases-empty')).toBeNull();
	});

	it('archivés affichés : *Suivant* garde la case dans l’adresse ; *Réessayer* relit la même vue (AC 11, 12)', async () => {
		pageState.url = new URL('http://localhost/leases?includeArchived=true');
		const r = render(Page);
		await r.findByTestId('leases-table');
		await fireEvent.click(r.getByTestId('leases-pagination-next'));
		await waitFor(() => expect(goto).toHaveBeenCalled());
		expect(vi.mocked(goto).mock.calls[0][0]).toBe('/leases?includeArchived=true&offset=50');
		await waitFor(() =>
			expect(listMock.mock.calls.at(-1)?.[0]).toMatchObject({ includeArchived: true, offset: 50 })
		);
		// Une lecture en échec sur cette vue : *Réessayer* relit la même page, archivés compris.
		listMock.mockRejectedValueOnce(new Error('panne'));
		await fireEvent.click(r.getByTestId('leases-pagination-prev'));
		await r.findByTestId('leases-load-error');
		const appels = listMock.mock.calls.length;
		await fireEvent.click(r.getByTestId('leases-list-retry'));
		await r.findByTestId('leases-table');
		expect(listMock.mock.calls.length).toBe(appels + 1);
		expect(listMock.mock.calls.at(-1)?.[0]).toMatchObject({ includeArchived: true, offset: 0 });
	});

	it('cocher les archives écrit l’adresse et revient à la première page (AC 12)', async () => {
		pageState.url = new URL('http://localhost/leases?offset=50');
		const r = render(Page);
		await r.findByTestId('leases-table');
		await fireEvent.click(r.getByTestId('leases-include-archived'));
		await waitFor(() => expect(goto).toHaveBeenCalled());
		expect(vi.mocked(goto).mock.calls[0][0]).toBe('/leases?includeArchived=true');
	});

	it('une lecture en échec : Notice et *Réessayer*, qui relit (AC 11)', async () => {
		listMock.mockRejectedValueOnce(new Error('panne'));
		const r = render(Page);
		const avis = await r.findByTestId('leases-load-error');
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Les baux n’ont pas pu être chargés.');
		expect(r.queryByTestId('leases-empty')).toBeNull();
		// Un seul message : l'avis, sans toast qui le doublerait (revue p1, L1).
		expect(notifyError).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('leases-list-retry'));
		await r.findByTestId('leases-table');
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it('pendant une relecture, le tableau reste, sous aria-busy (AC 13)', async () => {
		const r = render(Page);
		await r.findByTestId('leases-table');
		let relacher: (v: unknown) => void = () => {};
		listMock.mockImplementationOnce(() => new Promise((res) => (relacher = res)));
		await fireEvent.click(r.getByTestId('leases-pagination-next'));
		await waitFor(() => expect(r.getByTestId('leases-results').getAttribute('aria-busy')).toBe('true'));
		expect(r.getByTestId('leases-table')).toBeTruthy();
		expect(r.queryByTestId('leases-loading')).toBeNull();
		relacher(page([item(51)], 51, 50));
		await waitFor(() => expect(r.getByTestId('leases-results').hasAttribute('aria-busy')).toBe(false));
	});

	it('une ligne archivée est atténuée et garde sa pastille (AC 14)', async () => {
		listMock.mockImplementation(async () =>
			page([item(1), item(2, { state: 'archived', active: false })], 2)
		);
		const r = render(Page);
		await r.findByTestId('leases-table');
		expect(r.getByTestId('lease-row-2').classList.contains('text-text-muted')).toBe(true);
		expect(r.getByTestId('lease-row-1').classList.contains('text-text-muted')).toBe(false);
		expect(r.getByTestId('lease-state-2').getAttribute('data-state')).toBe('archived');
	});
});
