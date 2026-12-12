// Story 56-1 (AC-3, AC-7) — l'analyseur d'entier positif sûr, partagé.
import { describe, expect, it } from 'vitest';
import { isPositiveSafeInt, parsePositiveSafeInt } from './positive-int';

describe('parsePositiveSafeInt', () => {
	it.each([
		['1', 1],
		['42', 42],
		['9007199254740991', 9007199254740991],
	])('lit %s', (raw, n) => expect(parsePositiveSafeInt(raw)).toBe(n));

	it.each(['0', '-3', '01', '1.5', 'abc', '', ' 4', '9007199254740992'])('refuse « %s »', (raw) =>
		expect(parsePositiveSafeInt(raw)).toBeNull(),
	);

	it('refuse `null` et `undefined`', () => {
		expect(parsePositiveSafeInt(null)).toBeNull();
		expect(parsePositiveSafeInt(undefined)).toBeNull();
	});

	it('`isPositiveSafeInt` : les nombres qui s’écrivent en entier positif sûr', () => {
		expect(isPositiveSafeInt(3)).toBe(true);
		for (const n of [0, -1, 1.5, 2 ** 53, Number.NaN, null, undefined]) expect(isPositiveSafeInt(n)).toBe(false);
	});
});
