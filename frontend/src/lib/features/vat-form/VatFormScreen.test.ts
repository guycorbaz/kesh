// Story 83-2b (AC-2 à AC-11) — l'écran *Décompte TVA* : formulaire peuplé (sections, ordre, 500/510,
// arrondi), provisoire, avertissements, détail (relectures), lignes non comptées, refus, période
// par défaut, vide, de-CH, exports, réponses tardives ignorées.
//
// `page.url` est RÉACTIVE (helper), `goto` simulé l'écrit avec son historique. ⛔ `isApiError`
// n'est pas mocké : une erreur simulée porte `code` ET `status`.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
import { arriverSur, historique, naviguer, pageState, rechercheCourante, retour } from './vat-form-page.test-helper.svelte';
import { differee, formulaire, formulaireTdfn, trimestres } from './vat-form.test-helper';
import { concordance } from './vat-concordance.test-helper';
import type { VatForm, VatPeriodsResponse } from './vat-form.types';

const m = vi.hoisted(() => ({
	getVatSettings: vi.fn(),
	getVatPeriods: vi.fn(),
	getVatForm: vi.fn(),
	downloadVatForm: vi.fn(),
	getVatConcordance: vi.fn(),
	goto: vi.fn(),
	messages: {} as Record<string, string>,
}));

vi.mock('$app/state', async () => {
	const h = await import('./vat-form-page.test-helper.svelte');
	return { page: h.pageState };
});
vi.mock('$app/navigation', () => ({ goto: m.goto }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: m.getVatSettings }));
// Story 86-5b (AC-9 (b)) — la route des parts des activités, lue pour une année en méthode simple.
const shares = vi.hoisted(() => ({ getVatActivityShares: vi.fn() }));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({ getVatActivityShares: shares.getVatActivityShares }));
vi.mock('./vat-form.api', () => ({
	getVatPeriods: m.getVatPeriods,
	getVatForm: m.getVatForm,
	downloadVatForm: m.downloadVatForm,
}));
// Story 83-3b — la section de concordance montée par l'écran : sa requête est simulée.
vi.mock('./vat-concordance.api', () => ({ getVatConcordance: m.getVatConcordance }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn().mockResolvedValue([]) }));
// Story 84-3b — la section du dépôt montée par l'écran : ses requêtes sont simulées (année sans dépôt).
vi.mock('$lib/features/vat-returns/vat-returns.api', () => ({
	listVatReturns: vi.fn(async (year: number) => ({ year, periodicity: 'quarterly', periods: [], returns: [] })),
	getVatReturn: vi.fn(),
	createVatReturn: vi.fn(),
	fileVatReturn: vi.fn(),
	deleteVatReturn: vi.fn(),
	downloadVatReturnXml: vi.fn(),
	// Story 84-5 — la concordance annuelle montée par la section : sa lecture reste en attente.
	getAnnualReconciliation: vi.fn(() => new Promise(() => {})),
	createAnnualReconciliation: vi.fn(),
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		const raw = m.messages[key] ?? fallback;
		return args ? raw.replace(/\{ *\$(\w+) *\}/g, (_x, k) => String(args[k] ?? '')) : raw;
	},
	i18nLocale: () => 'fr-CH',
}));

// Story 87-3b (AC-5, sites 3 et 3 bis) — le panneau de transition monté à la période 1 : sa
// lecture est simulée ; par défaut, rien à dire (mode inchangé, panneau caché au décompte).
const tr = vi.hoisted(() => ({ getVatModeTransition: vi.fn(), postVatModeTransition: vi.fn() }));
vi.mock('$lib/features/vat-mode-transition/vat-mode-transition.api', () => tr);
// La confirmation n'est offerte qu'aux rôles qui écrivent.
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: { currentUser: { role: 'Comptable' } } }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(async () => []) }));

import VatFormScreen from './VatFormScreen.svelte';

function reglages(years: number[]): VatSettingsResponse {
	return {
		registrations: [],
		years: years.map((year) => ({
			year,
			method: 'effective',
			periodicity: 'quarterly',
			consideration: 'agreed',
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
			version: 0,
			registration: 'full',
		})),
		rules: { periodicitiesByMethod: { effective: [], net_tax_rate: [], flat_rate: [] }, flatRateAllowed: false },
	};
}

function erreur(status: number, code: string, details?: Record<string, unknown>) {
	return { status, code, message: `refus ${code}`, details };
}

let listes: Record<number, VatPeriodsResponse>;

beforeEach(() => {
	for (const f of [m.getVatSettings, m.getVatPeriods, m.getVatForm, m.downloadVatForm, m.getVatConcordance, m.goto]) f.mockReset();
	m.getVatConcordance.mockResolvedValue(concordance());
	m.messages = {};
	m.goto.mockImplementation(async (href: string, opts?: { replaceState?: boolean }) => {
		naviguer(href, opts?.replaceState === true);
	});
	listes = { 2025: trimestres(2025, 3), 2024: trimestres(2024, 4) };
	m.getVatSettings.mockResolvedValue(reglages([2024, 2025]));
	m.getVatPeriods.mockImplementation(async (y: number) => {
		if (!listes[y]) throw erreur(409, 'VAT_FORM_UNAVAILABLE', { reason: 'year_not_set' });
		return listes[y];
	});
	m.getVatForm.mockImplementation(async (year: number, period: number) =>
		formulaire({ period: { ...formulaire().period, year, number: period } }),
	);
	m.downloadVatForm.mockResolvedValue(undefined);
	tr.getVatModeTransition.mockReset();
	tr.getVatModeTransition.mockImplementation(async (year: number) => ({
		year,
		direction: null,
		reason: 'same_consideration',
		entryDate: `${year}-01-01`,
		posted: null,
		proposal: null,
		blockers: [],
		blockingYear: null,
		filedPeriods: [],
		blockingPieces: [],
		pendingYears: [],
		missingFiscalYearDates: [],
	}));
});

function rendre(href: string, props: { isAdmin?: boolean; today?: string } = {}) {
	arriverSur(href);
	return render(VatFormScreen, { isAdmin: props.isAdmin ?? true, today: props.today ?? '2025-11-15' });
}

const ligneDe = (testid: string) => screen.getByTestId(testid);

describe('VatFormScreen — formulaire peuplé', () => {
	it('sections, ordre, boutons et totaux', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const turnover = ligneDe('vat-form-section-turnover');
		const boxes = [...turnover.querySelectorAll('tbody tr')].map((r) => r.getAttribute('data-box'));
		expect(boxes).toEqual(['200', '205', '220', '221', '225', '230', '235', '280', '289', '299']);
		// 200 est un bouton ; 289 et 299, des totaux, n'en sont pas.
		expect(screen.getByTestId('vat-form-box-button-200').textContent).toContain('1’500.00');
		expect(screen.getByTestId('vat-form-box-button-200').getAttribute('aria-label')).toContain('200');
		expect(screen.queryByTestId('vat-form-box-button-289')).toBeNull();
		expect(screen.queryByTestId('vat-form-box-button-299')).toBeNull();
		// Section II : 3xx par taux, 399, 400 à 420, 479, 500.
		const tax = ligneDe('vat-form-section-tax');
		const ordre = [...tax.querySelectorAll('tbody tr')].map((r) => r.getAttribute('data-box'));
		expect(ordre).toEqual(['303', '303', '399', '400', '405', '410', '415', '420', '479', '500']);
		expect(screen.getByTestId('vat-form-box-button-303-8.10')).toBeTruthy();
		expect(screen.queryByTestId('vat-form-box-button-399')).toBeNull();
		expect(screen.queryByTestId('vat-form-box-button-479')).toBeNull();
		expect(screen.queryByTestId('vat-form-box-button-500')).toBeNull();
		expect(ligneDe('vat-form-row-399').textContent).toContain('94.00');
		expect(ligneDe('vat-form-row-479').textContent).toContain('21.20');
		expect(ligneDe('vat-form-row-payable').textContent).toContain('72.80');
		expect(ligneDe('vat-form-row-payable').textContent).toContain('Montant à payer');
		const other = ligneDe('vat-form-section-other');
		expect([...other.querySelectorAll('tbody tr')].map((r) => r.getAttribute('data-box'))).toEqual(['900', '910']);
		// En-tête : méthode, périodicité, mode.
		expect(ligneDe('vat-form-header').textContent).toContain('Méthode effective');
		expect(ligneDe('vat-form-header').textContent).toContain('Trimestriel');
		expect(ligneDe('vat-form-header').textContent).toContain('Contre-prestations convenues');
		expect(ligneDe('vat-form-period-title').textContent).toContain('Trimestre 2 de 2025');
		expect(screen.queryByTestId('vat-form-provisional')).toBeNull();
		expect(screen.queryByTestId('vat-form-warnings')).toBeNull();
		expect(screen.queryByTestId('vat-form-uncoded')).toBeNull();
	});

	it('l’avis des factures sans code TVA : montré, sans éteindre l’export ; absent du formulaire, rien', async () => {
		m.getVatForm.mockResolvedValue(
			formulaire({
				uncodedDocuments: [
					{ kind: 'invoice', id: 12, number: 'F-1', contactName: 'Client fictif SA', documentDate: '2025-04-02', entryId: 88, countedOn: '2025-05-03' },
				],
			}),
		);
		rendre('/vat?year=2025&period=2');
		expect(await screen.findByTestId('vat-form-uncoded')).toBeTruthy();
		expect((ligneDe('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(false);
	});

	it('510 quand 500 est nul ; arrondi en valeur absolue si roundPayableTo5ct', async () => {
		const base = formulaire();
		m.getVatForm.mockResolvedValue(
			formulaire({
				figures: base.figures.map((f) =>
					f.box === 500 ? { box: 500, amount: '0.00' } : f.box === 510 ? { box: 510, amount: '12.32' } : f,
				),
				roundPayableTo5ct: true,
				totals: { ...base.totals, payable: '-12.32', payableRounded: '-12.30' },
			}),
		);
		rendre('/vat?year=2025&period=2');
		const solde = await screen.findByTestId('vat-form-row-payable');
		expect(solde.getAttribute('data-box')).toBe('510');
		expect(solde.textContent).toContain('Avoir de l’assujetti');
		const arrondi = ligneDe('vat-form-row-payable-rounded');
		expect(arrondi.textContent).toContain('12.30');
		expect(arrondi.textContent).not.toContain('-12.30');
	});

	it('acquisition à plusieurs taux : lignes par taux et mention de la ligne unique', async () => {
		m.getVatForm.mockResolvedValue(
			formulaire({
				acquisitions: [
					{ box: 383, category: 'normal', rate: '8.10', base: '100.00', tax: '8.10' },
					{ box: 383, category: 'reduced', rate: '2.60', base: '100.00', tax: '2.60' },
				],
			}),
		);
		rendre('/vat?year=2025&period=2');
		const mention = await screen.findByTestId('vat-form-acquisition-mixed-383');
		expect(mention.textContent).toContain('taux différents réunis');
		expect(mention.textContent).toContain('Le portail n’en reçoit qu’une ligne');
		expect(screen.getByTestId('vat-form-box-button-383-2.60')).toBeTruthy();
	});

	it('bornes assujetties montrées quand elles diffèrent des bornes calendaires', async () => {
		listes[2025].periods[1] = { ...listes[2025].periods[1], from: '2025-05-01' };
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(ligneDe('vat-form-header').textContent).toContain('01.05.2025');
	});

	it('aucun HTML brut : le libellé d’une écriture reste échappé', async () => {
		const base = formulaire();
		m.getVatForm.mockResolvedValue(
			formulaire({ lines: [{ ...base.lines[5], description: '<b>gras</b>' }] }),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(screen.getByTestId('vat-form-uncounted').textContent).toContain('<b>gras</b>');
	});
});

describe('VatFormScreen — provisoire et avertissements', () => {
	it('bandeau provisoire et suffixe présents si et seulement si provisional', async () => {
		m.getVatForm.mockResolvedValue(formulaire({ period: { ...formulaire().period, number: 4, provisional: true } }));
		rendre('/vat?year=2025&period=4');
		const bandeau = await screen.findByTestId('vat-form-provisional');
		expect(bandeau.getAttribute('role')).toBe('status');
		expect(ligneDe('vat-form-period-title').textContent).toContain('(provisoire)');
	});

	it('avertissement bloquant : bloc en tête, le lien ouvre les lignes non comptées', async () => {
		const base = formulaire();
		m.getVatForm.mockResolvedValue(
			formulaire({
				lines: [...base.lines, { ...base.lines[5], lineId: 8, entryId: 13 }],
				warnings: [{ code: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION', lineId: 8, blocking: true }],
			}),
		);
		rendre('/vat?year=2025&period=2');
		const bloc = await screen.findByTestId('vat-form-warnings');
		expect(bloc.getAttribute('role')).toBe('alert');
		const section = screen.getByTestId('vat-form-uncounted') as HTMLDetailsElement;
		expect(section.open).toBe(false);
		await fireEvent.click(screen.getByTestId('vat-form-warning-show-uncounted-VAT_FORM_LINE_OUTSIDE_REGISTRATION'));
		await waitFor(() => expect(section.open).toBe(true));
		expect(screen.getByTestId('vat-form-uncounted-note-8')).toBeTruthy();
	});
});

describe('VatFormScreen — détail et lectures', () => {
	it('ouvrir puis fermer deux détails n’ajoute aucun appel à …/form ; changer de période en ajoute un', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(m.getVatForm).toHaveBeenCalledTimes(1);
		await fireEvent.click(screen.getByTestId('vat-form-box-button-200'));
		await screen.findByTestId('vat-form-detail');
		expect(rechercheCourante()).toBe('year=2025&period=2&box=200');
		await fireEvent.click(screen.getByTestId('vat-form-detail-close'));
		await waitFor(() => expect(screen.queryByTestId('vat-form-detail')).toBeNull());
		expect(rechercheCourante()).toBe('year=2025&period=2');
		await fireEvent.click(screen.getByTestId('vat-form-box-button-303-8.10'));
		await screen.findByTestId('vat-form-detail');
		expect(rechercheCourante()).toBe('year=2025&period=2&box=303&rate=8.10');
		await fireEvent.click(screen.getByTestId('vat-form-detail-close'));
		expect(m.getVatForm).toHaveBeenCalledTimes(1);
		await fireEvent.change(screen.getByTestId('vat-form-period-select'), { target: { value: '1' } });
		await waitFor(() => expect(m.getVatForm).toHaveBeenCalledTimes(2));
		expect(m.getVatForm).toHaveBeenLastCalledWith(2025, 1);
		expect(rechercheCourante()).toBe('year=2025&period=1');
	});

	it('l’ouverture du détail pousse une entrée ; Retour ramène au même détail', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		await fireEvent.click(screen.getByTestId('vat-form-box-button-303-2.60'));
		await screen.findByTestId('vat-form-detail');
		const position = historique.position;
		// Le lien d'écriture navigue ailleurs (simulé), puis Retour.
		naviguer('/journal-entries/11?lineId=4');
		retour();
		expect(historique.position).toBe(position);
		await screen.findByTestId('vat-form-detail');
		expect(rechercheCourante()).toBe('year=2025&period=2&box=303&rate=2.60');
	});

	it('une adresse partagée ouvre le même détail ; rate comparé par valeur', async () => {
		rendre('/vat?year=2025&period=2&box=303&rate=8.1');
		const detail = await screen.findByTestId('vat-form-detail');
		expect(detail.textContent).toMatch(/\b303\b/);
		expect(rechercheCourante()).toBe('year=2025&period=2&box=303&rate=8.1');
	});

	it('un box/rate qui ne désigne aucun chiffre est retiré (replaceState)', async () => {
		rendre('/vat?year=2025&period=2&box=303&rate=7.7');
		await screen.findByTestId('vat-form-view');
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=2'));
		expect(historique.entrees).toHaveLength(1);
		expect(screen.queryByTestId('vat-form-detail')).toBeNull();
	});

	it('changer d’année pousse une entrée et choisit la période par défaut de cette année', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2024' } });
		await waitFor(() => expect(rechercheCourante()).toBe('year=2024&period=4'));
		expect(historique.entrees).toHaveLength(2);
		retour();
		await waitFor(() => expect(m.getVatForm).toHaveBeenLastCalledWith(2025, 2));
	});
});

describe('VatFormScreen — réponses tardives', () => {
	it('deux changements rapides de période, la première réponse arrivant la dernière → seule la seconde s’affiche', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const p1 = differee<VatForm>();
		const p3 = differee<VatForm>();
		m.getVatForm.mockImplementation((_y: number, n: number) => (n === 1 ? p1.promise : p3.promise));
		await fireEvent.change(screen.getByTestId('vat-form-period-select'), { target: { value: '1' } });
		await fireEvent.change(screen.getByTestId('vat-form-period-select'), { target: { value: '3' } });
		const base = formulaire();
		p3.resolve(formulaire({ period: { ...base.period, number: 3 }, totals: { ...base.totals, taxDue: '333.00' } }));
		await waitFor(() => expect(ligneDe('vat-form-row-399').textContent).toContain('333.00'));
		p1.resolve(formulaire({ period: { ...base.period, number: 1 }, totals: { ...base.totals, taxDue: '111.00' } }));
		await new Promise((r) => setTimeout(r, 10));
		expect(ligneDe('vat-form-row-399').textContent).toContain('333.00');
		expect(rechercheCourante()).toBe('year=2025&period=3');
	});

	it('deux changements rapides d’année : la liste tardive de la première n’est ni affichée ni écrite', async () => {
		m.getVatSettings.mockResolvedValue(reglages([2023, 2024, 2025]));
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const l23 = differee<VatPeriodsResponse>();
		const l24 = differee<VatPeriodsResponse>();
		m.getVatPeriods.mockImplementation((y: number) => (y === 2023 ? l23.promise : l24.promise));
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2023' } });
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2024' } });
		l24.resolve(trimestres(2024, 4));
		await waitFor(() => expect(rechercheCourante()).toBe('year=2024&period=4'));
		l23.resolve(trimestres(2023, 4, { periodicity: 'yearly', periods: [trimestres(2023, 4).periods[0]] }));
		await new Promise((r) => setTimeout(r, 10));
		expect(rechercheCourante()).toBe('year=2024&period=4');
		const options = [...(screen.getByTestId('vat-form-period-select') as HTMLSelectElement).options];
		expect(options).toHaveLength(4);
	});
});

describe('VatFormScreen — période par défaut', () => {
	it('sans year : la recherche lit les années, arrêtée à la première période close disponible', async () => {
		// 2025 : rien de disponible ; 2024 : quatre trimestres clos.
		listes[2025] = trimestres(2025, 3, {
			periods: trimestres(2025, 3).periods.map((p) => ({ ...p, available: false, unavailableReason: 'not_registered' })),
		});
		m.getVatSettings.mockResolvedValue(reglages([2023, 2024, 2025]));
		listes[2023] = trimestres(2023, 4);
		rendre('/vat');
		await waitFor(() => expect(rechercheCourante()).toBe('year=2024&period=4'));
		expect(m.getVatPeriods.mock.calls.map((c) => c[0])).toEqual([2025, 2024]);
		expect(historique.entrees).toHaveLength(1);
		await waitFor(() => expect(m.getVatForm).toHaveBeenCalledWith(2024, 4));
	});

	it('la plus récente n’a qu’une période provisoire : la précédente est lue, sa période close choisie', async () => {
		m.getVatSettings.mockResolvedValue(reglages([2025, 2026]));
		listes[2026] = trimestres(2026, 0);
		listes[2025] = trimestres(2025, 4);
		rendre('/vat', { today: '2026-02-10' });
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=4'));
		expect(m.getVatPeriods.mock.calls.map((c) => c[0])).toEqual([2026, 2025]);
	});

	it('aucune période close dans aucune année → la provisoire la plus récente (commencée)', async () => {
		m.getVatSettings.mockResolvedValue(reglages([2026]));
		listes[2026] = trimestres(2026, 0);
		rendre('/vat', { today: '2026-05-10' });
		await waitFor(() => expect(rechercheCourante()).toBe('year=2026&period=2'));
	});

	it('aucune période disponible (année TDFN seule) → dernière période commencée, motif, sans appel', async () => {
		m.getVatSettings.mockResolvedValue(reglages([2025]));
		listes[2025] = trimestres(2025, 3, {
			method: 'net_tax_rate',
			periodicity: 'half_yearly',
			periods: [1, 2].map((n) => ({
				number: n,
				calendarFrom: n === 1 ? '2025-01-01' : '2025-07-01',
				calendarTill: n === 1 ? '2025-06-30' : '2025-12-31',
				from: null,
				till: null,
				provisional: n === 2,
				available: false,
				unavailableReason: 'method_not_served' as const,
			})),
		});
		rendre('/vat');
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=2'));
		const motif = await screen.findByTestId('vat-form-unavailable');
		expect(motif.textContent).toContain('Taux de la dette fiscale nette');
		expect(motif.textContent).toContain('pas encore produit par Kesh');
		// Une période indisponible (même provisoire) ne porte pas le suffixe « (provisoire) ».
		expect(screen.getByTestId('vat-form-period-title').textContent).not.toContain('provisoire');
		expect(m.getVatForm).not.toHaveBeenCalled();
		// L'option désactivée porte le même motif.
		const opt = (screen.getByTestId('vat-form-period-select') as HTMLSelectElement).options[1];
		expect(opt.disabled).toBe(true);
		expect(opt.textContent).toContain('Méthode de décompte que Kesh ne produit pas encore');
		// Exports désactivés.
		expect((screen.getByTestId('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(true);
	});

	it('une year d’adresse absente des années réglées → traitée comme sans year', async () => {
		rendre('/vat?year=2019&period=1');
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=3'));
	});

	it('un choix posé pendant que la recherche attend → la réponse tardive n’écrit rien', async () => {
		const l25 = differee<VatPeriodsResponse>();
		m.getVatPeriods.mockImplementation((y: number) => (y === 2025 ? l25.promise : Promise.resolve(listes[y])));
		rendre('/vat');
		await waitFor(() => expect(m.getVatPeriods).toHaveBeenCalledWith(2025));
		naviguer('/vat?year=2024&period=2');
		await waitFor(() => expect(m.getVatForm).toHaveBeenCalledWith(2024, 2));
		l25.resolve(listes[2025]);
		await new Promise((r) => setTimeout(r, 10));
		expect(rechercheCourante()).toBe('year=2024&period=2');
	});

	it('période inexistante (404) → l’adresse est normalisée vers le choix par défaut', async () => {
		m.getVatForm.mockImplementation(async (y: number, n: number) => {
			if (n === 2) throw erreur(404, 'VAT_PERIOD_NOT_FOUND', { year: y, period: '2' });
			return formulaire({ period: { ...formulaire().period, number: n } });
		});
		rendre('/vat?year=2025&period=2');
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=3'));
	});

	it('période hors de la liste → choix par défaut de l’année', async () => {
		rendre('/vat?year=2025&period=9');
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=3'));
	});
});

describe('VatFormScreen — refus et états vides', () => {
	it('aucune année réglée (Administrateur) → message et lien vers Paramètres → TVA', async () => {
		m.getVatSettings.mockResolvedValue(reglages([]));
		rendre('/vat');
		const etat = await screen.findByTestId('vat-form-no-year');
		expect(etat.querySelector('a')?.getAttribute('href')).toBe('/settings/vat');
		expect(m.getVatPeriods).not.toHaveBeenCalled();
	});

	it('aucune année réglée (autre rôle) → sans lien, « demandez à l’administrateur »', async () => {
		m.getVatSettings.mockResolvedValue(reglages([]));
		rendre('/vat', { isAdmin: false });
		const etat = await screen.findByTestId('vat-form-no-year');
		expect(etat.querySelector('a')).toBeNull();
		expect(etat.textContent).toContain('Demandez à l’administrateur');
	});

	for (const [reason, attendu] of [
		['year_not_set', 'Année non réglée'],
		['not_registered', 'Période non couverte'],
		['method_not_served', 'Taux forfaitaire'],
		['consideration_not_served', 'Taux de la dette fiscale nette (TDFN) Contre-prestations reçues'],
	] as const) {
		it(`409 VAT_FORM_UNAVAILABLE ${reason} → motif`, async () => {
			m.getVatForm.mockRejectedValue(
				erreur(409, 'VAT_FORM_UNAVAILABLE', {
					reason,
					year: 2025,
					period: '2',
					...(reason === 'method_not_served' ? { method: 'flat_rate' } : {}),
				}),
			);
			if (reason === 'consideration_not_served') listes[2025] = { ...listes[2025], method: 'net_tax_rate', consideration: 'received' };
			rendre('/vat?year=2025&period=2');
			const motif = await screen.findByTestId('vat-form-unavailable');
			expect(motif.dataset.reason).toBe(reason);
			expect(motif.textContent?.replace(/\s+/g, ' ')).toContain(attendu);
			expect((screen.getByTestId('vat-form-export-csv') as HTMLButtonElement).disabled).toBe(true);
		});
	}

	it('autre erreur → message d’erreur commun', async () => {
		m.getVatForm.mockRejectedValue(erreur(500, 'INTERNAL', {}));
		rendre('/vat?year=2025&period=2');
		expect((await screen.findByTestId('vat-form-error')).textContent).toContain('refus INTERNAL');
	});

	it('période servie sans aucune ligne → formulaire à zéro et phrase', async () => {
		m.getVatForm.mockResolvedValue(formulaire({ lines: [], warnings: [] }));
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(screen.getByTestId('vat-form-no-coded-line').textContent).toContain('Aucune ligne codée dans la période');
		expect(screen.getByTestId('vat-form-section-turnover')).toBeTruthy();
	});
});

describe('VatFormScreen — exports', () => {
	it('PDF et CSV appellent l’export de la période ; un échec s’affiche', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		await fireEvent.click(screen.getByTestId('vat-form-export-pdf'));
		expect(m.downloadVatForm).toHaveBeenCalledWith(2025, 2, 'pdf');
		m.downloadVatForm.mockRejectedValueOnce(erreur(500, 'INTERNAL'));
		await fireEvent.click(screen.getByTestId('vat-form-export-csv'));
		expect(m.downloadVatForm).toHaveBeenLastCalledWith(2025, 2, 'csv');
		expect((await screen.findByTestId('vat-form-export-error')).textContent).toContain('refus INTERNAL');
	});

	it('actifs avec un avertissement bloquant', async () => {
		m.getVatForm.mockResolvedValue(
			formulaire({ warnings: [{ code: 'VAT_FORM_BOX_UNRESOLVED', blocking: true }] }),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-warnings');
		expect((screen.getByTestId('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(false);
	});
});

describe('VatFormScreen — de-CH', () => {
	it('rend la vue avec les messages allemands', async () => {
		const ftl = readFileSync(
			resolve(__dirname, '../../../../../crates/kesh-i18n/locales/de-CH/messages.ftl'),
			'utf8',
		);
		for (const l of ftl.split('\n')) {
			const x = /^([a-zA-Z][\w-]*)\s*=\s?(.*)$/.exec(l);
			if (x) m.messages[x[1]] = x[2];
		}
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(screen.getByTestId('vat-form-section-turnover').textContent).toContain(m.messages['vat-form-section-turnover']);
		expect(m.messages['vat-form-section-turnover']).not.toBe('I. Chiffre d’affaires');
		expect(screen.getByTestId('vat-form-export-pdf').textContent).toContain(m.messages['vat-form-export-pdf']);
		expect(screen.getByRole('heading', { level: 1 }).textContent).toContain(m.messages['vat-form-title']);
		expect(m.messages['vat-form-title']).not.toBe('Décompte TVA');
		expect(pageState.url.pathname).toBe('/vat');
	});
});

describe('VatFormScreen — revue de code P1 (83-2b)', () => {
	/** 2025 : le 4e trimestre n'est pas servi. */
	function avecQuatriemeIndisponible(): void {
		const l = trimestres(2025, 3);
		l.periods[3] = { ...l.periods[3], available: false, unavailableReason: 'method_not_served' };
		listes[2025] = l;
	}

	it('M1 : retour vers une période dont la réponse a été écartée → elle est relue et s’affiche', async () => {
		avecQuatriemeIndisponible();
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		const lente = differee<VatForm>();
		let appels2 = 0;
		m.getVatForm.mockImplementation(async (year: number, n: number) => {
			if (n === 2) {
				appels2 += 1;
				if (appels2 === 1) return lente.promise;
			}
			return formulaire({ period: { ...formulaire().period, year, number: n } });
		});
		naviguer('?year=2025&period=2');
		await waitFor(() => expect(m.getVatForm).toHaveBeenLastCalledWith(2025, 2));
		naviguer('?year=2025&period=4');
		await screen.findByTestId('vat-form-unavailable');
		lente.resolve(formulaire({ period: { ...formulaire().period, number: 2 } }));
		await new Promise((r) => setTimeout(r, 10));
		retour();
		await screen.findByTestId('vat-form-view');
		expect(appels2).toBe(2);
		expect(screen.queryByTestId('vat-form-loading')).toBeNull();
	});

	it('M1 : revenir à une période vue après une période indisponible la relit', async () => {
		avecQuatriemeIndisponible();
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		naviguer('?year=2025&period=4');
		await screen.findByTestId('vat-form-unavailable');
		m.getVatForm.mockClear();
		retour();
		await screen.findByTestId('vat-form-view');
		expect(m.getVatForm).toHaveBeenCalledTimes(1);
		expect(m.getVatForm).toHaveBeenCalledWith(2025, 1);
	});

	it('M2 : l’erreur d’une liste ne reste pas affichée quand la lecture suivante réussit', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		m.getVatPeriods.mockRejectedValueOnce(erreur(500, 'INTERNAL'));
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2024' } });
		expect((await screen.findByTestId('vat-form-error')).textContent).toContain('refus INTERNAL');
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2025' } });
		await screen.findByTestId('vat-form-view');
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2024' } });
		await screen.findByTestId('vat-form-view');
		expect(screen.queryByTestId('vat-form-error')).toBeNull();
	});

	it('M2 : l’erreur de la recherche du défaut s’efface au choix d’une année', async () => {
		m.getVatPeriods.mockRejectedValueOnce(erreur(500, 'INTERNAL'));
		rendre('/vat');
		expect((await screen.findByTestId('vat-form-error')).textContent).toContain('refus INTERNAL');
		await fireEvent.change(screen.getByTestId('vat-form-year-select'), { target: { value: '2024' } });
		await screen.findByTestId('vat-form-view');
		expect(screen.queryByTestId('vat-form-error')).toBeNull();
	});

	it('L2 : un 404 sur la période que la liste donne déjà par défaut → erreur, pas de chargement sans fin', async () => {
		m.getVatForm.mockImplementation(async (_y: number, n: number) => {
			if (n === 3) throw erreur(404, 'VAT_PERIOD_NOT_FOUND', { year: 2025, period: '3' });
			return formulaire();
		});
		rendre('/vat?year=2025&period=3');
		expect((await screen.findByTestId('vat-form-error')).textContent).toContain('refus VAT_PERIOD_NOT_FOUND');
		expect(screen.queryByTestId('vat-form-loading')).toBeNull();
	});

	it('L3 : l’échec d’un export ne reste pas affiché sous la période suivante', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		m.downloadVatForm.mockRejectedValueOnce(erreur(500, 'INTERNAL'));
		await fireEvent.click(screen.getByTestId('vat-form-export-pdf'));
		await screen.findByTestId('vat-form-export-error');
		await fireEvent.change(screen.getByTestId('vat-form-period-select'), { target: { value: '1' } });
		await waitFor(() => expect(m.getVatForm).toHaveBeenLastCalledWith(2025, 1));
		await screen.findByTestId('vat-form-view');
		expect(screen.queryByTestId('vat-form-export-error')).toBeNull();
	});

	it('L4 : le nom accessible d’un chiffre contient le montant visible', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		for (const id of ['vat-form-box-button-200', 'vat-form-box-button-303-8.10']) {
			const bouton = screen.getByTestId(id);
			expect(bouton.getAttribute('aria-label')).toContain((bouton.textContent ?? '').trim());
		}
	});

	it('L5 : le lien « voir les lignes non comptées » donne le focus à la section ouverte', async () => {
		m.getVatForm.mockResolvedValue(
			formulaire({
				warnings: [{ code: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION', blocking: true, lineId: 6 }],
			}),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		await fireEvent.click(screen.getByTestId('vat-form-warning-show-uncounted-VAT_FORM_LINE_OUTSIDE_REGISTRATION'));
		const section = screen.getByTestId('vat-form-uncounted');
		await waitFor(() => expect(document.activeElement).toBe(section.querySelector('summary')));
	});
});

describe('VatFormScreen — revue de code P2 (83-2b)', () => {
	it('L-A : deux lectures du même couple en vol, la plus lente résolue en dernier ne remplace rien', async () => {
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		const lente = differee<VatForm>();
		const rapide = differee<VatForm>();
		let appels2 = 0;
		m.getVatForm.mockImplementation(async (year: number, n: number) => {
			if (n === 2) {
				appels2 += 1;
				return appels2 === 1 ? lente.promise : rapide.promise;
			}
			return formulaire({ period: { ...formulaire().period, year, number: n } });
		});
		naviguer('?year=2025&period=2');
		await waitFor(() => expect(appels2).toBe(1));
		naviguer('?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		naviguer('?year=2025&period=2');
		await waitFor(() => expect(appels2).toBe(2));
		rapide.resolve(formulaire({ period: { ...formulaire().period, year: 2025, number: 2 }, figures: [] }));
		await screen.findByTestId('vat-form-view');
		const avant = screen.getByTestId('vat-form-view').textContent;
		lente.resolve(formulaire({ period: { ...formulaire().period, year: 2025, number: 2 } }));
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.getByTestId('vat-form-view').textContent).toBe(avant);
	});

	it('L-B : le repli et le catalogue disent « Ce décompte n’est pas encore produit par Kesh. »', async () => {
		const l = trimestres(2025, 3);
		l.periods[3] = { ...l.periods[3], available: false, unavailableReason: 'method_not_served' };
		listes[2025] = l;
		rendre('/vat?year=2025&period=4');
		const motif = await screen.findByTestId('vat-form-unavailable');
		expect(motif.textContent).toContain('Ce décompte n’est pas encore produit par Kesh.');
		expect(motif.textContent).not.toContain('de cette méthode');
	});

	it('L-D : l’erreur d’un export ne reste pas sous une période indisponible', async () => {
		const l = trimestres(2025, 3);
		l.periods[3] = { ...l.periods[3], available: false, unavailableReason: 'method_not_served' };
		listes[2025] = l;
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		m.downloadVatForm.mockRejectedValueOnce(erreur(500, 'INTERNAL'));
		await fireEvent.click(screen.getByTestId('vat-form-export-pdf'));
		await screen.findByTestId('vat-form-export-error');
		naviguer('?year=2025&period=4');
		await screen.findByTestId('vat-form-unavailable');
		expect(screen.queryByTestId('vat-form-export-error')).toBeNull();
	});

	it('L-D : un export en vol qui échoue après un changement de période n’écrit pas son erreur', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const export_ = differee<undefined>();
		m.downloadVatForm.mockReturnValueOnce(export_.promise);
		await fireEvent.click(screen.getByTestId('vat-form-export-pdf'));
		naviguer('?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		export_.reject(erreur(500, 'INTERNAL'));
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.queryByTestId('vat-form-export-error')).toBeNull();
	});

	it('Story 83-6 (solde, 83-2b P3-L2) : un export en vol ne grise pas les boutons de la période suivante', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const ancien = differee<undefined>();
		m.downloadVatForm.mockReturnValueOnce(ancien.promise);
		await fireEvent.click(screen.getByTestId('vat-form-export-pdf'));
		// Pendant l'export, sur sa période, les deux boutons sont grisés.
		expect((screen.getByTestId('vat-form-export-csv') as HTMLButtonElement).disabled).toBe(true);
		naviguer('?year=2025&period=1');
		await waitFor(() => expect(m.getVatForm).toHaveBeenCalledWith(2025, 1));
		await screen.findByTestId('vat-form-view');
		// Rouge sans le correctif : l'export de la période 2, encore en vol, grise ceux de la période 1.
		await waitFor(() =>
			expect((screen.getByTestId('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(false),
		);
		expect((screen.getByTestId('vat-form-export-csv') as HTMLButtonElement).disabled).toBe(false);
		// Un export de la période 1 lancé pendant que l'ancien vole : la fin de l'ancien ne le libère pas.
		const nouveau = differee<undefined>();
		m.downloadVatForm.mockReturnValueOnce(nouveau.promise);
		await fireEvent.click(screen.getByTestId('vat-form-export-csv'));
		expect(m.downloadVatForm).toHaveBeenLastCalledWith(2025, 1, 'csv');
		ancien.resolve(undefined);
		await new Promise((r) => setTimeout(r, 20));
		expect((screen.getByTestId('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(true);
		nouveau.resolve(undefined);
		await waitFor(() =>
			expect((screen.getByTestId('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(false),
		);
	});
});

describe('VatFormScreen — concordance et part non déductible (83-3b)', () => {
	it('AC-2 : la section se charge sous le formulaire affiché, pour la période de l’écran', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		await screen.findByTestId('vat-concordance-status');
		expect(m.getVatConcordance).toHaveBeenCalledWith(2025, 2);
		expect(screen.getByTestId('vat-form-view').contains(screen.getByTestId('vat-concordance'))).toBe(true);
	});

	it('AC-2 : formulaire refusé en 409 → section non rendue, aucun appel à …/concordance', async () => {
		m.getVatForm.mockRejectedValue(erreur(409, 'VAT_FORM_UNAVAILABLE', { reason: 'not_registered', year: 2025, period: '2' }));
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-unavailable');
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.queryByTestId('vat-concordance')).toBeNull();
		expect(m.getVatConcordance).not.toHaveBeenCalled();
	});

	it('AC-8 : la part non déductible suit la section II, avant la section III', async () => {
		m.getVatForm.mockResolvedValue(
			formulaire({
				nonDeductible: [
					{
						vatCodeId: 5,
						vatCode: 'N50',
						kind: 'purchase',
						box: 400,
						category: 'normal',
						rate: '8.10',
						deductiblePct: '50.00',
						base: '200.00',
						expectedTax: '16.20',
						expectedDeductible: '8.10',
						expectedNonDeductible: '8.10',
						deductedTax: '16.20',
					},
				],
			}),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const nd = screen.getByTestId('vat-form-non-deductible');
		const tax = screen.getByTestId('vat-form-section-tax');
		const other = screen.getByTestId('vat-form-section-other');
		expect(tax.compareDocumentPosition(nd) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(nd.compareDocumentPosition(other) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});
});

// Story 83-5b (AC-13) — le bouton XML à la place réservée, à côté de PDF et CSV ; son détail est
// testé par `VatFormXmlExport.test.ts`.
describe('VatFormScreen — XML (83-5b)', () => {
	it('le bouton XML et la case rectificatif suivent PDF et CSV', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		const xml = screen.getByTestId('vat-form-export-xml') as HTMLButtonElement;
		expect(xml.disabled).toBe(false);
		expect(screen.getByTestId('vat-form-xml-corrective')).toBeTruthy();
		const csv = screen.getByTestId('vat-form-export-csv');
		expect(csv.parentElement).toBe(xml.parentElement);
	});

	it('avertissement bloquant : XML désactivé, PDF et CSV actifs', async () => {
		m.getVatForm.mockResolvedValue(
			formulaire({ warnings: [{ code: 'VAT_FORM_BOX_UNRESOLVED', blocking: true }] }),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-warnings');
		expect((screen.getByTestId('vat-form-export-xml') as HTMLButtonElement).disabled).toBe(true);
		expect((screen.getByTestId('vat-form-export-pdf') as HTMLButtonElement).disabled).toBe(false);
	});
});

describe('VatFormScreen — année TDFN servie (Story 86-5b, AC-6, AC-7, AC-9 (b), AC-10, M16)', () => {
	beforeEach(() => {
		shares.getVatActivityShares.mockReset();
		shares.getVatActivityShares.mockResolvedValue({
			year: 2025,
			method: 'net_tax_rate',
			provisional: false,
			thresholdPct: '10.00',
			periodsBeforeLapse: 3,
			years: [],
			activities: [],
			warnings: [],
		});
		m.getVatForm.mockImplementation(async (year: number, period: number) =>
			formulaireTdfn({ period: { ...formulaireTdfn().period, year, number: period } }),
		);
	});

	it('le formulaire TDFN s’affiche, lignes par activité et parts lues une fois pour l’année', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(screen.getByTestId('vat-form-row-activity-7').textContent).toContain('Activité 12345 — Conseil');
		// Passe P2 (M2) : la période du formulaire, en dates (trimestres de la fixture des listes).
		expect(screen.getByTestId('vat-form-period-dates').textContent).toContain('Période du 01.04.2025 au 30.06.2025');
		await waitFor(() => expect(shares.getVatActivityShares).toHaveBeenCalledWith(2025));
		expect(shares.getVatActivityShares).toHaveBeenCalledTimes(1);
	});

	it('l’adresse porte l’activité du détail ; une activité inconnue se retire', async () => {
		rendre('/vat?year=2025&period=2&box=323&activity=7');
		const d = await screen.findByTestId('vat-form-detail');
		expect(d.textContent).toContain('Détail de l’activité 12345 — Conseil');
		expect(screen.getByTestId('vat-form-box-button-activity-7').getAttribute('aria-expanded')).toBe('true');
	});

	it('clic sur l’impôt d’une activité : l’adresse écrit `box` et `activity`', async () => {
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		await fireEvent.click(screen.getByTestId('vat-form-box-button-activity-3'));
		await waitFor(() => expect(rechercheCourante()).toBe('year=2025&period=2&box=323&activity=3'));
	});

	it('taux net manquant : *Préparer le dépôt* et le bouton XML disent la raison du taux net', async () => {
		m.getVatForm.mockImplementation(async (year: number, period: number) =>
			formulaireTdfn({
				period: { ...formulaireTdfn().period, year, number: period },
				warnings: [{ code: 'VAT_NET_RATE_MISSING', lineId: 24, activityId: 9, date: '2025-03-02', blocking: true }],
			}),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-warnings-net-rate-missing');
		expect(screen.getByTestId('vat-form-xml-blocked-reason').textContent).toContain('Le taux net d’une activité manque');
		expect(screen.getByTestId('vat-form-warnings-set-net-rate').getAttribute('href')).toBe(
			'/settings/vat?activity=9&year=2025#vat-activities',
		);
	});

	it('un échec de lecture des parts ne fait pas échouer le formulaire (M16)', async () => {
		shares.getVatActivityShares.mockRejectedValue(new Error('boom'));
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-activity-shares-unavailable');
		expect(screen.getByTestId('vat-form-view')).toBeTruthy();
	});

	it('année effective : aucun appel aux parts', async () => {
		m.getVatForm.mockImplementation(async (year: number, period: number) =>
			formulaire({ period: { ...formulaire().period, year, number: period } }),
		);
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(shares.getVatActivityShares).not.toHaveBeenCalled();
	});
});

// Story 87-3b (AC-5, sites 3 et 3 bis ; mutations 2, 3 et 14) — la transition à la première période.
describe('VatFormScreen — transition du mode de décompte (87-3b)', () => {
	beforeEach(() => {
		tr.getVatModeTransition.mockImplementation(async (year: number) => ({
			year,
			direction: 'agreed_to_received',
			reason: null,
			entryDate: `${year}-01-01`,
			posted: null,
			proposal: {
				fingerprint: 'f',
				pieces: [{ kind: 'invoice', id: 1, label: 'F-1', due: '10.00', lines: [], regularizations: [] }],
				ignored: [],
				totals: { taxDue: '-0.75', inputTax: '0.00' },
			},
			blockers: [],
			blockingYear: null,
			filedPeriods: [],
			blockingPieces: [],
			pendingYears: [],
			missingFiscalYearDates: [],
		}));
	});

	it('période 1 → panneau monté, en contexte `return` ; période 2 → pas de panneau', async () => {
		const r = rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		const panneau = await screen.findByTestId('vat-mode-transition-panel');
		expect(panneau.dataset.context).toBe('return');
		expect(tr.getVatModeTransition).toHaveBeenCalledWith(2025);
		r.unmount();
		tr.getVatModeTransition.mockClear();
		rendre('/vat?year=2025&period=2');
		await screen.findByTestId('vat-form-view');
		expect(screen.queryByTestId('vat-mode-transition-panel')).toBeNull();
		expect(tr.getVatModeTransition).not.toHaveBeenCalled();
	});

	it('période 1 refusée (`not_registered`) → panneau monté malgré le refus', async () => {
		m.getVatForm.mockRejectedValue(erreur(409, 'VAT_FORM_UNAVAILABLE', { reason: 'not_registered', year: 2025, period: '1' }));
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-unavailable');
		expect(await screen.findByTestId('vat-mode-transition-panel')).toBeTruthy();
	});

	it('formulaire en erreur → panneau monté', async () => {
		m.getVatForm.mockRejectedValue(erreur(500, 'INTERNAL', {}));
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-error');
		expect(await screen.findByTestId('vat-mode-transition-panel')).toBeTruthy();
	});

	it('transition passée depuis le décompte → le formulaire et la concordance de la période sont relus', async () => {
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-form-view');
		expect(m.getVatForm).toHaveBeenCalledTimes(1);
		tr.postVatModeTransition.mockResolvedValueOnce({
			year: 2025,
			direction: 'agreed_to_received',
			reason: null,
			entryDate: '2025-01-01',
			posted: { postedAt: '2025-01-05T08:00:00', postedBy: 'admin', entries: [] },
			proposal: null,
			blockers: [],
			blockingYear: null,
			filedPeriods: [],
			blockingPieces: [],
			pendingYears: [],
			missingFiscalYearDates: [],
		});
		const retours = await import('$lib/features/vat-returns/vat-returns.api');
		await waitFor(() => expect(vi.mocked(retours.listVatReturns)).toHaveBeenCalled());
		const avant = vi.mocked(retours.listVatReturns).mock.calls.length;
		await fireEvent.click(await screen.findByTestId('vat-mode-transition-confirm'));
		await fireEvent.click(await screen.findByTestId('vat-mode-transition-dialog-confirm'));
		await waitFor(() => expect(m.getVatForm).toHaveBeenCalledTimes(2));
		expect(m.getVatForm).toHaveBeenLastCalledWith(2025, 1);
		await waitFor(() => expect(m.getVatConcordance).toHaveBeenCalledTimes(2));
		expect(screen.getByTestId('vat-mode-transition-panel').dataset.state).toBe('posted');
		// Revue P1 (L-2) : la section de dépôt aussi (sa liste relue).
		await waitFor(() => expect(vi.mocked(retours.listVatReturns).mock.calls.length).toBeGreaterThan(avant));
	});

	it('une relecture de la section de dépôt relit le panneau, dont les blocages dépendent d’un dépôt', async () => {
		const retours = await import('$lib/features/vat-returns/vat-returns.api');
		vi.mocked(retours.listVatReturns).mockRejectedValueOnce(erreur(500, 'INTERNAL', {}));
		rendre('/vat?year=2025&period=1');
		await screen.findByTestId('vat-mode-transition-confirm');
		expect(tr.getVatModeTransition).toHaveBeenCalledTimes(1);
		await fireEvent.click(await screen.findByTestId('vat-return-reload'));
		await waitFor(() => expect(tr.getVatModeTransition).toHaveBeenCalledTimes(2));
	});

	it('ordre du DOM : le panneau précède la section de dépôt (site 3 bis)', async () => {
		rendre('/vat?year=2025&period=1');
		const panneau = await screen.findByTestId('vat-mode-transition-panel');
		const depot = await screen.findByTestId('vat-returns-section');
		expect(panneau.compareDocumentPosition(depot) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});
});
