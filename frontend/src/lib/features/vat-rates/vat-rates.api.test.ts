/**
 * Story tva1-2b (#395, AC-1) — `listVatRates(history, date)` : la date part en `?date=`,
 * `history` et `date` ne se combinent jamais (le serveur rendrait `400`).
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const getMock = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: { get: (url: string) => getMock(url) },
}));

import { listVatRates } from './vat-rates.api';

beforeEach(() => {
	getMock.mockReset();
	getMock.mockResolvedValue([]);
});

describe('listVatRates (tva1-2b, AC-1)', () => {
	it('sans argument : la liste par défaut', async () => {
		await listVatRates();
		expect(getMock).toHaveBeenCalledWith('/api/v1/vat-rates');
	});
	it('history = true : l’historique complet (signature positionnelle conservée)', async () => {
		await listVatRates(true);
		expect(getMock).toHaveBeenCalledWith('/api/v1/vat-rates?history=true');
	});
	it('une date : `?date=AAAA-MM-JJ`', async () => {
		await listVatRates(false, '2023-05-01');
		expect(getMock).toHaveBeenCalledWith('/api/v1/vat-rates?date=2023-05-01');
	});
	it('history et date ensemble : promesse rejetée, aucune requête', async () => {
		await expect(listVatRates(true, '2023-05-01')).rejects.toThrow();
		expect(getMock).not.toHaveBeenCalled();
	});
});
