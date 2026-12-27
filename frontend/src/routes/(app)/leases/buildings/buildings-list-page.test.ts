/**
 * Story 80-4c (refs #223) — la liste des immeubles : la case et la page dans l'adresse, deux phrases
 * de liste vide, l'erreur de chargement, les rôles, la fenêtre « Nouvel immeuble ».
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { BuildingResponse } from '$lib/features/buildings/buildings.types';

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
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
const notify = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: (...a: unknown[]) => notify.success(...a),
	notifyError: (...a: unknown[]) => notify.error(...a)
}));
const auth = vi.hoisted(() => ({ currentUser: { role: 'Comptable', username: 'c' }, isAuthenticated: true }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
const api = vi.hoisted(() => ({ listBuildings: vi.fn(), createBuilding: vi.fn(), updateBuilding: vi.fn() }));
vi.mock('$lib/features/buildings/buildings.api', () => ({
	listBuildings: (...a: unknown[]) => api.listBuildings(...a),
	createBuilding: (...a: unknown[]) => api.createBuilding(...a),
	updateBuilding: (...a: unknown[]) => api.updateBuilding(...a)
}));

import { goto } from '$app/navigation';
import { pageState } from './page-state.test-helper.svelte';
import Page from './+page.svelte';

function immeuble(id: number, over: Partial<BuildingResponse> = {}): BuildingResponse {
	return {
		id,
		name: `Immeuble ${id}`,
		address: null,
		active: true,
		unitCount: 0,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over
	};
}
const plusieurs = (n: number) => Array.from({ length: n }, (_, i) => immeuble(i + 1));
const refus = (code: string, over: Record<string, unknown> = {}) => ({
	code,
	message: `refus ${code}`,
	status: 409,
	...over
});

beforeEach(() => {
	pageState.url = new URL('http://localhost/leases/buildings');
	auth.currentUser.role = 'Comptable';
	vi.mocked(goto).mockClear();
	notify.success.mockReset();
	for (const m of Object.values(api)) m.mockReset();
	api.listBuildings.mockResolvedValue([immeuble(1, { address: 'Rue 1', unitCount: 3 }), immeuble(2, { active: false })]);
});
afterEach(() => cleanup());

describe('liste des immeubles (80-4c)', () => {
	it('titre du menu, colonnes, lien vers la fiche ; les archivés sont masqués (AC-2)', async () => {
		const r = render(Page);
		await r.findByTestId('buildings-table');
		expect(r.container.querySelector('h1')?.textContent?.trim()).toBe('Immeubles');
		expect(document.title).toBe('Immeubles — Kesh');
		const lien = r.getByTestId('building-link-1');
		expect(lien.getAttribute('href')).toBe('/leases/buildings/1');
		const ligne = r.getByTestId('building-row-1');
		expect(ligne.textContent).toContain('Rue 1');
		expect(r.getByTestId('building-units-1').textContent?.trim()).toBe('3');
		expect(r.queryByTestId('building-row-2')).toBeNull();
		// La liste entière est lue une fois, archivés compris ; aucun lien de retour (EP4).
		expect(api.listBuildings).toHaveBeenCalledTimes(1);
		expect(r.queryByTestId('building-back')).toBeNull();
	});

	it('la case écrit l’adresse, revient à la première page et ne relit rien (AC-2)', async () => {
		pageState.url = new URL('http://localhost/leases/buildings?offset=50');
		const r = render(Page);
		await r.findByTestId('buildings-table');
		await fireEvent.click(r.getByTestId('buildings-include-archived'));
		await waitFor(() => expect(goto).toHaveBeenCalled());
		expect(vi.mocked(goto).mock.calls[0][0]).toBe('/leases/buildings?includeArchived=true');
		expect(vi.mocked(goto).mock.calls[0][1]).toMatchObject({ replaceState: true, keepFocus: true, noScroll: true });
		const archive = await r.findByTestId('building-row-2');
		expect(archive.textContent).toContain('Archivé');
		expect(archive.classList.contains('text-text-muted')).toBe(true);
		expect(api.listBuildings).toHaveBeenCalledTimes(1);
	});

	it('la page est lue dans l’adresse et écrite par *Suivant* (AC-2)', async () => {
		api.listBuildings.mockResolvedValue(plusieurs(51));
		const r = render(Page);
		await r.findByTestId('building-row-1');
		expect(r.queryByTestId('building-row-51')).toBeNull();
		await fireEvent.click(r.getByTestId('buildings-pagination-next'));
		expect(vi.mocked(goto).mock.calls[0][0]).toBe('/leases/buildings?offset=50');
		await r.findByTestId('building-row-51');
		expect(r.queryByTestId('building-row-1')).toBeNull();
	});

	it('un offset trop grand montre la dernière page (AC-2)', async () => {
		pageState.url = new URL('http://localhost/leases/buildings?offset=5000');
		api.listBuildings.mockResolvedValue(plusieurs(51));
		const r = render(Page);
		await r.findByTestId('building-row-51');
	});

	it('aucun immeuble : la phrase et l’invite (AC-2)', async () => {
		api.listBuildings.mockResolvedValue([]);
		const r = render(Page);
		expect((await r.findByTestId('buildings-empty')).textContent).toContain('Aucun immeuble.');
		expect(r.getByTestId('buildings-empty-hint')).toBeTruthy();
	});

	it('tous archivés : une autre phrase, qui dit de cocher la case (AC-2)', async () => {
		api.listBuildings.mockResolvedValue([immeuble(2, { active: false })]);
		const r = render(Page);
		expect((await r.findByTestId('buildings-empty-archived')).textContent).toContain('archivés');
		expect(r.queryByTestId('buildings-empty')).toBeNull();
	});

	it('lecture en échec : un avis et *Réessayer*, jamais une liste vide (AC-2)', async () => {
		api.listBuildings.mockRejectedValueOnce(new Error('panne'));
		const r = render(Page);
		expect((await r.findByTestId('buildings-load-error')).getAttribute('role')).toBe('alert');
		expect(r.queryByTestId('buildings-empty')).toBeNull();
		await fireEvent.click(r.getByTestId('buildings-retry'));
		await r.findByTestId('buildings-table');
		expect(api.listBuildings).toHaveBeenCalledTimes(2);
	});

	it('Consultation : aucun bouton d’écriture, aucune invite (AC-9)', async () => {
		auth.currentUser.role = 'Consultation';
		api.listBuildings.mockResolvedValue([]);
		const r = render(Page);
		await r.findByTestId('buildings-empty');
		expect(r.queryByTestId('building-new')).toBeNull();
		expect(r.queryByTestId('buildings-empty-hint')).toBeNull();
	});

	describe('« Nouvel immeuble » (AC-3, AC-8)', () => {
		it('pendant l’envoi, Échap et la croix ne ferment pas ; le refus se lit ; *Annuler* ferme (revue P1, M1)', async () => {
			let refuser: (e: unknown) => void = () => {};
			api.createBuilding.mockReturnValue(new Promise((_, rej) => (refuser = rej)));
			const r = render(Page);
			await fireEvent.click(r.getByTestId('building-new'));
			const fenetre = await r.findByTestId('building-form-dialog');
			await fireEvent.input(document.getElementById('building-f-name') as HTMLInputElement, { target: { value: 'Tilleuls' } });
			await fireEvent.click(r.getByTestId('building-save'));
			expect(fenetre.querySelector('[data-slot="dialog-close"]')).toBeNull();
			await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
			await new Promise((res) => setTimeout(res, 50));
			expect(r.queryByTestId('building-form-dialog')?.getAttribute('data-state')).toBe('open');
			refuser(refus('BUILDING_NAME_TAKEN'));
			await waitFor(() => expect(document.getElementById('building-f-name-error')?.textContent).toContain('BUILDING_NAME_TAKEN'));
			await fireEvent.click(r.getByTestId('building-form-cancel'));
			await waitFor(() => expect(r.queryByTestId('building-form-dialog')).toBeNull());
		});

		async function ouvrir() {
			const r = render(Page);
			await r.findByTestId('buildings-table');
			await fireEvent.click(r.getByTestId('building-new'));
			await r.findByTestId('building-form-dialog');
			return r;
		}
		const champ = (id: string) => document.getElementById(id) as HTMLInputElement;

		it('la réussite ouvre la fiche', async () => {
			api.createBuilding.mockResolvedValue(immeuble(9, { name: 'Tilleuls' }));
			const r = await ouvrir();
			await fireEvent.input(champ('building-f-name'), { target: { value: ' Tilleuls ' } });
			await fireEvent.click(r.getByTestId('building-save'));
			await waitFor(() => expect(goto).toHaveBeenCalledWith('/leases/buildings/9'));
			expect(api.createBuilding).toHaveBeenCalledWith({ name: 'Tilleuls', address: null });
			expect(notify.success).toHaveBeenCalledWith('Immeuble « Tilleuls » enregistré.');
		});

		it('nom vide : refusé sous le champ, sans appel, focus au champ', async () => {
			const r = await ouvrir();
			await fireEvent.click(r.getByTestId('building-save'));
			const nom = champ('building-f-name');
			await waitFor(() => expect(nom.getAttribute('aria-invalid')).toBe('true'));
			expect(document.getElementById('building-f-name-error')?.textContent).toContain('Ce champ est obligatoire.');
			await waitFor(() => expect(document.activeElement).toBe(nom));
			expect(api.createBuilding).not.toHaveBeenCalled();
		});

		it('nom déjà pris : le message du serveur sous le champ, la saisie reste', async () => {
			api.createBuilding.mockRejectedValue(refus('BUILDING_NAME_TAKEN'));
			const r = await ouvrir();
			await fireEvent.input(champ('building-f-name'), { target: { value: 'Tilleuls' } });
			await fireEvent.click(r.getByTestId('building-save'));
			await waitFor(() =>
				expect(document.getElementById('building-f-name-error')?.textContent).toContain('refus BUILDING_NAME_TAKEN')
			);
			expect(champ('building-f-name').value).toBe('Tilleuls');
			expect(goto).not.toHaveBeenCalled();
		});

		it('réponse perdue : rien n’est dit en échec, la liste est relue derrière', async () => {
			api.createBuilding.mockRejectedValue(refus('NETWORK_ERROR', { status: 0 }));
			const r = await ouvrir();
			await fireEvent.input(champ('building-f-name'), { target: { value: 'Tilleuls' } });
			await fireEvent.click(r.getByTestId('building-save'));
			expect((await r.findByTestId('building-form-alert')).textContent).toContain('a peut-être été fait');
			await waitFor(() => expect(api.listBuildings).toHaveBeenCalledTimes(2));
			expect(champ('building-f-name').value).toBe('Tilleuls');
		});
	});
});
