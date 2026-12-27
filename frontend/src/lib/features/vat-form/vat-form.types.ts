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

/**
 * Story 86-5b (AC-1) — une ligne par activité d'une méthode simple (TDFN, taux forfaitaire), en
 * miroir d'une ligne par taux (C-5b-1) : `box` est le chiffre de la ligne « Prestations » du
 * formulaire (323, lu de la réponse), `base` le chiffre d'affaires **TVA comprise**. `rate`,
 * `ownRate` et `tax` valent `null` quand aucun taux net de l'année n'est de la méthode (taux net
 * manquant) : ils se rendent avant tout appel au formateur.
 */
export interface VatFormActivityLine {
	box: number;
	activityId: number;
	activityNumber: string;
	label: string;
	rate: string | null;
	ownRate: boolean | null;
	base: string;
	tax: string | null;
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
	/** Story 86-5b (AC-1) — l'activité d'une contribution d'activité (omise sinon). */
	activityId?: number;
	/** Story 86-5b (AC-1) — vrai pour une contribution hors des comptes de TVA (le 415 de la TDFN ; omis si faux). */
	outsideVatAccounts?: boolean;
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
	/** Story 86-5b (AC-1) — l'activité des deux avertissements de taux net (omise sinon). */
	activityId?: number;
	/** Story 86-9 (C-9-19) — raison, variante et origine de `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` (omises sinon). */
	reason?: string;
	variant?: string;
	origin?: string;
	/**
	 * Story 86-9 (revue P1 du point bloquant) — le geste que Kesh permet (`edit_entry`, `unvalidate_invoice`,
	 * `unvalidate_supplier_invoice`, `none`), l'écriture, son numéro et le montant de la ligne ; `confirmationRequired`
	 * (vrai seulement) : la ligne ne bloque pas, le dépôt demande de confirmer que Kesh ne la compte pas.
	 */
	remedy?: string;
	entryId?: number;
	entryNumber?: number;
	amount?: string;
	confirmationRequired?: boolean;
	/** Story 86-9 (revue Pt2p2) — l'effet d'une vente omise sur le chiffre d'affaires, et ce qui empêche de la corriger. */
	turnoverGap?: string;
	obstacles?: string[];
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
	/** Story 86-5b (AC-1) — les lignes par activité : omises en méthode effective (lues comme `[]`). */
	suppliesPerActivity?: VatFormActivityLine[];
	acquisitions: VatFormRateLine[];
	totals: VatFormTotals;
	lines: VatFormLine[];
	warnings: VatFormWarning[];
	corrections?: VatFormCorrection[];
	nonDeductible?: VatFormNonDeductible[];
	/** Les pièces écrites sans code TVA que la période ne compte pas : un avis, omis quand il est vide. */
	uncodedDocuments?: VatFormUncodedDocument[];
}

/** Une facture écrite sans code TVA (`uncodedDocuments`), et le jour où la période l'aurait comptée. */
export interface VatFormUncodedDocument {
	kind: 'invoice' | 'supplierInvoice';
	id: number;
	number: string | null;
	contactName: string;
	documentDate: string;
	entryId: number;
	countedOn: string;
}

/** Format d'export du formulaire. */
export type VatFormExportFormat = 'pdf' | 'csv';
