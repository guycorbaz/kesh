/**
 * Store des feature-flags backend (Svelte 5 runes) — Story 17-4d (DD-1).
 *
 * Les flags proviennent du **backend au runtime** : champs de la réponse
 * `GET /health` (présents dans les DEUX branches 200/503, indépendants de
 * l'état DB — DC9 Story 17-4c). Peuplé au boot par le ping `/health` du root
 * layout (`+layout.svelte`) et par les pings de recovery `pollHealth`
 * (`api-health.svelte.ts`) — pattern identique à `app-version.svelte.ts`.
 *
 * `forgotPasswordEnabled` : défaut **`false`** tant que `/health` n'a pas
 * répondu — le lien « Mot de passe oublié ? » du login reste masqué sur une
 * installation feature-off plutôt que d'apparaître puis disparaître (anti-flash
 * et anti-faux-affordance, cf. story 17-4d « Pièges connus »).
 *
 * ⚠️ État `$state` module-level : sûr UNIQUEMENT parce que l'app est CSR pure
 * (`ssr = false` + `prerender = false`, `routes/+layout.ts`) — en SSR ce serait
 * un état partagé inter-requêtes. Même contrainte (et même pattern) que
 * `app-version.svelte.ts` et `api-health.svelte.ts` (Pass 1 17-4d BH#4).
 *
 * Limitation connue (Pass 1 ECH#2, acceptée v0.2) : le flag est figé à la
 * valeur du boot tant qu'aucun épisode dégradé ne déclenche `pollHealth` — un
 * admin qui active `KESH_FEATURE_FORGOT_PASSWORD` à chaud n'est reflété dans
 * les onglets déjà ouverts qu'au prochain rechargement de page.
 */

let _forgotPasswordEnabled = $state<boolean>(false);

// Story 20-3b2 : même défaut `false` anti-faux-affordance — le bouton
// « Envoyer par e-mail » reste grisé tant que /health n'a pas confirmé le SMTP.
let _smtpConfigured = $state<boolean>(false);

// Story 2067b (#2073) : même défaut `false` — la case « Rester connecté sur cet
// appareil » de l'écran de connexion reste absente tant que /health n'a pas dit
// que l'administrateur autorise la fonction. Même limite que ci-dessus : figé à la
// valeur du démarrage hors d'un épisode dégradé (R1284 du manuel utilisateur).
let _rememberDeviceEnabled = $state<boolean>(false);

export const featureFlags = {
	/** `true` si le backend expose le recovery self-service (KESH_FEATURE_FORGOT_PASSWORD). */
	get forgotPasswordEnabled(): boolean {
		return _forgotPasswordEnabled;
	},

	/** Mémorise le flag renvoyé par `/health`. No-op si la valeur n'est pas un booléen. */
	setForgotPasswordEnabled(value: unknown): void {
		if (typeof value === 'boolean') {
			_forgotPasswordEnabled = value;
		}
	},

	/** `true` si le transport SMTP est prêt (config complète ET mailer construit — envoi de factures disponible). */
	get smtpConfigured(): boolean {
		return _smtpConfigured;
	},

	/** Mémorise le flag renvoyé par `/health`. No-op si la valeur n'est pas un booléen. */
	setSmtpConfigured(value: unknown): void {
		if (typeof value === 'boolean') {
			_smtpConfigured = value;
		}
	},

	/** `true` si l'administrateur autorise les sessions « rester connecté » (`/health`). */
	get rememberDeviceEnabled(): boolean {
		return _rememberDeviceEnabled;
	},

	/** Mémorise le flag renvoyé par `/health`. No-op si la valeur n'est pas un booléen. */
	setRememberDeviceEnabled(value: unknown): void {
		if (typeof value === 'boolean') {
			_rememberDeviceEnabled = value;
		}
	},
};
