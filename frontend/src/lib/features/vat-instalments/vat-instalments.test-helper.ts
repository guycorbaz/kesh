/**
 * Story 87-5b — fixtures des tests de l'écran des acomptes (formes de 87-5a AC-7 à AC-10).
 *
 * ⚠️ Module de test.
 */

import type { VatInstalment, VatInstalmentsOfYear } from './vat-instalments.types';

/** Un acompte saisi ouvert : 2027 n° 1, 1'500.00 au 30.05.2027. */
export function acompte(p: Partial<VatInstalment> = {}): VatInstalment {
	return {
		id: 7,
		year: 2027,
		sequence: 1,
		dueDate: '2027-05-30',
		amount: '1500.00',
		rfReference: null,
		note: null,
		paymentEntryId: null,
		paidAmount: null,
		status: 'open',
		interestFrom: null,
		version: 1,
		createdAt: '2027-01-10T09:00:00',
		updatedAt: '2027-01-10T09:00:00',
		notices: [],
		...p,
	};
}

/** Les acomptes de 2027, méthode effective, décompte annuel : trois attendus, aucun saisi. */
export function anneeDAcomptes(p: Partial<VatInstalmentsOfYear> = {}): VatInstalmentsOfYear {
	return {
		year: 2027,
		today: '2027-06-15',
		setting: { method: 'effective', periodicity: 'yearly' },
		expected: [
			{ sequence: 1, dueDate: '2027-05-30', share: '0.25' },
			{ sequence: 2, dueDate: '2027-08-30', share: '0.25' },
			{ sequence: 3, dueDate: '2027-11-30', share: '0.25' },
		],
		instalments: [],
		summary: { invoicedTotal: '0.00', paidTotal: '0.00', annualReturnId: null, annualTax: null, remainingToPay: null },
		notices: [],
		...p,
	};
}

/** Une erreur d'API (forme d'`ApiError`). */
export function erreurApi(status: number, code: string, message = `refus ${code}`) {
	return Object.assign(new Error(message), { name: 'ApiError', status, code, message });
}
