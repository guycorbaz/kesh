/**
 * Story 6.4 — helper Playwright pour seeder l'état DB déterministe via
 * l'endpoint gated `POST /api/v1/_test/seed` du backend kesh-api.
 *
 * Principe : chaque spec appelle `seedTestState('<preset>')` dans son
 * `beforeAll` (ou `beforeEach` pour les specs onboarding qui mutent le
 * singleton `onboarding_state` de façon irréversible). Le backend truncate
 * l'ensemble de la DB puis insère uniquement les rows du preset demandé —
 * les specs partent d'un état connu, indépendant de l'ordre d'exécution
 * Playwright.
 *
 * **Routing backend absolu** (cf. F1 review pass 1) : Playwright tourne
 * contre `:4173` (SvelteKit `preview`) et `:4173` ne proxy pas `/api/v1/*`
 * vers le backend `:80` (défaut post-Story v011-4). Le helper crée donc son
 * propre `APIRequestContext` ciblant `http://127.0.0.1` (override via
 * `KESH_BACKEND_URL`). On **ne dépend pas** de la `page`/`request`
 * injectés par Playwright.
 *
 * **Sécurité** : l'endpoint `/api/v1/_test/*` n'est monté que si
 * `KESH_TEST_MODE=true` dans l'env du backend ET le bind est loopback
 * (`KESH_HOST=127.0.0.1`). Sinon, le backend refuse de démarrer (garde-fou
 * `ConfigError::TestModeWithPublicBind`). Si l'endpoint est injoignable,
 * le helper throw avec un message explicite listant les vérifications.
 */

import {
	expect,
	request as playwrightRequest,
	type APIRequestContext,
	type Page,
} from '@playwright/test';

export type Preset =
	| 'fresh'
	| 'post-onboarding'
	| 'with-company'
	| 'with-data'
	| 'with-company-no-fy'
	// Story v011-5 AC #24 — DB vidée + 1 company stub seule (aucun user).
	// Le frontend `/me` retournera 423 → redirect /setup.
	| 'setup-required';

// Storage key constants (must match auth.svelte.ts — if keys change there, update here too)
const STORAGE_KEY_ACCESS_TOKEN = 'kesh:auth:accessToken';
const STORAGE_KEY_REFRESH_TOKEN = 'kesh:auth:refreshToken';
const STORAGE_KEY_EXPIRES_IN = 'kesh:auth:expiresIn';

/**
 * Résout et valide l'URL backend (code review P9).
 *
 * Sans validation, `KESH_BACKEND_URL=""` ferait que `baseURL: ''` dans
 * `newContext` accepte des POST relatifs contre le webServer Playwright
 * (`:4173`) → erreurs opaques. On throw early avec un message clair.
 */
function resolveBackendUrl(): string {
	const raw = process.env.KESH_BACKEND_URL ?? 'http://127.0.0.1';
	const trimmed = raw.trim();
	if (trimmed === '') {
		throw new Error('KESH_BACKEND_URL est vide — attendu URL absolue (ex: http://127.0.0.1).');
	}
	try {
		// Lance TypeError si l'URL est malformée.
		new URL(trimmed);
	} catch {
		throw new Error(
			`KESH_BACKEND_URL="${trimmed}" n'est pas une URL valide — attendu ex: http://127.0.0.1.`,
		);
	}
	return trimmed;
}

/**
 * Truncate la DB backend puis seed l'état correspondant au preset.
 *
 * @throws {Error} si l'endpoint répond != 200 (KESH_TEST_MODE désactivé,
 *                 backend éteint, ou preset invalide), ou si
 *                 `KESH_BACKEND_URL` est malformée.
 */
export async function seedTestState(preset: Preset): Promise<void> {
	const backendUrl = resolveBackendUrl();
	const ctx: APIRequestContext = await playwrightRequest.newContext({ baseURL: backendUrl });
	try {
		const res = await ctx.post('/api/v1/_test/seed', { data: { preset } });
		if (!res.ok()) {
			const body = await res.text().catch(() => '<no body>');
			throw new Error(
				`seedTestState(${preset}) failed: ${res.status()} ${res.statusText()} — ` +
					`body: ${body} — KESH_TEST_MODE may not be enabled on backend ${backendUrl}`,
			);
		}
	} finally {
		await disposeContextSafe(ctx);
	}
}

/**
 * Story 10-5 (T12.3.a) : helper obsolète post-Story 10-5 — le token JWT
 * n'est plus en localStorage, il est en cookie HttpOnly inaccessible JS.
 * Conservé pour rétro-compat documentaire, mais retourne `null` pour signaler
 * aux callers que cette voie ne fonctionne plus.
 *
 * @deprecated Use `authedApiContext(page)` qui clone le storageState
 * (incluant les cookies HttpOnly) du browser context.
 */
async function readAccessTokenFromStorage(page: Page): Promise<string | null> {
	// Defensive : check localStorage au cas où un test pré-Story 10-5 setrait
	// encore manuellement le token. Toujours retourne null en flow normal post-Story.
	return page.evaluate((key) => localStorage.getItem(key), STORAGE_KEY_ACCESS_TOKEN);
}

/**
 * Dispose un `APIRequestContext` en swallowing les erreurs de teardown.
 *
 * Motivation (Pass 1 code-review ECH-M1) : si `ctx.dispose()` throw dans un
 * `finally`, l'erreur originelle du `try` (e.g. assertion `expect(res.ok())
 * .toBeTruthy()` qui révèle un 401 ou 400) est silencieusement écrasée par
 * l'erreur de teardown. La cause originelle est perdue → diagnostic E2E très
 * difficile. Le wrapper console.warn préserve l'erreur originelle tout en
 * loggant la défaillance de teardown (cohérent avec le pattern défensif de
 * `clearAuthStorage` lignes ~104-107).
 *
 * Utilisation typique :
 * ```
 * const ctx = await authedApiContext(page);
 * try { ... } finally { await disposeContextSafe(ctx); }
 * ```
 */
export async function disposeContextSafe(ctx: APIRequestContext): Promise<void> {
	await ctx.dispose().catch((err) => {
		console.warn(
			'[test] APIRequestContext dispose failed:',
			err instanceof Error ? err.message : String(err),
		);
	});
}

/**
 * Construit un `APIRequestContext` Playwright qui partage la session
 * authentifiée du `page.context()` via clone du `storageState` (cookies
 * HttpOnly inclus).
 *
 * Utilisation : remplace les appels directs `page.request.post/get(...)`
 * dans les helpers de seed de spec files E2E quand l'endpoint cible est
 * authentifié. `page.request.*` est un client HTTP raw Playwright qui ne
 * propage pas automatiquement les cookies du browser context sur tous les
 * builds — le clone explicite garantit que les cookies HttpOnly
 * `kesh_access_token` + `kesh_refresh_token` (set par `login(page)`) sont
 * envoyés sur les appels API.
 *
 * Story 10-5 (T12.3.a Pass 3 F-PLAYWRIGHT-COOKIE-CROSS-CONTEXT-P3-2 D4 acté
 * Option a-ii) : plus de lecture `localStorage` ni d'injection
 * `Authorization: Bearer` header (Story 9-5-1b historique) — uniquement le
 * clone storageState pour propager les cookies HttpOnly. Le `dispose()`
 * reste safe sur ce context cloné (pas d'impact sur le browser context partagé).
 *
 * CR Pass 3 ECH3-M3 + BH3-L3 — **contrat strict** : `login(page)` doit
 * avoir été appelé avant `authedApiContext(page)`. Le helper throw si le
 * storageState ne contient aucun cookie (preuve qu'aucune session n'a été
 * établie). Préserve l'anti-pattern « 401 silencieux » que Story 9-5-1b
 * avait explicitement corrigé : sans ce throw, un dev qui oublie
 * `await login(page)` voit les requêtes API échouer en 401 plusieurs
 * lignes plus bas, debug plus difficile.
 *
 * Le caller est responsable de `await ctx.dispose()` après usage (try/finally
 * cohérent avec le pattern `seedTestState` ci-dessus). Le context n'est PAS
 * cached entre appels — chaque invocation crée un nouveau context, ce qui
 * évite les fuites de tokens entre tests (cohérent avec `clearAuthStorage`).
 *
 * @param page Page Playwright avec session authentifiée (post-`login`).
 * @returns APIRequestContext avec baseURL backend + cookies HttpOnly propagés.
 * @throws Error si `storageState.cookies` est vide (= `login(page)` non
 *               appelé). Le message d'erreur dirige le caller vers le fix.
 */
export async function authedApiContext(page: Page): Promise<APIRequestContext> {
	const storageState = await page.context().storageState();
	// CR Pass 3 BH3-L3 — garde-fou diagnostic : si aucun cookie n'est présent
	// dans le storageState, c'est qu'aucun login n'a eu lieu (ou clearCookies
	// vient d'être appelé). Throw avec message explicite plutôt que de
	// retourner un context qui produira des 401 plusieurs lignes plus bas.
	// Cohérent anti-pattern « 401 silencieux » Story 9-5-1b.
	if (storageState.cookies.length === 0) {
		throw new Error(
			'authedApiContext: no cookies in storageState — call login(page) before this helper ' +
				'(cf. anti-pattern « 401 silencieux » Story 9-5-1b)',
		);
	}
	return playwrightRequest.newContext({
		baseURL: resolveBackendUrl(),
		storageState,
	});
}

/**
 * Story 10-5 (T12.3.a) : nettoie les cookies HttpOnly d'auth entre tests
 * pour garantir l'isolation de session E2E.
 *
 * Pré-Story 10-5 : effaçait les clés `kesh:auth:*` de localStorage (les
 * tokens y étaient stockés). Post-Story 10-5 : les tokens sont en cookies
 * HttpOnly → `page.context().clearCookies()` est la bonne API. Le clean
 * localStorage est conservé en defensive cleanup pour purger les sessions
 * pre-Story 10-5 d'un browser context qui aurait persisté ces clés.
 *
 * L'ordre compte : stockage local (il faut la page), page vide, puis cookies.
 * La page finit sur `about:blank` : l'appelant navigue ensuite.
 *
 * @throws {Error} if page context is invalid (logged, not rethrown)
 */
export async function clearAuthStorage(page: Page): Promise<void> {
	try {
		// Defensive cleanup localStorage (purge sessions pre-Story 10-5).
		await page.evaluate((keys) => {
			for (const key of keys) {
				localStorage.removeItem(key);
			}
		}, [STORAGE_KEY_ACCESS_TOKEN, STORAGE_KEY_REFRESH_TOKEN, STORAGE_KEY_EXPIRES_IN]);
	} catch (error) {
		// If Playwright context is destroyed, log but don't fail test teardown
		console.warn(
			'[test] clearAuthStorage localStorage cleanup failed (page context may be destroyed):',
			error instanceof Error ? error.message : String(error),
		);
	}
	try {
		// #2225, #2013 : quitter la page de Kesh AVANT de retirer les cookies. Restée
		// ouverte, une de ses requêtes reçoit un 401 et mène à
		// `/login?reason=session_expired`, ce qui interrompt le `goto('/login')` suivant.
		await page.goto('about:blank');
	} catch (error) {
		console.warn(
			'[test] clearAuthStorage about:blank failed:',
			error instanceof Error ? error.message : String(error),
		);
	}
	try {
		// Story 10-5 — clear cookies (où sont les tokens HttpOnly post-Story).
		await page.context().clearCookies();
	} catch (error) {
		console.warn(
			'[test] clearAuthStorage clearCookies failed:',
			error instanceof Error ? error.message : String(error),
		);
	}
}

/**
 * E-mails capturés par le MockMailer (Story 21-8 — promu depuis `reminders.spec.ts`
 * et `invoice-send-email.spec.ts` où le corps était dupliqué mot pour mot, DRY).
 *
 * Endpoint `_test` **non authentifié** exposé uniquement en `KESH_TEST_MODE` avec
 * SMTP factice (le boot substitue un `MockMailer` capturant). Renvoie le tableau
 * `emails` (chaque entrée : `to`, `subject`, `body`, `attachmentFilename`, …).
 * Fail-fast explicite si le backend a été lancé sans SMTP factice (404).
 */
export async function fetchSentEmails(page: Page): Promise<Array<Record<string, unknown>>> {
	const res = await page.request.get(`${resolveBackendUrl()}/api/v1/_test/sent-emails`);
	expect(
		res.ok(),
		`GET /_test/sent-emails → ${res.status()} — backend démarré sans SMTP factice ? (cf. docs/testing.md)`,
	).toBeTruthy();
	return (await res.json()).emails;
}
