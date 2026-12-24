/**
 * Story 98-6 (#1978) — `lireDateSuisse` : la lecture d'une date saisie à la forme suisse
 * (fonction pure, sans horloge). Les sept règles de la fiche, aux bornes.
 */
import { describe, expect, it } from 'vitest';
import { lireDateSuisse, REPLI_ERR_DATE_FORMAT } from './swiss-date-parse';
import { formatSwissDate } from './swiss-date';

const ok = (iso: string) => ({ sorte: 'ok', iso });
const invalide = { sorte: 'invalide' };

describe('lireDateSuisse — valides', () => {
	it.each([
		['04.12.2026', '2026-12-04'],
		['4.12.2026', '2026-12-04'],
		['4.1.2026', '2026-01-04'],
		['4/12/2026', '2026-12-04'],
		['4-12-2026', '2026-12-04'],
		['  4.12.2026  ', '2026-12-04'],
		['31.12.2026', '2026-12-31'],
		['01.01.1000', '1000-01-01'],
		['31.12.9999', '9999-12-31'],
		['2026-12-04', '2026-12-04'],
	])('%s -> %s', (texte, iso) => {
		expect(lireDateSuisse(texte)).toEqual(ok(iso));
	});
});

describe('lireDateSuisse — vide', () => {
	it.each(['', '   '])('%j -> vide', (texte) => {
		expect(lireDateSuisse(texte)).toEqual({ sorte: 'vide' });
	});
});

describe('lireDateSuisse — année abrégée ou absente, refusée (Q3)', () => {
	it.each(['4.12.26', '4.12.00', '4.12.99', '4.12', '29.02', '04.12'])('%s invalide', (texte) => {
		expect(lireDateSuisse(texte)).toEqual(invalide);
	});
});

describe('lireDateSuisse — le calendrier', () => {
	it('bissextile', () => {
		expect(lireDateSuisse('29.02.2028')).toEqual(ok('2028-02-29'));
		expect(lireDateSuisse('29.02.2027')).toEqual(invalide);
		expect(lireDateSuisse('29.02.2000')).toEqual(ok('2000-02-29'));
		expect(lireDateSuisse('29.02.2100')).toEqual(invalide);
		expect(lireDateSuisse('28.02.2100')).toEqual(ok('2100-02-28'));
	});
	it.each(['31.04.2026', '31.06.2026', '31.09.2026', '31.11.2026', '30.02.2026'])('mois court %s invalide', (t) => {
		expect(lireDateSuisse(t)).toEqual(invalide);
	});
	it.each(['30.04.2026', '31.01.2026'])('%s valide', (t) => {
		expect(lireDateSuisse(t).sorte).toBe('ok');
	});
});

describe('lireDateSuisse — formes refusées', () => {
	it.each(['004.12.2026', '4.012.2026', '004.012.2026'])('longueur du jour ou du mois : %s', (t) => {
		expect(lireDateSuisse(t)).toEqual(invalide);
	});
	it.each(['00.12.2026', '32.12.2026', '4.00.2026', '4.13.2026'])('bornes de champs : %s', (t) => {
		expect(lireDateSuisse(t)).toEqual(invalide);
	});
	it.each(['4.12.2', '4.12.26', '4.12.202', '4.12.20266', '4.12.0026', '4.12.0999'])('année : %s', (t) => {
		expect(lireDateSuisse(t)).toEqual(invalide);
	});
	it.each(['4.12/2026', '4.12-2026', '4 12 2026', '4,12,2026', '4..12.2026', '4.12.', '.4.12', '4.12.2026.', '4.12.2026 x'])(
		'séparateurs : %j',
		(t) => {
			expect(lireDateSuisse(t)).toEqual(invalide);
		},
	);
	it.each(['2026-4-12', '2026-02-30', '0026-12-04'])('ISO : %s', (t) => {
		expect(lireDateSuisse(t)).toEqual(invalide);
	});
	it.each(['４.12.2026', '4.12.２０２６', '٤.12.2026', 'abc', "aujourd'hui", '04122026'])('caractères : %s', (t) => {
		expect(lireDateSuisse(t)).toEqual(invalide);
	});
});

describe('lireDateSuisse — aller-retour', () => {
	it('chaque jour de 1999 à 2101 se relit à l’identique', () => {
		const fin = Date.UTC(2101, 11, 31);
		let n = 0;
		for (let t = Date.UTC(1999, 0, 1); t <= fin; t += 86_400_000) {
			const iso = new Date(t).toISOString().slice(0, 10);
			expect(lireDateSuisse(formatSwissDate(iso))).toEqual(ok(iso));
			n++;
		}
		expect(n).toBeGreaterThan(37_000);
	});
});

describe('REPLI_ERR_DATE_FORMAT', () => {
	it('dit le format attendu', () => {
		expect(REPLI_ERR_DATE_FORMAT).toBe('Saisissez une date au format 04.12.2026.');
	});
});
