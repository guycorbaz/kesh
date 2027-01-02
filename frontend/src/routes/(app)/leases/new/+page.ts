import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

// Story 80-1b (L11) — la création d'une fiche de bail est réservée à Comptable+ (le serveur reste
// l'autorité : `403`). Un utilisateur Consultation qui ouvre l'adresse est renvoyé à la LISTE (et
// non à l'accueil, comme les comptes analytiques).
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/leases');
	}
}
