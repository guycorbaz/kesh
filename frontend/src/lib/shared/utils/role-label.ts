/**
 * Libellé d'un rôle utilisateur dans la langue de l'interface (#1818).
 *
 * Les valeurs de rôle (`Admin`, `Comptable`, `Consultation`) sont celles que le serveur
 * enregistre et reçoit : elles ne changent jamais avec la langue. Seul l'affichage passe par
 * les clés `layout-role-*`.
 *
 * Le libellé se calcule à l'appel, jamais à l'import : `i18nMsg` lit un catalogue chargé après
 * l'import des modules.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { Role } from '$lib/shared/types/user';

/** Les trois rôles, en valeurs brutes (sans libellé : voir `userRoleLabel`). */
export const ROLE_OPTIONS: readonly Role[] = ['Admin', 'Comptable', 'Consultation'];

/** Libellé traduit d'un rôle ; un rôle inconnu du client se rend brut. */
export function userRoleLabel(role: string): string {
	switch (role) {
		case 'Admin':
			return i18nMsg('layout-role-admin', 'Admin');
		case 'Comptable':
			return i18nMsg('layout-role-comptable', 'Comptable');
		case 'Consultation':
			return i18nMsg('layout-role-consultation', 'Consultation');
		default:
			return role;
	}
}
