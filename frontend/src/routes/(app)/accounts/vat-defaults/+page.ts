import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

/**
 * Garde Comptable+ (Story 82-3a, AC-7) — patron de `accounts/groups/+page.ts` : poser les codes
 * TVA par défaut est réservé aux rôles Admin et Comptable, ceux qui modifient déjà le plan (le
 * serveur garde aussi les routes). Un rôle Consultation est redirigé vers le plan comptable.
 */
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/accounts');
	}
}
