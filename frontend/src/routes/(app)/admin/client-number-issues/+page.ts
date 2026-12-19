// Story 106-1 (#2049) — page réservée à l'Administrateur. Règle de Guy du
// 2026-12-15 : un rôle ne voit pas ce qu'il ne peut faire — un non-Administrateur
// qui ouvre l'adresse est renvoyé à la liste des contacts, sans que la page
// s'affiche. Défense en profondeur : le RBAC du serveur reste l'autorité.
import { browser } from '$app/environment';
import { redirect } from '@sveltejs/kit';
import { authState } from '$lib/app/stores/auth.svelte';

export const ssr = false;

export function load() {
	if (browser && authState.currentUser?.role !== 'Admin') {
		throw redirect(302, '/contacts');
	}
}
