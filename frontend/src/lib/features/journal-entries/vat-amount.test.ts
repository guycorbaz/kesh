// Story 82-1b (AC-4) — tests de `lineVatAmount`, déménagés de `vat-purchase.test.ts` (supprimé
// avec le calcul frontal de l'assistant) : la fonction vit dans `vat-amount.ts`.
import { describe, expect, it } from 'vitest';
import { lineVatAmount, vatFromGross } from './vat-amount';

// Story 85-7b (AC-10, AC-19) — `vatFromGross`, miroir de `vat_from_gross` (`kesh-core`, vat.rs) :
// les exemples de sa documentation, et l'arrondi demi loin de zéro.
describe('vatFromGross (parité backend vat_from_gross)', () => {
	it('108.10 TTC à 8,1 % → 8.10 ; 100 TTC → 7.49', () => {
		expect(vatFromGross('108.10', '8.1')).toBe('8.10');
		expect(vatFromGross('100', '8.1')).toBe('7.49');
	});
	it('taux 0 → 0.00 ; virgule décimale admise', () => {
		expect(vatFromGross('100', '0')).toBe('0.00');
		expect(vatFromGross('102,60', '2.6')).toBe('2.60');
	});
	it('demi loin de zéro : 0.105 TTC à 5 % = 0.005 exact → 0.01', () => {
		// 0.105 × 5 / 105 = 0.005 exact → 0.01 (demi-pair donnerait 0.00).
		expect(vatFromGross('0.105', '5')).toBe('0.01');
	});
});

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
