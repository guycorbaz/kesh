import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

// Story tva1-3 — les réglages TVA sont réservés à l'Administrateur. Le backend
// refuse aussi les mutations à tout autre rôle (défense en profondeur).
export function load() {
	if (browser && authState.currentUser?.role !== 'Admin') {
		throw redirect(302, '/');
	}
}
