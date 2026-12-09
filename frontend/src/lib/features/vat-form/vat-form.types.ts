/**
 * Story 83-2b — types de l'écran *Décompte TVA* : miroir du `FormulaireTva` de
 * `kesh-core::accounting::vat_form` (Story 83-1a, sérialisé en `camelCase`) et de la liste
 * des périodes de `GET /api/v1/vat-periods/{year}` (Story 83-1b).
 *
 * Les montants et les taux sont des **chaînes décimales** (`rust_decimal`, `serde-str`) :
 * l'écran ne les convertit jamais en `number` pour calculer. Les jetons de réglage
 * (`method`, `periodicity`, `consideration`) s'importent des réglages TVA, jamais recopiés.
 */

import type {
	VatConsideration,
	VatMethod,
	VatPeriodicity,
} from '$lib/features/vat-settings/vat-settings.types';

/** Pourquoi le formulaire d'une période n'est pas servi (`MotifFormulaireIndisponible::ALL`). */
export type VatFormUnavailableReason =
	| 'year_not_set'
	| 'not_registered'
	| 'method_not_served'
	| 'consideration_not_served';

/** Une période de la liste d'une année (`GET /vat-periods/{year}`). */
export interface VatPeriodListItem {
	number: number;
	calendarFrom: string;
	calendarTill: string;
	/** Bornes assujetties ; `null` si aucun jour inscrit. */
	from: string | null;
	till: string | null;
	provisional: boolean;
	available: boolean;
	unavailableReason: VatFormUnavailableReason | null;
}

/** La liste des périodes d'une année réglée. */
export interface VatPeriodsResponse {
	year: number;
	method: VatMethod;
	periodicity: VatPeriodicity;
	consideration: VatConsideration;
	roundPayableTo5ct: boolean;
	periods: VatPeriodListItem[];
}

/** La période d'un formulaire (champ `period` de `…/form`) — réemployé par 83-3b. */
export interface VatFormPeriod {
	year: number;
	number: number;
	periodicity: VatPeriodicity;
	calendarFrom: string;
	calendarTill: string;
	from: string | null;
	till: string | null;
	provisional: boolean;
}

/** Un chiffre de `figures` et son montant. */
export interface VatFormFigure {
	box: number;
	amount: string;
}

/** Une ligne par (chiffre, catégorie, taux) : ventes imposables ou acquisitions. */
export interface VatFormRateLine {
	box: number;
	category: string;
	rate: string;
	base: string;
	tax: string;
}

/** Les totaux du formulaire (`taxDue` au 399, `inputTax` au 479). */
export interface VatFormTotals {
	taxDue: string;
	inputTax: string;
	payable: string;
	payableRounded: string;
	acquisitionBase: string;
	acquisitionTax: string;
}

/** Ce qu'une ligne apporte à un chiffre ; `rate` seulement pour les 3xx et 38x. */
export interface VatFormContribution {
	box: number;
	rate: string | null;
	part: 'base' | 'tax';
	amount: string;
}

/** Une ligne codée suisse de la période et ses contributions. */
export interface VatFormLine {
	lineId: number;
	entryId: number;
	entryNumber: number;
	entryDate: string;
	journal: string;
	description: string;
	accountId: number;
	accountNumber: string;
	accountName: string;
	vatCodeId: number;
	vatCode: string;
	vatRole: string;
	vatGroup: number;
	debit: string;
	credit: string;
	declaredBase: string | null;
	contributions: VatFormContribution[];
}

/** Un avertissement du formulaire ; le code est une chaîne (un code inconnu reste affiché). */
export interface VatFormWarning {
	code: string;
	lineId?: number;
	category?: string;
	date?: string;
	box?: number;
	expected?: string;
	found?: string;
	blocking: boolean;
}

/** Une correction de l'impôt préalable (Story 83-4a) ; 83-3b la montre au détail. */
export interface VatFormCorrection {
	box: number;
	entryId: number;
	entryNumber: number;
	entryDate: string;
	vatCodeId: number;
	vatCode: string;
	reason: string;
	amount: string;
}

/**
 * La part non déductible d'un code d'achat partiellement déductible, à un taux (Story 83-4a,
 * AC-3) ; 83-3b la montre pour information. `rate` et les trois attendus valent `null` sans taux
 * de la catégorie à la date ; `deductiblePct` est la part du code **aujourd'hui** (C-4-13).
 */
export interface VatFormNonDeductible {
	vatCodeId: number;
	vatCode: string;
	kind: string;
	box: number | null;
	category: string | null;
	rate: string | null;
	deductiblePct: string;
	base: string;
	expectedTax: string | null;
	expectedDeductible: string | null;
	expectedNonDeductible: string | null;
	deductedTax: string;
}

/** Le formulaire de décompte d'une période (`GET …/{period}/form`). */
export interface VatForm {
	period: VatFormPeriod;
	method: VatMethod;
	consideration: VatConsideration;
	roundPayableTo5ct: boolean;
	figures: VatFormFigure[];
	suppliesPerRate: VatFormRateLine[];
	acquisitions: VatFormRateLine[];
	totals: VatFormTotals;
	lines: VatFormLine[];
	warnings: VatFormWarning[];
	corrections?: VatFormCorrection[];
	nonDeductible?: VatFormNonDeductible[];
}

/** Format d'export du formulaire. */
export type VatFormExportFormat = 'pdf' | 'csv';
