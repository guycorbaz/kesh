/**
 * Story 87-4 (AC-10, AC-13) — types de l'écran *Mensuel → Échéancier TVA* : miroir de la réponse de
 * `GET /api/v1/vat-calendar?year=` (sérialisation `camelCase`). Montants en chaînes décimales,
 * dates `AAAA-MM-JJ` : l'écran ne calcule ni date ni statut (C-4-6, C-4-17).
 */

import type { VatFilingPeriod, VatPaymentStatus } from '$lib/features/vat-returns/vat-returns.types';

/** Le statut d'échéance d'une période (liste close de sept valeurs, AC-3). */
export type VatDeadlineStatus =
	| 'not_registered'
	| 'filed'
	| 'reopened'
	| 'overdue'
	| 'draft'
	| 'to_file'
	| 'upcoming';

/** Le montant de comparaison de l'Epic 104 (`ComparaisonRendue`). */
export interface VatCalendarComparison {
	basis: 'return' | 'delta' | string;
	computedAmountDue: string;
	periodTotal: string | null;
}

/** Le paiement d'une période : celui du détail de sa version courante (AC-4). */
export interface VatCalendarPayment {
	status: VatPaymentStatus | string;
	direction: 'payment' | 'refund' | null;
	amountDue: string | null;
	comparison: VatCalendarComparison | null;
	interestFrom: string | null;
}

/** Une période de l'échéancier : celle de `GET /vat-returns`, augmentée de ses échéances. */
export interface VatCalendarPeriod extends VatFilingPeriod {
	filingDue: string;
	paymentDueDate: string | null;
	deadlineStatus: VatDeadlineStatus | string;
	filingInterestFrom: string | null;
	payment: VatCalendarPayment | null;
}

/** La période de dépôt d'une correction (84-5). */
export interface VatCalendarDeadlinePeriod {
	year: number;
	period: number;
	from: string;
	till: string;
	periodicityAssumed: boolean;
}

/** Un délai de correction de l'exercice (`DelaiDeCorrection` de 84-5, tel quel). */
export interface VatCalendarCorrectionDeadline {
	fiscalYearId: number | null;
	fiscalYearName: string | null;
	fiscalYearEnd: string;
	assumedFiscalYearEnd: boolean;
	correctionDay: string;
	deadlinePeriod: VatCalendarDeadlinePeriod;
	filingDue: string;
	finalizedOn: string;
	finalized: boolean;
	deadlinePassed: boolean;
	status: 'open' | 'finalized' | 'deadline_passed' | string;
}

/** Un acompte : légal (87-4) ou saisi (87-5a). */
export interface VatCalendarInstalment {
	sequence: number;
	dueDate: string;
	/** La part de l'impôt d'un acompte légal ; `null` pour un acompte saisi (87-5a). */
	share: string | null;
	amount: string | null;
	instalmentId: number | null;
	status: 'expected' | VatPaymentStatus | string;
	interestFrom: string | null;
}

/** Les acomptes de l'année. */
export interface VatCalendarInstalments {
	source: 'legal' | 'recorded' | string;
	items: VatCalendarInstalment[];
}

/** Le chiffre d'affaires approché (AC-6). */
export interface VatCalendarTurnover {
	amount: string;
	basis: 'vat_codes' | 'revenue_accounts' | string;
	threshold: string;
}

/** Une notice servie, son message traduit par le serveur. */
export interface VatCalendarNotice {
	code: string;
	params: Record<string, unknown>;
	message: string;
}

/** `GET /api/v1/vat-calendar?year=`. */
export interface VatCalendar {
	year: number;
	today: string;
	setting: { method: string; periodicity: string; consideration: string } | null;
	registered: boolean;
	periods: VatCalendarPeriod[];
	correctionDeadlines: VatCalendarCorrectionDeadline[];
	instalments: VatCalendarInstalments | null;
	turnover: VatCalendarTurnover | null;
	notices: VatCalendarNotice[];
}
