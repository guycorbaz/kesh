// Story 98-2 (#1972, AC6) — la table « état de paiement → ton », en toutes lettres.
import { expect, it } from 'vitest';
import { PAYMENT_STATUS_TONES } from './payment-status-tone';

it('payée verte, impayée grise, en retard orange, partiellement payée bleue', () => {
	expect(PAYMENT_STATUS_TONES).toEqual({
		paid: 'success',
		unpaid: 'neutral',
		overdue: 'warning',
		partial: 'info',
	});
});
