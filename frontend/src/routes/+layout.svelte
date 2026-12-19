<script lang="ts">
	import '../app.css';
	import { onMount, untrack } from 'svelte';
	import { sessionIdle } from '$lib/app/stores/session-idle.svelte';
	import favicon from '$lib/assets/favicon.svg';
	import { modeState } from '$lib/app/stores/mode.svelte';
	import DegradedBanner from '$lib/shared/components/DegradedBanner.svelte';
	import SessionIdleWarning from '$lib/shared/components/SessionIdleWarning.svelte';
	import { apiHealth } from '$lib/shared/utils/api-health.svelte';
	import { appVersion } from '$lib/shared/utils/app-version.svelte';
	import { featureFlags } from '$lib/shared/utils/feature-flags.svelte';
	import { passwordPolicy } from '$lib/shared/utils/password-policy.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg, loadI18nMessages } from '$lib/shared/utils/i18n.svelte';
	import { Toaster } from 'svelte-sonner';
	import OctagonXIcon from '@lucide/svelte/icons/octagon-x';
	import { configurerToastErreur } from '$lib/shared/utils/notify';

	let { children } = $props();

	// Story 98-7 (#1893) : les messages d'erreur restent à l'écran jusqu'à fermeture. Un seul point :
	// l'enveloppe de `toast.error`, idempotente, couvre tous les appels (directs ou par `notifyError`).
	configurerToastErreur();

	// Appliquer data-mode sur <html> pour activer les CSS custom properties
	// du mode Guidé/Expert. Safe car ssr = false (pas de SSR).
	// modeState.value est un getter réactif — $effect re-exécutera quand le mode change.
	$effect(() => {
		document.documentElement.setAttribute('data-mode', modeState.value);
	});

	// Story v0172-session (0.17.3, #876, C-v0172s-50) — le suivi d'activité de
	// la session, pour `(app)` comme pour `/onboarding`. L'effet ne s'abonne
	// qu'à l'IDENTIFIANT de l'utilisateur : `authState.login()` remplace l'objet
	// à chaque renouvellement (toutes les 15 minutes d'une session active), et un
	// abonnement à l'objet arrêterait puis redémarrerait le module. Les champs de
	// transit sont lus sous `untrack`. Le nettoyage arrête le module quand
	// l'identifiant devient nul, ou avant de le redémarrer pour un autre.
	//
	// Story 2067b (#2073, S21) — une session « rester connecté » échappe à la
	// fermeture pour inactivité : le module ne démarre pas, et s'arrête si la
	// marque devient vraie (connexion marquée dans un autre onglet, relue par
	// `/me`) ; il redémarre si elle repasse à faux. La marque est lue HORS
	// `untrack` (sinon un basculement n'arrêterait rien) ; un booléen inchangé ne
	// relance pas l'effet, si bien qu'un renouvellement ne redémarre rien.
	const sessionUserId = $derived(authState.currentUser?.userId ?? null);
	const sessionRemembered = $derived(authState.rememberDevice);
	$effect(() => {
		if (sessionUserId === null || sessionRemembered) return;
		untrack(() =>
			sessionIdle.start({
				idleTimeoutMinutes: authState.idleTimeoutMinutes,
				idleExpiresIn: authState.idleExpiresIn,
			}),
		);
		return () => sessionIdle.stop();
	});

	// Story 10.3 (AC #14bis) : ping /health initial au boot. Si la DB est down
	// dès le 1er chargement (ex. /login après reboot NAS avec DB non encore
	// prête), bascule en état dégradé pour afficher immédiatement le banner —
	// sans attendre qu'un fetch API spontané échoue. Wrappé en try/catch
	// silencieux : un échec ici signifie "DB inaccessible" → setDegraded() qui
	// démarrera le polling périodique de recovery.
	//
	// AC #14ter : `AbortSignal.timeout(2000)` borne le fetch à 2s. Sans ce
	// timeout, un kesh-api qui accepte TCP mais hang HTTP (NAS sous OOM /
	// MariaDB lock) bloque indéfiniment la Promise — le catch ne fire jamais,
	// `setDegraded()` n'est pas appelé, l'utilisateur stare devant une UI sans
	// indication jusqu'au 1er fetch lazy qui timeout à 30s.
	onMount(async () => {
		// Pass 3 H3 : charger les traductions i18n côté root layout pour que
		// `DegradedBanner` (et tous les autres consumers `i18nMsg`) respectent
		// le locale browser. Pré-Pass 3, `loadI18nMessages()` n'était appelé
		// que par `/onboarding/+page.svelte` → tout autre route landing montrait
		// le fallback FR figé indépendamment de la langue utilisateur.
		//
		// **Gate auth obligatoire** : l'endpoint `/api/v1/i18n/messages` est
		// derrière `require_auth` (`crates/kesh-api/src/lib.rs:270`). Sans token,
		// le call déclencherait le path 401 → refresh → fail (pas de refresh
		// token) → `clearSession()` + `window.location.replace('/login?reason
		// =session_expired')` (cf. `api-client.ts:60-104`). Ce redirect casse
		// la navigation `/login` natural state (tests E2E + UX réelle).
		// Skip le call si pas authentifié — fallback FR figé reste affiché sur
		// `/login` (Swiss FR fallback acceptable v0.1). Limitation à corriger
		// v0.2 via endpoint i18n public.
		if (authState.isAuthenticated) {
			void loadI18nMessages();
		}

		try {
			const res = await fetch('/health', { signal: AbortSignal.timeout(2000) });
			// #159 : `/health` renvoie aussi `version` (même en 503 DB-down) — on la
			// capte avant le check d'état pour que le footer/login affiche la version
			// du binaire backend qui tourne, y compris quand la DB est inaccessible.
			const body = (await res.json().catch(() => ({}))) as {
				db?: unknown;
				version?: unknown;
				forgotPasswordEnabled?: unknown;
				smtpConfigured?: unknown;
				rememberDeviceEnabled?: unknown;
				passwordMinLength?: unknown;
			};
			appVersion.set(body.version);
			// Story 2067b (#2073, S31) : la case « Rester connecté sur cet appareil »
			// de l'écran de connexion (`false` dans la réponse 503 : case absente).
			featureFlags.setRememberDeviceEnabled(body.rememberDeviceEnabled);
			// #2069 : longueur minimale des mots de passe réglée sur le serveur
			// (présente dans les 2 branches 200/503) — lue par les écrans de saisie.
			passwordPolicy.setPasswordMinLength(body.passwordMinLength);
			// Story 17-4d (DD-1/DC9) : flag recovery présent dans les 2 branches
			// 200/503 — conditionne le lien « Mot de passe oublié ? » du login.
			featureFlags.setForgotPasswordEnabled(body.forgotPasswordEnabled);
			// Story 20-3b2 : flag SMTP (envoi de factures) — même DRY /health.
			featureFlags.setSmtpConfigured(body.smtpConfigured);
			if (!res.ok || body.db !== true) {
				apiHealth.setDegraded();
			}
		} catch {
			apiHealth.setDegraded();
		}
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

<DegradedBanner />

<!-- Story v0174-session-2 (#895, C-v0174s-20) : l'avertissement avant la
     fermeture pour inactivité, rendu seulement si le temps restant est un
     nombre (un simulacre du module sans le champ ne rend rien). -->
{#if typeof sessionIdle.warningRemainingMs === 'number'}
	<SessionIdleWarning
		remainingMs={sessionIdle.warningRemainingMs}
		onStay={() => sessionIdle.stayActive()}
	/>
{/if}

{@render children()}
<!-- #1727 : l'aria-label du conteneur dans la langue de l'interface (la bibliothèque y ajoute seule « alt+T »). -->
<!-- Story 98-7 (#1893) : le bouton de fermeture des erreurs est nommé dans la langue de l'interface,
     et l'icône d'erreur porte le mot « Erreur : » masqué visuellement (lu avant le titre). -->
<Toaster
	theme="light"
	containerAriaLabel={i18nMsg('common-notifications', 'Notifications')}
	closeButtonAriaLabel={i18nMsg('common-close', 'Fermer')}
>
	{#snippet errorIcon()}
		<OctagonXIcon class="size-4" aria-hidden="true" />
		<span class="sr-only">{i18nMsg('common-error-label', 'Erreur :')}</span>
	{/snippet}
</Toaster>
