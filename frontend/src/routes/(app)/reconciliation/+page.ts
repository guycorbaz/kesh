import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

/**
 * Garde Comptable+ (Story 120-5a, #2176) : les propositions de rapprochement sont réservées aux
 * rôles Admin et Comptable (le serveur le garde aussi). Un rôle Consultation est renvoyé à la
 * liste des imports, sans message. Un `+page.ts` ne garde que cette page : les règles
 * d'affectation (`/reconciliation/rules`), que Consultation peut lire, restent ouvertes.
 */
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/bank-import');
	}
}
