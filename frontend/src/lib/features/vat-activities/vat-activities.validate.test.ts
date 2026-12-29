/** Story 86-2 (AC-3, AC-5, M6) — validation pure d'une activité et d'un taux net. */
import { describe, it, expect } from 'vitest';
import {
	ACTIVITY_LABEL_MAX_LEN,
	AFC_REFERENCE_MAX_LEN,
	activityNumberOf,
	validateActivityForm,
	validateNetRateForm,
	validateNetRateInput,
} from './vat-activities.validate';

describe('validateActivityForm', () => {
	it.each([
		['12345', null],
		['T0001', null],
		[' 12345 ', null],
		['1234', 'number-invalid'],
		['123456', 'number-invalid'],
		['t0001', 'number-invalid'],
		['T12345', 'number-invalid'],
		['ABCDE', 'number-invalid'],
		['', 'number-required'],
		['   ', 'number-required'],
	])('numéro « %s » → %s', (numero, attendu) => {
		expect(validateActivityForm({ activityNumber: numero, label: 'Conseil' })).toBe(attendu);
	});

	it('numéro envoyé rogné', () => {
		expect(activityNumberOf(' 12345 ')).toBe('12345');
	});

	it(`libellé : vide refusé, ${ACTIVITY_LABEL_MAX_LEN} admis, un de plus refusé`, () => {
		expect(ACTIVITY_LABEL_MAX_LEN).toBe(128);
		expect(validateActivityForm({ activityNumber: '12345', label: '  ' })).toBe('label-required');
		expect(validateActivityForm({ activityNumber: '12345', label: 'a'.repeat(128) })).toBeNull();
		expect(validateActivityForm({ activityNumber: '12345', label: 'a'.repeat(129) })).toBe('label-too-long');
	});
});

describe('validateNetRateInput (M6)', () => {
	it.each([
		['0', 'positive'],
		[0, 'positive'],
		['0.00', 'positive'],
		['0.01', null],
		['100', null],
		['100.01', 'range'],
		['6.234', 'decimals'],
		['', 'required'],
		[null, 'required'],
		['abc', 'invalid'],
		[7.8, null],
	])('« %s » → %s', (v, attendu) => {
		expect(validateNetRateInput(v as never)).toBe(attendu);
	});
});

describe('validateNetRateForm', () => {
	const ok = { year: 2026 as number | string | null, rate: '7.8', afcReference: '' };
	it('année entière de 1000 à 9999', () => {
		expect(validateNetRateForm(ok)).toBeNull();
		expect(validateNetRateForm({ ...ok, year: 999 })).toBe('year-invalid');
		expect(validateNetRateForm({ ...ok, year: 10000 })).toBe('year-invalid');
		expect(validateNetRateForm({ ...ok, year: null })).toBe('year-invalid');
		expect(validateNetRateForm({ ...ok, year: '2026.5' })).toBe('year-invalid');
	});
	it(`référence de ${AFC_REFERENCE_MAX_LEN} caractères au plus`, () => {
		expect(AFC_REFERENCE_MAX_LEN).toBe(64);
		expect(validateNetRateForm({ ...ok, afcReference: 'r'.repeat(64) })).toBeNull();
		expect(validateNetRateForm({ ...ok, afcReference: 'r'.repeat(65) })).toBe('reference-too-long');
	});
	it('taux : la règle de validateNetRateInput', () => {
		expect(validateNetRateForm({ ...ok, rate: '0' })).toBe('rate-positive');
	});
});
