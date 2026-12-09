// Story 55-1a (D1, D5, AC-5, AC-6, AC-15, R-9) — lecture et écriture de l'URL des Rapports.

import { describe, expect, it } from 'vitest';
import {
	buildReportSearch,
	parseReportUrl,
	reportHref,
	reportPart,
	resolveClassicPeriod,
	REPORT_TABS,
} from './reports-url';
import { ledgerHref } from './reports.api';

const FYS = [
	{ id: 1, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31' },
	{ id: 2, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31' },
];
const IDS = FYS.map((f) => f.id);
const lire = (s: string) => parseReportUrl(new URLSearchParams(s), IDS);

describe('reports-url — lecture (D5)', () => {
	it('chaque paramètre valide est lu', () => {
		expect(lire('tab=balance-sheet&fy=2&from=2026-01-01&to=2026-03-31')).toEqual({
			tab: 'balance-sheet',
			fy: 2,
			from: '2026-01-01',
			to: '2026-03-31',
			accountId: null,
			includeZero: false,
			presentation: null,
			entryId: null,
		});
		expect(lire('tab=general-ledger&accountId=17&from=2026-01-01&to=2026-12-31&includeZero=1')).toEqual({
			tab: 'general-ledger',
			fy: null,
			from: '2026-01-01',
			to: '2026-12-31',
			accountId: 17,
			includeZero: true,
			presentation: null,
			entryId: null,
		});
	});

	it.each([
		['tab=xyz', 'tab', null],
		['tab=balance-sheet&fy=999999', 'fy', null],
		['tab=balance-sheet&fy=abc', 'fy', null],
		['tab=balance-sheet&fy=0', 'fy', null],
		['tab=balance-sheet&from=2026-02-30', 'from', null],
		['tab=balance-sheet&to=0202-01-01', 'to', null],
		['tab=general-ledger&accountId=-3', 'accountId', null],
		['tab=general-ledger&accountId=9007199254740993', 'accountId', null],
		['tab=general-ledger&includeZero=true', 'includeZero', false],
	] as const)('%s → %s ignoré', (s, champ, attendu) => {
		expect(lire(s)[champ]).toBe(attendu);
	});

	it('un paramètre étranger à l’onglet est ignoré', () => {
		const p = lire('tab=balance-sheet&accountId=5&includeZero=1');
		expect(p.accountId).toBeNull();
		expect(p.includeZero).toBe(false);
		expect(lire('tab=general-ledger&fy=2').fy).toBeNull();
		expect(lire('tab=aged-receivables&from=2026-01-01').from).toBeNull();
	});

	it('mutation tuée : la validation de fy (un exercice inconnu est invalide)', () => {
		expect(lire('tab=journals&fy=3').fy).toBeNull();
		expect(lire('tab=journals&fy=1').fy).toBe(1);
	});
});

describe('reports-url — écriture canonique', () => {
	it('ordre canonique et paramètres de l’onglet seulement', () => {
		expect(
			buildReportSearch({ tab: 'general-ledger', includeZero: true, to: '2026-12-31', from: '2026-01-01', accountId: 4, fy: 2 }),
		).toBe('tab=general-ledger&accountId=4&from=2026-01-01&to=2026-12-31&includeZero=1');
		expect(buildReportSearch({ tab: 'balance-sheet', to: '2026-12-31', from: '2026-01-01', fy: 2, accountId: 4 })).toBe(
			'tab=balance-sheet&fy=2&from=2026-01-01&to=2026-12-31',
		);
		expect(buildReportSearch({ tab: 'aged-receivables', from: '2026-01-01' })).toBe('tab=aged-receivables');
		expect(buildReportSearch({ tab: 'general-ledger', includeZero: false })).toBe('tab=general-ledger');
	});

	it.each([
		'tab=balance-sheet&fy=2&from=2026-01-01&to=2026-12-31',
		'tab=income-statement&fy=1&from=2025-02-01&to=2025-02-28',
		'tab=general-ledger&accountId=17&from=2025-06-01&to=2026-03-31&includeZero=1',
		'tab=general-ledger&from=2026-01-01&to=2026-12-31',
		'tab=aged-receivables',
		'tab=project-expenses',
	])('aller-retour : build(parse(%s)) est l’URL elle-même', (s) => {
		const p = lire(s);
		expect(buildReportSearch({ ...p, tab: p.tab! })).toBe(s);
	});

	it('ledgerHref rend la même chaîne qu’avant (AC-6, trois cas)', () => {
		const avant = (a: number, f: string, t: string) =>
			`/reports?${new URLSearchParams({ tab: 'general-ledger', accountId: String(a), from: f, to: t }).toString()}`;
		for (const [a, f, t] of [
			[17, '2026-01-01', '2026-12-31'],
			[1, '2025-03-01', '2026-02-28'],
			[90071992, '1999-12-31', '2000-01-01'],
		] as const) {
			expect(ledgerHref(a, f, t)).toBe(avant(a, f, t));
			expect(reportHref({ tab: 'general-ledger', accountId: a, from: f, to: t })).toBe(avant(a, f, t));
		}
	});

	it('Story 74-5 (#1745) — ledgerHref : une date vide est omise, et l’écriture avec elle (relevé du code)', () => {
		expect(ledgerHref(17, '', '2026-12-31')).toBe('/reports?tab=general-ledger&accountId=17&to=2026-12-31');
		expect(ledgerHref(17, '2026-01-01', '')).toBe('/reports?tab=general-ledger&accountId=17&from=2026-01-01');
		expect(ledgerHref(17, '', '')).toBe('/reports?tab=general-ledger&accountId=17');
		// `entryId` n'est écrit que sur une période complète (`buildReportSearch`, Story 56-1 AC-1).
		expect(ledgerHref(17, '', '2026-12-31', 42)).toBe('/reports?tab=general-ledger&accountId=17&to=2026-12-31');
	});

	it('les huit onglets (Story 83-6 : l’onglet TVA retiré)', () => {
		expect(REPORT_TABS).toHaveLength(8);
		expect(REPORT_TABS as readonly string[]).not.toContain('vat');
	});
});

describe('reports-url — période d’un onglet classique (AC-15, R-9)', () => {
	const periode = (s: string) => resolveClassicPeriod(lire(s), FYS);

	it('fy seul : ses bornes', () => {
		expect(periode('tab=balance-sheet&fy=1')).toEqual({ from: '2025-01-01', to: '2025-12-31', fy: 1 });
	});
	it('une date absente prend la borne de fy', () => {
		expect(periode('tab=balance-sheet&fy=1&from=2025-04-01')).toEqual({ from: '2025-04-01', to: '2025-12-31', fy: 1 });
	});
	it('les dates décident : un fy qui les contredit est remplacé', () => {
		expect(periode('tab=balance-sheet&fy=1&from=2026-01-01&to=2026-06-30')).toEqual({
			from: '2026-01-01',
			to: '2026-06-30',
			fy: 2,
		});
	});
	it('dates dans deux exercices : posées, aucun exercice (« Plusieurs », non complète)', () => {
		expect(periode('tab=balance-sheet&from=2025-06-01&to=2026-06-30')).toEqual({
			from: '2025-06-01',
			to: '2026-06-30',
			fy: null,
		});
	});
	it('date hors de tout exercice : aucun exercice (« Hors exercice »)', () => {
		expect(periode('tab=balance-sheet&from=2024-06-01&to=2024-06-30')?.fy).toBeNull();
	});
	it('début après fin : aucun exercice (non complète)', () => {
		expect(periode('tab=balance-sheet&from=2026-06-30&to=2026-01-01')?.fy).toBeNull();
	});
	it('sans date ni fy valide : rien (aucun champ modifié)', () => {
		expect(periode('tab=balance-sheet')).toBeNull();
		expect(periode('tab=balance-sheet&fy=abc')).toBeNull();
		expect(periode('tab=balance-sheet&from=2026-01-01')).toBeNull();
	});
	it('« Plusieurs » s’écrit sans fy', () => {
		expect(buildReportSearch({ tab: 'balance-sheet', fy: null, from: '2025-06-01', to: '2026-06-30' })).toBe(
			'tab=balance-sheet&from=2025-06-01&to=2026-06-30',
		);
	});
});

// Story 55-1b (D4) — la présentation des onglets groupés dans l'URL.
describe('reports-url — présentation (Story 55-1b)', () => {
	const B = 'tab=balance-sheet&fy=2&from=2026-01-01&to=2026-12-31';

	it('écriture groupée : view, level, subtotals, puis open et closed croissants, sans doublon, virgule encodée', () => {
		expect(
			buildReportSearch({
				tab: 'balance-sheet',
				fy: 2,
				from: '2026-01-01',
				to: '2026-12-31',
				presentation: { detailLevel: 2, subtotalPosition: 'footer', open: [9, 3, 3], closed: [12, 4] },
			}),
		).toBe(`${B}&view=grouped&level=2&subtotals=footer&open=3%2C9&closed=4%2C12`);
	});

	it('écriture groupée sans liste : ni open ni closed', () => {
		expect(
			buildReportSearch({
				tab: 'trial-balance',
				fy: 2,
				presentation: { detailLevel: 'all', subtotalPosition: 'header', open: [], closed: [] },
			}),
		).toBe('tab=trial-balance&fy=2&view=grouped&level=all&subtotals=header');
	});

	it('écriture à plat : view=flat seul', () => {
		expect(buildReportSearch({ tab: 'income-statement', fy: 2, presentation: 'flat' })).toBe(
			'tab=income-statement&fy=2&view=flat',
		);
	});

	it('onglet sans présentation (journaux) : rien n’est écrit, rien n’est lu', () => {
		expect(buildReportSearch({ tab: 'journals', fy: 2, presentation: 'flat' })).toBe('tab=journals&fy=2');
		expect(lire('tab=journals&fy=2&view=flat').presentation).toBeNull();
	});

	it('lecture : la présentation, la virgule brute comme encodée ; view=flat seul retenu', () => {
		expect(lire(`${B}&view=grouped&level=2&subtotals=footer&open=3,9`).presentation).toEqual({
			detailLevel: 2,
			subtotalPosition: 'footer',
			open: [3, 9],
			closed: [],
		});
		expect(lire(`${B}&open=3%2C9`).presentation).toMatchObject({ open: [3, 9] });
		expect(lire(`${B}&view=flat&level=3`).presentation).toBe('flat');
		expect(lire(B).presentation).toBeNull();
		expect(lire(`${B}&open=5&closed=5`).presentation).toBeNull();
	});

	it.each([
		`${B}&view=grouped&level=2&subtotals=footer&open=3%2C9&closed=4`,
		`${B}&view=grouped&level=all&subtotals=header`,
		`${B}&view=flat`,
	])('aller-retour canonique : %s', (u) => {
		expect(buildReportSearch({ ...lire(u), tab: 'balance-sheet' })).toBe(u);
	});

	it('reportPart retire la présentation, et elle seule', () => {
		expect(reportPart(`${B}&view=grouped&level=2&subtotals=footer&open=3%2C9`)).toBe(B);
		expect(reportPart(`${B}&view=flat`)).toBe(B);
		expect(reportPart(B)).toBe(B);
	});
});

// Story 56-1 (D2, AC-1, AC-3) — l'écriture surlignée du grand livre d'un compte.
describe('56-1 — `entryId` dans l’URL du grand livre', () => {
	const BASE = 'tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31';

	it('aller-retour : `build(parse(u)) === u`, `entryId` en dernier', () => {
		for (const u of [`${BASE}&entryId=42`, `${BASE}&includeZero=1&entryId=7`]) {
			expect(buildReportSearch({ ...lire(u), tab: 'general-ledger' })).toBe(u);
		}
	});

	it.each(['0', '-3', 'abc', '1.5', '9007199254740992'])('rejette `entryId=%s`', (v) => {
		expect(lire(`${BASE}&entryId=${v}`).entryId).toBeNull();
	});

	it('accepte `Number.MAX_SAFE_INTEGER`, et ne garde que la première valeur répétée', () => {
		expect(lire(`${BASE}&entryId=9007199254740991`).entryId).toBe(9007199254740991);
		expect(lire(`${BASE}&entryId=3&entryId=4`).entryId).toBe(3);
	});

	it('retire `entryId` sans `accountId`, sans dates complètes et sur un autre onglet', () => {
		for (const u of [
			'tab=general-ledger&from=2026-01-01&to=2026-12-31&entryId=4',
			'tab=general-ledger&accountId=5&from=2026-01-01&entryId=4',
			'tab=balance-sheet&fy=2&from=2026-01-01&to=2026-12-31&entryId=4',
		]) {
			const p = lire(u);
			expect(p.entryId).toBeNull();
			expect(buildReportSearch({ ...p, tab: p.tab ?? 'balance-sheet' })).not.toContain('entryId');
		}
	});

	it('`ledgerHref` : sans écriture, la sortie à l’octet d’aujourd’hui ; avec, suivie de `&entryId=`', () => {
		expect(ledgerHref(5, '2026-01-01', '2026-12-31')).toBe(`/reports?${BASE}`);
		expect(ledgerHref(5, '2026-01-01', '2026-12-31', null)).toBe(`/reports?${BASE}`);
		expect(ledgerHref(5, '2026-01-01', '2026-12-31', 42)).toBe(`/reports?${BASE}&entryId=42`);
		// `0`, `1.5` et `2^53` ne s'ajoutent pas.
		for (const n of [0, 1.5, 2 ** 53]) {
			expect(ledgerHref(5, '2026-01-01', '2026-12-31', n)).toBe(`/reports?${BASE}`);
		}
	});

	it('`reportPart` ignore `entryId` (même rapport)', () => {
		expect(reportPart(`${BASE}&entryId=42`)).toBe(BASE);
	});
});
