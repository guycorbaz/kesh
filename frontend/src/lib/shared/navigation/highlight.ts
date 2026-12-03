/**
 * Story 56-1 (AC-4, AC-5, D4) — le surlignage d'une écriture, partagé par le Grand livre et la vue d'une
 * écriture (56-5).
 *
 * - Au premier rendu, la ligne prend un fond soutenu (`rowInitial`) ; un cadre peint plus tard (deux
 *   `requestAnimationFrame`, revue de code P1 de la 56-1), le fond pâle final
 *   (`row`), par une transition de couleur que `prefers-reduced-motion: reduce` supprime.
 * - La bordure gauche (`firstCell`), sur la première cellule, reste : la couleur n'est pas le seul signe
 *   (WCAG 1.4.1). `border-amber-700` plutôt que `-500` : contraste non textuel d'au moins 3:1 sur le fond
 *   pâle (WCAG 1.4.11 ; V6-4 de la validation, tranché au T0).
 *
 * ⚠️ Chaînes littérales entières : Tailwind ne voit que les classes écrites telles quelles.
 */
export const HIGHLIGHT_CLASSES = {
	/** Le fond pâle final, avec la transition (sans effet sous `prefers-reduced-motion`). */
	row: 'bg-amber-50 transition-colors duration-[1750ms] motion-reduce:transition-none',
	/** Le fond soutenu du premier rendu. */
	rowInitial: 'bg-amber-200 transition-colors duration-[1750ms] motion-reduce:transition-none',
	/** La bordure gauche, sur la première cellule de la ligne. */
	firstCell: 'border-l-4 border-amber-700',
} as const;

/**
 * L'attribut posé sur chaque ligne surlignée : la vue centre la première, et le module de *Retour* (56-2)
 * n'applique pas sa position mémorisée quand la page en porte une.
 */
export const SCROLL_TARGET_ATTRIBUTE = 'data-scroll-target';

/**
 * Story 56-5 (AC-3) — l'estompage, partagé par le Grand livre et la vue d'une écriture : `faded` est appelé un
 * cadre peint après le premier rendu (deux `requestAnimationFrame` : le rappel du premier tourne avant la
 * peinture de ce cadre ; celui du second, après qu'il a été peint avec le fond soutenu, si bien que la
 * transition a lieu — revue de code P1 de la 56-1, R1-3), ou au bout de 16 ms là où le navigateur n'a pas de
 * cadres (p. ex. jsdom). Rend l'annulation, à rendre par l'effet qui l'appelle.
 */
export function afterFirstPaint(faded: () => void): () => void {
	if (typeof requestAnimationFrame !== 'function') {
		const t = setTimeout(faded, 16);
		return () => clearTimeout(t);
	}
	let frame = requestAnimationFrame(() => {
		frame = requestAnimationFrame(faded);
	});
	return () => cancelAnimationFrame(frame);
}
