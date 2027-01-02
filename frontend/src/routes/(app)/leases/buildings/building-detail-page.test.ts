/**
 * Story 80-4c (refs #223) — la fiche d'un immeuble et ses objets : gestes offerts selon l'état et le
 * rôle, panneau de l'objet, refus à leur place, relectures, départ de page retenu.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { BuildingDetail, UnitResponse } from '$lib/features/buildings/buildings.types';

// La bulle de `bits-ui` est montée pour de bon ; jsdom n'a pas de `ResizeObserver`.
vi.stubGlobal(
	'ResizeObserver',
	class {
		observe() {}
		unobserve() {}
		disconnect() {}
	}
);

vi.mock('$app/state', async () => ({
	page: (await import('./page-state.test-helper.svelte')).pageState
}));
const nav = vi.hoisted(() => ({
	goto: vi.fn(async () => {}),
	gardes: [] as ((n: unknown) => void)[]
}));
vi.mock('$app/navigation', () => ({
	goto: nav.goto,
	beforeNavigate: (f: (n: unknown) => void) => nav.gardes.push(f),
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
const api = vi.hoisted(() => ({
	getBuilding: vi.fn(),
	createBuilding: vi.fn(),
	updateBuilding: vi.fn(),
	archiveBuilding: vi.fn(),
	reactivateBuilding: vi.fn(),
	deleteBuilding: vi.fn(),
	createUnit: vi.fn(),
	updateUnit: vi.fn(),
	archiveUnit: vi.fn(),
	reactivateUnit: vi.fn(),
	deleteUnit: vi.fn()
}));
vi.mock('$lib/features/buildings/buildings.api', () =>
	Object.fromEntries(
		Object.keys(api).map((k) => [k, (...a: unknown[]) => (api as Record<string, (...a: unknown[]) => unknown>)[k](...a)])
	)
);

import { pageState } from './page-state.test-helper.svelte';
import { resetUnsavedChangesForTests, unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
import Page from './[id]/+page.svelte';

function objet(id: number, over: Partial<UnitResponse> = {}): UnitResponse {
	return {
		id,
		building: { id: 1, name: 'Tilleuls', active: true },
		label: `Objet ${id}`,
		usage: 'dwelling',
		description: null,
		floorArea: null,
		volume: null,
		active: true,
		version: 3,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over
	};
}
function immeuble(units: UnitResponse[], over: Partial<BuildingDetail> = {}): BuildingDetail {
	return {
		id: 1,
		name: 'Tilleuls',
		address: 'Rue des Tilleuls 4',
		active: true,
		unitCount: units.length,
		version: 7,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		units,
		...over
	};
}
const refus = (code: string, over: Record<string, unknown> = {}) => ({
	code,
	message: `refus ${code}`,
	status: 409,
	...over
});
const DEUX = () => [objet(1), objet(2, { active: false })];

const champ = (id: string) => document.getElementById(id) as HTMLInputElement;
const saisir = (id: string, value: string) => fireEvent.input(champ(id), { target: { value } });

async function monter(b: BuildingDetail = immeuble(DEUX())) {
	api.getBuilding.mockResolvedValue(b);
	const r = render(Page);
	await r.findByTestId('building-title');
	return r;
}
type Rendu = Awaited<ReturnType<typeof monter>>;

async function ouvrirPanneau(r: Rendu, bouton = 'unit-new') {
	const b = r.getByTestId(bouton);
	b.focus();
	await fireEvent.click(b);
	await r.findByTestId('unit-form-panel');
	return b;
}

beforeEach(() => {
	pageState.params = { id: '1' };
	pageState.url = new URL('http://localhost/leases/buildings/1');
	auth.currentUser.role = 'Comptable';
	nav.goto.mockClear();
	nav.gardes.length = 0;
	notify.success.mockReset();
	for (const m of Object.values(api)) m.mockReset();
	resetUnsavedChangesForTests();
});
afterEach(() => cleanup());

describe('lecture de la fiche (AC-4)', () => {
	it('nom, adresse, lien de retour ; surface à la suisse, à droite, tiret si vide', async () => {
		const r = await monter(immeuble([objet(1, { floorArea: '1234.50', usage: 'annex', description: 'Avec cave' })]));
		expect(r.container.querySelector('h1')?.textContent?.trim()).toBe('Tilleuls');
		expect(r.container.textContent).toContain('Rue des Tilleuls 4');
		expect(r.getByTestId('building-back').getAttribute('href')).toBe('/leases/buildings');
		expect(r.getByTestId('unit-area-1').textContent?.trim()).toBe('1’234.50');
		expect(r.getByTestId('unit-area-1').classList.contains('text-right')).toBe(true);
		expect(r.getByTestId('unit-volume-1').textContent?.trim()).toBe('—');
		expect(r.getByTestId('unit-row-1').textContent).toContain('Annexe (garage, cave, place de parc)');
		expect(r.getByTestId('unit-row-1').textContent).toContain('Avec cave');
	});

	it('pendant le chargement : le retour seul ; puis un seul titre (80-3, AC 5)', async () => {
		let repondre: (b: BuildingDetail) => void = () => {};
		api.getBuilding.mockImplementation(() => new Promise((res) => (repondre = res)));
		const r = render(Page);
		await r.findByTestId('building-loading');
		expect(r.getByTestId('building-back')).toBeTruthy();
		expect(r.container.querySelector('h1')).toBeNull();
		repondre(immeuble([]));
		await r.findByTestId('building-title');
		expect(r.container.querySelectorAll('h1').length).toBe(1);
		expect(r.getAllByTestId('building-back').length).toBe(1);
		expect(r.getByTestId('building-title').contains(r.getByTestId('building-edit'))).toBe(true);
	});

	it('identifiant illisible : « Immeuble introuvable », sans appel ; inconnu : de même', async () => {
		pageState.params = { id: 'abc' };
		const r = render(Page);
		expect((await r.findByTestId('building-notfound')).querySelector('a')?.getAttribute('href')).toBe('/leases/buildings');
		expect(r.container.querySelector('h1')?.textContent).toContain('Immeuble introuvable');
		expect(api.getBuilding).not.toHaveBeenCalled();
		cleanup();
		pageState.params = { id: '99' };
		api.getBuilding.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		await render(Page).findByTestId('building-notfound');
		expect(api.getBuilding).toHaveBeenCalledWith(99);
	});

	it('lecture en échec : un avis et *Réessayer*', async () => {
		api.getBuilding.mockRejectedValueOnce(new Error('panne'));
		const r = render(Page);
		await r.findByTestId('building-load-error');
		// Le retour reste offert, sans titre (80-3, AC 5).
		expect(r.getByTestId('building-back').getAttribute('href')).toBe('/leases/buildings');
		expect(r.container.querySelector('h1')).toBeNull();
		api.getBuilding.mockResolvedValue(immeuble([]));
		await fireEvent.click(r.getByTestId('building-retry'));
		await r.findByTestId('building-title');
		expect(r.queryByTestId('building-load-error')).toBeNull();
	});

	it('les objets archivés sont masqués, puis montrés par la case', async () => {
		const r = await monter();
		expect(r.getByTestId('unit-row-1')).toBeTruthy();
		expect(r.queryByTestId('unit-row-2')).toBeNull();
		await fireEvent.click(r.getByTestId('units-include-archived'));
		expect((await r.findByTestId('unit-row-2')).textContent).toContain('Archivé');
		expect(nav.goto).not.toHaveBeenCalled();
	});

	it('tous archivés : une phrase le dit ; aucun objet : une autre', async () => {
		const r = await monter(immeuble([objet(2, { active: false })]));
		expect(r.getByTestId('units-empty-archived')).toBeTruthy();
		expect(r.queryByTestId('units-empty')).toBeNull();
		cleanup();
		const s = await monter(immeuble([]));
		expect(s.getByTestId('units-empty').textContent).toContain('Aucun objet.');
		expect(s.getByTestId('units-empty-hint')).toBeTruthy();
	});
});

describe('rôles et états (AC-4, AC-6, AC-7, AC-9)', () => {
	it('Consultation : aucun bouton d’écriture, aucune invite', async () => {
		auth.currentUser.role = 'Consultation';
		const r = await monter();
		await fireEvent.click(r.getByTestId('units-include-archived'));
		for (const id of ['building-edit', 'building-archive', 'building-delete', 'building-delete-disabled-wrapper', 'unit-new', 'unit-edit-1', 'unit-archive-1', 'unit-reactivate-2', 'unit-delete-1', 'units-help-hint']) {
			expect(r.queryByTestId(id), id).toBeNull();
		}
		cleanup();
		const s = await monter(immeuble([], { active: false }));
		expect(s.getByTestId('building-archived-note')).toBeTruthy();
		expect(s.queryByTestId('building-archived-note-hint')).toBeNull();
		expect(s.queryByTestId('building-reactivate')).toBeNull();
		expect(s.queryByTestId('building-delete')).toBeNull();
		expect(s.queryByTestId('units-empty-hint')).toBeNull();
	});

	it('*Supprimer* l’immeuble est désactivé avec des objets, archivés compris ; sa raison s’ouvre au survol et au focus', async () => {
		const r = await monter(immeuble([objet(2, { active: false })]));
		const bouton = r.getByTestId('building-delete') as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);
		const enveloppe = r.getByTestId('building-delete-disabled-wrapper');
		expect(enveloppe.contains(bouton)).toBe(true);
		expect(enveloppe.getAttribute('tabindex')).toBe('0');
		const bulle = () => document.querySelector('[data-slot="tooltip-content"]')?.textContent ?? '';
		await fireEvent.pointerMove(enveloppe, { pointerType: 'mouse' });
		await fireEvent.pointerEnter(enveloppe, { pointerType: 'mouse' });
		await waitFor(() => expect(bulle()).toContain('archivés compris : il ne se supprime pas'), { timeout: 2000 });
		await fireEvent.pointerLeave(enveloppe, { pointerType: 'mouse' });
		cleanup();
		const s = await monter(immeuble([objet(1)]));
		await fireEvent.focus(s.getByTestId('building-delete-disabled-wrapper'));
		await waitFor(() => expect(bulle()).toContain('archivés compris : il ne se supprime pas'));
	});

	it('immeuble archivé sans objet : *Supprimer* est offert, *Modifier* ne l’est pas', async () => {
		const r = await monter(immeuble([], { active: false }));
		expect((r.getByTestId('building-delete') as HTMLButtonElement).disabled).toBe(false);
		expect(r.queryByTestId('building-edit')).toBeNull();
		expect(r.getByTestId('building-reactivate')).toBeTruthy();
		expect(r.queryByTestId('building-archive')).toBeNull();
	});

	it('objet archivé : *Réactiver* et *Supprimer*, pas *Modifier*', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('units-include-archived'));
		await r.findByTestId('unit-row-2');
		expect(r.queryByTestId('unit-edit-2')).toBeNull();
		expect(r.queryByTestId('unit-archive-2')).toBeNull();
		expect(r.getByTestId('unit-reactivate-2')).toBeTruthy();
		expect(r.getByTestId('unit-delete-2')).toBeTruthy();
		expect(r.getByTestId('unit-edit-1')).toBeTruthy();
	});

	it('immeuble archivé : ni ajout, ni modification, ni réactivation d’objet ; *Archiver* et *Supprimer* restent', async () => {
		const r = await monter(immeuble(DEUX(), { active: false }));
		await fireEvent.click(r.getByTestId('units-include-archived'));
		await r.findByTestId('unit-row-2');
		expect(r.getByTestId('building-archived-note').textContent).toContain('Cet immeuble est archivé.');
		expect(r.getByTestId('building-archived-note-hint').textContent).toContain('Réactivez-le');
		for (const id of ['unit-new', 'unit-edit-1', 'unit-reactivate-2']) expect(r.queryByTestId(id), id).toBeNull();
		for (const id of ['unit-archive-1', 'unit-delete-1', 'unit-delete-2']) expect(r.getByTestId(id), id).toBeTruthy();
	});
});

describe('gestes directs (AC-4, AC-6, AC-8)', () => {
	it('*Archiver* un immeuble : un seul appel, à la version lue, puis relecture', async () => {
		const r = await monter();
		api.archiveBuilding.mockResolvedValue({});
		api.getBuilding.mockResolvedValue(immeuble(DEUX(), { active: false, version: 8 }));
		await fireEvent.click(r.getByTestId('building-archive'));
		await r.findByTestId('building-reactivate');
		expect(api.archiveBuilding).toHaveBeenCalledTimes(1);
		expect(api.archiveBuilding).toHaveBeenCalledWith(1, 7);
		expect(r.queryByRole('dialog')).toBeNull();
	});

	it('*Archiver* un objet : à sa version, puis relecture', async () => {
		const r = await monter();
		api.archiveUnit.mockResolvedValue({});
		await fireEvent.click(r.getByTestId('unit-archive-1'));
		await waitFor(() => expect(api.getBuilding).toHaveBeenCalledTimes(2));
		expect(api.archiveUnit).toHaveBeenCalledWith(1, 3);
	});

	it.each([
		['BUILDING_ARCHIVED', 'building-archive', 'archiveBuilding'],
		['BUILDING_NOT_ARCHIVED', 'building-archive', 'archiveBuilding'],
		['BUILDING_UNIT_ARCHIVED', 'unit-archive-1', 'archiveUnit'],
		['BUILDING_UNIT_NOT_ARCHIVED', 'unit-archive-1', 'archiveUnit']
	] as const)('%s : la fiche est relue, le message du serveur est montré', async (code, bouton, appel) => {
		const r = await monter();
		api[appel].mockRejectedValue(refus(code));
		await fireEvent.click(r.getByTestId(bouton));
		expect((await r.findByTestId('building-notice')).textContent).toContain(`refus ${code}`);
		expect(api.getBuilding).toHaveBeenCalledTimes(2);
	});

	it('conflit de version à l’archivage : fiche relue d’office, sans *Recharger*', async () => {
		const r = await monter();
		api.archiveUnit.mockRejectedValue(refus('OPTIMISTIC_LOCK_CONFLICT'));
		await fireEvent.click(r.getByTestId('unit-archive-1'));
		const avis = await r.findByTestId('building-notice');
		expect(avis.textContent).toContain('a été modifié entre-temps. La fiche a été relue');
		expect(avis.querySelector('button')).toBeNull();
		expect(api.getBuilding).toHaveBeenCalledTimes(2);
	});

	it('l’immeuble a disparu : « Immeuble introuvable » ; l’objet a disparu : la fiche relue le dit', async () => {
		const r = await monter();
		api.archiveUnit.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		api.getBuilding.mockResolvedValue(immeuble([]));
		await fireEvent.click(r.getByTestId('unit-archive-1'));
		expect((await r.findByTestId('building-notice')).textContent).toContain('Cet objet n’existe plus');
		expect(r.queryByTestId('unit-row-1')).toBeNull();
		api.archiveBuilding.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		api.getBuilding.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		await fireEvent.click(r.getByTestId('building-archive'));
		await r.findByTestId('building-notfound');
	});

	it('réponse perdue : la fiche relue, et un avis qui n’annonce pas d’échec', async () => {
		const r = await monter();
		api.archiveUnit.mockRejectedValue(refus('TIMEOUT', { status: 0 }));
		await fireEvent.click(r.getByTestId('unit-archive-1'));
		expect((await r.findByTestId('building-notice')).textContent).toContain('a peut-être été fait');
		expect(api.getBuilding).toHaveBeenCalledTimes(2);
	});

	it('une relecture en échec garde la fiche, et le dit', async () => {
		const r = await monter();
		api.archiveUnit.mockResolvedValue({});
		api.getBuilding.mockRejectedValue(new Error('panne'));
		await fireEvent.click(r.getByTestId('unit-archive-1'));
		await r.findByTestId('building-load-error');
		expect(r.getByTestId('unit-row-1')).toBeTruthy();
	});
});

describe('suppressions (AC-4, AC-6, AC-8)', () => {
	async function confirmer(r: Rendu, ouvrir: string, qui: 'building' | 'unit') {
		await fireEvent.click(r.getByTestId(ouvrir));
		const fenetre = await r.findByTestId(`${qui}-delete-dialog`);
		await fireEvent.click(r.getByTestId(`${qui}-delete-confirm`));
		return fenetre;
	}

	it('un immeuble : question, bouton rouge plein, puis retour à la liste', async () => {
		const r = await monter(immeuble([]));
		api.deleteBuilding.mockResolvedValue(undefined);
		await fireEvent.click(r.getByTestId('building-delete'));
		const fenetre = await r.findByTestId('building-delete-dialog');
		expect(fenetre.textContent).toContain('Supprimer l’immeuble « Tilleuls » ?');
		expect(fenetre.textContent).toContain('La suppression est définitive.');
		expect(r.getByTestId('building-delete-confirm').classList.contains('bg-destructive')).toBe(true);
		expect(api.deleteBuilding).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('building-delete-confirm'));
		await waitFor(() => expect(nav.goto).toHaveBeenCalledWith('/leases/buildings'));
		expect(api.deleteBuilding).toHaveBeenCalledWith(1, 7);
		expect(notify.success).toHaveBeenCalledWith('Immeuble « Tilleuls » supprimé.');
	});

	it('BUILDING_IN_USE : dans la fenêtre, et la fiche relue derrière', async () => {
		const r = await monter(immeuble([]));
		api.deleteBuilding.mockRejectedValue(refus('BUILDING_IN_USE'));
		api.getBuilding.mockResolvedValue(immeuble([objet(5)]));
		await confirmer(r, 'building-delete', 'building');
		expect((await r.findByTestId('building-delete-error')).textContent).toContain('refus BUILDING_IN_USE');
		await r.findByTestId('unit-row-5');
		expect(r.getByTestId('building-delete-dialog')).toBeTruthy();
	});

	it('un objet : supprimé, la fiche se relit ; un refus reste dans la fenêtre', async () => {
		const r = await monter();
		api.deleteUnit.mockRejectedValueOnce(refus('BUILDING_UNIT_IN_USE', { details: { leaseId: 4 } }));
		await confirmer(r, 'unit-delete-1', 'unit');
		expect((await r.findByTestId('unit-delete-error')).textContent).toContain('refus BUILDING_UNIT_IN_USE');
		api.deleteUnit.mockResolvedValue(undefined);
		api.getBuilding.mockResolvedValue(immeuble([]));
		await fireEvent.click(r.getByTestId('unit-delete-confirm'));
		await waitFor(() => expect(r.queryByTestId('unit-row-1')).toBeNull());
		expect(api.deleteUnit).toHaveBeenLastCalledWith(1, 3);
		expect(notify.success).toHaveBeenCalledWith('Objet « Objet 1 » supprimé.');
	});

	it('conflit de version : la fenêtre se ferme, la fiche se relit et le dit', async () => {
		const r = await monter();
		api.deleteUnit.mockRejectedValue(refus('OPTIMISTIC_LOCK_CONFLICT'));
		await confirmer(r, 'unit-delete-1', 'unit');
		expect((await r.findByTestId('building-notice')).textContent).toContain('La fiche a été relue');
		await waitFor(() => expect(r.queryByTestId('unit-delete-dialog')).toBeNull());
	});

	it('réponse perdue : la relecture tranche', async () => {
		const r = await monter();
		api.deleteUnit.mockRejectedValue(refus('NETWORK_ERROR', { status: 0 }));
		api.getBuilding.mockResolvedValue(immeuble([]));
		await confirmer(r, 'unit-delete-1', 'unit');
		await waitFor(() => expect(notify.success).toHaveBeenCalledWith('Objet « Objet 1 » supprimé.'));
		expect(r.queryByTestId('building-notice')).toBeNull();
		// L'immeuble : introuvable à la relecture, il est supprimé.
		api.deleteBuilding.mockRejectedValue(refus('NETWORK_ERROR', { status: 0 }));
		api.getBuilding.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		await confirmer(r, 'building-delete', 'building');
		await waitFor(() => expect(nav.goto).toHaveBeenCalledWith('/leases/buildings'));
	});
});

/**
 * Un appui hors de la fenêtre. `bits-ui` n'écoute qu'un instant après l'ouverture, ignore un appui dont les
 * coordonnées tombent dans le cadre (tout est à 0,0 sous jsdom), et diffère la fermeture.
 */
async function appuiDehors() {
	const pause = () => new Promise((res) => setTimeout(res, 40));
	await pause();
	const fond = document.querySelector('[data-slot="dialog-overlay"]') as HTMLElement;
	await fireEvent.pointerDown(fond, { clientX: 500, clientY: 500, button: 0 });
	await pause();
}

/** Une fenêtre pendant l'envoi : ni Échap, ni l'appui dehors, ni la croix ne la ferment (revue P1, M1). */
async function resteOuverte(r: Rendu, testid: string) {
	const fenetre = () => r.queryByTestId(testid);
	expect(fenetre()?.querySelector('[data-slot="dialog-close"]')).toBeNull();
	await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
	await appuiDehors();
	expect(fenetre()?.getAttribute('data-state')).toBe('open');
}

describe('fenêtres pendant l’envoi (revue P1, M1)', () => {
	it.each([
		['un immeuble', 'building-delete', 'building', 'deleteBuilding'],
		['un objet', 'unit-delete-1', 'unit', 'deleteUnit']
	] as const)('supprimer %s : la fenêtre attend la réponse, et le refus s’y lit', async (_n, ouvrir, qui, appel) => {
		const r = await monter(immeuble(qui === 'unit' ? DEUX() : []));
		let refuser: (e: unknown) => void = () => {};
		api[appel].mockReturnValue(new Promise((_, rej) => (refuser = rej)));
		await fireEvent.click(r.getByTestId(ouvrir));
		await r.findByTestId(`${qui}-delete-dialog`);
		// Sonde positive : sans envoi, la croix est là.
		expect(r.getByTestId(`${qui}-delete-dialog`).querySelector('[data-slot="dialog-close"]')).not.toBeNull();
		await fireEvent.click(r.getByTestId(`${qui}-delete-confirm`));
		await resteOuverte(r, `${qui}-delete-dialog`);
		refuser(refus('INTERNAL_ERROR', { status: 500 }));
		expect((await r.findByTestId(`${qui}-delete-error`)).textContent).toContain('refus INTERNAL_ERROR');
		// La réponse reçue, l'appui dehors et Échap ferment de nouveau, et la fenêtre se rouvre.
		if (qui === 'building') await appuiDehors();
		else await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await waitFor(() => expect(r.queryByTestId(`${qui}-delete-dialog`)).toBeNull());
		await fireEvent.click(r.getByTestId(ouvrir));
		await r.findByTestId(`${qui}-delete-dialog`);
	});

	it('modifier l’immeuble : la fenêtre attend la réponse, et le refus s’y lit', async () => {
		const r = await monter();
		let refuser: (e: unknown) => void = () => {};
		api.updateBuilding.mockReturnValue(new Promise((_, rej) => (refuser = rej)));
		await fireEvent.click(r.getByTestId('building-edit'));
		await r.findByTestId('building-form-dialog');
		await fireEvent.click(r.getByTestId('building-save'));
		await resteOuverte(r, 'building-form-dialog');
		refuser(refus('BUILDING_NAME_TAKEN'));
		await waitFor(() => expect(document.getElementById('building-f-name-error')?.textContent).toContain('refus BUILDING_NAME_TAKEN'));
	});
});

describe('le focus après un geste (charte AC, revue P1, L7)', () => {
	it('archiver l’immeuble : à *Réactiver*, qui remplace le bouton', async () => {
		const r = await monter();
		api.archiveBuilding.mockResolvedValue({});
		api.getBuilding.mockResolvedValue(immeuble(DEUX(), { active: false }));
		r.getByTestId('building-archive').focus();
		await fireEvent.click(r.getByTestId('building-archive'));
		await waitFor(() => expect(document.activeElement).toBe(r.getByTestId('building-reactivate')));
	});

	it('archiver un objet, dont la ligne disparaît ; le supprimer : au titre des objets', async () => {
		const r = await monter();
		api.archiveUnit.mockResolvedValue({});
		api.getBuilding.mockResolvedValue(immeuble([objet(1, { active: false }), objet(3)]));
		r.getByTestId('unit-archive-1').focus();
		await fireEvent.click(r.getByTestId('unit-archive-1'));
		await waitFor(() => expect(r.queryByTestId('unit-row-1')).toBeNull());
		await waitFor(() => expect(document.activeElement?.id).toBe('units-title'));
		api.deleteUnit.mockResolvedValue(undefined);
		api.getBuilding.mockResolvedValue(immeuble([]));
		r.getByTestId('unit-delete-3').focus();
		await fireEvent.click(r.getByTestId('unit-delete-3'));
		await fireEvent.click(await r.findByTestId('unit-delete-confirm'));
		await waitFor(() => expect(r.queryByTestId('unit-delete-dialog')).toBeNull());
		await waitFor(() => expect(document.activeElement?.id).toBe('units-title'));
	});

	it('réactiver un objet : au titre, jamais à *Archiver*, qu’une Entrée de plus lancerait (revue P3, P3-2)', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('units-include-archived'));
		api.reactivateUnit.mockResolvedValue({});
		api.getBuilding.mockResolvedValue(immeuble([objet(1), objet(2)]));
		const b = await r.findByTestId('unit-reactivate-2');
		b.focus();
		const focus = vi.spyOn(HTMLElement.prototype, 'focus');
		await fireEvent.click(b);
		// Sans défilement (revue P2, N2).
		await waitFor(() => expect(document.activeElement?.id).toBe('units-title'));
		expect(focus).toHaveBeenCalledWith({ preventScroll: true });
		focus.mockRestore();
		expect(api.reactivateUnit).toHaveBeenCalledWith(2, 3);
		expect(api.archiveUnit).not.toHaveBeenCalled();
	});
});

describe('modifier l’immeuble (AC-4, AC-8)', () => {
	it('*Annuler* ferme sans appel', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('building-edit'));
		await fireEvent.click(await r.findByTestId('building-form-cancel'));
		await waitFor(() => expect(r.queryByTestId('building-form-dialog')).toBeNull());
		expect(api.updateBuilding).not.toHaveBeenCalled();
	});

	it('*Recharger* un immeuble archivé entre-temps : la fenêtre se ferme, la fiche le dit', async () => {
		const r = await monter();
		api.updateBuilding.mockRejectedValue(refus('OPTIMISTIC_LOCK_CONFLICT'));
		await fireEvent.click(r.getByTestId('building-edit'));
		await fireEvent.click(await r.findByTestId('building-save'));
		api.getBuilding.mockResolvedValue(immeuble(DEUX(), { active: false }));
		await fireEvent.click(await r.findByTestId('building-form-reload'));
		await waitFor(() => expect(r.queryByTestId('building-form-dialog')).toBeNull());
		expect(r.getByTestId('building-notice').textContent).toContain('a été modifié entre-temps');
		await waitFor(() => expect(document.activeElement).toBe(r.getByTestId('building-reactivate')));
	});

	it('conflit de version : la saisie reste jusqu’au clic sur *Recharger*, qui relit', async () => {
		const r = await monter();
		api.updateBuilding.mockRejectedValue(refus('OPTIMISTIC_LOCK_CONFLICT'));
		await fireEvent.click(r.getByTestId('building-edit'));
		await r.findByTestId('building-form-dialog');
		await saisir('building-f-name', 'Tilleuls bis');
		await fireEvent.click(r.getByTestId('building-save'));
		const recharger = await r.findByTestId('building-form-reload');
		expect(api.updateBuilding).toHaveBeenCalledWith(1, { name: 'Tilleuls bis', address: 'Rue des Tilleuls 4', version: 7 });
		expect(champ('building-f-name').value).toBe('Tilleuls bis');
		expect(api.getBuilding).toHaveBeenCalledTimes(1);
		api.getBuilding.mockResolvedValue(immeuble(DEUX(), { name: 'Les Tilleuls', version: 9 }));
		await fireEvent.click(recharger);
		await waitFor(() => expect(champ('building-f-name').value).toBe('Les Tilleuls'));
		api.updateBuilding.mockResolvedValue(immeuble([], { name: 'Les Tilleuls' }));
		await fireEvent.click(r.getByTestId('building-save'));
		await waitFor(() => expect(api.updateBuilding).toHaveBeenLastCalledWith(1, expect.objectContaining({ version: 9 })));
	});
});

describe('panneau de l’objet (AC-5, AC-8)', () => {
	it('créer : le corps, le panneau fermé, la ligne à l’écran', async () => {
		const r = await monter(immeuble([]));
		await ouvrirPanneau(r);
		await saisir('unit-f-label', ' Garage 3 ');
		await fireEvent.change(champ('unit-f-usage'), { target: { value: 'annex' } });
		await saisir('unit-f-floorArea', '12,5');
		api.createUnit.mockResolvedValue(objet(8, { label: 'Garage 3' }));
		api.getBuilding.mockResolvedValue(immeuble([objet(8, { label: 'Garage 3' })]));
		await fireEvent.click(r.getByTestId('unit-save'));
		await r.findByTestId('unit-row-8');
		expect(r.queryByTestId('unit-form-panel')).toBeNull();
		expect(api.createUnit).toHaveBeenCalledWith(1, {
			label: 'Garage 3',
			usage: 'annex',
			description: null,
			floorArea: '12.5',
			volume: null
		});
	});

	it('modifier : la mesure de l’API dans le champ, la version dans le corps', async () => {
		const r = await monter(immeuble([objet(1, { floorArea: '1234.50' })]));
		await ouvrirPanneau(r, 'unit-edit-1');
		expect(champ('unit-f-floorArea').value).toBe('1234.50');
		api.updateUnit.mockResolvedValue(objet(1));
		await fireEvent.click(r.getByTestId('unit-save'));
		await waitFor(() => expect(r.queryByTestId('unit-form-panel')).toBeNull());
		expect(api.updateUnit).toHaveBeenCalledWith(1, expect.objectContaining({ floorArea: '1234.50', version: 3 }));
	});

	it('libellé vide, surface refusée : sous leur champ, sans appel, focus au premier', async () => {
		const r = await monter();
		await ouvrirPanneau(r);
		await saisir('unit-f-floorArea', '0');
		await fireEvent.click(r.getByTestId('unit-save'));
		await waitFor(() => expect(document.getElementById('unit-f-label-error')?.textContent).toContain('obligatoire'));
		expect(document.getElementById('unit-f-floorArea-error')?.textContent).toContain('supérieur à zéro');
		await waitFor(() => expect(document.activeElement).toBe(champ('unit-f-label')));
		expect(api.createUnit).not.toHaveBeenCalled();
	});

	it('libellé pris : sous son champ ; conflit : *Recharger* au clic, saisie gardée avant', async () => {
		const r = await monter();
		await ouvrirPanneau(r, 'unit-edit-1');
		await saisir('unit-f-label', 'Rez');
		api.updateUnit.mockRejectedValueOnce(refus('BUILDING_UNIT_LABEL_TAKEN'));
		await fireEvent.click(r.getByTestId('unit-save'));
		await waitFor(() =>
			expect(document.getElementById('unit-f-label-error')?.textContent).toContain('refus BUILDING_UNIT_LABEL_TAKEN')
		);
		api.updateUnit.mockRejectedValueOnce(refus('OPTIMISTIC_LOCK_CONFLICT'));
		await fireEvent.click(r.getByTestId('unit-save'));
		const recharger = await r.findByTestId('unit-form-reload');
		expect(champ('unit-f-label').value).toBe('Rez');
		expect(api.getBuilding).toHaveBeenCalledTimes(1);
		api.getBuilding.mockResolvedValue(immeuble([objet(1, { label: 'Attique', version: 5 })]));
		await fireEvent.click(recharger);
		await waitFor(() => expect(champ('unit-f-label').value).toBe('Attique'));
		expect(r.queryByTestId('unit-form-reload')).toBeNull();
	});

	it('l’objet a disparu : la fiche se relit, le dit, et le panneau se ferme', async () => {
		const r = await monter();
		await ouvrirPanneau(r, 'unit-edit-1');
		api.updateUnit.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		api.getBuilding.mockResolvedValue(immeuble([]));
		await fireEvent.click(r.getByTestId('unit-save'));
		expect((await r.findByTestId('building-notice')).textContent).toContain('Cet objet n’existe plus');
		expect(r.queryByTestId('unit-form-panel')).toBeNull();
		await waitFor(() => expect(document.activeElement?.id).toBe('units-title'));
	});

	it('l’objet a disparu, et la relecture échoue : le panneau reste, rien ne dit « relue » (revue P1, L5)', async () => {
		const r = await monter();
		await ouvrirPanneau(r, 'unit-edit-1');
		api.updateUnit.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		api.getBuilding.mockRejectedValue(new Error('panne'));
		await fireEvent.click(r.getByTestId('unit-save'));
		await r.findByTestId('building-load-error');
		expect(r.queryByTestId('building-notice')).toBeNull();
		expect(r.getByTestId('unit-form-panel')).toBeTruthy();
	});

	it('*Recharger* un objet : le titre du panneau suit (L4) ; devenu archivé, le panneau se ferme et la fiche le dit (L2)', async () => {
		const r = await monter();
		await ouvrirPanneau(r, 'unit-edit-1');
		api.updateUnit.mockRejectedValue(refus('OPTIMISTIC_LOCK_CONFLICT'));
		await fireEvent.click(r.getByTestId('unit-save'));
		api.getBuilding.mockResolvedValue(immeuble([objet(1, { label: 'Rez gauche', version: 4 })]));
		await fireEvent.click(await r.findByTestId('unit-form-reload'));
		await waitFor(() => expect(champ('unit-f-label').value).toBe('Rez gauche'));
		expect(r.getByTestId('unit-form-panel').querySelector('h2')?.textContent).toBe('Modifier l’objet Rez gauche');
		await fireEvent.click(r.getByTestId('unit-save'));
		api.getBuilding.mockResolvedValue(immeuble([objet(1, { active: false })]));
		await fireEvent.click(await r.findByTestId('unit-form-reload'));
		await waitFor(() => expect(r.queryByTestId('unit-form-panel')).toBeNull());
		expect(r.getByTestId('building-notice').textContent).toContain('a été modifié entre-temps');
		await waitFor(() => expect(document.activeElement?.id).toBe('units-title'));
	});

	it.each([
		['Échap', null, undefined],
		['Annuler, puis Nouvel objet', 'unit-new', 'Nouvel objet'],
		['Annuler, puis le même objet', 'unit-edit-1', 'Modifier l’objet Objet 1']
	] as const)(
		'panneau quitté (%s) pendant la lecture de *Recharger* : elle ne le rouvre ni ne le retitre (revue P2, N1)',
		async (_geste, rouvrir, titre) => {
			const r = await monter();
			await ouvrirPanneau(r, 'unit-edit-1');
			api.updateUnit.mockRejectedValue(refus('OPTIMISTIC_LOCK_CONFLICT'));
			await fireEvent.click(r.getByTestId('unit-save'));
			let lire: (b: BuildingDetail) => void = () => {};
			api.getBuilding.mockReturnValue(new Promise((res) => (lire = res)));
			await fireEvent.click(await r.findByTestId('unit-form-reload'));
			if (rouvrir === null) await fireEvent.keyDown(champ('unit-f-label'), { key: 'Escape' });
			else {
				await fireEvent.click(r.getByTestId('unit-cancel'));
				await waitFor(() => expect(r.queryByTestId('unit-form-panel')).toBeNull());
				await ouvrirPanneau(r, rouvrir);
			}
			lire(immeuble([objet(1, { label: 'Rez gauche', version: 4 })]));
			await waitFor(() => expect(r.getByTestId('unit-row-1').textContent).toContain('Rez gauche'));
			await new Promise((res) => setTimeout(res, 20));
			expect(r.queryByTestId('unit-form-panel')?.querySelector('h2')?.textContent).toBe(titre);
		}
	);

	it('objet disparu : un panneau rouvert pendant la relecture reste, avec sa saisie (revue P3, P3-1)', async () => {
		const r = await monter();
		await ouvrirPanneau(r, 'unit-edit-1');
		let lire: (b: BuildingDetail) => void = () => {};
		api.updateUnit.mockRejectedValue(refus('NOT_FOUND', { status: 404 }));
		api.getBuilding.mockReturnValue(new Promise((res) => (lire = res)));
		await fireEvent.click(r.getByTestId('unit-save'));
		await waitFor(() => expect(api.getBuilding).toHaveBeenCalledTimes(2));
		await fireEvent.click(r.getByTestId('unit-cancel'));
		await waitFor(() => expect(r.queryByTestId('unit-form-panel')).toBeNull());
		await ouvrirPanneau(r);
		await saisir('unit-f-label', 'Cave');
		lire(immeuble([]));
		await waitFor(() => expect(r.queryByTestId('unit-row-1')).toBeNull());
		await new Promise((res) => setTimeout(res, 20));
		expect(champ('unit-f-label')?.value).toBe('Cave');
	});

	it('*Annuler* au clic : panneau fermé sans appel, gestes et raison de *Supprimer* de retour (L2)', async () => {
		const r = await monter();
		await ouvrirPanneau(r);
		await saisir('unit-f-label', 'Cave');
		await fireEvent.click(r.getByTestId('unit-cancel'));
		await waitFor(() => expect(r.queryByTestId('unit-form-panel')).toBeNull());
		expect(api.createUnit).not.toHaveBeenCalled();
		expect((r.getByTestId('building-archive') as HTMLButtonElement).disabled).toBe(false);
		r.getByTestId('building-delete-disabled-wrapper').focus();
		await waitFor(() => expect(document.querySelector('[data-slot="tooltip-content"]')?.textContent).toContain('a des objets'));
	});

	it('immeuble archivé entre-temps : le refus dans le panneau, la fiche relue, la saisie gardée', async () => {
		const r = await monter();
		await ouvrirPanneau(r);
		await saisir('unit-f-label', 'Cave');
		api.createUnit.mockRejectedValue(refus('BUILDING_ARCHIVED'));
		api.getBuilding.mockResolvedValue(immeuble(DEUX(), { active: false }));
		await fireEvent.click(r.getByTestId('unit-save'));
		expect((await r.findByTestId('unit-form-alert')).textContent).toContain('refus BUILDING_ARCHIVED');
		await r.findByTestId('building-archived-note');
		expect(champ('unit-f-label').value).toBe('Cave');
	});

	it('réponse perdue : la saisie reste, la fiche est relue, rien n’est dit en échec', async () => {
		const r = await monter();
		await ouvrirPanneau(r);
		await saisir('unit-f-label', 'Cave');
		api.createUnit.mockRejectedValue(refus('NETWORK_ERROR', { status: 0 }));
		await fireEvent.click(r.getByTestId('unit-save'));
		expect((await r.findByTestId('unit-form-alert')).textContent).toContain('a peut-être été fait');
		await waitFor(() => expect(api.getBuilding).toHaveBeenCalledTimes(2));
		expect(champ('unit-f-label').value).toBe('Cave');
	});

	it('panneau modifié : la case et la page n’appellent pas `goto` et gardent la saisie', async () => {
		const r = await monter(
			immeuble([...Array.from({ length: 51 }, (_, i) => objet(i + 1)), objet(60, { active: false })])
		);
		await ouvrirPanneau(r);
		await saisir('unit-f-label', 'Cave');
		await fireEvent.click(r.getByTestId('units-pagination-next'));
		await r.findByTestId('unit-row-51');
		await fireEvent.click(r.getByTestId('units-include-archived'));
		await r.findByTestId('unit-row-1');
		expect(nav.goto).not.toHaveBeenCalled();
		expect(champ('unit-f-label').value).toBe('Cave');
	});

	it('panneau modifié : un départ de page est retenu ; intact, il ne l’est pas', async () => {
		const r = await monter();
		await ouvrirPanneau(r);
		const partir = () => {
			const n = { type: 'link', to: { url: new URL('http://localhost/contacts') }, cancel: vi.fn() };
			for (const g of nav.gardes) g(n);
			return n.cancel.mock.calls.length > 0;
		};
		expect(partir()).toBe(false);
		await saisir('unit-f-label', 'Cave');
		expect(partir()).toBe(true);
		expect(unsavedChanges.pending).not.toBeNull();
	});

	it.each(['unit-new', 'unit-edit-1'])('panneau ouvert par %s : les autres gestes sont éteints, la phrase le dit, le focus revient', async (ouvreur) => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('units-include-archived'));
		await r.findByTestId('unit-row-2');
		expect(r.queryByTestId('buildings-panel-open-note')).toBeNull();
		await ouvrirPanneau(r, ouvreur);
		const phrase = r.getByTestId('buildings-panel-open-note');
		expect(phrase.textContent).toContain('Enregistrez ou annulez');
		const eteints = ['building-edit', 'building-archive', 'building-delete', 'unit-archive-1', 'unit-delete-1', 'unit-reactivate-2', 'unit-delete-2'];
		for (const id of eteints) {
			const b = r.getByTestId(id) as HTMLButtonElement;
			expect(b.disabled, id).toBe(true);
			expect(b.getAttribute('aria-describedby')?.split(' '), id).toContain(phrase.id);
			await fireEvent.click(b);
		}
		for (const id of ['unit-new', 'unit-edit-1']) {
			const b = r.getByTestId(id) as HTMLButtonElement;
			expect(b.disabled, id).toBe(false);
			expect(b.getAttribute('aria-disabled'), id).toBe('true');
			expect(b.classList.contains('aria-disabled:opacity-50'), id).toBe(true);
			expect(b.getAttribute('aria-describedby')?.split(' '), id).toContain(phrase.id);
		}
		await saisir('unit-f-label', 'En cours');
		await fireEvent.click(r.getByTestId('unit-new'));
		await fireEvent.click(r.getByTestId('unit-edit-1'));
		expect(champ('unit-f-label').value).toBe('En cours');
		for (const k of ['archiveBuilding', 'archiveUnit', 'reactivateUnit', 'deleteUnit'] as const) {
			expect(api[k], k).not.toHaveBeenCalled();
		}
		expect(r.queryByRole('dialog')).toBeNull();
		// La raison de *Supprimer* (des objets) laisse la place à la phrase.
		expect(r.queryByTestId('building-delete-disabled-wrapper')).toBeNull();

		await fireEvent.keyDown(champ('unit-f-label'), { key: 'Escape' });
		await waitFor(() => expect(r.queryByTestId('unit-form-panel')).toBeNull());
		expect(r.queryByTestId('buildings-panel-open-note')).toBeNull();
		expect((r.getByTestId('building-archive') as HTMLButtonElement).disabled).toBe(false);
		expect(r.getByTestId('unit-new').hasAttribute('aria-disabled')).toBe(false);
		expect(document.activeElement).toBe(r.getByTestId(ouvreur));
	});
});

describe('de l’objet à ses baux (80-4c-bis, AC-8)', () => {
	it('« Voir les baux » pour tous ; « Nouveau bail » pour un objet actif d’un immeuble actif, hors Consultation', async () => {
		const r = await monter();
		await fireEvent.click(r.getByTestId('units-include-archived'));
		await r.findByTestId('unit-row-2');
		expect(r.getByTestId('unit-leases-1').getAttribute('href')).toBe('/leases?unitId=1&includeArchived=true');
		expect(r.getByTestId('unit-leases-2')).toBeTruthy();
		expect(r.getByTestId('unit-new-lease-1').getAttribute('href')).toBe('/leases/new?unitId=1');
		expect(r.queryByTestId('unit-new-lease-2')).toBeNull();
		// Panneau ouvert : ce sont des départs de page, que la garde couvre ; ils restent.
		await ouvrirPanneau(r);
		expect(r.getByTestId('unit-leases-1').getAttribute('href')).not.toBeNull();
		expect(r.getByTestId('unit-new-lease-1').getAttribute('href')).not.toBeNull();
		cleanup();
		const s = await monter(immeuble(DEUX(), { active: false }));
		expect(s.getByTestId('unit-leases-1')).toBeTruthy();
		expect(s.queryByTestId('unit-new-lease-1')).toBeNull();
		cleanup();
		auth.currentUser.role = 'Consultation';
		const c = await monter();
		expect(c.getByTestId('unit-leases-1')).toBeTruthy();
		expect(c.queryByTestId('unit-new-lease-1')).toBeNull();
	});

	it('suppression d’un objet loué : le refus mène au bail, dans un nouvel onglet', async () => {
		const r = await monter();
		api.deleteUnit.mockRejectedValue(refus('BUILDING_UNIT_IN_USE', { details: { leaseId: 4 } }));
		await fireEvent.click(r.getByTestId('unit-delete-1'));
		await fireEvent.click(await r.findByTestId('unit-delete-confirm'));
		const lien = await r.findByTestId('unit-delete-lease-link');
		expect(r.getByTestId('unit-delete-error').contains(lien)).toBe(true);
		expect(lien.getAttribute('href')).toBe('/leases/4');
		expect(lien.getAttribute('target')).toBe('_blank');
		expect(lien.getAttribute('rel')).toBe('noopener');
	});
});
