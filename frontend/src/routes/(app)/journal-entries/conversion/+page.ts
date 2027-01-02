import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

// Story 121-5 (#1318, #2340) — l'assistant Conversion passe des écritures : il est réservé à
// l'Administrateur et au Comptable ; la Consultation retourne à la liste des écritures. Le serveur
// refuse aussi en `403`.
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/journal-entries');
	}
}
