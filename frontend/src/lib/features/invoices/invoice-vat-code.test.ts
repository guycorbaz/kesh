/**
 * Story 85-4b (AC-4, C-4b-11) — ce que l'écran fait d'une proposition : placée si compatible avec
 * le taux de la ligne, non posée sinon, rien sans proposition ; le rang « article » (son
 * équivalent pour la méthode compris) placé sous la source `article`.
 */
import { describe, it, expect } from 'vitest';
import { decisionDeProposition } from './invoice-vat-code';
import { aLaDate, codeDeFixture, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');
const TVA = par(JEU, 'TVA');
const EXPORT = par(JEU, 'EXPORT');

describe('decisionDeProposition (C-4b-11)', () => {
	it('taux du code égal au taux de la ligne : placée avec sa provenance', () => {
		expect(decisionDeProposition({ vatCodeId: TVA.id, source: 'account', method: 'effective' }, JEU, '8.10')).toEqual({
			genre: 'placer',
			vatCodeId: TVA.id,
			provenance: 'account',
		});
		expect(decisionDeProposition({ vatCodeId: TVA.id, source: 'account', method: 'effective' }, JEU, '8.1')).toMatchObject({
			genre: 'placer',
		});
	});

	it('taux différent : non posée, avec le taux du code (la ligne garde le sien)', () => {
		expect(decisionDeProposition({ vatCodeId: TVA.id, source: 'account', method: 'effective' }, JEU, '2.60')).toEqual({
			genre: 'non-posee',
			vatCodeId: TVA.id,
			rate: '8.10',
		});
	});

	it('code sans catégorie (0) sur une ligne à 0 : placé ; sur une ligne à 8.10 : non posé', () => {
		expect(decisionDeProposition({ vatCodeId: EXPORT.id, source: 'article', method: null }, JEU, '0.00')).toMatchObject({
			genre: 'placer',
			provenance: 'article',
		});
		expect(decisionDeProposition({ vatCodeId: EXPORT.id, source: 'article', method: null }, JEU, '8.10')).toMatchObject({
			genre: 'non-posee',
			rate: '0.00',
		});
	});

	it('catégorie sans taux à la date : placée quel que soit le taux de la ligne', () => {
		const neuf = codeDeFixture({ id: 600, code: 'NEUF', rateCategory: 'x', atDate: { date: '2026-06-15', rate: null, formBox: null } });
		expect(decisionDeProposition({ vatCodeId: 600, source: 'account', method: 'effective' }, [...JEU, neuf], '3.00')).toMatchObject({
			genre: 'placer',
		});
	});

	it('source `article` portant l’équivalent du code de l’article : placée telle quelle (85-4a C-4a-9)', () => {
		// Le serveur rend l'équivalent pour la méthode sous la source `article` : l'écran ne compare
		// rien au code de l'article, il place le code reçu.
		const r = decisionDeProposition({ vatCodeId: TVA.id, source: 'article', method: 'effective' }, JEU, '8.10');
		expect(r).toEqual({ genre: 'placer', vatCodeId: TVA.id, provenance: 'article' });
	});

	it('aucune proposition, échec, ou code absent de la liste : rien', () => {
		expect(decisionDeProposition(null, JEU, '8.10')).toEqual({ genre: 'aucune' });
		expect(decisionDeProposition({ vatCodeId: null, source: null, method: null }, JEU, '8.10')).toEqual({ genre: 'aucune' });
		expect(decisionDeProposition({ vatCodeId: 999, source: 'account', method: null }, JEU, '8.10')).toEqual({ genre: 'aucune' });
	});
});
