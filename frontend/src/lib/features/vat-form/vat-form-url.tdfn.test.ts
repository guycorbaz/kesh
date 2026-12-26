// Story 86-5b (AC-7, M11) — l'activité dans l'adresse : lue seulement avec `box` et sans `rate`,
// écrite après `box`, à la place de `rate` ; aller-retour canonique.
import { describe, expect, it } from 'vitest';
import { buildVatFormSearch, parseVatFormUrl } from './vat-form-url';

const lire = (s: string) => parseVatFormUrl(new URLSearchParams(s));

describe('vat-form-url — activity (Story 86-5b)', () => {
	it('?year=2025&period=1&box=323&activity=7 est canonique', () => {
		const u = 'year=2025&period=1&box=323&activity=7';
		expect(lire(u)).toEqual({ year: 2025, period: 1, box: 323, rate: null, activity: 7 });
		expect(buildVatFormSearch(lire(u))).toBe(u);
	});

	it('avec `rate`, `activity` est ignoré (exclusifs, M11)', () => {
		const p = lire('year=2025&period=1&box=323&rate=6.2&activity=7');
		expect(p.activity).toBeUndefined();
		expect(p.rate).toBe('6.2');
		expect(buildVatFormSearch(p)).toBe('year=2025&period=1&box=323&rate=6.2');
	});

	it('sans `box`, ou valeur invalide : `activity` est absent', () => {
		expect(lire('year=2025&period=1&activity=7').activity).toBeUndefined();
		expect(lire('year=2025&period=1&box=323&activity=0').activity).toBeUndefined();
		expect(lire('year=2025&period=1&box=323&activity=x').activity).toBeUndefined();
	});

	it('`returnId` reste en dernier', () => {
		const u = 'year=2025&period=1&box=323&activity=7&returnId=4';
		expect(buildVatFormSearch(lire(u))).toBe(u);
	});

	it('écriture : `rate` l’emporte sur `activity`', () => {
		expect(buildVatFormSearch({ year: 2025, period: 1, box: 323, rate: '6.2', activity: 7 })).toBe(
			'year=2025&period=1&box=323&rate=6.2',
		);
	});
});
