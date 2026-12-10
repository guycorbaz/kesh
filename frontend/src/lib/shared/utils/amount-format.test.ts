/**
 * `formatAmountOr` — l'enveloppe unique « montant lu en chaîne, formaté en notation suisse »
 * (#1518). Chaque test nomme la mutation qu'il attrape.
 */
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import Big from 'big.js';
import { describe, it, expect } from 'vitest';
import { formatAmountOr, formatSwissAmount, formatSwissRate } from './amount-format';
import * as balance from '$lib/features/journal-entries/balance';

describe('formatAmountOr', () => {
	it('un montant lisible : notation suisse, deux décimales (mutation : repli rendu à tort)', () => {
		expect(formatAmountOr('1234.5', 'repli')).toBe('1’234.50');
		expect(formatAmountOr('-1234567.89', 'repli')).toBe('-1’234’567.89');
	});

	it('nul, indéfini, vide : toujours « » et jamais le repli (mutation : repli pour `null`)', () => {
		expect(formatAmountOr(null, 'repli')).toBe('');
		expect(formatAmountOr(undefined, 'repli')).toBe('');
		expect(formatAmountOr('', 'repli')).toBe('');
	});

	it('une valeur illisible : le repli, tel quel (mutation : « » en dur ou lancer)', () => {
		expect(formatAmountOr('abc', 'abc')).toBe('abc');
		expect(formatAmountOr('abc', '')).toBe('');
		expect(formatAmountOr('1,5', '—')).toBe('—');
	});

	it('décimales : un nombre fixe le nombre de décimales', () => {
		expect(formatAmountOr('1.5', '', 4)).toBe('1.5000');
	});

	it('décimales : une fonction de la valeur est évaluée dans le `try` (mutation : évaluée hors enveloppe, elle lèverait)', () => {
		const deuxOuQuatre = (r: string) => (new Big(r).eq(new Big(r).round(2)) ? 2 : 4);
		expect(formatAmountOr('0.0040', '', deuxOuQuatre)).toBe('0.0040');
		expect(formatAmountOr('12.50', '', deuxOuQuatre)).toBe('12.50');
		// illisible : `new Big` lève DANS la fonction de décimales ; le repli s'applique.
		expect(formatAmountOr('abc', 'repli', deuxOuQuatre)).toBe('repli');
	});
});

describe('formatSwissAmount', () => {
	it('vit ici ; balance.ts la réexporte à l’identique (mutation : une seconde définition dans balance.ts)', () => {
		expect(balance.formatSwissAmount).toBe(formatSwissAmount);
		expect(formatSwissAmount(new Big('99999999999999.99'))).toBe('99’999’999’999’999.99');
	});
});

describe('formatSwissRate (virgule en français, point ailleurs)', () => {
	it('sans zéro final, au séparateur de la langue (mutation : virgule partout, ou point partout)', () => {
		expect(formatSwissRate('8.10', 'fr-CH')).toBe('8,1');
		expect(formatSwissRate('8.10', 'de-CH')).toBe('8.1');
		expect(formatSwissRate('2.60', 'it-CH')).toBe('2.6');
		expect(formatSwissRate('8.10', 'en-CH')).toBe('8.1');
		expect(formatSwissRate('3.75', 'fr-CH')).toBe('3,75');
	});
	it('suit la table commune au serveur (kesh-core, taux_court)', () => {
		const ici = dirname(fileURLToPath(import.meta.url));
		const table = JSON.parse(
			readFileSync(resolve(ici, '../../../../../crates/kesh-core/tests/fixtures/taux-courts.json'), 'utf-8'),
		) as { cas: { taux: string; locale: string; attendu: string }[] };
		expect(table.cas.length).toBeGreaterThanOrEqual(10);
		for (const c of table.cas) expect(formatSwissRate(c.taux, c.locale), JSON.stringify(c)).toBe(c.attendu);
	});
	it('un taux entier ou nul n’a pas de partie décimale', () => {
		expect(formatSwissRate('0.00', 'fr-CH')).toBe('0');
		expect(formatSwissRate('100.00', 'fr-CH')).toBe('100');
		expect(formatSwissRate('1000.00', 'de-CH')).toBe('1000');
	});
});

describe('amount-format.ts reste dans shared/', () => {
	it('n’importe rien de features/ (mutation : `formatSwissAmount` importé de balance.ts)', () => {
		const source = readFileSync(
			resolve(dirname(fileURLToPath(import.meta.url)), 'amount-format.ts'),
			'utf-8',
		);
		const imports = source.split('\n').filter((l) => /^\s*import\b/.test(l));
		expect(imports.length).toBeGreaterThan(0);
		expect(imports.filter((l) => l.includes('$lib/features') || l.includes('features/'))).toEqual(
			[],
		);
	});
});
