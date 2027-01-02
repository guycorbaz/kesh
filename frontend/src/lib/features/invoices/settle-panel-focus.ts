import { tick } from 'svelte';

/** Le curseur n'est nulle part, ou sur un bouton qui s'est éteint sous lui (selon le navigateur). */
export function focusLost(): boolean {
	const active = document.activeElement;
	return active === null || active === document.body || active.matches(':disabled');
}

/**
 * Story 116-4a (#2277, D8) — rend le curseur qu'a perdu la fermeture du panneau de règlement : au bouton
 * d'ouverture s'il est présent et actif, sinon au titre de la page. Un curseur posé ailleurs entre-temps y reste.
 *
 * `openerTestid` vaut `null` après une issue inconnue ou un conflit de version : la relecture a rendu le bouton
 * actif, mais c'est l'avis, près du titre, qui est à lire. Le bouton se cherche par son `data-testid`, au moment
 * de l'appel : la relecture de l'échéancier en a créé un autre.
 */
export async function restoreSettleFocus(
	openerTestid: string | null,
	title: HTMLElement | null,
): Promise<void> {
	await tick();
	if (!focusLost()) return;
	const opener = openerTestid
		? document.querySelector<HTMLElement>(`[data-testid="${openerTestid}"]:not(:disabled)`)
		: null;
	(opener ?? title)?.focus();
}
