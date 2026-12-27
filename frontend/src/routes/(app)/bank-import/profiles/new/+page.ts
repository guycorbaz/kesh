import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

/**
 * Garde Comptable+ (Story 108-3, #2112) — patron de `invoices/new/+page.ts` : créer un profil
 * d'import (`POST /bank-profiles`) est réservé aux rôles Admin et Comptable. Un autre rôle est
 * renvoyé à la liste des profils, sans message. Le masquage ne protège rien : le 403 de la route fait foi.
 */
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/bank-import/profiles');
	}
}
