import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

// Mock apiHealth store BEFORE importing api-client (hoisted by vi).
// L'état isDegraded est toggled par les fn mock pour permettre aux tests de
// vérifier la séquence setDegraded → clearDegraded (les anciens tests 401,
// timeout, etc. ne l'observent pas — c'est silencieux).
const { mockApiHealth, resetApiHealthMock } = vi.hoisted(() => {
	const state = { isDegraded: false };
	const setDegraded = vi.fn(() => {
		state.isDegraded = true;
	});
	const clearDegraded = vi.fn(() => {
		state.isDegraded = false;
	});
	return {
		mockApiHealth: {
			get isDegraded(): boolean {
				return state.isDegraded;
			},
			setDegraded,
			clearDegraded,
		},
		resetApiHealthMock: (): void => {
			state.isDegraded = false;
			setDegraded.mockClear();
			clearDegraded.mockClear();
		},
	};
});

vi.mock('$lib/shared/utils/api-health.svelte', () => ({
	apiHealth: mockApiHealth,
	HEALTH_POLL_INTERVAL_MS: 5000,
}));

import { apiClient, expireSession, isApiError } from './api-client';
import { loadI18nMessages } from './i18n.svelte';
import { isSettlementOutcomeUnknown, isUnknownOutcome } from './unknown-outcome';
import { authState } from '$lib/app/stores/auth.svelte';

/** Fabrique un JWT factice en base64url. */
function fakeJwt(payload: Record<string, unknown>): string {
	const toBase64Url = (obj: unknown) =>
		btoa(JSON.stringify(obj))
			.replace(/\+/g, '-')
			.replace(/\//g, '_')
			.replace(/=+$/, '');
	return `${toBase64Url({ alg: 'HS256', typ: 'JWT' })}.${toBase64Url(payload)}.fake-sig`;
}

const VALID_TOKEN = fakeJwt({ sub: '1', role: 'Admin', exp: 9999999999 });
const NEW_TOKEN = fakeJwt({ sub: '1', role: 'Admin', exp: 9999999999 });

/** Crée une Response factice. */
function mockResponse(status: number, body?: unknown, ok?: boolean): Response {
	return {
		ok: ok ?? (status >= 200 && status < 300),
		status,
		json: () => Promise.resolve(body),
		headers: new Headers(),
	} as Response;
}

/** Crée une Response factice dont json() échoue (non-JSON). */
function mockNonJsonResponse(status: number): Response {
	return {
		ok: false,
		status,
		json: () => Promise.reject(new Error('not json')),
		headers: new Headers(),
	} as Response;
}

describe('apiClient', () => {
	let mockFetch: ReturnType<typeof vi.fn>;
	let locationReplaceMock: ReturnType<typeof vi.fn>;
	const originalLocation = window.location;

	beforeEach(() => {
		// Reset auth state
		authState.clearSession();

		// Reset apiHealth mock state
		resetApiHealthMock();

		// Désactiver le retry exponentiel par défaut (1 seule tentative). Les
		// tests Story 10.3 qui exercent le retry overrident explicitement.
		(window as unknown as { __KESH_RETRY_DELAYS: readonly number[] }).__KESH_RETRY_DELAYS = [];

		// Mock fetch
		mockFetch = vi.fn();
		vi.stubGlobal('fetch', mockFetch);

		// Mock window.location.replace
		locationReplaceMock = vi.fn();
		Object.defineProperty(window, 'location', {
			value: { ...originalLocation, replace: locationReplaceMock },
			writable: true,
			configurable: true,
		});
	});

	afterEach(() => {
		vi.restoreAllMocks();
		vi.useRealTimers();
		delete (window as unknown as { __KESH_RETRY_DELAYS?: readonly number[] }).__KESH_RETRY_DELAYS;
		Object.defineProperty(window, 'location', {
			value: originalLocation,
			writable: true,
			configurable: true,
		});
	});

	// --- HTTP methods with Authorization header ---

	describe("requêtes avec credentials: 'include' (Story 10-5 — cookie HttpOnly remplace Authorization Bearer)", () => {
		// Pré-Story 10-5 : 4 tests "GET/POST/PUT/DELETE ajoute le header Authorization".
		// Post-Story 10-5 (T7.1/T7.2 D5 acté) : le browser envoie automatiquement
		// le cookie HttpOnly `kesh_access_token` via `credentials: 'include'`.
		// L'header Authorization n'est plus injecté par le frontend.
		beforeEach(() => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
		});

		it("GET inclut credentials: 'include' et n'ajoute PAS Authorization", async () => {
			mockFetch.mockResolvedValue(mockResponse(200, [{ id: 1 }]));

			await apiClient.get('/api/v1/users');

			expect(mockFetch).toHaveBeenCalledWith(
				'/api/v1/users',
				expect.objectContaining({
					method: 'GET',
					credentials: 'include',
				}),
			);
			const callOpts = mockFetch.mock.calls[0][1];
			expect(callOpts.headers).not.toHaveProperty('Authorization');
		});

		it("POST inclut credentials: 'include' et n'ajoute PAS Authorization", async () => {
			mockFetch.mockResolvedValue(mockResponse(200, { id: 2 }));

			await apiClient.post('/api/v1/users', { username: 'test' });

			expect(mockFetch).toHaveBeenCalledWith(
				'/api/v1/users',
				expect.objectContaining({
					method: 'POST',
					credentials: 'include',
					body: JSON.stringify({ username: 'test' }),
				}),
			);
			const callOpts = mockFetch.mock.calls[0][1];
			expect(callOpts.headers).not.toHaveProperty('Authorization');
		});

		it("PUT inclut credentials: 'include' et n'ajoute PAS Authorization", async () => {
			mockFetch.mockResolvedValue(mockResponse(200, { id: 1 }));

			await apiClient.put('/api/v1/users/1', { role: 'Comptable' });

			expect(mockFetch).toHaveBeenCalledWith(
				'/api/v1/users/1',
				expect.objectContaining({
					method: 'PUT',
					credentials: 'include',
					body: JSON.stringify({ role: 'Comptable' }),
				}),
			);
			const callOpts = mockFetch.mock.calls[0][1];
			expect(callOpts.headers).not.toHaveProperty('Authorization');
		});

		it("DELETE inclut credentials: 'include' et n'ajoute PAS Authorization", async () => {
			mockFetch.mockResolvedValue(mockResponse(204));

			await apiClient.delete('/api/v1/users/1');

			expect(mockFetch).toHaveBeenCalledWith(
				'/api/v1/users/1',
				expect.objectContaining({
					method: 'DELETE',
					credentials: 'include',
				}),
			);
			const callOpts = mockFetch.mock.calls[0][1];
			expect(callOpts.headers).not.toHaveProperty('Authorization');
		});

		it("n'ajoute PAS Authorization sur /api/v1/auth/login", async () => {
			mockFetch.mockResolvedValue(
				mockResponse(200, { accessToken: VALID_TOKEN, expiresIn: 900 }),
			);

			await apiClient.post('/api/v1/auth/login', { username: 'u', password: 'p' });

			const headers = mockFetch.mock.calls[0][1].headers;
			expect(headers).not.toHaveProperty('Authorization');
		});
	});

	// --- Refresh automatique sur 401 ---

	describe('refresh automatique sur 401', () => {
		it('refresh et retry sur 401', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });

			// 1er appel → 401 sur /api/v1/users
			// 2e appel → refresh OK
			// 3e appel → CR Pass 3 BH3-M2 : doRefresh re-fetch /me pour resync
			//            `_currentUser` post-refresh (le cookie HttpOnly bloque le
			//            décodage JWT côté JS, donc re-fetch est le seul moyen
			//            d'obtenir le role courant côté frontend).
			// 4e appel → retry OK sur /api/v1/users
			mockFetch
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: 'Token expiré' } }),
				)
				.mockResolvedValueOnce(
					mockResponse(200, {
						accessToken: NEW_TOKEN,
						expiresIn: 900,
					}),
				)
				.mockResolvedValueOnce(
					mockResponse(200, {
						userId: 1,
						username: 'test',
						role: 'Admin',
						expiresIn: 900,
					}),
				)
				.mockResolvedValueOnce(mockResponse(200, { data: 'success' }));

			const result = await apiClient.get<{ data: string }>('/api/v1/users');

			expect(result).toEqual({ data: 'success' });
			expect(mockFetch).toHaveBeenCalledTimes(4);

			// Vérifier la séquence : initial 401, refresh, /me re-sync, retry.
			expect(mockFetch.mock.calls[1][0]).toBe('/api/v1/auth/refresh');
			expect(mockFetch.mock.calls[2][0]).toBe('/api/v1/auth/me');
		});

		// Story 2067b (#2073, AC 7 (a), M7) — `doRefresh` propage la marque de `/me`
		// à `authState.login` : sinon le premier renouvellement la remettrait à faux.
		it('T-FE-2 renouvellement_maintient_rememberDevice', async () => {
			authState.login(
				{ userId: '1', username: 'test', role: 'Admin', expiresIn: 900, rememberDevice: true },
				{ broadcast: false },
			);
			mockFetch
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: 'Token expiré' } }),
				)
				.mockResolvedValueOnce(mockResponse(200, { expiresIn: 900 }))
				.mockResolvedValueOnce(
					mockResponse(200, {
						userId: 1,
						username: 'test',
						role: 'Admin',
						expiresIn: 900,
						idleTimeoutMinutes: 60,
						idleExpiresIn: 2_592_000,
						rememberDevice: true,
					}),
				)
				.mockResolvedValueOnce(mockResponse(200, { data: 'success' }));

			await apiClient.get<{ data: string }>('/api/v1/users');

			expect(mockFetch.mock.calls[2][0]).toBe('/api/v1/auth/me');
			expect(authState.rememberDevice).toBe(true);
		});

		it('refresh échoué → clearSession + redirect login', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });

			// 1er appel → 401
			// 2e appel → refresh 401 (INVALID_REFRESH_TOKEN)
			mockFetch
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } }),
				)
				.mockResolvedValueOnce(
					mockResponse(401, {
						error: { code: 'INVALID_REFRESH_TOKEN', message: 'Session expirée' },
					}),
				);

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNAUTHENTICATED',
				status: 401,
			});

			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
		});

		it("mutex de refresh — 2 requêtes 401 simultanées n'appellent refresh qu'une fois", async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });

			let refreshCallCount = 0;
			// CR Pass 4 ECH4-L2 — track /me re-fetch (ajouté Pass 3 BH3-M2) pour
			// asserter qu'il n'est appelé qu'une seule fois (parallèle à refresh
			// via le mutex). Sans ce mock, /me tombait dans la branche 401
			// fallback et le test passait silencieusement.
			let meCallCount = 0;

			mockFetch.mockImplementation((url: string) => {
				if (url === '/api/v1/auth/refresh') {
					refreshCallCount++;
					return Promise.resolve(
						mockResponse(200, {
							accessToken: NEW_TOKEN,
							expiresIn: 900,
						}),
					);
				}
				if (url === '/api/v1/auth/me') {
					meCallCount++;
					return Promise.resolve(
						mockResponse(200, {
							userId: 1,
							username: 'test',
							role: 'Admin',
							expiresIn: 900,
						}),
					);
				}
				// Les deux premières requêtes retournent 401, les retry 200
				if (mockFetch.mock.calls.filter((c: string[]) => c[0] === url).length <= 1) {
					return Promise.resolve(
						mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } }),
					);
				}
				return Promise.resolve(mockResponse(200, { ok: true }));
			});

			await Promise.all([apiClient.get('/api/v1/users'), apiClient.get('/api/v1/accounts')]);

			expect(refreshCallCount).toBe(1);
			// Le /me re-fetch doit aussi être protégé par le mutex (1 seul refresh
			// → 1 seul /me post-refresh).
			expect(meCallCount).toBe(1);
		});
	});

	// --- Refresh 200 avec JSON malformé ---

	describe('refresh réponse malformée (Story 10-5 — valide uniquement expiresIn)', () => {
		// Pré-Story 10-5 : doRefresh validait accessToken + refreshToken + expiresIn.
		// Post-Story 10-5 (T7.3c) : seul `expiresIn` est validé (les tokens sont
		// dans les cookies HttpOnly émis par le backend via Set-Cookie, pas en body
		// JS-accessible). Test adapté pour le nouveau contrat.
		it('refresh 200 sans expiresIn → clearSession + redirect', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });

			mockFetch
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } }),
				)
				// Refresh retourne 200 mais sans expiresIn (body malformé).
				.mockResolvedValueOnce(mockResponse(200, { accessToken: 'x' }));

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNAUTHENTICATED',
				status: 401,
			});

			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
		});
	});

	// --- Timeout ---

	it('putFormData : un PUT qui porte le formulaire, sans `Content-Type` posé (Story 115-2b)', async () => {
		mockFetch.mockResolvedValueOnce(new Response('{"duplicate":false}', { status: 200 }));
		const form = new FormData();
		await expect(apiClient.putFormData('/api/v1/invoices/5/original-pdf', form)).resolves.toEqual({ duplicate: false });
		const [url, init] = mockFetch.mock.calls[0] as [string, RequestInit];
		expect([url, init.method, init.body]).toEqual(['/api/v1/invoices/5/original-pdf', 'PUT', form]);
		expect(new Headers(init.headers).has('Content-Type')).toBe(false);
	});

	describe('timeout', () => {
		it('requête qui dépasse le timeout → ApiError TIMEOUT', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockImplementation(
				() => new Promise(() => {}), // never resolves
			);

			// Simuler l'abort du controller
			const abortError = new DOMException('The operation was aborted.', 'AbortError');
			mockFetch.mockRejectedValue(abortError);

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'TIMEOUT',
				status: 0,
			});
		});
	});

	// --- Parsing erreurs structurées ---

	describe('parsing erreurs structurées', () => {
		it('parse une erreur structurée → ApiError', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockResolvedValue(
				mockResponse(403, {
					error: { code: 'FORBIDDEN', message: 'Accès refusé' },
				}),
			);

			await expect(apiClient.get('/api/v1/admin')).rejects.toMatchObject({
				code: 'FORBIDDEN',
				message: 'Accès refusé',
				status: 403,
			});
		});

		it('parse une erreur avec details', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockResolvedValue(
				mockResponse(400, {
					error: {
						code: 'VALIDATION_ERROR',
						message: 'Validation échouée',
						details: { username: 'trop court' },
					},
				}),
			);

			await expect(apiClient.post('/api/v1/users', {})).rejects.toMatchObject({
				code: 'VALIDATION_ERROR',
				details: { username: 'trop court' },
				status: 400,
			});
		});
	});

	// --- Réseau injoignable ---

	describe('réseau injoignable', () => {
		it('fetch qui throw → ApiError NETWORK_ERROR', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockRejectedValue(new TypeError('Failed to fetch'));

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'NETWORK_ERROR',
				status: 0,
			});
		});
	});

	// --- 503 SERVICE_UNAVAILABLE ---

	describe('503 SERVICE_UNAVAILABLE', () => {
		it('parse 503 avec message DB → ApiError SERVICE_UNAVAILABLE', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockResolvedValue(
				mockResponse(503, {
					error: {
						code: 'SERVICE_UNAVAILABLE',
						message: 'Serveur indisponible — vérifiez que la base de données est accessible',
					},
				}),
			);

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'SERVICE_UNAVAILABLE',
				message: 'Serveur indisponible — vérifiez que la base de données est accessible',
				status: 503,
			});
		});
	});

	// --- 401 sur URL exclue (login) — pas de refresh ---

	describe('401 sur URL auth exclue', () => {
		it('401 INVALID_CREDENTIALS sur /auth/login → pas de refresh, erreur retournée', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockResolvedValue(
				mockResponse(401, {
					error: { code: 'INVALID_CREDENTIALS', message: 'Identifiants invalides' },
				}),
			);

			await expect(
				apiClient.post('/api/v1/auth/login', { username: 'u', password: 'p' }),
			).rejects.toMatchObject({
				code: 'INVALID_CREDENTIALS',
				status: 401,
			});

			// Un seul appel fetch — pas de refresh
			expect(mockFetch).toHaveBeenCalledTimes(1);
		});
	});

	// --- 429 RATE_LIMITED ---

	describe('429 RATE_LIMITED', () => {
		it('parse 429 RATE_LIMITED → ApiError', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockResolvedValue(
				mockResponse(429, {
					error: { code: 'RATE_LIMITED', message: 'Trop de tentatives' },
				}),
			);

			await expect(
				apiClient.post('/api/v1/auth/login', { username: 'u', password: 'p' }),
			).rejects.toMatchObject({
				code: 'RATE_LIMITED',
				message: 'Trop de tentatives',
				status: 429,
			});
		});
	});

	// --- Guard anti-boucle infinie ---

	describe('guard anti-boucle', () => {
		it('retry après refresh retourne 401 → clearSession, pas de 2e refresh', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });

			mockFetch
				// 1er appel → 401 sur /api/v1/users
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } }),
				)
				// Refresh → OK
				.mockResolvedValueOnce(
					mockResponse(200, {
						accessToken: NEW_TOKEN,
						expiresIn: 900,
					}),
				)
				// CR Pass 3 BH3-M2 : doRefresh re-fetch /me post-refresh pour resync
				// `_currentUser`. Le re-fetch /me est best-effort — log warn si non-OK
				// mais ne fait pas échouer le refresh.
				.mockResolvedValueOnce(
					mockResponse(200, {
						userId: 1,
						username: 'test',
						role: 'Admin',
						expiresIn: 900,
					}),
				)
				// Retry sur /api/v1/users → encore 401
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } }),
				);

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNAUTHENTICATED',
				status: 401,
			});

			// Doit avoir fait 4 appels : requête initiale, refresh, /me re-sync, retry.
			// PAS de 2e refresh (le guard anti-boucle empêche un nouveau cycle refresh
			// après que le retry ait re-échoué).
			expect(mockFetch).toHaveBeenCalledTimes(4);
			const urls = mockFetch.mock.calls.map((c: unknown[]) => c[0] as string);
			expect(urls.filter((u) => u === '/api/v1/auth/refresh')).toHaveLength(1);
		});
	});

	// --- Réponse non-JSON ---

	describe('réponse non-JSON', () => {
		it('réponse HTML erreur proxy → ApiError UNKNOWN_ERROR', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockResolvedValue(mockNonJsonResponse(502));

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				status: 502,
			});
		});
	});

	// --- clearSession ---

	describe('clearSession', () => {
		it('nettoie le state sans appeler fetch', () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			expect(authState.isAuthenticated).toBe(true);

			authState.clearSession();

			expect(authState.isAuthenticated).toBe(false);
			expect(authState.currentUser).toBeNull();
			expect(authState.expiresIn).toBeNull();
			expect(mockFetch).not.toHaveBeenCalled();
		});
	});

	// --- Refresh réseau injoignable ---

	describe('refresh réseau injoignable', () => {
		it('refresh fetch échoue (réseau) → clearSession + redirect', async () => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });

			mockFetch
				.mockResolvedValueOnce(
					mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } }),
				)
				.mockRejectedValueOnce(new TypeError('Failed to fetch'));

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNAUTHENTICATED',
			});

			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
		});
	});

	// --- isApiError type guard ---

	// --- Story 28-2 (#520) : messages fabriqués par le client, traduits à la source ---

	describe('messages fabriqués par le client (Story 28-2, AC2/AC8)', () => {
		/** Catalogue allemand servi par `/api/v1/i18n/messages` (simulé). */
		const CATALOGUE_DE = {
			'error-network': 'Server nicht erreichbar. Überprüfen Sie Ihre Verbindung.',
			'error-timeout': 'Der Server antwortet nicht. Versuchen Sie es später erneut.',
			'error-server-status': 'Serverfehler ({ $status })',
			'error-unprocessable': 'Ein Wert wurde abgelehnt (Test).',
		};

		/** Charge un catalogue par le vrai `loadI18nMessages`, `fetch` simulé. */
		async function chargerCatalogue(messages: Record<string, string>): Promise<void> {
			mockFetch.mockResolvedValueOnce(mockResponse(200, { locale: 'de-CH', messages }));
			await loadI18nMessages();
		}

		beforeEach(() => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
		});

		afterEach(async () => {
			// `_messages` est un état de module : sans ce rechargement d'un
			// catalogue vide, les cas « sans catalogue » dépendraient de l'ordre.
			mockFetch.mockReset();
			await chargerCatalogue({});
		});

		it('sans catalogue : les replis français à l’identique de l’avant-story', async () => {
			mockFetch.mockRejectedValueOnce(new TypeError('Failed to fetch'));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'NETWORK_ERROR',
				message: 'Impossible de contacter le serveur. Vérifiez votre connexion.',
			});
			mockFetch.mockRejectedValueOnce(new DOMException('aborted', 'AbortError'));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'TIMEOUT',
				message: 'Le serveur ne répond pas. Réessayez ultérieurement.',
			});
			mockFetch.mockResolvedValueOnce(mockNonJsonResponse(502));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				message: 'Erreur serveur (502)',
			});
		});

		it('NETWORK_ERROR porte le texte du catalogue chargé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockRejectedValueOnce(new TypeError('Failed to fetch'));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'NETWORK_ERROR',
				status: 0,
				message: CATALOGUE_DE['error-network'],
			});
		});

		it('TIMEOUT porte le texte du catalogue chargé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockRejectedValueOnce(new DOMException('aborted', 'AbortError'));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'TIMEOUT',
				status: 0,
				message: CATALOGUE_DE['error-timeout'],
			});
		});

		it('réponse non JSON → error-server-status interpolé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(mockNonJsonResponse(502));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				status: 502,
				message: 'Serverfehler (502)',
			});
		});

		// --- Story 106-6 (#950) : un 422 sans description est dit en clair ---

		it('AC1 : 422 non JSON → error-unprocessable du catalogue chargé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(mockNonJsonResponse(422));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				status: 422,
				message: CATALOGUE_DE['error-unprocessable'],
			});
		});

		it('AC1 : sans catalogue, le repli français', async () => {
			mockFetch.mockResolvedValueOnce(mockNonJsonResponse(422));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				status: 422,
				message: expect.stringContaining('Une valeur saisie est refusée'),
			});
		});

		it('AC2 : 422 JSON sans `error` ou sans message → même message, code gardé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(mockResponse(422, { autre: 1 }));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				message: CATALOGUE_DE['error-unprocessable'],
			});
			mockFetch.mockResolvedValueOnce(mockResponse(422, { error: { code: 'X' } }));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'X',
				message: CATALOGUE_DE['error-unprocessable'],
			});
		});

		it('AC3 : 422 JSON avec message → le message du corps, inchangé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(
				mockResponse(422, { error: { code: 'REMINDER_SENT_BEFORE_LAST', message: 'Refus métier' } }),
			);
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'REMINDER_SENT_BEFORE_LAST',
				message: 'Refus métier',
			});
		});

		it.each([400, 413, 502, 503, 504])(
			'AC4 : %i non JSON → « Serverfehler (statut) », pas le message du 422',
			async (statut) => {
				await chargerCatalogue(CATALOGUE_DE);
				mockFetch.mockResolvedValueOnce(mockNonJsonResponse(statut));
				await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
					status: statut,
					message: `Serverfehler (${statut})`,
				});
			},
		);

		it('AC5 : le corps texte du 422 n’apparaît jamais dans le message', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			const texte = 'Failed to deserialize the JSON body: année hors de 1000 à 9999';
			mockFetch.mockResolvedValueOnce(
				new Response(texte, { status: 422, headers: { 'Content-Type': 'text/plain' } }),
			);
			const err = (await apiClient.get('/api/v1/users').catch((e: unknown) => e)) as { status: number; message: string };
			expect(err.status).toBe(422);
			expect(err.message).toBe(CATALOGUE_DE['error-unprocessable']);
			expect(err.message).not.toContain('Failed to deserialize');
			expect(err.message).not.toContain('1000 à 9999');
		});

		it('JSON sans `error` → error-server-status interpolé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(mockResponse(502, { autre: 1 }));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				message: 'Serverfehler (502)',
			});
		});

		it('JSON `{ error: { code } }` sans message → error-server-status interpolé', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(mockResponse(502, { error: { code: 'X' } }));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'X',
				message: 'Serverfehler (502)',
			});
		});

		it('JSON `{ error: { message } }` sans code → le message du corps, repris tel quel', async () => {
			await chargerCatalogue(CATALOGUE_DE);
			mockFetch.mockResolvedValueOnce(mockResponse(502, { error: { message: 'm' } }));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'UNKNOWN_ERROR',
				message: 'm',
			});
		});

		it('échec de loadI18nMessages lui-même : la promesse se résout, le repli français reste', async () => {
			mockFetch.mockRejectedValueOnce(new TypeError('Failed to fetch'));
			await expect(loadI18nMessages()).resolves.toBeUndefined();
			mockFetch.mockRejectedValueOnce(new TypeError('Failed to fetch'));
			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({
				code: 'NETWORK_ERROR',
				message: 'Impossible de contacter le serveur. Vérifiez votre connexion.',
			});
		});
	});

	describe('isApiError', () => {
		it('retourne true pour un ApiError valide', () => {
			expect(isApiError({ code: 'FORBIDDEN', message: 'Non', status: 403 })).toBe(true);
		});

		it('retourne false pour un Error standard', () => {
			expect(isApiError(new Error('boom'))).toBe(false);
		});

		it('retourne false pour null/undefined/string', () => {
			expect(isApiError(null)).toBe(false);
			expect(isApiError(undefined)).toBe(false);
			expect(isApiError('error')).toBe(false);
		});
	});

	// --- Story 10.3 : retry exponentiel + apiHealth degraded ---

	describe('retry exponentiel + apiHealth (Story 10.3)', () => {
		const FAST_DELAYS = [10, 10, 10, 10] as const;

		beforeEach(() => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			// Active le retry exponentiel avec délais accélérés (10ms × 4)
			(window as unknown as { __KESH_RETRY_DELAYS: readonly number[] }).__KESH_RETRY_DELAYS =
				FAST_DELAYS;
			vi.useFakeTimers();
		});

		afterEach(() => {
			vi.useRealTimers();
		});

		it("(a) GET avec NETWORK_ERROR puis 200 au 2e essai → succès retourné, setDegraded puis clearDegraded", async () => {
			mockFetch
				.mockRejectedValueOnce(new TypeError('Failed to fetch'))
				.mockResolvedValueOnce(mockResponse(200, { data: 'ok' }));

			const promise = apiClient.get<{ data: string }>('/api/v1/users');
			// Avance le 1er délai (10ms) pour déclencher la 2e tentative
			await vi.advanceTimersByTimeAsync(FAST_DELAYS[0]);

			const result = await promise;
			expect(result).toEqual({ data: 'ok' });
			expect(mockFetch).toHaveBeenCalledTimes(2);
			expect(mockApiHealth.setDegraded).toHaveBeenCalled();
			expect(mockApiHealth.clearDegraded).toHaveBeenCalled();
		});

		it("(b) GET avec 5× NETWORK_ERROR → throw NETWORK_ERROR, setDegraded, clearDegraded non-appelé", async () => {
			mockFetch.mockRejectedValue(new TypeError('Failed to fetch'));

			const promise = apiClient.get('/api/v1/users');
			// Détache le rejet pour éviter unhandled rejection pendant les advance
			const expectation = expect(promise).rejects.toMatchObject({
				code: 'NETWORK_ERROR',
				status: 0,
			});
			// Avance les 4 délais de retry pour épuiser les 5 tentatives totales
			for (const delay of FAST_DELAYS) {
				await vi.advanceTimersByTimeAsync(delay);
			}
			await expectation;

			expect(mockFetch).toHaveBeenCalledTimes(5);
			expect(mockApiHealth.setDegraded).toHaveBeenCalled();
			expect(mockApiHealth.clearDegraded).not.toHaveBeenCalled();
		});

		it("(c) POST avec NETWORK_ERROR → throw immédiatement (pas de retry), setDegraded appelé", async () => {
			mockFetch.mockRejectedValue(new TypeError('Failed to fetch'));

			await expect(apiClient.post('/api/v1/users', { name: 'x' })).rejects.toMatchObject({
				code: 'NETWORK_ERROR',
				status: 0,
			});

			expect(mockFetch).toHaveBeenCalledTimes(1);
			expect(mockApiHealth.setDegraded).toHaveBeenCalled();
			expect(mockApiHealth.clearDegraded).not.toHaveBeenCalled();
		});

		it("(d) GET avec 503 puis 200 au 2e essai → retry déclenché, succès", async () => {
			mockFetch
				.mockResolvedValueOnce(
					mockResponse(503, {
						error: { code: 'SERVICE_UNAVAILABLE', message: 'DB down' },
					}),
				)
				.mockResolvedValueOnce(mockResponse(200, { data: 'recovered' }));

			const promise = apiClient.get<{ data: string }>('/api/v1/users');
			await vi.advanceTimersByTimeAsync(FAST_DELAYS[0]);

			const result = await promise;
			expect(result).toEqual({ data: 'recovered' });
			expect(mockFetch).toHaveBeenCalledTimes(2);
			expect(mockApiHealth.setDegraded).toHaveBeenCalled();
			expect(mockApiHealth.clearDegraded).toHaveBeenCalled();
		});

		it("(e) GET avec TIMEOUT puis 200 au 2e essai → retry déclenché, setDegraded, clearDegraded", async () => {
			// Pass 1 code review F2 : couvre le path TIMEOUT (AbortError de fetchWithTimeout)
			// du retry exponentiel. Le path NETWORK_ERROR (tests a, b, c) et 503 (test d)
			// étaient déjà couverts, mais TIMEOUT (DOMException AbortError) partage la même
			// branche `catch (err)` dans `fetchWithRetry` ligne 266 — sans test dédié, une
			// régression future qui exclurait AbortError du retry passerait silencieusement.
			mockFetch
				.mockImplementationOnce(
					() =>
						new Promise((_, reject) => {
							reject(new DOMException('The operation was aborted', 'AbortError'));
						}),
				)
				.mockResolvedValueOnce(mockResponse(200, { data: 'recovered-timeout' }));

			const promise = apiClient.get<{ data: string }>('/api/v1/users');
			await vi.advanceTimersByTimeAsync(FAST_DELAYS[0]);

			const result = await promise;
			expect(result).toEqual({ data: 'recovered-timeout' });
			expect(mockFetch).toHaveBeenCalledTimes(2);
			expect(mockApiHealth.setDegraded).toHaveBeenCalled();
			expect(mockApiHealth.clearDegraded).toHaveBeenCalled();
		});
	});

	// --- Story 36-5 (#931, KF-056) — le maintien de session pendant une restauration ---

	describe('Story 36-5 — sous maintien, un 401 ne renvoie pas à la connexion', () => {
		const HOLD_MS = 3_600_000;
		const unauth = () => mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } });
		const refreshRefused = () =>
			mockResponse(401, { error: { code: 'INVALID_REFRESH_TOKEN', message: 'Session expirée' } });
		const refreshOk = () => mockResponse(200, { accessToken: NEW_TOKEN, expiresIn: 900 });
		const meOk = () => mockResponse(200, { userId: 1, username: 'test', role: 'Admin', expiresIn: 900 });

		beforeEach(() => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
		});

		afterEach(() => {
			// L'état du maintien vit au module : un test qui le pose le lève.
			authState.releaseRestoreHold();
		});

		it('AC1 (a) : 401, renouvellement tenté et refusé ⇒ UNAUTHENTICATED, sans effacement ni redirection', async () => {
			authState.holdForRestore(HOLD_MS);
			mockFetch.mockResolvedValueOnce(unauth()).mockResolvedValueOnce(refreshRefused());

			await expect(apiClient.post('/api/v1/auth/activity', { idleMs: 0 })).rejects.toMatchObject({
				code: 'UNAUTHENTICATED',
				status: 401,
			});
			expect(mockFetch.mock.calls[1][0]).toBe('/api/v1/auth/refresh');
			expect(authState.isAuthenticated).toBe(true);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('AC1 (b) : 401 puis renouvellement réussi ⇒ le même FormData est rejoué, la réponse rendue', async () => {
			authState.holdForRestore(HOLD_MS);
			mockFetch
				.mockResolvedValueOnce(unauth())
				.mockResolvedValueOnce(refreshOk())
				.mockResolvedValueOnce(meOk())
				.mockResolvedValueOnce(mockResponse(200, { filesRestored: 2 }));
			const form = new FormData();
			form.append('file', new Blob(['PK']), 'inst.keshbackup');

			const result = await apiClient.postFormData<{ filesRestored: number }>(
				'/api/v1/admin/full-import',
				form,
				{ retry: false },
			);
			expect(result).toEqual({ filesRestored: 2 });
			expect(mockFetch).toHaveBeenCalledTimes(4);
			expect(mockFetch.mock.calls[3][0]).toBe('/api/v1/admin/full-import');
			expect((mockFetch.mock.calls[3][1] as RequestInit).body).toBe(form);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('AC1 bis : un renouvellement réussi (login() appelé) ne lève pas le maintien', async () => {
			authState.holdForRestore(HOLD_MS);
			const loginSpy = vi.spyOn(authState, 'login');
			mockFetch
				.mockResolvedValueOnce(unauth())
				.mockResolvedValueOnce(refreshOk())
				.mockResolvedValueOnce(meOk())
				.mockResolvedValueOnce(mockResponse(200, { ok: true }))
				.mockResolvedValueOnce(unauth())
				.mockResolvedValueOnce(refreshRefused());

			await expect(apiClient.get('/api/v1/users')).resolves.toEqual({ ok: true });
			expect(loginSpy).toHaveBeenCalled();
			expect(authState.restoreHold).toBe(true);

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(authState.isAuthenticated).toBe(true);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('AC5 bis (a) : à l’échéance du maintien, un 401 refusé efface et redirige comme hors maintien', async () => {
			vi.useFakeTimers({ toFake: ['Date'] });
			vi.setSystemTime(1_000_000);
			authState.holdForRestore(60_000);
			vi.setSystemTime(1_060_000);
			mockFetch.mockResolvedValueOnce(unauth()).mockResolvedValueOnce(refreshRefused());

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
		});

		it('AC5 (a) : maintien levé (démontage du panneau) ⇒ un 401 refusé redirige', async () => {
			authState.holdForRestore(HOLD_MS);
			authState.releaseRestoreHold();
			mockFetch.mockResolvedValueOnce(unauth()).mockResolvedValueOnce(refreshRefused());

			await expect(apiClient.get('/api/v1/users')).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
		});

		it('AC5 bis (b) : expireSession() efface l’état puis mène à /login?reason=session_expired', () => {
			const clear = vi.spyOn(authState, 'clearSession');
			expireSession();
			expect(clear).toHaveBeenCalledTimes(1);
			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
			expect(clear.mock.invocationCallOrder[0]).toBeLessThan(
				locationReplaceMock.mock.invocationCallOrder[0],
			);
		});
	});

	// --- Story 120-5b (#2288) — l'attente du renouvellement est bornée, jamais le renouvellement ---

	describe('Story 120-5b (#2288) — un serveur muet au renouvellement', () => {
		const REGLEMENT = '/api/v1/invoices/5/settlements';
		const unauth = () => mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } });
		const refreshOk = () => mockResponse(200, { expiresIn: 900 });
		const refreshRefuse = () =>
			mockResponse(401, { error: { code: 'INVALID_REFRESH_TOKEN', message: 'Session expirée' } });
		const meOk = () => mockResponse(200, { userId: 1, username: 'test', role: 'Admin', expiresIn: 900 });
		const DELAI_DEPASSE = {
			code: 'SESSION_RENEWAL_TIMEOUT',
			status: 0,
			message: 'Le serveur ne répond pas. Réessayez ultérieurement.',
		};

		/** Les réponses retenues, dans l'ordre où elles ont été demandées. */
		let retenues: Array<{ url: string; repondre: (r: Response) => void }>;
		/** Les adresses dont la réponse est retenue ; les autres répondent selon `repondeur`. */
		let muettes: Set<string>;

		const appels = (url: string) => mockFetch.mock.calls.filter((c: unknown[]) => c[0] === url);
		const avancer = (ms: number) => vi.advanceTimersByTimeAsync(ms);

		/** Répond à la plus ancienne réponse retenue pour `url`, et laisse les promesses se résoudre. */
		async function repondre(url: string, r: Response): Promise<void> {
			const i = retenues.findIndex((x) => x.url === url);
			expect(i, `aucune réponse retenue pour ${url}`).toBeGreaterThanOrEqual(0);
			retenues.splice(i, 1)[0].repondre(r);
			await avancer(0);
		}

		/** L'issue d'un appel, lue sans l'attendre : un rejet n'est jamais « non traité ». */
		function suivre(p: Promise<unknown>) {
			const suivi: { etat: 'en attente' | 'rendu' | 'rejeté'; valeur?: unknown } = { etat: 'en attente' };
			p.then(
				(v) => Object.assign(suivi, { etat: 'rendu', valeur: v }),
				(e) => Object.assign(suivi, { etat: 'rejeté', valeur: e }),
			);
			return suivi;
		}

		beforeEach(() => {
			vi.useFakeTimers();
			retenues = [];
			muettes = new Set(['/api/v1/auth/refresh']);
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			mockFetch.mockImplementation((url: string) => {
				if (muettes.has(url)) {
					return new Promise<Response>((r) => retenues.push({ url, repondre: r }));
				}
				if (url === '/api/v1/auth/refresh') return Promise.resolve(refreshOk());
				if (url === '/api/v1/auth/me') return Promise.resolve(meOk());
				// Toute autre adresse : 401 au premier appel, 200 ensuite.
				return Promise.resolve(appels(url).length <= 1 ? unauth() : mockResponse(200, { ok: true }));
			});
		});

		afterEach(async () => {
			// Le renouvellement partagé est un état du module : il ne passe pas au test suivant.
			muettes.clear();
			while (retenues.length > 0) await repondre(retenues[0].url, refreshRefuse());
			authState.releaseRestoreHold();
		});

		it('1. /auth/refresh muet : à 30 s la requête le dit, sans déconnecter ni abandonner le renouvellement', async () => {
			const suivi = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(29_999);
			expect(suivi.etat).toBe('en attente');
			expect(mockApiHealth.setDegraded).not.toHaveBeenCalled();
			await avancer(1);

			expect(suivi).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });
			// Le 401 prouve que rien n'a été écrit : l'issue est connue.
			expect(isUnknownOutcome(suivi.valeur)).toBe(false);
			expect(isSettlementOutcomeUnknown(suivi.valeur)).toBe(false);
			expect(mockApiHealth.isDegraded).toBe(true);
			expect(authState.isAuthenticated).toBe(true);
			expect(locationReplaceMock).not.toHaveBeenCalled();
			expect(appels(REGLEMENT)).toHaveLength(1);
			// L'application n'abandonne jamais un renouvellement : aucun `signal`.
			expect(appels('/api/v1/auth/refresh')).toHaveLength(1);
			expect((appels('/api/v1/auth/refresh')[0][1] as RequestInit).signal).toBeUndefined();
		});

		it('1 bis. un téléchargement (getBlob) s’arrête de même à 30 s', async () => {
			const suivi = suivre(apiClient.getBlob('/api/v1/invoices/5/pdf'));
			await avancer(30_000);
			expect(suivi).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });
			expect(authState.isAuthenticated).toBe(true);
		});

		it('2. /auth/refresh répond, /auth/me muet : même résultat à 30 s', async () => {
			muettes = new Set(['/api/v1/auth/me']);
			const suivi = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(30_000);

			expect(suivi).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });
			expect(mockApiHealth.isDegraded).toBe(true);
			expect(authState.isAuthenticated).toBe(true);
			expect(locationReplaceMock).not.toHaveBeenCalled();
			expect(appels(REGLEMENT)).toHaveLength(1);
		});

		it('3. réussi à 40 s : la requête abandonnée n’est jamais renvoyée ; la suivante aboutit, un seul renouvellement', async () => {
			const suivi = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(40_000);
			expect(suivi).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });

			muettes.clear();
			await repondre('/api/v1/auth/refresh', refreshOk());
			await avancer(60_000);
			// L'écriture n'est pas partie une seconde fois dans le dos de l'utilisateur.
			expect(appels(REGLEMENT)).toHaveLength(1);
			expect(authState.isAuthenticated).toBe(true);
			expect(locationReplaceMock).not.toHaveBeenCalled();

			await expect(apiClient.post(REGLEMENT, { amount: '10.00' })).resolves.toEqual({ ok: true });
			expect(appels(REGLEMENT)).toHaveLength(2);
			expect(appels('/api/v1/auth/refresh')).toHaveLength(1);
		});

		it('4. refusé à 40 s, sans autre requête : l’erreur à 30 s, puis la session se termine', async () => {
			const suivi = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(30_000);
			expect(suivi).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });
			await avancer(10_000);
			expect(authState.isAuthenticated).toBe(true);

			await repondre('/api/v1/auth/refresh', refreshRefuse());
			expect(authState.isAuthenticated).toBe(false);
			expect(locationReplaceMock).toHaveBeenCalledTimes(1);
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
			expect(appels(REGLEMENT)).toHaveLength(1);
		});

		it('4 bis. la même sous maintien de restauration : l’erreur, et rien d’autre', async () => {
			authState.holdForRestore(3_600_000);
			const suivi = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(40_000);
			expect(suivi).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });

			await repondre('/api/v1/auth/refresh', refreshRefuse());
			expect(authState.isAuthenticated).toBe(true);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('5. une seconde requête partie à 35 s s’arrête à 65 s, sans second renouvellement', async () => {
			const premiere = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(35_000);
			expect(premiere.etat).toBe('rejeté');

			const seconde = suivre(apiClient.get('/api/v1/users'));
			await avancer(29_999);
			expect(seconde.etat).toBe('en attente');
			await avancer(1);
			expect(seconde).toEqual({ etat: 'rejeté', valeur: DELAI_DEPASSE });
			expect(appels('/api/v1/auth/refresh')).toHaveLength(1);
		});

		// Témoin, déjà vert avant le correctif : à temps, rien ne change.
		it('témoin : réponse à 29 s, la requête est rejouée une fois ; ni bandeau, ni minuteur oublié', async () => {
			const suivi = suivre(apiClient.post(REGLEMENT, { amount: '10.00' }));
			await avancer(29_000);
			await repondre('/api/v1/auth/refresh', refreshOk());
			expect(suivi).toEqual({ etat: 'rendu', valeur: { ok: true } });
			expect(appels(REGLEMENT)).toHaveLength(2);
			expect(mockApiHealth.setDegraded).not.toHaveBeenCalled();
			expect(vi.getTimerCount()).toBe(0);
		});
	});

	// --- Story 120-5b (#903) — pendant la fermeture pour inactivité, un 401 n'en change pas le motif ---

	describe('Story 120-5b (#903) — un 401 pendant la fermeture pour inactivité', () => {
		const ENVOI = '/api/v1/invoices/5/settlements';
		const unauth = () => mockResponse(401, { error: { code: 'UNAUTHENTICATED', message: '' } });
		const refreshOk = () => mockResponse(200, { expiresIn: 900 });
		const meOk = () => mockResponse(200, { userId: 1, username: 'test', role: 'Admin', expiresIn: 900 });
		const appels = (url: string) => mockFetch.mock.calls.filter((c: unknown[]) => c[0] === url);

		let repondreRefresh: (r: Response) => void;
		let repondreMe: (r: Response) => void;

		beforeEach(() => {
			authState.login({ userId: '1', username: 'test', role: 'Admin', expiresIn: 900 });
			repondreRefresh = () => {};
			repondreMe = () => {};
			mockFetch.mockImplementation((url: string) => {
				if (url === '/api/v1/auth/refresh') return new Promise<Response>((r) => (repondreRefresh = r));
				if (url === '/api/v1/auth/me') return new Promise<Response>((r) => (repondreMe = r));
				// 401 au premier appel, 200 ensuite : un rejeu se verrait.
				return Promise.resolve(appels(url).length <= 1 ? unauth() : mockResponse(200, { ok: true }));
			});
		});

		afterEach(async () => {
			// Vide le renouvellement partagé (état du module), puis lève le drapeau.
			repondreRefresh(unauth());
			await new Promise((r) => setTimeout(r, 0));
			repondreMe(unauth());
			await new Promise((r) => setTimeout(r, 0));
			authState.idleClosing = false;
		});

		/**
		 * Une écriture refusée en 401, rendue une fois son renouvellement en vol. Dans un objet :
		 * une promesse rendue nue par une fonction `async` serait attendue.
		 */
		async function envoiEnRenouvellement(): Promise<{ envoi: Promise<unknown> }> {
			const envoi = apiClient.post(ENVOI, { amount: '10.00' });
			envoi.catch(() => {});
			await vi.waitFor(() => expect(appels('/api/v1/auth/refresh')).toHaveLength(1));
			return { envoi };
		}

		it('un 401 ne lance aucun renouvellement et ne redirige pas', async () => {
			authState.idleClosing = true;
			const envoi = apiClient.post(ENVOI, { amount: '10.00' });
			envoi.catch(() => {});
			await new Promise((r) => setTimeout(r, 0));
			expect(appels('/api/v1/auth/refresh')).toHaveLength(0);
			await expect(envoi).rejects.toMatchObject({ code: 'UNAUTHENTICATED', status: 401 });
			expect(appels(ENVOI)).toHaveLength(1);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('un renouvellement en vol qui réussit : ni /auth/me, ni login(), ni rejeu', async () => {
			const { envoi } = await envoiEnRenouvellement();
			const login = vi.spyOn(authState, 'login');
			authState.idleClosing = true;
			repondreRefresh(refreshOk());
			await new Promise((r) => setTimeout(r, 0));
			expect(appels('/api/v1/auth/me')).toHaveLength(0);
			await expect(envoi).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(login).not.toHaveBeenCalled();
			expect(appels(ENVOI)).toHaveLength(1);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		// Le drapeau posé pendant la relecture de /me : réussie, refusée ou coupée, aucune n'a de suite.
		it.each([
			['200', () => repondreMe(meOk())],
			['503', () => repondreMe(mockResponse(503, {}))],
			['réseau coupé', () => repondreMe(Promise.reject(new TypeError('Failed to fetch')) as unknown as Response)],
		])('fermeture commencée pendant /auth/me (%s) : ni login(), ni rejeu', async (_nom, repondre) => {
			vi.spyOn(console, 'warn').mockImplementation(() => {});
			const { envoi } = await envoiEnRenouvellement();
			repondreRefresh(refreshOk());
			await vi.waitFor(() => expect(appels('/api/v1/auth/me')).toHaveLength(1));
			const login = vi.spyOn(authState, 'login');
			authState.idleClosing = true;
			repondre();
			await expect(envoi).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(login).not.toHaveBeenCalled();
			expect(appels(ENVOI)).toHaveLength(1);
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('un renouvellement en vol qui échoue ne redirige pas', async () => {
			const { envoi } = await envoiEnRenouvellement();
			authState.idleClosing = true;
			repondreRefresh(unauth());
			await expect(envoi).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(locationReplaceMock).not.toHaveBeenCalled();
		});

		it('témoin, drapeau à faux : un renouvellement refusé mène toujours à session_expired', async () => {
			const { envoi } = await envoiEnRenouvellement();
			repondreRefresh(unauth());
			await expect(envoi).rejects.toMatchObject({ code: 'UNAUTHENTICATED' });
			expect(locationReplaceMock).toHaveBeenCalledWith('/login?reason=session_expired');
		});

		// Une session « rester connecté » ne démarre pas `sessionIdle` : sans cela, un drapeau resté
		// posé (page de connexion non chargée) la priverait de tout renouvellement.
		it('clearSession() garde le drapeau ; une nouvelle connexion le lève', () => {
			authState.idleClosing = true;
			authState.clearSession({ broadcast: false });
			expect(authState.idleClosing).toBe(true);
			authState.login(
				{ userId: '1', username: 'test', role: 'Admin', expiresIn: 900, rememberDevice: true },
				{ broadcast: false },
			);
			expect(authState.idleClosing).toBe(false);
		});
	});
});
