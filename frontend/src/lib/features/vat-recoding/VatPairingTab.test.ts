/**
 * Story 82-4b (AC-1 à AC-7) — l'onglet « Lignes de TVA à apparier » dans la coque de 82-3c :
 * barre à deux onglets et URL, lien depuis la raison `VAT_LINE_TO_PAIR`, période partagée,
 * aperçu (états, raisons, libellés des codes à la date de l'écriture, mention de la base à
 * coder, sélection partielle, filtre local, paire contre-passée), envoi par lots, accusé,
 * compte rendu (`VAT_PAIRING_NO_LONGER_MATCHES`, note neutre de l'onglet), onglet périmé après
 * application dans l'autre, relecture, double clic, pagination.
 *
 * Codes de test : la fixture du jeu suisse de 81-1d, retrouvés par genre, catégorie et chiffre,
 * jamais par un nom écrit en dur. ⛔ `isApiError` n'est pas mocké : une erreur simulée porte
 * `code` ET `status`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor, cleanup, within } from '@testing-library/svelte';
import type { VatCodeKind, VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { EcritureAppariement, LigneAppariement, PageAppariement, PaireProposee } from './vat-pairing.types';
import type { EcritureRecodage } from './vat-recoding.types';

const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/journal-entries/vat-recoding?vue=appariement') }));
vi.mock('$app/state', () => ({
	page: {
		get url() {
			return adresse.url;
		},
	},
}));
const gotoMock = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto: gotoMock }));

const api = vi.hoisted(() => ({ listVatPairings: vi.fn(), applyVatPairings: vi.fn() }));
vi.mock('./vat-pairing.api', () => api);
const recodageApi = vi.hoisted(() => ({ listRecodingLines: vi.fn(), applyRecoding: vi.fn() }));
vi.mock('./vat-recoding.api', () => ({ ...recodageApi, DELAI_DU_LOT_MS: 120_000 }));
const comptesApi = vi.hoisted(() => ({ fetchAccounts: vi.fn() }));
vi.mock('$lib/features/accounts/accounts.api', () => comptesApi);
const reglagesApi = vi.hoisted(() => ({ getVatSettings: vi.fn() }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => reglagesApi);
const codesApi = vi.hoisted(() => ({ listVatCodes: vi.fn() }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => codesApi);

import VatRecodingScreen from './VatRecodingScreen.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { i18nLocale } from '$lib/shared/utils/i18n.svelte';
import { libelleOption } from '$lib/features/vat-codes/vat-code-select';
import { aLaDate, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const DATE = '2024-03-04';
const DATE_AVANT = '2023-11-20';
function trouve(date: string, kind: VatCodeKind, cat: string | null, box: number | null): VatCodeResponse {
	const c = aLaDate(jeuSuisse(), date).find(
		(x) => x.kind === kind && x.rateCategory === cat && (x.atDate?.formBox ?? x.formBox) === box,
	);
	if (!c) throw new Error(`fixture : ${kind}/${cat}/${box}`);
	return c;
}
/** Impôt préalable sur matériel, taux normal (chiffre 400). */
const IP = trouve(DATE, 'purchase', 'normal', 400);
/** Impôt préalable sur investissements, taux normal (chiffre 405). */
const IP_INV = trouve(DATE, 'purchase', 'normal', 405);

function ligne(lineId: number, lineOrder: number, over: Partial<LigneAppariement> = {}): LigneAppariement {
	return { lineId, lineOrder, accountId: 60, accountNumber: '4000', debit: '0.00', credit: '0.00', ...over };
}
function paire(taxLineId: number, bases: number[], over: Partial<PaireProposee> = {}): PaireProposee {
	return { taxLineId, vatCodeId: IP.id, group: 1, baseLineIds: bases, newBaseLineIds: bases, ...over };
}
/** Écriture d'achat : base (rang 1), TVA (rang 2), banque (rang 3) ; ids `id*10+k`. */
function ecriture(id: number, over: Partial<EcritureAppariement> = {}): EcritureAppariement {
	const b = id * 10 + 1;
	const t = id * 10 + 2;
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
		lines: [
			ligne(b, 1, { debit: '100.00' }),
			ligne(t, 2, { accountId: 7, accountNumber: '1170', debit: '8.10' }),
			ligne(id * 10 + 3, 3, { accountId: 5, accountNumber: '1020', credit: '108.10' }),
		],
		pairing: { reason: null, pairs: [paire(t, [b])], toAttach: [] },
		...over,
	};
}
function pageDe(entries: EcritureAppariement[], over: Partial<PageAppariement> = {}): PageAppariement {
	return { firstAssessedYear: 2024, totals: { vatLinesToPair: 12 }, entries, nextCursor: null, ...over };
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
	adresse.url = new URL('http://localhost/journal-entries/vat-recoding?vue=appariement');
	connecter('Admin');
	comptesApi.fetchAccounts.mockResolvedValue([]);
	reglagesApi.getVatSettings.mockResolvedValue({ registrations: [], years: [{ year: 2024, method: 'effective' }], rules: {} });
	codesApi.listVatCodes.mockImplementation(async (date: string) => aLaDate(jeuSuisse(), date));
	api.listVatPairings.mockResolvedValue(pageDe([ecriture(401)]));
	api.applyVatPairings.mockResolvedValue({ accepted: [], failed: [] });
	recodageApi.listRecodingLines.mockResolvedValue({ firstAssessedYear: 2024, totals: { linesWithoutCode: 0 }, entries: [], nextCursor: null });
	recodageApi.applyRecoding.mockResolvedValue({ accepted: [], failed: [] });
});
afterEach(async () => {
	cleanup();
	vi.clearAllMocks();
	await authState.logout();
});

async function afficher(): Promise<void> {
	await fireEvent.click(screen.getByTestId('vat-recoding-pairing-show'));
	await waitFor(() => expect(screen.queryByTestId('vat-recoding-pairing-total')).not.toBeNull());
}
const caseDe = (taxLineId: number) => screen.getByTestId(`vat-recoding-pairing-check-${taxLineId}`) as HTMLInputElement;

describe('onglets et URL (AC-1)', () => {
	it('la table réelle porte deux onglets : la barre apparaît, `?vue=appariement` montre l’onglet', () => {
		render(VatRecodingScreen);
		const tabs = screen.getAllByRole('tab');
		expect(tabs.map((t) => t.getAttribute('data-testid'))).toEqual(['vat-recoding-tab-lignes', 'vat-recoding-tab-appariement']);
		expect(tabs.map((t) => t.getAttribute('aria-selected'))).toEqual(['false', 'true']);
		expect(screen.getByTestId('vat-recoding-panel-appariement').hidden).toBe(false);
		expect(screen.getByTestId('vat-recoding-panel-lignes').hidden).toBe(true);
	});

	it('clic et clavier : `goto` vers la `vue` choisie, sans `replaceState`', async () => {
		render(VatRecodingScreen);
		await fireEvent.click(screen.getByTestId('vat-recoding-tab-lignes'));
		expect(String(gotoMock.mock.calls[0][0])).toContain('vue=lignes');
		expect(gotoMock.mock.calls[0][1]?.replaceState).toBeUndefined();
		await fireEvent.keyDown(screen.getByTestId('vat-recoding-tab-appariement'), { key: 'ArrowRight' });
		expect(String(gotoMock.mock.calls[1][0])).toContain('vue=lignes');
	});

	it('valeur de `vue` inconnue : l’onglet « Lignes sans code »', () => {
		adresse.url = new URL('http://localhost/journal-entries/vat-recoding?vue=autre');
		render(VatRecodingScreen);
		expect(screen.getByTestId('vat-recoding-panel-lignes').hidden).toBe(false);
		expect(screen.getByTestId('vat-recoding-panel-appariement').hidden).toBe(true);
	});

	it('lien depuis la raison `VAT_LINE_TO_PAIR` de l’autre onglet', async () => {
		adresse.url = new URL('http://localhost/journal-entries/vat-recoding');
		const e: EcritureRecodage = {
			...ecriture(450),
			lines: [
				{
					lineId: 4501,
					lineOrder: 1,
					accountId: 60,
					accountNumber: '4000',
					debit: '100.00',
					credit: '0.00',
					candidate: true,
					proposal: { vatCodeId: null, reason: 'VAT_LINE_TO_PAIR' },
				},
			],
		};
		recodageApi.listRecodingLines.mockResolvedValue({ firstAssessedYear: 2024, totals: { linesWithoutCode: 1 }, entries: [e], nextCursor: null });
		render(VatRecodingScreen);
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		const lien = await screen.findByTestId('vat-recoding-entry-pairing-link-450');
		expect(lien.getAttribute('href')).toBe('?vue=appariement');
		// Le clic passe par le chemin de la barre : `goto` sans défilement ni perte du focus,
		// `vue` posée sur l'URL courante ; le focus va à l'onglet.
		adresse.url = new URL('http://localhost/journal-entries/vat-recoding?autre=1');
		await fireEvent.click(lien);
		await waitFor(() => expect(gotoMock).toHaveBeenCalledTimes(1));
		const cible = new URL(String(gotoMock.mock.calls[0][0]));
		expect(cible.searchParams.get('vue')).toBe('appariement');
		expect(cible.searchParams.get('autre')).toBe('1');
		expect(gotoMock.mock.calls[0][1]).toEqual({ noScroll: true, keepFocus: true });
		await waitFor(() => expect(document.activeElement).toBe(screen.getByTestId('vat-recoding-tab-appariement')));
		expect(api.listVatPairings).not.toHaveBeenCalled();
	});

	it('période partagée : une seule valeur ; changer d’onglet ne relance aucun appel avant « Afficher »', async () => {
		render(VatRecodingScreen);
		await fireEvent.change(screen.getByTestId('vat-recoding-from'), { target: { value: '2024-02-01' } });
		expect((screen.getByTestId('vat-recoding-pairing-from') as HTMLInputElement).value).toBe('2024-02-01');
		expect(api.listVatPairings).not.toHaveBeenCalled();
		await afficher();
		expect(api.listVatPairings.mock.calls[0][0]).toMatchObject({ from: '2024-02-01' });
	});
});

describe('filtres et borne (AC-2)', () => {
	it('total des lignes de TVA sans code', async () => {
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-pairing-total').textContent).toMatch(/\b12\b/);
	});

	it('refus de borne et société sans année : les affichages de 82-3c', async () => {
		api.listVatPairings.mockRejectedValueOnce(erreur('VAT_RECODING_BEFORE_FIRST_YEAR', 400, { firstAssessedYear: 2030 }));
		render(VatRecodingScreen);
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-show'));
		expect((await screen.findByTestId('vat-recoding-pairing-bound')).textContent).toContain('2030');
		api.listVatPairings.mockResolvedValueOnce(pageDe([], { firstAssessedYear: null }));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-bound-apply'));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-show'));
		expect(await screen.findByTestId('vat-recoding-pairing-no-year')).not.toBeNull();
	});
});

describe('aperçu (AC-3)', () => {
	it('en-tête, toutes les lignes, paire proposée avec code, montants, mention de la base, case décochée', async () => {
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-pairing-entry-date-401').textContent).toBe('04.03.2024');
		expect(screen.getByTestId('vat-recoding-pairing-entry-link-401').getAttribute('target')).toBe('_blank');
		expect(screen.getByTestId('vat-recoding-pairing-line-4013')).not.toBeNull();
		const p = screen.getByTestId('vat-recoding-pairing-pair-4012');
		await waitFor(() => expect(p.textContent).toContain(libelleOption(IP, i18nLocale())));
		expect(p.textContent).toContain('TVA ligne 2 ↔ base ligne(s) 1');
		expect(p.textContent).toContain('8.10');
		expect(p.textContent).toContain('100.00');
		expect(screen.getByTestId('vat-recoding-pairing-pair-new-base-4012').textContent).toContain('La base recevra aussi ce code');
		expect(caseDe(4012).checked).toBe(false);
		expect(caseDe(4012).getAttribute('aria-label')).toBe('Apparier la TVA de la ligne 2 de l’écriture n° 301');
	});

	it('base déjà codée : aucune mention « la base recevra aussi ce code »', async () => {
		const e = ecriture(402);
		e.pairing.pairs = [paire(4022, [4021], { newBaseLineIds: [] })];
		api.listVatPairings.mockResolvedValue(pageDe([e]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.queryByTestId('vat-recoding-pairing-pair-new-base-4022')).toBeNull();
	});

	it('libellé à la date de l’écriture : deux taux de part et d’autre du changement', async () => {
		const avant = ecriture(403, { entryDate: DATE_AVANT });
		api.listVatPairings.mockResolvedValue(pageDe([avant, ecriture(404)]));
		render(VatRecodingScreen);
		await afficher();
		const IP_AVANT = trouve(DATE_AVANT, 'purchase', 'normal', 400);
		await waitFor(() => expect(screen.getByTestId('vat-recoding-pairing-pair-4032').textContent).toContain(libelleOption(IP_AVANT, i18nLocale())));
		expect(screen.getByTestId('vat-recoding-pairing-pair-4042').textContent).toContain(libelleOption(IP, i18nLocale()));
		expect(libelleOption(IP_AVANT, i18nLocale())).not.toBe(libelleOption(IP, i18nLocale()));
	});

	it('code hors liste : `#id` ; code inactif : « (inactif) » ; ligne sans code : « Aucune »', async () => {
		codesApi.listVatCodes.mockImplementation(async (date: string) =>
			aLaDate(jeuSuisse(), date).map((c) => (c.id === IP_INV.id ? { ...c, active: false } : c)),
		);
		const e = ecriture(405);
		e.lines[0].vat = { codeId: IP_INV.id, role: 'base', group: 1 };
		e.lines[2].vat = { codeId: 99999, role: 'base', group: 2 };
		api.listVatPairings.mockResolvedValue(pageDe([e]));
		render(VatRecodingScreen);
		await afficher();
		await waitFor(() => expect(screen.getByTestId('vat-recoding-pairing-line-code-4053').textContent).toBe('#99999'));
		expect(screen.getByTestId('vat-recoding-pairing-line-code-4051').textContent).toContain('(inactif)');
		expect(screen.getByTestId('vat-recoding-pairing-line-code-4052').textContent).toBe('Aucune');
	});

	it('pendant le chargement des codes : espace réservé, jamais `#id` ; en échec : `#id` et une seule phrase', async () => {
		let rejeter: (e: unknown) => void = () => {};
		codesApi.listVatCodes.mockImplementation(() => new Promise((_, r) => (rejeter = r)));
		api.listVatPairings.mockResolvedValue(pageDe([ecriture(406), ecriture(407)]));
		render(VatRecodingScreen);
		await afficher();
		const code = screen.getByTestId('vat-recoding-pairing-line-code-4061');
		expect(code.textContent).toBe('…');
		expect(code.getAttribute('aria-busy')).toBe('true');
		expect(screen.getByTestId('vat-recoding-pairing-pair-4062').textContent).not.toContain(`#${IP.id}`);
		expect(screen.getByTestId('vat-recoding-pairing-pair-text-4062').getAttribute('aria-busy')).toBe('true');
		rejeter(erreur('NETWORK_ERROR', 0));
		await waitFor(() => expect(screen.getByTestId('vat-recoding-pairing-pair-4062').textContent).toContain(`#${IP.id}`));
		expect(screen.getByTestId('vat-recoding-pairing-pair-text-4062').getAttribute('aria-busy')).toBeNull();
		expect(screen.getAllByTestId('vat-recoding-pairing-codes-unavailable')).toHaveLength(1);
	});

	it('chaque raison à rattacher : sa phrase ; une raison d’écriture se dit une fois, avec le lien vers la fiche', async () => {
		const raisons = ['AMBIGUOUS', 'NO_MATCH', 'NO_BASE', 'SEVERAL_CODES', 'RATE_MISSING', 'DEFERRED_VAT_ACCOUNT'];
		const entries = raisons.map((r, i) => {
			const e = ecriture(410 + i);
			e.pairing = { reason: null, pairs: [], toAttach: [{ lineId: e.lines[1].lineId, reason: r }] };
			return e;
		});
		const parEcriture = ecriture(420);
		parEcriture.pairing = { reason: 'NOT_ASSESSED', pairs: [], toAttach: [{ lineId: 4202, reason: 'NOT_ASSESSED' }] };
		const recu = ecriture(421);
		recu.pairing = { reason: 'RECEIVED_MODE', pairs: [], toAttach: [{ lineId: 4212, reason: 'RECEIVED_MODE' }] };
		api.listVatPairings.mockResolvedValue(pageDe([...entries, parEcriture, recu]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-pairing-attach-4102').textContent).toContain('Plusieurs lectures');
		expect(screen.getByTestId('vat-recoding-pairing-attach-4112').textContent).toContain('Aucune base ne correspond');
		expect(screen.getByTestId('vat-recoding-pairing-attach-4122').textContent).toContain('importation');
		const plusieurs = screen.getByTestId('vat-recoding-pairing-attach-4132').textContent ?? '';
		expect(plusieurs).toContain('saisie à la main');
		expect(plusieurs).toContain('celle d’une pièce');
		expect(screen.getByTestId('vat-recoding-pairing-attach-4142').textContent).toContain('complétez les taux');
		expect(screen.getByTestId('vat-recoding-pairing-attach-4152').textContent).toContain('pas encore pris en charge');
		// Raison d'écriture : une fois, aucune ligne à rattacher répétée, aucune case.
		expect(screen.getByTestId('vat-recoding-pairing-entry-reason-420').textContent).toContain('réglez l’année');
		expect(screen.queryByTestId('vat-recoding-pairing-attach-4202')).toBeNull();
		expect(screen.getByTestId('vat-recoding-pairing-entry-reason-421').textContent).toContain('contre-prestations reçues');
		expect(screen.getByTestId('vat-recoding-pairing-open-entry-420').getAttribute('target')).toBe('_blank');
		expect(within(screen.getByTestId('vat-recoding-pairing-entry-420')).queryAllByRole('checkbox')).toHaveLength(0);
	});

	it('états : gel refusé, refus à blanc sans libération, verrou (Admin, Comptable)', async () => {
		const gelee = ecriture(430, {
			vatAttributes: { verdict: 'refused', cause: { code: 'FISCAL_YEAR_CLOSED', label: '2024', details: { fiscalYearName: '2024' } } },
		});
		const refusee = ecriture(431, { check: { refusal: { code: 'VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT', line: 2, group: 1 } } });
		const verrou = ecriture(432, {
			vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: null, details: { through: '2024-06-30' } } },
		});
		api.listVatPairings.mockResolvedValue(pageDe([gelee, refusee, verrou]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.getByTestId('vat-recoding-pairing-entry-430').getAttribute('data-state')).toBe('refused');
		expect(screen.getByTestId('vat-recoding-pairing-entry-cause-430').textContent).toContain('2024');
		expect(caseDe(4302).disabled).toBe(true);
		expect(caseDe(4302).getAttribute('aria-describedby')).toBe('vat-recoding-pairing-entry-430-cause');
		expect(screen.getByTestId('vat-recoding-pairing-entry-cause-431').textContent).toContain('Ligne 2');
		expect(caseDe(4312).disabled).toBe(true);
		expect(screen.getByTestId('vat-recoding-pairing-entry-locked-432')).not.toBeNull();
		expect(caseDe(4322).disabled).toBe(false);
	});

	it('verrou pour un Comptable : case désactivée', async () => {
		cleanup();
		await authState.logout();
		connecter('Comptable');
		const verrou = ecriture(433, {
			vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: null, details: { through: '2024-06-30' } } },
		});
		api.listVatPairings.mockResolvedValue(pageDe([verrou]));
		render(VatRecodingScreen);
		await afficher();
		expect(caseDe(4332).disabled).toBe(true);
	});

	it('note neutre d’un groupe sans ligne de TVA : la phrase de l’onglet, non celle de 82-3c', async () => {
		const e = ecriture(434, {
			check: { warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 2, expected: '8.10', found: '0.00' }] },
		});
		api.listVatPairings.mockResolvedValue(pageDe([e]));
		render(VatRecodingScreen);
		await afficher();
		const note = screen.getByTestId('vat-recoding-pairing-entry-warning-434-0');
		expect(note.getAttribute('role')).toBe('note');
		expect(note.textContent).toContain('aucune ligne de TVA n’est rattachée à ce groupe');
		expect(note.textContent).not.toContain('l’écriture ne porte pas de ligne de TVA');
	});

	it('sélection partielle : deux paires, une cochée — la phrase ; filtre local', async () => {
		const deux = ecriture(440);
		deux.lines.push(ligne(4404, 4, { debit: '50.00' }), ligne(4405, 5, { accountId: 7, accountNumber: '1170', debit: '4.05' }));
		deux.pairing.pairs = [paire(4402, [4401]), paire(4405, [4404], { vatCodeId: IP_INV.id, group: 2 })];
		const vide = ecriture(441);
		vide.pairing = { reason: null, pairs: [], toAttach: [{ lineId: 4412, reason: 'NO_MATCH' }] };
		api.listVatPairings.mockResolvedValue(pageDe([deux, vide]));
		render(VatRecodingScreen);
		await afficher();
		expect(screen.queryByTestId('vat-recoding-pairing-partial-440')).toBeNull();
		await fireEvent.click(caseDe(4402));
		expect(screen.getByTestId('vat-recoding-pairing-partial-440').textContent).toContain('ne seront plus proposés');
		await fireEvent.click(caseDe(4405));
		expect(screen.queryByTestId('vat-recoding-pairing-partial-440')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-hide-empty'));
		expect(screen.queryByTestId('vat-recoding-pairing-entry-441')).toBeNull();
		expect(api.listVatPairings).toHaveBeenCalledTimes(1);
	});

	it('paire contre-passée cochée ensemble (même rang, même code) ; sans paire jumelle : la phrase', async () => {
		const a = ecriture(450, { reversedByEntryId: 451, reversedByEntryNumber: 351 });
		const b = ecriture(451, { reversesEntryId: 450, reversesEntryNumber: 350 });
		const c = ecriture(452, { reversedByEntryId: 453, reversedByEntryNumber: 353 });
		const d = ecriture(453, { reversesEntryId: 452, reversesEntryNumber: 352 });
		d.pairing.pairs = [paire(4532, [4531], { vatCodeId: IP_INV.id })];
		api.listVatPairings.mockResolvedValue(pageDe([a, b, c, d]));
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4502));
		expect(caseDe(4512).checked).toBe(true);
		expect(screen.queryByTestId('vat-recoding-pairing-pair-elsewhere-450')).toBeNull();
		await fireEvent.click(caseDe(4522));
		expect(caseDe(4532).checked).toBe(false);
		const phrase = screen.getByTestId('vat-recoding-pairing-pair-elsewhere-452').textContent ?? '';
		expect(phrase).toContain('n° 353');
		// Phrase neutre : la contre-passation n'est pas toujours appariable à part (gel, verrou).
		expect(phrase).not.toContain('à part');
	});

	it('décocher un lien décoche sa jumelle : la paire part toujours des deux côtés', async () => {
		const a = ecriture(450, { reversedByEntryId: 451, reversedByEntryNumber: 351 });
		const b = ecriture(451, { reversesEntryId: 450, reversesEntryNumber: 350 });
		api.listVatPairings.mockResolvedValue(pageDe([a, b]));
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4502));
		expect(caseDe(4512).checked).toBe(true);
		await fireEvent.click(caseDe(4512));
		expect(caseDe(4512).checked).toBe(false);
		expect(caseDe(4502).checked).toBe(false);
		expect((screen.getByTestId('vat-recoding-pairing-apply') as HTMLButtonElement).disabled).toBe(true);
	});

	it('libellés en échec : un nouvel « Afficher » relance le chargement de la date', async () => {
		codesApi.listVatCodes.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0));
		render(VatRecodingScreen);
		await afficher();
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-pairing-codes-unavailable')).not.toBeNull());
		expect(screen.getByTestId('vat-recoding-pairing-pair-4012').textContent).toContain(`#${IP.id}`);
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-show'));
		await waitFor(() =>
			expect(screen.getByTestId('vat-recoding-pairing-pair-4012').textContent).toContain(libelleOption(IP, i18nLocale())),
		);
		expect(screen.queryByTestId('vat-recoding-pairing-codes-unavailable')).toBeNull();
		expect(codesApi.listVatCodes).toHaveBeenCalledTimes(2);
	});
});

describe('sélection, envoi, accusé, compte rendu (AC-4)', () => {
	it('compteur « dont K avec avertissement » ; corps ; double clic = un envoi ; la page se relit', async () => {
		const averti = ecriture(402, {
			check: { warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 1, expected: '8.10', found: '0.00' }] },
		});
		api.listVatPairings.mockResolvedValue(pageDe([ecriture(401), averti]));
		let resoudre: (v: unknown) => void = () => {};
		api.applyVatPairings.mockImplementationOnce(() => new Promise((r) => (resoudre = r)));
		render(VatRecodingScreen);
		await afficher();
		expect((screen.getByTestId('vat-recoding-pairing-apply') as HTMLButtonElement).disabled).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-select-all'));
		expect(screen.getByTestId('vat-recoding-pairing-counter').textContent).toBe(
			'Liens sélectionnés : 2 · écritures : 2 · dont avec avertissement : 1',
		);
		const bouton = screen.getByTestId('vat-recoding-pairing-apply');
		await fireEvent.click(bouton);
		await fireEvent.click(bouton);
		expect(api.applyVatPairings).toHaveBeenCalledTimes(1);
		expect(api.applyVatPairings).toHaveBeenCalledWith({
			entries: [
				{ entryId: 401, version: 3, pairs: [{ taxLineId: 4012, vatCodeId: IP.id, baseLineIds: [4011] }] },
				{ entryId: 402, version: 3, pairs: [{ taxLineId: 4022, vatCodeId: IP.id, baseLineIds: [4021] }] },
			],
			acknowledgeClosedPeriods: false,
		});
		resoudre({
			accepted: [
				{
					entryId: 402,
					version: 4,
					pairs: [],
					warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 1, expected: '8.10', found: '0.00' }],
				},
			],
			failed: [{ entryId: 401, errorCode: 'VAT_PAIRING_NO_LONGER_MATCHES', details: { taxLineId: 4012 } }],
		});
		await waitFor(() =>
			expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures appariées : 1 · refusées : 1'),
		);
		expect(screen.getByTestId('vat-recoding-report-refused-401').textContent).toContain(
			'Ligne de TVA 2 : la proposition a changé depuis l’affichage : rechargez la page.',
		);
		const notes = within(screen.getByTestId('vat-recoding-report-warnings')).getAllByRole('note');
		expect(notes[0].textContent).toContain('aucune ligne de TVA n’est rattachée à ce groupe');
		expect(api.listVatPairings).toHaveBeenCalledTimes(2);
	});

	it('`VAT_PAIRING_NO_LONGER_MATCHES` d’une ligne absente de l’aperçu : phrase sans rang, non vide', async () => {
		api.applyVatPairings.mockResolvedValue({
			accepted: [],
			failed: [{ entryId: 401, errorCode: 'VAT_PAIRING_NO_LONGER_MATCHES', details: { taxLineId: 99 } }],
		});
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4012));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		const r = await screen.findByTestId('vat-recoding-report-refused-401');
		expect(r.textContent).toContain('La proposition a changé depuis l’affichage : rechargez la page.');
	});

	it('paire contre-passée appariée d’un seul côté : signalée', async () => {
		const a = ecriture(450, { reversedByEntryId: 451, reversedByEntryNumber: 351 });
		const b = ecriture(451, { reversesEntryId: 450, reversesEntryNumber: 350 });
		api.listVatPairings.mockResolvedValue(pageDe([a, b]));
		api.applyVatPairings.mockResolvedValue({
			accepted: [{ entryId: 450, version: 4, pairs: [] }],
			failed: [{ entryId: 451, errorCode: 'OPTIMISTIC_LOCK_CONFLICT', details: null }],
		});
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4502));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		expect((await screen.findByTestId('vat-recoding-report-pair-450')).textContent).toBe(
			'La contre-passation n° 351 n’a pas été appariée.',
		);
	});

	it('accusé : confirmation avant l’envoi ; Annuler n’envoie rien ; Confirmer envoie avec l’accusé', async () => {
		const verrou = ecriture(432, {
			vatAttributes: { verdict: 'needsAcknowledgement', cause: { code: 'PERIOD_LOCKED', label: null, details: { through: '2024-06-30' } } },
		});
		api.listVatPairings.mockResolvedValue(pageDe([verrou]));
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4322));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		const d = await screen.findByTestId('vat-recoding-ack-dialog');
		expect(within(d).getByTestId('vat-recoding-ack-through').textContent).toContain('30.06.2024');
		await fireEvent.click(within(d).getByTestId('vat-recoding-ack-cancel'));
		expect(api.applyVatPairings).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		await fireEvent.click(await screen.findByTestId('vat-recoding-ack-confirm'));
		await waitFor(() => expect(api.applyVatPairings).toHaveBeenCalledTimes(1));
		expect(api.applyVatPairings.mock.calls[0][0].acknowledgeClosedPeriods).toBe(true);
	});

	it('onglet périmé après une application dans l’autre onglet — dans les deux sens', async () => {
		render(VatRecodingScreen);
		await afficher();
		// L'onglet « Lignes sans code » applique : celui de l'appariement est vidé et le dit.
		const ligneSansCode: EcritureRecodage = {
			...ecriture(460),
			lines: [
				{
					lineId: 4601,
					lineOrder: 1,
					accountId: 60,
					accountNumber: '4000',
					debit: '100.00',
					credit: '0.00',
					candidate: true,
					proposal: { vatCodeId: IP.id, source: 'account', group: 1 },
				},
			],
		};
		recodageApi.listRecodingLines.mockResolvedValue({ firstAssessedYear: 2024, totals: { linesWithoutCode: 1 }, entries: [ligneSansCode], nextCursor: null });
		recodageApi.applyRecoding.mockResolvedValue({ accepted: [{ entryId: 460, version: 4, lines: [] }], failed: [] });
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		const c = (await screen.findByTestId('vat-recoding-line-check-4601')) as HTMLInputElement;
		await waitFor(() => expect(c.disabled).toBe(false));
		await fireEvent.click(c);
		await fireEvent.click(screen.getByTestId('vat-recoding-apply'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-pairing-total')).toBeNull());
		const panneauAppariement = screen.getByTestId('vat-recoding-panel-appariement');
		expect(within(panneauAppariement).getByTestId('vat-recoding-stale-appariement').textContent).toContain(
			'relancez l’affichage',
		);
		// L'onglet qui vient d'appliquer n'est pas périmé.
		expect(screen.queryByTestId('vat-recoding-stale-lignes')).toBeNull();
		expect(api.listVatPairings).toHaveBeenCalledTimes(1);

		// Sens inverse : l'appariement applique, la page des lignes sans code se vide et le dit.
		await afficher();
		expect(screen.queryByTestId('vat-recoding-stale-appariement')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-total')).not.toBeNull());
		await fireEvent.click(caseDe(4012));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-total')).toBeNull());
		const panneauLignes = screen.getByTestId('vat-recoding-panel-lignes');
		expect(within(panneauLignes).getByTestId('vat-recoding-stale-lignes').textContent).toContain('relancez l’affichage');
		expect(screen.queryByTestId('vat-recoding-stale-appariement')).toBeNull();
		// « Afficher » dans l'onglet périmé : la phrase tombe ; aucun appel automatique avant.
		const appelsLignes = recodageApi.listRecodingLines.mock.calls.length;
		await fireEvent.click(screen.getByTestId('vat-recoding-show'));
		await waitFor(() => expect(screen.queryByTestId('vat-recoding-total')).not.toBeNull());
		expect(recodageApi.listRecodingLines).toHaveBeenCalledTimes(appelsLignes + 1);
		expect(screen.queryByTestId('vat-recoding-stale-lignes')).toBeNull();
	});

	it('onglet jamais affiché : vidé sans phrase après une application dans l’autre', async () => {
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4012));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		await waitFor(() => expect(api.listVatPairings).toHaveBeenCalledTimes(2));
		expect(screen.queryByTestId('vat-recoding-stale-lignes')).toBeNull();
	});

	it('rejeu de l’accusé : le corps d’appariement conservé, avec l’accusé, pour les seules refusées', async () => {
		api.listVatPairings.mockResolvedValue(pageDe([ecriture(401), ecriture(402)]));
		api.applyVatPairings
			.mockResolvedValueOnce({
				accepted: [{ entryId: 402, version: 4, pairs: [] }],
				failed: [
					{
						entryId: 401,
						errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD',
						details: { entryCount: 1, fiscalYears: ['Exercice 2024'], lockedThrough: '2024-06-30' },
					},
				],
			})
			.mockResolvedValueOnce({ accepted: [{ entryId: 401, version: 4, pairs: [] }], failed: [] });
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-select-all'));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-apply'));
		await screen.findByTestId('vat-recoding-report-refused-401');
		expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures appariées : 1 · refusées : 1');
		await fireEvent.click(screen.getByTestId('vat-recoding-report-replay'));
		const d = await screen.findByTestId('vat-recoding-ack-dialog');
		expect(within(d).getByTestId('vat-recoding-ack-fiscal-years').textContent).toContain('Exercice 2024');
		await fireEvent.click(within(d).getByTestId('vat-recoding-ack-confirm'));
		await waitFor(() => expect(api.applyVatPairings).toHaveBeenCalledTimes(2));
		expect(api.applyVatPairings.mock.calls[1][0]).toEqual({
			entries: [{ entryId: 401, version: 3, pairs: [{ taxLineId: 4012, vatCodeId: IP.id, baseLineIds: [4011] }] }],
			acknowledgeClosedPeriods: true,
		});
		await waitFor(() =>
			expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures appariées : 2 · refusées : 0'),
		);
	});
});

describe('pagination (AC-5)', () => {
	it('page suivante par le curseur, précédente par la pile ; la sélection se confirme avant de changer', async () => {
		api.listVatPairings
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }))
			.mockResolvedValueOnce(pageDe([ecriture(402)]))
			.mockResolvedValueOnce(pageDe([ecriture(401)], { nextCursor: 'c2' }));
		render(VatRecodingScreen);
		await afficher();
		await fireEvent.click(caseDe(4012));
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-next'));
		await fireEvent.click(await screen.findByTestId('vat-recoding-pairing-page-confirm-yes'));
		await screen.findByTestId('vat-recoding-pairing-entry-402');
		expect(api.listVatPairings.mock.calls[1][0].cursor).toBe('c2');
		await fireEvent.click(screen.getByTestId('vat-recoding-pairing-prev'));
		await screen.findByTestId('vat-recoding-pairing-entry-401');
		expect(api.listVatPairings.mock.calls[2][0].cursor).toBeNull();
		expect(caseDe(4012).checked).toBe(false);
	});
});
