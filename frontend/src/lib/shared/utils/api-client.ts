/**
 * Client API – wrapper autour de `fetch()` natif.
 *
 * Fonctionnalités :
 * 1. Injection automatique du header Authorization (sauf login/logout/refresh)
 * 2. Interception 401 → refresh token → retry transparent
 * 3. Mutex de refresh (une seule tentative simultanée)
 * 4. Parsing erreurs structurées → ApiError
 * 5. Retry exponentiel sur NETWORK_ERROR / TIMEOUT / 503 pour les méthodes
 *    idempotentes (GET, HEAD) — Story 10.3. Pilote l'état dégradé global via
 *    `apiHealth.setDegraded()` / `clearDegraded()` (banner DegradedBanner).
 */

import type { ApiError } from '$lib/shared/types/api';
import { authState } from '$lib/app/stores/auth.svelte';
import { apiHealth } from '$lib/shared/utils/api-health.svelte';
// ⚠️ Cycle d'import bénin (Story 28-2, C-28-2-4) : `i18n.svelte.ts` importe
// `apiClient`. Aucun des deux modules n'utilise l'autre au niveau supérieur,
// seulement à l'appel — l'ordre d'évaluation est donc sans effet.
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { SESSION_RENEWAL_TIMEOUT } from './api-error';

// Le garde-type vit dans un module sans dépendance (Story 28-2, C-28-2-2) ;
// il est réexporté ici pour ses importeurs existants. Le texte d'une erreur
// attrapée se calcule par `errorMessageOf` (`$lib/shared/utils/error-message`).
export { isApiError } from './api-error';

/** URLs exclues de l'injection du header Authorization. */
const AUTH_EXCLUDED_URLS = ['/api/v1/auth/login', '/api/v1/auth/logout', '/api/v1/auth/refresh'];

/**
 * Délais de retry exponentiels pour les fetch échouant en NETWORK_ERROR /
 * TIMEOUT / 503 sur méthodes idempotentes (Story 10.3). Total : ~14.3s avant
 * give-up. 4 délais ⇒ 5 tentatives totales = 1 initiale + 4 retries.
 *
 * Exporté pour permettre aux tests Vitest de l'override (le mock global
 * `vi.mock` n'est pas nécessaire si on remplace le module ou si on l'override
 * via `window.__KESH_RETRY_DELAYS` pour les tests E2E Playwright).
 */
export const DEGRADED_RETRY_DELAYS_MS = [300, 1000, 3000, 10000] as const;

/**
 * Timeout par défaut pour les requêtes fetch (30 secondes). Borne aussi l'attente du
 * renouvellement de la session et le premier `/auth/me` du démarrage (Story 120-5b, #2288).
 */
export const REQUEST_TIMEOUT_MS = 30_000;

/**
 * Délai d'un envoi d'e-mail par le serveur (Story 71-1a, #1784, H1) : l'échéance de Kesh
 * côté serveur (`ECHEANCE_ENVOI_COMPLET`, 45 s) plus 45 s de marge pour le rendu du PDF,
 * l'audit et le réseau. Le défaut du client (30 s) abandonnerait l'appel pendant que le
 * serveur envoie encore, annoncerait « serveur dégradé » et laisserait l'utilisateur
 * renvoyer une facture déjà partie. Pour `sendInvoiceEmail` et `sendReminder`. Pas de
 * `retry: false` : un `POST` n'est jamais rejoué par le client.
 */
export const EMAIL_SEND_TIMEOUT_MS = 90_000;

/**
 * Délai de l'envoi par lot de rappels (Story 71-1a, D3) : le budget du lot côté serveur
 * (`ECHEANCE_LOT`, 60 s, rendu des PDF compris) plus une dernière échéance d'envoi (45 s)
 * plus 15 s de marge pour l'enregistrement et le réseau. Pour `sendReminderBatch`.
 */
export const EMAIL_SEND_BATCH_TIMEOUT_MS = 120_000;

/**
 * Délai des opérations longues (Story 31-1b, AC18b, C-31-1-25) : une heure.
 *
 * Le délai du client court **jusqu'à l'arrivée des en-têtes**. Or l'export d'une
 * sauvegarde complète n'envoie les siens qu'après avoir assemblé toute l'archive,
 * et l'import ne répond qu'après la restauration : avec les pièces, des minutes.
 * Les appels qui l'emploient passent aussi `retry: false` — rejouer un export de
 * plusieurs Gio, ou un import destructeur, n'est jamais souhaitable.
 */
export const LONG_OPERATION_TIMEOUT_MS = 60 * 60_000;

/**
 * Options d'un appel (Story 31-1b, AC18b). Défauts inchangés : délai de 30 s,
 * rejeu des seules méthodes idempotentes.
 */
export interface CallOptions {
	/** Délai avant abandon, en millisecondes (défaut : 30 s). */
	timeoutMs?: number;
	/** `false` interdit tout rejeu, même d'un `GET` (défaut : rejeu des méthodes idempotentes). */
	retry?: boolean;
	/**
	 * Story 37-2 (AC-5) — `false` : une réponse **503** n'allume pas le bandeau
	 * « service dégradé » (défaut : elle l'allume). Pour une route dont le 503
	 * porte un refus métier explicite, et non une base injoignable — la
	 * récupération des cours de change rend `503 RATE_SOURCE_UNAVAILABLE` quand la
	 * source externe ne répond pas. ⚠️ Ne couvre que le 503 : un `TIMEOUT` ou une
	 * coupure du client allument toujours le bandeau (le serveur, lui, ne répond pas).
	 */
	degradedOn503?: boolean;
}

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/** Promise partagée pour le mutex de refresh. */
let refreshPromise: Promise<boolean> | null = null;

/**
 * Tente un refresh des tokens via POST /api/v1/auth/refresh.
 * Retourne `true` si le refresh a réussi, `false` sinon — **sans** effacer
 * ni rediriger : c'est le chemin 401 (`refreshTokens`) qui le fait, et
 * `tryRefresh` (renouvellement au démarrage) qui s'en abstient (Story
 * v0172-session, C-v0172s-26, C-v0172s-58).
 *
 * Story 10-5 (T7.3) :
 * - Plus de guard `!currentRefreshToken` (Pass 1 F-AH-P1-2) — le refresh
 *   passe par le cookie HttpOnly, pas accessible côté JS. Le browser envoie
 *   automatiquement le cookie via `credentials: 'include'`.
 * - Plus de body JSON `{refreshToken: ...}` — le backend lit le cookie.
 * - Pas d'appel à `authState.login(...)` (qui voulait stocker les tokens en
 *   localStorage et décoder le JWT côté JS — anti-pattern D5). On utilise
 *   `authState.updateExpiresIn()` (T6.7) pour bumper `_expiresIn` sans
 *   toucher à `_currentUser` (qui reste inchangé, même utilisateur, juste
 *   nouveau JWT refreshed côté cookie).
 *
 * ⚠️ Story 120-5b (#2288) — ces deux `fetch` n'ont **ni échéance ni `signal`**, à
 * dessein : c'est l'attente des appelants qui est bornée (`waitForRenewal`). Le
 * serveur change le jeton à chaque renouvellement ; en abandonner un qu'il a
 * traité laisserait l'ancien jeton au navigateur, et le présenter de nouveau plus
 * de 30 secondes après ferait fermer **toutes** les sessions du compte
 * (`ROTATION_GRACE_SECS`, `routes/auth.rs`).
 *
 * Story 120-5b (#903) — pendant la fermeture pour inactivité
 * (`authState.idleClosing`), rend toujours `false`, même si le serveur a accepté :
 * `true` ferait rejouer la requête, écriture comprise, et `login()` rendrait une
 * identité à une session qui se ferme. Le drapeau se relit après chaque attente.
 */
async function doRefresh(): Promise<boolean> {
	let res: Response;
	try {
		res = await fetch('/api/v1/auth/refresh', {
			method: 'POST',
			credentials: 'include',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({}),
		});
	} catch {
		return false;
	}

	if (res.ok) {
		let data: Record<string, unknown>;
		try {
			data = await res.json();
		} catch {
			return false;
		}
		// Le corps porte `accessToken/expiresIn` ; le jeton de renouvellement
		// n'y figure pas (story 113-2, #2070), il ne voyage que par le cookie
		// HttpOnly. On valide uniquement `expiresIn`.
		if (typeof data?.expiresIn !== 'number') {
			return false;
		}
		if (authState.idleClosing) return false; // Story 120-5b (#903)

		// CR Pass 3 BH3-M2 — re-fetch `/me` post-refresh pour rafraîchir
		// `_currentUser`. Sans ça, le frontend conserve le `role` snapshotté au
		// login original ; si un admin a été rétrogradé en Comptable côté DB
		// pendant la session, la sidebar Admin reste affichée jusqu'au prochain
		// logout/relog. Le RBAC backend reste correct (chaque action sera 403),
		// mais l'UX trompeuse est un papier-cul de bug-report.
		//
		// CR Pass 4 BH4-L1 — l'update `_expiresIn` se fait via :
		// - success path : `authState.login(payload, {broadcast: false})` qui
		//   set explicitement `_expiresIn = meBody.expiresIn` (source de vérité
		//   server-side).
		// - fallback path (/me non-OK ou network error) : `authState.updateExpiresIn(data.expiresIn)`
		//   pour au moins bumper le timer avec la valeur du refresh body
		//   (l'ancien `updateExpiresIn` immédiat post-refresh était dead code,
		//   écrasé systématiquement par `login()` du success path).
		try {
			const meRes = await fetch('/api/v1/auth/me', { credentials: 'include' });
			if (meRes.ok) {
				const meBody = (await meRes.json()) as {
					userId: number;
					username: string;
					role: string;
					expiresIn: number;
					idleTimeoutMinutes?: number;
					idleExpiresIn?: number | null;
					rememberDevice?: boolean;
				};
				if (authState.idleClosing) return false; // Story 120-5b (#903)
				// Refresh ne doit pas broadcast cross-tab (option `broadcast: false`)
				// — sinon chaque refresh proactif ferait re-hydrate les autres tabs
				// alors qu'elles partagent déjà le même cookie HttpOnly. Le
				// broadcast cross-tab est réservé aux transitions login/logout.
				// Story v0172-session : les champs d'inactivité transitent (C-v0172s-47).
				authState.login(
					{
						userId: String(meBody.userId),
						username: meBody.username,
						role: meBody.role,
						expiresIn: meBody.expiresIn,
						idleTimeoutMinutes: meBody.idleTimeoutMinutes,
						idleExpiresIn: meBody.idleExpiresIn,
						// Story 2067b (#2073, S23) — sans elle, `login()` remettrait la
						// marque à faux au premier renouvellement, et le layout
						// démarrerait la fermeture pour inactivité d'une session marquée.
						rememberDevice: meBody.rememberDevice,
					},
					{ broadcast: false },
				);
			} else {
				console.warn(
					`[auth] doRefresh: /me re-fetch returned non-OK status ${meRes.status} — _currentUser may be stale until next login`,
				);
				// Au moins update le timer pour éviter retry refresh boucle.
				authState.updateExpiresIn(data.expiresIn);
			}
		} catch (error) {
			console.warn(
				'[auth] doRefresh: /me re-fetch network error:',
				error instanceof Error ? error.message : String(error),
			);
			authState.updateExpiresIn(data.expiresIn);
		}
		// Story 120-5b (#903) — `/me` refusé ou coupé pendant que la fermeture commençait.
		return !authState.idleClosing;
	}

	// Refresh échoué (401 INVALID_REFRESH_TOKEN ou autre erreur)
	return false;
}

/**
 * Mutex de refresh : si un refresh est déjà en cours, rend la même Promise ;
 * sinon, en lance un. Partagé par le chemin 401 et par `tryRefresh`.
 *
 * Il reste partagé tant qu'il vit, même quand plus personne ne l'attend (Story
 * 120-5b, #2288) : aucun second renouvellement ne part pendant ce temps.
 *
 * Pendant la fermeture pour inactivité (#903), rend `false` sans rien lancer ; un
 * renouvellement déjà en vol n'est pas interrompu.
 */
function sharedRefresh(): Promise<boolean> {
	if (authState.idleClosing) return Promise.resolve(false);
	if (!refreshPromise) {
		refreshPromise = doRefresh().finally(() => {
			refreshPromise = null;
		});
	}
	return refreshPromise;
}

/**
 * Attend un renouvellement `REQUEST_TIMEOUT_MS` au plus (Story 120-5b, #2288) et
 * rend son résultat, ou `null` au délai dépassé : issue **inconnue**, ni réussi ni
 * refusé ; le bandeau « Kesh ne répond pas » est alors posé. Seule l'attente
 * s'arrête : le renouvellement continue (cf. `doRefresh`).
 */
async function waitForRenewal(renewal: Promise<boolean>): Promise<boolean | null> {
	let timer: ReturnType<typeof setTimeout> | undefined;
	const delay = new Promise<null>((resolve) => {
		timer = setTimeout(() => resolve(null), REQUEST_TIMEOUT_MS);
	});
	try {
		const outcome = await Promise.race([renewal, delay]);
		if (outcome === null) apiHealth.setDegraded();
		return outcome;
	} finally {
		clearTimeout(timer);
	}
}

/**
 * Chemin 401 : renouvelle (sous le mutex) et, sur échec, efface la session et
 * mène à la connexion (`reason=session_expired`). Chaque requête rejetée
 * l'applique — plusieurs effacements sur un même échec, sans gravité.
 *
 * Story 36-5 (#931, KF-056) — sous maintien de restauration
 * (`authState.restoreHold`), le renouvellement est **toujours tenté** (réussi,
 * la requête est rejouée) ; échoué, ni effacement ni redirection : la requête
 * rejetée jette `UNAUTHENTICATED`, et le compte rendu de l'import reste lu.
 *
 * Story 120-5b (#2288) — l'attente est bornée, non le renouvellement. Au délai
 * dépassé, la requête jette `SESSION_RENEWAL_TIMEOUT`, sans effacer la session ni
 * rediriger, et **n'est jamais rejouée**, même si le renouvellement réussit
 * ensuite. La fin de session est accrochée au renouvellement (`fin`), non à
 * l'attente : un refus tardif termine la session comme un refus à temps, même si
 * plus personne n'attend — sinon l'ancien jeton serait présenté de nouveau au
 * clic suivant.
 *
 * Pendant la fermeture pour inactivité (`authState.idleClosing`, #903), ni
 * renouvellement ni redirection : `session-idle` mène lui-même à la connexion,
 * avec le bon motif ; la requête jette `UNAUTHENTICATED`.
 *
 * @throws {ApiError} `SESSION_RENEWAL_TIMEOUT` au délai dépassé.
 */
async function refreshTokens(): Promise<boolean> {
	const fin = sharedRefresh().then((ok) => {
		if (!ok && !authState.restoreHold && !authState.idleClosing) expireSession();
		return ok;
	});
	const refreshed = await waitForRenewal(fin);
	if (refreshed === null) {
		const error: ApiError = {
			code: SESSION_RENEWAL_TIMEOUT,
			message: timeoutMessage(),
			status: 0,
		};
		throw error;
	}
	return refreshed;
}

/**
 * Termine la session côté client : effacement de l'état, puis connexion
 * (`reason=session_expired`). Story 36-5 (#931) — le chemin 401 et la fin de
 * la lecture du compte rendu d'une restauration (`AdminRestorePanel`) la
 * partagent.
 */
export function expireSession(): void {
	authState.clearSession();
	window.location.replace('/login?reason=session_expired');
}

/**
 * Story v0172-session (0.17.3, C-v0172s-26) — renouvellement **sans**
 * effacement ni redirection, sous le même mutex que le chemin 401 : employé
 * par `authState.hydrate()` au démarrage, quand `/me` rend 401 parce que le
 * jeton d'accès a expiré alors que la session vit encore. Rend `true` si le
 * renouvellement a réussi (même si la relecture de `/me` a échoué), `false` s'il
 * a été refusé, ou pendant la fermeture pour inactivité (`authState.idleClosing`),
 * où rien n'est lancé et où même une réussite est tenue pour nulle.
 *
 * Story 120-5b (#2288) — l'attente est bornée, non le renouvellement : `null` au
 * délai dépassé, bandeau posé. L'issue est alors inconnue : l'appelant ne doit
 * rien en conclure contre une identité rétablie entre-temps. Un refus tardif n'a
 * pas de suite ici ; une réussite tardive peuple l'état (`doRefresh`).
 */
export function tryRefresh(): Promise<boolean | null> {
	return waitForRenewal(sharedRefresh());
}

/**
 * Construit les headers pour une requête.
 *
 * Story 10-5 (T7.2) : ne plus injecter le header `Authorization: Bearer ...`
 * (le browser envoie automatiquement le cookie HttpOnly via `credentials: 'include'`
 * dans `fetchWithTimeout`). La constante `AUTH_EXCLUDED_URLS` est conservée
 * pour traçabilité mais n'a plus de rôle actif post-Story 10-5.
 */
function buildHeaders(
	_url: string,
	customHeaders?: Record<string, string>,
	body?: BodyInit | null,
): Record<string, string> {
	const headers: Record<string, string> = {
		...customHeaders,
	};

	// Story 8-1b §api-client : pour FormData, le browser pose son propre
	// `Content-Type: multipart/form-data; boundary=...` avec le delimiter
	// correct. Forcer `application/json` casserait la requête. On
	// n'ajoute le default JSON que si le body n'est PAS un FormData.
	if (!(body instanceof FormData) && !headers['Content-Type']) {
		headers['Content-Type'] = 'application/json';
	}

	return headers;
}

/**
 * Le message d'une réponse d'erreur que le serveur n'a pas décrite (Story
 * 28-2, AC2 ; 106-6, #950) — traduit. Un 422 sans description (rejet d'un corps
 * par l'extracteur `Json`, texte brut) dit en clair qu'une valeur est refusée ;
 * le corps texte n'est jamais lu (préfixe technique anglais). Les autres statuts
 * gardent « Erreur serveur (statut) ». Deux appels `i18nMsg` à clé littérale
 * (une clé choisie par un ternaire échapperait au garde). ⚠️ Le repli porte la
 * variable sous forme Fluent `{ $status }`, jamais en gabarit JS.
 */
function statusMessage(status: number): string {
	if (status === 422) {
		return i18nMsg(
			'error-unprocessable',
			'Une valeur saisie est refusée, par exemple une date hors des limites (du 01.01.1000 au 31.12.9999). Vérifiez les champs du formulaire.',
		);
	}
	return i18nMsg('error-server-status', 'Erreur serveur ({ $status })', { status });
}

/**
 * Parse une réponse d'erreur en `ApiError`.
 * Gère les trois cas : JSON structuré, JSON non structuré, réponse non-JSON (un 422
 * sans corps JSON est traduit, jamais lu). Un
 * `message` présent dans le corps est repris tel quel (le serveur l'a traduit,
 * sauf les refus de validation écrits en dur dans les routes, rendus tels quels — #710).
 */
async function parseErrorResponse(res: Response): Promise<ApiError> {
	let body: unknown;
	try {
		body = await res.json();
	} catch {
		return {
			code: 'UNKNOWN_ERROR',
			message: statusMessage(res.status),
			status: res.status,
		};
	}

	if (
		typeof body === 'object' &&
		body !== null &&
		'error' in body &&
		typeof (body as Record<string, unknown>).error === 'object'
	) {
		const err = (body as { error: Record<string, unknown> }).error;
		return {
			code: typeof err.code === 'string' ? err.code : 'UNKNOWN_ERROR',
			message: typeof err.message === 'string' ? err.message : statusMessage(res.status),
			details: typeof err.details === 'object' ? (err.details as Record<string, unknown>) : undefined,
			status: res.status,
		};
	}

	return {
		code: 'UNKNOWN_ERROR',
		message: statusMessage(res.status),
		status: res.status,
	};
}

/** True si la méthode HTTP est idempotente — éligible au retry exponentiel. */
function isIdempotentMethod(method: string | undefined): boolean {
	return method === undefined || method === 'GET' || method === 'HEAD';
}

/**
 * Un fetch unique avec timeout. Throw en cas de NETWORK_ERROR / TIMEOUT.
 *
 * **⚠️ Pass 3 M2** : si `init.signal` est passé par le caller, il est
 * **silencieusement overridé** par `controller.signal` (spread ordre :
 * `{ ...init, signal: controller.signal }` → l'override gagne). Aucun caller
 * du `apiClient.*` actuel ne passe `signal`, donc OK aujourd'hui. Si un futur
 * caller a besoin d'une cancellation externe (e.g. "abort upload on route
 * change") il faudra composer les signaux via `AbortSignal.any([init.signal,
 * controller.signal])` (API stable Chrome 116+ / Safari 17.4+) plutôt que
 * d'écraser.
 */
async function fetchWithTimeout(
	url: string,
	init: RequestInit,
	timeoutMs: number = REQUEST_TIMEOUT_MS,
): Promise<Response> {
	const controller = new AbortController();
	const timeout = setTimeout(() => controller.abort(), timeoutMs);
	try {
		// Story 10-5 (T7.1) : `credentials: 'include'` pour permettre l'envoi
		// automatique du cookie HttpOnly `kesh_access_token` par le browser.
		// Le cookie n'est pas envoyé par défaut sur cross-origin, et Vite
		// dev `:5173` vs API `:80` (Docker) est same-site mais credentials default
		// 'same-origin' peut bloquer selon le browser — `'include'` explicite.
		return await fetch(url, { ...init, credentials: 'include', signal: controller.signal });
	} finally {
		clearTimeout(timeout);
	}
}

/** Le message d'un serveur qui ne répond pas à temps (requête, ou renouvellement de la session). */
function timeoutMessage(): string {
	return i18nMsg('error-timeout', 'Le serveur ne répond pas. Réessayez ultérieurement.');
}

/**
 * Construit l'ApiError correspondant à un fetch échoué (network ou timeout).
 * Les messages sont traduits à la source (Story 28-2, AC2) ; leur repli est le
 * texte français d'avant, au caractère près. Les `code` ne changent pas : des
 * écrans aiguillent sur `NETWORK_ERROR`.
 */
function toFetchApiError(err: unknown): ApiError {
	const isTimeout = err instanceof DOMException && err.name === 'AbortError';
	return {
		code: isTimeout ? 'TIMEOUT' : 'NETWORK_ERROR',
		message: isTimeout
			? timeoutMessage()
			: i18nMsg('error-network', 'Impossible de contacter le serveur. Vérifiez votre connexion.'),
		status: 0,
	};
}

/**
 * Délais de retry actifs — lit `window.__KESH_RETRY_DELAYS` si défini (hook
 * E2E Playwright pour accélérer les tests, cf. Story 10.3 AC #21). Fallback
 * sur `DEGRADED_RETRY_DELAYS_MS` en production. Lecture à chaque appel pour
 * que les tests qui mutent window juste avant le call voient le changement.
 */
function getRetryDelays(): readonly number[] {
	if (typeof window !== 'undefined') {
		const override = (window as unknown as { __KESH_RETRY_DELAYS?: readonly number[] })
			.__KESH_RETRY_DELAYS;
		if (Array.isArray(override)) return override;
	}
	return DEGRADED_RETRY_DELAYS_MS;
}

/**
 * Helper retry partagé entre `request<T>` et `requestRaw`. Enveloppe
 * uniquement la tentative `fetch + timeout` (le refresh 401, le parsing
 * d'erreur, et la résolution du body restent dans le caller).
 *
 * - **Méthodes idempotentes (GET, HEAD)** : retry sur NETWORK_ERROR / TIMEOUT
 *   / response 503 jusqu'à épuisement des délais ; à l'épuisement, throw
 *   l'ApiError de la dernière tentative (ou retourne la 503 pour que le
 *   caller la traite via `parseErrorResponse`).
 * - **Méthodes non-idempotentes (POST/PUT/PATCH/DELETE)** : aucun retry —
 *   throw l'ApiError immédiatement (ou retourne la 503 pour le caller).
 * - **Pilotage banner** : `apiHealth.setDegraded()` au 1er échec retry-eligible
 *   (même pour les non-retryables) ; `clearDegraded()` au 1er succès de fetch
 *   ne retournant pas 503 (réponse 200, 4xx, 5xx-non-503 → la DB répond).
 * - **`call.retry === false`** (Story 31-1b, AC18b) : une seule tentative, quelle
 *   que soit la méthode ; **`call.timeoutMs`** remplace le délai de 30 s.
 * - **`call.degradedOn503 === false`** (Story 37-2, AC-5) : un 503 n'allume pas le
 *   bandeau ; la branche `catch` (TIMEOUT, coupure) l'allume toujours.
 */
async function fetchWithRetry(
	url: string,
	init: RequestInit,
	call: CallOptions = {},
): Promise<Response> {
	const idempotent = isIdempotentMethod(init.method);
	const delays = getRetryDelays();
	const maxAttempts = idempotent && call.retry !== false ? delays.length + 1 : 1;

	for (let attempt = 0; attempt < maxAttempts; attempt++) {
		try {
			const res = await fetchWithTimeout(url, init, call.timeoutMs);
			if (res.status === 503) {
				if (call.degradedOn503 !== false) apiHealth.setDegraded();
				if (attempt < maxAttempts - 1) {
					// Story 10.3 F7 (Pass 1 code review) : drain le body 503 abandonné
					// avant le retry pour libérer la connexion HTTP/1.1 (sinon le browser
					// la garde réservée jusqu'au TCP idle → réduit le pool effectif de 6
					// connexions/origine pendant la fenêtre de sleep + retry suivants).
					await res.body?.cancel().catch(() => {
						// body déjà consommé ou pas de body — no-op
					});
					await sleep(delays[attempt]);
					continue;
				}
				// Give-up : retourne la 503 → caller la traitera via parseErrorResponse
				return res;
			}
			// Succès end-to-end (res.ok = 2xx) → la DB a forcément répondu pour
			// produire ce statut → masquer le banner si actif. Pass 3 H1 : on
			// **NE PAS** clearDegraded sur les non-2xx (401, 403, 4xx, 5xx-non-503)
			// car ces statuts peuvent être produits AVANT tout accès DB (JWT
			// middleware in-memory pour 401, RBAC claims pour 403, body parse
			// pour 422, sqlx::Error::Protocol/WorkerCrashed mappé vers 500 etc.) —
			// ne prouvent rien sur la santé DB. `clearDegraded()` est idempotent
			// (cf. `api-health.svelte.ts:63` early-return si !_isDegraded).
			if (res.ok) {
				apiHealth.clearDegraded();
			}
			return res;
		} catch (err) {
			apiHealth.setDegraded();
			if (attempt < maxAttempts - 1) {
				await sleep(delays[attempt]);
				continue;
			}
			throw toFetchApiError(err);
		}
	}

	// Pass 2 BH2-L1 + ECH2-1 / Pass 4 L1 : la boucle for-loop a un invariant :
	// chaque itération `return` OU `throw` avant l'incrément naturel. Ce
	// `throw` est requis pour le type-narrowing TypeScript (TS2366 sinon —
	// la boucle for-loop n'est pas exhaustive aux yeux du compiler même si
	// elle l'est à l'exécution). Jamais exécuté en pratique.
	throw toFetchApiError(new Error('unreachable'));
}

/**
 * Exécute une requête fetch avec gestion des erreurs et du refresh token.
 *
 * @param url - URL relative (ex: `/api/v1/users`)
 * @param options - Options fetch (method, body, etc.)
 * @param isRetry - Guard anti-boucle 401-refresh : si `true`, ne pas retenter le refresh
 * @param call - Délai et rejeu de l'appel (Story 31-1b, AC18b) ; conservés au rejeu après refresh
 * @returns La réponse parsée en JSON, typée `T`
 * @throws {ApiError} En cas d'erreur HTTP ou réseau
 */
async function request<T>(
	url: string,
	options: RequestInit = {},
	isRetry = false,
	call: CallOptions = {},
): Promise<T> {
	const headers = buildHeaders(
		url,
		options.headers as Record<string, string> | undefined,
		options.body ?? null,
	);

	const res = await fetchWithRetry(url, { ...options, headers }, call);

	// Story v011-5 (AC #19) + CR Pass 1 ECH1-5 — interceptor 423 Locked partagé
	// avec requestRaw via le helper. La table `users` est vide côté backend →
	// redirect vers `/setup`.
	if (handle423Redirect(res, url)) {
		const error: ApiError = {
			code: 'SETUP_REQUIRED',
			message: 'Configuration initiale requise',
			status: 423,
		};
		throw error;
	}

	// 401 sur une URL non-auth → tenter un refresh
	if (
		res.status === 401 &&
		!isRetry &&
		!AUTH_EXCLUDED_URLS.some((excluded) => url.startsWith(excluded))
	) {
		const refreshed = await refreshTokens();
		if (refreshed) {
			// Retry avec le nouveau token (isRetry = true pour le guard anti-boucle)
			return request<T>(url, options, true, call);
		}
		// refreshTokens() a déjà fait clearSession + redirect si échec (hors maintien
		// de restauration, Story 36-5 : la session reste alors, sans redirection)
		const error: ApiError = {
			code: 'UNAUTHENTICATED',
			message: 'Session expirée',
			status: 401,
		};
		throw error;
	}

	if (!res.ok) {
		throw await parseErrorResponse(res);
	}

	// 204 No Content — pas de body
	if (res.status === 204) {
		return undefined as T;
	}

	try {
		return (await res.json()) as T;
	} catch {
		return undefined as T;
	}
}

/**
 * CR Pass 1 ECH1-5 — Helper partagé pour le redirect 423 Locked → /setup.
 *
 * Story v011-5 : la table `users` est vide côté backend → frontend doit
 * basculer vers l'écran `/setup`. Cette logique était dupliquée entre
 * `request<T>` (déjà fait) et `requestRaw` (manquant — getBlob/PDF/CSV path).
 *
 * Retourne `true` si le redirect a été déclenché (l'appelant doit alors
 * `throw` un `ApiError SETUP_REQUIRED` pour court-circuiter le flow). Retourne
 * `false` sinon — l'appelant continue son traitement normal.
 *
 * Guards anti-boucle :
 * - on est déjà sur `/setup` (sinon → boucle infinie)
 * - l'URL ciblée est elle-même `/api/v1/setup/admin` (appel volontaire)
 * - pas dans un contexte browser (SSR / unit tests)
 */
function handle423Redirect(res: Response, url: string): boolean {
	if (
		res.status === 423 &&
		typeof window !== 'undefined' &&
		window.location.pathname !== '/setup' &&
		!url.startsWith('/api/v1/setup/')
	) {
		window.location.replace('/setup');
		return true;
	}
	return false;
}

/**
 * Variante binaire de `request()` — retourne la `Response` brute.
 *
 * Utilisée pour télécharger des blobs (PDF, exports CSV) : applique la même
 * logique JWT + refresh 401 + retry exponentiel + parsing erreurs 4xx/5xx en
 * `ApiError`, mais ne parse pas le body en JSON. Le caller appelle `.blob()`
 * / `.arrayBuffer()`.
 *
 * @throws {ApiError} En cas d'erreur HTTP ou réseau.
 */
async function requestRaw(
	url: string,
	options: RequestInit = {},
	isRetry = false,
	call: CallOptions = {},
): Promise<Response> {
	const headers = buildHeaders(url, options.headers as Record<string, string> | undefined);

	const res = await fetchWithRetry(url, { ...options, headers }, call);

	// CR Pass 1 ECH1-5 — interceptor 423 partagé via handle423Redirect : sans
	// ce check, un export blob (PDF/CSV/ZIP) fait pendant la fenêtre théorique
	// `users_exist=false` ne déclencherait pas le redirect → utilisateur reçoit
	// un ApiError générique au lieu de basculer vers /setup. Defense-in-depth.
	if (handle423Redirect(res, url)) {
		const error: ApiError = {
			code: 'SETUP_REQUIRED',
			message: 'Configuration initiale requise',
			status: 423,
		};
		throw error;
	}

	if (
		res.status === 401 &&
		!isRetry &&
		!AUTH_EXCLUDED_URLS.some((excluded) => url.startsWith(excluded))
	) {
		const refreshed = await refreshTokens();
		if (refreshed) {
			return requestRaw(url, options, true, call);
		}
		const error: ApiError = {
			code: 'UNAUTHENTICATED',
			message: 'Session expirée',
			status: 401,
		};
		throw error;
	}

	if (!res.ok) {
		throw await parseErrorResponse(res);
	}

	return res;
}

export const apiClient = {
	/**
	 * GET JSON. `call` (Story 34-8, revue P2, E-2) : `{ retry: false }` pour une relecture
	 * dont l'échec est déjà traité par l'écran, sans les ~14 s de rejeu.
	 */
	get<T>(url: string, call?: CallOptions): Promise<T> {
		return request<T>(url, { method: 'GET' }, false, call);
	},

	/**
	 * Téléchargement binaire : retourne la `Response` brute (appelez `.blob()`).
	 * `call` (Story 31-1b, AC18b) : délai et rejeu — `{ timeoutMs:
	 * LONG_OPERATION_TIMEOUT_MS, retry: false }` pour un export complet.
	 */
	getBlob(url: string, call?: CallOptions): Promise<Response> {
		return requestRaw(url, { method: 'GET' }, false, call);
	},

	/**
	 * POST JSON. `call` (Story 31-1c, AC32) : délai et rejeu — `{ timeoutMs:
	 * LONG_OPERATION_TIMEOUT_MS, retry: false }` pour « Sauvegarder maintenant ».
	 */
	post<T>(url: string, body?: unknown, call?: CallOptions): Promise<T> {
		return request<T>(
			url,
			{
				method: 'POST',
				body: body !== undefined ? JSON.stringify(body) : undefined,
			},
			false,
			call,
		);
	},

	/**
	 * POST avec body `FormData` (Story 8-1b §api-client) — le browser pose
	 * automatiquement `Content-Type: multipart/form-data; boundary=...`.
	 * Utilisé pour l'upload bank-import (XML CAMT.053).
	 * `call` (Story 31-1b, AC18b) : délai et rejeu — `{ timeoutMs:
	 * LONG_OPERATION_TIMEOUT_MS, retry: false }` pour un import complet.
	 */
	postFormData<T>(url: string, form: FormData, call?: CallOptions): Promise<T> {
		return request<T>(url, { method: 'POST', body: form }, false, call);
	},

	/** PUT avec body `FormData` : le jumeau de `postFormData` (Story 115-2b). */
	putFormData<T>(url: string, form: FormData, call?: CallOptions): Promise<T> {
		return request<T>(url, { method: 'PUT', body: form }, false, call);
	},

	/**
	 * PUT JSON. `call` (Story 87-5b) : `{ retry: false }` pour un geste qui écrit — une méthode
	 * non idempotente n'est de toute façon jamais rejouée ; le paramètre le dit à l'appel.
	 */
	put<T>(url: string, body?: unknown, call?: CallOptions): Promise<T> {
		return request<T>(
			url,
			{
				method: 'PUT',
				body: body !== undefined ? JSON.stringify(body) : undefined,
			},
			false,
			call,
		);
	},

	/**
	 * PATCH JSON — Story 8-5a-zero (`PATCH /api/v1/bank-accounts/{id}`).
	 * Aligné sur `put` et `post` : Content-Type application/json, JWT auto-injecté.
	 */
	patch<T>(url: string, body?: unknown): Promise<T> {
		return request<T>(url, {
			method: 'PATCH',
			body: body !== undefined ? JSON.stringify(body) : undefined,
		});
	},

	/** DELETE, corps JSON facultatif. `call` : comme pour `put` (Story 87-5b). */
	delete<T = void>(url: string, body?: unknown, call?: CallOptions): Promise<T> {
		return request<T>(
			url,
			{
				method: 'DELETE',
				body: body !== undefined ? JSON.stringify(body) : undefined,
			},
			false,
			call,
		);
	},
};
