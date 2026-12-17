/**
 * Story 71-2b (#1337) — le formulaire des comptes analytiques ne coupe plus en silence un code ou
 * un nom collé trop long : le serveur refuse explicitement (`routes/projects.rs`, « dépasse 32/150
 * caractères »).
 *
 * Premier test de cette page. Le nom n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
 * ⚠️ Dans jsdom, `maxlength` ne contraint pas une valeur posée par programme : on asserte
 * l'absence de l'attribut, après une sonde positive qui trouve le champ.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import { toast } from 'svelte-sonner';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
const listMock = vi.fn();
const getMock = vi.fn();
const createMock = vi.fn();
const updateMock = vi.fn();
const archiveMock = vi.fn();
const unarchiveMock = vi.fn();
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: (a: boolean) => listMock(a),
	getProject: (id: number) => getMock(id),
	createProject: (p: unknown) => createMock(p),
	updateProject: (id: number, p: unknown) => updateMock(id, p),
	archiveProject: (id: number, v: number) => archiveMock(id, v),
	unarchiveProject: (id: number, v: number) => unarchiveMock(id, v),
}));

import Page from './+page.svelte';

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	for (const m of [listMock, getMock, createMock, updateMock, archiveMock, unarchiveMock]) m.mockReset();
});

describe('comptes analytiques — champs sans maxlength (Story 71-2b, #1337)', () => {
	it.each(['project-code', 'project-name'])('%s : l’attribut maxlength est absent', async (testid) => {
		listMock.mockResolvedValue([]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('project-new'));
		const champ = await findByTestId(testid);
		expect(champ.tagName).toBe('INPUT');
		expect(champ.hasAttribute('maxlength')).toBe(false);
	});
});

describe('comptes analytiques — le gabarit de page (98-3, #1973)', () => {
	it('AC1 — un seul <h1> dans un <header>, l’aide juste dessous', async () => {
		listMock.mockResolvedValue([]);
		const { container, findByTestId } = render(Page);
		await findByTestId('projects-empty');
		const h1 = container.querySelectorAll('h1');
		expect(h1.length).toBe(1);
		expect(h1[0].closest('header')).not.toBeNull();
		expect([...h1[0].classList].sort()).toEqual(['font-semibold', 'text-2xl', 'text-text']);
		expect(h1[0].nextElementSibling?.textContent).toContain('Regroupez vos dépenses et revenus');
	});

	it('AC2 — « Nouveau compte analytique » : bouton avec « + », dans le <header>', async () => {
		listMock.mockResolvedValue([]);
		const { container, findByTestId } = render(Page);
		const bouton = await findByTestId('project-new');
		expect(bouton.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
		expect(bouton.textContent?.trim()).toBe('Nouveau compte analytique');
		expect(container.querySelector('header')?.contains(bouton)).toBe(true);
	});

	it('AC6 — la liste vide est un EmptyState, texte inchangé', async () => {
		listMock.mockResolvedValue([]);
		const { findByTestId } = render(Page);
		const vide = await findByTestId('projects-empty');
		expect([...vide.classList]).toContain('border-dashed');
		expect(vide.textContent?.trim()).toBe(
			'Aucun compte analytique. Créez votre premier compte analytique pour commencer.',
		);
	});
});


// ---------------------------------------------------------------------------
// Story 106-5 (#1369) — un conflit de version est relu et montré ; le second clic ne reboucle plus.
// ---------------------------------------------------------------------------

const P = (over: Record<string, unknown>) => ({
	id: 1,
	parentId: null,
	code: 'IMM',
	name: 'Immeuble',
	description: null,
	archived: false,
	startDate: null,
	endDate: null,
	version: 1,
	createdAt: '2026-01-01T00:00:00Z',
	...over,
});
const ROOT = P({});
const CHILD = P({ id: 2, parentId: 1, code: 'IMM-A', name: 'Appartement A' });
const OTHER = P({ id: 3, code: 'ZZ', name: 'Autre' });
const LOCK = { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Conflit de version' };

function deferred<T = unknown>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

type Q = Awaited<ReturnType<typeof renderPage>>;
const renderPage = () => render(Page);

/** Rend la page avec la liste donnée et ouvre la modification de la ligne `index` de `project-edit`. */
async function openEdit(list: unknown[], index = 0): Promise<Q> {
	listMock.mockResolvedValueOnce(list);
	const r = render(Page);
	const edits = await r.findAllByTestId('project-edit');
	await fireEvent.click(edits[index]);
	await r.findByTestId('project-form');
	return r;
}
const setName = async (r: Q, v: string) =>
	fireEvent.input(await r.findByTestId('project-name'), { target: { value: v } });
const save = async (r: Q) => fireEvent.click(await r.findByTestId('project-submit'));
const nameValue = (r: Q) => (r.getByTestId('project-name') as HTMLInputElement).value;

describe('comptes analytiques — conflit de version (Story 106-5, #1369)', () => {
	it('T1/AC1 — le conflit relit le compte, ne renvoie rien, et le clic suivant envoie la version relue', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 2 }));
		listMock.mockResolvedValueOnce([P({ name: 'Serveur', version: 2 }), CHILD]);
		await save(r);
		await r.findByTestId('project-conflict-notice');
		expect(getMock).toHaveBeenCalledWith(1);
		expect(updateMock).toHaveBeenCalledTimes(1);
		expect(updateMock.mock.calls[0][1]).toMatchObject({ version: 1 });
		updateMock.mockResolvedValueOnce(P({ name: 'Mien', version: 3 }));
		listMock.mockResolvedValueOnce([P({ name: 'Mien', version: 3 }), CHILD]);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
		expect(updateMock.mock.calls[1][1]).toMatchObject({ version: 2, name: 'Mien' });
	});

	it('AC2 — champ modifié des deux côtés : valeur enregistrée sous le champ, saisie gardée', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 2 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		const line = await r.findByTestId('project-conflict-changed-name');
		expect(line.textContent).toContain('Enregistré entre-temps : Serveur');
		expect(nameValue(r)).toBe('Mien');
		expect(r.getByTestId('project-conflict-notice').textContent).toContain('remplacera');
	});

	it('AC2 — un champ effacé ailleurs se montre « (vide) »', async () => {
		const r = await openEdit([P({ description: 'Loyers' }), CHILD]);
		fireEvent.input(r.getByTestId('project-description'), { target: { value: 'Mien' } });
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ description: null, version: 2 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		const line = await r.findByTestId('project-conflict-changed-description');
		expect(line.textContent).toContain('(vide)');
	});

	it('AC3 — champ repris : le parent se montre « code — nom », jamais l’identifiant', async () => {
		const r = await openEdit([ROOT, CHILD, OTHER], 1);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ id: 2, parentId: 3, code: 'IMM-A', name: 'Appartement A', version: 2 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD, OTHER]);
		await save(r);
		const line = await r.findByTestId('project-conflict-merged-parent-id');
		expect(line.textContent).toContain('ZZ — Autre');
		expect(line.textContent).not.toMatch(/\b3\b/);
		expect((r.getByTestId('project-parent') as HTMLSelectElement).value).toBe('3');
		expect(r.getByTestId('project-conflict-notice').textContent).toContain('ont repris la valeur');
	});

	it('AC3 — parent relu absent de la liste : « (compte introuvable) » ; parent vidé : le libellé de l’option vide', async () => {
		const r = await openEdit([ROOT, CHILD], 1);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ id: 2, parentId: 99, code: 'IMM-A', name: 'Appartement A', version: 2 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		expect((await r.findByTestId('project-conflict-merged-parent-id')).textContent).toContain(
			'(compte introuvable)',
		);
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ id: 2, parentId: null, code: 'IMM-A', name: 'Appartement A', version: 3 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await waitFor(() =>
			expect(r.getByTestId('project-conflict-merged-parent-id').textContent).toContain(
				'— Aucun (compte analytique racine)',
			),
		);
	});

	it('AC4 — already-saved ferme le panneau et toaste, sans renvoi', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Serveur');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 2 }));
		listMock.mockResolvedValueOnce([P({ name: 'Serveur', version: 2 }), CHILD]);
		await save(r);
		await waitFor(() => expect(r.queryByTestId('project-form')).toBeNull());
		expect(toast.success).toHaveBeenCalledWith('Ces valeurs étaient déjà enregistrées.');
		expect(updateMock).toHaveBeenCalledTimes(1);
	});

	it('AC5 — unchanged : avis « relu », version relue adoptée, le clic suivant réussit', async () => {
		const r = await openEdit([ROOT, CHILD]);
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ archived: true, version: 2 }));
		listMock.mockResolvedValueOnce([P({ archived: true, version: 2 }), CHILD]);
		await save(r);
		const notice = await r.findByTestId('project-conflict-notice');
		expect(notice.textContent).toContain('le compte analytique a été relu, enregistrez de nouveau');
		updateMock.mockResolvedValueOnce(P({ version: 3 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
		expect(updateMock.mock.calls[1][1]).toMatchObject({ version: 2 });
	});

	it('AC6 — relecture impossible : avis d’échec, saisie gardée, rien renvoyé', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'Panne' });
		await save(r);
		const alert = await r.findByTestId('project-conflict-reload-failed');
		expect(alert.getAttribute('role')).toBe('alert');
		expect(alert.textContent).toContain('relecture impossible');
		expect(r.queryByTestId('project-conflict-notice')).toBeNull();
		expect(nameValue(r)).toBe('Mien');
		expect(updateMock).toHaveBeenCalledTimes(1);
		// AC6/AC14 : la relecture impossible rend la main — tous les contrôles se réactivent (lu sur `disabled`).
		await waitFor(() => expect(r.getByTestId('project-submit')).toHaveProperty('disabled', false));
		expect(r.getByTestId('project-new')).toHaveProperty('disabled', false);
		expect(r.getByTestId('project-cancel')).toHaveProperty('disabled', false);
		for (const b of [...r.getAllByTestId('project-edit'), ...r.getAllByTestId('project-archive')]) {
			expect((b as HTMLButtonElement).disabled).toBe(false);
		}
	});

	it('AC6 bis — relecture impossible, puis second clic : la relecture repart, l’avis du conflit s’affiche, puis l’enregistrement aboutit', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'Panne' });
		await save(r);
		await r.findByTestId('project-conflict-reload-failed');
		// Second clic : l'ancienne version repart (409 sûr), la relecture réussit cette fois.
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 2 }));
		listMock.mockResolvedValueOnce([P({ name: 'Serveur', version: 2 }), CHILD]);
		await save(r);
		await r.findByTestId('project-conflict-notice');
		expect(r.queryByTestId('project-conflict-reload-failed')).toBeNull();
		expect(updateMock).toHaveBeenCalledTimes(2);
		expect(updateMock.mock.calls[1][1]).toMatchObject({ version: 1 });
		// Troisième clic : la version relue part, l'enregistrement passe.
		updateMock.mockResolvedValueOnce(P({ name: 'Mien', version: 3 }));
		listMock.mockResolvedValueOnce([P({ name: 'Mien', version: 3 }), CHILD]);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(3));
		expect(updateMock.mock.calls[2][1]).toMatchObject({ version: 2, name: 'Mien' });
	});

	it('D6 — la liste ne se relit pas pendant le conflit : l’ancienne reste, aucune erreur de chargement, l’avis s’affiche', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 2 }));
		listMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'Panne de liste' });
		await save(r);
		await r.findByTestId('project-conflict-notice');
		expect(listMock).toHaveBeenCalledTimes(2);
		expect(r.getAllByTestId('project-edit').length).toBe(2);
		expect(r.queryByText('Panne de liste')).toBeNull();
		expect(r.queryByText('Chargement…')).toBeNull();
	});

	it('AC7 — projet archivé relu hors liste (filtre décoché)', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', archived: true, version: 2 }));
		listMock.mockResolvedValueOnce([CHILD]);
		await save(r);
		expect((await r.findByTestId('project-conflict-changed-name')).textContent).toContain('Serveur');
		expect(getMock).toHaveBeenCalledWith(1);
		updateMock.mockResolvedValueOnce(P({ version: 3 }));
		listMock.mockResolvedValueOnce([CHILD]);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
		expect(updateMock.mock.calls[1][1]).toMatchObject({ version: 2 });
	});

	it.each([
		['409 RESOURCE_CONFLICT', { code: 'RESOURCE_CONFLICT', status: 409, message: 'Code déjà pris' }, 'Code déjà pris'],
		['400 VALIDATION_ERROR', { code: 'VALIDATION_ERROR', status: 400, message: 'Dates invalides' }, 'Dates invalides'],
		['500', { code: 'INTERNAL', status: 500, message: 'Panne serveur' }, 'Panne serveur'],
		['panne réseau', new Error('x'), 'Enregistrement impossible.'],
	])('AC8 — les autres refus ne relisent pas (%s)', async (_n, err, texte) => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(err);
		await save(r);
		expect((await r.findByTestId('project-form-error')).textContent).toContain(texte);
		expect(getMock).not.toHaveBeenCalled();
		expect(listMock).toHaveBeenCalledTimes(1);
	});

	it('AC8 — l’archivage refusé relit la liste (toast, puis load) comme avant', async () => {
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		const r = render(Page);
		const archives = await r.findAllByTestId('project-archive');
		archiveMock.mockRejectedValueOnce(LOCK);
		listMock.mockResolvedValueOnce([P({ version: 2 }), CHILD]);
		await fireEvent.click(archives[0]);
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		expect(toast.error).toHaveBeenCalledWith('Conflit de version');
		expect(getMock).not.toHaveBeenCalled();
	});

	it('AC9 — un second conflit se juge contre les valeurs relues', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ description: 'D2', version: 2 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await r.findByTestId('project-conflict-merged-description');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ description: 'D3', version: 3 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await waitFor(() =>
			expect(r.getByTestId('project-conflict-merged-description').textContent).toContain('D3'),
		);
		expect(r.queryByTestId('project-conflict-changed-description')).toBeNull();
		updateMock.mockResolvedValueOnce(P({ version: 4 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(3));
		expect(updateMock.mock.calls[2][1]).toMatchObject({ version: 3, description: 'D3' });
	});

	it('AC10 — l’avis se vide au départ de chaque envoi, à la fermeture et à la réouverture', async () => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 2 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await r.findByTestId('project-conflict-notice');
		updateMock.mockRejectedValueOnce({ code: 'RESOURCE_CONFLICT', status: 409, message: 'Doublon' });
		await save(r);
		await r.findByTestId('project-form-error');
		expect(r.queryByTestId('project-conflict-notice')).toBeNull();
		expect(r.queryByTestId('project-conflict-changed-name')).toBeNull();
		// fermeture puis réouverture : rien ne reste
		updateMock.mockRejectedValueOnce(LOCK);
		getMock.mockResolvedValueOnce(P({ name: 'Serveur', version: 3 }));
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		await save(r);
		await r.findByTestId('project-conflict-notice');
		await fireEvent.click(r.getByTestId('project-cancel'));
		await fireEvent.click((await r.findAllByTestId('project-edit'))[0]);
		await r.findByTestId('project-form');
		expect(r.queryByTestId('project-conflict-notice')).toBeNull();
	});

	it('AC11 — la création n’envoie pas de version et ne relit rien sur une erreur', async () => {
		listMock.mockResolvedValueOnce([]);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('project-new'));
		fireEvent.input(await r.findByTestId('project-code'), { target: { value: 'NEW' } });
		fireEvent.input(r.getByTestId('project-name'), { target: { value: 'Neuf' } });
		createMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'Panne' });
		await save(r);
		await r.findByTestId('project-form-error');
		expect(createMock.mock.calls[0][0]).not.toHaveProperty('version');
		expect(getMock).not.toHaveBeenCalled();
		expect(listMock).toHaveBeenCalledTimes(1);
		createMock.mockRejectedValueOnce(LOCK);
		await save(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(2));
		expect(getMock).not.toHaveBeenCalled();
		expect(listMock).toHaveBeenCalledTimes(1);
		expect(updateMock).not.toHaveBeenCalled();
	});
});

describe('comptes analytiques — boutons inactifs pendant l’envoi et la relecture (Story 106-5, AC14)', () => {
	const ids = ['project-new', 'project-filter-archived', 'project-submit', 'project-cancel'];
	/** `disabled` de chaque contrôle de la page, lu sur l’attribut (règle T0). */
	function states(r: Q): boolean[] {
		return [
			...ids.map((id) => (r.getByTestId(id) as HTMLButtonElement).disabled),
			...r.queryAllByTestId('project-edit').map((b) => (b as HTMLButtonElement).disabled),
			...r.queryAllByTestId('project-archive').map((b) => (b as HTMLButtonElement).disabled),
		];
	}

	it('AC14 — tous les boutons sont désactivés pendant l’envoi et la relecture', async () => {
		const r = await openEdit([ROOT, CHILD]);
		const put = deferred();
		const get = deferred();
		const list = deferred();
		updateMock.mockReturnValueOnce(put.promise);
		getMock.mockReturnValueOnce(get.promise);
		listMock.mockReturnValueOnce(list.promise);
		expect(states(r).every((d) => d === false)).toBe(true);
		expect(r.getAllByTestId('project-edit').length).toBe(2);
		expect(r.getAllByTestId('project-archive').length).toBe(2);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(states(r).every((d) => d === true)).toBe(true);
		put.reject(LOCK);
		await waitFor(() => expect(getMock).toHaveBeenCalled());
		expect(states(r).every((d) => d === true)).toBe(true);
		// Un clic sur un Archiver désactivé : jsdom le délivre au gestionnaire, la garde de tête le retient.
		await fireEvent.click(r.getAllByTestId('project-archive')[0]);
		expect(archiveMock).not.toHaveBeenCalled();
		get.resolve(P({ name: 'Serveur', version: 2 }));
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		// D2 : la relecture est discrète — la liste reste affichée, aucun « Chargement… » ne la remplace.
		expect(r.getAllByTestId('project-edit').length).toBe(2);
		expect(r.getAllByTestId('project-archive').length).toBe(2);
		expect(states(r).every((d) => d === true)).toBe(true);
		list.resolve([P({ name: 'Serveur', version: 2 }), CHILD]);
		await waitFor(() => expect(states(r).every((d) => d === false)).toBe(true));
	});

	it('AC14 — Entrée n’envoie pas de second PUT', async () => {
		const r = await openEdit([ROOT, CHILD]);
		const put = deferred();
		updateMock.mockReturnValueOnce(put.promise);
		await save(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
		await fireEvent.submit(r.getByTestId('project-form'));
		expect(updateMock).toHaveBeenCalledTimes(1);
		put.reject({ code: 'INTERNAL', status: 500, message: 'x' });
		await waitFor(() => expect(r.getByTestId('project-submit')).toHaveProperty('disabled', false));
	});

	it('AC14 — refus : les boutons se réactivent', async () => {
		const r = await openEdit([ROOT, CHILD]);
		updateMock.mockRejectedValueOnce({ code: 'RESOURCE_CONFLICT', status: 409, message: 'Doublon' });
		await save(r);
		await r.findByTestId('project-form-error');
		expect(getMock).not.toHaveBeenCalled();
		expect(states(r).every((d) => d === false)).toBe(true);
	});

	it('AC14 — archivage : boutons inactifs jusqu’au rechargement, second Archiver sans effet', async () => {
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		const r = render(Page);
		await r.findAllByTestId('project-archive');
		await fireEvent.click(r.getByTestId('project-new'));
		await r.findByTestId('project-form');
		const arch = deferred();
		const list = deferred();
		archiveMock.mockReturnValueOnce(arch.promise);
		listMock.mockReturnValueOnce(list.promise);
		await fireEvent.click(r.getAllByTestId('project-archive')[0]);
		await waitFor(() => expect(archiveMock).toHaveBeenCalledTimes(1));
		expect(states(r).every((d) => d === true)).toBe(true);
		await fireEvent.click(r.getAllByTestId('project-archive')[0]);
		expect(archiveMock).toHaveBeenCalledTimes(1);
		arch.resolve(P({ archived: true, version: 2 }));
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		// Le rechargement remplace la liste par « Chargement… » : plus aucun bouton de ligne.
		await waitFor(() => expect(r.queryAllByTestId('project-edit')).toEqual([]));
		expect(r.queryAllByTestId('project-archive')).toEqual([]);
		expect((r.getByTestId('project-new') as HTMLButtonElement).disabled).toBe(true);
		expect((r.getByTestId('project-filter-archived') as HTMLInputElement).disabled).toBe(true);
		list.resolve([P({ archived: true, version: 2 }), CHILD]);
		await waitFor(() => expect(r.getAllByTestId('project-edit').length).toBe(2));
		expect(states(r).every((d) => d === false)).toBe(true);
	});

	it('AC14 — archivage refusé : les boutons se réactivent après le rechargement', async () => {
		listMock.mockResolvedValueOnce([ROOT, CHILD]);
		const r = render(Page);
		const archives = await r.findAllByTestId('project-archive');
		archiveMock.mockRejectedValueOnce(LOCK);
		listMock.mockResolvedValueOnce([P({ version: 2 }), CHILD]);
		await fireEvent.click(archives[0]);
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(r.getAllByTestId('project-archive').length).toBe(2));
		expect(r.getAllByTestId('project-archive').every((b) => !(b as HTMLButtonElement).disabled)).toBe(true);
		expect((r.getByTestId('project-new') as HTMLButtonElement).disabled).toBe(false);
	});
});

// ---------------------------------------------------------------------------
// Story 106-6 (#950) — les dates refusent d'emblée une année hors de 1000 à 9999 ; un 422 se lit.
// ---------------------------------------------------------------------------

describe('comptes analytiques — champs de date (Story 106-6, #950)', () => {
	it.each(['project-start-date', 'project-end-date'])(
		'AC6/AC9 — %s : min 1000-01-01, max 9999-12-31, facultatif',
		async (testid) => {
			const r = await openEdit([ROOT]);
			const champ = await r.findByTestId(testid);
			expect(champ.tagName).toBe('INPUT');
			expect(champ.getAttribute('type')).toBe('date');
			expect(champ.getAttribute('min')).toBe('1000-01-01');
			expect(champ.getAttribute('max')).toBe('9999-12-31');
			expect(champ.hasAttribute('required')).toBe(false);
		},
	);

	it('AC6 — un 422 rejeté est affiché tel quel dans project-form-error (non-régression)', async () => {
		const texte = 'Une valeur saisie est refusée (test)';
		const r = await openEdit([ROOT]);
		updateMock.mockRejectedValueOnce({ code: 'UNKNOWN_ERROR', status: 422, message: texte });
		await save(r);
		const err = await r.findByTestId('project-form-error');
		expect(err.textContent).toContain(texte);
		expect(err.textContent).not.toContain('Erreur serveur (422)');
	});

	// Revue P1 (M-1) : le navigateur retient l'envoi d'une année hors bornes (vrai clic sur le bouton
	// d'envoi). Le test rougit si le <form> reçoit `novalidate`. Sonde positive d'abord.
	it.each(['project-start-date', 'project-end-date'])(
		'M-1 — %s : une année 0026 est retenue par le navigateur, aucun envoi',
		async (testid) => {
			const r = await openEdit([ROOT]);
			const champ = (await r.findByTestId(testid)) as HTMLInputElement;
			updateMock.mockResolvedValue(undefined);
			listMock.mockResolvedValue([ROOT]);
			const envoyer = () => (r.getByTestId('project-submit') as HTMLButtonElement).click();

			await fireEvent.input(champ, { target: { value: '0026-01-01' } });
			expect(champ.validity.rangeUnderflow).toBe(true);
			envoyer();
			await new Promise((res) => setTimeout(res, 20));
			expect(updateMock).not.toHaveBeenCalled();

			// Sonde positive : une année valide part, le même clic.
			await fireEvent.input(champ, { target: { value: '2026-06-30' } });
			envoyer();
			await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
		},
	);
});
