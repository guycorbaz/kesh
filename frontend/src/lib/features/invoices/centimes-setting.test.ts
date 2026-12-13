import { describe, expect, it } from 'vitest';
import {
	ROUNDING_THRESHOLD_CEILING,
	readCentimesSetting,
	settingChanged,
} from './centimes-setting';

// Story 101-9a (#2050, T6) — le lecteur d'un montant de réglage borné, au centime, partagé par
// le plafond de l'écart (100) et le seuil du compte d'arrondi (1).
describe('readCentimesSetting — seuil du compte d’arrondi (borne 1)', () => {
	it('la borne du seuil est 1', () => {
		expect(ROUNDING_THRESHOLD_CEILING).toBe(1);
	});

	it.each([
		['0', '0'],
		['0.00', '0.00'],
		['0.05', '0.05'],
		['1', '1'],
		['1.00', '1.00'],
		['0,25', '0.25'],
		[' 0.5 ', '0.5'],
	])('lit %s', (raw, payload) => {
		expect(readCentimesSetting(raw, ROUNDING_THRESHOLD_CEILING)).toEqual({ ok: true, payload });
	});

	it.each([
		['1.01', 'range'],
		['2', 'range'],
		['0.005', 'scale'],
		['1.250', 'ambiguous'],
		['abc', 'unreadable'],
		['-0.01', 'unreadable'],
		['-0,05', 'unreadable'],
		['-abc', 'unreadable'],
		['', 'empty'],
	])('refuse %s (%s)', (raw, problem) => {
		expect(readCentimesSetting(raw, ROUNDING_THRESHOLD_CEILING)).toEqual({ ok: false, problem });
	});

	it('la borne est celle de l’appelant : 1.01 passe sous la borne 100', () => {
		expect(readCentimesSetting('1.01', 100)).toEqual({ ok: true, payload: '1.01' });
	});
});

describe('settingChanged — seuil du compte d’arrondi', () => {
	it.each([
		['0.05', '0.05'],
		['0,05', '0.05'],
		['0.050', '0.05'],
		['1', '1.00'],
	])('« %s » contre « %s » rendu : égal', (typed, stored) => {
		expect(settingChanged(typed, stored, ROUNDING_THRESHOLD_CEILING)).toBe(false);
	});

	it.each([
		['0.06', '0.05'],
		['0', '0.05'],
		['1.01', '1.00'],
		['', '0.05'],
	])('« %s » contre « %s » rendu : changement', (typed, stored) => {
		expect(settingChanged(typed, stored, ROUNDING_THRESHOLD_CEILING)).toBe(true);
	});

	it('une valeur rendue absente compte pour un changement', () => {
		expect(settingChanged('0.05', undefined, ROUNDING_THRESHOLD_CEILING)).toBe(true);
	});
});
