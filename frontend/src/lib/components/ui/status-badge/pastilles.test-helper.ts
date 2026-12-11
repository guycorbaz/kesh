/**
 * Lecture des pastilles dans un source Svelte (Story 98-1, #1970), par `svelte/compiler` et
 * non par expression régulière : un attribut peut contenir un `>`. Partagée par la garde des
 * deux listes (`status-badge.test.ts`) et par l'inventaire (`pastilles-inventory.test.ts`).
 */
import { parse } from 'svelte/compiler';

interface Noeud {
	type: string;
	name?: string;
	start: number;
	end: number;
	attributes?: { type: string; name: string; start: number; end: number }[];
	fragment?: { nodes: Noeud[] };
	[cle: string]: unknown;
}

/** Éléments et composants du balisage, dans l'ordre du source (scripts et commentaires exclus). */
function elements(source: string): Noeud[] {
	const out: Noeud[] = [];
	const visiter = (n: unknown): void => {
		if (!n || typeof n !== 'object') return;
		if (Array.isArray(n)) return n.forEach(visiter);
		const noeud = n as Noeud;
		if (noeud.type === 'RegularElement' || noeud.type === 'Component') out.push(noeud);
		Object.values(noeud).forEach(visiter);
	};
	visiter(parse(source, { modern: true }).fragment);
	return out.sort((a, b) => a.start - b.start);
}

/** Texte source de la valeur d'un attribut, guillemets ou accolades extérieurs retirés. */
function attribut(source: string, n: Noeud, nom: string): string | undefined {
	const a = n.attributes?.find((x) => x.type === 'Attribute' && x.name === nom);
	if (!a) return undefined;
	const brut = source.slice(a.start, a.end);
	const egal = brut.indexOf('=');
	return egal < 0 ? '' : brut.slice(egal + 2, -1);
}

const mots = (classes: string | undefined): string[] =>
	(classes ?? '').split(/[\s"'`{}]+/).filter(Boolean);

/** Forme pastille : un `<span>` aux coins arrondis, à marges `px-…` et `py-0.5`. */
function estPastille(source: string, n: Noeud): boolean {
	if (n.type !== 'RegularElement' || n.name !== 'span') return false;
	const classes = mots(attribut(source, n, 'class'));
	return (
		classes.some((c) => /^rounded(-|$)/.test(c)) &&
		classes.some((c) => c.startsWith('px-')) &&
		classes.includes('py-0.5')
	);
}

/** Nombre de pastilles faites à la main dans un source Svelte. */
export function compterPastilles(source: string): number {
	return elements(source).filter((n) => estPastille(source, n)).length;
}

/** Ce que la garde AC8 attend d'une liste. */
export interface ListeGardee {
	/** Chemin du source, depuis `frontend/`. */
	fichier: string;
	/** Expression attendue de `tone`. */
	ton: string;
	/** Expression attendue de `label`, qui ne s'écrit nulle part ailleurs. */
	libelle: string;
	/** `data-testid` de la cellule du total. */
	celluleTotal: string;
}

/** Les écarts d'une liste aux composants communs ; vide quand elle y passe en entier. */
export function ecartsDeLaListe(source: string, liste: ListeGardee): string[] {
	const ecarts: string[] = [];
	const els = elements(source);

	const badges = els.filter(
		(n) =>
			n.name === 'StatusBadge' &&
			attribut(source, n, 'tone') === liste.ton &&
			attribut(source, n, 'label') === liste.libelle,
	);
	if (badges.length !== 1) ecarts.push('état sans StatusBadge');
	if (source.split(`{${liste.libelle}}`).length - 1 > badges.length) {
		ecarts.push('état écrit hors de StatusBadge');
	}
	if (compterPastilles(source) > 0) ecarts.push('pastille faite à la main');

	const cellule = els.find((n) => attribut(source, n, 'data-testid') === liste.celluleTotal);
	if (!cellule) return [...ecarts, 'cellule du total introuvable'];
	const interieur = els.filter((n) => n.start >= cellule.start && n.end <= cellule.end);
	if (interieur.some((n) => mots(attribut(source, n, 'class')).includes('font-mono'))) {
		ecarts.push('total en font-mono');
	}
	if (!mots(attribut(source, cellule, 'class')).includes('text-right')) {
		ecarts.push('total non aligné à droite');
	}
	// Le montant est tout le contenu de la cellule : rien d'écrit à côté du composant.
	const contenu = (cellule.fragment?.nodes ?? []).filter(
		(n) => n.type !== 'Comment' && source.slice(n.start, n.end).trim() !== '',
	);
	if (contenu.length !== 1 || contenu[0].name !== 'Amount') ecarts.push('total sans Amount');
	return ecarts;
}
