// Story tva4b-5 (AC-1, AC-4, AC-5, AC-8, AC-9, AC-11) — le client des routes de comptabilisation
// (tva4b-1) et de paiement (tva4b-3) : adresses, paramètres d'aperçu, corps, `retry: false` sur le
// POST, `DELETE` avec corps.

import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ get: vi.fn(), post: vi.fn(), put: vi.fn(), del: vi.fn() }));

vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: { get: m.get, post: m.post, put: m.put, delete: m.del },
}));

import {
	cancelVatSettlement,
	getVatPaymentProposal,
	getVatSettlement,
	readVatReturnPayment,
	setVatReturnPayment,
	settleVatReturn,
} from './vat-return-settlement.api';

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
});

describe('vat-return-settlement.api', () => {
	it('lecture de la comptabilisation : sans aperçu, puis avec date et compte d’arrondi', async () => {
		await getVatSettlement(8);
		await getVatSettlement(8, { date: '2025-07-01' });
		await getVatSettlement(8, { date: '2025-07-01', roundingAccountId: 12 });
		await getVatSettlement(8, { roundingAccountId: 12, date: null });
		expect(m.get.mock.calls.map((c) => c[0])).toEqual([
			'/api/v1/vat-returns/8/settlement',
			'/api/v1/vat-returns/8/settlement?date=2025-07-01',
			'/api/v1/vat-returns/8/settlement?date=2025-07-01&roundingAccountId=12',
			'/api/v1/vat-returns/8/settlement?roundingAccountId=12',
		]);
	});

	it('comptabiliser : POST, corps tel quel, sans rejeu', async () => {
		const body = { version: 3, date: '2025-06-30', roundingAccountId: 12, fingerprint: 'abc' };
		await settleVatReturn(8, body);
		expect(m.post).toHaveBeenCalledWith('/api/v1/vat-returns/8/settlement', body, { retry: false });
	});

	it('annuler la comptabilisation : DELETE avec le seul corps { version }', async () => {
		await cancelVatSettlement(8, 4);
		expect(m.del).toHaveBeenCalledWith('/api/v1/vat-returns/8/settlement', { version: 4 });
	});

	it('paiement : PUT { version, rfReference, amountDue } ; proposition et détail en GET', async () => {
		await setVatReturnPayment(8, { version: 5, rfReference: null, amountDue: '-1250.50' });
		expect(m.put).toHaveBeenCalledWith('/api/v1/vat-returns/8/payment', {
			version: 5,
			rfReference: null,
			amountDue: '-1250.50',
		});
		await getVatPaymentProposal(8);
		await readVatReturnPayment(8);
		expect(m.get.mock.calls.map((c) => c[0])).toEqual([
			'/api/v1/vat-returns/8/payment/proposal',
			'/api/v1/vat-returns/8',
		]);
	});
});
