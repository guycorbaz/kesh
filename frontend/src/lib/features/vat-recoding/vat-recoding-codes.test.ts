/**
 * Story 82-3c (AC-1 bis, AC-9) — `CodesParDate` : un appel par date distincte, le même
 * chargeur rendu à chaque demande, aucune relecture d'une date déjà vue.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const listVatCodes = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes }));

import { CodesParDate } from './vat-recoding-codes.svelte';

beforeEach(() => {
	listVatCodes.mockReset();
	listVatCodes.mockResolvedValue([]);
});

describe('CodesParDate', () => {
	it('deux écritures de même date : un seul appel, le même chargeur', () => {
		const t = new CodesParDate();
		const a = t.pour('2024-03-04');
		const b = t.pour('2024-03-04');
		expect(a).toBe(b);
		expect(listVatCodes).toHaveBeenCalledTimes(1);
		expect(listVatCodes).toHaveBeenCalledWith('2024-03-04');
	});

	it('deux dates : deux appels', () => {
		const t = new CodesParDate();
		t.pour('2024-03-04');
		t.pour('2024-05-06');
		expect(listVatCodes).toHaveBeenCalledTimes(2);
		expect(t.taille).toBe(2);
	});

	it('page revisitée : aucun appel de plus, le chargeur garde sa liste', async () => {
		const t = new CodesParDate();
		const c = t.pour('2024-03-04');
		await vi.waitFor(() => expect(c.etat).toBe('loaded'));
		t.pour('2024-03-04');
		t.pour('2024-03-04');
		expect(listVatCodes).toHaveBeenCalledTimes(1);
	});

	it('échec : le chargeur passe en erreur, reessayer(date) relance pour SA date', async () => {
		listVatCodes.mockRejectedValueOnce(new Error('réseau'));
		const t = new CodesParDate();
		const c = t.pour('2024-03-04');
		await vi.waitFor(() => expect(c.etat).toBe('error'));
		t.reessayer('2024-03-04');
		await vi.waitFor(() => expect(c.etat).toBe('loaded'));
		expect(listVatCodes).toHaveBeenLastCalledWith('2024-03-04');
	});
});
