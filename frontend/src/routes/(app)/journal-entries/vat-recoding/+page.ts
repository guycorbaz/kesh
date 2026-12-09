import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

// Story 82-3c (AC-1, AC-11) — le recodage de la TVA est réservé à l'Administrateur et au
// Comptable ; la Consultation retourne à la liste des écritures. Le backend refuse aussi en
// `403` (défense en profondeur).
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/journal-entries');
	}
}
