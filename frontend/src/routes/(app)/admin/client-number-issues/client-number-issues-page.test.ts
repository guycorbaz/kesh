/**
 * Story 106-1 (#2049, AC10 et AC13) — la page de liste des numéros de client à
 * corriger et la garde de rôle de son `load`.
 *
 * Le nom n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
 */
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';

const { auth } = vi.hoisted(() => ({
	auth: { currentUser: { role: 'Admin' } as { role: string } | null },
}));
vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
const fetchMock = vi.fn();
vi.mock('$lib/features/contacts/client-number-issues.api', async (importOriginal) => {
	const original = await importOriginal<typeof import('$lib/features/contacts/client-number-issues.api')>();
	return { ...original, fetchClientNumberIssues: () => fetchMock() };
});

import Page from './+page.svelte';
import { load } from './+page.ts';
import { setClientNumberIssuesState } from '$lib/features/contacts/client-number-issues.svelte';

beforeEach(() => {
	auth.currentUser = { role: 'Admin' };
	setClientNumberIssuesState(null);
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

const AVEC_FICHES = {
	count: 3,
	collisions: [
		{
			canonical: 'cli-1',
			contacts: [
				{ id: 11, clientNumber: 'CLI-1' },
				{ id: 12, clientNumber: 'cli 1/ü' },
			],
		},
	],
	overlong: [{ contactId: 13, clientNumber: 'ﬁ'.repeat(50), canonicalChars: 100 }],
};

describe('page « Numéros de client à corriger » — Story 106-1', () => {
	it('liste vide : l’EmptyState, ni table ni h1 à la main', async () => {
		fetchMock.mockResolvedValue({ count: 0, collisions: [], overlong: [] });
		const { findByTestId, container } = render(Page);
		const vide = await findByTestId('client-number-issues-empty');
		expect(vide.textContent).toContain('Aucun numéro de client à corriger');
		expect(container.querySelector('table')).toBeNull();
	});

	it('avec des fiches : numéro en première colonne, en lien ; motif en deuxième', async () => {
		fetchMock.mockResolvedValue(AVEC_FICHES);
		const { findByTestId, container } = render(Page);
		await findByTestId('client-number-issues-table');
		const lignes = container.querySelectorAll('tbody tr');
		expect(lignes.length).toBe(3);
		const premiere = lignes[0].querySelectorAll('td');
		const lien = premiere[0].querySelector('a')!;
		expect(lien.getAttribute('data-testid')).toBe('client-number-issues-link-11');
		expect(lien.getAttribute('href')).toBe('/contacts?search=CLI-1');
		expect(premiere[1].textContent).toContain('En collision avec : cli 1/ü');
		// M16 : l'adresse du renvoi encode le numéro.
		expect(
			lignes[1].querySelector('a')!.getAttribute('href'),
		).toBe('/contacts?search=cli%201%2F%C3%BC');
		expect(lignes[2].querySelectorAll('td')[1].textContent).toContain('Trop long : 100 caractères');
		expect(container.querySelectorAll('h1').length).toBe(1);
		expect(container.querySelector('header h1')).not.toBeNull();
	});

	it('chargement puis erreur de lecture', async () => {
		let echouer!: () => void;
		fetchMock.mockImplementation(() => new Promise((_r, rej) => (echouer = () => rej(new Error('x')))));
		const { findByTestId, queryByTestId } = render(Page);
		expect(await findByTestId('client-number-issues-loading')).toBeTruthy();
		echouer();
		expect((await findByTestId('client-number-issues-error')).textContent).toContain('n’ont pas pu être lus');
		expect(queryByTestId('client-number-issues-loading')).toBeNull();
	});

	it('pose le titre d’onglet', async () => {
		fetchMock.mockResolvedValue({ count: 0, collisions: [], overlong: [] });
		render(Page);
		await waitFor(() => expect(document.title).toContain('Numéros de client à corriger'));
	});
});

describe('garde de rôle du load — Story 106-1 (AC13, M12)', () => {
	it.each(['Comptable', 'Consultation'])('%s est renvoyé à /contacts', (role) => {
		auth.currentUser = { role };
		try {
			load();
			expect.unreachable('une redirection était attendue');
		} catch (e) {
			expect((e as { status: number; location: string }).status).toBe(302);
			expect((e as { location: string }).location).toBe('/contacts');
		}
	});

	it('l’Administrateur n’est pas renvoyé', () => {
		auth.currentUser = { role: 'Admin' };
		expect(() => load()).not.toThrow();
	});
});
