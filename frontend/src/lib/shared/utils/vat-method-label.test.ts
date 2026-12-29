/**
 * Story 81-6 (AC-5, AC-7) — l'assistant partagé des libellés de méthode de décompte TVA,
 * commun à l'écran des réglages et à celui des codes : famille `vat-method-`, repli français
 * au singulier (nom de la méthode), méthode brute si inconnue.
 */
import { describe, it, expect, vi } from 'vitest';

const calls: Array<[string, string]> = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string) => {
		calls.push([k, fallback]);
		return fallback;
	},
}));

import { VAT_METHOD_LABELS, isSimpleVatMethod, vatMethodLabel } from './vat-method-label';

describe('vatMethodLabel', () => {
	it('les trois méthodes, clé à tirets et repli français des réglages', () => {
		calls.length = 0;
		expect(vatMethodLabel('effective')).toBe('Méthode effective');
		expect(vatMethodLabel('net_tax_rate')).toBe('Taux de la dette fiscale nette (TDFN)');
		expect(vatMethodLabel('flat_rate')).toBe('Taux forfaitaire');
		expect(calls.map((c) => c[0])).toEqual([
			'vat-method-effective',
			'vat-method-net-tax-rate',
			'vat-method-flat-rate',
		]);
	});

	it('méthode inconnue : rendue brute, sans clé', () => {
		calls.length = 0;
		expect(vatMethodLabel('autre')).toBe('autre');
		expect(calls).toEqual([]);
	});

	it('table : les trois méthodes du serveur, suffixe à tirets', () => {
		expect(Object.keys(VAT_METHOD_LABELS)).toEqual(['effective', 'net_tax_rate', 'flat_rate']);
		for (const [m, [suffixe]] of Object.entries(VAT_METHOD_LABELS)) {
			expect(suffixe).toBe(m.replace(/_/g, '-'));
		}
	});
});

describe('isSimpleVatMethod (Story 86-5b, AC-4, M7)', () => {
	it('vrai pour les deux méthodes simples, faux pour l’effective et pour une valeur inconnue', () => {
		expect(isSimpleVatMethod('net_tax_rate')).toBe(true);
		expect(isSimpleVatMethod('flat_rate')).toBe(true);
		expect(isSimpleVatMethod('effective')).toBe(false);
		expect(isSimpleVatMethod('autre')).toBe(false);
		expect(isSimpleVatMethod('')).toBe(false);
	});
});
