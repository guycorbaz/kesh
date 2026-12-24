/**
 * Story 85-4b (AC-12, C-4b-3, registre C-0-7) — le **type de prix** d'un article, d'une ligne de
 * facture et du réglage *Type de prix des articles neufs* : hors taxe (`net`, « HT ») ou TVA
 * comprise (`gross`, « TTC »).
 *
 * **Interface avec la story 8.3 de l'Epic 88 (88-3b, C-3b-9)** : `TYPES_DE_PRIX_SERVIS` est la
 * **seule** liste des types que l'écran offre ; elle alimente les trois `<select>` (article,
 * réglage, ligne) le jour où elle compte deux types. Tant qu'elle n'en compte qu'un, **aucun
 * sélecteur n'est rendu** : une ligne de texte dit le type en vigueur (clé
 * `products-price-type-net-only`, qui disparaît avec 88-3b), et c'est ce type-là qui part. 88-3b
 * la **retourne** à `['net', 'gross']` (elle ne la retire pas) et ajoute la clé
 * `products-price-type-gross`.
 */

/** Un type de prix (`PriceType` de `kesh-core`, valeurs de l'API). */
export type TypeDePrix = 'net' | 'gross';

/** Les types de prix que l'écran offre : `net` seul jusqu'à la story 8.3 de l'Epic 88. */
export const TYPES_DE_PRIX_SERVIS: readonly TypeDePrix[] = ['net'];

/**
 * La clé et le texte français (repli) de chaque type **servi**, pour les options d'un `<select>` :
 * `net` « HT ». `gross` « TTC » (`products-price-type-gross`) s'ajoute ici et au catalogue avec la
 * story 8.3 de l'Epic 88, non avant.
 */
export const LIBELLES_DES_TYPES: Partial<Record<TypeDePrix, { cle: string; repli: string }>> = {
	net: { cle: 'products-price-type-net', repli: 'HT' },
};

/**
 * La ligne de texte rendue **à la place d'un sélecteur** tant qu'un seul type est servi
 * (« Prix saisis hors taxe (HT) ») : clé et repli.
 */
export const TEXTE_DU_TYPE_UNIQUE = {
	cle: 'products-price-type-net-only',
	repli: 'Prix saisis hors taxe (HT)',
} as const;

/** Vrai tant qu'un seul type est servi : aucun sélecteur, la ligne de texte. */
export function unSeulTypeServi(): boolean {
	return TYPES_DE_PRIX_SERVIS.length === 1;
}

/**
 * Le type qui part pour un article ou une ligne : le type en vigueur (`courant`, celui de
 * l'article relu, ou de l'article dont vient une ligne) s'il est servi ; sinon le premier type
 * servi. Tant qu'un seul type est servi, c'est toujours lui (`net`).
 */
export function typeDePrixAEnvoyer(courant: TypeDePrix | null | undefined): TypeDePrix {
	if (courant && TYPES_DE_PRIX_SERVIS.includes(courant)) return courant;
	return TYPES_DE_PRIX_SERVIS[0];
}
