/**
 * Story 80-1d (#2219) — la liste des baux à la charte : 50 lignes par page (TA4), case et page dans
 * l'adresse (TA10), erreur de chargement en `Notice` avec *Réessayer* (TA7), relecture sous
 * `aria-busy` (TA6), ligne archivée atténuée avec sa pastille (TA12).
 *
 * Patron des `*-page.test.ts` : mocks hoistés AVANT l'import du composant ; `page` réactif.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { UnitResponse } from '$lib/features/buildings/buildings.types';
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
const auth = vi.hoisted(() => ({ currentUser: { role: 'Comptable', username: 'c', userId: '1' } }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
const unitsMock = vi.fn();
vi.mock('$lib/features/buildings/buildings.api', () => ({
	listUnits: (...a: unknown[]) => unitsMock(...a)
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
		unit: { id: 6, label: `Objet ${id}` },
		building: { id: 2, name: 'Tilleuls', address: null },
		startDate: '2026-01-01',
		endDate: null,
		billingMonths: 1,
		billingAnchorMonth: 1,
		standingOrder: false,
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
const objet = (id: number, b: number, label: string) =>
	({ id, building: { id: b, name: b === 2 ? 'Tilleuls' : 'Érables', active: true }, label }) as UnitResponse;
const OBJETS = [objet(6, 2, 'Studio'), objet(7, 2, 'Garage'), objet(8, 3, 'Rez')];
const page = (items: LeaseListItem[], total: number, offset = 0) => ({ items, total, limit: 50, offset });

beforeEach(() => {
	pageState.url = new URL('http://localhost/leases');
	vi.mocked(goto).mockClear();
	vi.mocked(notifyError).mockClear();
	listMock.mockReset();
	auth.currentUser.role = 'Comptable';
	unitsMock.mockReset();
	unitsMock.mockResolvedValue(OBJETS);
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

describe('filtres par immeuble et par objet (80-4c-bis, AC-7)', () => {
	type R = { getByTestId: (id: string) => HTMLElement };
	const liste = (r: R, id: string) => r.getByTestId(id) as HTMLSelectElement;
	const immeubles = (r: R) => liste(r, 'leases-filter-building');
	const objets = (r: R) => liste(r, 'leases-filter-unit');
	const textes = (l: HTMLSelectElement) => [...l.options].map((o) => o.textContent?.trim());
	const adresse = () => vi.mocked(goto).mock.calls.at(-1)?.[0];
	const pret = async (r: R) => waitFor(() => expect(immeubles(r).disabled).toBe(false));

	it('lus dans l’adresse et envoyés à l’API, en une seule lecture des baux', async () => {
		pageState.url = new URL('http://localhost/leases?buildingId=2&unitId=7');
		const r = render(Page);
		await r.findByTestId('leases-table');
		await pret(r);
		expect(listMock).toHaveBeenCalledTimes(1);
		expect(listMock.mock.calls[0][0]).toMatchObject({ buildingId: 2, unitId: 7, offset: 0 });
		expect(unitsMock).toHaveBeenCalledTimes(1);
		await waitFor(() => expect([immeubles(r).value, objets(r).value]).toEqual(['2', '7']));
		// Les objets du seul immeuble choisi.
		expect(textes(objets(r))).toEqual(['Tous les objets', 'Studio', 'Garage']);
	});

	it('sans immeuble, *Objet* est éteint et dit pourquoi dans le champ', async () => {
		const r = render(Page);
		await pret(r);
		expect(objets(r).disabled).toBe(true);
		expect(textes(objets(r))).toEqual(['Choisissez d’abord un immeuble']);
		expect(textes(immeubles(r))).toEqual(['Tous les immeubles', 'Tilleuls', 'Érables']);
		expect(r.queryByTestId('leases-filter-clear')).toBeNull();
	});

	it('`unitId` seul : l’immeuble en est tiré', async () => {
		pageState.url = new URL('http://localhost/leases?unitId=8');
		const r = render(Page);
		await pret(r);
		expect(listMock.mock.calls[0][0]).toMatchObject({ buildingId: null, unitId: 8 });
		await waitFor(() => expect([immeubles(r).value, objets(r).value]).toEqual(['3', '8']));
		expect(objets(r).disabled).toBe(false);
	});

	it('changer un filtre ramène à la première page, garde la case ; changer d’immeuble vide l’objet', async () => {
		pageState.url = new URL('http://localhost/leases?includeArchived=true&offset=50&unitId=7');
		const r = render(Page);
		await pret(r);
		await fireEvent.change(immeubles(r), { target: { value: '3' } });
		expect(adresse()).toBe('/leases?buildingId=3&includeArchived=true');
		await waitFor(() => expect(textes(objets(r))).toEqual(['Tous les objets', 'Rez']));
		await fireEvent.change(objets(r), { target: { value: '8' } });
		expect(adresse()).toBe('/leases?buildingId=3&unitId=8&includeArchived=true');
		await fireEvent.change(immeubles(r), { target: { value: '' } });
		expect(adresse()).toBe('/leases?includeArchived=true');
	});

	it('la page suivante et la case gardent les filtres ; « Effacer les filtres » ramène à la vue de départ', async () => {
		pageState.url = new URL('http://localhost/leases?buildingId=2');
		const r = render(Page);
		await r.findByTestId('leases-table');
		await fireEvent.click(r.getByTestId('leases-pagination-next'));
		expect(adresse()).toBe('/leases?buildingId=2&offset=50');
		await fireEvent.click(r.getByTestId('leases-include-archived'));
		expect(adresse()).toBe('/leases?buildingId=2&includeArchived=true');
		// Le bouton disparaît sous le focus : il va au filtre *Immeuble* (revue P1, L2).
		r.getByTestId('leases-filter-clear').focus();
		await fireEvent.click(r.getByTestId('leases-filter-clear'));
		expect(adresse()).toBe('/leases');
		expect(document.activeElement?.id).toBe('leases-filter-building');
	});

	it('identifiant inconnu : envoyé tel quel ; liste vide, phrase des filtres', async () => {
		pageState.url = new URL('http://localhost/leases?unitId=999');
		listMock.mockResolvedValue(page([], 0));
		const r = render(Page);
		expect((await r.findByTestId('leases-empty-filtered')).textContent).toContain('Aucun bail pour ces filtres.');
		expect(listMock.mock.calls[0][0]).toMatchObject({ unitId: 999 });
		expect(r.queryByTestId('leases-empty')).toBeNull();
		expect(r.getByTestId('leases-filter-clear')).toBeTruthy();
	});

	it('objets en échec : les baux restent filtrés, l’avis remplace les deux listes, « Effacer les filtres » vide l’adresse', async () => {
		pageState.url = new URL('http://localhost/leases?unitId=7');
		unitsMock.mockRejectedValueOnce(new Error('panne'));
		const r = render(Page);
		await r.findByTestId('leases-units-error');
		await r.findByTestId('leases-table');
		expect(listMock.mock.calls[0][0]).toMatchObject({ unitId: 7 });
		expect(r.queryByTestId('leases-filter-building')).toBeNull();
		await fireEvent.click(r.getByTestId('leases-units-retry'));
		await pret(r);
		await waitFor(() => expect(objets(r).value).toBe('7'));
		cleanup();
		unitsMock.mockRejectedValueOnce(new Error('panne'));
		pageState.url = new URL('http://localhost/leases?unitId=7');
		const s = render(Page);
		await s.findByTestId('leases-units-error');
		await fireEvent.click(s.getByTestId('leases-filter-clear'));
		expect(adresse()).toBe('/leases');
		// Les deux listes ne sont pas là : le focus va à la case des archivés.
		expect(document.activeElement?.id).toBe('leases-include-archived');
	});

	it('colonnes *Immeuble* et *Loyer mensuel en vigueur* ; pastille « Ordre permanent » sur sa seule ligne', async () => {
		listMock.mockResolvedValue(page([item(1, { standingOrder: true }), item(2)], 2));
		const r = render(Page);
		const t = await r.findByTestId('leases-table');
		expect([...t.querySelectorAll('th')].map((h) => h.textContent?.trim())).toEqual([
			'Locataire', 'Immeuble', 'Objet', 'Entrée', 'Fin', 'État', 'Loyer mensuel en vigueur'
		]);
		expect(r.getByTestId('lease-row-1').textContent).toContain('Tilleuls');
		expect(r.getByTestId('lease-standing-1').textContent).toContain('Ordre permanent');
		expect(r.queryByTestId('lease-standing-2')).toBeNull();
	});

	it('liste vide : la marche à suivre et son lien ; Consultation ne voit que la phrase', async () => {
		listMock.mockResolvedValue(page([], 0));
		const r = render(Page);
		await r.findByTestId('leases-empty');
		expect(r.getByTestId('leases-empty-buildings').getAttribute('href')).toBe('/leases/buildings');
		cleanup();
		auth.currentUser.role = 'Consultation';
		const s = render(Page);
		expect((await s.findByTestId('leases-empty')).textContent?.trim()).toBe('Aucun bail.');
		expect(s.queryByTestId('leases-empty-buildings')).toBeNull();
	});
});

describe('le bouton de la liste vide (80-3, #2239)', () => {
	it('même libellé et même adresse que l’en-tête ; l’aide ne nomme plus le bouton', async () => {
		listMock.mockResolvedValue(page([], 0));
		const r = render(Page);
		const vide = await r.findByTestId('leases-empty');
		const bouton = r.getByTestId('leases-empty-new');
		const entete = r.getByTestId('leases-new-button');
		expect(vide.contains(bouton)).toBe(true);
		expect(vide.contains(entete)).toBe(false);
		expect(bouton.getAttribute('href')).toBe('/leases/new');
		expect(bouton.getAttribute('href')).toBe(entete.getAttribute('href'));
		expect(bouton.textContent?.trim()).toBe('Nouveau bail');
		expect(bouton.textContent?.trim()).toBe(entete.textContent?.trim());
		expect(r.getByTestId('leases-empty-hint').textContent).not.toMatch(/bouton|Nouveau bail/);
	});

	it.each([
		['sous filtre', 'Comptable', '?buildingId=2', 'leases-empty-filtered'],
		['en Consultation', 'Consultation', '', 'leases-empty']
	])('%s : pas de bouton', async (_cas, role, recherche, bloc) => {
		auth.currentUser.role = role;
		pageState.url = new URL(`http://localhost/leases${recherche}`);
		listMock.mockResolvedValue(page([], 0));
		const r = render(Page);
		const vide = await r.findByTestId(bloc);
		expect(vide.querySelector('a[href="/leases/new"], button')).toBeNull();
	});
});
