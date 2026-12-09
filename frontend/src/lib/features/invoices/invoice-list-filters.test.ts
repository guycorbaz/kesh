import { describe, expect, it } from 'vitest';
import {
	PAYMENT_FILTERS,
	parsePaymentParam,
	paymentOptionAllowed,
	reconcileStatusAndPayment,
	statusOptionAllowed,
} from './invoice-list-filters';

describe('parsePaymentParam', () => {
	it('lit les quatre valeurs connues', () => {
		for (const v of PAYMENT_FILTERS) expect(parsePaymentParam(v)).toBe(v);
	});
	it('une valeur inconnue, vide ou absente donne all', () => {
		for (const v of ['bogus', 'PAID', 'Paid', '', null]) expect(parsePaymentParam(v)).toBe('all');
	});
	it('l\'ordre est Toutes, Impayées, En retard, Payées', () => {
		expect(PAYMENT_FILTERS).toEqual(['all', 'unpaid', 'overdue', 'paid']);
	});
});

describe('reconcileStatusAndPayment', () => {
	it('le paiement l\'emporte sur un statut brouillon ou annulé', () => {
		expect(reconcileStatusAndPayment('draft', 'paid')).toEqual({ status: '', payment: 'paid' });
		expect(reconcileStatusAndPayment('cancelled', 'overdue')).toEqual({
			status: '',
			payment: 'overdue',
		});
		expect(reconcileStatusAndPayment('draft', 'unpaid')).toEqual({ status: '', payment: 'unpaid' });
	});
	it('garde ce qui est cohérent', () => {
		expect(reconcileStatusAndPayment('validated', 'paid')).toEqual({
			status: 'validated',
			payment: 'paid',
		});
		expect(reconcileStatusAndPayment('', 'paid')).toEqual({ status: '', payment: 'paid' });
		expect(reconcileStatusAndPayment('draft', 'all')).toEqual({ status: 'draft', payment: 'all' });
		expect(reconcileStatusAndPayment('cancelled', 'all')).toEqual({
			status: 'cancelled',
			payment: 'all',
		});
	});
});

describe('options permises', () => {
	it('avec un paiement, Brouillon et Annulée sont refusés, Validée et Tous non', () => {
		expect(statusOptionAllowed('draft', 'paid')).toBe(false);
		expect(statusOptionAllowed('cancelled', 'unpaid')).toBe(false);
		expect(statusOptionAllowed('validated', 'paid')).toBe(true);
		expect(statusOptionAllowed('', 'overdue')).toBe(true);
	});
	it('sans paiement (Toutes), tous les statuts sont permis', () => {
		for (const s of ['', 'draft', 'validated', 'cancelled'] as const)
			expect(statusOptionAllowed(s, 'all')).toBe(true);
	});
	it('avec Brouillon ou Annulée, seules Toutes est permise', () => {
		for (const s of ['draft', 'cancelled'] as const) {
			expect(paymentOptionAllowed('all', s)).toBe(true);
			for (const p of ['unpaid', 'overdue', 'paid'] as const)
				expect(paymentOptionAllowed(p, s)).toBe(false);
		}
	});
	it('avec Validée ou Tous les statuts, tous les paiements sont permis', () => {
		for (const s of ['', 'validated'] as const)
			for (const p of PAYMENT_FILTERS) expect(paymentOptionAllowed(p, s)).toBe(true);
	});
});
