// Story 55-1a — l'état des Rapports dans l'URL (D1 à D5), le sélecteur d'exercice (D15) et le
// chargement sans *Générer* (D16), au niveau de la page : `page.url` RÉACTIVE (helper), `goto` simulé qui
// l'écrit, historique simulé (Retour, Suivant), requêtes comptées par rapport.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { onTestFinished, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import type {
	BalanceSheetDto,
	GeneralLedgerDto,
	IncomeStatementDto,
	ReportQuery,
} from '$lib/features/reports/reports.types';
import {
	arriverSur,
	historique,
	naviguer,
	pageState,
	rechercheCourante,
	retour,
	suivant,
	navigatingState,
} from './page-url.test-helper.svelte';

const m = vi.hoisted(() => ({
	getBalanceSheet: vi.fn(),
	getIncomeStatement: vi.fn(),
	getTrialBalance: vi.fn(),
	getGeneralLedger: vi.fn(),
	getAgedReceivables: vi.fn(),
	getProjectExpenses: vi.fn(),
	downloadReport: vi.fn(async () => {}),
	downloadProjectReport: vi.fn(async () => {}),
	downloadGeneralLedger: vi.fn(async () => {}),
	downloadAgedReceivables: vi.fn(async () => {}),
	notifyError: vi.fn(),
	listProjects: vi.fn(async () => [] as unknown[]),
	goto: vi.fn(),
}));

vi.mock('$app/state', () => ({ page: pageState, navigating: navigatingState }));
vi.mock('$app/navigation', () => ({ goto: m.goto }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args[k])) : fallback,
	i18nLocale: () => 'fr-CH',
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: m.listProjects }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: async () => [] }));
// Revue de code P1 de la 56-5 (R1-11) — l'icône « Grand livre » d'un rapport cumulé résout l'exercice courant
// (`{ today }`) par la liste des exercices : la même que celle de la page, lue sans réseau.
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async () => ({
	listFiscalYears: async () => [
		{ id: 2, companyId: 7, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open', multiCurrency: false },
		{ id: 1, companyId: 7, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open', multiCurrency: false },
	],
}));
vi.mock('$lib/shared/utils/notify', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/shared/utils/notify')>()),
	notifyError: m.notifyError,
}));
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => {
	const vrai = await importOriginal<typeof import('$lib/features/reports/reports.api')>();
	return {
		...vrai,
		getBalanceSheet: m.getBalanceSheet,
		getIncomeStatement: m.getIncomeStatement,
		getTrialBalance: m.getTrialBalance,
		getGeneralLedger: m.getGeneralLedger,
		getAgedReceivables: m.getAgedReceivables,
		getProjectExpenses: m.getProjectExpenses,
		downloadReport: m.downloadReport,
		downloadProjectReport: m.downloadProjectReport,
		downloadGeneralLedger: m.downloadGeneralLedger,
		downloadAgedReceivables: m.downloadAgedReceivables,
	};
});

import { authState } from '$lib/app/stores/auth.svelte';
import Page from './+page.svelte';

const FY25 = { id: 1, companyId: 7, name: 'Exercice 2025', startDate: '2025-01-01', endDate: '2025-12-31', status: 'Open', multiCurrency: false };
const FY26 = { id: 2, companyId: 7, name: 'Exercice 2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open', multiCurrency: false };
// `data.fiscalYears[0]` est l'exercice par défaut : 2026 en tête, comme l'API (le plus récent d'abord).
const data = { fiscalYears: [FY26, FY25], companyName: 'Test SA', companyId: 7 } as never;

const URL_BILAN_26 = 'tab=balance-sheet&fy=2&from=2026-01-01&to=2026-12-31';
// Story 55-1b (D4) — la présentation des contrôles (vue par défaut : mémoire vide), écrite après les paramètres.
const PRES = '&view=grouped&level=all&subtotals=header';
const URL_BILAN_26_P = URL_BILAN_26 + PRES;

function bilan(q: ReportQuery): BalanceSheetDto {
	return {
		period: { fiscalYearId: q.fiscalYearId, startDate: q.periodStart!, endDate: q.periodEnd! },
		assets: [{ accountId: 1, accountNumber: '1000', accountName: 'Caisse', accountType: 'Asset', active: true, balance: '100', role: null }],
		liabilities: [],
		equity: [],
		totalAssets: '100',
		totalLiabilities: '0',
		totalEquity: '0',
		retainedEarnings: '0',
		equityResult: '100',
		equationHolds: true,
	} as BalanceSheetDto;
}
function resultat(q: ReportQuery): IncomeStatementDto {
	return {
		period: { fiscalYearId: q.fiscalYearId, startDate: q.periodStart!, endDate: q.periodEnd! },
		revenues: [],
		expenses: [],
		totalRevenues: '0',
		totalExpenses: '0',
		netResult: '0',
	} as IncomeStatementDto;
}
const livre = (q: { from: string; to: string }): GeneralLedgerDto => ({ period: { from: q.from, to: q.to }, sections: [] }) as GeneralLedgerDto;

/** Une réponse suspendue : la promesse et de quoi la résoudre. */
function suspendre<T>(fn: ReturnType<typeof vi.fn>, faire: (q: never) => T) {
	let resoudre!: () => void;
	fn.mockImplementationOnce((q: never) => new Promise<T>((res) => (resoudre = () => res(faire(q)))));
	return () => resoudre();
}

const appels = (fn: ReturnType<typeof vi.fn>) => fn.mock.calls.length;
const pause = () => new Promise((res) => setTimeout(res, 10));
type R = Awaited<ReturnType<typeof monter>>;
const onglet = (r: R, nom: string) => r.getByRole('tab', { name: nom });
const du = (r: R) => r.getByTestId('report-from') as HTMLInputElement;
const au = (r: R) => r.getByTestId('report-to') as HTMLInputElement;

/** Rend la page à une adresse d'arrivée, et attend le premier chargement. */
async function monter(href = '/reports') {
	arriverSur(href);
	const r = render(Page, { data });
	await tick();
	await pause();
	return r;
}

beforeEach(() => {
	vi.clearAllMocks();
	localStorage.clear();
	m.getBalanceSheet.mockImplementation(async (q: ReportQuery) => bilan(q));
	m.getIncomeStatement.mockImplementation(async (q: ReportQuery) => resultat(q));
	m.getTrialBalance.mockImplementation(async () => {
		throw new Error('non servi');
	});
	m.getGeneralLedger.mockImplementation(async (q: { from: string; to: string }) => livre(q));
	m.getAgedReceivables.mockImplementation(async () => ({ asOf: '2026-12-31', rows: [], totals: {} }));
	// Le `goto` de la page écrit l'adresse et l'historique, comme SvelteKit.
	m.goto.mockImplementation((href: string, opts?: { replaceState?: boolean }) => {
		naviguer(href, opts?.replaceState === true);
		return Promise.resolve();
	});
	vi.spyOn(console, 'error').mockImplementation(() => {});
});

describe('arrivée, rechargement, lien partagé (AC-4, AC-5, D16)', () => {
	it('/reports : le Bilan de l’exercice par défaut se charge, l’adresse est normalisée sans entrée', async () => {
		const r = await monter('/reports');
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(m.getBalanceSheet.mock.calls[0][0]).toEqual({ fiscalYearId: 2, periodStart: '2026-01-01', periodEnd: '2026-12-31' });
		expect(rechercheCourante()).toBe(URL_BILAN_26_P);
		expect(historique.entrees).toHaveLength(1);
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		expect(du(r).value).toBe('2026-01-01');
		expect(r.getByTestId('report-period-heading').textContent).toContain('Exercice 2026 — du 01.01.2026 au 31.12.2026');
	});

	it('adresse complète collée ou rechargée : le rapport de l’adresse, champs remplis, sans clic', async () => {
		const r = await monter('/reports?tab=income-statement&fy=1&from=2025-02-01&to=2025-03-31');
		expect(appels(m.getBalanceSheet)).toBe(0);
		expect(m.getIncomeStatement.mock.calls[0][0]).toEqual({ fiscalYearId: 1, periodStart: '2025-02-01', periodEnd: '2025-03-31' });
		expect(onglet(r, 'Compte de résultat').getAttribute('aria-selected')).toBe('true');
		expect(du(r).value).toBe('2025-02-01');
		expect(au(r).value).toBe('2025-03-31');
		expect((r.getByRole('combobox', { name: 'Exercice' }) as HTMLSelectElement).value).toBe('1');
		// Story 55-1b — une seule normalisation, sans entrée : la présentation des contrôles s'ajoute.
		expect(m.goto).toHaveBeenCalledTimes(1);
		expect(rechercheCourante()).toBe('tab=income-statement&fy=1&from=2025-02-01&to=2025-03-31' + PRES);
		expect(historique.entrees).toHaveLength(1);
	});

	it.each([
		['tab=xyz', URL_BILAN_26_P],
		['tab=balance-sheet&fy=999999', URL_BILAN_26_P],
		['tab=balance-sheet&fy=abc', URL_BILAN_26_P],
		['tab=balance-sheet&from=2026-02-30&to=2026-03-31', URL_BILAN_26_P],
		['tab=balance-sheet&fy=2&from=2026-01-01&to=2026-12-31&accountId=4', URL_BILAN_26_P],
		['tab=general-ledger&from=2026-01-01&to=2026-12-31&accountId=-3', 'tab=general-ledger&from=2026-01-01&to=2026-12-31'],
		['tab=general-ledger&from=2026-01-01&to=2026-06-30&accountId=5', 'tab=general-ledger&accountId=5&from=2026-01-01&to=2026-06-30'],
	])('valeur invalide ou ordre non canonique (%s) : ignorée, adresse normalisée sans entrée', async (entree, canonique) => {
		const r = await monter(`/reports?${entree}`);
		expect(rechercheCourante()).toBe(canonique);
		expect(historique.entrees).toHaveLength(1);
		expect(r.queryByRole('alert')).toBeNull();
		expect(m.goto.mock.calls.every((c) => (c[1] as { replaceState?: boolean }).replaceState === true)).toBe(true);
	});

	it('un fy qui contredit les dates est réécrit : les dates décident (R-9)', async () => {
		await monter('/reports?tab=balance-sheet&fy=1&from=2026-01-01&to=2026-06-30');
		expect(m.getBalanceSheet.mock.calls[0][0]).toMatchObject({ fiscalYearId: 2 });
		expect(rechercheCourante()).toBe('tab=balance-sheet&fy=2&from=2026-01-01&to=2026-06-30' + PRES);
	});

	it('balance âgée par son adresse : chargée, 1 requête, 0 goto (AC-7)', async () => {
		const r = await monter('/reports?tab=aged-receivables');
		expect(appels(m.getAgedReceivables)).toBe(1);
		expect(m.goto).not.toHaveBeenCalled();
		expect(r.queryByRole('button', { name: 'Générer' })).toBeNull();
	});
});

describe('Retour et Suivant (AC-1, AC-2, AC-13)', () => {
	it('AC-1 — Retour après un lien de compte : le Bilan, sans requête ; Suivant : le grand livre, sans requête', async () => {
		const r = await monter('/reports');
		naviguer('/reports?tab=general-ledger&accountId=1&from=2026-01-01&to=2026-12-31'); // le <a href> du bilan
		await tick();
		await pause();
		expect(appels(m.getGeneralLedger)).toBe(1);
		expect(onglet(r, 'Grand livre').getAttribute('aria-selected')).toBe('true');
		retour();
		await tick();
		await pause();
		// assertion décisive (V8-3) : onglet et rapport affichés sont ceux de l'adresse
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		expect(r.getByText('Caisse')).toBeTruthy();
		expect(appels(m.getBalanceSheet)).toBe(1);
		suivant();
		await tick();
		await pause();
		expect(onglet(r, 'Grand livre').getAttribute('aria-selected')).toBe('true');
		expect(appels(m.getGeneralLedger)).toBe(1);
	});

	it('AC-2, AC-22 — clic sur un onglet jamais affiché : il se charge, l’adresse complète est empilée ; Retour et Suivant sans requête', async () => {
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		expect(appels(m.getIncomeStatement)).toBe(1);
		expect(rechercheCourante()).toBe('tab=income-statement&fy=2&from=2026-01-01&to=2026-12-31' + PRES);
		expect(historique.entrees).toHaveLength(2);
		retour();
		await tick();
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		expect(appels(m.getBalanceSheet)).toBe(1);
		suivant();
		await tick();
		await pause();
		expect(onglet(r, 'Compte de résultat').getAttribute('aria-selected')).toBe('true');
		expect(appels(m.getIncomeStatement)).toBe(1);
	});

	it('clic sur un onglet déjà affiché aux mêmes champs : 0 requête (non-régression)', async () => {
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(r.getByText('Caisse')).toBeTruthy();
	});

	it('chaque goto de la page reçoit keepFocus et noScroll (AC-10)', async () => {
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await fireEvent.keyDown(onglet(r, 'Compte de résultat'), { key: 'ArrowRight' });
		await pause();
		expect(m.goto.mock.calls.length).toBeGreaterThan(1);
		for (const c of m.goto.mock.calls) expect(c[1]).toMatchObject({ keepFocus: true, noScroll: true });
		// les flèches remplacent (C-55-1-5) : une entrée pour le clic, aucune pour la flèche
		expect(historique.entrees).toHaveLength(2);
	});

	it('AC-10 — échec sur le Compte de résultat, puis Retour au Bilan : aucun message', async () => {
		m.getIncomeStatement.mockImplementationOnce(async () => {
			throw new Error('réseau');
		});
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await r.findByRole('alert');
		retour();
		await tick();
		await pause();
		expect(r.queryByRole('alert')).toBeNull();
	});

	it('revue P1-1 — échec du Compte de résultat APRÈS le Retour au Bilan : aucun message au-dessus du Bilan', async () => {
		let rejeter!: (e: Error) => void;
		m.getIncomeStatement.mockImplementationOnce(() => new Promise((_res, rej) => (rejeter = rej)));
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await tick();
		retour(); // le Bilan est affiché : repris de la mémoire, la demande de l'autre onglet reste en vol
		await tick();
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		rejeter(new Error('réseau'));
		await pause();
		expect(r.queryByRole('alert')).toBeNull();
		expect(r.getByText('Caisse')).toBeTruthy();
	});

	it('AC-8 b, AC-13 — Retour vers un rapport absent de la mémoire pendant le chargement d’un autre : demandé, l’autre périmé', async () => {
		m.getIncomeStatement.mockImplementationOnce(async () => {
			throw new Error('réseau'); // le compte de résultat n'est pas en mémoire
		});
		const r = await monter('/reports?tab=income-statement&fy=2&from=2026-01-01&to=2026-12-31');
		await r.findByRole('alert');
		const finirBilan = suspendre(m.getBalanceSheet, bilan);
		naviguer(`/reports?${URL_BILAN_26}`);
		await tick();
		expect(appels(m.getBalanceSheet)).toBe(1); // en vol
		retour();
		await tick();
		await pause();
		expect(appels(m.getIncomeStatement)).toBe(2); // demandé, sans clic
		expect(onglet(r, 'Compte de résultat').getAttribute('aria-selected')).toBe('true');
		finirBilan(); // réponse périmée : jetée
		await pause();
		suivant();
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2); // le bilan n'était pas en mémoire : redemandé
	});

	it('point 5 — un Retour qui supplante un goto différé de la page est appliqué', async () => {
		const r = await monter('/reports');
		// le goto du clic ne se résout pas : l'adresse ne change pas encore
		m.goto.mockImplementationOnce(() => new Promise(() => {}));
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		naviguer('/reports?tab=general-ledger&accountId=1&from=2026-01-01&to=2026-12-31');
		await tick();
		await pause();
		expect(onglet(r, 'Grand livre').getAttribute('aria-selected')).toBe('true');
		expect(appels(m.getGeneralLedger)).toBe(1);
	});

	it('Story 55-4 (L2) — grand livre de tous les comptes : « Du » tapé sans Générer, aller-retour par un onglet : la date tapée reste, 0 requête', async () => {
		// Le clic sur l'onglet du grand livre (tous les comptes, qui garde *Générer*) écrit la clé AFFICHÉE, non celle
		// des champs (`urlForTab`) : la page ne doit pas réappliquer l'adresse qu'elle vient d'écrire.
		// Mutation tuée : `writeUrl` qui ne pose pas `lastHandledKey` (« clé écrite non enregistrée ») → l'effet
		// réapplique l'adresse du clic, « Du » revient au 2026-01-01, rouge.
		const r = await monter('/reports?tab=general-ledger&from=2026-01-01&to=2026-06-30');
		const lDu = () => r.getByTestId('ledger-from') as HTMLInputElement;
		expect(appels(m.getGeneralLedger)).toBe(1);
		await fireEvent.input(lDu(), { target: { value: '2026-03-01' } });
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		await fireEvent.click(onglet(r, 'Grand livre'));
		await tick();
		await pause();
		expect(rechercheCourante()).toBe('tab=general-ledger&from=2026-01-01&to=2026-06-30');
		expect(lDu().value).toBe('2026-03-01');
		expect(appels(m.getGeneralLedger)).toBe(1);
	});
});

describe('le chargement sans Générer (D16, AC-20 à AC-26)', () => {
	it('AC-20 — Du changé puis Tab vers Au : rien ; sortie du groupe : 1 requête, adresse remplacée', async () => {
		const r = await monter('/reports');
		await fireEvent.input(du(r), { target: { value: '2026-04-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: au(r) });
		expect(appels(m.getBalanceSheet)).toBe(1);
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2);
		expect(m.getBalanceSheet.mock.calls[1][0]).toMatchObject({ periodStart: '2026-04-01', periodEnd: '2026-12-31' });
		expect(rechercheCourante()).toBe('tab=balance-sheet&fy=2&from=2026-04-01&to=2026-12-31' + PRES);
		expect(historique.entrees).toHaveLength(1);
	});

	it('AC-20 — dates inchangées puis sortie : 0 ; Entrée : 1 ; Entrée puis sortie : 1 seule', async () => {
		const r = await monter('/reports');
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		expect(appels(m.getBalanceSheet)).toBe(1);
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2);
	});

	it('AC-20 — début après fin : 0 requête, message ; le rapport affiché reste, non grisé', async () => {
		const r = await monter('/reports');
		await fireEvent.input(du(r), { target: { value: '2026-12-01' } });
		await fireEvent.input(au(r), { target: { value: '2026-02-01' } });
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(r.getByTestId('report-period-invalid')).toBeTruthy();
		expect(r.getByText('Caisse')).toBeTruthy();
		expect(r.getByTestId('report-content').className).not.toContain('opacity-60');
	});

	it('AC-20 — choix d’un exercice dans le menu : ses bornes, 1 requête ; le rapport classique reste, grisé (P17 retiré)', async () => {
		const r = await monter('/reports');
		const finir = suspendre(m.getBalanceSheet, bilan);
		await fireEvent.change(r.getByRole('combobox', { name: 'Exercice' }), { target: { value: '1' } });
		await tick();
		expect(r.queryByText('Caisse')).not.toBeNull();
		expect(r.getByTestId('report-content').className).toContain('opacity-60');
		finir();
		await pause();
		expect(du(r).value).toBe('2025-01-01');
		expect(au(r).value).toBe('2025-12-31');
		expect(m.getBalanceSheet.mock.calls[1][0]).toEqual({ fiscalYearId: 1, periodStart: '2025-01-01', periodEnd: '2025-12-31' });
	});

	it('AC-21 — la dernière demande l’emporte : la première, qui répond après, est ignorée', async () => {
		const r = await monter('/reports');
		const finirPremiere = suspendre(m.getBalanceSheet, bilan);
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		const finirSeconde = suspendre(m.getBalanceSheet, bilan);
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		finirSeconde();
		await pause();
		finirPremiere();
		await pause();
		expect(r.getByTestId('report-period-heading').textContent).toContain('au 30.06.2026');
		expect(r.queryByRole('alert')).toBeNull();
	});

	it('R-17 — retour aux dates du rapport affiché pendant une demande en vol : elle est périmée, aucune requête', async () => {
		const r = await monter('/reports');
		const finir = suspendre(m.getBalanceSheet, bilan);
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		await fireEvent.input(au(r), { target: { value: '2026-12-31' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		expect(appels(m.getBalanceSheet)).toBe(2);
		finir();
		await pause();
		expect(r.getByTestId('report-period-heading').textContent).toContain('au 31.12.2026');
		expect(r.getByRole('tabpanel').getAttribute('aria-busy')).toBe('false');
	});

	it('AC-22, R-19 — dates tapées puis clic sur un autre onglet (relatedTarget nul, Safari) : l’onglet quitté ne charge pas, le visé charge avec ces dates', async () => {
		const r = await monter('/reports');
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		const cible = onglet(r, 'Compte de résultat');
		await fireEvent.pointerDown(cible);
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		await fireEvent.click(cible);
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(m.getIncomeStatement.mock.calls[0][0]).toMatchObject({ periodEnd: '2026-06-30' });
		expect(rechercheCourante()).toBe('tab=income-statement&fy=2&from=2026-01-01&to=2026-06-30' + PRES);
		retour(); // l'onglet quitté garde son rapport et sa clé : sans requête
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(1);
	});

	it('AC-22 — focus qui part vers un onglet (relatedTarget dans la liste) : l’onglet quitté ne charge pas', async () => {
		const r = await monter('/reports');
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		await fireEvent.focusOut(au(r), { relatedTarget: onglet(r, 'Balance des comptes') });
		expect(appels(m.getBalanceSheet)).toBe(1);
	});

	it('revue P1-1 — dates tapées puis Tab vers l’onglet ACTIF (exports désactivés) : la période est chargée', async () => {
		const r = await monter('/reports');
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		await fireEvent.focusOut(au(r), { relatedTarget: onglet(r, 'Bilan') });
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2);
		expect(m.getBalanceSheet.mock.calls[1][0]).toMatchObject({ periodEnd: '2026-06-30' });
	});

	it('revue P1-2 — dates tapées puis clic sur l’onglet ACTIF (relatedTarget nul) : la période est chargée, une fois', async () => {
		const r = await monter('/reports');
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		const actif = onglet(r, 'Bilan');
		await fireEvent.pointerDown(actif);
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		await fireEvent.click(actif);
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2);
		expect(m.getBalanceSheet.mock.calls[1][0]).toMatchObject({ periodEnd: '2026-06-30' });
	});

	it('revue P1-5 — début après fin, puis clic sur un autre onglet : rien n’est chargé, le message est sous les dates', async () => {
		const r = await monter('/reports');
		await fireEvent.input(du(r), { target: { value: '2026-09-01' } });
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		const cible = onglet(r, 'Compte de résultat');
		await fireEvent.pointerDown(cible);
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		await fireEvent.click(cible);
		await pause();
		expect(appels(m.getIncomeStatement)).toBe(0);
		expect(r.getByTestId('report-period-invalid')).toBeTruthy();
	});

	it('AC-24 — premier chargement « Chargement… » ; rechargement : ancien rapport grisé, aria-busy', async () => {
		const finir1 = suspendre(m.getBalanceSheet, bilan);
		const r = await monter('/reports');
		expect(r.getByTestId('report-loading').textContent).toContain('Chargement…');
		finir1();
		await pause();
		const finir2 = suspendre(m.getBalanceSheet, bilan);
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		await tick();
		expect(r.getByRole('tabpanel').getAttribute('aria-busy')).toBe('true');
		expect(r.getByTestId('report-content').className).toContain('opacity-60');
		expect(r.getByText('Caisse')).toBeTruthy();
		finir2();
		await pause();
		expect(r.getByRole('tabpanel').getAttribute('aria-busy')).toBe('false');
		expect(r.getByTestId('report-content').className).not.toContain('opacity-60');
	});

	it('R-18 — menu et dates restent actifs pendant un premier chargement : le focus reste dans « Au »', async () => {
		const r = await monter('/reports');
		suspendre(m.getBalanceSheet, bilan);
		au(r).focus();
		await fireEvent.input(au(r), { target: { value: '2026-05-31' } });
		await fireEvent.keyDown(au(r), { key: 'Enter' });
		await tick();
		expect(au(r).disabled).toBe(false);
		expect((r.getByRole('combobox', { name: 'Exercice' }) as HTMLSelectElement).disabled).toBe(false);
		expect(document.activeElement).toBe(au(r));
	});

	it('AC-25, R-20 — dates tapées puis clic sur Export : aucun export de l’ancienne période ; l’export suit le rapport affiché', async () => {
		const r = await monter('/reports');
		const exporter = () => r.getByRole('button', { name: 'Export CSV' }) as HTMLButtonElement;
		expect(exporter().disabled).toBe(false);
		const finir = suspendre(m.getBalanceSheet, bilan);
		await fireEvent.input(au(r), { target: { value: '2026-06-30' } });
		expect(exporter().disabled).toBe(true); // champs ≠ rapport affiché
		await fireEvent.focusOut(au(r), { relatedTarget: exporter() });
		await fireEvent.click(exporter());
		expect(m.downloadReport).not.toHaveBeenCalled();
		finir();
		await waitFor(() => expect(exporter().disabled).toBe(false));
		await fireEvent.click(exporter());
		await waitFor(() => expect(m.downloadReport).toHaveBeenCalledTimes(1));
		expect((m.downloadReport.mock.calls[0] as unknown[])[1]).toEqual({ fiscalYearId: 2, periodStart: '2026-01-01', periodEnd: '2026-06-30' });
	});

	it('AC-26 — dates dans deux exercices : rien n’est chargé, rapport retiré, message ; adresse inchangée ; un seul exercice : chargé', async () => {
		const r = await monter('/reports');
		await fireEvent.input(du(r), { target: { value: '2025-06-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: null });
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(r.queryByText('Caisse')).toBeNull();
		expect(r.getByTestId('report-needs-one-fy')).toBeTruthy();
		const select = r.getByRole('combobox', { name: 'Exercice' }) as HTMLSelectElement;
		expect(select.value).toBe('__multiple');
		expect(rechercheCourante()).toBe(URL_BILAN_26_P);
		await fireEvent.input(du(r), { target: { value: '2026-06-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: null });
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2);
		expect(r.queryByTestId('report-needs-one-fy')).toBeNull();
	});

	it('« Exercice entier » : les bornes, et le rapport de l’exercice repris de la mémoire (0 requête)', async () => {
		const r = await monter('/reports');
		await fireEvent.input(du(r), { target: { value: '2026-04-01' } });
		await fireEvent.click(r.getByTestId('report-fy-whole'));
		expect(du(r).value).toBe('2026-01-01');
		expect(r.queryByTestId('report-fy-whole')).toBeNull();
		expect(appels(m.getBalanceSheet)).toBe(1);
	});
});

describe('exercice et rapports par compte analytique (R-8, R-10, AC-9)', () => {
	it('changement d’exercice : le rapport par compte analytique est vidé, son compte reste ; l’export suit le rapport affiché', async () => {
		m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
		m.getProjectExpenses.mockImplementation(async () => ({
			reportType: 'project-expenses',
			project: { id: 5, code: 'P5', name: 'Projet' },
			mode: 'fiscal_year',
			periodLabel: '2026',
			sections: [],
			grandTotal: '0',
		}));
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await waitFor(() => expect(appels(m.getProjectExpenses)).toBe(1));
		await waitFor(() => expect((r.getByTestId('project-report-export-csv') as HTMLButtonElement).disabled).toBe(false));
		// dates changées sans Générer : l'export garde la requête affichée
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		await fireEvent.click(r.getByTestId('project-report-export-csv'));
		await waitFor(() => expect(m.downloadProjectReport).toHaveBeenCalledTimes(1));
		expect((m.downloadProjectReport.mock.calls[0] as unknown[])[1]).toMatchObject({ periodEnd: '2026-12-31' });
		await fireEvent.change(r.getByRole('combobox', { name: 'Exercice' }), { target: { value: '1' } });
		await tick();
		expect((r.getByTestId('project-report-export-csv') as HTMLButtonElement).disabled).toBe(true);
		expect((r.getByTestId('project-report-project') as HTMLSelectElement).value).toBe('5');
	});

	it('revue P1-3 (AC-26) — rapport par compte analytique en mode Exercice, dates dans deux exercices : rapport retiré, message', async () => {
		m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
		m.getProjectExpenses.mockImplementation(async () => ({
			reportType: 'project-expenses',
			project: { id: 5, code: 'P5', name: 'Projet' },
			mode: 'fiscal_year',
			periodLabel: '2026',
			sections: [],
			grandTotal: '0',
		}));
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		// Story 74-5 (#1740) — attendre la VUE du rapport (`report-content` est rendu même vide), puis les
		// exports ACTIFS avant le retrait : sans cela, « désactivés » ensuite ne prouve rien. Mutation : le
		// `disabled` des exports forcé → l'assertion « avant » rougit.
		await r.findByTestId('project-expenses-view');
		expect((r.getByTestId('project-report-export-pdf') as HTMLButtonElement).disabled).toBe(false);
		expect((r.getByTestId('project-report-export-csv') as HTMLButtonElement).disabled).toBe(false);
		await fireEvent.input(du(r), { target: { value: '2025-06-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: null });
		await tick();
		expect(r.queryByTestId('report-content')).toBeNull();
		expect(r.getByTestId('report-needs-one-fy')).toBeTruthy();
		expect(appels(m.getProjectExpenses)).toBe(1);
		// revue P2-1 : un rapport retiré de l'écran ne s'exporte pas
		expect((r.getByTestId('project-report-export-pdf') as HTMLButtonElement).disabled).toBe(true);
		expect((r.getByTestId('project-report-export-csv') as HTMLButtonElement).disabled).toBe(true);
	});

	/** Story 74-5 (#1740) — le rapport des dépenses du compte analytique 5, généré sur l'onglet. */
	async function rapportAnalytique(mode: 'fiscal_year' | 'cumulative' = 'fiscal_year') {
		m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
		m.getProjectExpenses.mockImplementation(async () => ({
			reportType: 'project-expenses',
			project: { id: 5, code: 'P5', name: 'Projet' },
			mode,
			periodLabel: '2026',
			sections: [],
			grandTotal: '0',
		}));
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
		return r;
	}
	const exportsActifs = (r: R) =>
		['project-report-export-pdf', 'project-report-export-csv'].map((id) => !(r.getByTestId(id) as HTMLButtonElement).disabled);

	it('Story 74-5 (#1740) — « Hors exercice » en mode Exercice : rapport retiré, message, aucune requête, exports désactivés', async () => {
		const r = await rapportAnalytique();
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await r.findByTestId('project-expenses-view');
		expect(exportsActifs(r)).toEqual([true, true]);
		// Mutation : `menu.kind !== 'fy'` remplacé par `menu.kind === 'multiple'` dans `hiddenByMenu` → rouge.
		await fireEvent.input(du(r), { target: { value: '2024-01-01' } });
		await fireEvent.input(au(r), { target: { value: '2024-06-30' } });
		await fireEvent.focusOut(au(r), { relatedTarget: null });
		await tick();
		expect(r.queryByTestId('project-expenses-view')).toBeNull();
		expect(r.getByTestId('report-needs-one-fy')).toBeTruthy();
		expect(appels(m.getProjectExpenses)).toBe(1);
		expect(exportsActifs(r)).toEqual([false, false]);
	});

	it('Story 74-5 (#1740) — mode Cumulé, dates des champs dans deux exercices : rien n’est retiré, exports actifs', async () => {
		const r = await rapportAnalytique('cumulative');
		// les dates dans deux exercices, saisies en mode Exercice (menu « Plusieurs »)…
		await fireEvent.input(du(r), { target: { value: '2025-06-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: null });
		await tick();
		expect(r.getByTestId('report-needs-one-fy')).toBeTruthy();
		// …puis le mode Cumulé, qui masque menu et dates, et Générer.
		await fireEvent.change(r.getByTestId('project-report-mode'), { target: { value: 'cumulative' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		// Mutation : la condition `projectMode === 'fiscal_year'` retirée de `hiddenByMenu` → rouge.
		await r.findByTestId('project-expenses-view');
		expect(r.queryByTestId('report-needs-one-fy')).toBeNull();
		expect(exportsActifs(r)).toEqual([true, true]);
		expect((m.getProjectExpenses.mock.calls.at(-1) as unknown[])[0]).toMatchObject({ mode: 'cumulative' });
	});

	// Story 74-5 (#1733) — ce test ne tue PAS « `fiscalYearChanged` périme toujours » (`applyUrl` pose la période
	// AVANT de lancer sa demande : rien n'est en vol à ce moment) ; il tue « P17 rétabli » — un vidage par un
	// `$effect` sur l'exercice, donc APRÈS la demande de l'adresse —, la régression que l'AC-9 visait (relevé
	// le 2026-12-03 : rouge sous cette mutation).
	it('AC-9 — une adresse d’un autre exercice : la demande qu’elle lance n’est pas périmée par le changement d’exercice', async () => {
		const r = await monter('/reports');
		naviguer('/reports?tab=balance-sheet&fy=1&from=2025-01-01&to=2025-12-31');
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(2);
		expect(r.getByTestId('report-period-heading').textContent).toContain('Exercice 2025');
	});
});

describe('X1 de la 46-2 rejoué avec une adresse qui suit goto (AC-6)', () => {
	it('niveau changé sur le Bilan, chargement du Compte de résultat, retour sur le Bilan : redemandé à la fin', async () => {
		const groupe = (q: ReportQuery, p?: Record<string, unknown>) => ({
			...bilan(q),
			...(p
				? {
						grouping: { ...p, maxDepth: 2 },
						groupedRows: {
							assets: [{ kind: 'group', depth: 1, accountId: 90, accountNumber: '10', accountName: 'Actifs', balance: '100', open: true }],
							liabilities: [],
							equity: [],
						},
					}
				: {}),
		});
		m.getBalanceSheet.mockImplementation(async (q: ReportQuery, p?: Record<string, unknown>) => groupe(q, p));
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		const finirResultat = suspendre(m.getIncomeStatement, resultat);
		let finirRedemande!: () => void;
		m.getBalanceSheet.mockImplementationOnce(
			(q: ReportQuery, p?: Record<string, unknown>) => new Promise((res) => (finirRedemande = () => res(groupe(q, p)))),
		);
		await fireEvent.change(r.getByTestId('grouping-level'), { target: { value: '1' } });
		expect(appels(m.getBalanceSheet)).toBe(2);
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		finirRedemande(); // périmée par le chargement du compte de résultat
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		const avant = appels(m.getBalanceSheet);
		finirResultat();
		await pause();
		// la règle de la 46-2 redemande le bilan à la fin de l'autre chargement, sans passer à vide
		expect(appels(m.getBalanceSheet)).toBe(avant + 1);
		expect(m.getBalanceSheet.mock.calls.at(-1)?.[1]).toMatchObject({ detailLevel: 1 });
		expect(rechercheCourante()).toBe(URL_BILAN_26 + '&view=grouped&level=1&subtotals=header'); // 55-1b : la réponse écrit la clé affichée
	});
});

// =====================================================================================
// Story 55-1b (D4) — la présentation des rapports groupés dans l'URL : lue à l'arrivée et à chaque
// navigation (l'URL prime sur la mémoire), écrite par la seule réponse affichée (écho compris).
// =====================================================================================

// =====================================================================================================
// Story 74-5 (#1733) — les critères de la 55-1a restés sans test : AC-8 (a), le « 0 `goto` » au Retour
// (AC-7), le lien du menu et le rapport analytique vidé par une adresse (AC-9). Chaque test nomme sa mutation.
// =====================================================================================================
describe('Story 74-5 (#1733) — navigation par l’adresse, critères de la 55-1a', () => {
	/** Un compte de résultat dont la ligne de produit porte `nom` : deux réponses se distinguent à l'écran. */
	const resultatNomme = (nom: string) => (q: ReportQuery): IncomeStatementDto => ({
		...resultat(q),
		revenues: [{ accountId: 30, accountNumber: '3000', accountName: nom, accountType: 'Revenue', active: true, balance: '10', role: null }],
		totalRevenues: '10',
		netResult: '10',
	}) as IncomeStatementDto;

	it('AC-8 (a), lu après D16 — CR en vol, clic Balance, clic CR : la seconde réponse s’affiche, la première, arrivée après, ne la remplace pas', async () => {
		// L'AC-8 (a) de la 55-1a (« sa réponse s'affiche », sans seconde requête) est caduc depuis D16 : le clic
		// sur la Balance la CHARGE, ce qui périme la demande du Compte de résultat (la dernière demande
		// l'emporte, AC-21), et le retour au Compte de résultat le redemande. Relevé le 2026-12-03.
		// Mutation : la garde `mySeq === genSeq` de la branche du Compte de résultat retirée → rouge.
		const r = await monter('/reports');
		const finirPremier = suspendre(m.getIncomeStatement, resultatNomme('Ventes de la première demande'));
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await tick();
		expect(appels(m.getIncomeStatement)).toBe(1); // en vol
		m.getTrialBalance.mockImplementationOnce(async (q: ReportQuery) => ({
			period: { fiscalYearId: q.fiscalYearId, startDate: q.periodStart!, endDate: q.periodEnd! },
			rows: [],
			totalDebit: '0',
			totalCredit: '0',
			balanced: true,
			retainedEarnings: '0',
			openingBalanced: true,
		}));
		await fireEvent.click(onglet(r, 'Balance des comptes'));
		await tick();
		expect(appels(m.getTrialBalance)).toBe(1); // D16 : le clic charge l'onglet
		m.getIncomeStatement.mockImplementationOnce(async (q: ReportQuery) => resultatNomme('Ventes de la seconde demande')(q));
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		expect(appels(m.getIncomeStatement)).toBe(2);
		expect(onglet(r, 'Compte de résultat').getAttribute('aria-selected')).toBe('true');
		expect(r.getByText('Ventes de la seconde demande')).toBeTruthy();
		finirPremier(); // la première réponse, périmée, arrive après
		await pause();
		expect(r.getByText('Ventes de la seconde demande')).toBeTruthy();
		expect(r.queryByText('Ventes de la première demande')).toBeNull();
	});

	it('AC-7 — Retour et Suivant vers des rapports affichés : 0 requête, 0 `goto`', async () => {
		// Mutation : la garde d'égalité de `writeUrl` (`page.url.search === search`) retirée → rouge.
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		const bilans = appels(m.getBalanceSheet);
		const resultats = appels(m.getIncomeStatement);
		m.goto.mockClear();
		retour();
		await tick();
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		suivant();
		await tick();
		await pause();
		expect(onglet(r, 'Compte de résultat').getAttribute('aria-selected')).toBe('true');
		expect(m.goto).not.toHaveBeenCalled();
		expect(appels(m.getBalanceSheet)).toBe(bilans);
		expect(appels(m.getIncomeStatement)).toBe(resultats);
	});

	it('AC-7 — Suivant vers une adresse dont la demande est EN VOL : 0 requête de plus, 0 `goto`, puis sa réponse', async () => {
		const r = await monter('/reports');
		const finir = suspendre(m.getIncomeStatement, resultatNomme('Ventes en vol'));
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await tick();
		retour(); // le Bilan, repris de la mémoire ; le Compte de résultat reste en vol
		await tick();
		await pause();
		m.goto.mockClear();
		suivant(); // l'adresse du Compte de résultat, dont la demande est en vol
		await tick();
		await pause();
		expect(appels(m.getIncomeStatement)).toBe(1);
		expect(m.goto).not.toHaveBeenCalled();
		finir();
		await pause();
		expect(r.getByText('Ventes en vol')).toBeTruthy();
		expect(m.goto).not.toHaveBeenCalled();
	});

	it('AC-9 — le lien du menu Rapports cliqué depuis la page : le Bilan, sans requête, adresse normalisée', async () => {
		// Mutation : l'onglet par défaut d'une adresse sans `tab` qui n'est plus le Bilan → rouge.
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		const bilans = appels(m.getBalanceSheet);
		naviguer('/reports'); // le <a href="/reports"> du menu latéral
		await tick();
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		expect(r.getByText('Caisse')).toBeTruthy();
		expect(appels(m.getBalanceSheet)).toBe(bilans);
		expect(rechercheCourante()).toBe(URL_BILAN_26_P);
	});

	it('AC-9 — une adresse d’un autre exercice vide le rapport par compte analytique ; son compte et son mode restent', async () => {
		// Mutation : `fiscalYearChanged` qui ne vide plus `projectExpenses` → rouge.
		m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
		m.getProjectExpenses.mockImplementation(async () => ({
			reportType: 'project-expenses',
			project: { id: 5, code: 'P5', name: 'Projet' },
			mode: 'fiscal_year',
			periodLabel: '2026',
			sections: [],
			grandTotal: '0',
		}));
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await r.findByTestId('project-expenses-view');
		// l'adresse d'un bilan 2025 (lien collé, Retour…) : l'exercice change par l'adresse
		naviguer('/reports?tab=balance-sheet&fy=1&from=2025-01-01&to=2025-12-31');
		await tick();
		await pause();
		expect(r.getByTestId('report-period-heading').textContent).toContain('Exercice 2025');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await pause();
		expect(r.queryByTestId('project-expenses-view')).toBeNull();
		expect((r.getByTestId('project-report-export-csv') as HTMLButtonElement).disabled).toBe(true);
		expect((r.getByTestId('project-report-project') as HTMLSelectElement).value).toBe('5');
		expect((r.getByTestId('project-report-mode') as HTMLSelectElement).value).toBe('fiscal_year');
		expect(appels(m.getProjectExpenses)).toBe(1);
	});
});

describe('la présentation dans l’URL (Story 55-1b)', () => {
	const CLE_MEMOIRE = 'kesh-report-grouping:7:balance-sheet';
	/** Un bilan groupé : l'écho de l'API rend les paramètres reçus, le groupe 77 « disparu du plan » en moins. */
	const groupe = (q: ReportQuery, p?: Record<string, unknown>) => ({
		...bilan(q),
		...(p
			? {
					grouping: {
						...p,
						open: ((p.open as number[]) ?? []).filter((id) => id !== 77),
						closed: ((p.closed as number[]) ?? []).filter((id) => id !== 77),
						maxDepth: 5,
					},
					groupedRows: {
						assets: [{ kind: 'group', depth: 1, accountId: 90, accountNumber: '10', accountName: 'Actifs', balance: '100', open: true }],
						liabilities: [],
						equity: [],
					},
				}
			: {}),
	});
	const niveau = (r: R) => r.getByTestId('grouping-level') as HTMLSelectElement;
	const changerNiveau = (r: R, v: string) => fireEvent.change(niveau(r), { target: { value: v } });
	/** Les paramètres de regroupement de la dernière demande du bilan. */
	const dernierBilan = () => m.getBalanceSheet.mock.calls.at(-1)?.[1];
	/** Une redemande du bilan suspendue. */
	function bilanSuspendu() {
		let finir!: () => void;
		m.getBalanceSheet.mockImplementationOnce(
			(q: ReportQuery, p?: Record<string, unknown>) => new Promise((res) => (finir = () => res(groupe(q, p)))),
		);
		return () => finir();
	}
	const memoire = () => JSON.parse(localStorage.getItem(CLE_MEMOIRE) ?? 'null');
	const avec = (pres: string) => `${URL_BILAN_26}${pres}`;
	const L2 = '&view=grouped&level=2&subtotals=header';
	const L3 = '&view=grouped&level=3&subtotals=header';

	beforeEach(() => {
		m.getBalanceSheet.mockImplementation(async (q: ReportQuery, p?: Record<string, unknown>) => groupe(q, p));
	});

	it('AC-1, AC-2 — une adresse avec présentation l’emporte sur la mémoire, qui la prend ensuite', async () => {
		localStorage.setItem(CLE_MEMOIRE, JSON.stringify({ shown: true, detailLevel: 2, subtotalPosition: 'header', open: [], closed: [] }));
		const r = await monter(`/reports?${avec('&view=grouped&level=3&subtotals=footer&open=10')}`);
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(dernierBilan()).toEqual({ detailLevel: 3, subtotalPosition: 'footer', open: [10], closed: [] });
		expect(niveau(r).value).toBe('3');
		expect((r.getByTestId('grouping-position') as HTMLSelectElement).value).toBe('footer');
		expect(memoire()).toMatchObject({ detailLevel: 3, subtotalPosition: 'footer', open: [10] });
		expect(m.goto).not.toHaveBeenCalled(); // canonique, la réponse égale l'adresse
	});

	it('AC-3 — adresse complète sans présentation : la vue des contrôles (mémoire), 1 requête, 1 goto', async () => {
		localStorage.setItem(CLE_MEMOIRE, JSON.stringify({ shown: true, detailLevel: 2, subtotalPosition: 'header', open: [], closed: [] }));
		// Story 74-5 (#1735) — les `goto` comptés PAR MOMENT : la réponse est suspendue. Relevé du 2026-12-03 :
		// le `goto` part à la NORMALISATION de l'adresse (avant la réponse, `applyUrl` → `writeUrl(urlForTab)`,
		// la présentation des contrôles étant celle de la demande), aucun à la réponse (la clé affichée égale
		// alors l'adresse). L'AC-3 de la 55-1b écrivait « 1 `goto` à la réponse » : écart de rédaction, le
		// comportement (adresse canonique dès l'arrivée, sans second `goto`) est celui que ce test fixe.
		const finir = bilanSuspendu();
		await monter(`/reports?${URL_BILAN_26}`);
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(dernierBilan()).toMatchObject({ detailLevel: 2 });
		expect(m.goto).toHaveBeenCalledTimes(1); // normalisation, avant la réponse
		expect(rechercheCourante()).toBe(avec(L2));
		finir();
		await pause();
		expect(m.goto).toHaveBeenCalledTimes(1); // aucun à la réponse
		expect(rechercheCourante()).toBe(avec(L2));
	});

	it('AC-3 — bilan gardé par la page avec cette vue : 0 requête, 1 goto', async () => {
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		m.goto.mockClear();
		const avant = appels(m.getBalanceSheet);
		naviguer(`/reports?${URL_BILAN_26}`); // un lien sans présentation
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant);
		expect(m.goto).toHaveBeenCalledTimes(1);
		expect(rechercheCourante()).toBe(URL_BILAN_26_P);
	});

	it('AC-4, AC-6 — Retour vers une autre présentation : le Bilan au niveau 2, contrôles au niveau 2', async () => {
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		await changerNiveau(r, '2');
		await pause();
		expect(rechercheCourante()).toBe(avec(L2)); // la réponse a écrit la présentation
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		expect(rechercheCourante()).toBe(avec(L2)); // le clic empile la clé affichée
		await changerNiveau(r, '3');
		await pause();
		expect(rechercheCourante()).toBe(avec(L3));
		const avant = appels(m.getBalanceSheet);
		retour();
		await tick();
		await pause();
		retour();
		await tick();
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		expect(niveau(r).value).toBe('2');
		expect(appels(m.getBalanceSheet)).toBe(avant + 1);
		expect(dernierBilan()).toMatchObject({ detailLevel: 2 });
		expect(rechercheCourante()).toBe(avec(L2));
	});

	it('AC-6 — un geste de présentation n’écrit pas l’URL : 0 goto avant la réponse, 1 à la réponse, 2 écritures en mémoire', async () => {
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		m.goto.mockClear();
		const ecrire = vi.spyOn(Storage.prototype, 'setItem');
		const finir = bilanSuspendu();
		await changerNiveau(r, '2');
		await tick();
		expect(m.goto).not.toHaveBeenCalled();
		expect(appels(m.getBalanceSheet)).toBe(2);
		finir();
		await pause();
		expect(m.goto).toHaveBeenCalledTimes(1);
		expect(m.goto.mock.calls[0][1]).toMatchObject({ replaceState: true });
		expect(rechercheCourante()).toBe(avec(L2));
		expect(ecrire.mock.calls.filter((c) => c[0] === CLE_MEMOIRE)).toHaveLength(2);
		ecrire.mockRestore();
	});

	it('AC-6 — sans rapport affiché ni chargement : un geste de présentation ne fait rien (0 goto, 0 requête)', async () => {
		m.getBalanceSheet.mockImplementationOnce(async () => {
			throw new Error('réseau');
		});
		const r = await monter('/reports');
		m.goto.mockClear();
		await changerNiveau(r, 'all');
		await fireEvent.click(r.getByTestId('grouping-shown'));
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(m.goto).not.toHaveBeenCalled();
	});

	it('AC-5 — X1 par Retour : la vue de l’entrée, 0 requête, l’autre chargement n’est pas interrompu', async () => {
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		const finirResultat = suspendre(m.getIncomeStatement, resultat);
		bilanSuspendu();
		await changerNiveau(r, '2'); // redemande en vol
		await fireEvent.click(onglet(r, 'Compte de résultat')); // la périme
		const avant = appels(m.getBalanceSheet);
		retour(); // vers le Bilan tel qu'affiché
		await tick();
		await pause();
		expect(niveau(r).value).toBe('all');
		expect(appels(m.getBalanceSheet)).toBe(avant);
		finirResultat();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant); // la règle de la 46-2 ne redemande rien : accord
		// le compte de résultat a bien été accepté : revenir dessus ne le redemande pas
		const avantResultat = appels(m.getIncomeStatement);
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		expect(appels(m.getIncomeStatement)).toBe(avantResultat);
	});

	it('V5-5 (a) — clic, contrôles différents de l’affiché, rien en vol : 1 requête, 2 goto (clé affichée, puis réponse)', async () => {
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		bilanSuspendu();
		await changerNiveau(r, '2');
		await fireEvent.click(onglet(r, 'Compte de résultat')); // périme la redemande
		await pause();
		m.goto.mockClear();
		const avant = appels(m.getBalanceSheet);
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant + 1);
		expect(dernierBilan()).toMatchObject({ detailLevel: 2 });
		expect(m.goto).toHaveBeenCalledTimes(2);
		expect(m.goto.mock.calls[0][0]).toBe(`?${URL_BILAN_26_P}`);
		expect(m.goto.mock.calls[0][1]).toMatchObject({ replaceState: false });
		expect(rechercheCourante()).toBe(avec(L2));
	});

	it('flèches du clavier comme le clic : la clé affichée, présentation comprise, en remplaçant', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		const longueur = historique.entrees.length;
		await fireEvent.keyDown(onglet(r, 'Compte de résultat'), { key: 'ArrowLeft' });
		await pause();
		expect(rechercheCourante()).toBe(avec(L2));
		expect(historique.entrees).toHaveLength(longueur);
	});

	it('AC-7 — écho : un groupe disparu sort de l’URL et de la mémoire ; Retour puis Suivant : 0 requête', async () => {
		const r = await monter(`/reports?${avec('&view=grouped&level=2&subtotals=header&open=10%2C77')}`);
		expect(dernierBilan()).toMatchObject({ open: [10, 77] });
		expect(rechercheCourante()).toBe(avec('&view=grouped&level=2&subtotals=header&open=10'));
		expect(memoire()).toMatchObject({ open: [10] });
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		const avant = appels(m.getBalanceSheet);
		retour();
		await tick();
		await pause();
		suivant();
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant);
	});

	it.each([
		['&level=0', PRES],
		['&level=21', PRES],
		['&level=03', PRES],
		['&level=3.0', PRES],
		['&level=%2B3', PRES],
		['&level=ALL', PRES],
		['&open=1,a', PRES],
		['&open=1,,2', PRES],
		['&open=99999999999999999999', PRES],
		['&closed=x', PRES],
		['&view=xyz', PRES],
		['&open=', PRES],
		['&open=5&closed=5', PRES],
		['&view=flat&level=3', '&view=flat'],
	])('AC-8 — %s : ignoré, adresse normalisée, rien d’invalide envoyé', async (pres, attendu) => {
		await monter(`/reports?${URL_BILAN_26}${pres}`);
		expect(appels(m.getBalanceSheet)).toBe(1);
		expect(dernierBilan()).toEqual(
			attendu === '&view=flat' ? undefined : { detailLevel: 'all', subtotalPosition: 'header', open: [], closed: [] },
		);
		expect(rechercheCourante()).toBe(URL_BILAN_26 + attendu);
		expect(historique.entrees).toHaveLength(1);
	});

	it('AC-8 — 501 identifiants : la liste est ignorée', async () => {
		const ids = Array.from({ length: 501 }, (_, i) => i + 1).join(',');
		await monter(`/reports?${URL_BILAN_26}&open=${ids}`);
		expect(dernierBilan()).toMatchObject({ open: [] });
		expect(rechercheCourante()).toBe(URL_BILAN_26_P);
	});

	it('AC-8 — un paramètre invalide seul laisse la vue des contrôles (mémoire)', async () => {
		localStorage.setItem(CLE_MEMOIRE, JSON.stringify({ shown: true, detailLevel: 2, subtotalPosition: 'header', open: [], closed: [] }));
		await monter(`/reports?${URL_BILAN_26}&level=0&open=5&closed=5`);
		expect(dernierBilan()).toMatchObject({ detailLevel: 2 });
		expect(rechercheCourante()).toBe(avec(L2));
	});

	it('C-55-1b-4 — une adresse incomplète ne lit pas sa présentation : le rapport des champs, vue des contrôles', async () => {
		const r = await monter('/reports?tab=balance-sheet&level=3');
		expect(dernierBilan()).toMatchObject({ detailLevel: 'all' });
		expect(niveau(r).value).toBe('all');
		expect(rechercheCourante()).toBe(URL_BILAN_26_P);
	});

	it('AC-9 — view=flat sur des contrôles au niveau 2 : à plat, puis « hiérarchie montrée » rend le niveau 2', async () => {
		localStorage.setItem(CLE_MEMOIRE, JSON.stringify({ shown: true, detailLevel: 2, subtotalPosition: 'footer', open: [], closed: [] }));
		const r = await monter(`/reports?${avec('&view=flat')}`);
		expect(dernierBilan()).toBeUndefined();
		expect((r.getByTestId('grouping-shown') as HTMLInputElement).checked).toBe(false);
		expect(rechercheCourante()).toBe(avec('&view=flat'));
		await fireEvent.click(r.getByTestId('grouping-shown'));
		await pause();
		expect(dernierBilan()).toEqual({ detailLevel: 2, subtotalPosition: 'footer', open: [], closed: [] });
		expect(rechercheCourante()).toBe(avec('&view=grouped&level=2&subtotals=footer'));
	});

	it('AC-10 — Retour deux fois pendant une redemande de l’onglet : 0 requête, redemande périmée, écran et contrôles au niveau 2', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		const finir = bilanSuspendu();
		await changerNiveau(r, '3');
		const avant = appels(m.getBalanceSheet);
		retour();
		await tick();
		await pause();
		retour();
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant);
		expect(niveau(r).value).toBe('2');
		finir(); // périmée : ni affichée, ni écrite
		await pause();
		expect(rechercheCourante()).toBe(avec(L2));
		expect(r.getByRole('tabpanel').getAttribute('aria-busy')).toBe('false');
		expect(memoire()).toMatchObject({ detailLevel: 2 });
	});

	it('AC-10 — de même avec une autre période en vol (dates changées et quittées), Retour deux fois : 0 requête', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		const finir = bilanSuspendu();
		await fireEvent.input(du(r), { target: { value: '2026-04-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: null });
		const avant = appels(m.getBalanceSheet);
		retour();
		await tick();
		await pause();
		expect(onglet(r, 'Compte de résultat').getAttribute('aria-selected')).toBe('true');
		retour();
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant);
		finir();
		await pause();
		expect(r.getByTestId('report-period-heading').textContent).toContain('Exercice 2026 — du 01.01.2026 au 31.12.2026');
		expect(rechercheCourante()).toBe(avec(L2));
	});

	it('AC-10 — une adresse égale à la clé en vol : 0 requête ; la réponse égale l’adresse', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		const finir = bilanSuspendu();
		await changerNiveau(r, '3');
		const avant = appels(m.getBalanceSheet);
		naviguer(`/reports?${avec(L3)}`);
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant);
		m.goto.mockClear();
		finir();
		await pause();
		expect(m.goto).not.toHaveBeenCalled();
		expect(rechercheCourante()).toBe(avec(L3));
	});

	it('V6-2 — une troisième clé pendant une redemande de l’onglet : 1 requête, la redemande ancienne ne s’affiche pas', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		const finir = bilanSuspendu();
		await changerNiveau(r, '3');
		const avant = appels(m.getBalanceSheet);
		naviguer(`/reports?${avec('&view=grouped&level=4&subtotals=header')}`);
		await tick();
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(avant + 1);
		expect(dernierBilan()).toMatchObject({ detailLevel: 4 });
		finir(); // la redemande du niveau 3 répond après : périmée
		await pause();
		expect(niveau(r).value).toBe('4');
		expect(rechercheCourante()).toBe(avec('&view=grouped&level=4&subtotals=header'));
	});

	it('R-2 — Retour vers d’autres paramètres pendant une redemande : le rapport reste affiché, grisé, puis celui de l’adresse', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		bilanSuspendu();
		await changerNiveau(r, '3');
		const finirAutre = bilanSuspendu();
		naviguer('/reports?tab=balance-sheet&fy=2&from=2026-01-01&to=2026-06-30');
		await tick();
		expect(r.getByRole('tabpanel').getAttribute('aria-busy')).toBe('true');
		expect(r.getByTestId('report-content').className).toContain('opacity-60');
		finirAutre();
		await pause();
		expect(r.getByTestId('report-period-heading').textContent).toContain('30.06.2026');
		expect(rechercheCourante()).toBe('tab=balance-sheet&fy=2&from=2026-01-01&to=2026-06-30' + L3);
	});

	// Story 74-5 (#1735) — chaque variante isole la garde de `writeUrlAtResponse` : la navigation ne lance
	// AUCUNE requête, la redemande du Bilan n'est donc pas périmée et sa réponse est ACCEPTÉE ; seule la garde
	// empêche de réécrire l'adresse. Mutation : la garde retirée (`writeUrl(shown, true)` sans les deux `return`)
	// → les deux variantes rougissent. Avant, la variante « un autre onglet » chargeait le Compte de résultat,
	// qui périmait la redemande : elle passait par la péremption, non par la garde.
	it.each([
		['un autre onglet (en mémoire)', 'tab=income-statement&fy=2&from=2026-01-01&to=2026-12-31' + PRES],
		['des dates dans deux exercices', 'tab=balance-sheet&from=2025-06-01&to=2026-06-30'],
	])('R-1 — navigation vers %s pendant une redemande : la réponse, acceptée, ne réécrit pas l’adresse', async (_nom, cible) => {
		const r = await monter(`/reports?${avec(L2)}`);
		if (cible.startsWith('tab=income-statement')) {
			// le Compte de résultat affiché une fois (même présentation), puis retour au Bilan : il est en mémoire.
			await fireEvent.click(onglet(r, 'Compte de résultat'));
			await pause();
			await fireEvent.click(onglet(r, 'Bilan'));
			await pause();
		}
		const resultatsAvant = appels(m.getIncomeStatement);
		const finir = bilanSuspendu();
		await changerNiveau(r, '3');
		const bilansAvant = appels(m.getBalanceSheet);
		naviguer(`/reports?${cible}`);
		await tick();
		await pause();
		// la navigation n'a rien demandé : la redemande du Bilan n'est pas périmée
		expect(appels(m.getIncomeStatement)).toBe(resultatsAvant);
		expect(appels(m.getBalanceSheet)).toBe(bilansAvant);
		const ici = rechercheCourante();
		expect(reportPartDe(ici)).toBe(reportPartDe(cible));
		finir();
		await pause();
		expect(rechercheCourante()).toBe(ici);
		if (cible.startsWith('tab=income-statement')) {
			// la réponse a été ACCEPTÉE : le Bilan au niveau 3 revient sans requête
			await fireEvent.click(onglet(r, 'Bilan'));
			await pause();
			expect(appels(m.getBalanceSheet)).toBe(bilansAvant);
			expect(niveau(r).value).toBe('3');
		}
	});

	it('T0 — un contrôle changé pendant le rechargement d’une autre période : la période en vol est gardée', async () => {
		const r = await monter(`/reports?${avec(L2)}`);
		bilanSuspendu();
		await fireEvent.input(du(r), { target: { value: '2026-04-01' } });
		await fireEvent.focusOut(du(r), { relatedTarget: null });
		await changerNiveau(r, '3');
		await pause();
		expect(m.getBalanceSheet.mock.calls.at(-1)?.[0]).toMatchObject({ periodStart: '2026-04-01' });
		expect(dernierBilan()).toMatchObject({ detailLevel: 3 });
		expect(rechercheCourante()).toBe('tab=balance-sheet&fy=2&from=2026-04-01&to=2026-12-31' + L3);
	});

	it('AC-11 — export désactivé pendant un chargement lancé par Retour, puis la présentation de l’entrée', async () => {
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		await changerNiveau(r, '2');
		await pause();
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		await changerNiveau(r, '3');
		await pause();
		const exporter = () => r.getByRole('button', { name: 'Export CSV' }) as HTMLButtonElement;
		const finir = bilanSuspendu();
		retour();
		await tick();
		retour(); // vers l'entrée du niveau 2 : redemandée
		await tick();
		await pause();
		expect(exporter().disabled).toBe(true);
		finir();
		await pause();
		expect(exporter().disabled).toBe(false);
		await fireEvent.click(exporter());
		await waitFor(() => expect(m.downloadReport).toHaveBeenCalledTimes(1));
		expect((m.downloadReport.mock.calls[0] as unknown[])[4]).toMatchObject({ detailLevel: 2 });
	});

	it('stockage refusé, puis Retour vers une entrée sans présentation : les contrôles ne changent pas', async () => {
		const refus = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
			throw new Error('refusé');
		});
		const r = await monter('/reports');
		await r.findByTestId('grouped-group-10');
		await changerNiveau(r, '2');
		await pause();
		await fireEvent.click(onglet(r, 'Compte de résultat'));
		await pause();
		naviguer(`/reports?${URL_BILAN_26}`);
		await tick();
		await pause();
		expect(niveau(r).value).toBe('2');
		expect(rechercheCourante()).toBe(avec(L2));
		refus.mockRestore();
	});
});

/** La partie « rapport » d'une recherche (sans la présentation), pour les tests de la garde R-1. */
function reportPartDe(s: string): string {
	const qs = new URLSearchParams(s);
	for (const n of ['view', 'level', 'subtotals', 'open', 'closed']) qs.delete(n);
	return qs.toString();
}

// =====================================================================================================
// Story 56-1 (D2, D11) — l'écriture surlignée dans l'adresse du grand livre : deux clés (URL et requête),
// la fenêtre autour de l'écriture (`focusEntryId`), le surlignage lié au rapport affiché, le chargement de
// 250 lignes de plus. ⚠️ Chaque test nomme la mutation qu'il attrape.
// =====================================================================================================

describe('56-1 — écriture surlignée et fenêtre du grand livre', () => {
	const BASE = 'tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31';

	/** Un grand livre d'un compte : `n` lignes de l'écriture `firstEntry` et suivantes, au décalage `offset`. */
	function livreCompte(
		q: { from: string; to: string; offset?: number; limit?: number },
		opts: { lineCount?: number; offset?: number; first?: number; n?: number } = {},
	): GeneralLedgerDto {
		const offset = opts.offset ?? q.offset ?? 0;
		const n = opts.n ?? q.limit ?? 3;
		const first = opts.first ?? offset + 1;
		const lines = Array.from({ length: n }, (_, i) => ({
			lineId: first + i,
			entryId: first + i,
			entryDate: '2026-02-01',
			fiscalYearId: 2,
			fiscalYearName: 'Exercice 2026',
			entryNumber: first + i,
			journal: 'OD',
			description: `Écriture ${first + i}`,
			counterpart: ['6000'],
			debit: '1.00',
			credit: '0.00',
			runningBalance: String(first + i),
			letteringCode: null,
		}));
		return {
			period: { from: q.from, to: q.to },
			sections: [
				{
					accountId: 5,
					accountNumber: '1020',
					accountName: 'Banque',
					accountType: 'Asset',
					active: true,
					balanceSide: 'debit',
					opening: '0.00',
					lines,
					totalDebit: '0.00',
					totalCredit: '0.00',
					closing: '0.00',
					unnaturalBalance: false,
					fiscalYearBreaks: [],
					lineCount: opts.lineCount ?? n,
					offset,
				},
			],
		} as GeneralLedgerDto;
	}

	beforeEach(() => {
		m.getGeneralLedger.mockImplementation(async (q: { from: string; to: string }) => livreCompte(q));
	});

	it('AC-2, AC-11 — deux adresses qui ne diffèrent que par une écriture CHARGÉE : une seule requête', async () => {
		const r = await monter(`/reports?${BASE}&entryId=2`);
		expect(appels(m.getGeneralLedger)).toBe(1);
		naviguer(`/reports?${BASE}&entryId=3`);
		await tick();
		await pause();
		// Mutation : `entryId` dans la clé de requête → deux requêtes, rouge.
		expect(appels(m.getGeneralLedger)).toBe(1);
		expect(r.getAllByTestId('ledger-line-highlighted')[0].textContent).toContain('Écriture 3');
	});

	it('AC-11 — une écriture hors des lignes chargées : une requête, avec `focusEntryId`', async () => {
		await monter(`/reports?${BASE}&entryId=2`);
		expect(m.getGeneralLedger.mock.calls[0][0].focusEntryId).toBe(2);
		naviguer(`/reports?${BASE}&entryId=900`);
		await tick();
		await pause();
		expect(appels(m.getGeneralLedger)).toBe(2);
		expect(m.getGeneralLedger.mock.calls[1][0]).toMatchObject({ accountIds: [5], focusEntryId: 900 });
	});

	it('AC-2 — après la réponse d’une arrivée, l’adresse garde `entryId` et `goto` n’est pas appelé', async () => {
		await monter(`/reports?${BASE}&entryId=2`);
		expect(rechercheCourante()).toBe(`${BASE}&entryId=2`);
		// Mutation : une réponse du grand livre qui réécrit l'adresse → `goto` appelé, rouge.
		expect(m.goto).not.toHaveBeenCalled();
	});

	it('AC-1 — `entryId` sans compte est retiré à la normalisation', async () => {
		await monter('/reports?tab=general-ledger&from=2026-01-01&to=2026-12-31&entryId=2');
		expect(rechercheCourante()).not.toContain('entryId');
	});

	it('AC-2, AC-4 — un geste qui écrit une adresse sans `entryId` retire le surlignage', async () => {
		const r = await monter(`/reports?${BASE}&entryId=2`);
		expect(r.getAllByTestId('ledger-line-highlighted').length).toBeGreaterThan(0);
		await fireEvent.click(r.getByTestId('ledger-include-zero'));
		await tick();
		await pause();
		expect(rechercheCourante()).not.toContain('entryId');
		expect(r.queryAllByTestId('ledger-line-highlighted')).toHaveLength(0);
	});

	it('AC-4 — après une requête en échec, le rapport précédent reste, sans surlignage', async () => {
		const r = await monter(`/reports?${BASE}&entryId=2`);
		m.getGeneralLedger.mockImplementationOnce(async () => {
			throw new Error('panne');
		});
		naviguer('/reports?tab=general-ledger&accountId=5&from=2026-01-01&to=2026-06-30&entryId=2');
		await tick();
		await pause();
		// Mutation : passer `entryId` sans comparer les clés → la ligne reste surlignée, rouge.
		expect(r.queryAllByTestId('ledger-line-highlighted')).toHaveLength(0);
	});

	it('AC-4, AC-11 — même clé, écriture hors des lignes chargées, requête `focusEntryId` en échec : pas d’avis « absente »', async () => {
		const r = await monter(`/reports?${BASE}&entryId=2`);
		m.getGeneralLedger.mockImplementationOnce(async () => {
			throw new Error('panne');
		});
		naviguer(`/reports?${BASE}&entryId=900`);
		await tick();
		await pause();
		expect(m.getGeneralLedger.mock.calls[1][0]).toMatchObject({ focusEntryId: 900 });
		expect(r.getByRole('alert')).toBeTruthy();
		// Revue de code P1, R1-1. Mutation : dire « absente » d'un rapport de même clé qui n'a pas été
		// demandé autour de l'écriture (la seule égalité des clés) → l'avis paraît, rouge.
		expect(r.queryByTestId('ledger-entry-not-shown')).toBeNull();
		expect(r.queryAllByTestId('ledger-line-highlighted')).toHaveLength(0);
	});

	it('AC-6, AC-11 — une écriture absente du compte, déjà cherchée : la même adresse ne redemande rien', async () => {
		const r = await monter(`/reports?${BASE}&entryId=900`);
		expect(appels(m.getGeneralLedger)).toBe(1);
		expect(r.getByTestId('ledger-entry-not-shown')).toBeTruthy();
		naviguer(`/reports?${BASE}`);
		await tick();
		await pause();
		naviguer(`/reports?${BASE}&entryId=900`);
		await tick();
		await pause();
		// Revue de code P1, R1-4. Mutation : ne pas retenir l'écriture de la requête affichée → le même
		// grand livre est redemandé avec `focusEntryId` (que le serveur ignore), deux requêtes, rouge.
		expect(appels(m.getGeneralLedger)).toBe(1);
		expect(r.getByTestId('ledger-entry-not-shown')).toBeTruthy();
	});

	it('AC-12 — « Charger les précédentes » : ce compte seul, `offset` et `limit` de la fenêtre, lignes ajoutées avant', async () => {
		m.getGeneralLedger.mockImplementationOnce(async (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 150, first: 151, n: 3, lineCount: 620 }),
		);
		const r = await monter(`/reports?${BASE}&entryId=152`);
		const bouton = r.getByTestId('ledger-load-previous-5');
		expect(bouton.textContent).toContain('Charger les 150 précédentes');
		m.getGeneralLedger.mockImplementationOnce(async (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 0, first: 1, n: 150, lineCount: 620 }),
		);
		await fireEvent.click(bouton);
		await tick();
		await pause();
		expect(m.getGeneralLedger.mock.calls[1][0]).toEqual({
			from: '2026-01-01',
			to: '2026-12-31',
			accountIds: [5],
			includeZero: false,
			offset: 0,
			limit: 150,
		});
		expect(r.queryByTestId('ledger-load-previous-5')).toBeNull();
		expect(r.getByTestId('ledger-window-range-5').textContent).toContain('Lignes 1 à 153 sur 620');
		// Charger plus ne change pas l'adresse.
		expect(rechercheCourante()).toBe(`${BASE}&entryId=152`);
	});

	it('AC-12 — une demande neuve de la page rend caduc un chargement en vol, sans message', async () => {
		m.getGeneralLedger.mockImplementationOnce(async (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 150, first: 151, n: 3, lineCount: 620 }),
		);
		const r = await monter(`/reports?${BASE}&entryId=152`);
		const liberer = suspendre(m.getGeneralLedger, (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 0, first: 1, n: 150, lineCount: 620 }),
		);
		await fireEvent.click(r.getByTestId('ledger-load-previous-5'));
		naviguer('/reports?tab=general-ledger&accountId=5&from=2026-01-01&to=2026-06-30');
		await tick();
		await pause();
		liberer();
		await pause();
		// Le rapport de la nouvelle adresse (3 lignes) n'a pas reçu les 150 lignes du chargement caduc.
		// Mutation : retirer les deux gardes (`mySeq !== genSeq`, `generalLedger !== shown`) → 153 lignes, rouge.
		expect(r.getByTestId('ledger-section-1020').querySelectorAll('tr[data-line-id]')).toHaveLength(3);
		expect(r.queryByRole('alert')).toBeNull();
	});

	// Story 119-5 (revue P1, L2) — le rapport grisé garde ses boutons « Charger » : leur échec, reçu pendant ou
	// après le rechargement, ne doit pas rester au-dessus du rapport neuf. Mutation : `!refreshing` retiré → rouge
	// au premier cas (le second est un témoin : `generalLedger !== shown`).
	it.each(['pendant', 'après'])('« Charger » cliqué sur le rapport grisé, son échec reçu %s le rechargement : aucun message', async (moment) => {
		m.getGeneralLedger.mockImplementationOnce(async (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 150, first: 151, n: 3, lineCount: 620 }),
		);
		const r = await monter(`/reports?${BASE}`);
		const recharger = suspendre(m.getGeneralLedger, (q: { from: string; to: string }) => livreCompte(q));
		naviguer('/reports?tab=general-ledger&accountId=5&from=2026-01-01&to=2026-06-30');
		await tick();
		await pause();
		expect(r.getByTestId('report-content').className).toContain('opacity-60');
		let echouer!: () => void;
		m.getGeneralLedger.mockImplementationOnce(() => new Promise((_res, rej) => (echouer = () => rej(new Error('panne')))));
		await fireEvent.click(r.getByTestId('ledger-load-previous-5'));
		expect(appels(m.getGeneralLedger)).toBe(3);
		for (const reponse of moment === 'pendant' ? [echouer, recharger] : [recharger, echouer]) {
			reponse();
			await pause();
		}
		expect(r.getByTestId('ledger-section-1020').querySelectorAll('tr[data-line-id]')).toHaveLength(3);
		expect(r.queryByTestId('ledger-load-previous-5')).toBeNull();
		expect(r.queryByRole('alert')).toBeNull();
	});

	// Réunion du lot 2 — l'échec reçu alors qu'un autre onglet, déjà chargé, est affiché : aucune demande neuve ne
	// l'a périmé. Mutation : `activeTab === 'general-ledger'` retiré → le message paraît au-dessus du bilan, rouge.
	it('« Charger » du grand livre, son échec reçu sur un autre onglet déjà chargé : aucun message', async () => {
		m.getGeneralLedger.mockImplementationOnce(async (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 150, first: 151, n: 3, lineCount: 620 }),
		);
		const r = await monter('/reports');
		naviguer(`/reports?${BASE}`);
		await tick();
		await pause();
		let echouer!: () => void;
		m.getGeneralLedger.mockImplementationOnce(() => new Promise((_res, rej) => (echouer = () => rej(new Error('panne')))));
		await fireEvent.click(r.getByTestId('ledger-load-previous-5'));
		const demandes = appels(m.getBalanceSheet);
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		expect(appels(m.getBalanceSheet)).toBe(demandes);
		echouer();
		await pause();
		expect(onglet(r, 'Bilan').getAttribute('aria-selected')).toBe('true');
		expect(r.queryByRole('alert')).toBeNull();
	});

	it('hors rechargement, l’échec de « Charger » se dit (contre-preuve)', async () => {
		m.getGeneralLedger.mockImplementationOnce(async (q: { from: string; to: string }) =>
			livreCompte(q, { offset: 150, first: 151, n: 3, lineCount: 620 }),
		);
		const r = await monter(`/reports?${BASE}`);
		m.getGeneralLedger.mockImplementationOnce(async () => {
			throw new Error('panne');
		});
		await fireEvent.click(r.getByTestId('ledger-load-previous-5'));
		await pause();
		expect(r.getByRole('alert')).toBeTruthy();
	});

	it('AC-13 — la phrase de l’impression, à côté de l’export PDF', async () => {
		const r = await monter(`/reports?${BASE}`);
		expect(r.getByTestId('ledger-print-note').textContent).toContain(
			'L’impression du navigateur'.replace('’', "'"),
		);
	});
});

// =====================================================================================================
// Story 56-5 (AC-10 Q1, AC-8) — la période passée aux dépenses par compte analytique est celle du rapport
// AFFICHÉ ; l'ouverture d'une pièce du Grand livre ne fait aucune requête. ⚠️ Chaque test nomme sa mutation.
// =====================================================================================================

describe('56-5 — la période de l’icône « Grand livre » des dépenses par compte analytique (Q1)', () => {
	const RAPPORT = {
		reportType: 'project-expenses',
		project: { id: 5, code: 'P5', name: 'Projet' },
		mode: 'fiscal_year',
		periodLabel: '2026',
		grandTotal: '10.00',
		sections: [
			{
				project: { id: 5, code: 'P5', name: 'Projet' },
				isRoot: true,
				subtotal: '10.00',
				rows: [{ accountId: 40, accountNumber: '4000', accountName: 'Charges', amount: '10.00', entries: [] }],
			},
		],
	};
	const icone = (r: R) => r.getByTestId('project-expenses-ledger-5-40');

	async function generer() {
		m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
		m.getProjectExpenses.mockImplementation(async () => RAPPORT);
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await waitFor(() => expect(r.queryByTestId('project-expenses-view')).not.toBeNull());
		return r;
	}

	it('la période envoyée pour le rapport affiché, non les champs modifiés depuis', async () => {
		const r = await generer();
		expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2026-01-01&to=2026-12-31');
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		await tick();
		// Mutation : `projectQuery()` vivant → l'icône suit le champ, rouge.
		expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2026-01-01&to=2026-12-31');
	});

	it('régénéré avec d’autres dates dans le même exercice : la période du nouveau rapport', async () => {
		const r = await generer();
		await fireEvent.input(du(r), { target: { value: '2026-02-01' } });
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await waitFor(() => expect(appels(m.getProjectExpenses)).toBe(2));
		await waitFor(() =>
			expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2026-02-01&to=2026-03-31'),
		);
	});

	// Revue de code P1 de la 56-5 (R1-11) — la période suit le rapport à travers un changement d'exercice et de mode.
	it('changement d’exercice : plus de rapport ni d’icône ; régénéré, la période du nouvel exercice (R1-11)', async () => {
		const r = await generer();
		expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2026-01-01&to=2026-12-31');
		await fireEvent.input(du(r), { target: { value: '2025-01-01' } });
		await fireEvent.input(au(r), { target: { value: '2025-12-31' } });
		await tick();
		// Mutation : le rapport gardé au changement d'exercice → l'icône sur l'ancienne période, rouge.
		expect(r.queryByTestId('project-expenses-ledger-5-40')).toBeNull();
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await waitFor(() =>
			expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2025-01-01&to=2025-12-31'),
		);
	});

	it('mode cumulé après un rapport sur une période : l’exercice courant, non l’ancienne période (R1-11)', async () => {
		(await import('$lib/features/reports/link-period')).resetLinkPeriodCache();
		// La période `{ today }` ne se résout que pour un utilisateur connecté.
		const { authState } = await import('$lib/app/stores/auth.svelte');
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		onTestFinished(async () => {
			await authState.logout();
		});
		const r = await generer();
		await fireEvent.input(du(r), { target: { value: '2026-02-01' } });
		await fireEvent.input(au(r), { target: { value: '2026-03-31' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await waitFor(() =>
			expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2026-02-01&to=2026-03-31'),
		);
		await fireEvent.change(r.getByTestId('project-report-mode'), { target: { value: 'cumulative' } });
		await tick();
		expect(r.queryByTestId('project-expenses-ledger-5-40')).toBeNull();
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await waitFor(() => expect(appels(m.getProjectExpenses)).toBe(3));
		// Mutation : la période gardée sans `periodStart` (mode cumulé) → `from=2026-02-01&to=2026-03-31`, rouge.
		await waitFor(() =>
			expect(icone(r).getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=40&from=2026-01-01&to=2026-12-31'),
		);
	});
});

describe('56-5 — ouvrir une pièce du Grand livre : un changement d’`entryId` seul, sans requête (AC-8, filet)', () => {
	const BASE = 'tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31';

	it('clic sur la pièce : l’adresse remplacée par la même avec `entryId`, aucune requête de plus, puis l’écriture', async () => {
		m.getGeneralLedger.mockImplementation(async (q: { from: string; to: string }) => ({
			period: { from: q.from, to: q.to },
			sections: [
				{
					accountId: 5,
					accountNumber: '1020',
					accountName: 'Banque',
					accountType: 'Asset',
					active: true,
					balanceSide: 'debit',
					opening: '0.00',
					lines: [1, 2, 3].map((n) => ({
						lineId: 100 + n,
						entryId: n,
						entryDate: '2026-02-01',
						fiscalYearId: 2,
						fiscalYearName: 'Exercice 2026',
						entryNumber: n,
						journal: 'OD',
						description: `Écriture ${n}`,
						counterpart: ['6000'],
						debit: '1.00',
						credit: '0.00',
						runningBalance: String(n),
						letteringCode: null,
					})),
					totalDebit: '0.00',
					totalCredit: '0.00',
					closing: '0.00',
					unnaturalBalance: false,
					fiscalYearBreaks: [],
					lineCount: 3,
					offset: 0,
				},
			],
		}));
		// La vue d'une écriture n'est pas une adresse des Rapports : la page la quitterait (démontée).
		const versEcriture = vi.fn();
		m.goto.mockImplementation((href: string, opts?: { replaceState?: boolean }) => {
			if (String(href).startsWith('/journal-entries/')) {
				versEcriture(href);
				return Promise.resolve();
			}
			naviguer(href, opts?.replaceState === true);
			return Promise.resolve();
		});
		const r = await monter(`/reports?${BASE}`);
		expect(appels(m.getGeneralLedger)).toBe(1);
		const avant = historique.entrees.length;
		await fireEvent.click(r.getByTestId('ledger-piece-link-102'));
		await waitFor(() => expect(versEcriture).toHaveBeenCalledWith('/journal-entries/2?lineId=102'));
		expect(rechercheCourante()).toBe(`${BASE}&entryId=2`);
		// Remplacement : aucune entrée d'historique de plus pour les Rapports.
		expect(historique.entrees.length).toBe(avant);
		// Mutation : `entryId` dans la clé de requête, ou une requête `focusEntryId` → deux requêtes, rouge.
		expect(appels(m.getGeneralLedger)).toBe(1);
		expect(r.getAllByTestId('ledger-line-highlighted')[0].textContent).toContain('Écriture 2');
	});
});

describe('Story 83-6 (AC-4) — l’ancienne adresse de l’onglet TVA mène au décompte', () => {
	it('/reports?tab=vat… : redirection vers /vat, sans paramètre, en remplaçant l’entrée ; aucun rapport demandé', async () => {
		// `goto('/vat')` quitte la page dans l'application : le simulacre ne réécrit pas l'adresse des Rapports.
		m.goto.mockImplementation(() => Promise.resolve());
		await monter('/reports?tab=vat&fy=2&from=2026-01-01&to=2026-12-31');
		expect(m.goto).toHaveBeenCalledTimes(1);
		expect(m.goto).toHaveBeenCalledWith('/vat', { replaceState: true });
		expect(appels(m.getBalanceSheet)).toBe(0);
		expect(appels(m.getIncomeStatement)).toBe(0);
	});

	it('/reports?tab=vat seul : la même redirection', async () => {
		m.goto.mockImplementation(() => Promise.resolve());
		await monter('/reports?tab=vat');
		expect(m.goto).toHaveBeenCalledWith('/vat', { replaceState: true });
		expect(appels(m.getBalanceSheet)).toBe(0);
	});

	it('une autre adresse des Rapports (tab=journals) est inchangée : aucune redirection', async () => {
		const r = await monter('/reports?tab=journals&fy=2&from=2026-01-01&to=2026-12-31');
		expect(m.goto.mock.calls.some((c) => c[0] === '/vat')).toBe(false);
		expect(onglet(r, 'Journaux').getAttribute('aria-selected')).toBe('true');
	});
});

describe('Story 119-5 (#1717) — l’échec d’un export ne s’affiche pas au-dessus d’un autre rapport', () => {
	const GENERIQUE = "Impossible d'exporter le rapport. Vérifiez votre connexion et réessayez.";

	/** Une branche d'export : l'adresse ou les gestes qui affichent le rapport, son bouton, sa requête. */
	const BRANCHES = [
		{
			nom: 'Bilan',
			mock: m.downloadReport,
			ouvrir: async () => monter('/reports'),
			bouton: (r: R) => r.getByRole('button', { name: 'Export CSV' }),
		},
		{
			nom: 'Grand livre',
			mock: m.downloadGeneralLedger,
			ouvrir: async () => monter('/reports?tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31'),
			bouton: (r: R) => r.getByTestId('ledger-export-csv'),
		},
		{
			nom: 'Dépenses par compte analytique',
			mock: m.downloadProjectReport,
			ouvrir: async () => {
				m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
				m.getProjectExpenses.mockImplementation(async () => ({
					reportType: 'project-expenses',
					project: { id: 5, code: 'P5', name: 'Projet' },
					mode: 'fiscal_year',
					periodLabel: '2026',
					sections: [],
					grandTotal: '0',
				}));
				const r = await monter('/reports');
				await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
				await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
				await fireEvent.click(r.getByTestId('project-report-generate'));
				await r.findByTestId('project-expenses-view');
				return r;
			},
			bouton: (r: R) => r.getByTestId('project-report-export-csv'),
		},
		{
			nom: 'Balance âgée',
			mock: m.downloadAgedReceivables,
			ouvrir: async () => monter('/reports?tab=aged-receivables'),
			bouton: (r: R) => r.getByTestId('aged-report-export-csv'),
		},
	];

	beforeEach(() => {
		// L'export de la balance âgée est réservé au Comptable et à l'Administrateur.
		authState.login({ userId: '1', username: 'alice', role: 'Comptable', expiresIn: 900 });
		onTestFinished(() => authState.clearSession());
	});

	/** Lance l'export, suspendu ; rend de quoi le faire échouer. */
	async function exporter(r: R, b: (typeof BRANCHES)[number]) {
		let echouer!: () => void;
		b.mock.mockImplementationOnce(() => new Promise((_res, rej) => (echouer = () => rej(new Error('réseau')))));
		await fireEvent.click(b.bouton(r));
		expect(b.mock).toHaveBeenCalledTimes(1);
		return () => echouer();
	}

	it.each(BRANCHES)('$nom — autre onglet avant l’échec : pas de message, une notification qui nomme le rapport', async (b) => {
		const r = await b.ouvrir();
		const echouer = await exporter(r, b);
		await fireEvent.click(onglet(r, 'Journaux'));
		await pause();
		echouer();
		await pause();
		// Mutation : `errorMsg` posé sans regarder l'onglet → le message paraît, rouge.
		expect(r.queryByText(GENERIQUE)).toBeNull();
		expect(m.notifyError.mock.calls).toEqual([[b.nom, GENERIQUE]]);
	});

	it.each(BRANCHES)('$nom — sans changer d’onglet : le message d’aujourd’hui, pas de notification', async (b) => {
		const r = await b.ouvrir();
		const echouer = await exporter(r, b);
		echouer();
		await pause();
		expect(r.getByRole('alert').textContent).toBe(GENERIQUE);
		expect(m.notifyError).not.toHaveBeenCalled();
	});
});

describe('Story 119-5 (#1719) — le rapport reste à l’écran, grisé, pendant son rechargement', () => {
	/** Un grand livre d'un compte : trois lignes, à partir de l'écriture demandée (`focusEntryId`) ou de la 1. */
	const livreAutour = (q: { from: string; to: string; focusEntryId?: number }): GeneralLedgerDto => {
		const premiere = q.focusEntryId ?? 1;
		return {
			period: { from: q.from, to: q.to },
			sections: [
				{
					accountId: 5,
					accountNumber: '1020',
					accountName: 'Banque',
					accountType: 'Asset',
					active: true,
					balanceSide: 'debit',
					opening: '0.00',
					lines: [0, 1, 2].map((i) => ({
						lineId: premiere + i,
						entryId: premiere + i,
						entryDate: q.from,
						fiscalYearId: 2,
						fiscalYearName: 'Exercice 2026',
						entryNumber: premiere + i,
						journal: 'OD',
						description: `Écriture ${premiere + i} du ${q.from}`,
						counterpart: ['6000'],
						debit: '1.00',
						credit: '0.00',
						runningBalance: '1.00',
						letteringCode: null,
					})),
					totalDebit: '0.00',
					totalCredit: '0.00',
					closing: '0.00',
					unnaturalBalance: false,
					fiscalYearBreaks: [],
					lineCount: 1000,
					offset: 0,
				},
			],
		} as unknown as GeneralLedgerDto;
	};
	const LIVRE = 'tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31';
	const grise = (r: R) => r.getByTestId('report-content').className.includes('opacity-60');
	const inactif = (r: R, id: string) => (r.getByTestId(id) as HTMLButtonElement).disabled;

	it('grand livre : premier chargement « Chargement… » ; rechargement, l’ancien grisé, exports inactifs, puis le neuf', async () => {
		const premier = suspendre(m.getGeneralLedger, livreAutour as never);
		const r = await monter(`/reports?${LIVRE}`);
		expect(r.getByTestId('report-loading')).toBeTruthy();
		premier();
		await r.findByText('Écriture 1 du 2026-01-01');
		expect(grise(r)).toBe(false);
		const second = suspendre(m.getGeneralLedger, livreAutour as never);
		await fireEvent.input(r.getByTestId('ledger-from'), { target: { value: '2026-02-01' } });
		await fireEvent.keyDown(r.getByTestId('ledger-from'), { key: 'Enter' });
		await pause();
		// Mutation : `loading = true` sans condition → « Chargement… », l'ancien disparaît, rouge.
		expect(r.queryByTestId('report-loading')).toBeNull();
		expect(r.getByText('Écriture 1 du 2026-01-01')).toBeTruthy();
		expect(grise(r)).toBe(true);
		expect([inactif(r, 'ledger-export-pdf'), inactif(r, 'ledger-export-csv')]).toEqual([true, true]);
		second();
		await r.findByText('Écriture 1 du 2026-02-01');
		expect(r.queryByText('Écriture 1 du 2026-01-01')).toBeNull();
		expect(grise(r)).toBe(false);
		expect([inactif(r, 'ledger-export-pdf'), inactif(r, 'ledger-export-csv')]).toEqual([false, false]);
	});

	it('rapport par compte analytique : régénéré, l’ancien grisé, exports inactifs, puis le neuf', async () => {
		m.listProjects.mockResolvedValue([{ id: 5, code: 'P5', name: 'Projet', parentId: null }]);
		let n = 0;
		const depenses = () => ({
			reportType: 'project-expenses',
			project: { id: 5, code: 'P5', name: 'Projet' },
			mode: 'fiscal_year',
			periodLabel: `Rapport ${++n}`,
			sections: [],
			grandTotal: '0',
		});
		const premier = suspendre(m.getProjectExpenses, depenses);
		const r = await monter('/reports');
		await fireEvent.click(onglet(r, 'Dépenses par compte analytique'));
		await fireEvent.change(r.getByTestId('project-report-project'), { target: { value: '5' } });
		await fireEvent.click(r.getByTestId('project-report-generate'));
		expect(r.getByTestId('report-loading')).toBeTruthy();
		premier();
		await r.findByText(/Rapport 1/);
		const second = suspendre(m.getProjectExpenses, depenses);
		await fireEvent.click(r.getByTestId('project-report-generate'));
		await pause();
		expect(r.queryByTestId('report-loading')).toBeNull();
		expect(r.getByText(/Rapport 1/)).toBeTruthy();
		expect(grise(r)).toBe(true);
		expect([inactif(r, 'project-report-export-pdf'), inactif(r, 'project-report-export-csv')]).toEqual([true, true]);
		second();
		await r.findByText(/Rapport 2/);
		expect(grise(r)).toBe(false);
		expect(inactif(r, 'project-report-export-pdf')).toBe(false);
	});

	it('balance âgée : « Chargement… » la première fois ; affichée, aucun geste ne la redemande', async () => {
		const premier = suspendre(m.getAgedReceivables, () => ({ asOf: '2026-12-31', rows: [], totals: {} }));
		const r = await monter('/reports?tab=aged-receivables');
		expect(r.getByTestId('report-loading')).toBeTruthy();
		premier();
		await waitFor(() => expect(r.queryByTestId('report-loading')).toBeNull());
		await fireEvent.click(onglet(r, 'Bilan'));
		await pause();
		await fireEvent.click(onglet(r, 'Balance âgée'));
		await pause();
		expect(appels(m.getAgedReceivables)).toBe(1);
		expect(r.queryByTestId('report-loading')).toBeNull();
	});

	it('grand livre : d’une écriture surlignée à une autre du même compte, puis retour à la première : chacune est centrée', async () => {
		const centrees: string[] = [];
		const avant = Element.prototype.scrollIntoView;
		Element.prototype.scrollIntoView = function (this: Element) {
			centrees.push(/Écriture (\d+) /.exec(this.textContent ?? '')?.[1] ?? '?');
		};
		onTestFinished(() => {
			Element.prototype.scrollIntoView = avant;
		});
		m.getGeneralLedger.mockImplementation(async (q: never) => livreAutour(q));
		const r = await monter(`/reports?${LIVRE}&entryId=2`);
		expect(centrees).toEqual(['2']);
		naviguer(`/reports?${LIVRE}&entryId=900`);
		await tick();
		await pause();
		expect(centrees).toEqual(['2', '900']);
		expect(r.getAllByTestId('ledger-line-highlighted')[0].textContent).toContain('Écriture 900 ');
		// Mutation : la vue gardée d'une réponse à l'autre (`{#key}` retiré) → la clé de la première est
		// « déjà centrée » dans cette instance, la ligne reste hors de l'écran, rouge.
		naviguer(`/reports?${LIVRE}&entryId=2`);
		await tick();
		await pause();
		expect(centrees).toEqual(['2', '900', '2']);
	});
});
