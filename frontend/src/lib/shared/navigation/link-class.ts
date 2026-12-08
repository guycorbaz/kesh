/**
 * Story 55-2 (D17, AC-16) — le style des liens de Kesh : un lien se voit **sans la couleur** (WCAG 1.4.1),
 * par un soulignement léger, au repos comme au survol.
 *
 * - `LINK_CLASS` : la couleur des liens (`text-primary`, la seule depuis la Story 98-2, règle D1) et le
 *   soulignement léger, à 40 % de la couleur, plein au survol. Employée par `AccountLink` (Rapports) ; l'Epic 56 l'importe, sans copie.
 * - `LINK_UNDERLINE_CLASS` : le même soulignement **sans couleur**, à côté d'un `text-primary` écrit, ou seul :
 *   un lien souligné sans couleur écrite est bleu par `app.css`. `decoration-current/40` suit la couleur du lien.
 *
 * ⚠️ Chaînes littérales entières : Tailwind ne voit que les classes écrites telles quelles dans le code ;
 * ne pas les assembler.
 */

/** Lien de compte : couleur des liens (D1) et soulignement léger (D17). */
export const LINK_CLASS =
	'text-primary underline decoration-primary/40 underline-offset-2 hover:decoration-current';

/** Le soulignement léger seul. */
export const LINK_UNDERLINE_CLASS =
	'underline decoration-current/40 underline-offset-2 hover:decoration-current';
