import { goto } from '$app/navigation';

/**
 * Story 98-8 (#2060 à #2062, L6 de la revue P1) — ouvre le détail d'une ligne de tableau au clic de souris.
 *
 * Toute la ligne s'ouvre à la souris ; au clavier, c'est le lien « Voir » de la ligne qui s'ouvre. Un clic
 * qui vient d'un lien ou d'un bouton de la ligne lui appartient : sinon `Ctrl`+clic ouvrirait un onglet ET
 * quitterait la liste.
 *
 * @param e Événement de clic de la ligne.
 * @param href Adresse du détail.
 */
export function openFromRow(e: MouseEvent, href: string): void {
	if (e.target instanceof Element && e.target.closest('a, button')) return;
	void goto(href);
}
