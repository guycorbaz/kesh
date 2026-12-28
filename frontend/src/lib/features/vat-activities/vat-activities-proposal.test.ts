/** Story 86-2 (AC-8, AC-9, M2) — état initial de la proposition et corps de la confirmation. */
import { describe, it, expect } from 'vitest';
import {
	codeEnvoyable,
	corpsDeConfirmation,
	etatInitial,
	nombreCoches,
	type EtatProposition,
} from './vat-activities-proposal';
import type { CodeProposal, ProposedCode } from './vat-activities.types';

function code(p: Partial<ProposedCode>): ProposedCode {
	return {
		code: 'ACT12345',
		label: 'Ventes — Conseil',
		kind: 'sale',
		rateCategory: 'normal',
		methods: ['net_tax_rate', 'flat_rate'],
		activityId: 4,
		selected: true,
		codeTaken: false,
		equivalences: [{ method: 'effective', equivalentCodeId: 10 }],
		reverseEquivalences: [{ codeId: 10, method: 'net_tax_rate' }],
		equivalenceCandidates: [],
		existingEquivalences: [],
		...p,
	};
}

const PROPOSITION: CodeProposal = {
	codes: [
		code({}),
		code({
			code: 'ACT12345RED',
			rateCategory: 'reduced',
			selected: false,
			equivalences: [{ method: 'effective', equivalentCodeId: 11 }],
			reverseEquivalences: [{ codeId: 11, method: 'net_tax_rate' }],
		}),
		code({ code: 'ACT12345HEB', rateCategory: 'special', selected: false, codeTaken: true }),
	],
};

describe('etatInitial', () => {
	it('cases selon selected du serveur ; codeTaken décoché ; équivalences cochées', () => {
		const e = etatInitial(PROPOSITION);
		expect(e.codes.map((c) => c.coche)).toEqual([true, false, false]);
		expect(e.codes[0].equivalences).toEqual([true]);
		expect(e.codes[0].reverseEquivalences).toEqual([true]);
		expect(e.codes[0].code).toBe('ACT12345');
	});
	it('codeTaken et selected : décoché quand même', () => {
		const e = etatInitial({ codes: [code({ codeTaken: true, selected: true })] });
		expect(e.codes[0].coche).toBe(false);
	});
});

describe('codeEnvoyable', () => {
	it('code pris : non envoyable tant que le code court est inchangé', () => {
		const p = code({ codeTaken: true });
		expect(codeEnvoyable(p, 'ACT12345')).toBe(false);
		expect(codeEnvoyable(p, 'ACT12345B')).toBe(true);
		expect(codeEnvoyable(p, '  ')).toBe(false);
	});
});

describe('corpsDeConfirmation (M2)', () => {
	it('seulement les codes cochés, et leurs équivalences cochées', () => {
		const e: EtatProposition = etatInitial(PROPOSITION);
		e.codes[1].coche = false;
		const corps = corpsDeConfirmation(PROPOSITION, e);
		expect(corps).toEqual({
			codes: [
				{
					code: 'ACT12345',
					label: 'Ventes — Conseil',
					rateCategory: 'normal',
					equivalences: [{ method: 'effective', equivalentCodeId: 10 }],
					reverseEquivalences: [{ codeId: 10, method: 'net_tax_rate' }],
				},
			],
		});
	});

	it('code décoché : ses équivalences, même cochées, ne partent pas', () => {
		const e = etatInitial(PROPOSITION);
		e.codes[1].equivalences = [true];
		e.codes[1].reverseEquivalences = [true];
		const corps = corpsDeConfirmation(PROPOSITION, e);
		expect(corps.codes.map((c) => c.code)).toEqual(['ACT12345']);
		expect(JSON.stringify(corps)).not.toContain('"equivalentCodeId":11');
		expect(JSON.stringify(corps)).not.toContain('"codeId":11');
	});

	it('nom modifié repris, rogné ; équivalence décochée absente', () => {
		const e = etatInitial(PROPOSITION);
		e.codes[0].code = ' CONSEIL ';
		e.codes[0].label = ' Conseil, ventes ';
		e.codes[0].reverseEquivalences = [false];
		const corps = corpsDeConfirmation(PROPOSITION, e);
		expect(corps.codes[0].code).toBe('CONSEIL');
		expect(corps.codes[0].label).toBe('Conseil, ventes');
		expect(corps.codes[0].reverseEquivalences).toEqual([]);
		expect(corps.codes[0].equivalences).toHaveLength(1);
		e.codes[0].equivalences = [false];
		expect(corpsDeConfirmation(PROPOSITION, e).codes[0].equivalences).toEqual([]);
	});

	it('code pris, coché mais nom inchangé : jamais envoyé', () => {
		const e = etatInitial(PROPOSITION);
		e.codes[2].coche = true;
		expect(corpsDeConfirmation(PROPOSITION, e).codes.map((c) => c.code)).toEqual(['ACT12345']);
		expect(nombreCoches(PROPOSITION, e)).toBe(1);
	});

	it('aucune case cochée : corps vide', () => {
		const e = etatInitial(PROPOSITION);
		e.codes[0].coche = false;
		expect(corpsDeConfirmation(PROPOSITION, e).codes).toEqual([]);
		expect(nombreCoches(PROPOSITION, e)).toBe(0);
	});
});
