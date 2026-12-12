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
const createMock = vi.fn();
const updateMock = vi.fn();
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: (a: boolean) => listMock(a),
	createProject: (...a: unknown[]) => createMock(...a),
	updateProject: (...a: unknown[]) => updateMock(...a),
	archiveProject: vi.fn(),
	unarchiveProject: vi.fn(),
}));

import Page from './+page.svelte';

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	catalogue.messages = {};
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
