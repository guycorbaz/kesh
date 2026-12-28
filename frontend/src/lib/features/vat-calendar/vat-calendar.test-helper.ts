/**
 * Story 87-4 — fixtures de l'échéancier pour les tests Vitest (montants et dates fictifs).
 * ⚠️ Module de test.
 */

import type { VatCalendar, VatCalendarPeriod } from './vat-calendar.types';

/** Une période trimestrielle de 2027, sans version. */
export function periode(n: number, surcharge: Partial<VatCalendarPeriod> = {}): VatCalendarPeriod {
	const mois = (n - 1) * 3 + 1;
	const du = `2027-${String(mois).padStart(2, '0')}-01`;
	return {
		number: n,
		calendarFrom: du,
		calendarTill: du,
		from: du,
		till: du,
		provisional: false,
		available: true,
		unavailableReason: null,
		filing: { status: 'none', currentReturnId: null, revision: null, filedAt: null, draftId: null },
		filingDue: '2027-05-30',
		paymentDueDate: '2027-05-30',
		deadlineStatus: 'to_file',
		filingInterestFrom: null,
		payment: null,
		...surcharge,
	};
}

/** Un échéancier trimestriel de 2027, au 2.3.2028. */
export function echeancier(surcharge: Partial<VatCalendar> = {}): VatCalendar {
	return {
		year: 2027,
		today: '2028-03-02',
		setting: { method: 'effective', periodicity: 'quarterly', consideration: 'agreed' },
		registered: true,
		periods: [periode(1)],
		correctionDeadlines: [],
		instalments: null,
		turnover: { amount: '84500.00', basis: 'vat_codes', threshold: '100000.00' },
		notices: [],
		...surcharge,
	};
}
