import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

/**
 * Garde Comptable+ (Story 101-2, #1986) — patron de `accounts/groups/+page.ts` : modifier une facture (`PUT /invoices/{id}`)
 * est réservé aux rôles Admin et Comptable. Un autre rôle est renvoyé à la liste des
 * factures, sans message. Le masquage ne protège rien : le 403 de la route fait foi.
 */
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/invoices');
	}
}
