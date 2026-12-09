/**
 * Lecture du gabarit de page dans un source Svelte (Story 98-3, #1973), par `svelte/compiler`
 * et non par expression régulière : un `<h1>` ou un « Précédent » en commentaire ou dans le
 * script ne compte pas. Partagée par l'inventaire (`gabarit-inventory.test.ts`).
 */
import { parse } from 'svelte/compiler';

interface Noeud {
	type: string;
	name?: string;
	data?: string;
	value?: unknown;
	[cle: string]: unknown;
}

/** Tous les nœuds du balisage (le script et les commentaires sont exclus), en profondeur. */
function noeuds(source: string): Noeud[] {
	const out: Noeud[] = [];
	const visiter = (n: unknown): void => {
		if (!n || typeof n !== 'object') return;
		if (Array.isArray(n)) return n.forEach(visiter);
		const noeud = n as Noeud;
		if (noeud.type === 'Comment') return;
		out.push(noeud);
		Object.values(noeud).forEach(visiter);
	};
	visiter(parse(source, { modern: true }).fragment);
	return out;
}

/** Nombre de `<h1>` écrits dans le balisage d'un source Svelte. */
export function compterH1(source: string): number {
	return noeuds(source).filter((n) => n.type === 'RegularElement' && n.name === 'h1').length;
}

/** Nombre d'emplois d'un composant par son nom (`PageHeader`, `Pagination`, `EmptyState`). */
export function compterComposant(source: string, nom: string): number {
	return noeuds(source).filter((n) => n.type === 'Component' && n.name === nom).length;
}

const MOT_DE_PAGINATION = /Précédent|Suivant/;
const CLE_DE_PAGINATION = /^common-(previous|next)$/;

/**
 * Vrai quand le balisage écrit « Précédent » / « Suivant » (texte nu) ou demande les clés
 * `common-previous` / `common-next` (chaîne d'une expression du balisage), y compris leur repli.
 */
export function ecritUnePagination(source: string): boolean {
	return noeuds(source).some((n) => {
		if (n.type === 'Text') return MOT_DE_PAGINATION.test(n.data ?? '');
		if (n.type === 'Literal' && typeof n.value === 'string') {
			return CLE_DE_PAGINATION.test(n.value) || MOT_DE_PAGINATION.test(n.value);
		}
		return false;
	});
}
