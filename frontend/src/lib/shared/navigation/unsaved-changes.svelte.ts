/**
 * Story 56-3 (AC-9, D12 récrite le 2026-11-28) — une saisie en cours demande confirmation avant de partir.
 *
 * # La garde
 *
 * `guardUnsavedChanges({ isDirty })`, appelée pendant l'initialisation d'une page ou d'un composant, pose un
 * `beforeNavigate`. Quand `isDirty()` est vrai, que la session est ouverte (`authState.isAuthenticated`) et
 * que la navigation n'est pas celle que rejoue *Quitter sans enregistrer* :
 * - type `leave` (fermeture de l'onglet, rechargement) : `cancel()`, qui fait paraître l'avertissement
 *   standard du navigateur (`beforeunload`), sans dialogue de Kesh ;
 * - tout autre type — `link`, `goto` (menu, onglets), `form`, `popstate` (*Retour*, *Suivant*) — :
 *   `cancel()`, et la navigation retenue est gardée pour le dialogue (`UnsavedChangesDialog`, monté une
 *   fois dans `routes/(app)/+layout.svelte`).
 *
 * « Modifié » est l'affaire de l'hôte : `isDirty()` compare la valeur courante à celle qui a été chargée.
 *
 * # Ce qui n'est jamais retenu
 *
 * Une déconnexion forcée (session expirée, fermeture pour inactivité, session révoquée) efface la session
 * (`authState.clearSession()`) avant de partir par `window.location` : la garde ne retient rien quand la
 * session est effacée. La déconnexion volontaire aussi (Q18, défaut).
 *
 * # Plusieurs gardes
 *
 * Une page et un composant peuvent garder à la fois : chaque garde reçoit la même navigation (SvelteKit
 * passe le même objet à tous les rappels), la retient si son hôte est sale, et la navigation retenue est
 * la même : un seul dialogue. Une garde se retire au démontage de son hôte.
 *
 * # Rejouer
 *
 * *Quitter sans enregistrer* rejoue la navigation une fois, sans garde : `goto(to.url)` pour `link`,
 * `goto` et `form` (une adresse d'un autre site part par `location.assign`), `history.go(delta)` pour un
 * `popstate`. La première navigation qui suit est exemptée, pour toutes les gardes. Les options d'un `goto`
 * d'origine (`replaceState`, `noScroll`…) ne sont pas rejouées.
 *
 * Le module de *Retour* (56-2) n'en est pas gêné : une navigation annulée n'a pas d'`afterNavigate`, son
 * automate revient au repos à la navigation suivante, la navigation rejouée comprise.
 */

import { beforeNavigate, goto } from '$app/navigation';
import { onDestroy } from 'svelte';
import { authState } from '$lib/app/stores/auth.svelte';

/** La part de l'objet `BeforeNavigate` de SvelteKit que la garde lit. */
export interface GuardedNavigation {
	type: string;
	to: { url: URL | null } | null;
	delta?: number;
	cancel(): void;
}

/** Une navigation retenue, que *Quitter sans enregistrer* rejouera. */
export type PendingNavigation = { type: 'popstate'; delta: number } | { type: string; url: URL };

let pending = $state<PendingNavigation | null>(null);
/** La prochaine navigation part sans garde (celle que rejoue *Quitter sans enregistrer*). */
let bypassNext = false;
/** La navigation en cours d'examen, partagée par les gardes : la même décision d'exemption pour toutes. */
let seen: { nav: object; bypass: boolean } | null = null;

/** L'état lu par le dialogue. */
export const unsavedChanges = {
	/** La navigation retenue, ou `null` : le dialogue est ouvert tant qu'elle ne l'est pas. */
	get pending(): PendingNavigation | null {
		return pending;
	},
};

function exempted(nav: GuardedNavigation): boolean {
	if (seen === null || seen.nav !== nav) {
		seen = { nav, bypass: bypassNext };
		bypassNext = false;
	}
	return seen.bypass;
}

function retain(nav: GuardedNavigation): void {
	if (nav.type === 'popstate' && typeof nav.delta === 'number') {
		nav.cancel();
		pending = { type: 'popstate', delta: nav.delta };
		return;
	}
	const url = nav.to?.url ?? null;
	if (url === null) return; // rien à rejouer : la navigation passe
	nav.cancel();
	pending = { type: nav.type, url };
}

/**
 * Garde l'hôte appelant : à appeler pendant l'initialisation d'une page ou d'un composant. `isDirty` est
 * relu à chaque navigation.
 */
export function guardUnsavedChanges(opts: { isDirty: () => boolean }): void {
	let alive = true;
	beforeNavigate((n) => {
		const nav = n as unknown as GuardedNavigation;
		if (!alive || exempted(nav)) return;
		if (!opts.isDirty() || !authState.isAuthenticated) return;
		if (nav.type === 'leave') {
			nav.cancel();
			return;
		}
		retain(nav);
	});
	onDestroy(() => {
		alive = false;
	});
}

/** *Rester sur la page* : la navigation retenue est oubliée, la saisie reste. */
export function stayOnPage(): void {
	pending = null;
}

/** *Quitter sans enregistrer* : la navigation retenue est rejouée une fois, sans garde. */
export async function leaveWithoutSaving(): Promise<void> {
	const p = pending;
	pending = null;
	if (p === null) return;
	bypassNext = true;
	if ('delta' in p) {
		history.go(p.delta);
	} else if (p.url.origin !== window.location.origin) {
		window.location.assign(p.url.href);
	} else {
		// Revue P1 (R1-2) : un `goto` rejeté, ou qui ne passe pas par les rappels (navigation déjà en cours),
		// ne laisse ni l'exemption armée pour le départ suivant, ni un rejet non géré (le dialogue l'appelle
		// par `void`). La navigation n'a pas eu lieu : la saisie reste, la garde aussi.
		try {
			await goto(p.url.href);
		} catch (err) {
			// La page reste, gardée ; l'échec est tracé pour le diagnostic (revue P2, R2-2).
			console.error('[leaveWithoutSaving]', err);
		} finally {
			bypassNext = false;
		}
	}
}

/** Tests seulement : remet le module à son état de départ. */
export function resetUnsavedChangesForTests(): void {
	pending = null;
	bypassNext = false;
	seen = null;
}
