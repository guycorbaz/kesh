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
import { render, cleanup, fireEvent } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
const listMock = vi.fn();
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: (a: boolean) => listMock(a),
	createProject: vi.fn(),
	updateProject: vi.fn(),
	archiveProject: vi.fn(),
	unarchiveProject: vi.fn(),
}));

import Page from './+page.svelte';

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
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
