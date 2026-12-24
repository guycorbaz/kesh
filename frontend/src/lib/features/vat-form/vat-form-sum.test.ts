// Story 83-2b (AC-7) — la somme décimale exacte du pied des détails.
import { describe, expect, it } from 'vitest';
import { sumAmounts } from './vat-form-sum';

describe('sumAmounts', () => {
	it('somme exacte à quatre décimales, sans arrondi', () => {
		expect(sumAmounts(['0.10', '0.20'])).toBe('0.3000');
		expect(sumAmounts(['10.0050', '0.0001'])).toBe('10.0051');
		expect(sumAmounts(['1000.00', '81.00', '0.005'])).toBe('1081.0050');
	});

	it('négatifs', () => {
		expect(sumAmounts(['100.00', '-250.50'])).toBe('-150.5000');
		expect(sumAmounts(['-0.01', '0.01'])).toBe('0.0000');
	});

	it('liste vide → "0.0000"', () => {
		expect(sumAmounts([])).toBe('0.0000');
	});

	it('valeur illisible (plus de quatre décimales, texte) → null', () => {
		expect(sumAmounts(['1.00001'])).toBeNull();
		expect(sumAmounts(['1.00', 'abc'])).toBeNull();
	});
});
