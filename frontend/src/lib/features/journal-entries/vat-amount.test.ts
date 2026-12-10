// Story 82-1b (AC-4) — tests de `lineVatAmount`, déménagés de `vat-purchase.test.ts` (supprimé
// avec le calcul frontal de l'assistant) : la fonction vit dans `vat-amount.ts`.
import { describe, expect, it } from 'vitest';
import { lineVatAmount } from './vat-amount';

describe('lineVatAmount (parité backend line_vat_amount)', () => {
	it('taux normal 8.10 % sur 1000 → 81.00', () => {
		expect(lineVatAmount('1000', '8.10')).toBe('81.00');
	});

	it('taux réduit 2.60 % sur 1000 → 26.00', () => {
		expect(lineVatAmount('1000', '2.60')).toBe('26.00');
	});

	it('taux spécial 3.80 % sur 1000 → 38.00', () => {
		expect(lineVatAmount('1000', '3.80')).toBe('38.00');
	});

	it('taux exempt 0 → 0.00', () => {
		expect(lineVatAmount('1000', '0')).toBe('0.00');
	});

	it('normalise la virgule décimale (1000,50 @ 8.10 → 81.04)', () => {
		// 1000.50 × 8.10 / 100 = 81.0405 → round₂ = 81.04
		expect(lineVatAmount('1000,50', '8.10')).toBe('81.04');
	});

	it('tie-break half-up away-from-zero (0.10 @ 5 = 0.005 exact → 0.01)', () => {
		// 0.10 × 5 / 100 = 0.0050 exact ; half-up → 0.01 (half-even donnerait 0.00).
		expect(lineVatAmount('0.10', '5')).toBe('0.01');
	});
});
