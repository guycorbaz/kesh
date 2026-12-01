// #1761 — lecture d'un `<input type="number">` lié : un champ vidé n'est jamais 0.

import { describe, it, expect } from 'vitest';
import { decimalOf, integerOf } from './number-input';

describe('decimalOf', () => {
	it('null, undefined → chaîne vide ; nombre → texte ; chaîne → rognée', () => {
		expect(decimalOf(null)).toBe('');
		expect(decimalOf(undefined)).toBe('');
		expect(decimalOf(8.1)).toBe('8.1');
		expect(decimalOf(-0)).toBe('0');
		expect(decimalOf('  7 ')).toBe('7');
	});
});

describe('integerOf', () => {
	it('un champ vidé (`null`, `undefined`, `\'\'`, espaces) est refusé, jamais 0', () => {
		for (const vide of [null, undefined, '', '   ']) expect(integerOf(vide)).toBeNull();
	});
	it('0 saisi explicitement est un entier valide', () => {
		expect(integerOf(0)).toBe(0);
		expect(integerOf('0')).toBe(0);
	});
	it('un entier, nombre ou chaîne, est lu ; un non-entier est refusé', () => {
		expect(integerOf(12)).toBe(12);
		expect(integerOf(' 12 ')).toBe(12);
		expect(integerOf(1.5)).toBeNull();
		expect(integerOf('abc')).toBeNull();
		for (const s of ['0x10', '1e3', '1.0', '1,5']) expect(integerOf(s)).toBeNull();
	});
});
