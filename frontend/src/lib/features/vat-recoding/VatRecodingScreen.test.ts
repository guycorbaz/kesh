/**
 * Story 82-3c (AC-1 bis à AC-7, AC-9) — l'écran du recodage : coque à onglets, filtres et
 * borne, aperçu de chaque état, sélecteur de 81-1d par ligne (codes de la date, méthode de
 * l'année, provenance, trois états du choix), sélection et paire, envoi par lots, accusé et
 * rejeu, compte rendu, erreurs globales, réponse perdue, pagination.
 *
 * Codes de test : la fixture du jeu suisse de 81-1d, retrouvés par genre, catégorie et chiffre,
 * jamais par un nom écrit en dur. ⛔ `isApiError` n'est pas mocké : une erreur simulée porte
 * `code` ET `status`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor, cleanup, within } from '@testing-library/svelte';
import type { VatCodeKind, VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { EcritureRecodage, LigneRecodage, PageRecodage } from './vat-recoding.types';

const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/journal-entries/vat-recoding') }));
vi.mock('$app/state', () => ({
	page: {
		get url() {
			return adresse.url;
		},
	},
}));
const gotoMock = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto: gotoMock }));

const api = vi.hoisted(() => ({ listRecodingLines: vi.fn(), applyRecoding: vi.fn() }));
vi.mock('./vat-recoding.api', () => api);
const comptesApi = vi.hoisted(() => ({ fetchAccounts: vi.fn() }));
vi.mock('$lib/features/accounts/accounts.api', () => comptesApi);
const reglagesApi = vi.hoisted(() => ({ getVatSettings: vi.fn() }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => reglagesApi);
const codesApi = vi.hoisted(() => ({ listVatCodes: vi.fn() }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => codesApi);

import VatRecodingScreen from './VatRecodingScreen.svelte';
import VatRecodingLinesTab from './VatRecodingLinesTab.svelte';
import FauxOnglet from './FauxOnglet.test.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { aLaDate, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const DATE = '2024-03-04';
const JEU = aLaDate(jeuSuisse(), DATE);
function trouve(kind: VatCodeKind, cat: string | null, box: number | null): VatCodeResponse {
	const c = JEU.find((x) => x.kind === kind && x.rateCategory === cat && (x.atDate?.formBox ?? x.formBox) === box);
	if (!c) throw new Error(`fixture : ${kind}/${cat}/${box}`);
	return c;
}
/** Impôt préalable sur matériel, taux normal (chiffre 400) : la proposition d'essai. */
const PROPOSE = trouve('purchase', 'normal', 400);
/** Impôt préalable sur investissements, taux normal (chiffre 405) : la correction d'essai. */
const CORRIGE = trouve('purchase', 'normal', 405);
/** Un code hors champ (chiffre 900, genre `outside`). */
const HORS_CHAMP = trouve('outside', null, 900);

const COMPTES = [
	{ id: 60, number: '4000', name: 'Achats', accountType: 'Expense', postable: true, active: true, role: null, defaultVatCodeId: PROPOSE.id },
	{ id: 61, number: '6500', name: 'Frais', accountType: 'Expense', postable: true, active: false, role: null },
	{ id: 5, number: '1020', name: 'Banque', accountType: 'Asset', postable: true, active: true, role: null },
	{ id: 7, number: '1170', name: 'Impôt préalable', accountType: 'Asset', postable: true, active: true, role: 'VatRecoverable' },
	{ id: 8, number: '4', name: 'Charges', accountType: 'Expense', postable: false, active: true, role: null },
];

function ligne(lineId: number, over: Partial<LigneRecodage> = {}): LigneRecodage {
	return {
		lineId,
		lineOrder: 1,
		accountId: 60,
		accountNumber: '4000',
		debit: '100.00',
		credit: '0.00',
		candidate: true,
		proposal: { vatCodeId: PROPOSE.id, source: 'account', group: 1 },
		...over,
	};
}
function contrepartie(lineId: number): LigneRecodage {
	return ligne(lineId, { lineOrder: 2, accountId: 5, accountNumber: '1020', debit: '0.00', credit: '100.00', candidate: false, proposal: undefined });
}
function ecriture(id: number, over: Partial<EcritureRecodage> = {}): EcritureRecodage {
	return {
		entryId: id,
		entryNumber: id - 100,
		entryDate: DATE,
		journal: 'Achats',
		description: `Écriture ${id}`,
		version: 3,
		reversesEntryId: null,
		reversesEntryNumber: null,
		reversedByEntryId: null,
		reversedByEntryNumber: null,
		vatAttributes: { verdict: 'allowed', cause: null },
		fxRevaluation: false,
		check: { warnings: [] },
		lines: [ligne(id * 10), contrepartie(id * 10 + 1)],
		...over,
	};
}
function pageDe(entries: EcritureRecodage[], over: Partial<PageRecodage> = {}): PageRecodage {
	return { firstAssessedYear: 2024, totals: { linesWithoutCode: 1834 }, entries, nextCursor: null, ...over };
}
const erreur = (code: string, status: number, details?: Record<string, unknown>, message = 'Refus du serveur.') => ({
	code,
	status,
	message,
	details,
});

function connecter(role: 'Admin' | 'Comptable') {
	authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 });
}

beforeEach(() => {
	adresse.url = new URL('http://localhost/journal-entries/vat-recoding');
	connecter('Admin');
	comptesApi.fetchAccounts.mockResolvedValue(COMPTES);
	reglagesApi.getVatSettings.mockResolvedValue({
		registrations: [],
		years: [{ year: 2024, method: 'effective' }],
		rules: {},
	});
	codesApi.listVatCodes.mockImplementation(async (date: string) => aLaDate(jeuSuisse(), date));
	api.listRecodingLines.mockResolvedValue(pageDe([ecriture(401)]));
	api.applyRecoding.mockResolvedValue({ accepted: [], failed: [] });
});
afterEach(async () => {
	cleanup();
	vi.clearAllMocks();
	await authState.logout();
});

async function afficher(): Promise<void> {
	await fireEvent.click(screen.getByTestId('vat-recoding-show'));
	await waitFor(() => expect(screen.queryByTestId('vat-recoding-total')).not.toBeNull());
}
async function pret(lineId: number) {
	await waitFor(() => expect((screen.getByTestId(`vat-recoding-${lineId}-vat-code`) as HTMLInputElement).disabled).toBe(false));
}
const caseDe = (lineId: number) => screen.getByTestId(`vat-recoding-line-check-${lineId}`) as HTMLInputElement;
const champDe = (lineId: number) => screen.getByTestId(`vat-recoding-${lineId}-vat-code`) as HTMLInputElement;
async function choisirCode(lineId: number, code: VatCodeResponse) {
	await fireEvent.click(champDe(lineId));
	const autres = screen.queryByTestId(`vat-recoding-${lineId}-vat-code-others`);
	if (!screen.queryByTestId(`vat-recoding-${lineId}-vat-code-option-${code.code}`) && autres) {
		await fireEvent.mouseDown(autres);
	}
	await fireEvent.mouseDown(screen.getByTestId(`vat-recoding-${lineId}-vat-code-option-${code.code}`));
}
async function choisirAucune(lineId: number) {
	await fireEvent.click(champDe(lineId));
	await fireEvent.mouseDown(screen.getByTestId(`vat-recoding-${lineId}-vat-code-none`));
}

describe('coque à onglets (AC-1 bis)', () => {
	it('un seul onglet : aucune barre ; `?vue` inconnue retombe sur `lignes`', () => {
		adresse.url = new URL('http://localhost/journal-entries/vat-recoding?vue=inconnue');
		// Story 82-4b (C-82-4b-9) : la table réelle porte deux onglets ; l'assertion se joue sur
		// une table d'un seul onglet, injectée (seul son montage change).
		render(VatRecodingScreen, {
			onglets: [{ id: 'lignes', libelle: () => 'Lignes', composant: VatRecodingLinesTab }],
		});
		expect(screen.queryByRole('tablist')).toBeNull();
		expect(screen.getByTestId('vat-recoding-panel-lignes').hidden).toBe(false);
	});

	it('deux onglets : patron ARIA, un seul onglet dans l’ordre de tabulation', () => {
		render(VatRecodingScreen, {
			onglets: [
				{ id: 'lignes', libelle: () => 'Lignes', composant: VatRecodingLinesTab },
				{ id: 'faux', libelle: () => 'Faux', composant: FauxOnglet },
			],
		});
		const tabs = screen.getAllByRole('tab');
		expect(tabs.map((t) => t.getAttribute('aria-selected'))).toEqual(['true', 'false']);
		expect(tabs.map((t) => t.tabIndex)).toEqual([0, -1]);
		expect(screen.getByTestId('vat-recoding-panel-lignes').getAttribute('role')).toBe('tabpanel');
		expect(screen.getByTestId('vat-recoding-panel-lignes').getAttribute('aria-labelledby')).toBe('vat-recoding-tab-lignes');
		fireEvent.keyDown(tabs[0], { key: 'ArrowRight' });
		expect(gotoMock).toHaveBeenCalled();
		expect(String(gotoMock.mock.calls[0][0])).toContain('vue=faux');
	});

	it('après une application, la coque vide les résultats de l’autre onglet — dans les deux sens', async () => {
		api.applyRecoding.mockResolvedValue({ accepted: [{ entryId: 401, version: 4, lines: [] }], failed: [] });
		render(VatRecodingScreen, {
			onglets: [
				{ id: 'lignes', libelle: () => 'Lignes', composant: VatRecodingLinesTab },
				{ id: 'faux', libelle: () => 'Faux', composant: FauxOnglet },
			],
		});
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await waitFor(() => expect(screen.getByTestId('faux-remise').textContent).toBe('1'));
		expect(screen.getByTestId('faux-resultat').textContent).toBe('');

		// Sens inverse : le faux onglet applique, la page et le compte rendu des lignes se vident.
		expect(screen.queryByTestId('vat-recoding-report')).not.toBeNull();
		await fireEvent.click(screen.getByTestId('faux-appliquer'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-total')).toBeNull());
		expect(screen.queryByTestId('vat-recoding-report')).toBeNull();
	});
});

describe('filtres et borne (AC-2)', () => {
	it('défaut : l’année civile en cours ; aucun appel avant « Afficher »', async () => {
		render(VatRecodingScreen);
		const annee = new Date().getFullYear();
		expect((screen.getByTestId('vat-recoding-from') as HTMLInputElement).value).toBe(`${annee}-01-01`);
		expect((screen.getByTestId('vat-recoding-to') as HTMLInputElement).value).toBe(`${annee}-12-31`);
		await new Promise((r) => setTimeout(r, 0));
		expect(api.listRecodingLines).not.toHaveBeenCalled();
	});

	it('comptes : imputables, hors rôle de TVA, archivés compris et marqués ; cochés envoyés', async () => {
		render(VatRecodingScreen);
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-account-60')).not.toBeNull());
		expect(screen.queryByTestId('vat-recoding-account-7')).toBeNull();
		expect(screen.queryByTestId('vat-recoding-account-8')).toBeNull();
		expect(screen.getByTestId('vat-recoding-account-61').closest('label')?.textContent).toContain('archivé');
		await fireEvent.input(screen.getByTestId('vat-recoding-accounts-search'), { target: { value: '65' } });
		expect(screen.queryByTestId('vat-recoding-account-60')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-recoding-account-61'));
		await afficher();
		expect(api.listRecodingLines).toHaveBeenCalledWith(expect.objectContaining({ accountIds: [61], cursor: null, limit: 50 }));
	});

	it('total du filtre', async () => {
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-total').textContent).toContain('1834');
	});

	it('400 de borne : la phrase de l’année et le bouton qui pose aussi `to`', async () => {
		api.listRecodingLines.mockRejectedValueOnce(erreur('VAT_RECODING_BEFORE_FIRST_YEAR', 400, { firstAssessedYear: 2030 }));
		render(VatRecodingScreen);
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		const borne = await screen.findByTestId('vat-recoding-bound');
		expect(borne.textContent).toContain('2030');
		expect(screen.getByTestId('vat-recoding-bound-apply').textContent).toContain('01.01.2030');
		await fireEvent.click(screen.getByTestId('vat-recoding-bound-apply'));
		expect((screen.getByTestId('vat-recoding-from') as HTMLInputElement).value).toBe('2030-01-01');
		expect((screen.getByTestId('vat-recoding-to') as HTMLInputElement).value).toBe('2030-12-31');
		expect(screen.queryByTestId('vat-recoding-bound')).toBeNull();
	});

	it('firstAssessedYear: null (années réglées sans inscription) : la phrase de l’inscription, jamais « réglez d’abord »', async () => {
		api.listRecodingLines.mockResolvedValueOnce(pageDe([], { firstAssessedYear: null, totals: { linesWithoutCode: 0 } }));
		render(VatRecodingScreen);
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		const msg = await screen.findByTestId('vat-recoding-no-year');
		expect(msg.textContent).toContain('Aucune année de TVA réglée n’est couverte par une inscription');
		expect(msg.textContent).not.toContain('réglez d’abord');
		expect(screen.getByTestId('vat-recoding-no-year-link').getAttribute('href')).toBe('/settings/vat');
		expect(screen.queryByTestId('vat-recoding-total')).toBeNull();
	});

	it('liste vide : le lien vers les codes par défaut des comptes (82-3a)', async () => {
		api.listRecodingLines.mockResolvedValueOnce(pageDe([], { totals: { linesWithoutCode: 0 } }));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-defaults-link').getAttribute('href')).toBe('/accounts/vat-defaults');
	});

	it('autre 400 : le message du serveur, sous le formulaire', async () => {
		api.listRecodingLines.mockRejectedValueOnce(erreur('VALIDATION_ERROR', 400, undefined, 'to : la fin précède le début'));
		render(VatRecodingScreen);
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		expect((await screen.findByTestId('vat-recoding-error')).textContent).toBe('to : la fin précède le début');
	});
});

describe('aperçu, écriture par écriture (AC-3)', () => {
	it('date suisse, numéro en lien (nouvel onglet), toutes les lignes, code actuel de la contrepartie', async () => {
		const e = ecriture(401);
		e.lines[1] = { ...e.lines[1], vat: { codeId: 99999, role: 'base', group: 1 } };
		api.listRecodingLines.mockResolvedValueOnce(pageDe([e]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-entry-date-401').textContent).toBe('04.03.2024');
		const lien = screen.getByTestId('vat-recoding-entry-link-401');
		expect(lien.getAttribute('href')).toBe('/journal-entries/401');
		expect(lien.getAttribute('target')).toBe('_blank');
		expect(screen.getByTestId('vat-recoding-line-code-4011').textContent).toBe('#99999');
	});

	it('case décochée au départ ; sélecteur réglé par ligne (provenance du compte, codes de la date)', async () => {
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		expect(caseDe(4010).checked).toBe(false);
		expect(caseDe(4010).disabled).toBe(false);
		expect(champDe(4010).value).toContain('Selon compte');
		expect(champDe(4010).value).toContain(`${PROPOSE.code} · 400`);
		expect(codesApi.listVatCodes).toHaveBeenCalledWith(DATE);
	});

	it('noms accessibles distincts de la case et du sélecteur', async () => {
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		expect(caseDe(4010).getAttribute('aria-label')).toBe('Recoder la ligne 1 de l’écriture n° 301');
		expect(champDe(4010).getAttribute('aria-label')).toBe('Code TVA de la ligne 1 de l’écriture n° 301');
	});

	it('un seul chargement par date : deux écritures de même date, une d’une autre date', async () => {
		api.listRecodingLines.mockResolvedValueOnce(
			pageDe([ecriture(401), ecriture(402), ecriture(403, { entryDate: '2024-05-06' })]),
		);
		render(VatRecodingScreen);
		await afficher();
		await pret(4030);
		expect(codesApi.listVatCodes.mock.calls.map((c) => c[0]).sort()).toEqual([DATE, '2024-05-06']);
	});

	it('sélecteurs et cases désactivés tant que les codes de la date chargent, avec un hint', async () => {
		let resoudre: (v: VatCodeResponse[]) => void = () => {};
		codesApi.listVatCodes.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		render(VatRecodingScreen);
		await afficher();
		expect(champDe(4010).disabled).toBe(true);
		expect(caseDe(4010).disabled).toBe(true);
		expect(screen.getByTestId('vat-recoding-4010-vat-code-hint').textContent).toBe('Chargement des codes…');
		expect(champDe(4010).value).toBe(`#${PROPOSE.id}`);
		resoudre(JEU);
		await pret(4010);
	});

	it('sélecteurs désactivés tant que la lecture des réglages est en vol', async () => {
		let resoudre: (v: unknown) => void = () => {};
		reglagesApi.getVatSettings.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		render(VatRecodingScreen);
		await afficher();
		await new Promise((r) => setTimeout(r, 10));
		expect(champDe(4010).disabled).toBe(true);
		resoudre({ registrations: [], years: [], rules: {} });
		await pret(4010);
	});

	it('échec du chargement : « Réessayer » de l’écriture relance sa date', async () => {
		codesApi.listVatCodes.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0));
		render(VatRecodingScreen);
		await afficher();
		const bouton = await screen.findByTestId('vat-recoding-entry-retry-401');
		expect(screen.getByTestId('vat-recoding-4010-vat-code-hint').textContent).toContain('n’ont pas pu être chargés');
		expect(bouton.getAttribute('aria-label')).toContain('n° 301');
		await fireEvent.click(bouton);
		await pret(4010);
		expect(codesApi.listVatCodes).toHaveBeenLastCalledWith(DATE);
	});

	it('méthode de l’année au sélecteur : en TDFN, un code de la seule méthode effective n’est pas offert', async () => {
		reglagesApi.getVatSettings.mockResolvedValue({ registrations: [], years: [{ year: 2024, method: 'net_tax_rate' }], rules: {} });
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(champDe(4010));
		const autres = screen.queryByTestId('vat-recoding-4010-vat-code-others');
		if (autres) await fireEvent.mouseDown(autres);
		expect(screen.queryByTestId(`vat-recoding-4010-vat-code-option-${CORRIGE.code}`)).toBeNull();
		expect(screen.queryByTestId(`vat-recoding-4010-vat-code-option-${HORS_CHAMP.code}`)).not.toBeNull();
	});

	it('NOT_ASSESSED : genre hors champ en tête, raison dite sous le sélecteur, case non activable sans code', async () => {
		const e = ecriture(401);
		e.lines[0] = ligne(4010, { proposal: { vatCodeId: null, reason: 'NOT_ASSESSED' } });
		api.listRecodingLines.mockResolvedValueOnce(pageDe([e]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		expect(screen.getByTestId('vat-recoding-line-reason-4010').textContent).toContain('hors assujettissement');
		expect(caseDe(4010).disabled).toBe(true);
		await fireEvent.click(champDe(4010));
		const options = Array.from(document.querySelectorAll('#vat-recoding-4010-vat-code-listbox [role="option"]'));
		const premiereOption = options.find((o) => o.getAttribute('data-testid')?.includes('-option-'));
		const codePremier = premiereOption?.getAttribute('data-testid')?.split('-option-')[1];
		expect(JEU.find((x) => x.code === codePremier)?.kind).toBe('outside');
	});

	it('choix à trois états : un code coche ; « Aucune » décoche, ne remontre pas la proposition, case non activable', async () => {
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await choisirCode(4010, CORRIGE);
		expect(caseDe(4010).checked).toBe(true);
		expect(champDe(4010).value).not.toContain('Selon compte');
		await choisirAucune(4010);
		expect(caseDe(4010).checked).toBe(false);
		expect(caseDe(4010).disabled).toBe(true);
		expect(champDe(4010).value).toBe('Aucune');
		expect(screen.getByTestId('vat-recoding-apply').hasAttribute('disabled')).toBe(true);
	});

	it('NO_DEFAULT : la raison et le lien vers 82-3a ; un code choisi coche la ligne', async () => {
		const e = ecriture(401);
		e.lines[0] = ligne(4010, { proposal: { vatCodeId: null, reason: 'NO_DEFAULT' } });
		api.listRecodingLines.mockResolvedValueOnce(pageDe([e]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		const r = screen.getByTestId('vat-recoding-line-reason-4010');
		expect(r.textContent).toContain('Compte sans code par défaut');
		expect(r.querySelector('a')?.getAttribute('href')).toBe('/accounts/vat-defaults');
		expect(champDe(4010).value).toBe('Aucune');
		await choisirCode(4010, CORRIGE);
		expect(caseDe(4010).checked).toBe(true);
	});

	it('raisons d’écriture : dites une fois ; aucun sélecteur pour RECEIVED_MODE et NET_RATE_VAT_LINE', async () => {
		const recu = ecriture(401, {
			lines: [
				ligne(4010, { proposal: { vatCodeId: null, reason: 'RECEIVED_MODE' } }),
				ligne(4012, { lineOrder: 3, proposal: { vatCodeId: null, reason: 'RECEIVED_MODE' } }),
				contrepartie(4011),
			],
		});
		const tdfn = ecriture(402, { lines: [ligne(4020, { proposal: { vatCodeId: null, reason: 'NET_RATE_VAT_LINE' } })] });
		const partiel = ecriture(403, {
			lines: [
				ligne(4030, { proposal: { vatCodeId: null, reason: 'ENTRY_PARTLY_CODED' } }),
				ligne(4032, { lineOrder: 2, proposal: { vatCodeId: null, reason: 'ENTRY_PARTLY_CODED' } }),
			],
		});
		const apparier = ecriture(404, { lines: [ligne(4040, { proposal: { vatCodeId: null, reason: 'VAT_LINE_TO_PAIR' } })] });
		api.listRecodingLines.mockResolvedValueOnce(pageDe([recu, tdfn, partiel, apparier]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4030);
		expect(screen.getByTestId('vat-recoding-entry-reason-401').textContent).toContain('contre-prestations reçues');
		expect(screen.queryByTestId('vat-recoding-4010-vat-code')).toBeNull();
		expect(screen.queryByTestId('vat-recoding-line-check-4010')).toBeNull();
		expect(screen.queryByTestId('vat-recoding-4020-vat-code')).toBeNull();
		expect(screen.getByTestId('vat-recoding-entry-401').getAttribute('data-state')).toBe('allowed');
		const p = screen.getByTestId('vat-recoding-entry-403');
		expect(within(p).getAllByText(/porte déjà des lignes codées/)).toHaveLength(1);
		expect(screen.queryByTestId('vat-recoding-4030-vat-code')).not.toBeNull();
		expect(screen.queryByTestId('vat-recoding-4040-vat-code')).not.toBeNull();
		expect(screen.getByTestId('vat-recoding-entry-reason-404').textContent).toContain('appariement');
	});

	it('rendu de chaque état : gel (cause et remède), réévaluation, refus à blanc, verrou (Admin), permis', async () => {
		const clos = ecriture(401, {
			vatAttributes: { verdict: 'refused', cause: { code: 'FISCAL_YEAR_CLOSED', label: '2023', details: { fiscalYearName: '2023' } } },
		});
		const fx = ecriture(402, { fxRevaluation: true });
		const aBlanc = ecriture(403, { check: { refusal: { code: 'VAT_SALE_CODE_ON_EXPENSE_DEBIT', line: 1, group: 1 } } });
		const verrou = ecriture(404, {
			vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: '2024-06-30', details: { through: '2024-06-30' } } },
		});
		api.listRecodingLines.mockResolvedValueOnce(pageDe([clos, fx, aBlanc, verrou, ecriture(405)]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4050);
		const c = screen.getByTestId('vat-recoding-entry-cause-401');
		expect(c.textContent).toContain('L’exercice 2023 est clôturé.');
		expect(c.textContent).toContain('en commençant par le plus récent.');
		expect(screen.getByTestId('vat-recoding-entry-401').getAttribute('aria-describedby')).toBe('vat-recoding-entry-401-cause');
		expect(caseDe(4010).disabled).toBe(true);
		expect(champDe(4010).disabled).toBe(true);
		expect(screen.getByTestId('vat-recoding-entry-cause-402').textContent).toContain('réévaluation de change');
		expect(screen.getByTestId('vat-recoding-entry-cause-403').textContent).toContain('Ligne 1');
		expect(caseDe(4030).disabled).toBe(true);
		expect(champDe(4030).disabled).toBe(false);
		expect(screen.getByTestId('vat-recoding-entry-locked-404').textContent).toContain('à confirmer');
		expect(screen.getByTestId('vat-recoding-entry-cause-404').textContent).toContain('30.06.2024');
		expect(caseDe(4040).disabled).toBe(false);
		expect(caseDe(4050).disabled).toBe(false);
		// Le refus à blanc se libère au changement de code.
		await choisirCode(4030, CORRIGE);
		expect(caseDe(4030).disabled).toBe(false);
		expect(caseDe(4030).checked).toBe(true);
		// « Tout sélectionner » ne coche jamais une écriture grisée.
		await fireEvent.click(screen.getByTestId('vat-recoding-select-all'));
		expect(caseDe(4010).checked).toBe(false);
		expect(caseDe(4050).checked).toBe(true);
	});

	it('Comptable : période verrouillée — la phrase, cases et sélecteurs désactivés', async () => {
		connecter('Comptable');
		api.listRecodingLines.mockResolvedValueOnce(
			pageDe([
				ecriture(404, {
					vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: null, details: { through: '2024-06-30' } } },
				}),
			]),
		);
		render(VatRecodingScreen);
		await afficher();
		await waitFor(() => expect(screen.getByTestId('vat-recoding-entry-cause-404').textContent).toContain('Seul un Administrateur'));
		expect(caseDe(4040).disabled).toBe(true);
		expect(champDe(4040).disabled).toBe(true);
	});

	const refusSousVerrou = () =>
		ecriture(406, {
			vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: null, details: { through: '2024-06-30' } } },
			check: { refusal: { code: 'VAT_SALE_CODE_ON_EXPENSE_DEBIT', line: 1, group: 1 } },
		});

	it('refus à blanc sous un verrou, Comptable : le motif et la phrase du verrou, jamais « Changez le code »', async () => {
		connecter('Comptable');
		api.listRecodingLines.mockResolvedValueOnce(pageDe([refusSousVerrou()]));
		render(VatRecodingScreen);
		await afficher();
		const c = await screen.findByTestId('vat-recoding-entry-cause-406');
		expect(c.textContent).toContain('Ligne 1');
		expect(c.textContent).toContain('Seul un Administrateur');
		expect(c.textContent).not.toContain('Changez le code');
		expect(caseDe(4060).disabled).toBe(true);
	});

	it('refus à blanc sous un verrou, Administrateur : la pastille « à confirmer » avec le motif', async () => {
		api.listRecodingLines.mockResolvedValueOnce(pageDe([refusSousVerrou()]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4060);
		expect(screen.getByTestId('vat-recoding-entry-locked-406').textContent).toContain('à confirmer');
		const c = screen.getByTestId('vat-recoding-entry-cause-406');
		expect(c.textContent).toContain('Changez le code');
		expect(c.textContent).toContain('30.06.2024');
	});

	it('verdict refusé sans cause : la cause liée n’est jamais vide', async () => {
		api.listRecodingLines.mockResolvedValueOnce(pageDe([ecriture(407, { vatAttributes: { verdict: 'refused', cause: null } })]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-entry-cause-407').textContent?.trim()).not.toBe('');
	});

	it('avertissement à found nul : note neutre ; compteur N, M, K', async () => {
		const avert = ecriture(401, {
			check: { warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 1, expected: '8.10', found: '0.00' }] },
		});
		api.listRecodingLines.mockResolvedValueOnce(pageDe([avert, ecriture(402)]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4020);
		const note = screen.getByTestId('vat-recoding-entry-warning-401-0');
		expect(note.getAttribute('role')).toBe('note');
		expect(note.textContent).toContain('ne porte pas de ligne de TVA');
		await fireEvent.click(screen.getByTestId('vat-recoding-select-all'));
		expect(screen.getByTestId('vat-recoding-counter').textContent).toBe(
			'Lignes sélectionnées : 2 · écritures : 2 · dont avec avertissement : 1',
		);
		expect(screen.getByTestId('vat-recoding-counter').getAttribute('aria-live')).toBe('polite');
	});

	it('paire contre-passée : cocher propage, décocher non', async () => {
		const a = ecriture(401, { reversedByEntryId: 402, reversedByEntryNumber: 302 });
		const b = ecriture(402, { reversesEntryId: 401, reversesEntryNumber: 301 });
		api.listRecodingLines.mockResolvedValueOnce(pageDe([a, b]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4020);
		expect(screen.getByTestId('vat-recoding-entry-pair-401').textContent).toContain('Contre-passée par n° 302');
		expect(screen.getByTestId('vat-recoding-entry-pair-402').textContent).toContain('Contre-passe n° 301');
		await fireEvent.click(caseDe(4010));
		expect(caseDe(4020).checked).toBe(true);
		await fireEvent.click(caseDe(4010));
		expect(caseDe(4010).checked).toBe(false);
		expect(caseDe(4020).checked).toBe(true);
	});

	it('paire dont l’autre est hors de la page : la phrase le dit, sans bloquer', async () => {
		api.listRecodingLines.mockResolvedValueOnce(pageDe([ecriture(401, { reversedByEntryId: 999, reversedByEntryNumber: 899 })]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-entry-pair-401').textContent).toContain(
			'Sa contre-passation n° 899 est à recoder aussi.',
		);
	});
});

describe('envoi, accusé, compte rendu (AC-4 à AC-6)', () => {
	it('corps : version de l’aperçu, code corrigé ; double clic = un seul envoi ; la liste se relit', async () => {
		let resoudre: (v: unknown) => void = () => {};
		api.applyRecoding.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await choisirCode(4010, CORRIGE);
		const bouton = screen.getByTestId('vat-recoding-apply');
		await fireEvent.click(bouton);
		await fireEvent.click(bouton);
		expect(api.applyRecoding).toHaveBeenCalledTimes(1);
		expect(api.applyRecoding).toHaveBeenCalledWith({
			entries: [{ entryId: 401, version: 3, lines: [{ lineId: 4010, vatCodeId: CORRIGE.id }] }],
			acknowledgeClosedPeriods: false,
		});
		expect(bouton.hasAttribute('disabled')).toBe(true);
		resoudre({ accepted: [{ entryId: 401, version: 4, lines: [{ lineId: 4010, vatCodeId: CORRIGE.id, group: 1 }] }], failed: [] });
		await waitFor(() => expect(screen.getByTestId('vat-recoding-report-summary').textContent).toContain('Écritures recodées : 1'));
		expect(api.listRecodingLines).toHaveBeenCalledTimes(2);
		expect(api.listRecodingLines.mock.calls[1][0].cursor).toBeNull();
	});

	it('accusé : confirmation avant l’envoi (nombre, borne, plage) ; Annuler n’envoie rien ; Confirmer envoie avec l’accusé', async () => {
		const verrou = ecriture(404, {
			vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: null, details: { through: '2024-06-30' } } },
		});
		api.listRecodingLines.mockResolvedValue(pageDe([verrou]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4040);
		await fireEvent.click(caseDe(4040));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		const d = await screen.findByTestId('vat-recoding-ack-dialog');
		expect(within(d).getByTestId('vat-recoding-ack-count').textContent).toContain('1');
		expect(within(d).getByTestId('vat-recoding-ack-through').textContent).toContain('30.06.2024');
		expect(within(d).getByTestId('vat-recoding-ack-range').textContent).toContain('04.03.2024');
		await fireEvent.click(within(d).getByTestId('vat-recoding-ack-cancel'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-ack-dialog')).toBeNull());
		expect(api.applyRecoding).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await fireEvent.click(await screen.findByTestId('vat-recoding-ack-confirm'));
		await waitFor(() => expect(api.applyRecoding).toHaveBeenCalledTimes(1));
		expect(api.applyRecoding.mock.calls[0][0].acknowledgeClosedPeriods).toBe(true);
	});

	it('compte rendu avec refus, puis rejeu de l’accusé avec le corps conservé', async () => {
		api.listRecodingLines.mockResolvedValue(pageDe([ecriture(401), ecriture(402)]));
		api.applyRecoding
			.mockResolvedValueOnce({
				accepted: [{ entryId: 402, version: 4, lines: [] }],
				failed: [
					{
						entryId: 401,
						errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD',
						details: { entryCount: 1, fiscalYears: ['Exercice 2024'], lockedThrough: '2024-06-30' },
					},
				],
			})
			.mockResolvedValueOnce({ accepted: [{ entryId: 401, version: 4, lines: [] }], failed: [] });
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await choisirCode(4010, CORRIGE);
		await fireEvent.click(caseDe(4020));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		const refus = await screen.findByTestId('vat-recoding-report-refused-401');
		expect(refus.textContent).toContain('n° 301');
		expect(refus.textContent).toContain('période est verrouillée');
		expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures recodées : 1 · refusées : 1');
		await fireEvent.click(screen.getByTestId('vat-recoding-report-replay'));
		const d = await screen.findByTestId('vat-recoding-ack-dialog');
		expect(within(d).getByTestId('vat-recoding-ack-fiscal-years').textContent).toContain('Exercice 2024');
		await fireEvent.click(within(d).getByTestId('vat-recoding-ack-confirm'));
		await waitFor(() => expect(api.applyRecoding).toHaveBeenCalledTimes(2));
		expect(api.applyRecoding.mock.calls[1][0]).toEqual({
			entries: [{ entryId: 401, version: 3, lines: [{ lineId: 4010, vatCodeId: CORRIGE.id }] }],
			acknowledgeClosedPeriods: true,
		});
		// Le compte rendu du rejeu cumule le premier envoi (402) et le rejeu (401).
		await waitFor(() =>
			expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures recodées : 2 · refusées : 0'),
		);
		expect(screen.queryByTestId('vat-recoding-report-refused-401')).toBeNull();
	});

	it('rejeu en erreur globale : l’écriture rejouée garde son refus et « Confirmer et réessayer »', async () => {
		api.listRecodingLines.mockResolvedValue(pageDe([ecriture(401), ecriture(402)]));
		api.applyRecoding
			.mockResolvedValueOnce({
				accepted: [{ entryId: 402, version: 4, lines: [] }],
				failed: [
					{
						entryId: 401,
						errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD',
						details: { entryCount: 1, fiscalYears: ['Exercice 2024'], lockedThrough: '2024-06-30' },
					},
				],
			})
			.mockRejectedValueOnce(erreur('INTERNAL_ERROR', 500, undefined, 'Erreur interne.'));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(caseDe(4020));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await screen.findByTestId('vat-recoding-report-refused-401');
		await fireEvent.click(screen.getByTestId('vat-recoding-report-replay'));
		await fireEvent.click(await screen.findByTestId('vat-recoding-ack-confirm'));
		await waitFor(() => expect(api.applyRecoding).toHaveBeenCalledTimes(2));
		const g = await screen.findByTestId('vat-recoding-report-replay-global-error');
		expect(g.textContent).toContain('Au nouvel essai :');
		expect(g.textContent).toContain('Erreur interne.');
		expect(screen.queryByTestId('vat-recoding-report-global-error')).toBeNull();
		expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures recodées : 1 · refusées : 1');
		expect(screen.queryByTestId('vat-recoding-report-refused-401')).not.toBeNull();
		expect(screen.queryByTestId('vat-recoding-report-replay')).not.toBeNull();
	});

	it('région vivante du compte rendu montée avant lui : le compte rendu y apparaît', async () => {
		render(VatRecodingScreen);
		const region = screen.getByTestId('vat-recoding-report-live');
		expect(region.getAttribute('aria-live')).toBe('polite');
		expect(region.getAttribute('role')).toBe('status');
		expect(within(region).queryByTestId('vat-recoding-report')).toBeNull();
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await waitFor(() => expect(within(region).queryByTestId('vat-recoding-report')).not.toBeNull());
	});

	it('…_ADMIN_ONLY : aucun rejeu, le motif du code', async () => {
		api.applyRecoding.mockResolvedValueOnce({
			accepted: [],
			failed: [{ entryId: 401, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY', details: { entryCount: 1, fiscalYears: [], lockedThrough: null } }],
		});
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		expect((await screen.findByTestId('vat-recoding-report-refused-401')).textContent).toContain('Seul un Administrateur');
		expect(screen.queryByTestId('vat-recoding-report-replay')).toBeNull();
	});

	it('paire recodée d’un seul côté : le compte rendu le signale', async () => {
		const a = ecriture(401, { reversedByEntryId: 402, reversedByEntryNumber: 302 });
		const b = ecriture(402, { reversesEntryId: 401, reversesEntryNumber: 301 });
		api.listRecodingLines.mockResolvedValue(pageDe([a, b]));
		api.applyRecoding.mockResolvedValueOnce({ accepted: [{ entryId: 401, version: 4, lines: [] }], failed: [] });
		render(VatRecodingScreen);
		await afficher();
		await pret(4020);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(caseDe(4020));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		expect((await screen.findByTestId('vat-recoding-report-pair-401')).textContent).toBe(
			'La contre-passation n° 302 n’a pas été recodée.',
		);
	});

	it('erreur globale : les lots restants ne partent pas, le compte rendu le dit avec le nombre recodé', async () => {
		const beaucoup = Array.from({ length: 401 }, (_, i) => ecriture(1000 + i));
		api.listRecodingLines.mockResolvedValue(pageDe(beaucoup, { totals: { linesWithoutCode: 401 } }));
		api.applyRecoding
			.mockResolvedValueOnce({ accepted: beaucoup.slice(0, 200).map((e) => ({ entryId: e.entryId, version: 4, lines: [] })), failed: [] })
			.mockRejectedValueOnce(erreur('INTERNAL_ERROR', 500, undefined, 'Erreur interne.'));
		render(VatRecodingScreen);
		await afficher();
		await pret(10000);
		await fireEvent.click(screen.getByTestId('vat-recoding-select-all'));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		const g = await screen.findByTestId('vat-recoding-report-global-error');
		expect(g.textContent).toContain('Erreur interne.');
		expect(api.applyRecoding).toHaveBeenCalledTimes(2);
		expect(screen.getByTestId('vat-recoding-report-summary').textContent).toContain('Écritures recodées : 200');
		expect(g.textContent).toContain('Les lots suivants n’ont pas été envoyés.');
	});

	it('réponse perdue : aucun renvoi, le compte rendu le dit, la liste se relit', async () => {
		api.applyRecoding.mockRejectedValueOnce(erreur('TIMEOUT', 0));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		expect((await screen.findByTestId('vat-recoding-report-lost')).textContent).toContain('est inconnu');
		expect(api.applyRecoding).toHaveBeenCalledTimes(1);
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(2));
	});
});

describe('pagination (AC-7)', () => {
	it('suivante par nextCursor, précédente par la pile ; page plus courte que limit avec nextCursor', async () => {
		api.listRecodingLines
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }))
			.mockResolvedValueOnce(pageDe([ecriture(402)], { nextCursor: 'c3' }))
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-next').hasAttribute('disabled')).toBe(false);
		expect(screen.getByTestId('vat-recoding-prev').hasAttribute('disabled')).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-recoding-next'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-entry-402')).not.toBeNull());
		expect(api.listRecodingLines.mock.calls[1][0].cursor).toBe('c2');
		await fireEvent.click(screen.getByTestId('vat-recoding-prev'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-entry-401')).not.toBeNull());
		expect(api.listRecodingLines.mock.calls[2][0].cursor).toBeNull();
	});

	it('sélection non vide : changer de page se confirme et vide la sélection', async () => {
		api.listRecodingLines
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }))
			.mockResolvedValueOnce(pageDe([ecriture(402)]));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-next'));
		expect(api.listRecodingLines).toHaveBeenCalledTimes(1);
		await fireEvent.click(screen.getByTestId('vat-recoding-page-confirm-yes'));
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(2));
	});

	it('écritures par page : 50, 100, 200 ; le choix relit la première page', async () => {
		render(VatRecodingScreen);
		await afficher();
		const sel = screen.getByTestId('vat-recoding-limit') as HTMLSelectElement;
		expect(Array.from(sel.options).map((o) => o.value)).toEqual(['50', '100', '200']);
		await fireEvent.change(sel, { target: { value: '200' } });
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(2));
		expect(api.listRecodingLines.mock.calls[1][0].limit).toBe(200);
	});

	it('filtre changé sans « Afficher » : suivante, taille de page et relecture gardent le filtre de la page affichée', async () => {
		api.listRecodingLines
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }))
			.mockResolvedValueOnce(pageDe([ecriture(402)], { nextCursor: null }))
			.mockResolvedValue(pageDe([ecriture(402)], { nextCursor: null }));
		api.applyRecoding.mockResolvedValueOnce({ accepted: [{ entryId: 402, version: 4, lines: [] }], failed: [] });
		render(VatRecodingScreen);
		await afficher();
		const premier = api.listRecodingLines.mock.calls[0][0];
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-account-60')).not.toBeNull());
		await fireEvent.change(screen.getByTestId('vat-recoding-from'), { target: { value: '2020-01-01' } });
		await fireEvent.click(screen.getByTestId('vat-recoding-account-60'));
		await fireEvent.click(screen.getByTestId('vat-recoding-next'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-entry-402')).not.toBeNull());
		expect(api.listRecodingLines.mock.calls[1][0]).toEqual({ ...premier, cursor: 'c2' });
		// Relecture après une application : même filtre, curseur de la page affichée.
		await pret(4020);
		await fireEvent.click(caseDe(4020));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(3));
		expect(api.listRecodingLines.mock.calls[2][0]).toEqual({ ...premier, cursor: 'c2' });
		// Taille de page : la première page du filtre affiché.
		await waitFor(() => expect(screen.getByTestId('vat-recoding-limit').hasAttribute('disabled')).toBe(false));
		await fireEvent.change(screen.getByTestId('vat-recoding-limit'), { target: { value: '100' } });
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(4));
		expect(api.listRecodingLines.mock.calls[3][0]).toEqual({ ...premier, cursor: null, limit: 100 });
	});

	it('échec de « Page suivante » : la pile reste celle de la page affichée', async () => {
		api.listRecodingLines
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }))
			.mockRejectedValueOnce(erreur('INTERNAL_ERROR', 500, undefined, 'Erreur interne.'))
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }));
		api.applyRecoding.mockResolvedValueOnce({ accepted: [], failed: [] });
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(screen.getByTestId('vat-recoding-next'));
		expect((await screen.findByTestId('vat-recoding-error')).textContent).toBe('Erreur interne.');
		expect(screen.queryByTestId('vat-recoding-entry-401')).not.toBeNull();
		expect(screen.getByTestId('vat-recoding-prev').hasAttribute('disabled')).toBe(true);
		// La relecture qui suit une application relit la page affichée (la première).
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(3));
		expect(api.listRecodingLines.mock.calls[2][0].cursor).toBeNull();
	});

	it('échec du choix de la taille : la taille et la page affichées restent', async () => {
		api.listRecodingLines
			.mockResolvedValueOnce(pageDe([ecriture(401)]))
			.mockRejectedValueOnce(erreur('INTERNAL_ERROR', 500, undefined, 'Erreur interne.'));
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.change(screen.getByTestId('vat-recoding-limit'), { target: { value: '200' } });
		await screen.findByTestId('vat-recoding-error');
		expect((screen.getByTestId('vat-recoding-limit') as HTMLSelectElement).value).toBe('50');
		expect(screen.queryByTestId('vat-recoding-entry-401')).not.toBeNull();
	});

	it('refus de borne à « Afficher » : la page de l’ancienne période n’est plus affichée', async () => {
		api.listRecodingLines
			.mockResolvedValueOnce(pageDe([ecriture(401)]))
			.mockRejectedValueOnce(erreur('VAT_RECODING_BEFORE_FIRST_YEAR', 400, { firstAssessedYear: 2030 }));
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		await screen.findByTestId('vat-recoding-bound');
		expect(screen.queryByTestId('vat-recoding-entry-401')).toBeNull();
		expect(screen.queryByTestId('vat-recoding-total')).toBeNull();
	});

	it('« Afficher » à sélection non vide : la sélection est vidée, sans confirmation', async () => {
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		expect(caseDe(4010).checked).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(2));
		expect(screen.queryByTestId('vat-recoding-page-confirm')).toBeNull();
		await pret(4010);
		expect(caseDe(4010).checked).toBe(false);
	});

	it('pendant un chargement, « Recoder la sélection » est désactivé (la relecture serait ignorée)', async () => {
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		const apply = screen.getByTestId('vat-recoding-apply');
		expect(apply.hasAttribute('disabled')).toBe(false);
		let resoudre: (v: unknown) => void = () => {};
		api.listRecodingLines.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		await waitFor(() => expect(api.listRecodingLines).toHaveBeenCalledTimes(2));
		expect(screen.getByTestId('vat-recoding-apply').hasAttribute('disabled')).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		expect(api.applyRecoding).not.toHaveBeenCalled();
		resoudre(pageDe([ecriture(401)]));
		await waitFor(() => expect((screen.getByTestId('vat-recoding-show') as HTMLButtonElement).disabled).toBe(false));
	});

	it('pendant un envoi, « Afficher » est désactivé (le compte rendu lit les numéros de la page envoyée)', async () => {
		let resoudre: (v: unknown) => void = () => {};
		api.applyRecoding.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		render(VatRecodingScreen);
		await afficher();
		await pret(4010);
		await fireEvent.click(caseDe(4010));
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await waitFor(() => expect(api.applyRecoding).toHaveBeenCalledTimes(1));
		const show = screen.getByTestId('vat-recoding-show');
		expect(show.hasAttribute('disabled')).toBe(true);
		await fireEvent.click(show);
		expect(api.listRecodingLines).toHaveBeenCalledTimes(1);
		resoudre({ accepted: [{ entryId: 401, version: 4, lines: [] }], failed: [] });
		await waitFor(() => expect(screen.getByTestId('vat-recoding-report-summary').textContent).toContain('Écritures recodées : 1'));
		await waitFor(() => expect(screen.getByTestId('vat-recoding-show').hasAttribute('disabled')).toBe(false));
	});
});

describe('bornes de l’aperçu (AC-2, AC-3)', () => {
	it('200 comptes cochés au plus : la phrase, les autres cases désactivées', async () => {
		const beaucoup = Array.from({ length: 201 }, (_, i) => ({
			id: 1000 + i,
			number: String(5000 + i),
			name: `Compte ${i}`,
			accountType: 'Expense',
			postable: true,
			active: true,
			role: null,
		}));
		comptesApi.fetchAccounts.mockResolvedValue(beaucoup);
		render(VatRecodingScreen);
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-account-1200')).not.toBeNull());
		for (let i = 0; i < 200; i++) await fireEvent.click(screen.getByTestId(`vat-recoding-account-${1000 + i}`));
		expect(screen.getByTestId('vat-recoding-accounts-max').textContent).toContain('200');
		expect((screen.getByTestId('vat-recoding-account-1200') as HTMLInputElement).disabled).toBe(true);
		expect((screen.getByTestId('vat-recoding-account-1000') as HTMLInputElement).disabled).toBe(false);
	});

	it('plus de 20 lignes : les non candidates se replient sous « Afficher les autres lignes »', async () => {
		const lignes = [ligne(4010), ...Array.from({ length: 21 }, (_, i) => contrepartie(5000 + i))];
		api.listRecodingLines.mockResolvedValueOnce(pageDe([ecriture(401, { lines: lignes })]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.queryByTestId('vat-recoding-line-4010')).not.toBeNull();
		expect(screen.queryByTestId('vat-recoding-line-5000')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-recoding-entry-more-401'));
		expect(screen.queryByTestId('vat-recoding-line-5020')).not.toBeNull();
		expect(screen.getByTestId('vat-recoding-entry-more-401').textContent).toContain('Masquer');
	});
});
