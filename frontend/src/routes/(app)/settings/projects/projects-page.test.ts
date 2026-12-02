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
