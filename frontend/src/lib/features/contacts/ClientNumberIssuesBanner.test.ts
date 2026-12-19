// Story 106-1 (#2049, AC10) — le bandeau des numéros de client à corriger :
// Administrateur seulement, visible quand `count > 0`, qui dit le nombre de
// fiches et que les sauvegardes ne pourront pas être restaurées tant qu'elles
// ne sont pas corrigées ; un premier échec de lecture n'affiche rien, un échec
// ultérieur garde le dernier état lu.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';

const { auth } = vi.hoisted(() => ({
	auth: { currentUser: { role: 'Admin' } as { role: string } | null },
}));

vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
vi.mock('./client-number-issues.api', async (importOriginal) => {
	const original = await importOriginal<typeof import('./client-number-issues.api')>();
	return { ...original, fetchClientNumberIssues: vi.fn() };
});
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import * as api from './client-number-issues.api';
import type { ClientNumberIssues } from './client-number-issues.api';
import {
	refreshClientNumberIssuesState,
	setClientNumberIssuesState,
} from './client-number-issues.svelte';
import ClientNumberIssuesBanner from './ClientNumberIssuesBanner.svelte';

const fetchMock = vi.mocked(api.fetchClientNumberIssues);

function issues(count: number): ClientNumberIssues {
	return {
		count,
		collisions: count
			? [
					{
						canonical: 'cli-1',
						contacts: Array.from({ length: count }, (_, i) => ({ id: i + 1, clientNumber: `CLI-${i}` })),
					},
				]
			: [],
		overlong: [],
	};
}

async function afficher(s: ClientNumberIssues | Error) {
	if (s instanceof Error) fetchMock.mockRejectedValue(s);
	else fetchMock.mockResolvedValue(s);
	const r = render(ClientNumberIssuesBanner);
	if (auth.currentUser?.role === 'Admin') await waitFor(() => expect(fetchMock).toHaveBeenCalled());
	await Promise.resolve();
	return r;
}

describe('ClientNumberIssuesBanner — Story 106-1', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		auth.currentUser = { role: 'Admin' };
		setClientNumberIssuesState(null);
	});

	it('Administrateur, count > 0 : visible, role="status", dit le nombre et les sauvegardes', async () => {
		await afficher(issues(2));
		const bandeau = await screen.findByTestId('client-number-issues-banner');
		expect(bandeau.getAttribute('role')).toBe('status');
		expect(bandeau.textContent).toContain('2 fiches de client ont un numéro à corriger');
		expect(bandeau.textContent).toContain(
			'les sauvegardes de l\'installation ne pourront pas être restaurées',
		);
		expect(screen.getByTestId('client-number-issues-banner-link').getAttribute('href')).toBe(
			'/admin/client-number-issues',
		);
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('une seule fiche : le singulier', async () => {
		await afficher(issues(1));
		const bandeau = await screen.findByTestId('client-number-issues-banner');
		expect(bandeau.textContent).toContain('1 fiche de client a un numéro à corriger');
	});

	it('count = 0 : absent', async () => {
		await afficher(issues(0));
		expect(screen.queryByTestId('client-number-issues-banner')).toBeNull();
	});

	it('Comptable : absent, et l’état n’est pas lu (M14)', async () => {
		auth.currentUser = { role: 'Comptable' };
		await afficher(issues(2));
		expect(screen.queryByTestId('client-number-issues-banner')).toBeNull();
		expect(fetchMock).not.toHaveBeenCalled();
	});

	it('première lecture en échec : aucun bandeau', async () => {
		await afficher(new Error('réseau'));
		expect(screen.queryByTestId('client-number-issues-banner')).toBeNull();
	});

	it('échec ultérieur : garde le dernier état lu (M15)', async () => {
		await afficher(issues(2));
		expect(await screen.findByTestId('client-number-issues-banner')).toBeTruthy();
		fetchMock.mockRejectedValue(new Error('réseau'));
		await refreshClientNumberIssuesState();
		await Promise.resolve();
		expect(screen.getByTestId('client-number-issues-banner')).toBeTruthy();
	});

	it('une lecture réussie à zéro l’éteint', async () => {
		await afficher(issues(2));
		expect(await screen.findByTestId('client-number-issues-banner')).toBeTruthy();
		fetchMock.mockResolvedValue(issues(0));
		await refreshClientNumberIssuesState();
		await waitFor(() => expect(screen.queryByTestId('client-number-issues-banner')).toBeNull());
	});
});
