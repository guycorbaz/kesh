/**
 * Types de la feature `vat-codes` — l'écran *Paramètres → Codes TVA* (Story tva1-1b, #394).
 *
 * Représentation camelCase de `GET /api/v1/vat-codes` (Story tva1-1a, `VatCodeResponse`).
 * `deductiblePct` est une chaîne décimale (`"100.00"`), renvoyée telle quelle au `PUT`.
 */

/** Genre d'un code : ce qu'est l'opération pour le formulaire (`VatCodeKind`, `kesh-core`). */
export type VatCodeKind = 'sale' | 'purchase' | 'acquisition' | 'outside' | 'correction';

/** Méthode de décompte (`VatMethod`, `kesh-core`). */
export type VatMethod = 'effective' | 'net_tax_rate' | 'flat_rate';

/** Les cinq genres, dans l'ordre de tri du serveur. */
export const VAT_CODE_KINDS: readonly VatCodeKind[] = [
	'sale',
	'purchase',
	'acquisition',
	'outside',
	'correction',
];

/** Les trois méthodes, dans l'ordre de déclaration du serveur. */
export const VAT_METHODS: readonly VatMethod[] = ['effective', 'net_tax_rate', 'flat_rate'];

/** Une équivalence : pour `method`, que le code ne couvre pas, le code `equivalentCodeId`. */
export type VatCodeEquivalence = {
	method: VatMethod;
	equivalentCodeId: number;
};

/** Un code TVA, tel que le serveur le rend. */
export type VatCodeResponse = {
	id: number;
	code: string;
	/** Clé i18n (`vat-code-std-…`, codes du jeu) ou texte libre. */
	label: string;
	kind: VatCodeKind;
	/**
	 * Chiffre **posé** du formulaire, ou `null` : chiffre déduit du taux à la date (vente
	 * imposable, acquisition — Story 81-1c) ou régime sans chiffre.
	 */
	formBox: number | null;
	rateCategory: string | null;
	methods: VatMethod[];
	deductiblePct: string;
	active: boolean;
	version: number;
	/** `true` si le code est employé (cible d'une équivalence) : genre, chiffre, catégorie et méthodes figés. */
	inUse: boolean;
	equivalences: VatCodeEquivalence[];
	/**
	 * Juridiction du code (`CH` = décompte suisse ; Story 81-1c, AC-4). Toujours rendue par le
	 * serveur, jamais envoyée ; facultative ici pour les fixtures antérieures.
	 */
	jurisdiction?: string;
	/** Taux et chiffre à la date de `?date=` (Story 81-1c, AC-12) ; absent sans `date`. */
	atDate?: VatCodeAtDate;
};

/** Le taux et le chiffre d'un code à une date (`GET /vat-codes?date=`, Story 81-1c). */
export type VatCodeAtDate = {
	date: string;
	/** Chaîne décimale (`"8.10"`), ou `null` sans catégorie ou sans taux à la date. */
	rate: string | null;
	/** Chiffre du décompte suisse à la date (fixe ou déduit du taux), ou `null`. */
	formBox: number | null;
};

/** Corps de `POST /api/v1/vat-codes`. */
export type VatCodePayload = {
	code: string;
	label: string;
	kind: VatCodeKind;
	formBox: number | null;
	rateCategory: string | null;
	methods: VatMethod[];
	/** Chaîne décimale au point (`Decimal::from_str` du serveur ne lit pas la virgule). */
	deductiblePct: string;
	active: boolean;
	equivalences: VatCodeEquivalence[];
};

/** Corps de `PUT /api/v1/vat-codes/{id}` : le code entier et sa `version`. */
export type UpdateVatCodePayload = VatCodePayload & { version: number };

/** Un taux du jeu, désigné par sa catégorie et son début de validité. */
export type SwissSetRate = { category: string; validFrom: string };

/** Raison d'un taux ignoré : `exists` (déjà présent), `overlap` (un taux actif couvre la période). */
export type SwissSetSkipReason = 'exists' | 'overlap';

/** Compte rendu de `POST /api/v1/vat-codes/swiss-set`. */
export type SwissSetReport = {
	codesInstalled: string[];
	codesSkipped: string[];
	/** Story 83-4a (AC-14) : les anciens codes d'acquisition retirés (désactivés) ; vide d'ordinaire. */
	codesRetired: string[];
	ratesInstalled: SwissSetRate[];
	ratesSkipped: (SwissSetRate & { reason: SwissSetSkipReason })[];
};

/**
 * Réponse de `GET /api/v1/vat-codes/proposal?accountId=&date=` (Story 81-4b, AC-3 ; client de
 * la Story 81-5a) : le code proposé pour un compte à une date — son défaut, ou l'équivalent
 * pour la méthode en vigueur — ou `null`.
 */
export type VatCodeProposal = {
	vatCodeId: number | null;
	source: 'account' | 'equivalence' | null;
	method: VatMethod | null;
	/**
	 * Story 83-4a (AC-15) : le code d'acquisition de la famille du code proposé, mis en tête du
	 * groupe des acquisitions par le sélecteur (jamais choisi d'office) ; `null` sinon. Toujours
	 * rendu par le serveur ; facultatif ici pour les réponses simulées antérieures (absent = `null`).
	 */
	acquisitionCodeId?: number | null;
};
