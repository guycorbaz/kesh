// Story 113-1 (#2072, AC6) — l'assistant vu par un non-administrateur : un écran unique,
// neutre, sans bouton d'étape ni lien de restauration, avec la déconnexion.
// Mutation : passer `isAdmin: true` en dur dans `+page.svelte` fait rougir les cas
// Comptable et Consultation.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';

const { auth } = vi.hoisted(() => ({
	auth: {
		currentUser: { role: 'Admin' } as { role: string } | null,
		isAuthenticated: true,
		logout: vi.fn(() => Promise.resolve()),
	},
}));

vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
vi.mock('$lib/features/onboarding/onboarding.api', () => ({
	fetchState: vi.fn(),
	setLanguage: vi.fn(),
	setMode: vi.fn(),
	seedDemo: vi.fn(),
	resetDemo: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn().mockResolvedValue([]),
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
	loadI18nMessages: vi.fn(),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import * as api from '$lib/features/onboarding/onboarding.api';
import { onboardingState } from '$lib/features/onboarding/onboarding.svelte';
import Page from './+page.svelte';

async function atStep(stepCompleted: number, isDemo = false) {
	vi.mocked(api.fetchState).mockResolvedValue({
		stepCompleted,
		isDemo,
		uiMode: null,
		isStub: false,
	});
	await onboardingState.fetchState();
}

describe('assistant — écran neutre du non-administrateur (Story 113-1)', () => {
	beforeEach(() => {
		auth.currentUser = { role: 'Admin' };
		auth.logout.mockClear();
	});

	for (const role of ['Comptable', 'Consultation']) {
		for (const step of [0, 2, 3, 6]) {
			it(`${role}, étape ${step} : écran neutre, aucun bouton d'étape`, async () => {
				auth.currentUser = { role };
				await atStep(step);
				const { container, unmount } = render(Page);
				const ecran = screen.getByTestId('onboarding-screen-admin-only');
				expect(ecran.textContent).toContain('Configuration en attente');
				expect(ecran.textContent).toContain(
					"La configuration n'est pas terminée. Seul un administrateur peut la terminer : adressez-vous à lui."
				);
				// Le seul bouton de la page est la déconnexion.
				const boutons = Array.from(container.querySelectorAll('button'));
				expect(boutons.map((b) => b.getAttribute('data-testid'))).toEqual([
					'onboarding-admin-only-logout',
				]);
				expect(screen.queryByTestId('onboarding-restore-link')).toBeNull();
				unmount();
			});
		}
	}

	it('Comptable : le bouton « Se déconnecter » déconnecte', async () => {
		auth.currentUser = { role: 'Comptable' };
		await atStep(0);
		const replace = vi.fn();
		vi.stubGlobal('location', { ...window.location, replace });
		const { unmount } = render(Page);
		const bouton = screen.getByTestId('onboarding-admin-only-logout');
		expect(bouton.textContent).toContain('Se déconnecter');
		await fireEvent.click(bouton);
		await vi.waitFor(() => expect(replace).toHaveBeenCalledWith('/login'));
		expect(auth.logout).toHaveBeenCalledTimes(1);
		vi.unstubAllGlobals();
		unmount();
	});

	it('Administrateur, étape 0 : écran de la langue, pas d’écran neutre', async () => {
		await atStep(0);
		const { unmount } = render(Page);
		expect(screen.getByTestId('onboarding-screen-0')).toBeTruthy();
		expect(screen.queryByTestId('onboarding-screen-admin-only')).toBeNull();
		unmount();
	});

	it('Consultation, démonstration prête : écran inchangé', async () => {
		auth.currentUser = { role: 'Consultation' };
		await atStep(3, true);
		const { unmount } = render(Page);
		expect(screen.getByTestId('onboarding-screen-demo-ready')).toBeTruthy();
		expect(screen.queryByTestId('onboarding-screen-admin-only')).toBeNull();
		unmount();
	});
});
