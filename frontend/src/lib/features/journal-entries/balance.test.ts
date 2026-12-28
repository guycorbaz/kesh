import { describe, expect, it } from 'vitest';
import Big from 'big.js';
import {
	amountEntryPayload,
	amountEntryProblem,
	classifyLine,
	computeBalance,
	formatSwissAmount,
	isValidAmount,
	journalAmountReader,
	lineAmountProblem,
	parseAmount,
	readJournalAmount
} from './balance';

describe('isValidAmount', () => {
	it('accepte les entiers', () => {
		expect(isValidAmount('10')).toBe(true);
		expect(isValidAmount('123456789')).toBe(true);
	});

	it('accepte 1 à 4 décimales', () => {
		expect(isValidAmount('10.1')).toBe(true);
		expect(isValidAmount('10.12')).toBe(true);
		expect(isValidAmount('10.1234')).toBe(true);
	});

	it('rejette plus de 4 décimales', () => {
		expect(isValidAmount('10.12345')).toBe(false);
		expect(isValidAmount('10.99999')).toBe(false);
	});

	it('accepte virgule et point', () => {
		expect(isValidAmount('10,50')).toBe(true);
		expect(isValidAmount('10.50')).toBe(true);
	});

	it('accepte chaîne vide', () => {
		expect(isValidAmount('')).toBe(true);
	});

	it('rejette texte arbitraire', () => {
		expect(isValidAmount('abc')).toBe(false);
		expect(isValidAmount('10.5.0')).toBe(false);
	});

	it('P8 : rejette séparateur sans chiffre après', () => {
		expect(isValidAmount('100,')).toBe(false);
		expect(isValidAmount('100.')).toBe(false);
	});
});

describe('formatSwissAmount (P9)', () => {
	// Story 33-3b (AC20) : `toFixed(0)` n'a pas de point ; rendait `1’000.undefined`.
	it('sans décimales : ni point, ni « undefined »', () => {
		expect(formatSwissAmount(new Big('1000'), 0)).toBe('1’000');
		expect(formatSwissAmount(new Big('-1234567'), 0)).toBe('-1’234’567');
		expect(formatSwissAmount(new Big('0'), 0)).toBe('0');
	});

	it('formate un petit montant avec 2 décimales', () => {
		expect(formatSwissAmount(new Big('1234.5'))).toBe("1\u2019234.50");
	});

	it('ajoute les apostrophes suisses par groupes de 3', () => {
		expect(formatSwissAmount(new Big('1234567.89'))).toBe("1\u2019234\u2019567.89");
	});

	it('zéro formaté correctement', () => {
		expect(formatSwissAmount(new Big('0'))).toBe('0.00');
	});

	it('montants négatifs', () => {
		expect(formatSwissAmount(new Big('-1234.56'))).toBe("-1\u2019234.56");
	});

	it('P9 : montants très grands sans perte de précision', () => {
		// Au-delà de Number.MAX_SAFE_INTEGER (~9×10^15) la conversion
		// en f64 perdrait de la précision — formatSwissAmount reste exact.
		const huge = new Big('99999999999999.99');
		const formatted = formatSwissAmount(huge);
		expect(formatted).toBe("99\u2019999\u2019999\u2019999\u2019999.99");
	});

	it('arrondit à 2 décimales', () => {
		expect(formatSwissAmount(new Big('100.12345'))).toBe('100.12');
	});
});

describe('parseAmount', () => {
	it('convertit virgule en point', () => {
		expect(parseAmount('10,50').eq(new Big('10.50'))).toBe(true);
	});

	it('retourne 0 pour chaîne vide', () => {
		expect(parseAmount('').eq(new Big(0))).toBe(true);
	});
});

describe('computeBalance', () => {
	it('équilibre nominal 2 lignes', () => {
		const lines = [
			{ debit: '100.00', credit: '' },
			{ debit: '', credit: '100.00' }
		];
		const r = computeBalance(lines, journalAmountReader);
		expect(r.isBalanced).toBe(true);
		expect(r.diff.eq(0)).toBe(true);
	});

	it('équilibre décimal exact (19.95 + 0.05 = 20.00)', () => {
		const lines = [
			{ debit: '19.95', credit: '' },
			{ debit: '0.05', credit: '' },
			{ debit: '', credit: '20.00' }
		];
		const r = computeBalance(lines, journalAmountReader);
		expect(r.isBalanced).toBe(true);
		expect(r.totalDebit.eq(new Big('20'))).toBe(true);
	});

	it('déséquilibre', () => {
		const lines = [
			{ debit: '100', credit: '' },
			{ debit: '', credit: '80' }
		];
		const r = computeBalance(lines, journalAmountReader);
		expect(r.isBalanced).toBe(false);
		expect(r.diff.eq(new Big(20))).toBe(true);
	});

	it('champs vides uniquement → non équilibré (total 0)', () => {
		const r = computeBalance([
			{ debit: '', credit: '' },
			{ debit: '', credit: '' }
		], journalAmountReader);
		expect(r.isBalanced).toBe(false);
	});

	it('hasInvalidAmount true si plus de 4 décimales', () => {
		const r = computeBalance([
			{ debit: '10.99999', credit: '' },
			{ debit: '', credit: '10.99999' }
		], journalAmountReader);
		expect(r.hasInvalidAmount).toBe(true);
		expect(r.isBalanced).toBe(false);
	});

	it('virgule acceptée', () => {
		const r = computeBalance([
			{ debit: '10,50', credit: '' },
			{ debit: '', credit: '10,50' }
		], journalAmountReader);
		expect(r.isBalanced).toBe(true);
	});
});

describe('classifyLine', () => {
	// Story 36-18a (D5) : le lecteur est obligatoire ; les attentes sont celles d'avant
	// (aucun de ces montants n'est ambigu).
	const classify = (line: { accountId: number | null; debit: string; credit: string }) =>
		classifyLine(line, journalAmountReader);

	it('vide', () => {
		expect(classify({ accountId: null, debit: '', credit: '' })).toBe('empty');
	});

	it('valide avec débit seul', () => {
		expect(classify({ accountId: 1, debit: '100', credit: '' })).toBe('valid');
	});

	it('valide avec crédit seul', () => {
		expect(classify({ accountId: 1, debit: '', credit: '50' })).toBe('valid');
	});

	it('partial : compte sans montant', () => {
		expect(classify({ accountId: 1, debit: '', credit: '' })).toBe('partial');
	});

	it('partial : montant sans compte', () => {
		expect(classify({ accountId: null, debit: '100', credit: '' })).toBe('partial');
	});

	it('partial : débit ET crédit > 0', () => {
		expect(classify({ accountId: 1, debit: '50', credit: '50' })).toBe('partial');
	});

	it('partial : montant invalide', () => {
		expect(classify({ accountId: 1, debit: '10.99999', credit: '' })).toBe('partial');
	});

	it('partial : montant = 0', () => {
		expect(classify({ accountId: 1, debit: '0', credit: '' })).toBe('partial');
	});
});

// Story 36-3 (#1051, AC3) — la lecture d'un montant du journal : l'apostrophe des
// milliers admise, l'ambiguïté « 1.234 » refusée.
describe('readJournalAmount (Story 36-3, AC3)', () => {
	// Revue P1 (A1, B1) : « 0001.234 » — les zéros de tête ne comptent pas ; « 1.000 » aussi.
	it.each(['1.234', '1,234', '12.500', '001.234', '0001.234', '123.456', '1.250', '1.000'])(
		'%s → ambiguous',
		(raw) => {
			expect(readJournalAmount(raw).kind).toBe('ambiguous');
		}
	);

	it.each([
		["1'234", '1234'],
		["1'234,50", '1234.50'],
		['1’234.567', '1234.567'],
		['1234.567', '1234.567'],
		['0.500', '0.500'],
		['1.2340', '1.2340'],
		['1.23', '1.23'],
		['12,5', '12.5'],
		["1'234'567.89", '1234567.89'],
		["123'456'789'012'345", '123456789012345'],
		["12'345'678'901'234", '12345678901234'],
		['1000.000', '1000.000'],
		['100', '100']
	])('%s → clear, charge %s', (raw, payload) => {
		const r = readJournalAmount(raw);
		expect(r.kind).toBe('clear');
		if (r.kind !== 'clear') return;
		expect(r.payload).toBe(payload);
		expect(r.value.eq(new Big(payload))).toBe(true);
	});

	it.each([
		"12'34",
		"1''234",
		"'1234",
		"1'234'",
		'1 234',
		'1.23456',
		'1.234,5',
		'abc',
		'100,',
		"1'234'567'890'123'456", // seize chiffres entiers (V1-1)
		'1234567890123456',
		"0'123.456", // groupe de tête à zéro (V1-2, C-36-3-7)
		"01'234",
		"1234'567",
		'-5',
		'1e3',
		// Revue P1 (E1) — séparateur sans chiffre d'un côté, cinq décimales même nulles.
		'.5',
		'5.',
		'1.23450'
	])('%j → unreadable', (raw) => {
		expect(readJournalAmount(raw).kind).toBe('unreadable');
	});

	// Revue P1 (E1), titres distincts depuis la passe P2 (P2-2) — les caractères voisins de ceux
	// que la grammaire admet, construits par code point (source lisible, rapport sans ambiguïté) :
	// blancs insécables entre les chiffres, apostrophes voisines (seules U+0027 et U+2019 groupent),
	// chiffres non ASCII.
	const cp = (...codes: number[]) => String.fromCodePoint(...codes);
	it.each([
		['blanc insécable U+00A0', `1${cp(0xa0)}234`],
		['blanc insécable fin U+202F', `1${cp(0x202f)}234`],
		['apostrophe ouvrante U+2018', `1${cp(0x2018)}234`],
		['accent aigu U+00B4', `1${cp(0xb4)}234`],
		['lettre apostrophe U+02BC', `1${cp(0x2bc)}234`],
		['chiffres arabo-indiens', cp(0x661, 0x662, 0x663)],
		['chiffres pleine chasse', cp(0xff11, 0xff12, 0xff13)]
	])('%s → unreadable', (_nom, raw) => {
		expect(readJournalAmount(raw).kind).toBe('unreadable');
	});

	it('vide → empty', () => {
		expect(readJournalAmount('').kind).toBe('empty');
	});

	// #1213 — les blancs avant et après sont ignorés, ceux que porte un collage compris ; entre les
	// chiffres, ils restent refusés (cas ci-dessus). Mutations : retirer `trim()` ; `replace(/\s/g, '')`.
	const BLANCS: [string, string][] = [
		['espace', ' '],
		['espace insécable U+00A0', cp(0xa0)],
		['espace fine insécable U+202F', cp(0x202f)],
		['tabulation', cp(0x09)],
		['retour à la ligne', cp(0x0a)]
	];
	it.each(BLANCS)('%s avant, après ou des deux côtés de « 1250 » → 1250', (_nom, b) => {
		for (const raw of [`${b}1250`, `1250${b}`, `${b}1250${b}`]) {
			const r = readJournalAmount(raw);
			expect(r.kind).toBe('clear');
			if (r.kind === 'clear') expect(r.payload).toBe('1250');
		}
	});
	it.each(BLANCS)('%s entre les chiffres, bords compris → unreadable', (_nom, b) => {
		expect(readJournalAmount(`1${b}234`).kind).toBe('unreadable');
		expect(readJournalAmount(` 1${b}234 `).kind).toBe('unreadable');
	});
	it.each(BLANCS)('%s seule → empty', (_nom, b) => {
		expect(readJournalAmount(b).kind).toBe('empty');
		expect(readJournalAmount(b + b).kind).toBe('empty');
	});
	it('une saisie ambiguë le reste, bordée d’espaces', () => {
		expect(readJournalAmount(' 1.234 ').kind).toBe('ambiguous');
	});
});

describe('lecteurs de computeBalance et classifyLine (Story 36-3, AC3)', () => {
	const ambigu = [
		{ debit: '1.234', credit: '' },
		{ debit: '', credit: '1.234' }
	];

	// Story 36-18a (D5, V2-5) : le lecteur par défaut est retiré ; reste la non-régression
	// d'`isValidAmount`, que gardent les quantités et le relevé manuel.
	it('non-régression : isValidAmount ne change pas', () => {
		expect(isValidAmount('1.234')).toBe(true);
		expect(isValidAmount("1'234")).toBe(false);
	});

	it('avec journalAmountReader, « 1.234 » rend l’écriture invalide', () => {
		const r = computeBalance(ambigu, journalAmountReader);
		expect(r.hasInvalidAmount).toBe(true);
		expect(r.isBalanced).toBe(false);
	});

	it('avec journalAmountReader, « 1’234,50 » des deux côtés est équilibré à 1234.50', () => {
		const r = computeBalance(
			[
				{ debit: "1'234,50", credit: '' },
				{ debit: '', credit: '1’234.50' }
			],
			journalAmountReader
		);
		expect(r.hasInvalidAmount).toBe(false);
		expect(r.isBalanced).toBe(true);
		expect(r.totalDebit.eq(new Big('1234.50'))).toBe(true);
	});

	it('classifyLine avec journalAmountReader', () => {
		expect(classifyLine({ accountId: 1, debit: '1.234', credit: '' }, journalAmountReader)).toBe(
			'partial'
		);
		expect(
			classifyLine({ accountId: 1, debit: "1'234,50", credit: '' }, journalAmountReader)
		).toBe('valid');
	});

	// #1213 — un champ fait seulement d'espaces est vide pour la ligne comme pour la lecture.
	it('classifyLine : un champ d’espaces compte pour vide', () => {
		expect(classifyLine({ accountId: null, debit: ' ', credit: '  ' }, journalAmountReader)).toBe('empty');
		expect(classifyLine({ accountId: 1, debit: ' 1250 ', credit: ' ' }, journalAmountReader)).toBe('valid');
		expect(classifyLine({ accountId: 1, debit: ' ', credit: ' ' }, journalAmountReader)).toBe('partial');
	});
});

describe('lineAmountProblem (Story 36-3, D4)', () => {
	it('ambigu prioritaire sur illisible', () => {
		expect(lineAmountProblem('1.234', "12'34")).toBe('ambiguous');
		expect(lineAmountProblem("12'34", '1,234')).toBe('ambiguous');
	});
	it('illisible', () => {
		expect(lineAmountProblem("12'34", '')).toBe('unreadable');
		expect(lineAmountProblem('', '10.99999')).toBe('unreadable');
	});
	it('aucun problème', () => {
		expect(lineAmountProblem("1'234,50", '')).toBeNull();
		expect(lineAmountProblem('', '')).toBeNull();
		expect(lineAmountProblem('1.2340', '')).toBeNull();
	});
});

// Story 36-18a (#1050, #1159, #1172, #1174 ; D1, AC1) — les aides communes aux écrans qui
// écrivent un montant. Mutation M1 : `amountEntryPayload` rend `payload` pour `ambiguous`.
describe('amountEntryPayload et amountEntryProblem (Story 36-18a, D1)', () => {
	const clairs: [string, string][] = [
		["1'250", '1250'],
		// #1213 : les espaces du bord sont ignorées.
		[' 1250', '1250'],
		['1’250.50', '1250.50'],
		['1,25', '1.25'],
		['1250', '1250'],
		['0.500', '0.500'],
		['1234.567', '1234.567'],
		['1.2340', '1.2340']
	];
	it.each(clairs)('« %s » → charge %s, sans problème', (raw, payload) => {
		expect(amountEntryPayload(raw)).toBe(payload);
		expect(amountEntryProblem(raw)).toBeNull();
	});

	it.each(['1.250', '12,500', '001.250'])('« %s » est ambigu : aucune charge', (raw) => {
		expect(amountEntryPayload(raw)).toBeNull();
		expect(amountEntryProblem(raw)).toBe('ambiguous');
	});

	it.each(["12'50", '-5', '1e3', '.5', '5.', '10.01000'])(
		'« %s » est illisible : aucune charge',
		(raw) => {
			expect(amountEntryPayload(raw)).toBeNull();
			expect(amountEntryProblem(raw)).toBe('unreadable');
		}
	);

	it('le vide : aucune charge, aucun message (un prix effacé ne part pas à zéro)', () => {
		expect(amountEntryPayload('')).toBeNull();
		expect(amountEntryProblem('')).toBeNull();
	});
});
