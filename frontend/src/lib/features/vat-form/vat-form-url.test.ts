// Story 83-2b (AC-2) — l'état de l'écran *Décompte TVA* dans l'adresse : lecture, écriture,
// valeurs invalides ignorées, `rate` gardé en chaîne et comparé par valeur, aller-retour.
import { describe, expect, it } from 'vitest';
import { buildVatFormSearch, parseVatFormUrl, rateEquals } from './vat-form-url';

const lire = (s: string) => parseVatFormUrl(new URLSearchParams(s));

describe('parseVatFormUrl', () => {
	it('lit les quatre paramètres', () => {
		expect(lire('year=2025&period=2&box=303&rate=8.10')).toEqual({
			year: 2025,
			period: 2,
			box: 303,
			rate: '8.10',
		});
	});

	it('adresse vide → tout absent', () => {
		expect(lire('')).toEqual({ year: null, period: null, box: null, rate: null });
	});

	it('chacun jugé seul : invalide → absent', () => {
		expect(lire('year=999&period=2').year).toBeNull();
		expect(lire('year=10000').year).toBeNull();
		expect(lire('year=abc').year).toBeNull();
		expect(lire('year=2025&period=0').period).toBeNull();
		expect(lire('year=2025&period=-1').period).toBeNull();
		expect(lire('year=2025&period=1.5').period).toBeNull();
		expect(lire('year=2025&period=1&box=99').box).toBeNull();
		expect(lire('year=2025&period=1&box=1000').box).toBeNull();
		expect(lire('year=2025&period=1&box=303&rate=0').rate).toBeNull();
		expect(lire('year=2025&period=1&box=303&rate=0.00').rate).toBeNull();
		expect(lire('year=2025&period=1&box=303&rate=-8.1').rate).toBeNull();
		expect(lire('year=2025&period=1&box=303&rate=8,1').rate).toBeNull();
		expect(lire('year=2025&period=1&box=303&rate=abc').rate).toBeNull();
	});

	it('dépendances : rate sans box, box sans period, period sans year → ignorés', () => {
		expect(lire('year=2025&period=1&rate=8.1')).toEqual({
			year: 2025,
			period: 1,
			box: null,
			rate: null,
		});
		expect(lire('year=2025&box=303&rate=8.1')).toEqual({
			year: 2025,
			period: null,
			box: null,
			rate: null,
		});
		expect(lire('period=1&box=200')).toEqual({ year: null, period: null, box: null, rate: null });
		// Une valeur invalide compte comme absente pour les dépendances.
		expect(lire('year=2025&period=x&box=200').box).toBeNull();
	});

	it('rate gardé en chaîne : 8.10 ne devient pas 8.1', () => {
		expect(lire('year=2025&period=1&box=303&rate=8.10').rate).toBe('8.10');
		expect(lire('year=2025&period=1&box=303&rate=8.1').rate).toBe('8.1');
	});
});

describe('buildVatFormSearch', () => {
	it('ordre canonique year, period, box, rate', () => {
		expect(buildVatFormSearch({ rate: '8.10', box: 303, period: 2, year: 2025 })).toBe(
			'year=2025&period=2&box=303&rate=8.10',
		);
	});

	it('n’écrit que les paramètres présents et leurs dépendances', () => {
		expect(buildVatFormSearch({ year: 2025, period: null, box: 303, rate: '8.1' })).toBe('year=2025');
		expect(buildVatFormSearch({ year: null, period: 1, box: null, rate: null })).toBe('');
		expect(buildVatFormSearch({ year: 2025, period: 3, box: 200, rate: null })).toBe(
			'year=2025&period=3&box=200',
		);
	});

	it('aller-retour : build(parse(u)) === u pour toute adresse canonique', () => {
		for (const u of [
			'',
			'year=2025',
			'year=2025&period=1',
			'year=2025&period=4&box=200',
			'year=2024&period=12&box=303&rate=8.10',
			'year=2024&period=1&box=382&rate=2.6',
			'year=9999&period=1&box=999&rate=100',
		]) {
			expect(buildVatFormSearch(parseVatFormUrl(new URLSearchParams(u)))).toBe(u);
		}
	});
});

describe('rateEquals', () => {
	it('compare par valeur', () => {
		expect(rateEquals('8.1', '8.10')).toBe(true);
		expect(rateEquals('8.10', '8.1000')).toBe(true);
		expect(rateEquals('08.1', '8.1')).toBe(true);
		expect(rateEquals('8', '8.00')).toBe(true);
		expect(rateEquals('8.1', '7.7')).toBe(false);
		expect(rateEquals('81', '8.1')).toBe(false);
		expect(rateEquals(null, '8.1')).toBe(false);
		expect(rateEquals(null, null)).toBe(true);
	});
});
