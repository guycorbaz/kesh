/**
 * Menu latéral en accordéon (story 66-2, #852 et #959) : la logique pure.
 *
 * Un seul groupe est déplié à la fois. Le gabarit (`routes/(app)/+layout.svelte`) ne garde que
 * l'état Svelte et le rendu ; le choix du groupe ouvert, la lecture du stockage (nouveau format
 * et ancien format) et son écriture vivent ici, testés sans navigateur.
 *
 * Trois sources, dans l'ordre (`resolveOpenGroup`) :
 *  1. le geste de l'utilisateur sur la page courante (`touched`) ;
 *  2. à défaut, le groupe de la page courante (`landing`), non persisté ;
 *  3. à défaut, le choix mémorisé (`choice`), sinon `quotidien`.
 */

/** Clé unique du stockage : la clé d'un groupe, ou `none` (tout fermé). */
export const SIDEBAR_OPEN_KEY = 'kesh:sidebar:open';

/** Préfixe des trois clés de l'ancien format (`kesh:sidebar:expanded:<groupe>`), jamais écrites ni effacées. */
export const LEGACY_PREFIX = 'kesh:sidebar:expanded:';

/** Valeur stockée qui signifie « tous les groupes sont fermés ». */
export const NONE = 'none';

/** Groupe ouvert quand rien n'est mémorisé. */
export const DEFAULT_GROUP = 'quotidien';

/**
 * Anciens défauts, par groupe, quand la clé de l'ancien format manque (Quotidien et Mensuel
 * ouverts, Administration fermé). Ils servent à retrouver le premier groupe ouvert (D5).
 */
export const LEGACY_DEFAULTS: Readonly<Record<string, boolean>> = {
	quotidien: true,
	mensuel: true,
	administration: false,
};

/** Stockage injectable (le `localStorage` par défaut), pour simuler un stockage qui lève. */
export type SidebarStorage = Pick<Storage, 'getItem' | 'setItem'>;

/** Geste fait sur le chemin courant : `group === null` veut dire « tout fermé par l'utilisateur ». */
export interface SidebarTouch {
	path: string;
	group: string | null;
}

function defaultStorage(): SidebarStorage | null {
	try {
		return typeof localStorage === 'undefined' ? null : localStorage;
	} catch {
		return null;
	}
}

/**
 * Lit le choix mémorisé : la clé d'un groupe, ou `null` pour « tout fermé ».
 *
 * `kesh:sidebar:open` fait foi quand sa valeur est la clé d'un groupe de `groupKeys` ou `none` ;
 * toute autre valeur vaut clé absente. Sinon on lit l'ancien format avec ses anciens défauts et
 * l'on retient le premier groupe ouvert dans l'ordre du menu (aucun : `null`). Rien n'est écrit.
 * Un stockage indisponible ou qui lève donne le groupe par défaut.
 */
export function readOpenChoice(
	groupKeys: readonly string[],
	storage: SidebarStorage | null = defaultStorage(),
): string | null {
	if (!storage) return DEFAULT_GROUP;
	try {
		const stored = storage.getItem(SIDEBAR_OPEN_KEY);
		if (stored === NONE) return null;
		if (stored !== null && groupKeys.includes(stored)) return stored;
		for (const key of groupKeys) {
			const legacy = storage.getItem(LEGACY_PREFIX + key);
			const open = legacy === 'true' ? true : legacy === 'false' ? false : (LEGACY_DEFAULTS[key] ?? false);
			if (open) return key;
		}
		return null;
	} catch {
		return DEFAULT_GROUP;
	}
}

/**
 * Écrit le choix de l'utilisateur (`null` pour « tout fermé »). Appelée par un clic seulement.
 * Une écriture refusée (navigation privée, quota) est ignorée : le menu marche sans mémoire.
 */
export function writeOpenChoice(
	key: string | null,
	storage: SidebarStorage | null = defaultStorage(),
): void {
	if (!storage) return;
	try {
		storage.setItem(SIDEBAR_OPEN_KEY, key ?? NONE);
	} catch {
		// Stockage indisponible : on continue sans mémoire.
	}
}

/**
 * Le groupe ouvert (`null` : aucun). `touched` est ignoré dès que son chemin n'est plus
 * `pathname` : le rendu entre un changement de chemin et la remise à zéro par l'effet
 * n'applique ainsi jamais l'ancien geste.
 */
export function resolveOpenGroup(args: {
	touched: SidebarTouch | null;
	pathname: string;
	landing: string | null;
	choice: string | null;
}): string | null {
	const { touched, pathname, landing, choice } = args;
	if (touched && touched.path === pathname) return touched.group;
	if (landing !== null) return landing;
	return choice;
}

/**
 * L'entrée du menu qui correspond à la page (#1881) : l'adresse la plus **longue** qui égale le
 * chemin ou le précède jusqu'à un `/`. `/` ne correspond qu'à lui-même. `null` : aucune.
 */
export function entreeCourante(hrefs: readonly string[], pathname: string): string | null {
	let trouvee: string | null = null;
	for (const href of hrefs) {
		const correspond = href === pathname || (href !== '/' && pathname.startsWith(`${href}/`));
		if (correspond && (trouvee === null || href.length > trouvee.length)) trouvee = href;
	}
	return trouvee;
}
