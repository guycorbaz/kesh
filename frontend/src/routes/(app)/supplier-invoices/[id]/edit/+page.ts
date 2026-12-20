import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

/**
 * Garde Comptable+ (Story 108-4, #2115) — patron de `invoices/new/+page.ts` : modifier une facture fournisseur (aucune lecture de `params` : le renvoi vaut avant toute lecture) est
 * réservé aux rôles Admin et Comptable. Un autre rôle est renvoyé à la liste des factures fournisseurs, sans message.
 * Le masquage ne protège rien : le 403 de la route fait foi.
 */
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/supplier-invoices');
	}
}
