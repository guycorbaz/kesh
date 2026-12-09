// Story 9-2b — Page export global ZIP.
//
// `ssr = false` : la page nécessite un browser réel pour déclencher le
// download (`URL.createObjectURL` + `<a download>`), cohérent
// reports/+page.ts pattern.
//
// Story 96-7 (#1982) : la garde Comptable+ est celle du journal d'audit,
// dont l'archive porte tout le contenu.

import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

/**
 * Garde Comptable+ (Story 96-7, #1982) : l'export de souveraineté contient
 * tout le journal d'audit ; il se télécharge par les rôles Admin et Comptable.
 * Un rôle Consultation est redirigé vers l'accueil. ⚠️ Le masquage d'interface
 * ne protège rien : c'est le 403 de la route (`/api/v1/exports/global.zip`)
 * qui fait foi.
 */
export function load() {
	const role = authState.currentUser?.role;
	if (browser && role !== 'Admin' && role !== 'Comptable') {
		throw redirect(302, '/');
	}
}
