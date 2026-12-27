// Story v0172-session (0.17.3, #876, AC-9 et AC-6) — la page de connexion :
// le message de fin de session pour inactivité, et la connexion qui transmet
// les champs d'inactivité à `authState.login`. Le nom du fichier n'est pas
// `+page.test.ts` : SvelteKit réserve le préfixe `+`.
//
// ⚠️ Ce test établit le texte FRANÇAIS, non une traduction : sur `/login`, les
// messages i18n ne sont pas chargés (endpoint authentifié).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { readable } from 'svelte/store';

let url = new URL('http://localhost/login');
vi.mock('$app/stores', () => ({
	page: { subscribe: (fn: (v: unknown) => void) => readable({ url }).subscribe(fn) },
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
const postMock = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: { post: (...a: unknown[]) => postMock(...a) },
	isApiError: () => false,
}));
const loginMock = vi.fn();
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { login: (...a: unknown[]) => loginMock(...a) },
}));

import { goto } from '$app/navigation';
import Page from './+page.svelte';
import { featureFlags } from '$lib/shared/utils/feature-flags.svelte';

function at(search: string) {
	url = new URL(`http://localhost/login${search}`);
}

describe('page de connexion — fin de session (Story v0172-session, AC-9)', () => {
	beforeEach(() => vi.clearAllMocks());

	it('?reason=idle&minutes=60 ⇒ « Session fermée après 60 minutes d’inactivité. »', () => {
		at('?reason=idle&minutes=60');
		const { getByTestId, queryByText } = render(Page);
		expect(getByTestId('login-session-idle').textContent?.trim()).toBe(
			"Session fermée après 60 minutes d'inactivité.",
		);
		expect(queryByText('Votre session a expiré. Veuillez vous reconnecter.')).toBeNull();
	});

	it('?reason=idle&minutes=x ⇒ le message de session expirée', () => {
		at('?reason=idle&minutes=x');
		const { queryByTestId, getByText } = render(Page);
		expect(queryByTestId('login-session-idle')).toBeNull();
		expect(getByText('Votre session a expiré. Veuillez vous reconnecter.')).toBeTruthy();
	});

	// Revue de code P1 (N-B4/N-A9/N-E6) — bornes 1 à 1440, et le singulier.
	it('?reason=idle&minutes=1 ⇒ « 1 minute », au singulier', () => {
		at('?reason=idle&minutes=1');
		const { getByTestId } = render(Page);
		expect(getByTestId('login-session-idle').textContent?.trim()).toBe(
			"Session fermée après 1 minute d'inactivité.",
		);
	});
	it('?reason=idle&minutes=1440 ⇒ la borne haute s’affiche', () => {
		at('?reason=idle&minutes=1440');
		const { getByTestId } = render(Page);
		expect(getByTestId('login-session-idle').textContent?.trim()).toBe(
			"Session fermée après 1440 minutes d'inactivité.",
		);
	});
	for (const hors of ['0', '00', '1441', '99999999999999999999', '1.5', '']) {
		it(`?reason=idle&minutes=${hors} ⇒ hors bornes : le message de session expirée`, () => {
			at(`?reason=idle&minutes=${hors}`);
			const { queryByTestId, getByText } = render(Page);
			expect(queryByTestId('login-session-idle')).toBeNull();
			expect(getByText('Votre session a expiré. Veuillez vous reconnecter.')).toBeTruthy();
		});
	}

	it('?reason=session_expired ⇒ inchangé', () => {
		at('?reason=session_expired');
		const { queryByTestId, getByText } = render(Page);
		expect(queryByTestId('login-session-idle')).toBeNull();
		expect(getByText('Votre session a expiré. Veuillez vous reconnecter.')).toBeTruthy();
	});

	it('la connexion transmet idleTimeoutMinutes et idleExpiresIn à authState.login', async () => {
		at('');
		postMock.mockResolvedValue({
			accessToken: 'a',
			expiresIn: 900,
			userId: 3,
			username: 'alice',
			role: 'Admin',
			idleTimeoutMinutes: 60,
			idleExpiresIn: 3600,
		});
		const { container } = render(Page);
		await fireEvent.input(container.querySelector('#username') as HTMLInputElement, {
			target: { value: 'alice' },
		});
		await fireEvent.input(container.querySelector('#password') as HTMLInputElement, {
			target: { value: 'secret-password' },
		});
		await fireEvent.submit(container.querySelector('form') as HTMLFormElement);
		await vi.waitFor(() => expect(loginMock).toHaveBeenCalled());
		expect(loginMock).toHaveBeenCalledWith({
			userId: '3',
			username: 'alice',
			role: 'Admin',
			expiresIn: 900,
			idleTimeoutMinutes: 60,
			idleExpiresIn: 3600,
		});
	});
});

// Story 2067b (#2073, AC 1, AC 3, AC 4) — la case « Rester connecté sur cet appareil ».
describe('page de connexion — case « Rester connecté sur cet appareil » (Story 2067b)', () => {
	const REPONSE = {
		accessToken: 'a',
		expiresIn: 900,
		userId: 3,
		username: 'alice',
		role: 'Admin',
		idleTimeoutMinutes: 60,
	};

	beforeEach(() => {
		vi.clearAllMocks();
		at('');
		featureFlags.setRememberDeviceEnabled(true);
	});
	afterEach(() => featureFlags.setRememberDeviceEnabled(false));

	async function seConnecter(container: HTMLElement) {
		await fireEvent.input(container.querySelector('#username') as HTMLInputElement, {
			target: { value: 'alice' },
		});
		await fireEvent.input(container.querySelector('#password') as HTMLInputElement, {
			target: { value: 'secret-password' },
		});
		await fireEvent.submit(container.querySelector('form') as HTMLFormElement);
		await vi.waitFor(() => expect(loginMock).toHaveBeenCalled());
	}

	it('fonction coupée (drapeau faux) ⇒ case et phrase absentes', () => {
		featureFlags.setRememberDeviceEnabled(false);
		const { queryByTestId } = render(Page);
		expect(queryByTestId('login-remember-device')).toBeNull();
		expect(queryByTestId('login-remember-device-hint')).toBeNull();
	});

	it('fonction activée ⇒ case présente, décochée, avec son libellé et sa phrase', () => {
		const { getByTestId, getByLabelText } = render(Page);
		const caseACocher = getByTestId('login-remember-device') as HTMLInputElement;
		expect(caseACocher.type).toBe('checkbox');
		expect(caseACocher.checked).toBe(false);
		expect(getByLabelText('Rester connecté sur cet appareil')).toBe(caseACocher);
		expect(getByTestId('login-remember-device-hint').textContent?.trim()).toBe(
			"Seulement sur un appareil que vous êtes seul à utiliser. La session prend fin après la durée maximale réglée par l'administrateur.",
		);
	});

	it('décochée à chaque affichage, même après un affichage où elle était cochée', async () => {
		const premier = render(Page);
		await fireEvent.click(premier.getByTestId('login-remember-device'));
		expect((premier.getByTestId('login-remember-device') as HTMLInputElement).checked).toBe(true);
		premier.unmount();
		const second = render(Page);
		expect((second.getByTestId('login-remember-device') as HTMLInputElement).checked).toBe(false);
	});

	it('non cochée ⇒ le corps du login porte rememberDevice: false', async () => {
		postMock.mockResolvedValue({ ...REPONSE, rememberDevice: false });
		const { container } = render(Page);
		await seConnecter(container);
		expect(postMock).toHaveBeenCalledWith('/api/v1/auth/login', {
			username: 'alice',
			password: 'secret-password',
			rememberDevice: false,
		});
		expect(loginMock.mock.calls[0][0].rememberDevice).toBe(false);
	});

	it('cochée ⇒ le corps porte rememberDevice: true, et la réponse du serveur passe à authState.login', async () => {
		postMock.mockResolvedValue({ ...REPONSE, idleExpiresIn: 2_592_000, rememberDevice: true });
		const { container, getByTestId } = render(Page);
		await fireEvent.click(getByTestId('login-remember-device'));
		await seConnecter(container);
		expect(postMock).toHaveBeenCalledWith('/api/v1/auth/login', {
			username: 'alice',
			password: 'secret-password',
			rememberDevice: true,
		});
		expect(loginMock.mock.calls[0][0].rememberDevice).toBe(true);
	});

	it('cochée mais fonction coupée au serveur (R-2) ⇒ authState suit la réponse, non la case', async () => {
		postMock.mockResolvedValue({ ...REPONSE, rememberDevice: false });
		const { container, getByTestId } = render(Page);
		await fireEvent.click(getByTestId('login-remember-device'));
		await seConnecter(container);
		expect(postMock.mock.calls[0][1].rememberDevice).toBe(true);
		expect(loginMock.mock.calls[0][0].rememberDevice).toBe(false);
	});
});

// Story 119-5 (#1714) — après la connexion, la page du lien ouvert (`?next=`), jamais un autre site.
describe('page de connexion — retour au lien ouvert (Story 119-5)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		postMock.mockResolvedValue({ accessToken: 'a', expiresIn: 900, userId: 3, username: 'alice', role: 'Admin' });
	});

	it.each([
		['une page de Kesh', `?next=${encodeURIComponent('/reports?tab=journals&from=2026-01-01')}`, '/reports?tab=journals&from=2026-01-01'],
		['un autre site', '?next=//site.example', '/'],
		['un autre site, encodé', '?next=%2F%2Fsite.example', '/'],
		['une adresse complète', '?next=https://site.example/x', '/'],
		['aucun lien', '', '/'],
		['fin de session constatée par Kesh', '?reason=session_expired', '/'],
	])('%s : %s → %s', async (_nom, recherche, attendu) => {
		at(recherche);
		const { container } = render(Page);
		for (const [champ, valeur] of [['#username', 'alice'], ['#password', 'secret-password']]) {
			await fireEvent.input(container.querySelector(champ) as HTMLInputElement, { target: { value: valeur } });
		}
		await fireEvent.submit(container.querySelector('form') as HTMLFormElement);
		await vi.waitFor(() => expect(goto).toHaveBeenCalled());
		expect(vi.mocked(goto).mock.calls).toEqual([[attendu]]);
	});
});
