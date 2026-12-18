import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

// Story tva1-1b (#394) — gestion des codes TVA réservée à l'Administrateur (C-1-14,
// patron de `settings/vat-rates`). Le backend monte les mutations dans `admin_routes`.
export function load() {
	if (browser && authState.currentUser?.role !== 'Admin') {
		throw redirect(302, '/');
	}
}
