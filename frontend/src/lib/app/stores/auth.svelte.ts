/**
 * Store d'authentification global (Svelte 5 runes) — Story 10-5 refactor.
 *
 * Pattern objet avec getters — l'export direct `$state` est non
 * réassignable depuis un importeur (voir Story 1.9 pattern mode.svelte.ts).
 *
 * Story 10-5 (D5 acté) : `_accessToken` et `_refreshToken` ne sont plus
 * stockés. Les tokens sont en cookies `HttpOnly` + `Secure` + `SameSite=Strict`
 * inaccessibles au JavaScript ; depuis la story 113-2 (#2070), le jeton de
 * renouvellement n'apparaît plus dans aucun corps de réponse. `_currentUser` est peuplé depuis le body de
 * la réponse `/login` (D6 — body étendu avec `userId/username/role`) ou via
 * un fetch `/api/v1/auth/me` au boot (`hydrate()` — restaure l'identité
 * sans pouvoir décoder le JWT).
 *
 * `isAuthenticated` getter dépend de `_currentUser !== null` (D5).
 */

import { resetVatRatesCache } from '$lib/features/vat-rates';
import { reinitialiserActivites } from '$lib/features/vat-activities/vat-activities-store.svelte';
import { apiHealth } from '$lib/shared/utils/api-health.svelte';
// Story v0172-session (C-v0172s-26) — import statique : le cycle
// `auth.svelte.ts` → `vat-rates` → `api-client.ts` → `auth.svelte.ts` existait
// déjà ; aucun des modules n'emploie l'autre au niveau supérieur. Story 86-2 : le
// magasin des activités (`vat-activities.api` → `api-client.ts`) entre dans le même cycle,
// sans emploi au niveau supérieur non plus.
import { REQUEST_TIMEOUT_MS, tryRefresh } from '$lib/shared/utils/api-client';

/**
 * Story 86-2 (C-2-4, #2166) — vide les caches tenus par société : les taux de TVA et le magasin
 * des activités. La société est celle de l'utilisateur (portée par son jeton) : une autre société
 * n'entre dans un onglet que par un changement d'identité — `clearSession()`, `logout()`,
 * `login()` d'un **autre** utilisateur, ou la diffusion `auth-change` d'un autre onglet (suivie
 * d'un `hydrate()` qui lit `/me` sans passer par les deux premiers). Le `login()` du même
 * utilisateur (renouvellement silencieux de la session) ne vide rien.
 */
function viderCachesDeSociete(): void {
	resetVatRatesCache();
	reinitialiserActivites();
}

/**
 * CR Pass 3 ECH3-M4 — `BroadcastChannel` singleton pour la synchronisation
 * cross-tab du state d'authentification. Tab1 émet `{ type: 'auth-change' }`
 * sur login/logout/clearSession ; les autres tabs reçoivent l'event, resettent
 * `_hydrated = false`, puis `hydrate()` se re-déclenche pour resync le state
 * depuis le serveur (cookie HttpOnly partagé pour le domaine, le state JS
 * peut diverger sans cette synchronisation).
 *
 * Fallback `null` si l'API n'est pas disponible (SSR / browsers sans
 * BroadcastChannel — Chrome 54+, Firefox 38+, Safari 15.4+, sufficient v0.1).
 * Tests Vitest jsdom : `BroadcastChannel` peut être indéfini selon la version
 * — le code tolère.
 */
const AUTH_BROADCAST_CHANNEL_NAME = 'kesh:auth';
const authBroadcast: BroadcastChannel | null =
	typeof window !== 'undefined' && typeof BroadcastChannel !== 'undefined'
		? new BroadcastChannel(AUTH_BROADCAST_CHANNEL_NAME)
		: null;

export interface CurrentUser {
	/** `sub` du JWT — user_id (i64 sérialisé en string côté backend). */
	userId: string;
	/** Username pour affichage UI (Story 10-5 D6 — récupéré depuis body /login ou /me). */
	username: string;
	/** Rôle RBAC : `Admin`, `Comptable`, `Consultation`. */
	role: string;
}

let _expiresIn = $state<number | null>(null);
let _currentUser = $state<CurrentUser | null>(null);
let _hydrated = false;

/**
 * Story v0172-session (0.17.3, C-v0172s-50) — **transit** des champs
 * d'inactivité de la dernière réponse de connexion, de renouvellement ou de
 * `/me`, que le layout racine passe à `sessionIdle.start()`. La durée N et
 * l'échéance sont tenues par le module `session-idle`, non ici.
 */
let _idleTimeoutMinutes: number | undefined = undefined;
let _idleExpiresIn: number | null | undefined = undefined;

/**
 * Story 2067b (#2073, S22) — la session est-elle « rester connecté » ? Lue de la
 * réponse de connexion, de renouvellement (`/me` relu par `doRefresh`) ou de `/me`
 * (`hydrate()`, que la diffusion `auth-change` relance dans les autres onglets).
 * **Réactive (`$state`)**, contrairement aux champs de transit ci-dessus : le
 * layout racine s'y abonne pour arrêter ou redémarrer le suivi d'activité.
 */
let _rememberDevice = $state<boolean>(false);

/**
 * Story 36-5 (#931, KF-056) — échéance (ms) du **maintien de session pendant
 * une restauration**, `null` sans maintien. Non réactif, propre à l'onglet
 * (état de module : un rechargement le perd). Posé et réarmé par le panneau
 * de restauration seul (`holdForRestore`) ; levé par `releaseRestoreHold()`,
 * `logout()` et `clearSession()` — **jamais par `login()`**, que le
 * renouvellement réussi appelle (`api-client.ts`, `doRefresh`) : sinon un
 * renouvellement pendant l'import l'effacerait. `hydrate()` ne le lève pas non
 * plus (revue P1, B1-2) : relancé par la diffusion `auth-change` d'un autre
 * onglet, il efface l'identité sans rediriger — le compte rendu reste lu, et le
 * maintien s'éteint par le panneau ou à son échéance (fiche 36-5, *Hors
 * périmètre*). Sous maintien, le chemin 401 du client ne renvoie pas à la
 * connexion et le module de session ne ferme pas au-delà de l'échéance
 * d'inactivité ; il n'étend rien au serveur.
 */
let _restoreHoldUntil: number | null = null;

/**
 * Story 120-5b (#903) — la fermeture pour inactivité est en cours dans cet onglet
 * (non réactif). Posé par `session-idle` dès le début de la fermeture ; levé par
 * `sessionIdle.start()`, et, puisqu'une session « rester connecté » ne démarre pas
 * `sessionIdle`, par `login()` et par `hydrate()` quand `/me` rend une telle session.
 * Jamais à la réception d'`auth-change` : une déconnexion émet le même message. **`clearSession()` ne le lève pas** : la course
 * reviendrait entre l'effacement et le chargement de la page de connexion. Tant
 * qu'il est posé, le client d'API ne renouvelle rien et n'annonce pas une session
 * expirée (`api-client.ts`, `sharedRefresh`, `doRefresh`, `refreshTokens`).
 */
let _idleClosing = false;

/**
 * Story v011-5 — flag « setup-required » set à `true` quand `/me` ou tout autre
 * route protégée retourne `423 Locked` (table `users` vide côté backend, le
 * 1er admin n'a pas encore été créé via `/setup`). Le `+layout.ts` racine
 * inspecte ce flag au boot et redirige vers `/setup` ; `clearSession()` et
 * `login()` le resettent à `false` (un login réussi implique que les users
 * existent → state cohérent).
 */
let _setupRequired = $state<boolean>(false);

/**
 * Story 10-5 : constantes STORAGE_KEY_* conservées comme **defensive cleanup**
 * pour purger les sessions pre-Story 10-5 qui auraient persisté ces clés dans
 * localStorage avant le déploiement de cette version. À retirer dans une
 * release v0.2+ une fois tous les utilisateurs migrés.
 */
export const STORAGE_KEY_ACCESS_TOKEN = 'kesh:auth:accessToken';
export const STORAGE_KEY_REFRESH_TOKEN = 'kesh:auth:refreshToken';
export const STORAGE_KEY_EXPIRES_IN = 'kesh:auth:expiresIn';

/** Body de réponse `POST /api/v1/auth/login` (D6 acté). */
export interface LoginPayload {
	userId: string;
	username: string;
	role: string;
	expiresIn: number;
	/** Story v0172-session — la durée d'inactivité N (minutes), si le serveur la dit. */
	idleTimeoutMinutes?: number;
	/** Story v0172-session — secondes restantes avant l'échéance (`null` : jeton sans échéance). */
	idleExpiresIn?: number | null;
	/**
	 * Story 2067b — la session est-elle « rester connecté » (réponse du serveur,
	 * passée brute ; absent vaut `false`) ?
	 */
	rememberDevice?: boolean;
}

/** Le marqueur d'une fermeture pour inactivité : `/login?reason=idle`. */
function isIdleClosurePage(): boolean {
	if (typeof window === 'undefined') return false;
	return (
		window.location.pathname === '/login' &&
		new URLSearchParams(window.location.search).get('reason') === 'idle'
	);
}

export const authState = {
	get expiresIn(): number | null {
		return _expiresIn;
	},
	get currentUser(): CurrentUser | null {
		return _currentUser;
	},
	get isAuthenticated(): boolean {
		// Story 10-5 D5 : dépend de _currentUser (les tokens sont en cookies HttpOnly).
		return _currentUser !== null;
	},
	/** Story v011-5 — true si `/me` ou autre route protégée retourne 423 Locked. */
	get isSetupRequired(): boolean {
		return _setupRequired;
	},
	/** Story v0172-session — transit : N reçu du serveur (non réactif). */
	get idleTimeoutMinutes(): number | undefined {
		return _idleTimeoutMinutes;
	},
	/** Story v0172-session — transit : secondes restantes avant l'échéance (non réactif). */
	get idleExpiresIn(): number | null | undefined {
		return _idleExpiresIn;
	},
	/** Story 2067b — vrai pour une session « rester connecté » (réactif). */
	get rememberDevice(): boolean {
		return _rememberDevice;
	},

	/** Story 36-5 (#931) — vrai tant que le maintien de restauration n'est ni levé ni échu. */
	get restoreHold(): boolean {
		return _restoreHoldUntil !== null && Date.now() < _restoreHoldUntil;
	},
	/**
	 * Story 36-5 (#931) — pose ou réarme le maintien pour `durationMs` à partir de
	 * maintenant ; **remplace** toute échéance précédente, plus longue ou plus courte.
	 */
	holdForRestore(durationMs: number): void {
		_restoreHoldUntil = Date.now() + durationMs;
	},
	/**
	 * Story 36-5 (#931, revue P1, E1-2) — ramène l'échéance du maintien à au plus
	 * `durationMs` à partir de maintenant ; ne l'allonge jamais, et ne pose rien
	 * sans maintien.
	 */
	shortenRestoreHold(durationMs: number): void {
		if (_restoreHoldUntil === null) return;
		_restoreHoldUntil = Math.min(_restoreHoldUntil, Date.now() + durationMs);
	},
	/** Story 36-5 (#931) — lève le maintien. Idempotente. */
	releaseRestoreHold(): void {
		_restoreHoldUntil = null;
	},

	/** Story 120-5b (#903) — vrai pendant la fermeture pour inactivité de cet onglet. */
	get idleClosing(): boolean {
		return _idleClosing;
	},
	set idleClosing(value: boolean) {
		_idleClosing = value;
	},

	/**
	 * Set l'état authentifié depuis le body de réponse `/login` ou `/me`.
	 * Le navigateur a déjà set les cookies HttpOnly via les headers Set-Cookie
	 * du backend — pas besoin de stocker les tokens côté JS.
	 *
	 * CR Pass 3 ECH3-M2 : `_hydrated = false` au début pour symétrie avec
	 * `clearSession()` / `logout()` (qui resettent aussi `_hydrated`). Sans
	 * ça, un boot 401 → login intra-SPA → futur `hydrate()` aurait early-
	 * return malgré un state à re-syncer côté serveur. Le re-set à `true`
	 * en fin signale « state synchronisé via login payload, pas besoin de /me ».
	 *
	 * CR Pass 3 ECH3-M4 : broadcast `auth-change` cross-tab pour que les
	 * autres tabs resync via `hydrate()`.
	 */
	login(payload: LoginPayload, options?: { broadcast?: boolean }) {
		// Story 86-2 (C-2-4, #2166) : une autre identité (ou aucune avant) vide les caches de
		// société ; le renouvellement silencieux (même utilisateur) les garde.
		if (_currentUser?.userId !== payload.userId) viderCachesDeSociete();
		_hydrated = false;
		_idleClosing = false; // Story 120-5b : une session neuve (`doRefresh` n'arrive pas ici drapeau posé)
		_currentUser = {
			userId: payload.userId,
			username: payload.username,
			role: payload.role,
		};
		_expiresIn = payload.expiresIn;
		_idleTimeoutMinutes = payload.idleTimeoutMinutes;
		_idleExpiresIn = payload.idleExpiresIn;
		_rememberDevice = payload.rememberDevice === true; // Story 2067b
		// Story v011-5 — un login réussi implique que les users existent côté
		// backend → state cohérent. Reset le flag (cas use : setup réussit dans
		// une autre tab → broadcast → cette tab re-hydrate via login()).
		_setupRequired = false;
		_hydrated = true;
		if (options?.broadcast !== false) {
			authBroadcast?.postMessage({ type: 'auth-change' });
		}
	},

	/**
	 * Met à jour `expiresIn` après un refresh proactif réussi (T6.7).
	 * Pas d'effet sur `_currentUser` (même utilisateur, juste JWT refreshed).
	 */
	updateExpiresIn(expiresIn: number) {
		_expiresIn = expiresIn;
	},

	/**
	 * Nettoie le state d'authentification SANS appeler l'API logout.
	 * Utilisé quand le refresh a échoué (le cookie est déjà invalidé côté
	 * serveur, inutile d'appeler logout).
	 *
	 * CR Pass 1 M2 : réinitialise `_hydrated = false` pour permettre un
	 * éventuel ré-hydrate dans la même SPA session (post-logout puis
	 * re-login intra-SPA). Pré-Story-10-5, `_hydrated` était set au boot
	 * via `hooks.client.ts` synchrone et restait true — pas re-utilisé.
	 * Post-Story 10-5, `hydrate()` est async via /me et pourrait être
	 * appelée à nouveau si l'app détecte un état desynchronisé.
	 */
	clearSession(options?: { broadcast?: boolean }) {
		_restoreHoldUntil = null; // Story 36-5
		_expiresIn = null;
		_currentUser = null;
		_idleTimeoutMinutes = undefined;
		_idleExpiresIn = undefined;
		_rememberDevice = false; // Story 2067b
		_setupRequired = false;
		_hydrated = false;
		// Defensive cleanup localStorage pour utilisateurs migrant depuis pre-Story 10-5.
		if (typeof window !== 'undefined' && window.localStorage) {
			window.localStorage.removeItem(STORAGE_KEY_ACCESS_TOKEN);
			window.localStorage.removeItem(STORAGE_KEY_REFRESH_TOKEN);
			window.localStorage.removeItem(STORAGE_KEY_EXPIRES_IN);
		}
		// Story 86-2 (#2166) : les taux de TVA et les activités de la société.
		viderCachesDeSociete();
		// CR Pass 3 ECH3-M4 : broadcast cross-tab pour resync les autres tabs.
		if (options?.broadcast !== false) {
			authBroadcast?.postMessage({ type: 'auth-change' });
		}
	},

	async logout() {
		// Story 36-5 — le maintien est levé AVANT la requête : elle n'a pas de délai
		// d'abandon, et une déconnexion pendue ou en échec ne doit pas le laisser posé.
		_restoreHoldUntil = null;
		// POST /api/v1/auth/logout avec credentials: 'include' — le browser
		// envoie automatiquement le cookie HttpOnly. Pas de body refresh_token.
		await fetch('/api/v1/auth/logout', {
			method: 'POST',
			credentials: 'include',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({}),
		}).catch(() => {});
		_expiresIn = null;
		_currentUser = null;
		_idleTimeoutMinutes = undefined;
		_idleExpiresIn = undefined;
		_rememberDevice = false; // Story 2067b
		_hydrated = false; // CR Pass 1 M2 — permet re-hydrate intra-SPA session
		// Defensive cleanup localStorage.
		if (typeof window !== 'undefined' && window.localStorage) {
			window.localStorage.removeItem(STORAGE_KEY_ACCESS_TOKEN);
			window.localStorage.removeItem(STORAGE_KEY_REFRESH_TOKEN);
			window.localStorage.removeItem(STORAGE_KEY_EXPIRES_IN);
		}
		// Story 86-2 (#2166) : les taux de TVA et les activités de la société.
		viderCachesDeSociete();
		// CR Pass 3 ECH3-M4 : broadcast cross-tab pour resync les autres tabs.
		authBroadcast?.postMessage({ type: 'auth-change' });
	},

	/**
	 * Déconnecte puis quitte l'application pour la page de connexion, par un
	 * chargement complet (`location.replace` : la page quittée ne reste pas dans
	 * l'historique, et aucun état de la session ne survit dans la SPA). Geste du
	 * bouton « Se déconnecter » du menu de l'application et de l'écran neutre de
	 * l'assistant (Story 113-1, #2072).
	 */
	async logoutAndLeave() {
		await authState.logout();
		window.location.replace('/login');
	},

	/**
	 * Restaure l'identité utilisateur depuis le cookie HttpOnly via
	 * `GET /api/v1/auth/me` (Story 10-5 T6.3).
	 *
	 * Appelé une seule fois au boot via `hooks.client.ts` (ClientInit async
	 * hook). Garantit que `_currentUser` est peuplé AVANT que les `load()`
	 * functions s'exécutent — sans quoi `(app)/+layout.ts:10` redirige
	 * vers /login pour tous les utilisateurs authentifiés.
	 *
	 * Si 200 → peuple `_currentUser` + `_expiresIn`.
	 * Si 401 (cookie absent ou expiré) → reset state à null (CR Pass 3 ECH3-M1).
	 * Si 5xx (backend KO transitoire) → reset state à null + console.warn
	 *   explicite, mais NE redirige PAS vers /login en silence (CR Pass 3 BH3-M3).
	 * Si erreur réseau → swallow silencieux, état non-auth.
	 *
	 * CR Pass 3 ECH3-H1 : purge defensive `STORAGE_KEY_*` AVANT le fetch /me
	 * pour éliminer la fenêtre XSS de migration pre-Story-10-5 → post-Story-10-5
	 * (anciens tokens en localStorage volables jusqu'au prochain logout). 3 keys
	 * purgées au boot de chaque session est negligible côté perf.
	 *
	 * Story 120-5b (#2288) — se termine toujours, une minute au plus : 30 s pour
	 * `/me`, corps compris (abandonné au-delà : c'est une lecture), puis 30 s
	 * d'attente du renouvellement (`tryRefresh`, qui, lui, n'est pas abandonné).
	 */
	async hydrate(): Promise<void> {
		// Guard idempotence : éviter double-fetch concurrents /me.
		if (_hydrated) {
			return;
		}
		if (typeof window === 'undefined') {
			return;
		}

		// CR Pass 3 ECH3-H1 — defensive cleanup pré-fetch : purge les 3 keys
		// localStorage pre-Story-10-5 au boot de chaque session. Élimine la
		// fenêtre XSS migration où un refresh JWT legacy (TTL 30j) resterait
		// volable jusqu'au prochain logout/clearSession.
		if (window.localStorage) {
			window.localStorage.removeItem(STORAGE_KEY_ACCESS_TOKEN);
			window.localStorage.removeItem(STORAGE_KEY_REFRESH_TOKEN);
			window.localStorage.removeItem(STORAGE_KEY_EXPIRES_IN);
		}

		// Story v0172-session (0.17.3, C-v0172s-48) — sur la page de fermeture
		// pour inactivité, AUCUNE requête : ni `/me`, ni renouvellement. Un
		// rechargement de cette page ne rétablit rien, même si la déconnexion au
		// serveur n'était pas arrivée.
		if (isIdleClosurePage()) {
			_currentUser = null;
			_expiresIn = null;
			_rememberDevice = false; // Story 2067b
			_hydrated = true;
			return;
		}

		const controller = new AbortController();
		const deadline = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS);
		try {
			const res = await fetch('/api/v1/auth/me', {
				credentials: 'include',
				signal: controller.signal,
			});
			if (res.ok) {
				const body = (await res.json()) as {
					userId: number;
					username: string;
					role: string;
					expiresIn: number;
					idleTimeoutMinutes?: number;
					idleExpiresIn?: number | null;
					rememberDevice?: boolean;
				};
				// CR Pass 4 BH4-M1↓ : validation runtime de la shape /me — endpoint
				// est server-controlled typé strict (MeResponse Rust), mais defense-
				// in-depth contre proxy/WAF/migration retournant `{userId: null}` ou
				// fields manquants. Cast TS `as` ne fournit AUCUNE protection runtime.
				if (
					typeof body.userId !== 'number' ||
					typeof body.username !== 'string' ||
					typeof body.role !== 'string' ||
					typeof body.expiresIn !== 'number'
				) {
					console.error(
						'[auth] /me returned malformed body — expected { userId: number, username: string, role: string, expiresIn: number }, got:',
						body,
					);
					_currentUser = null;
					_expiresIn = null;
					_rememberDevice = false; // Story 2067b
				} else {
					_currentUser = {
						userId: String(body.userId),
						username: body.username,
						role: body.role,
					};
					_expiresIn = body.expiresIn;
					// Story v0172-session — affectation directe, sans `login()` :
					// les champs d'inactivité transitent aussi.
					_idleTimeoutMinutes = body.idleTimeoutMinutes;
					_idleExpiresIn = body.idleExpiresIn;
					// Story 2067b (#2073) — la marque relue au rechargement et à
					// chaque diffusion `auth-change` d'un autre onglet.
					_rememberDevice = body.rememberDevice === true;
					// Story 120-5b (#903) — un onglet qui se ferme suit une session
					// ordinaire : celle-ci est donc une autre, ouverte ailleurs.
					// `sessionIdle` ne démarre pas pour elle et ne lèverait pas le drapeau.
					if (body.rememberDevice === true) _idleClosing = false;
				}
			} else if (res.status === 401) {
				// CR Pass 3 ECH3-M1 — reset state si /me retourne 401 : couvre le
				// cas où `hydrate()` est appelé sur un state déjà populé (e.g.
				// cookie révoqué côté serveur entre 2 hydrates intra-SPA).
				_currentUser = null;
				_expiresIn = null;
				_setupRequired = false;
				// Story v0172-session (0.17.3, C-v0172s-26) — le jeton d'accès a pu
				// expirer alors que la session vit : UN renouvellement, sous le
				// mutex du chemin 401, sans effacement ni redirection ni diffusion
				// sur échec (`hooks.client.ts` appelle `hydrate()` sur toute page,
				// `/login` comprise). Réussi, il a peuplé l'état par `/me`.
				// Story 120-5b (#2288) — `null` : délai dépassé, issue inconnue. Une
				// identité rétablie pendant l'attente (autre onglet) reste alors.
				clearTimeout(deadline);
				const refreshed = await tryRefresh();
				if (refreshed === false || authState.currentUser === null) {
					_currentUser = null;
					_expiresIn = null;
					_rememberDevice = false; // Story 2067b
				}
			} else if (res.status === 423) {
				// Story v011-5 (AC #18) — `/me` retourne 423 Locked : la table
				// `users` est vide côté backend, le 1er admin n'a pas encore été
				// créé via `/setup`. Set `_setupRequired = true` pour que le
				// layout racine redirige vers `/setup`. **Sans `console.warn`** :
				// 423 est un état légal documenté, pas un signal d'indisponibilité
				// backend (distingué du else 5xx ci-dessous).
				_currentUser = null;
				_expiresIn = null;
				_setupRequired = true;
				_rememberDevice = false; // Story 2067b
			} else {
				// CR Pass 3 BH3-M3 — discriminer 5xx (backend KO transitoire) de
				// 401 (non-auth légitime). Reset state à null pour cohérence
				// d'isAuthenticated, mais console.warn explicite pour ne pas
				// perdre le signal d'indisponibilité backend (ex: cold start,
				// DB down 5s, restart Axum) — l'observabilité externe (Sentry-
				// like) peut capturer ce warn pour distinguer une vraie panne
				// d'une session expirée normale.
				console.warn(
					`[auth] Hydration via /me returned non-OK status ${res.status} — backend may be temporarily unavailable`,
				);
				// Issue #347 — ⚠️ NE PAS effacer l'identité ici. Un backend
				// indisponible ne dit RIEN sur la validité de la session : le
				// cookie HttpOnly est intact, seul le serveur est momentanément
				// absent. Effacer faisait basculer `isAuthenticated` à faux, et
				// `(app)/+layout.ts` éjectait l'utilisateur vers `/login` — où il
				// ne peut pas se reconnecter, et où rien ne lui explique pourquoi.
				// **Ne rien affirmer plutôt qu'affirmer faux.** Un 401 ultérieur,
				// lui, effacera l'état : c'est la seule réponse qui prouve que la
				// session ne vaut plus.
				apiHealth.setDegraded();
			}
		} catch (error) {
			console.error('[auth] Hydration via /me failed:', error instanceof Error ? error.message : String(error));
			// Issue #347 — même raisonnement que la branche 5xx ci-dessus : un
			// échec RÉSEAU ne prouve pas que la session est invalide.
			//
			// ⚠️ `hydrate()` appelle `fetch` DIRECTEMENT et non `apiClient` : le
			// signalement d'indisponibilité que ce dernier pose dans son propre
			// `catch` ne s'applique donc pas ici, et c'est pourquoi la bannière
			// restait invisible. Au démarrage à froid, `_currentUser` vaut déjà
			// `null` : l'utilisateur non authentifié est toujours redirigé vers
			// `/login` — mais il y voit désormais la bannière, au lieu d'un écran
			// de connexion muet sur lequel il ne peut rien faire.
			apiHealth.setDegraded();
		} finally {
			clearTimeout(deadline);
			_hydrated = true;
		}
	},
};

/**
 * CR Pass 3 ECH3-M4 — Listener cross-tab : si une autre tab émet `auth-change`
 * (login/logout/clearSession), reset `_hydrated = false` puis re-déclenche
 * `hydrate()` pour resync le state depuis le serveur (cookie HttpOnly partagé
 * pour le domaine, le state JS de cette tab doit refléter la réalité serveur).
 *
 * Le broadcast est `same-origin` et `same-browser-profile` — pas de fuite
 * d'info cross-domain. Le code ignore les events que cette tab elle-même a
 * émis (BroadcastChannel ne livre PAS au sender — comportement spec WHATWG).
 */
authBroadcast?.addEventListener('message', (event) => {
	if (event.data?.type === 'auth-change') {
		// Story 86-2 (C-2-4, #2166) : l'identité a pu changer dans l'autre onglet — `hydrate()` lit
		// `/me` sans passer par `clearSession()` ni `login()`, d'où la remise à zéro ici.
		viderCachesDeSociete();
		_hydrated = false;
		// Re-déclenche hydrate asynchroniquement — pas besoin d'await ici,
		// l'API reactive Svelte propagera la mise à jour du state aux callers.
		void authState.hydrate();
	}
});
