/**
 * Story 82-3c (AC-3, AC-4, AC-6, AC-9) — les fonctions pures de l'écran du recodage :
 * état d'une écriture, code effectif d'une ligne, découpage en lots, corps de l'application,
 * tables closes des motifs, des raisons et des remèdes, note d'aperçu.
 */
import { describe, it, expect } from 'vitest';
import {
	avertissementApercu,
	causeDeRefus,
	codeEffectif,
	compteurDeSelection,
	corpsApplication,
	decouperEnLots,
	etatEcriture,
	lignesAPropager,
	motifRefus,
	phraseDeGel,
	raisonDEcriture,
	raisonSansProposition,
	remedeGel,
	VAT_RECODING_REASON_LABELS,
	VAT_RECODING_REFUSAL_LABELS,
	VAT_RECODING_REMEDY_LABELS,
	type Choix,
} from './vat-recoding';
import type { EcritureJugee, EcritureRecodage, LigneRecodage } from './vat-recoding.types';
import type { GestureVerdict } from '$lib/features/journal-entries/journal-entries.types';

const PERMIS: GestureVerdict = { verdict: 'allowed', cause: null };

function jugee(over: Partial<EcritureJugee> = {}): EcritureJugee {
	return {
		entryId: 1,
		version: 1,
		vatAttributes: PERMIS,
		fxRevaluation: false,
		check: { warnings: [] },
		reversesEntryId: null,
		reversedByEntryId: null,
		...over,
	};
}

function ligne(lineId: number, over: Partial<LigneRecodage> = {}): LigneRecodage {
	return {
		lineId,
		lineOrder: lineId,
		accountId: 10,
		accountNumber: '4000',
		debit: '100.00',
		credit: '0.00',
		candidate: true,
		proposal: { vatCodeId: 7, source: 'account', group: 1 },
		...over,
	};
}

function ecriture(entryId: number, lignes: LigneRecodage[], over: Partial<EcritureRecodage> = {}): EcritureRecodage {
	return {
		...jugee({ entryId }),
		entryNumber: entryId + 100,
		entryDate: '2024-03-04',
		journal: 'Achats',
		description: `Écriture ${entryId}`,
		reversesEntryNumber: null,
		reversedByEntryNumber: null,
		lines: lignes,
		...over,
	};
}

const choix = (paires: [number, number | null][]): Choix => new Map(paires);

const VERROU: GestureVerdict = {
	verdict: 'needsAcknowledgement',
	cause: { code: 'PERIOD_LOCKED', label: '2024-06-30', details: { through: '2024-06-30' } },
};
const CLOS: GestureVerdict = {
	verdict: 'refused',
	cause: { code: 'FISCAL_YEAR_CLOSED', label: '2023', details: { fiscalYearName: '2023' } },
};
const REFUS_A_BLANC = { refusal: { code: 'VAT_SALE_CODE_ON_EXPENSE_DEBIT', line: 1, group: 1 } } as const;

describe('codeEffectif — trois états du choix (C-82-3c-16)', () => {
	it('aucun choix : la proposition ; sans proposition : null', () => {
		expect(codeEffectif(ligne(1))).toBe(7);
		expect(codeEffectif(ligne(1), choix([]))).toBe(7);
		expect(codeEffectif(ligne(1, { proposal: { vatCodeId: null, reason: 'NO_DEFAULT' } }))).toBeNull();
	});
	it('« Aucune » choisie : null, la proposition n’est plus lue', () => {
		expect(codeEffectif(ligne(1), choix([[1, null]]))).toBeNull();
	});
	it('un code choisi : ce code', () => {
		expect(codeEffectif(ligne(1), choix([[1, 9]]))).toBe(9);
	});
});

describe('etatEcriture — précédence et rôle (AC-3)', () => {
	it('permis : sélectionnable pour les deux rôles', () => {
		for (const role of ['Admin', 'Comptable'] as const) {
			expect(etatEcriture(jugee(), role)).toEqual({ etat: 'allowed', selectionnable: true, accuse: false });
		}
	});
	it('période verrouillée : Admin sélectionnable avec accusé ; Comptable non', () => {
		expect(etatEcriture(jugee({ vatAttributes: VERROU }), 'Admin')).toEqual({
			etat: 'needsAcknowledgement',
			selectionnable: true,
			accuse: true,
		});
		expect(etatEcriture(jugee({ vatAttributes: VERROU }), 'Comptable')).toEqual({
			etat: 'needsAcknowledgement',
			selectionnable: false,
			accuse: true,
		});
	});
	it('gel refusé : jamais sélectionnable', () => {
		for (const role of ['Admin', 'Comptable'] as const) {
			expect(etatEcriture(jugee({ vatAttributes: CLOS }), role).etat).toBe('refused');
			expect(etatEcriture(jugee({ vatAttributes: CLOS }), role).selectionnable).toBe(false);
		}
	});
	it('réévaluation > refus > refus à blanc > accusé', () => {
		expect(etatEcriture(jugee({ fxRevaluation: true, vatAttributes: VERROU, check: REFUS_A_BLANC }), 'Admin').etat).toBe(
			'refused',
		);
		expect(etatEcriture(jugee({ vatAttributes: CLOS, check: REFUS_A_BLANC }), 'Admin').etat).toBe('refused');
		expect(etatEcriture(jugee({ vatAttributes: VERROU, check: REFUS_A_BLANC }), 'Admin').etat).toBe('checkRefused');
	});
	it('refus à blanc sans choix : jamais libéré', () => {
		const e = { ...jugee({ check: REFUS_A_BLANC }), lines: [ligne(1)] };
		expect(etatEcriture(e, 'Admin')).toEqual({ etat: 'checkRefused', selectionnable: false, accuse: false });
	});
	it('refus à blanc : libéré par un code changé et par « Aucune » sur une ligne proposée', () => {
		const e = { ...jugee({ check: REFUS_A_BLANC }), lines: [ligne(1), ligne(2)] };
		expect(etatEcriture(e, 'Admin', choix([[1, 9]])).selectionnable).toBe(true);
		expect(etatEcriture(e, 'Admin', choix([[2, null]])).selectionnable).toBe(true);
	});
	it('refus à blanc : non libéré par un choix égal à la proposition ni par « Aucune » sans proposition', () => {
		const sansProp = ligne(2, { proposal: { vatCodeId: null, reason: 'NO_DEFAULT' } });
		const e = { ...jugee({ check: REFUS_A_BLANC }), lines: [ligne(1), sansProp] };
		expect(etatEcriture(e, 'Admin', choix([[1, 7]])).selectionnable).toBe(false);
		expect(etatEcriture(e, 'Admin', choix([[2, null]])).selectionnable).toBe(false);
	});
	it('refus à blanc libéré sur une période verrouillée : Comptable toujours exclu, Admin avec accusé', () => {
		const e = { ...jugee({ check: REFUS_A_BLANC, vatAttributes: VERROU }), lines: [ligne(1)] };
		expect(etatEcriture(e, 'Comptable', choix([[1, 9]])).selectionnable).toBe(false);
		expect(etatEcriture(e, 'Admin', choix([[1, 9]]))).toEqual({ etat: 'checkRefused', selectionnable: true, accuse: true });
	});
});

describe('decouperEnLots — générique sur l’élément (AC-1 bis, AC-4)', () => {
	type Paire = { id: string; n: number; avec?: string };
	const opts = (o: { maxElements?: number; maxLignes?: number } = {}) => ({
		cle: (p: Paire) => p.id,
		nbLignes: (p: Paire) => p.n,
		partenaire: (p: Paire) => p.avec ?? null,
		...o,
	});
	it('élément d’essai autre qu’une écriture : bornes d’éléments et de lignes', () => {
		const els: Paire[] = Array.from({ length: 5 }, (_, i) => ({ id: `p${i}`, n: 3 }));
		expect(decouperEnLots(els, opts({ maxElements: 2 })).map((l) => l.map((p) => p.id))).toEqual([
			['p0', 'p1'],
			['p2', 'p3'],
			['p4'],
		]);
		expect(decouperEnLots(els, opts({ maxLignes: 7 })).map((l) => l.length)).toEqual([2, 2, 1]);
	});
	it('une paire reste ensemble, l’une derrière l’autre, même si la seconde vient plus loin', () => {
		const els: Paire[] = [
			{ id: 'a', n: 1, avec: 'd' },
			{ id: 'b', n: 1 },
			{ id: 'c', n: 1 },
			{ id: 'd', n: 1, avec: 'a' },
		];
		expect(decouperEnLots(els, opts({ maxElements: 2 })).map((l) => l.map((p) => p.id))).toEqual([
			['a', 'd'],
			['b', 'c'],
		]);
	});
	it('une paire qui ne tient plus dans le lot courant ouvre le suivant', () => {
		const els: Paire[] = [
			{ id: 'x', n: 1 },
			{ id: 'a', n: 1, avec: 'b' },
			{ id: 'b', n: 1, avec: 'a' },
		];
		expect(decouperEnLots(els, opts({ maxElements: 2 })).map((l) => l.map((p) => p.id))).toEqual([['x'], ['a', 'b']]);
	});
	it('défauts : 200 éléments et 1000 lignes', () => {
		const els: Paire[] = Array.from({ length: 401 }, (_, i) => ({ id: `e${i}`, n: 1 }));
		expect(decouperEnLots(els, opts()).map((l) => l.length)).toEqual([200, 200, 1]);
		const lourds: Paire[] = Array.from({ length: 5 }, (_, i) => ({ id: `l${i}`, n: 400 }));
		expect(decouperEnLots(lourds, opts()).map((l) => l.length)).toEqual([2, 2, 1]);
	});
});

describe('corpsApplication (AC-4)', () => {
	const e1 = ecriture(1, [ligne(11), ligne(12), ligne(13, { candidate: false, proposal: undefined })]);
	const e2 = ecriture(2, [ligne(21)]);
	it('lignes cochées seules, code effectif (correction comprise), écriture sans ligne omise', () => {
		const corps = corpsApplication({ coches: new Set([11]), choix: choix([[11, 9], [21, 4]]) }, [e1, e2]);
		expect(corps).toEqual([
			{ entries: [{ entryId: 1, version: 1, lines: [{ lineId: 11, vatCodeId: 9 }] }], acknowledgeClosedPeriods: false },
		]);
	});
	it('une ligne à code effectif null ne part jamais', () => {
		const corps = corpsApplication({ coches: new Set([11, 12]), choix: choix([[12, null]]) }, [e1]);
		expect(corps[0].entries[0].lines).toEqual([{ lineId: 11, vatCodeId: 7 }]);
		expect(corpsApplication({ coches: new Set([12]), choix: choix([[12, null]]) }, [e1])).toEqual([]);
	});
	it('accusé porté par chaque lot', () => {
		const corps = corpsApplication({ coches: new Set([11]), choix: choix([]) }, [e1], true);
		expect(corps[0].acknowledgeClosedPeriods).toBe(true);
	});
	it('découpage 200 / 1000 et paire gardée ensemble', () => {
		const beaucoup = Array.from({ length: 250 }, (_, i) => ecriture(1000 + i, [ligne(5000 + i)]));
		const coches = new Set(beaucoup.map((e) => e.lines[0].lineId));
		const lots = corpsApplication({ coches, choix: choix([]) }, beaucoup);
		expect(lots.map((l) => l.entries.length)).toEqual([200, 50]);

		const lourdes = Array.from({ length: 3 }, (_, i) =>
			ecriture(i + 1, Array.from({ length: 400 }, (_, k) => ligne((i + 1) * 1000 + k))),
		);
		const toutes = new Set(lourdes.flatMap((e) => e.lines.map((l) => l.lineId)));
		expect(corpsApplication({ coches: toutes, choix: choix([]) }, lourdes).map((l) => l.entries.length)).toEqual([2, 1]);

		const avant = Array.from({ length: 199 }, (_, i) => ecriture(10 + i, [ligne(900 + i)]));
		const a = ecriture(500, [ligne(5001)], { reversedByEntryId: 501 });
		const b = ecriture(501, [ligne(5002)], { reversesEntryId: 500 });
		const page = [a, ...avant, b];
		const lots2 = corpsApplication(
			{ coches: new Set(page.map((e) => e.lines[0].lineId)), choix: choix([]) },
			page,
		);
		const ids = lots2.map((l) => l.entries.map((e) => e.entryId));
		expect(ids[0].slice(0, 2)).toEqual([500, 501]);
		expect(ids.flat()).toHaveLength(201);
	});
});

describe('lignesAPropager — paire contre-passée (C-82-3c-10)', () => {
	const a = ecriture(1, [ligne(11)], { reversedByEntryId: 2, reversedByEntryNumber: 102 });
	const b = ecriture(2, [ligne(21), ligne(22, { proposal: { vatCodeId: null, reason: 'NO_DEFAULT' } })], {
		reversesEntryId: 1,
		reversesEntryNumber: 101,
	});
	it('cocher une ligne coche les lignes activables de l’autre', () => {
		expect(lignesAPropager(a, [a, b], 'Admin', choix([]), () => true)).toEqual([21]);
	});
	it('rien si l’autre est hors page ou non sélectionnable', () => {
		expect(lignesAPropager(a, [a], 'Admin', choix([]), () => true)).toEqual([]);
		const bClos = { ...b, vatAttributes: CLOS };
		expect(lignesAPropager(a, [a, bClos], 'Admin', choix([]), () => true)).toEqual([]);
	});
});

describe('compteurDeSelection (AC-4, C-82-3c-11)', () => {
	it('N lignes, M écritures, K écritures à avertissement (note neutre comprise)', () => {
		const avert = {
			warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 1, expected: '8.10', found: '0.00' }],
		};
		const e1 = ecriture(1, [ligne(11), ligne(12)], { check: avert });
		const e2 = ecriture(2, [ligne(21)]);
		expect(compteurDeSelection({ coches: new Set([11, 12, 21]), choix: choix([]) }, [e1, e2])).toEqual({
			lignes: 3,
			ecritures: 2,
			avecAvertissement: 1,
		});
	});
});

describe('raisonDEcriture — raisons d’écriture dites une fois', () => {
	it('lit la raison d’écriture de la première candidate qui la porte', () => {
		const e = ecriture(1, [
			ligne(11, { proposal: { vatCodeId: null, reason: 'ENTRY_PARTLY_CODED' } }),
			ligne(12, { proposal: { vatCodeId: null, reason: 'ENTRY_PARTLY_CODED' } }),
		]);
		expect(raisonDEcriture(e)).toBe('ENTRY_PARTLY_CODED');
		expect(raisonDEcriture(ecriture(2, [ligne(21, { proposal: { vatCodeId: null, reason: 'NO_DEFAULT' } })]))).toBeNull();
	});
});

describe('motifRefus — table close (AC-6)', () => {
	const CODES = [
		'NOT_FOUND',
		'OPTIMISTIC_LOCK_CONFLICT',
		'FISCAL_YEAR_CLOSED',
		'LATER_FISCAL_YEAR_CLOSED',
		'ACCOUNT_FROZEN',
		'ENTRY_IS_FX_REVALUATION',
		'OWNED_BY_VAT_RETURN',
		'LINE_ATTRIBUTES_CLOSED_PERIOD',
		'LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY',
		'LINE_ATTRIBUTES_UNKNOWN_LINE',
		'VAT_CODE_NOT_FOUND',
		'VAT_CODE_INACTIVE',
		'VAT_CODE_NOT_REGISTERED',
		'VAT_CODE_NOT_VALID_FOR_METHOD',
		'VAT_TAX_LINE_NOT_ALLOWED',
		'VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT',
		'VAT_TAX_LINE_JURISDICTION_MISMATCH',
		'VAT_BASE_LINE_ON_VAT_ACCOUNT',
		'VAT_SALE_CODE_ON_EXPENSE_DEBIT',
		'VAT_GROUP_MIXED_CODES',
		'VAT_TAX_LINE_WITHOUT_BASE',
		'VAT_ROLE_DEFERRED_NOT_SUPPORTED',
		'VAT_RECODING_BEFORE_FIRST_YEAR',
		'VAT_RECODING_LINE_ALREADY_CODED',
		'VAT_RECODING_RECEIVED_MODE',
		'VAT_RECODING_NET_RATE_VAT_LINE',
	];
	it('chaque code de l’ensemble clos a sa ligne : jamais le code brut, jamais vide, aucun trou', () => {
		for (const code of CODES) {
			expect(VAT_RECODING_REFUSAL_LABELS[code], code).toBeDefined();
			const t = motifRefus(code, { line: 2, group: 1, firstAssessedYear: 2024 });
			expect(t, code).not.toBe(code);
			expect(t.trim(), code).not.toBe('');
			expect(t, code).not.toMatch(/\{|\}|\s\s/);
		}
	});
	it('un motif de TVA porte le rang de la ligne', () => {
		expect(motifRefus('VAT_CODE_INACTIVE', { line: 3 })).toContain('Ligne 3');
		expect(motifRefus('VAT_GROUP_MIXED_CODES', { line: 2, group: 4 })).toContain('Groupe 4');
	});
	it('VAT_CODE_NOT_REGISTERED : deux phrases selon reason', () => {
		expect(motifRefus('VAT_CODE_NOT_REGISTERED', { line: 1, reason: 'not_registered' })).toContain(
			'n’est pas inscrite à la TVA à cette date',
		);
		expect(motifRefus('VAT_CODE_NOT_REGISTERED', { line: 1, reason: 'year_not_set' })).toContain(
			'aucune année de TVA n’est réglée pour cette date',
		);
	});
	it('check.refusal adapté (line, group, reason)', () => {
		const r = { code: 'VAT_CODE_NOT_REGISTERED', line: 2, group: 1, reason: 'year_not_set' };
		expect(motifRefus(r.code, { line: r.line, group: r.group, reason: r.reason })).toContain('Ligne 2');
	});
	it('VAT_RECODING_BEFORE_FIRST_YEAR : année entière, puis null', () => {
		expect(motifRefus('VAT_RECODING_BEFORE_FIRST_YEAR', { firstAssessedYear: 2024 })).toContain('2024');
		expect(motifRefus('VAT_RECODING_BEFORE_FIRST_YEAR', { firstAssessedYear: null })).toContain(
			'Aucune année de TVA réglée n’est couverte par une inscription',
		);
	});
	it('FISCAL_YEAR_CLOSED à details nul : sa ligne de table, sans trou', () => {
		expect(motifRefus('FISCAL_YEAR_CLOSED', null)).toBe('L’exercice de cette écriture est clôturé.');
	});
	it('LATER_FISCAL_YEAR_CLOSED et ACCOUNT_FROZEN : délèguent à la phrase des gels quand les détails sont là', () => {
		expect(motifRefus('LATER_FISCAL_YEAR_CLOSED', { fiscalYearId: 3, fiscalYearName: 'Exercice 2025' })).toContain(
			'Exercice 2025',
		);
		expect(
			motifRefus('ACCOUNT_FROZEN', {
				accountId: 4,
				accountNumber: '1020',
				level: 'full',
				frozenThrough: '2024-12-31',
				attempted: '2024-05-01',
			}),
		).toBe('Le compte 1020 est gelé complètement jusqu’au 31.12.2024.');
	});
	it('détails incomplets : la ligne de table, sans trou', () => {
		expect(motifRefus('LATER_FISCAL_YEAR_CLOSED', {})).toBe('Un exercice postérieur clôturé reprend cette écriture.');
		expect(motifRefus('ACCOUNT_FROZEN', { accountNumber: '1020', level: 'full' })).toBe('Un compte de l’écriture est gelé.');
	});
	it('code inconnu : son code', () => {
		expect(motifRefus('CODE_NEUF', null)).toBe('CODE_NEUF');
	});
});

describe('causeDeRefus — adaptateur vers FreezeCause', () => {
	it('LATER_FISCAL_YEAR_CLOSED', () => {
		expect(causeDeRefus('LATER_FISCAL_YEAR_CLOSED', { fiscalYearId: 1, fiscalYearName: 'E25' })).toEqual({
			code: 'LATER_FISCAL_YEAR_CLOSED',
			label: null,
			details: { fiscalYearName: 'E25' },
		});
	});
	it('ACCOUNT_FROZEN plein et des montants', () => {
		const d = { accountId: 1, accountNumber: '1020', frozenThrough: '2024-12-31', attempted: 'x' };
		expect(causeDeRefus('ACCOUNT_FROZEN', { ...d, level: 'full' })).toEqual({
			code: 'ACCOUNT_FROZEN_FULL',
			label: null,
			details: { accountNumber: '1020', through: '2024-12-31' },
		});
		expect(causeDeRefus('ACCOUNT_FROZEN', { ...d, level: 'amounts' })?.code).toBe('ACCOUNT_FROZEN_AMOUNTS');
	});
	it('null : détails absents ou incomplets, niveau inconnu, autre code', () => {
		expect(causeDeRefus('LATER_FISCAL_YEAR_CLOSED', null)).toBeNull();
		expect(causeDeRefus('LATER_FISCAL_YEAR_CLOSED', { fiscalYearName: '' })).toBeNull();
		expect(causeDeRefus('ACCOUNT_FROZEN', { accountNumber: '1020', frozenThrough: '2024-12-31', level: 'x' })).toBeNull();
		expect(causeDeRefus('ACCOUNT_FROZEN', { level: 'full', frozenThrough: '2024-12-31' })).toBeNull();
		expect(causeDeRefus('FISCAL_YEAR_CLOSED', { fiscalYearName: 'E' })).toBeNull();
	});
});

describe('raisonSansProposition — les sept raisons (AC-3)', () => {
	it('chacune a sa phrase ; une raison inconnue s’affiche par son code', () => {
		for (const r of [
			'NO_DEFAULT',
			'NOT_ASSESSED',
			'DEFAULT_NOT_VALID',
			'RECEIVED_MODE',
			'NET_RATE_VAT_LINE',
			'VAT_LINE_TO_PAIR',
			'ENTRY_PARTLY_CODED',
		]) {
			expect(VAT_RECODING_REASON_LABELS[r], r).toBeDefined();
			expect(raisonSansProposition(r)).not.toBe(r);
		}
		expect(Object.keys(VAT_RECODING_REASON_LABELS)).toHaveLength(7);
		expect(raisonSansProposition('NEUVE')).toBe('NEUVE');
	});
});

describe('remedeGel et phraseDeGel (AC-3)', () => {
	it('un remède par cause qui en a un, décompte déposé compris (84-4b AC-15) ; aucun pour une cause inconnue', () => {
		expect(remedeGel('FISCAL_YEAR_CLOSED')).toBe(
			'Pour recoder cette écriture, un administrateur doit rouvrir les exercices clôturés jusqu’à celui-ci, en commençant par le plus récent.',
		);
		expect(remedeGel('LATER_FISCAL_YEAR_CLOSED')).toBe(
			'Pour recoder cette écriture, un administrateur doit rouvrir les exercices postérieurs clôturés, en commençant par le plus récent.',
		);
		expect(remedeGel('ACCOUNT_FROZEN_FULL')).toBe('Levez le gel du compte pour la recoder.');
		// Story 84-4b (AC-15) — le remède du décompte déposé : le rouvrir.
		const rouvrir = 'Pour recoder cette écriture, un administrateur doit rouvrir le décompte de TVA de sa période, et lever le verrou de période s’il la couvre aussi.';
		expect(remedeGel('VAT_RETURN_FROZEN')).toBe(rouvrir);
		expect(remedeGel('VAT_PERIOD_FILED')).toBe(rouvrir);
		// Epic 84 (décision du mainteneur) — le verrou de période fige le code TVA : le lever.
		expect(remedeGel('PERIOD_LOCKED')).toBe(
			'Pour recoder cette écriture, un administrateur doit d’abord lever le verrou de période ou le reculer avant sa date.',
		);
		expect(remedeGel('INCONNU')).toBeNull();
		expect(Object.keys(VAT_RECODING_REMEDY_LABELS)).toHaveLength(6);
	});
	it('Epic 84 — causeDeRefus et motifRefus disent le verrou de période d’un élément refusé (code TVA figé)', () => {
		const details = { lockedThrough: '2024-01-31', attempted: '2024-01-10' };
		expect(causeDeRefus('PERIOD_LOCKED', details)).toEqual({
			code: 'PERIOD_LOCKED',
			label: '2024-01-31',
			details: { through: '2024-01-31' },
		});
		expect(motifRefus('PERIOD_LOCKED', details)).toContain('La période est verrouillée jusqu’au 31.01.2024');
		expect(causeDeRefus('PERIOD_LOCKED', {})).toBeNull();
	});
	it('Story 84-2 — causeDeRefus reconnaît les deux gels de TVA quand `details` porte la période', () => {
		const details = { vatReturnId: 5, periodStart: '2026-01-01', periodEnd: '2026-03-31', attempted: '2026-02-15' };
		expect(causeDeRefus('VAT_PERIOD_FILED', details)).toEqual({
			code: 'VAT_PERIOD_FILED',
			label: null,
			details: { periodStart: '2026-01-01', periodEnd: '2026-03-31', vatReturnId: 5 },
		});
		expect(causeDeRefus('VAT_RETURN_FROZEN', details)?.code).toBe('VAT_RETURN_FROZEN');
		expect(causeDeRefus('VAT_PERIOD_FILED', { periodStart: '2026-01-01' })).toBeNull();
		expect(motifRefus('VAT_PERIOD_FILED', details)).toContain('01.01.2026 au 31.03.2026');
		expect(phraseDeGel({ code: 'VAT_RETURN_FROZEN', label: null, details: null })).toBe('VAT_RETURN_FROZEN');
	});
	it('la phrase de la cause par freezeCauseLabel, sans trou quand le nom manque', () => {
		expect(phraseDeGel(CLOS.cause)).toBe('« 2023 » est clôturé.');
		expect(phraseDeGel({ code: 'FISCAL_YEAR_CLOSED', label: null, details: null })).toBe(
			'L’exercice de cette écriture est clôturé.',
		);
		expect(phraseDeGel({ code: 'ACCOUNT_FROZEN_FULL', label: null, details: { accountNumber: '1020' } })).toBe(
			'Un compte de l’écriture est gelé.',
		);
		expect(phraseDeGel({ code: 'NEUF' as never, label: null, details: null })).toBe('NEUF');
	});
});

describe('avertissementApercu (AC-3)', () => {
	it('found nul : note neutre, propre à l’écran', () => {
		const a = avertissementApercu({ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '0.00' });
		expect(a.note).toBe(true);
		expect(a.texte).toBe(
			'Ligne 2 : l’écriture ne porte pas de ligne de TVA (attendue : 8.10). Le code ne la crée pas : passez-la si elle est due.',
		);
	});
	it('autre écart : la phrase de 81-5a, rang serveur', () => {
		const a = avertissementApercu({ code: 'VAT_AMOUNT_DEVIATION', line: 3, group: 1, expected: '8.10', found: '7.00' });
		expect(a.note).toBe(false);
		expect(a.texte).toBe('Ligne 3 : TVA attendue 8.10, saisie 7.00');
	});
});
