/**
 * Tests Vitest du store `authState` — Story 10-5 refactor complet.
 *
 * Pré-Story 10-5 : tests basés sur localStorage + décodage JWT côté JS.
 * Post-Story 10-5 (D5/D6 actés) : tokens en cookies HttpOnly inaccessibles
 * JS → tests basés sur `fetch /api/v1/auth/me` mocké + nouvelle signature
 * `login({userId, username, role, expiresIn})`.
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

// Story 86-2 (M12) : les lectures serveur des deux caches de société, comptées.
const { cachesApi } = vi.hoisted(() => ({
	cachesApi: { listVatActivities: vi.fn(), listVatRates: vi.fn() },
}));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({
	listVatActivities: cachesApi.listVatActivities,
}));
vi.mock('$lib/features/vat-rates/vat-rates.api', () => ({
	listVatRates: cachesApi.listVatRates,
	createVatRate: vi.fn(),
	updateVatRate: vi.fn(),
	deactivateVatRate: vi.fn(),
}));

import { authState } from './auth.svelte';
import { apiHealth } from '$lib/shared/utils/api-health.svelte';
import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
import { getVatRates } from '$lib/features/vat-rates';

describe('authState (Story 10-5)', () => {
	beforeEach(async () => {
		// Reset state via logout (fetch mocked succeed).
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true }));
		await authState.logout();
		vi.restoreAllMocks();
	});

	it('démarre non authentifié', () => {
		expect(authState.isAuthenticated).toBe(false);
		expect(authState.expiresIn).toBeNull();
		expect(authState.currentUser).toBeNull();
	});

	it('login() peuple `_currentUser` et `_expiresIn` depuis le payload (D6 acté)', () => {
		authState.login({
			userId: '42',
			username: 'alice',
			role: 'Admin',
			expiresIn: 900,
		});

		expect(authState.isAuthenticated).toBe(true);
		expect(authState.expiresIn).toBe(900);
		expect(authState.currentUser).toEqual({
			userId: '42',
			username: 'alice',
			role: 'Admin',
		});
	});

	it('login() extrait correctement les différents rôles depuis le payload', () => {
		for (const role of ['Admin', 'Comptable', 'Consultation']) {
			authState.login({ userId: '1', username: 'u', role, expiresIn: 900 });
			expect(authState.currentUser?.role).toBe(role);
		}
	});

	it('updateExpiresIn() bumpe `_expiresIn` sans toucher `_currentUser` (T6.7)', () => {
		authState.login({ userId: '1', username: 'alice', role: 'Admin', expiresIn: 900 });
		expect(authState.expiresIn).toBe(900);
		const userBefore = authState.currentUser;

		authState.updateExpiresIn(1800);

		expect(authState.expiresIn).toBe(1800);
		expect(authState.currentUser).toEqual(userBefore); // inchangé
	});

	// --- Tests logout ---

	it('logout() nettoie tout le state', async () => {
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true }));

		authState.login({ userId: '1', username: 'alice', role: 'Admin', expiresIn: 900 });
		expect(authState.isAuthenticated).toBe(true);

		await authState.logout();

		expect(authState.isAuthenticated).toBe(false);
		expect(authState.expiresIn).toBeNull();
		expect(authState.currentUser).toBeNull();
	});

	it("logout() envoie POST /api/v1/auth/logout avec credentials: 'include' et sans body refreshToken (cookie HttpOnly)", async () => {
		const mockFetch = vi.fn().mockResolvedValue({ ok: true });
		vi.stubGlobal('fetch', mockFetch);

		authState.login({ userId: '1', username: 'alice', role: 'Admin', expiresIn: 900 });
		await authState.logout();

		expect(mockFetch).toHaveBeenCalledWith('/api/v1/auth/logout', {
			method: 'POST',
			credentials: 'include',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({}),
		});
	});

	it('logout() ne requiert PAS de header Authorization', async () => {
		const mockFetch = vi.fn().mockResolvedValue({ ok: true });
		vi.stubGlobal('fetch', mockFetch);

		authState.login({ userId: '1', username: 'alice', role: 'Admin', expiresIn: 900 });
		await authState.logout();

		const callHeaders = mockFetch.mock.calls[0][1].headers;
		expect(callHeaders).not.toHaveProperty('Authorization');
	});

	it('logout() nettoie le state même si fetch échoue', async () => {
		vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('network error')));

		authState.login({ userId: '1', username: 'alice', role: 'Admin', expiresIn: 900 });
		await authState.logout();

		expect(authState.isAuthenticated).toBe(false);
		expect(authState.currentUser).toBeNull();
	});

	// --- Tests hydrate (Story 10-5 T6.3) ---

	it('hydrate() fetch /me, peuple `_currentUser` + `_expiresIn` si 200', async () => {
		// CR Pass 1 H2 — assertions complètes + reset _hydrated via logout
		// (M2 patch : logout() réinitialise maintenant _hydrated = false).
		// Le beforeEach appelle logout(), donc _hydrated est false ici.
		const mockFetch = vi.fn().mockResolvedValue({
			ok: true,
			json: () =>
				Promise.resolve({
					userId: 42,
					username: 'alice',
					role: 'Admin',
					expiresIn: 900,
				}),
		});
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();

		// CR Pass 1 H2 — assertions explicites sur le state post-hydrate.
		// Story 120-5b (#2288) : la lecture a une échéance, d'où le `signal`.
		expect(mockFetch).toHaveBeenCalledWith('/api/v1/auth/me', {
			credentials: 'include',
			signal: expect.any(AbortSignal),
		});
		expect(authState.isAuthenticated).toBe(true);
		expect(authState.currentUser).toEqual({
			userId: '42', // body.userId (number) converti en String
			username: 'alice',
			role: 'Admin',
		});
		expect(authState.expiresIn).toBe(900);
	});

	it('hydrate() avec 401 laisse l\'état non-auth (cookie absent ou expiré)', async () => {
		// CR Pass 1 H2 complémentaire — couvre le branch 401 explicite.
		const mockFetch = vi.fn().mockResolvedValue({
			ok: false,
			status: 401,
			json: () => Promise.resolve({ error: { code: 'UNAUTHENTICATED', message: '' } }),
		});
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();

		// Story v0172-session (C-v0172s-26) : `/me` en 401, puis UN essai de
		// renouvellement (refusé ici) — deux appels au lieu d'un.
		expect(mockFetch).toHaveBeenCalledTimes(2);
		expect(mockFetch.mock.calls[1][0]).toBe('/api/v1/auth/refresh');
		expect(authState.isAuthenticated).toBe(false);
		expect(authState.currentUser).toBeNull();
		expect(authState.expiresIn).toBeNull();
	});

	// --- Story v0172-session (0.17.3, #876) : renouvellement au démarrage (AC-7) ---

	function reponse(ok: boolean, status: number, body: unknown) {
		return { ok, status, json: () => Promise.resolve(body) };
	}
	const ME = {
		userId: 7,
		username: 'bob',
		role: 'Comptable',
		expiresIn: 900,
		idleTimeoutMinutes: 60,
		idleExpiresIn: 3_000,
	};

	it('hydrate() : /me 401, renouvellement 200, /me 200 ⇒ identité et champs d’inactivité (AC-7 1)', async () => {
		const mockFetch = vi
			.fn()
			.mockResolvedValueOnce(reponse(false, 401, {}))
			.mockResolvedValueOnce(reponse(true, 200, { expiresIn: 900 }))
			.mockResolvedValueOnce(reponse(true, 200, ME));
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();

		expect(mockFetch.mock.calls.map((c) => c[0])).toEqual([
			'/api/v1/auth/me',
			'/api/v1/auth/refresh',
			'/api/v1/auth/me',
		]);
		expect(authState.currentUser).toEqual({ userId: '7', username: 'bob', role: 'Comptable' });
		expect(authState.idleTimeoutMinutes).toBe(60);
		expect(authState.idleExpiresIn).toBe(3_000);
	});

	// --- Story 2067b (#2073, AC 4, AC 7) : la marque « rester connecté » ---

	it('login() range rememberDevice (coercé en booléen) ; clearSession() et logout() le remettent à faux', async () => {
		expect(authState.rememberDevice).toBe(false);
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900, rememberDevice: true }, { broadcast: false });
		expect(authState.rememberDevice).toBe(true);
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		expect(authState.rememberDevice).toBe(false);
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900, rememberDevice: true }, { broadcast: false });
		authState.clearSession({ broadcast: false });
		expect(authState.rememberDevice).toBe(false);
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900, rememberDevice: true }, { broadcast: false });
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true }));
		await authState.logout();
		expect(authState.rememberDevice).toBe(false);
	});

	it('T-FE-3 hydrate_lit_rememberDevice', async () => {
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue(reponse(true, 200, { ...ME, rememberDevice: true })));
		await authState.hydrate();
		expect(authState.currentUser).toEqual({ userId: '7', username: 'bob', role: 'Comptable' });
		expect(authState.rememberDevice).toBe(true);
	});

	it('hydrate() : /me sans marque ⇒ rememberDevice faux (session ordinaire)', async () => {
		authState.login({ userId: '7', username: 'bob', role: 'Comptable', expiresIn: 900, rememberDevice: true }, { broadcast: false });
		await authState.logout();
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue(reponse(true, 200, ME)));
		await authState.hydrate();
		expect(authState.rememberDevice).toBe(false);
	});

	it('hydrate() : renouvellement refusé ⇒ état nul, sans redirection (AC-7 2)', async () => {
		const replaceMock = vi.fn();
		const original = window.location;
		Object.defineProperty(window, 'location', {
			value: { ...original, replace: replaceMock },
			writable: true,
			configurable: true,
		});
		vi.stubGlobal(
			'fetch',
			vi.fn().mockResolvedValueOnce(reponse(false, 401, {})).mockResolvedValueOnce(reponse(false, 401, {})),
		);

		await authState.hydrate();

		expect(authState.currentUser).toBeNull();
		expect(replaceMock).not.toHaveBeenCalled();
		Object.defineProperty(window, 'location', { value: original, writable: true, configurable: true });
	});

	it('hydrate() et un chemin 401 en vol ⇒ un seul POST /auth/refresh (AC-7 3)', async () => {
		const { apiClient } = await import('$lib/shared/utils/api-client');
		let lacher: (v: unknown) => void = () => {};
		const refreshEnVol = new Promise((r) => (lacher = r));
		const mockFetch = vi.fn((url: string) => {
			if (url === '/api/v1/auth/refresh') return refreshEnVol;
			if (url === '/api/v1/some/data') return Promise.resolve(reponse(false, 401, {}));
			return Promise.resolve(reponse(true, 200, ME));
		});
		vi.stubGlobal('fetch', mockFetch);
		// Le chemin 401 lance le renouvellement…
		const requete = apiClient.get('/api/v1/some/data').catch(() => undefined);
		await vi.waitFor(() =>
			expect(mockFetch.mock.calls.some((c) => c[0] === '/api/v1/auth/refresh')).toBe(true),
		);
		// … pendant que /me du démarrage rend 401 (ici : la seconde lecture).
		mockFetch.mockImplementationOnce(() => Promise.resolve(reponse(false, 401, {})));
		const hydratation = authState.hydrate();
		lacher(reponse(true, 200, { expiresIn: 900 }));
		await Promise.all([requete, hydratation]);
		expect(mockFetch.mock.calls.filter((c) => c[0] === '/api/v1/auth/refresh')).toHaveLength(1);
	});

	it('hydrate() sur /login?reason=idle : aucune requête, état nul (AC-7 4)', async () => {
		const original = window.location;
		Object.defineProperty(window, 'location', {
			value: { ...original, pathname: '/login', search: '?reason=idle&minutes=60' },
			writable: true,
			configurable: true,
		});
		const mockFetch = vi.fn();
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();

		expect(mockFetch).not.toHaveBeenCalled();
		expect(authState.currentUser).toBeNull();
		Object.defineProperty(window, 'location', { value: original, writable: true, configurable: true });
	});

	it('hydrate() sur /login?reason=session_expired : comportement ordinaire (/me)', async () => {
		const original = window.location;
		Object.defineProperty(window, 'location', {
			value: { ...original, pathname: '/login', search: '?reason=session_expired' },
			writable: true,
			configurable: true,
		});
		const mockFetch = vi.fn().mockResolvedValue(reponse(true, 200, ME));
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();

		expect(mockFetch.mock.calls[0][0]).toBe('/api/v1/auth/me');
		Object.defineProperty(window, 'location', { value: original, writable: true, configurable: true });
	});

	// --- Issue #347 : un backend indisponible n'invalide PAS la session ---
	//
	// ⚠️ La version précédente de ce test assertait `currentUser === null` après
	// un 5xx — mais le `beforeEach` appelle `logout()`, donc l'état était DÉJÀ
	// null avant l'appel. Il passait quel que soit le comportement, y compris
	// après inversion : il ne discriminait rien. Les assertions portent
	// désormais sur ce qui distingue réellement les deux branches.
	//
	// ⚠️ **Ce que ces tests ne peuvent PAS couvrir, et pourquoi** : `hydrate()`
	// fait un early-return si l'état est déjà hydraté, et `login()` le marque
	// tel. Le seul chemin où `hydrate()` s'exécute sur une identité peuplée est
	// le listener cross-tab (`auth-change`), qui remet `_hydrated = false` — il
	// dépend de `BroadcastChannel` (disponible ici : le `BroadcastChannel` global de
	// Node reste sous jsdom, et la Story 86-2 l'exerce par un second canal, plus bas ;
	// ce cas-ci n'y est pas rejoué). La clause « ne
	// pas effacer l'identité » de #347 sert donc ce cas-là ; au rechargement de
	// page, `_currentUser` est de toute façon nul et c'est `setDegraded()` qui
	// porte la correction.

	it("hydrate() avec 5xx signale l'indisponibilité au lieu de la traiter comme une session invalide", async () => {
		const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
		vi.stubGlobal(
			'fetch',
			vi.fn().mockResolvedValue({
				ok: false,
				status: 503,
				json: () => Promise.resolve({ error: { code: 'SERVICE_UNAVAILABLE', message: '' } }),
			}),
		);

		await authState.hydrate();

		expect(apiHealth.isDegraded).toBe(true);
		expect(warnSpy).toHaveBeenCalledWith(
			expect.stringContaining('Hydration via /me returned non-OK status 503'),
		);
		warnSpy.mockRestore();
		apiHealth.clearDegraded();
	});

	it("hydrate() sur échec RÉSEAU signale l'indisponibilité — sans quoi la bannière reste invisible", async () => {
		// `hydrate()` appelle `fetch` directement, pas `apiClient` : le
		// signalement que ce dernier pose dans son propre catch ne s'applique
		// pas ici. C'est ce qui laissait l'utilisateur devant un écran de
		// connexion muet pendant une panne (issue #347).
		const errSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
		vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));

		await authState.hydrate();

		expect(apiHealth.isDegraded).toBe(true);
		errSpy.mockRestore();
		apiHealth.clearDegraded();
	});

	it("hydrate() avec 401 EFFACE l'identité et ne signale AUCUNE indisponibilité", async () => {
		// Le contraste est tout l'objet du correctif : 401 est une réponse du
		// serveur SUR la session ; 503 et l'échec réseau n'en sont pas.
		vi.stubGlobal(
			'fetch',
			vi.fn().mockResolvedValue({
				ok: false,
				status: 401,
				json: () => Promise.resolve({ error: { code: 'UNAUTHENTICATED', message: '' } }),
			}),
		);

		await authState.hydrate();

		expect(authState.isAuthenticated).toBe(false);
		expect(authState.currentUser).toBeNull();
		expect(apiHealth.isDegraded).toBe(false);
	});

	it("au démarrage à froid, un backend absent ne fabrique PAS d'authentification", async () => {
		// Préserver « rien » doit rester « rien » : un visiteur non connecté est
		// toujours redirigé vers /login pendant une panne — il y voit désormais
		// la bannière, au lieu d'un écran muet.
		vi.spyOn(console, 'error').mockImplementation(() => {});
		vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));

		await authState.hydrate();

		expect(authState.isAuthenticated).toBe(false);
		expect(authState.currentUser).toBeNull();
		apiHealth.clearDegraded();
	});

	it('hydrate() avec body /me malformé (CR Pass 4 BH4-M1↓) — guards runtime reset state à null', async () => {
		// CR Pass 4 BH4-M1↓ defense-in-depth : si /me 200 retourne un body
		// malformé (e.g. {userId: null} via proxy/WAF/migration), les guards
		// runtime typeof empêchent de pourrir `_currentUser` avec des undefined.
		const errorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
		const mockFetch = vi.fn().mockResolvedValue({
			ok: true,
			json: () =>
				Promise.resolve({
					userId: null, // shape violation
					username: 'alice',
					role: 'Admin',
					expiresIn: 900,
				}),
		});
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();

		expect(authState.isAuthenticated).toBe(false);
		expect(authState.currentUser).toBeNull();
		expect(authState.expiresIn).toBeNull();
		expect(errorSpy).toHaveBeenCalledWith(
			expect.stringContaining('/me returned malformed body'),
			expect.anything(),
		);
		errorSpy.mockRestore();
	});

	it('hydrate() guard idempotence — 2e appel = no-op (fetch appelé 1 seule fois)', async () => {
		const mockFetch = vi.fn().mockResolvedValue({
			ok: true,
			json: () =>
				Promise.resolve({
					userId: 1,
					username: 'u',
					role: 'Admin',
					expiresIn: 900,
				}),
		});
		vi.stubGlobal('fetch', mockFetch);

		await authState.hydrate();
		await authState.hydrate(); // 2e appel — guard _hydrated empêche le re-fetch

		expect(mockFetch).toHaveBeenCalledOnce();
	});
});

// Story 36-5 (#931, KF-056) — le maintien de session pendant une restauration :
// borné par son échéance, levé par `logout()` (avant sa requête) et
// `clearSession()`, jamais par `login()`.
describe('authState — maintien de restauration (Story 36-5)', () => {
	afterEach(() => {
		authState.releaseRestoreHold();
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('AC5 bis (a) : holdForRestore(B) — vrai à pose + B − 1 ms, faux à pose + B', () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(1_000_000);
		expect(authState.restoreHold).toBe(false);
		authState.holdForRestore(300_000);
		vi.setSystemTime(1_299_999);
		expect(authState.restoreHold).toBe(true);
		vi.setSystemTime(1_300_000);
		expect(authState.restoreHold).toBe(false);
	});

	it('AC5 bis (a) : une seconde pose plus courte remplace la première', () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(0);
		authState.holdForRestore(3_600_000);
		authState.holdForRestore(60_000);
		vi.setSystemTime(59_999);
		expect(authState.restoreHold).toBe(true);
		vi.setSystemTime(60_000);
		expect(authState.restoreHold).toBe(false);
	});

	it('releaseRestoreHold() lève le maintien', () => {
		authState.holdForRestore(60_000);
		expect(authState.restoreHold).toBe(true);
		authState.releaseRestoreHold();
		expect(authState.restoreHold).toBe(false);
	});

	it('revue P1, E1-2 : shortenRestoreHold() ramène l’échéance à au plus maintenant + durée', () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(0);
		authState.holdForRestore(3_600_000);
		vi.setSystemTime(10_000);
		authState.shortenRestoreHold(60_000);
		vi.setSystemTime(69_999);
		expect(authState.restoreHold).toBe(true);
		vi.setSystemTime(70_000);
		expect(authState.restoreHold).toBe(false);
	});

	it('revue P1, E1-2 : shortenRestoreHold() n’allonge jamais, et ne pose rien sans maintien', () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(0);
		authState.holdForRestore(60_000);
		vi.setSystemTime(30_000);
		authState.shortenRestoreHold(3_600_000);
		vi.setSystemTime(59_999);
		expect(authState.restoreHold).toBe(true);
		vi.setSystemTime(60_000);
		expect(authState.restoreHold).toBe(false);
		authState.releaseRestoreHold();
		authState.shortenRestoreHold(60_000);
		expect(authState.restoreHold).toBe(false);
	});

	it('AC6 : clearSession() remet le maintien à zéro', () => {
		authState.holdForRestore(60_000);
		authState.clearSession({ broadcast: false });
		expect(authState.restoreHold).toBe(false);
	});

	it('AC6 : logout() le remet à zéro dès avant la fin de sa requête, et même si elle échoue', async () => {
		let rejeter: (e: unknown) => void = () => {};
		vi.stubGlobal(
			'fetch',
			vi.fn(() => new Promise((_resolve, reject) => (rejeter = reject))),
		);
		authState.holdForRestore(60_000);
		const enCours = authState.logout();
		expect(authState.restoreHold).toBe(false);
		rejeter(new Error('réseau'));
		await expect(enCours).resolves.toBeUndefined();
		expect(authState.restoreHold).toBe(false);
	});

	it('AC6 : login() ne touche pas le maintien (le renouvellement passe par login())', () => {
		authState.holdForRestore(60_000);
		authState.login({ userId: '1', username: 'u', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		expect(authState.restoreHold).toBe(true);
	});
});

// Story 86-2 (C-2-4, M12, #2166) — chaque changement d'identité vide le magasin des activités et le
// cache des taux de TVA (`viderCachesDeSociete()`) : `logout()`, `clearSession()`, `login()` d'un
// autre utilisateur, diffusion `auth-change` d'un autre onglet. Le `login()` du même utilisateur
// (renouvellement silencieux de la session) les laisse en place.
describe('authState — caches de société (Story 86-2)', () => {
	const premier = { userId: '1', username: 'alice', role: 'Admin', expiresIn: 900 };
	const second = { userId: '2', username: 'bob', role: 'Admin', expiresIn: 900 };

	/** Lit les deux caches ; rend le nombre de lectures serveur de chacun depuis le dernier appel. */
	async function lireLesCaches(): Promise<[number, number]> {
		cachesApi.listVatActivities.mockClear();
		cachesApi.listVatRates.mockClear();
		await ActivitesDeLaSociete.charger();
		await getVatRates();
		return [cachesApi.listVatActivities.mock.calls.length, cachesApi.listVatRates.mock.calls.length];
	}

	beforeEach(async () => {
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true }));
		await authState.logout();
		cachesApi.listVatActivities.mockResolvedValue([]);
		cachesApi.listVatRates.mockResolvedValue([]);
		authState.login(premier, { broadcast: false });
		// Les caches sont remplis pour le premier utilisateur.
		await lireLesCaches();
		expect(await lireLesCaches()).toEqual([0, 0]);
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('login() du même utilisateur (renouvellement) : caches gardés', async () => {
		authState.login(premier, { broadcast: false });
		expect(await lireLesCaches()).toEqual([0, 0]);
	});

	it('login() d’un autre utilisateur : caches vidés', async () => {
		authState.login(second, { broadcast: false });
		expect(await lireLesCaches()).toEqual([1, 1]);
	});

	it('logout() : caches vidés', async () => {
		await authState.logout();
		expect(await lireLesCaches()).toEqual([1, 1]);
	});

	it('clearSession() : caches vidés', async () => {
		authState.clearSession();
		expect(await lireLesCaches()).toEqual([1, 1]);
	});

	it('diffusion auth-change d’un autre onglet : caches vidés', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn().mockResolvedValue({
				ok: true,
				status: 200,
				json: async () => ({ userId: 2, username: 'bob', role: 'Admin', expiresIn: 900 }),
			}),
		);
		const autreOnglet = new BroadcastChannel('kesh:auth');
		try {
			autreOnglet.postMessage({ type: 'auth-change' });
			await vi.waitFor(async () => {
				expect(await lireLesCaches()).toEqual([1, 1]);
			});
		} finally {
			autreOnglet.close();
		}
	});
});

// Story 2067b (#2073, AC 6, T-FE-5) — le récepteur du canal `kesh:auth`. Le module
// crée son `BroadcastChannel` À L'IMPORT : on pose un faux canal, on réinitialise
// les modules et on importe une instance neuve.
describe('authState — message du canal (Story 2067b)', () => {
	type Listener = (event: { data: unknown }) => void;
	class FakeChannel {
		static fakes: FakeChannel[] = [];
		listeners: Listener[] = [];
		constructor(public name: string) {
			FakeChannel.fakes.push(this);
		}
		addEventListener(type: string, l: Listener) {
			if (type === 'message') this.listeners.push(l);
		}
		postMessage() {}
		close() {}
	}
	const meBody = (rememberDevice: boolean) => ({
		ok: true,
		status: 200,
		json: () =>
			Promise.resolve({
				userId: 7,
				username: 'bob',
				role: 'Comptable',
				expiresIn: 900,
				idleTimeoutMinutes: 60,
				idleExpiresIn: 3_000,
				rememberDevice,
			}),
	});

	afterEach(() => {
		vi.unstubAllGlobals();
		vi.resetModules();
		FakeChannel.fakes = [];
	});

	it('T-FE-5 message_du_canal_fait_relire_me', async () => {
		vi.stubGlobal('BroadcastChannel', FakeChannel);
		const fetchMock = vi.fn().mockResolvedValueOnce(meBody(false)).mockResolvedValueOnce(meBody(true));
		vi.stubGlobal('fetch', fetchMock);
		vi.resetModules();
		const { authState: neuf } = await import('$lib/app/stores/auth.svelte');
		// État initial prescrit : module hydraté (`_hydrated = true`).
		await neuf.hydrate();
		expect(fetchMock).toHaveBeenCalledTimes(1);
		expect(neuf.rememberDevice).toBe(false);

		const canal = FakeChannel.fakes.find((c) => c.name === 'kesh:auth');
		expect(canal?.listeners.length).toBeGreaterThan(0);
		for (const l of canal?.listeners ?? []) l({ data: { type: 'auth-change' } });

		await vi.waitFor(() => expect(fetchMock).toHaveBeenCalledTimes(2));
		expect(fetchMock.mock.calls[1][0]).toBe('/api/v1/auth/me');
		await vi.waitFor(() => expect(neuf.rememberDevice).toBe(true));
	});

	it('hydrate() relancé par le canal : /me en 423 ou 401 sans renouvellement ⇒ marque remise à faux', async () => {
		for (const status of [423, 401]) {
			vi.stubGlobal('BroadcastChannel', FakeChannel);
			const fetchMock = vi
				.fn()
				.mockResolvedValueOnce(meBody(true))
				.mockResolvedValue({ ok: false, status, json: () => Promise.resolve({}) });
			vi.stubGlobal('fetch', fetchMock);
			vi.resetModules();
			FakeChannel.fakes = [];
			const { authState: neuf } = await import('$lib/app/stores/auth.svelte');
			await neuf.hydrate();
			expect(neuf.rememberDevice).toBe(true);
			const canal = FakeChannel.fakes.find((c) => c.name === 'kesh:auth');
			for (const l of canal?.listeners ?? []) l({ data: { type: 'auth-change' } });
			await vi.waitFor(() => expect(neuf.rememberDevice).toBe(false));
			expect(neuf.currentUser).toBeNull();
			expect(neuf.rememberDevice).toBe(false);
		}
	});

	// Story 120-5b (#903, revue P1, LOW-1) — un onglet qui se ferme suit une session ordinaire : une
	// réponse « rester connecté » désigne donc une autre session, et `sessionIdle.start()`, qui ne
	// démarre pas pour elle, ne lèverait pas le drapeau. Mutations : retirer la levée ; la faire à la
	// réception du message ; la faire pour toute session.
	it.each([
		['« rester connecté » : levé', true, false],
		['ordinaire : gardé (la course de #903 reviendrait)', false, true],
	])('drapeau de fermeture pour inactivité, /me rend une session %s', async (_nom, marquee, attendu) => {
		vi.stubGlobal('BroadcastChannel', FakeChannel);
		let repondre: (r: unknown) => void = () => {};
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(meBody(false))
			.mockReturnValueOnce(new Promise((r) => (repondre = r)));
		vi.stubGlobal('fetch', fetchMock);
		vi.resetModules();
		const { authState: neuf } = await import('$lib/app/stores/auth.svelte');
		await neuf.hydrate();
		neuf.idleClosing = true;
		neuf.clearSession({ broadcast: false });

		const canal = FakeChannel.fakes.find((c) => c.name === 'kesh:auth');
		for (const l of canal?.listeners ?? []) l({ data: { type: 'auth-change' } });
		await vi.waitFor(() => expect(fetchMock).toHaveBeenCalledTimes(2));
		// Le message seul ne lève rien : une déconnexion émet le même.
		expect(neuf.idleClosing).toBe(true);

		repondre(meBody(marquee));
		await vi.waitFor(() => expect(neuf.currentUser?.userId).toBe('7'));
		expect(neuf.idleClosing).toBe(attendu);
	});
});

/**
 * Story 120-5b (#2288) — au démarrage, un serveur muet ne laisse plus la page blanche :
 * `hydrate()` se termine, une minute au plus. `apiHealth` est ici le vrai : bandeau allumé, il
 * interroge `/health` toutes les 5 secondes, d'où une réponse par adresse.
 */
describe('hydrate() devant un serveur muet (120-5b, #2288)', () => {
	const ME = { userId: 7, username: 'bob', role: 'Comptable', expiresIn: 900 };
	const rep = (status: number, body: unknown) => ({
		ok: status >= 200 && status < 300,
		status,
		json: () => Promise.resolve(body),
	});
	/** Une promesse qui ne se termine que par l'abandon de son `signal`. */
	const muet = (init?: RequestInit) =>
		new Promise<never>((_, rejeter) => {
			init?.signal?.addEventListener('abort', () =>
				rejeter(new DOMException('The operation was aborted.', 'AbortError')),
			);
		});
	const avancer = (ms: number) => vi.advanceTimersByTimeAsync(ms);

	let me: (init?: RequestInit) => unknown;
	let fetchMock: ReturnType<typeof vi.fn>;
	/** Répond au renouvellement retenu ; sans effet s'il n'y en a pas. */
	let repondreAuRenouvellement: (r: unknown) => void;
	const renouvellements = () => fetchMock.mock.calls.filter((c) => c[0] === '/api/v1/auth/refresh');

	/** Lance `hydrate()` et suit sa fin sans l'attendre. */
	function hydrater() {
		const suivi = { terminee: false };
		void authState.hydrate().then(() => (suivi.terminee = true));
		return suivi;
	}

	beforeEach(async () => {
		vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true }));
		await authState.logout();
		vi.useFakeTimers();
		vi.spyOn(console, 'error').mockImplementation(() => {});
		repondreAuRenouvellement = () => {};
		me = () => Promise.resolve(rep(200, ME));
		fetchMock = vi.fn();
		fetchMock.mockImplementation((url: string, init?: RequestInit) => {
			if (url === '/api/v1/auth/me') return me(init);
			if (url === '/api/v1/auth/refresh') return new Promise((r) => (repondreAuRenouvellement = r));
			return muet(init); // `/health` : muet aussi
		});
		vi.stubGlobal('fetch', fetchMock);
	});

	afterEach(async () => {
		// Le renouvellement partagé est un état du module : il ne passe pas au test suivant.
		repondreAuRenouvellement(rep(401, {}));
		await avancer(0);
		apiHealth.clearDegraded();
		vi.useRealTimers();
		vi.unstubAllGlobals();
		vi.restoreAllMocks();
	});

	it('/auth/me muet : terminée à 30 s, bandeau posé, aucun renouvellement', async () => {
		me = muet;
		const suivi = hydrater();
		await avancer(29_999);
		expect(suivi.terminee).toBe(false);
		await avancer(1);
		expect(suivi.terminee).toBe(true);
		expect(apiHealth.isDegraded).toBe(true);
		expect(authState.currentUser).toBeNull();
		expect(renouvellements()).toHaveLength(0);
	});

	it('en-têtes reçus, corps muet : terminée à 30 s, bandeau posé', async () => {
		me = (init) => Promise.resolve({ ok: true, status: 200, json: () => muet(init) });
		const suivi = hydrater();
		await avancer(30_000);
		expect(suivi.terminee).toBe(true);
		expect(apiHealth.isDegraded).toBe(true);
	});

	it('/auth/me en 401, renouvellement muet : terminée à 30 s, sans l’abandonner ; réussi en retard, il rend l’identité', async () => {
		me = () => Promise.resolve(rep(401, {}));
		const suivi = hydrater();
		await avancer(29_999);
		expect(suivi.terminee).toBe(false);
		await avancer(1);
		expect(suivi.terminee).toBe(true);
		expect(apiHealth.isDegraded).toBe(true);
		expect(authState.currentUser).toBeNull();
		expect(renouvellements()).toHaveLength(1);
		expect((renouvellements()[0][1] as RequestInit).signal).toBeUndefined();

		me = () => Promise.resolve(rep(200, ME));
		repondreAuRenouvellement(rep(200, { expiresIn: 900 }));
		await avancer(0);
		expect(authState.currentUser).toEqual({ userId: '7', username: 'bob', role: 'Comptable' });
	});

	// L'identité rétablie pendant l'attente (connexion dans un autre onglet) : le délai dépassé ne
	// prouve rien contre elle. Mutation : traiter le délai comme un refus.
	it('identité rétablie pendant l’attente : le délai dépassé ne l’efface pas', async () => {
		me = () => Promise.resolve(rep(401, {}));
		const suivi = hydrater();
		await avancer(10_000);
		authState.login({ userId: '8', username: 'eve', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		await avancer(20_000);
		expect(suivi.terminee).toBe(true);
		expect(authState.currentUser?.userId).toBe('8');
	});

	it('réponse à temps : aucun minuteur oublié, aucun bandeau', async () => {
		const suivi = hydrater();
		await avancer(0);
		expect(suivi.terminee).toBe(true);
		expect(vi.getTimerCount()).toBe(0);
		expect(apiHealth.isDegraded).toBe(false);
	});
});

/**
 * Story 113-1 (#2072) — `logoutAndLeave` déconnecte puis quitte pour /login. Mutation :
 * retirer le `location.replace` fait rougir ce test.
 */
describe('authState.logoutAndLeave (113-1)', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('appelle la déconnexion du serveur, vide la session, puis remplace la page par /login', async () => {
		const fetchMock = vi.fn().mockResolvedValue({ ok: true });
		vi.stubGlobal('fetch', fetchMock);
		const replace = vi.fn();
		vi.stubGlobal('location', { ...window.location, replace });
		authState.login({ userId: '7', username: 'c', role: 'Comptable', expiresIn: 900 });

		await authState.logoutAndLeave();

		expect(fetchMock).toHaveBeenCalledWith('/api/v1/auth/logout', expect.objectContaining({ method: 'POST' }));
		expect(authState.currentUser).toBeNull();
		expect(replace).toHaveBeenCalledWith('/login');
	});
});
