/**
 * Story tva1-2b (#395, AC-1) — le store des taux met en cache **par clé** : la liste par
 * défaut (`getVatRates()`) et celle de chaque date (`getVatRates('2023-05-01')`). Une promesse
 * en vol par clé ; `resetVatRatesCache()` neutralise toutes les clés ; cache borné à 32 dates.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const listMock = vi.fn();
vi.mock('./vat-rates.api', () => ({
	listVatRates: (history?: boolean, date?: string) => listMock(history, date),
}));

import { getVatRates, resetVatRatesCache, VAT_RATES_CACHE_MAX_DATES } from './vat-rates.store.svelte';

const R = (rate: string) => ({ id: 1, category: 'normal', label: 'n', rate, validFrom: '2024-01-01', validTo: null, active: true, version: 1 });

beforeEach(() => {
	resetVatRatesCache();
	listMock.mockReset();
	listMock.mockImplementation(async (_h: boolean | undefined, d: string | undefined) => [R(d ?? 'defaut')]);
});

describe('store des taux par date (tva1-2b, AC-1)', () => {
	it('sans argument : la liste par défaut, sans date', async () => {
		await getVatRates();
		expect(listMock).toHaveBeenCalledWith(false, undefined);
	});

	it('deux dates : deux appels, chacun avec sa date', async () => {
		const a = await getVatRates('2023-05-01');
		const b = await getVatRates('2026-05-01');
		expect(listMock).toHaveBeenCalledTimes(2);
		expect(listMock).toHaveBeenNthCalledWith(1, false, '2023-05-01');
		expect(listMock).toHaveBeenNthCalledWith(2, false, '2026-05-01');
		expect(a[0].rate).toBe('2023-05-01');
		expect(b[0].rate).toBe('2026-05-01');
	});

	it('même date : un seul appel (cache), et une seule promesse en vol', async () => {
		const p1 = getVatRates('2023-05-01');
		const p2 = getVatRates('2023-05-01');
		await Promise.all([p1, p2]);
		await getVatRates('2023-05-01');
		expect(listMock).toHaveBeenCalledTimes(1);
	});

	it('la liste par défaut et une date sont deux clés distinctes', async () => {
		await getVatRates();
		await getVatRates('2023-05-01');
		await getVatRates();
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it('reset en vol : la réponse en vol ne remplit pas le cache, l’appel suivant relance', async () => {
		let resoudre!: (v: unknown) => void;
		listMock.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		const enVol = getVatRates('2023-05-01');
		resetVatRatesCache();
		resoudre([R('ancien')]);
		await enVol;
		const frais = await getVatRates('2023-05-01');
		expect(listMock).toHaveBeenCalledTimes(2);
		expect(frais[0].rate).toBe('2023-05-01');
	});

	it('un échec n’est pas mis en cache : l’appel suivant relance', async () => {
		listMock.mockRejectedValueOnce(new Error('réseau'));
		await expect(getVatRates('2023-05-01')).rejects.toThrow('réseau');
		await getVatRates('2023-05-01');
		expect(listMock).toHaveBeenCalledTimes(2);
	});

	it(`cache borné : au-delà de ${32} dates, la plus anciennement lue est évincée`, async () => {
		expect(VAT_RATES_CACHE_MAX_DATES).toBe(32);
		// Le store ne juge pas la date (le chargeur le fait) : des clés distinctes suffisent.
		const dates = Array.from({ length: 33 }, (_, i) => `2023-${String(i + 1).padStart(2, '0')}-01`);
		// 32 dates en cache ; la première relue redevient la plus récente.
		for (const d of dates.slice(0, 32)) await getVatRates(d);
		await getVatRates(dates[0]);
		expect(listMock).toHaveBeenCalledTimes(32);
		// La 33e évince la plus anciennement lue : `dates[1]`, non `dates[0]`.
		await getVatRates(dates[32]);
		expect(listMock).toHaveBeenCalledTimes(33);
		await getVatRates(dates[0]);
		expect(listMock).toHaveBeenCalledTimes(33);
		await getVatRates(dates[1]);
		expect(listMock).toHaveBeenCalledTimes(34);
	});
});
