/**
 * Story 87-5b (AC-1, AC-6, AC-9) — les formes servies par `/api/v1/vat-instalments` (87-5a AC-7 à
 * AC-10) et la référence d'un acompte au rapprochement (`vatLiability.vatInstalment`, 87-5a AC-12).
 *
 * Montants en chaînes au centime, dates `AAAA-MM-JJ`, statuts et notices **servis** : l'écran ne
 * calcule ni échéance, ni statut, ni reste à payer, ni révocation (mutation M-1).
 */

import type { VatReturnNotice } from '$lib/features/vat-returns/vat-returns.types';

/** Une notice d'un acompte ou de la liste (`code`, `params`, `message` traduit par le serveur). */
export type VatInstalmentNotice = VatReturnNotice;

/** Un acompte saisi (87-5a AC-7). */
export interface VatInstalment {
	id: number;
	year: number;
	sequence: number;
	dueDate: string;
	amount: string;
	rfReference: string | null;
	note: string | null;
	paymentEntryId: number | null;
	/** Le montant de l'écriture de paiement ; `null` tant que l'acompte n'est pas payé. */
	paidAmount: string | null;
	/** `open`, `paid` ou `overdue` ; une valeur inconnue s'affiche brute. */
	status: string;
	/** Premier jour de l'intérêt moratoire d'un `overdue` (servi, jamais recalculé). */
	interestFrom: string | null;
	version: number;
	createdAt: string;
	updatedAt: string;
	notices: VatInstalmentNotice[];
}

/** Un acompte légal attendu (`expected`, vide hors périodicité annuelle). */
export interface VatInstalmentExpected {
	sequence: number;
	dueDate: string;
	share: string;
}

/** Le résumé de l'année ; les trois derniers champs à `null` tant que l'initiale n'est pas déposée. */
export interface VatInstalmentsSummaryOfYear {
	invoicedTotal: string;
	paidTotal: string;
	annualReturnId: number | null;
	annualTax: string | null;
	remainingToPay: string | null;
}

/** `200` de `GET /api/v1/vat-instalments?year=`. */
export interface VatInstalmentsOfYear {
	year: number;
	/** La date (de Zurich) qui juge les statuts ; l'écran ne la lit pas (C-5b-8). */
	today: string;
	setting: { method: string; periodicity: string } | null;
	expected: VatInstalmentExpected[];
	instalments: VatInstalment[];
	summary: VatInstalmentsSummaryOfYear;
	notices: VatInstalmentNotice[];
}

/** Corps de `POST /api/v1/vat-instalments` (87-5a AC-8 ; `year` = l'année de l'écran). */
export interface CreateVatInstalmentBody {
	year: number;
	sequence: number;
	dueDate: string;
	amount: string;
	rfReference: string | null;
	note: string | null;
}

/**
 * Corps de `PUT /api/v1/vat-instalments/{id}` (87-5a AC-9) : `dueDate` et `amount` requis ;
 * `rfReference` et `note` toujours envoyés (une clé absente garde la valeur, `null` l'efface).
 */
export interface UpdateVatInstalmentBody {
	version: number;
	dueDate: string;
	amount: string;
	rfReference: string | null;
	note: string | null;
}

/** Le champ `instalments` du détail d'un décompte (87-5a AC-10), `null` hors initiale annuelle. */
export interface VatReturnInstalments {
	invoicedTotal: string;
	paidTotal: string;
	/** L'impôt du décompte ; absent → la ligne est omise, jamais recalculée. */
	annualTax?: string;
	remainingToPay: string;
	count: number;
	notices: VatInstalmentNotice[];
}

/** La référence d'un acompte au rapprochement (`vatLiability.vatInstalment`, 87-5a AC-12). */
export interface VatInstalmentRef {
	year: number;
	sequence: number;
	dueDate: string;
}
