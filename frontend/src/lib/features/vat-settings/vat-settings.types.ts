/**
 * Story tva1-3 — types des réglages TVA (`/api/v1/vat-settings`).
 *
 * Les jetons (`method`, `periodicity`, `consideration`, `nature`, `code`) sont ceux
 * de `kesh-core::accounting::vat_settings` ; l'écran les lit, jamais ne les
 * recopie (les périodicités admises viennent de `rules`).
 */

export type VatMethod = 'effective' | 'net_tax_rate' | 'flat_rate';
export type VatPeriodicity = 'monthly' | 'quarterly' | 'half_yearly' | 'yearly';
export type VatConsideration = 'agreed' | 'received';
export type WarningNature = 'exception' | 'to_verify' | 'information';
export type Coverage = 'full' | 'partial' | 'none';

/** Une inscription au registre des assujettis. `registeredTo` : dernier jour, inclus. */
export interface VatRegistration {
	id: number;
	registeredFrom: string;
	registeredTo: string | null;
	/** Forme normalisée, `CHE109322551`. */
	vatNumber: string;
	/** `CHE-109.322.551` (le suffixe se met à l'affichage, par langue). */
	vatNumberFormatted: string;
	version: number;
}

/** Le réglage d'une année civile. */
export interface VatYearSetting {
	year: number;
	method: VatMethod;
	periodicity: VatPeriodicity;
	consideration: VatConsideration;
	receivedAuthorizedOn: string | null;
	afcReference: string | null;
	pricesIncludeVat: boolean;
	roundPayableTo5ct: boolean;
}

/** Une année réglée, avec sa version et sa couverture par les inscriptions. */
export interface VatYear extends VatYearSetting {
	version: number;
	registration: Coverage;
}

/** Les règles que l'écran applique (périodicités admises, taux forfaitaire). */
export interface VatRules {
	periodicitiesByMethod: Record<VatMethod, VatPeriodicity[]>;
	flatRateAllowed: boolean;
}

/**
 * Story 87-1b (AC-1 bis) — le compte différé d'un rôle tel que la validation le retiendrait
 * (87-1a, AC-11) : `ok` (un seul compte), `missing` (aucun), `ambiguous` (plusieurs, tous
 * nommés). Seulement des identifiants : numéros et noms se résolvent par la liste des comptes.
 */
export interface DeferredAccountState {
	status: 'ok' | 'missing' | 'ambiguous';
	accountIds: number[];
}

/** Story 87-1b — les deux rôles différés : TVA due (`payable`), impôt préalable (`recoverable`). */
export interface DeferredAccountsState {
	payable: DeferredAccountState;
	recoverable: DeferredAccountState;
}

export interface VatSettingsResponse {
	registrations: VatRegistration[];
	years: VatYear[];
	rules: VatRules;
	/**
	 * Story 87-1a (AC-11) — les comptes différés, quel que soit le réglage des années (l'écran
	 * décide quand les montrer). Facultatif : absent d'un serveur antérieur, rien n'est rendu.
	 */
	deferredAccounts?: DeferredAccountsState;
}

/** Le statut TVA à une date. */
export interface VatStatusResponse {
	date: string;
	subject: boolean;
	reason: 'not_registered' | 'year_not_set' | null;
	registration: { id: number | null; registeredFrom: string; registeredTo: string | null } | null;
	setting: VatYearSetting | null;
}

/** Un avertissement `{ code, nature, params }`. */
export interface VatWarning {
	code: string;
	nature: WarningNature;
	params: { year?: number; years?: number[] };
}

/** Toute réponse de mutation (et toute simulation) porte ses avertissements. */
export interface WithWarnings {
	warnings: VatWarning[];
}

export interface RegistrationPayload {
	registeredFrom: string;
	registeredTo: string | null;
	vatNumber: string;
	version?: number;
	reason?: string;
}

export interface YearPayload {
	method: VatMethod;
	periodicity: VatPeriodicity;
	consideration: VatConsideration;
	receivedAuthorizedOn: string | null;
	afcReference: string | null;
	pricesIncludeVat: boolean;
	roundPayableTo5ct: boolean;
	/** Omise pour créer l'année, exigée pour la remplacer. */
	version?: number;
	reason?: string;
}

export interface DeletePayload {
	version: number;
	reason?: string;
}
