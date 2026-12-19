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

// Catalogue simulé : vide = repli français ; rempli (allemand) = i18nMsg lit le catalogue (AC12).
const catalogue = vi.hoisted(() => ({ messages: {} as Record<string, string> }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		const brut = catalogue.messages[k] ?? fallback;
		return args ? brut.replace(/\{\s*\$(\w+)\s*\}/g, (_, c) => String(args[c] ?? '')) : brut;
	},
}));
const toastSuccess = vi.hoisted(() => vi.fn());
vi.mock('svelte-sonner', () => ({ toast: { success: toastSuccess, error: vi.fn() } }));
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
	catalogue.messages = {};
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

// ---------------------------------------------------------------------------------------------
// Story 98-5 (#1977) — le formulaire qui dit où corriger.
// ---------------------------------------------------------------------------------------------

const racine = (o: Record<string, unknown> = {}) => ({
	id: 1,
	parentId: null,
	code: 'RENOV',
	name: 'Rénovation',
	description: null,
	archived: false,
	startDate: null,
	endDate: null,
	version: 3,
	createdAt: '2026-01-01T00:00:00Z',
	...o,
});

type Rendu = Awaited<ReturnType<typeof ouvrir>>;

async function ouvrir(liste: unknown[] = [], modifier?: string) {
	listMock.mockResolvedValue(liste);
	const r = render(Page);
	await r.findByTestId('project-new');
	await waitFor(() => expect(r.queryByText('Chargement…')).toBeNull());
	if (modifier) {
		const ligne = (await r.findAllByTestId('project-row'))[0];
		const bouton = [...ligne.querySelectorAll('button')].find((b) => b.textContent?.trim() === modifier);
		await fireEvent.click(bouton as HTMLButtonElement);
	} else {
		await fireEvent.click(r.getByTestId('project-new'));
	}
	await r.findByTestId('project-form');
	const champ = (t: string) => r.getByTestId(t) as HTMLInputElement;
	return { ...r, champ };
}

const saisir = (r: Rendu, t: string, v: string) => fireEvent.input(r.champ(t), { target: { value: v } });
const envoyer = (r: Rendu) => fireEvent.click(r.getByTestId('project-submit'));
const actif = () => document.activeElement as HTMLElement | null;

/** Le texte de l'erreur reliée au champ par `aria-describedby` (dernier id = l'erreur). */
function erreurDe(r: Rendu, t: string): string | null {
	const ids = (r.champ(t).getAttribute('aria-describedby') ?? '').split(' ').filter((i) => i.endsWith('-error'));
	if (ids.length === 0) return null;
	return document.getElementById(ids[0])?.textContent?.trim() ?? null;
}
const invalides = (r: Rendu) =>
	['project-code', 'project-name', 'project-description', 'project-parent', 'project-start', 'project-end'].filter(
		(t) => r.getByTestId(t).getAttribute('aria-invalid') === 'true',
	);

describe('comptes analytiques — le champ refusé s’affiche à l’écran (AC2, AC3)', () => {
	it('AC2 — code vide : le message est sous Code, relié par aria-describedby ; seul Code est invalide', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-name', 'Rénovation');
		await envoyer(r);
		expect(erreurDe(r, 'project-code')).toBe('Le code du compte analytique est requis.');
		expect(invalides(r)).toEqual(['project-code']);
		expect(createMock).not.toHaveBeenCalled();
	});

	it('AC3 — code et nom vides : les deux messages ensemble, le focus sur Code', async () => {
		const r = await ouvrir();
		await envoyer(r);
		expect(erreurDe(r, 'project-code')).toContain('requis');
		expect(erreurDe(r, 'project-name')).toContain('requis');
		await waitFor(() => expect(actif()).toBe(r.champ('project-code')));
	});

	it('AC3 — nom seul vide : focus sur Nom ; nom vide et dates inversées : encore Nom', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'X-1');
		await envoyer(r);
		await waitFor(() => expect(actif()).toBe(r.champ('project-name')));
		await saisir(r, 'project-start', '31.12.2026');
		await saisir(r, 'project-end', '01.01.2026');
		r.champ('project-code').focus();
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-name', 'project-end']);
		await waitFor(() => expect(actif()).toBe(r.champ('project-name')));
	});

	it('AC3 — le focus va sur le PREMIER champ invalide, jamais sur le dernier', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'a'.repeat(40));
		await saisir(r, 'project-name', 'n'.repeat(200));
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-code', 'project-name']);
		await waitFor(() => expect(actif()).toBe(r.champ('project-code')));
	});
});

describe('comptes analytiques — bornes et dates (AC4, AC5)', () => {
	it('AC4 — un code de 33 caractères : erreur sous Code, le texte reste entier, aucun maxlength', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'c'.repeat(33));
		await saisir(r, 'project-name', 'Nom');
		await envoyer(r);
		expect(erreurDe(r, 'project-code')).toBe('Le code du compte analytique dépasse 32 caractères.');
		expect(r.champ('project-code').value).toBe('c'.repeat(33));
		expect(r.champ('project-code').hasAttribute('maxlength')).toBe(false);
		expect(createMock).not.toHaveBeenCalled();
	});

	it('AC4 — 32 caractères passent et sont envoyés', async () => {
		createMock.mockResolvedValue(racine());
		const r = await ouvrir();
		await saisir(r, 'project-code', 'c'.repeat(32));
		await saisir(r, 'project-name', 'Nom');
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
	});

	it('AC5 — début après fin : sous Fin seulement, focus sur Fin ; début égal à fin passe', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'X');
		await saisir(r, 'project-name', 'Y');
		await saisir(r, 'project-start', '31.12.2026');
		await saisir(r, 'project-end', '01.01.2026');
		await envoyer(r);
		expect(erreurDe(r, 'project-end')).toBe('La date de début est postérieure à la date de fin.');
		expect(invalides(r)).toEqual(['project-end']);
		await waitFor(() => expect(actif()).toBe(r.champ('project-end')));
		createMock.mockResolvedValue(racine());
		await saisir(r, 'project-end', '31.12.2026');
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
	});
});

describe('comptes analytiques — les erreurs du serveur (AC6)', () => {
	async function refuser(erreur: unknown, parent = false) {
		createMock.mockRejectedValue(erreur);
		const r = await ouvrir(parent ? [racine()] : []);
		await saisir(r, 'project-code', 'X-1');
		await saisir(r, 'project-name', 'Nom');
		if (parent) await fireEvent.change(r.champ('project-parent'), { target: { value: '1' } });
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalled());
		return r;
	}
	const api = (status: number, code: string) => ({ status, code, message: `refus ${status}` });

	it('409 RESOURCE_CONFLICT : sous Code, focus sur Code, panneau ouvert', async () => {
		const r = await refuser(api(409, 'RESOURCE_CONFLICT'));
		await waitFor(() => expect(erreurDe(r, 'project-code')).toBe('refus 409'));
		expect(invalides(r)).toEqual(['project-code']);
		await waitFor(() => expect(actif()).toBe(r.champ('project-code')));
		expect(r.queryByTestId('project-form')).not.toBeNull();
	});

	it('400 VALIDATION_ERROR avec un parent choisi : sous Parent, focus sur Parent', async () => {
		const r = await refuser(api(400, 'VALIDATION_ERROR'), true);
		await waitFor(() => expect(erreurDe(r, 'project-parent')).toBe('refus 400'));
		expect(invalides(r)).toEqual(['project-parent']);
		await waitFor(() => expect(actif()).toBe(r.champ('project-parent')));
	});

	it.each([
		['400 sans parent', api(400, 'VALIDATION_ERROR'), false],
		['500', api(500, 'INTERNAL_ERROR'), false],
		['réseau', api(0, 'NETWORK_ERROR'), false],
		['409 de version', api(409, 'OPTIMISTIC_LOCK_CONFLICT'), false],
		['422 en texte avec un parent choisi (#950)', api(422, 'UNKNOWN_ERROR'), true],
	])('%s : message de formulaire en tête, focus dessus, aucun champ invalide', async (_n, erreur, parent) => {
		const r = await refuser(erreur, parent);
		const alerte = await r.findByTestId('project-form-error');
		expect(alerte.getAttribute('role')).toBe('alert');
		expect(alerte.hasAttribute('data-form-alert')).toBe(true);
		expect(alerte.getAttribute('tabindex')).toBe('-1');
		expect(invalides(r)).toEqual([]);
		await waitFor(() => expect(actif()).toBe(alerte));
	});
});

describe('comptes analytiques — quand l’erreur part (AC7, FO3)', () => {
	it('rien n’apparaît avant le premier clic sur Enregistrer ; ni à l’ouverture ni à la sortie d’un champ', async () => {
		const r = await ouvrir();
		await fireEvent.blur(r.champ('project-code'));
		await fireEvent.blur(r.champ('project-name'));
		expect(invalides(r)).toEqual([]);
		expect(r.queryByTestId('project-form-error')).toBeNull();
	});

	it('taper ne change pas l’erreur ; sortir d’un champ signalé la revalide (32 part, 33 reste)', async () => {
		const r = await ouvrir();
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-code', 'project-name']);
		await saisir(r, 'project-code', 'a'.repeat(33));
		expect(erreurDe(r, 'project-code')).toContain('requis'); // pas à la frappe
		await fireEvent.blur(r.champ('project-code'));
		expect(erreurDe(r, 'project-code')).toContain('dépasse 32'); // à la sortie : se met à jour
		await saisir(r, 'project-code', 'a'.repeat(32));
		expect(erreurDe(r, 'project-code')).toContain('dépasse 32'); // encore pas à la frappe
		await fireEvent.blur(r.champ('project-code'));
		expect(erreurDe(r, 'project-code')).toBeNull();
		expect(invalides(r)).toEqual(['project-name']); // l'erreur de Nom reste
	});

	it('sortir d’un champ NON signalé n’affiche rien, même invalide', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-name', 'Nom');
		await envoyer(r); // signale Code seulement
		await saisir(r, 'project-name', 'n'.repeat(200)); // Nom devient invalide, sans avoir été signalé
		await fireEvent.blur(r.champ('project-name'));
		expect(invalides(r)).toEqual(['project-code']);
	});

	it('l’erreur de dates, sous Fin, se revalide à la sortie de Début ou de Fin', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'X');
		await saisir(r, 'project-name', 'Y');
		await saisir(r, 'project-start', '31.12.2026');
		await saisir(r, 'project-end', '01.01.2026');
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-end']);
		await saisir(r, 'project-start', '31.12.2025');
		await fireEvent.blur(r.champ('project-start'));
		expect(invalides(r)).toEqual([]);
	});

	it('une erreur du serveur (doublon) part dès que la valeur du champ change', async () => {
		createMock.mockRejectedValue({ status: 409, code: 'RESOURCE_CONFLICT', message: 'Ressource déjà existante' });
		const r = await ouvrir();
		await saisir(r, 'project-code', 'X-1');
		await saisir(r, 'project-name', 'Nom');
		await envoyer(r);
		await waitFor(() => expect(invalides(r)).toEqual(['project-code']));
		await saisir(r, 'project-code', 'X-2');
		expect(invalides(r)).toEqual([]);
	});

	it('un second clic sur Enregistrer recalcule tout', async () => {
		const r = await ouvrir();
		await envoyer(r);
		await saisir(r, 'project-code', 'X');
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-name']);
	});
});

describe('comptes analytiques — le panneau (AC8)', () => {
	it('s’ouvre dans la page (aucun dialogue), borné à 48 rem, titré, focus sur Code dès l’ouverture', async () => {
		const r = await ouvrir([racine()]);
		const f = r.getByTestId('project-form');
		expect(f.closest('[role="dialog"]')).toBeNull();
		expect(document.querySelector('[role="dialog"]')).toBeNull();
		expect([...f.classList]).toContain('max-w-3xl');
		expect(f.querySelector('h2')?.textContent?.trim()).toBe('Nouveau compte analytique');
		await waitFor(() => expect(actif()).toBe(r.champ('project-code')));
		expect(r.getByTestId('projects-list')).not.toBeNull(); // la liste reste visible dessous
	});

	it('Modifier : titre « Modifier le compte analytique », focus sur Code, champs repris', async () => {
		const r = await ouvrir([racine({ description: 'Chalet' })], 'Modifier');
		expect(r.getByTestId('project-form').querySelector('h2')?.textContent?.trim()).toBe(
			'Modifier le compte analytique',
		);
		expect(r.champ('project-code').value).toBe('RENOV');
		expect(r.champ('project-description').value).toBe('Chalet');
		await waitFor(() => expect(actif()).toBe(r.champ('project-code')));
	});

	it('le pied : « Annuler » puis « Enregistrer », à droite', async () => {
		const r = await ouvrir();
		const annuler = r.getByTestId('project-cancel');
		const enregistrer = r.getByTestId('project-submit');
		expect(annuler.textContent?.trim()).toBe('Annuler');
		expect(annuler.compareDocumentPosition(enregistrer) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(annuler.parentElement).toBe(enregistrer.parentElement);
		expect([...(annuler.parentElement as HTMLElement).classList]).toEqual(
			expect.arrayContaining(['flex', 'justify-end']),
		);
	});

	it('Annuler ferme sans appel d’API et rend le focus à « Nouveau compte analytique »', async () => {
		const r = await ouvrir();
		await fireEvent.click(r.getByTestId('project-cancel'));
		expect(r.queryByTestId('project-form')).toBeNull();
		await waitFor(() => expect(actif()).toBe(r.getByTestId('project-new')));
		expect(createMock).not.toHaveBeenCalled();
		expect(updateMock).not.toHaveBeenCalled();
	});

	it('Échap, le focus étant dans le panneau, ferme de même, remet à zéro et rend le focus', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'brouillon');
		await fireEvent.keyDown(r.getByTestId('project-form'), { key: 'Escape' });
		expect(r.queryByTestId('project-form')).toBeNull();
		await waitFor(() => expect(actif()).toBe(r.getByTestId('project-new')));
		expect(createMock).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('project-new'));
		expect((r.getByTestId('project-code') as HTMLInputElement).value).toBe('');
	});

	it('Échap hors du panneau ne le ferme pas ; un clic ailleurs non plus', async () => {
		const r = await ouvrir([racine()]);
		await fireEvent.keyDown(document.body, { key: 'Escape' });
		await fireEvent.keyDown(r.getByTestId('projects-list'), { key: 'Escape' });
		await fireEvent.click(r.getByTestId('projects-list'));
		expect(r.queryByTestId('project-form')).not.toBeNull();
	});

	it('une autre touche que Échap ne ferme pas', async () => {
		const r = await ouvrir();
		await fireEvent.keyDown(r.getByTestId('project-form'), { key: 'Enter' });
		expect(r.queryByTestId('project-form')).not.toBeNull();
	});

	it('ouvert par Modifier : Annuler puis, séparément, Échap rendent le focus au bouton Modifier de la ligne', async () => {
		const r = await ouvrir([racine()], 'Modifier');
		const modifier = () =>
			[...r.getByTestId('project-row').querySelectorAll('button')].find(
				(b) => b.textContent?.trim() === 'Modifier',
			) as HTMLButtonElement;
		const bouton = modifier();
		await fireEvent.click(r.getByTestId('project-cancel'));
		await waitFor(() => expect(actif()).toBe(bouton));
		await fireEvent.click(bouton);
		await fireEvent.keyDown(r.getByTestId('project-form'), { key: 'Escape' });
		await waitFor(() => expect(actif()).toBe(bouton));
	});

	it('ouvert par Modifier puis remplacé par « Nouveau » : Annuler rend le focus à « Nouveau »', async () => {
		const r = await ouvrir([racine()], 'Modifier');
		await fireEvent.click(r.getByTestId('project-new'));
		expect((r.getByTestId('project-code') as HTMLInputElement).value).toBe('');
		await fireEvent.click(r.getByTestId('project-cancel'));
		await waitFor(() => expect(actif()).toBe(r.getByTestId('project-new')));
	});

	it('un refus laisse le panneau ouvert, saisie intacte ; rouvert après Annuler, sans trace', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-code', 'a'.repeat(33));
		await envoyer(r);
		expect(r.queryByTestId('project-form')).not.toBeNull();
		expect(r.champ('project-code').value).toBe('a'.repeat(33));
		await fireEvent.click(r.getByTestId('project-cancel'));
		await fireEvent.click(r.getByTestId('project-new'));
		expect(r.champ('project-code').value).toBe('');
		expect(invalides(r)).toEqual([]);
	});

	it('un enregistrement réussi (création) ferme, relit la liste, affiche le toast, focus sur « Nouveau » (Q6)', async () => {
		createMock.mockResolvedValue(racine());
		const r = await ouvrir();
		await saisir(r, 'project-code', 'X-1');
		await saisir(r, 'project-name', 'Nom');
		listMock.mockClear();
		await envoyer(r);
		await waitFor(() => expect(r.queryByTestId('project-form')).toBeNull());
		await waitFor(() => expect(listMock).toHaveBeenCalledTimes(1));
		expect(toastSuccess).toHaveBeenCalledWith('Compte analytique créé.');
		await waitFor(() => expect(actif()).toBe(r.getByTestId('project-new')));
	});

	it('Annuler pendant submitting : bouton grisé, Échap sans effet, rien n’est fermé ni envoyé de plus', async () => {
		let fin!: (v: unknown) => void;
		createMock.mockReturnValue(new Promise((res) => (fin = res)));
		const r = await ouvrir();
		await saisir(r, 'project-code', 'X-1');
		await saisir(r, 'project-name', 'Nom');
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
		const annuler = r.getByTestId('project-cancel') as HTMLButtonElement;
		expect(annuler.disabled).toBe(true);
		await fireEvent.click(annuler);
		await fireEvent.keyDown(r.getByTestId('project-form'), { key: 'Escape' });
		expect(r.queryByTestId('project-form')).not.toBeNull();
		expect(r.champ('project-code').value).toBe('X-1');
		fin(racine());
		await waitFor(() => expect(r.queryByTestId('project-form')).toBeNull());
		expect(createMock).toHaveBeenCalledTimes(1);
	});

	it('un enregistrement réussi (modification) : même fin, focus sur « Nouveau » (Q6)', async () => {
		updateMock.mockResolvedValue(racine());
		const r = await ouvrir([racine()], 'Modifier');
		await saisir(r, 'project-name', 'Nouveau nom');
		await envoyer(r);
		await waitFor(() => expect(r.queryByTestId('project-form')).toBeNull());
		expect(updateMock).toHaveBeenCalledTimes(1);
		expect(toastSuccess).toHaveBeenCalledWith('Compte analytique mis à jour.');
		await waitFor(() => expect(actif()).toBe(r.getByTestId('project-new')));
	});
});

describe('comptes analytiques — le parent est un NativeSelect (AC9)', () => {
	const liste = [
		racine(),
		racine({ id: 2, code: 'ARCH', name: 'Archivée', archived: true }),
		racine({ id: 3, code: 'SOUS', name: 'Sous-compte', parentId: 1 }),
		racine({ id: 4, code: 'AUTRE', name: 'Autre racine' }),
	];

	it('sonde positive : le <select> porte le data-slot du composant, avec son chevron', async () => {
		const r = await ouvrir(liste);
		const selects = r.container.querySelectorAll('select');
		expect(selects.length).toBe(1);
		expect(selects[0].getAttribute('data-slot')).toBe('native-select');
		expect(selects[0].parentElement?.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
		expect(selects[0]).toBe(r.getByTestId('project-parent'));
	});

	it('option « Aucun » ; exclut les sous-comptes et les archivés', async () => {
		const r = await ouvrir(liste);
		const options = [...r.champ('project-parent').querySelectorAll('option')].map((o) => o.textContent?.trim());
		expect(options).toEqual(['— Aucun (compte analytique racine)', 'RENOV — Rénovation', 'AUTRE — Autre racine']);
	});

	it('exclut le compte modifié', async () => {
		const r = await ouvrir(liste, 'Modifier');
		const options = [...r.champ('project-parent').querySelectorAll('option')].map((o) => o.textContent?.trim());
		expect(options.join('|')).not.toContain('RENOV');
	});

	it('le parent choisi est envoyé en nombre ; « Aucun » en null', async () => {
		createMock.mockResolvedValue(racine());
		const r = await ouvrir(liste);
		await saisir(r, 'project-code', 'X');
		await saisir(r, 'project-name', 'Y');
		await fireEvent.change(r.champ('project-parent'), { target: { value: '4' } });
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
		expect(createMock.mock.calls[0][0].parentId).toBe(4);
	});
});

describe('comptes analytiques — les champs (AC10, AC12)', () => {
	it('Description, Parent, Début et Fin portent « (facultatif) » ; Code et Nom non', async () => {
		const r = await ouvrir();
		const libelle = (t: string) => {
			const id = r.getByTestId(t).id;
			return r.container.querySelector(`label[for="${id}"]`)?.textContent?.replace(/\s+/g, ' ').trim();
		};
		expect(libelle('project-code')).toBe('Code');
		expect(libelle('project-name')).toBe('Nom');
		expect(libelle('project-description')).toBe('Description (facultatif)');
		expect(libelle('project-parent')).toBe('Compte analytique parent (facultatif)');
		expect(libelle('project-start')).toBe('Début (facultatif)');
		expect(libelle('project-end')).toBe('Fin (facultatif)');
	});

	it('Code et Nom sont aria-required, sans attribut required natif ; le formulaire n’est pas novalidate', async () => {
		const r = await ouvrir();
		for (const t of ['project-code', 'project-name']) {
			expect(r.getByTestId(t).getAttribute('aria-required')).toBe('true');
			expect(r.getByTestId(t).hasAttribute('required')).toBe(false);
		}
		expect(r.getByTestId('project-form').hasAttribute('novalidate')).toBe(false);
		expect(r.getByTestId('project-description').hasAttribute('aria-required')).toBe(false);
	});

	it('l’aide permanente sous Code et Nom est reliée par aria-describedby', async () => {
		const r = await ouvrir();
		const aide = (t: string) => document.getElementById(r.champ(t).getAttribute('aria-describedby') ?? '')?.textContent;
		expect(aide('project-code')).toBe('32 caractères au plus.');
		expect(aide('project-name')).toBe('150 caractères au plus.');
	});

	it('plus aucun <input> ni <select> brut, plus de <label> enveloppant (hors la case des archivés)', async () => {
		const r = await ouvrir();
		const form = r.getByTestId('project-form');
		for (const el of form.querySelectorAll('input, select')) expect(el.hasAttribute('data-slot')).toBe(true);
		for (const l of form.querySelectorAll('label')) expect(l.querySelector('input, select')).toBeNull();
		const bruts = [...r.container.querySelectorAll('input:not([data-slot]), select:not([data-slot])')];
		expect(bruts.map((b) => (b as HTMLInputElement).type)).toEqual(['checkbox']);
	});

	it('AC12 — en allemand : erreurs, mention et aides lues au catalogue, focus sur Code', async () => {
		catalogue.messages = {
			'projects-err-code': 'Der Code des analytischen Kontos ist erforderlich.',
			'projects-err-name': 'Der Name des analytischen Kontos ist erforderlich.',
			'projects-err-code-too-long': 'Der Code des analytischen Kontos überschreitet 32 Zeichen.',
			'projects-help-code': 'Höchstens 32 Zeichen.',
			'common-optional': '(optional)',
			'projects-field-description': 'Beschreibung',
			'common-cancel': 'Abbrechen',
		};
		const r = await ouvrir();
		await envoyer(r);
		expect(erreurDe(r, 'project-code')).toBe('Der Code des analytischen Kontos ist erforderlich.');
		expect(erreurDe(r, 'project-name')).toBe('Der Name des analytischen Kontos ist erforderlich.');
		await waitFor(() => expect(actif()).toBe(r.champ('project-code')));
		const id = r.champ('project-description').id;
		expect(r.container.querySelector(`label[for="${id}"]`)?.textContent?.replace(/\s+/g, ' ').trim()).toBe(
			'Beschreibung (optional)',
		);
		await saisir(r, 'project-code', 'c'.repeat(33));
		await fireEvent.blur(r.champ('project-code'));
		expect(erreurDe(r, 'project-code')).toBe('Der Code des analytischen Kontos überschreitet 32 Zeichen.');
		expect(r.getByTestId('project-cancel').textContent?.trim()).toBe('Abbrechen');
	});
});

describe('comptes analytiques — le clic sur le pied ne fait pas bouger le pied (FO3)', () => {
	it.each(['project-submit', 'project-cancel'])(
		'%s : mousedown est annulé, le champ en cours n’est pas « quitté » avant le clic',
		async (testid) => {
			const r = await ouvrir();
			await envoyer(r); // signale Code et Nom
			await saisir(r, 'project-code', 'X-1');
			r.champ('project-code').focus();
			// `fireEvent` rend false quand le gestionnaire a appelé `preventDefault()`.
			expect(await fireEvent.mouseDown(r.getByTestId(testid))).toBe(false);
			expect(invalides(r)).toEqual(['project-code', 'project-name']); // Code n'a pas été revalidé
		},
	);
});

// ---------------------------------------------------------------------------------------------
// Story 98-6 (#1978) — Début et Fin sont des `DateInput` à la forme suisse.
// ---------------------------------------------------------------------------------------------

describe('comptes analytiques — les dates à la forme suisse (98-6)', () => {
	const FORMAT = 'Saisissez une date au format 04.12.2026.';
	const POSTERIEURE = 'La date de début est postérieure à la date de fin.';
	const daté = () => racine({ startDate: '2026-06-01', endDate: '2026-12-31' });
	const rouvrir = async (r: Rendu, testid: 'project-new' | 'project-edit') => {
		const b = testid === 'project-new' ? r.getByTestId(testid) : r.getAllByTestId(testid)[0];
		await fireEvent.click(b);
	};
	const texteDe = (r: Rendu, t: string) => (r.getByTestId(t) as HTMLInputElement).value;
	const remplir = async (r: Rendu) => {
		await saisir(r, 'project-code', 'X-1');
		await saisir(r, 'project-name', 'Nom');
	};

	it('« Modifier » sur un compte daté affiche 04.12.2026', async () => {
		const r = await ouvrir([racine({ startDate: '2026-12-04', endDate: '2026-12-31' })], 'Modifier');
		expect(texteDe(r, 'project-start')).toBe('04.12.2026');
		expect(texteDe(r, 'project-end')).toBe('31.12.2026');
		expect(r.champ('project-start').type).toBe('text');
	});

	it('texte illisible dans Début : message sous Début, aria-invalid, rien n’est envoyé', async () => {
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', '4.12.26');
		await envoyer(r);
		expect(erreurDe(r, 'project-start')).toBe(FORMAT);
		expect(invalides(r)).toEqual(['project-start']);
		expect(createMock).not.toHaveBeenCalled();
		await waitFor(() => expect(actif()).toBe(r.champ('project-start')));
	});

	it('Début et Fin illisibles ensemble : deux messages, focus sur Début', async () => {
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', 'abc');
		await saisir(r, 'project-end', '4.12');
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-start', 'project-end']);
		expect(erreurDe(r, 'project-end')).toBe(FORMAT);
		await waitFor(() => expect(actif()).toBe(r.champ('project-start')));
	});

	it('Début valide et Fin illisible : le message de format sous Fin, pas « postérieure »', async () => {
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', '31.12.2026');
		await saisir(r, 'project-end', 'x');
		await envoyer(r);
		expect(erreurDe(r, 'project-end')).toBe(FORMAT);
		expect(r.queryByText(POSTERIEURE)).toBeNull();
	});

	it('Début après Fin, deux dates lisibles : le message existant sous Fin', async () => {
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', '31.12.2026');
		await saisir(r, 'project-end', '1.1.2026');
		await envoyer(r);
		expect(erreurDe(r, 'project-end')).toBe(POSTERIEURE);
	});

	it('une date tapée puis un clic direct sur Enregistrer, sans blur : la date part (C-6)', async () => {
		createMock.mockResolvedValue(racine());
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', '4.12.2026');
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
		expect(createMock.mock.calls[0][0]).toMatchObject({ startDate: '2026-12-04', endDate: null });
	});

	it('un texte illisible quitté, envoi non tenté : ni aria-invalid ni message (C-4)', async () => {
		const r = await ouvrir();
		await saisir(r, 'project-start', '4.12.26');
		await fireEvent.blur(r.champ('project-start'));
		expect(invalides(r)).toEqual([]);
		expect(erreurDe(r, 'project-start')).toBeNull();
		expect(r.queryByText(FORMAT)).toBeNull();
	});

	it('Début illisible puis corrigé et quitté : le message sous Début disparaît (revalider)', async () => {
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', '4.12.26');
		await envoyer(r);
		expect(erreurDe(r, 'project-start')).toBe(FORMAT);
		await saisir(r, 'project-start', '4.12.2026');
		await fireEvent.blur(r.champ('project-start'));
		expect(erreurDe(r, 'project-start')).toBeNull();
		expect(invalides(r)).toEqual([]);
	});

	it('Début illisible avec une ancienne valeur gardée : le format sous Début, pas « postérieure » sous Fin', async () => {
		const r = await ouvrir([racine({ startDate: '2026-06-01', endDate: '2026-03-01' })], 'Modifier');
		await saisir(r, 'project-start', 'n’importe quoi');
		await envoyer(r);
		expect(erreurDe(r, 'project-start')).toBe(FORMAT);
		expect(r.queryByText(POSTERIEURE)).toBeNull();
		expect(updateMock).not.toHaveBeenCalled();
	});

	it('« Nouveau » après un texte illisible (panneau resté ouvert) : champs vides, sans erreur, l’envoi ne bloque pas', async () => {
		createMock.mockResolvedValue(racine());
		const r = await ouvrir();
		await remplir(r);
		await saisir(r, 'project-start', 'abc');
		await envoyer(r);
		expect(invalides(r)).toEqual(['project-start']);
		await rouvrir(r, 'project-new');
		expect(texteDe(r, 'project-start')).toBe('');
		expect(invalides(r)).toEqual([]);
		await remplir(r);
		await envoyer(r);
		await waitFor(() => expect(createMock).toHaveBeenCalledTimes(1));
	});

	it('« Modifier » après un texte illisible : l’envoi suivant ne bloque pas sur le format (M19)', async () => {
		updateMock.mockResolvedValue(racine());
		const r = await ouvrir([daté()]);
		await remplir(r);
		await saisir(r, 'project-start', 'abc');
		await fireEvent.blur(r.champ('project-start'));
		await rouvrir(r, 'project-edit');
		await envoyer(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
		expect(r.queryByText(FORMAT)).toBeNull();
	});

	it('« Modifier » sur le même projet après un texte illisible : le champ montre la date enregistrée, l’envoi la garde (M14)', async () => {
		updateMock.mockResolvedValue(racine());
		const r = await ouvrir([daté()], 'Modifier');
		await saisir(r, 'project-start', 'abc');
		await fireEvent.blur(r.champ('project-start'));
		await rouvrir(r, 'project-edit');
		expect(texteDe(r, 'project-start')).toBe('01.06.2026');
		await envoyer(r);
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
		expect(updateMock.mock.calls[0][1]).toMatchObject({ startDate: '2026-06-01', endDate: '2026-12-31' });
	});

	it('« Modifier » sur un compte sans date après un texte illisible : le champ repart vide (M14)', async () => {
		const r = await ouvrir([racine()], 'Modifier');
		await saisir(r, 'project-start', 'abc');
		await fireEvent.blur(r.champ('project-start'));
		await rouvrir(r, 'project-edit');
		expect(texteDe(r, 'project-start')).toBe('');
	});

	it('« Annuler » puis réouverture : les champs repartent de la date enregistrée', async () => {
		const r = await ouvrir([daté()], 'Modifier');
		await saisir(r, 'project-start', '5.5.2026');
		await fireEvent.blur(r.champ('project-start'));
		await fireEvent.click(r.getByTestId('project-cancel'));
		await waitFor(() => expect(r.queryByTestId('project-form')).toBeNull());
		await rouvrir(r, 'project-edit');
		await r.findByTestId('project-form');
		expect(texteDe(r, 'project-start')).toBe('01.06.2026');
	});

	it('l’indication du champ vient du catalogue (allemand)', async () => {
		catalogue.messages = { 'date-input-placeholder': 'TT.MM.JJJJ', 'common-err-date-format': 'Geben Sie ein Datum im Format 04.12.2026 ein.' };
		const r = await ouvrir();
		expect(r.champ('project-start').getAttribute('placeholder')).toBe('TT.MM.JJJJ');
		await remplir(r);
		await saisir(r, 'project-start', 'x');
		await envoyer(r);
		expect(erreurDe(r, 'project-start')).toBe('Geben Sie ein Datum im Format 04.12.2026 ein.');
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
		['409 RESOURCE_CONFLICT', { code: 'RESOURCE_CONFLICT', status: 409, message: 'Code déjà pris' }, 'Code déjà pris', 'champ-code'],
		['400 VALIDATION_ERROR', { code: 'VALIDATION_ERROR', status: 400, message: 'Dates invalides' }, 'Dates invalides', 'form-error'],
		['500', { code: 'INTERNAL', status: 500, message: 'Panne serveur' }, 'Panne serveur', 'form-error'],
		['panne réseau', new Error('x'), 'Enregistrement impossible.', 'form-error'],
	])('AC8 — les autres refus ne relisent pas (%s)', async (_n, err, texte, ou) => {
		const r = await openEdit([ROOT, CHILD]);
		await setName(r, 'Mien');
		updateMock.mockRejectedValueOnce(err);
		await save(r);
		// Un doublon de code (409 RESOURCE_CONFLICT) se montre sous le champ Code (98-5), les autres
		// refus en tête du panneau (`project-form-error`) : l'assertion porte sur l'élément attendu.
		if (ou === 'champ-code') {
			await waitFor(() => {
				const ids = (r.getByTestId('project-code').getAttribute('aria-describedby') ?? '').split(' ').filter((i) => i.endsWith('-error'));
				expect(document.getElementById(ids[0] ?? '')?.textContent?.trim()).toBe(texte);
			});
		} else {
			await waitFor(() => expect(r.getByTestId('project-form-error').textContent).toContain(texte));
		}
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
		// Un refus qui n'est pas un conflit de version et qui s'affiche en tête du panneau (le doublon de
		// code se montre sous le champ depuis la 98-5 : fusion de l'Epic 106 dans release/2026-12-18).
		updateMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'Doublon' });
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
		// Un refus qui n'est pas un conflit de version et qui s'affiche en tête du panneau (le doublon de
		// code se montre sous le champ depuis la 98-5 : fusion de l'Epic 106 dans release/2026-12-18).
		updateMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'Doublon' });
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
	// Fusion de l'Epic 106 dans release/2026-12-18 : les champs de date de cette page sont des
	// `DateInput` (98-6), non plus des `<input type="date">` : ni `min` ni `max`. La borne de la 106-6
	// (année de 1000 à 9999) y est tenue par la lecture du champ (année sur quatre chiffres, premier
	// chiffre jamais zéro) ; les tests ci-dessous l'éprouvent sur ce champ.
	it.each(['project-start', 'project-end'])(
		'AC6/AC9 — %s : un champ texte facultatif, sans calendrier du navigateur',
		async (testid) => {
			const r = await openEdit([ROOT]);
			const champ = await r.findByTestId(testid);
			expect(champ.tagName).toBe('INPUT');
			expect(champ.getAttribute('type')).not.toBe('date');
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

	// Revue P1 (M-1), transposée au `DateInput` : une année 0026 est refusée par le champ, aucun
	// envoi ; puis une année valide part, le même clic.
	it.each(['project-start', 'project-end'])('M-1 — %s : une année 0026 est refusée, aucun envoi', async (testid) => {
		const r = await openEdit([ROOT]);
		const champ = (await r.findByTestId(testid)) as HTMLInputElement;
		updateMock.mockResolvedValue(undefined);
		listMock.mockResolvedValue([ROOT]);
		const envoyer = () => (r.getByTestId('project-submit') as HTMLButtonElement).click();

		await fireEvent.input(champ, { target: { value: '01.01.0026' } });
		envoyer();
		await new Promise((res) => setTimeout(res, 20));
		expect(updateMock).not.toHaveBeenCalled();

		await fireEvent.input(champ, { target: { value: '30.06.2026' } });
		envoyer();
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
	});
});
