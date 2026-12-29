// Story 81-5a (AC-1 à AC-9, AC-13) — la colonne « Code TVA » du formulaire d'écriture :
// colonne conditionnée au statut TVA de la date, sélecteur de 81-1d par ligne, proposition
// du compte, bouton « Ajouter la ligne de TVA » (jamais de ligne sans clic, jamais de
// recalcul), scission, écart, envoi au `POST` comme au `PUT`, refus sous la ligne,
// avertissements après l'envoi, lignes codées de l'Assistant TVA (82-1b, qui remplace l'AC-9 de
// 81-5a). Codes du jeu définitif de 81-1c.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, screen, cleanup, waitFor } from '@testing-library/svelte';

const { createMock, updateMock, toastError, toastWarning, statusMock, listMock, proposeMock, activitiesMock, gardes } = vi.hoisted(() => ({
	createMock: vi.fn(),
	updateMock: vi.fn(),
	toastError: vi.fn(),
	toastWarning: vi.fn(),
	statusMock: vi.fn(),
	listMock: vi.fn(),
	proposeMock: vi.fn(),
	activitiesMock: vi.fn(),
	gardes: [] as Array<(n: unknown) => void>,
}));

const NOMS: Record<string, string> = {
	'vat-code-std-tva': 'Ventes au taux normal',
	'vat-code-std-tvared': 'Ventes au taux réduit',
	'vat-code-std-ipi': 'Impôt préalable — investissements et charges',
	'vat-code-std-ipm': 'Impôt préalable — matériel et prestations',
};
function traduire(k: string, fallback: string, args?: Record<string, string | number>) {
	const brut = NOMS[k] ?? fallback;
	return args ? brut.replace(/\{ \$(\w+) \}/g, (_m, a: string) => String(args[a] ?? '')) : brut;
}

vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: traduire, i18nLocale: () => 'fr-CH' }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({ i18nMsg: traduire }));
vi.mock('./journal-entries.api', () => ({ createJournalEntry: createMock, updateJournalEntry: updateMock }));
vi.mock('svelte-sonner', () => ({ toast: { error: toastError, success: vi.fn(), warning: toastWarning } }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyMissingFiscalYearOrFallback: vi.fn(() => false) }));
vi.mock('$lib/shared/utils/local-date', () => ({ todayLocal: () => '2026-03-15', todayInZurich: () => '2026-03-15' }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatStatus: statusMock }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: listMock, proposeVatCode: proposeMock }));
// Story 86-3b : le magasin des activités (champ « Activité » d'une exportation).
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({ listVatActivities: activitiesMock }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: (f: (n: unknown) => void) => gardes.push(f) }));
vi.mock('./VatAssistant.svelte', async () => ({
	default: (await import('./test-stubs/VatAssistantStub.svelte')).default,
}));

import JournalEntryForm from './JournalEntryForm.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';
import { reinitialiserActivites } from '$lib/features/vat-activities/vat-activities-store.svelte';
import type { VatActivity } from '$lib/features/vat-activities/vat-activities.types';
import type { AccountResponse, AccountRole } from '$lib/features/accounts/accounts.types';
import type { JournalEntryResponse } from './journal-entries.types';
import { aLaDate, codeDeFixture, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';

const DATE = '2026-03-15';
const DEMI = codeDeFixture({ id: 100, code: 'IPMDEMI', kind: 'purchase', formBox: 400, rateCategory: 'normal', deductiblePct: '50.00' });
const JEU: VatCodeResponse[] = [...jeuSuisse(), DEMI];
const id = (code: string) => par(JEU, code).id;

function account(
	accId: number,
	number: string,
	accountType: AccountResponse['accountType'],
	role: AccountRole | null = null,
	over: Partial<AccountResponse> = {},
): AccountResponse {
	return {
		id: accId,
		companyId: 1,
		number,
		name: `Compte ${number}`,
		accountType,
		parentId: null,
		active: true,
		role,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...over,
	} as AccountResponse;
}

const VENTES = 1;
const TVA_DUE = 2;
const IMPOT_PREALABLE = 3;
const CHARGE = 4;
const BANQUE = 5;
const VENTES_SANS = 6;
const DIFFERE = 7;
/** Compte d'impôt préalable désigné pour l'assistant, sans le rôle `VatRecoverable` (AC-9). */
const DESIGNE = 8;
const ACCOUNTS = [
	account(VENTES, '3000', 'Revenue', null, { defaultVatCodeId: id('TVA') }),
	account(TVA_DUE, '2200', 'Liability', 'VatPayable'),
	account(IMPOT_PREALABLE, '1170', 'Asset', 'VatRecoverable'),
	account(CHARGE, '4000', 'Expense'),
	account(BANQUE, '1020', 'Asset'),
	account(VENTES_SANS, '3200', 'Revenue'),
	account(DIFFERE, '2201', 'Liability', 'VatPayableDeferred'),
	account(DESIGNE, '1171', 'Asset'),
];

function statut(over: Partial<VatStatusResponse> = {}, method: 'effective' | 'net_tax_rate' | 'flat_rate' = 'effective'): VatStatusResponse {
	return {
		date: DATE,
		subject: true,
		reason: null,
		registration: { id: 1, registeredFrom: '2020-01-01', registeredTo: null },
		setting: {
			year: 2026,
			method,
			periodicity: 'quarterly',
			consideration: 'agreed',
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
		},
		...over,
	} as VatStatusResponse;
}
const NON_INSCRITE = statut({ subject: false, reason: 'not_registered', setting: null, registration: null });

const flush = () => new Promise((r) => setTimeout(r, 0));
async function settle() {
	for (let i = 0; i < 5; i++) await flush();
}

function mount(props: Record<string, unknown> = {}) {
	return render(JournalEntryForm, {
		props: {
			accounts: ACCOUNTS,
			accountsLoadError: false,
			onRetryAccounts: () => {},
			vatCodes: JEU,
			onSuccess: vi.fn(),
			onCancel: vi.fn(),
			...props,
		},
	});
}

async function pick(index: number, number: string) {
	const input = screen.getAllByRole('textbox', { name: 'Compte' })[index];
	await fireEvent.focus(input);
	await fireEvent.input(input, { target: { value: number } });
	const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes(number));
	if (!option) throw new Error(`option ${number} introuvable`);
	await fireEvent.mouseDown(option);
	await fireEvent.blur(input);
	await settle();
}

const champCode = (i: number) => screen.getByTestId(`journal-entry-line-${i}-vat-code`) as HTMLInputElement;
const debit = (i: number) => screen.getByTestId(`journal-entry-line-debit-${i}`) as HTMLInputElement;
const credit = (i: number) => screen.getByTestId(`journal-entry-line-credit-${i}`) as HTMLInputElement;
const enTete = () => screen.queryByRole('columnheader', { name: 'Code TVA' });

async function choisirCode(i: number, code: string) {
	await fireEvent.click(champCode(i));
	await fireEvent.mouseDown(screen.getByTestId(`journal-entry-line-${i}-vat-code-option-${code}`));
	await settle();
}

async function saisir(el: HTMLInputElement, value: string) {
	await fireEvent.input(el, { target: { value } });
}

async function libelle(text: string) {
	await saisir(document.getElementById('entry-description') as HTMLInputElement, text);
}

async function valider() {
	await fireEvent.click(screen.getByTestId('journal-entry-submit'));
	await settle();
}

beforeEach(() => {
	for (const m of [createMock, updateMock, toastError, toastWarning, statusMock, listMock, proposeMock]) m.mockReset();
	statusMock.mockResolvedValue(statut());
	listMock.mockImplementation(async (date?: string) => (date ? aLaDate(JEU, date) : JEU));
	proposeMock.mockImplementation(async (accountId: number) => {
		const a = ACCOUNTS.find((x) => x.id === accountId);
		return a?.defaultVatCodeId
			? { vatCodeId: a.defaultVatCodeId, source: 'account', method: 'effective' }
			: { vatCodeId: null, source: null, method: 'effective' };
	});
	createMock.mockImplementation(async () => ({ id: 1, lines: [] }));
	updateMock.mockImplementation(async () => ({ id: 1, lines: [] }));
});
afterEach(() => cleanup());

// ---------------------------------------------------------------------------
// AC-1, AC-2 — colonne et statut
// ---------------------------------------------------------------------------

describe('colonne « Code TVA »', () => {
	it('société sans code : aucun appel neuf, pas de colonne', async () => {
		mount({ vatCodes: [] });
		await settle();
		await pick(0, '3000');
		expect(statusMock).not.toHaveBeenCalled();
		expect(listMock).not.toHaveBeenCalled();
		expect(proposeMock).not.toHaveBeenCalled();
		expect(enTete()).toBeNull();
	});

	it('société non inscrite, jeu installé : statut lu, ni colonne, ni avis, ni liste datée, ni proposition', async () => {
		statusMock.mockResolvedValue(NON_INSCRITE);
		mount();
		await settle();
		expect(statusMock).toHaveBeenCalledWith(DATE);
		await pick(0, '3000');
		expect(enTete()).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-notice-not-subject')).toBeNull();
		expect(listMock).not.toHaveBeenCalled();
		expect(proposeMock).not.toHaveBeenCalled();
	});

	it('société assujettie : colonne, liste datée chargée à la date de l’écriture', async () => {
		mount();
		await settle();
		expect(enTete()).not.toBeNull();
		expect(listMock).toHaveBeenCalledWith(DATE);
		expect(champCode(0).getAttribute('aria-label')).toBe('Code TVA, ligne 1');
	});

	it('année non réglée : colonne et avis qui le dit', async () => {
		statusMock.mockResolvedValue(statut({ subject: false, reason: 'year_not_set', setting: null }));
		mount();
		await settle();
		expect(enTete()).not.toBeNull();
		expect(screen.getByTestId('journal-entries-vat-notice-not-subject').textContent).toContain('Année non réglée');
	});

	it('statut illisible : colonne et avis « illisibles »', async () => {
		statusMock.mockRejectedValue(new Error('réseau'));
		mount();
		await settle();
		expect(enTete()).not.toBeNull();
		expect(screen.getByTestId('journal-entries-vat-notice-unreadable').textContent).toContain(
			'Réglage ou codes TVA illisibles',
		);
	});
});

// ---------------------------------------------------------------------------
// AC-3 — proposition
// ---------------------------------------------------------------------------

describe('proposition du code', () => {
	it('compte de produit au défaut `TVA` : « Selon compte : Ventes au taux normal, 8,1 % (TVA · 303) »', async () => {
		mount();
		await settle();
		await pick(0, '3000');
		expect(proposeMock).toHaveBeenCalledWith(VENTES, DATE);
		expect(champCode(0).value).toBe('Selon compte : Ventes au taux normal, 8,1 % (TVA · 303)');
	});

	it('code proposé retiré quand le compte passe à un compte sans défaut, ou à un compte de TVA (sans appel)', async () => {
		mount();
		await settle();
		await pick(0, '3000');
		await pick(0, '3200');
		expect(champCode(0).value).toBe('Aucune');
		await pick(0, '3000');
		expect(champCode(0).value).toContain('Selon compte');
		proposeMock.mockClear();
		await pick(0, '2200');
		expect(proposeMock).not.toHaveBeenCalled();
		expect(champCode(0).value).toBe('Aucune');
	});

	it('proposition en échec : code proposé retiré, sans message bloquant', async () => {
		mount();
		await settle();
		await pick(0, '3000');
		proposeMock.mockRejectedValueOnce(new Error('x'));
		await pick(0, '3200');
		expect(champCode(0).value).toBe('Aucune');
		expect(toastError).not.toHaveBeenCalled();
	});

	it('code choisi gardé quand le compte change', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await choisirCode(0, 'IPI');
		await pick(0, '3200');
		expect(champCode(0).value).toContain('(IPI · 405)');
		expect(champCode(0).value).not.toContain('Selon compte');
	});

	it('aucun rattrapage : compte choisi avant l’arrivée du premier statut, puis `subject` → cellule vide', async () => {
		let resolve!: (s: VatStatusResponse) => void;
		statusMock.mockReturnValue(new Promise<VatStatusResponse>((r) => (resolve = r)));
		mount();
		await settle();
		await pick(0, '3000');
		resolve(statut());
		await settle();
		expect(proposeMock).not.toHaveBeenCalled();
		expect(champCode(0).value).toBe('Aucune');
	});

	it('réponse périmée ignorée (compte changé depuis)', async () => {
		let lente!: (r: unknown) => void;
		proposeMock.mockImplementationOnce(() => new Promise((r) => (lente = r)));
		mount();
		await settle();
		await pick(0, '3000');
		await pick(0, '3200');
		lente({ vatCodeId: id('TVA'), source: 'account', method: 'effective' });
		await settle();
		expect(champCode(0).value).toBe('Aucune');
	});

	it('changement de date : la ligne au code proposé est reproposée, le code choisi non', async () => {
		mount();
		await settle();
		await pick(0, '3000');
		await pick(1, '4000');
		await choisirCode(1, 'IPI');
		proposeMock.mockClear();
		listMock.mockClear();
		await saisir(document.getElementById('entry-date') as HTMLInputElement, '2026-04-01');
		await new Promise((r) => setTimeout(r, 350));
		await settle();
		expect(proposeMock).toHaveBeenCalledTimes(1);
		expect(proposeMock).toHaveBeenCalledWith(VENTES, '2026-04-01');
		expect(listMock).toHaveBeenCalledWith('2026-04-01');
		expect(champCode(1).value).toContain('(IPI · 405)');
	});
});

// ---------------------------------------------------------------------------
// AC-4, AC-5, AC-6 — bouton, scission, écart
// ---------------------------------------------------------------------------

describe('ligne de TVA ajoutée sur un bouton', () => {
	it('aucune ligne sans clic ; clic → ligne de 8.10 au crédit de la TVA due, après la base ; jamais recalculée', async () => {
		mount();
		await settle();
		await pick(0, '3000');
		await saisir(credit(0), '100.00');
		await pick(1, '1020');
		await saisir(debit(1), '108.10');
		await settle();
		expect(screen.getAllByRole('textbox', { name: 'Compte' })).toHaveLength(2);
		expect(screen.getByTestId('journal-entries-vat-missing-0').textContent).toContain('TVA attendue 8.10');
		await fireEvent.click(screen.getByTestId('journal-entries-vat-add-tax-line-0'));
		await settle();
		expect(screen.getAllByRole('textbox', { name: 'Compte' })).toHaveLength(3);
		expect(credit(1).value).toBe('8.10');
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		// Base modifiée après le clic : montant inchangé, écart averti.
		await saisir(credit(0), '200.00');
		await settle();
		expect(credit(1).value).toBe('8.10');
		expect(screen.getByTestId('journal-entries-vat-deviation-1').textContent).toContain('TVA attendue 16.20, saisie 8.10');
		// Ligne supprimée → bouton revenu.
		await fireEvent.click(screen.getAllByRole('button', { name: 'Retirer cette ligne' })[1]);
		await settle();
		expect(screen.getByTestId('journal-entries-vat-add-tax-line-0')).toBeTruthy();
	});

	it('ligne de TVA déjà saisie sans code sur le compte voulu : pas de bouton, avis ; coder cette ligne la lie', async () => {
		mount();
		await settle();
		await pick(0, '3000');
		await saisir(credit(0), '100.00');
		await pick(1, '2200');
		await saisir(credit(1), '8.10');
		await settle();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.getByTestId('journal-entries-vat-notices').textContent).toContain(
			'Une ligne de TVA est déjà saisie sur le compte 2200',
		);
		// Compte de TVA due : sélecteur sans filtre de type (C-5a-u-6), `TVA` en tête.
		await choisirCode(1, 'TVA');
		await fireEvent.click(screen.getByRole('button', { name: /Ajouter une ligne/ }));
		await pick(2, '1020');
		await saisir(debit(2), '108.10');
		await libelle('Vente');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[1].vat).toEqual({ codeId: id('TVA'), role: 'tax', group: 1 });
		expect(body.lines[0].vat).toEqual({ codeId: id('TVA'), role: 'base', group: 1 });
		expect('vat' in body.lines[2]).toBe(false);
	});

	it('achat à 50 % : clic → 40.50 sur l’impôt préalable puis 40.50 sur la charge, sans code', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await choisirCode(0, 'IPMDEMI');
		await saisir(debit(0), '1000.00');
		await settle();
		await fireEvent.click(screen.getByTestId('journal-entries-vat-add-tax-line-0'));
		await settle();
		expect(debit(1).value).toBe('40.50');
		expect(debit(2).value).toBe('40.50');
		await pick(3, '1020');
		await saisir(credit(3), '1081.00');
		await libelle('Achat');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[1]).toMatchObject({ accountId: IMPOT_PREALABLE, vat: { role: 'tax', group: 1 } });
		expect(body.lines[2].accountId).toBe(CHARGE);
		expect('vat' in body.lines[2]).toBe(false);
	});

	it('TDFN : phrase « TVA comprise », pas de bouton', async () => {
		statusMock.mockResolvedValue(statut({}, 'net_tax_rate'));
		mount();
		await settle();
		expect(screen.getByTestId('journal-entries-vat-notice-net-tax-rate')).toBeTruthy();
		await pick(0, '3000');
		await saisir(credit(0), '100.00');
		await settle();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
	});

	it('compte de rôle différé : sélecteur désactivé avec sa phrase', async () => {
		mount();
		await settle();
		await pick(0, '2201');
		expect(champCode(0).disabled).toBe(true);
		expect(screen.getByTestId('journal-entry-line-0-vat-code-hint').textContent).toContain('Compte de TVA différée');
	});
});

// ---------------------------------------------------------------------------
// AC-7 — envoi
// ---------------------------------------------------------------------------

const RELUE: JournalEntryResponse = {
	id: 9,
	companyId: 1,
	fiscalYearId: 1,
	entryNumber: 4,
	entryDate: DATE,
	journal: 'Ventes',
	description: 'Vente relue',
	version: 3,
	reversesEntryId: null,
	lines: [
		{ id: 1, accountId: VENTES, lineOrder: 1, debit: '0.0000', credit: '100.0000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null, vat: { codeId: 1, role: 'base', group: 2 } },
		{ id: 2, accountId: TVA_DUE, lineOrder: 2, debit: '0.0000', credit: '8.1000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null, vat: { codeId: 1, role: 'tax', group: 2, baseAmount: '100.0000' } },
		{ id: 3, accountId: BANQUE, lineOrder: 3, debit: '108.1000', credit: '0.0000', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null },
	],
	createdAt: '',
	updatedAt: '',
};

describe('envoi', () => {
	it('code choisi dans le sélecteur : rôle et groupe ; ligne sans code sans clé `vat`', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await choisirCode(0, 'IPI');
		await saisir(debit(0), '100.00');
		await pick(1, '1020');
		await saisir(credit(1), '100.00');
		await libelle('Achat');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0].vat).toEqual({ codeId: id('IPI'), role: 'base', group: 1 });
		expect(body.lines[1]).toEqual({ accountId: BANQUE, debit: '0', credit: '100.00', projectId: null });
	});

	it.each([
		['codes chargés, statut subject', JEU, () => statusMock.mockResolvedValue(statut())],
		['liste vide (échec des pages)', [], () => statusMock.mockResolvedValue(statut())],
		['statut en échec', JEU, () => statusMock.mockRejectedValue(new Error('x'))],
	])('écriture codée relue, libellé seul changé : le PUT renvoie ses attributs à l’identique (%s)', async (_n, codes, prep) => {
		prep();
		mount({ initialEntry: RELUE, vatCodes: codes });
		await settle();
		await libelle('Vente relue, corrigée');
		await valider();
		expect(proposeMock).not.toHaveBeenCalled();
		const body = updateMock.mock.calls[0][1];
		expect(body.lines.map((l: { vat?: unknown }) => l.vat)).toEqual([
			{ codeId: 1, role: 'base', group: 2 },
			{ codeId: 1, role: 'tax', group: 2, baseAmount: '100.0000' },
			undefined,
		]);
		expect(body.lines).toHaveLength(3);
	});

	it('écriture relue sans code sur un compte à défaut, statut subject après le montage : aucune proposition, aucun `vat`', async () => {
		const sans: JournalEntryResponse = {
			...RELUE,
			lines: RELUE.lines.filter((l) => l.id !== 2).map((l) => ({ ...l, vat: undefined, credit: l.id === 1 ? '108.1000' : l.credit })),
		};
		mount({ initialEntry: sans });
		await settle();
		await libelle('Libellé');
		await valider();
		expect(proposeMock).not.toHaveBeenCalled();
		const body = updateMock.mock.calls[0][1];
		expect(body.lines.some((l: object) => 'vat' in l)).toBe(false);
	});

	it('proposition en vol à l’envoi : attendue, la ligne part avec son code, aucune ligne ajoutée', async () => {
		let lente!: (r: unknown) => void;
		mount();
		await settle();
		await pick(1, '1020');
		await saisir(debit(1), '100.00');
		proposeMock.mockImplementationOnce(() => new Promise((r) => (lente = r)));
		await pick(0, '3000');
		await saisir(credit(0), '100.00');
		await libelle('Vente');
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await settle();
		expect(createMock).not.toHaveBeenCalled();
		lente({ vatCodeId: id('TVA'), source: 'account', method: 'effective' });
		await waitFor(() => expect(createMock).toHaveBeenCalled());
		const body = createMock.mock.calls[0][0];
		expect(body.lines).toHaveLength(2);
		expect(body.lines[0].vat).toEqual({ codeId: id('TVA'), role: 'base', group: 1 });
	});

	it('date changée puis envoyée aussitôt : l’envoi part après le statut de la nouvelle date', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await saisir(debit(0), '100.00');
		await pick(1, '1020');
		await saisir(credit(1), '100.00');
		await libelle('Achat');
		let lent!: (s: VatStatusResponse) => void;
		statusMock.mockReturnValueOnce(new Promise<VatStatusResponse>((r) => (lent = r)));
		await saisir(document.getElementById('entry-date') as HTMLInputElement, '2026-05-02');
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await settle();
		expect(statusMock).toHaveBeenLastCalledWith('2026-05-02');
		expect(createMock).not.toHaveBeenCalled();
		lent(statut({ date: '2026-05-02' }));
		await waitFor(() => expect(createMock).toHaveBeenCalled());
	});
});

// ---------------------------------------------------------------------------
// AC-8, AC-6 b — refus et avertissements
// ---------------------------------------------------------------------------

describe('refus et avertissements', () => {
	async function venteSaisie() {
		mount();
		await settle();
		await pick(1, '1020');
		await saisir(debit(1), '100.00');
		await pick(0, '3000');
		await saisir(credit(0), '100.00');
		await libelle('Vente');
	}

	it('refus de ligne : message du serveur sous la ligne de `details.line`', async () => {
		createMock.mockRejectedValueOnce({
			code: 'VAT_SALE_CODE_ON_EXPENSE_DEBIT',
			status: 400,
			message: 'Ligne 1 : code de vente au débit d’une charge.',
			details: { line: 1 },
		});
		await venteSaisie();
		await valider();
		expect(screen.getByTestId('journal-entry-line-refusal-0').textContent).toContain('code de vente au débit');
	});

	it('VALIDATION_ERROR nommant `lines[].vat.codeId` : refus de formulaire', async () => {
		createMock.mockRejectedValueOnce({
			code: 'VALIDATION_ERROR',
			status: 400,
			message: 'lines[].vat.codeId : code TVA inconnu dans la société.',
		});
		await venteSaisie();
		await valider();
		expect(screen.getByTestId('journal-entry-form-refusal').textContent).toContain('lines[].vat.codeId');
	});

	it('avertissements de la réponse : un toast par avertissement, l’écriture est enregistrée', async () => {
		const onSuccess = vi.fn();
		createMock.mockResolvedValueOnce({
			id: 1,
			lines: [],
			warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 1, group: 1, expected: '8.10', found: '9.10' }],
		});
		mount({ onSuccess });
		await settle();
		await pick(0, '3000');
		await saisir(credit(0), '100.00');
		await pick(1, '1020');
		await saisir(debit(1), '100.00');
		await libelle('Vente');
		await valider();
		expect(toastWarning).toHaveBeenCalledWith('Ligne 1 : TVA attendue 8.10, saisie 9.10');
		expect(onSuccess).toHaveBeenCalled();
	});
});

// ---------------------------------------------------------------------------
// AC-9 de 81-5a, remplacé par 82-1b (AC-3, AC-9) — les lignes de l'Assistant TVA arrivent
// codées par la route, leur code « choisi ». Le test « insertion sous une colonne affichée :
// aucune ligne codée, aucune proposition » (81-5a AC-9, codage tardif) est retiré par 82-1b ;
// les deux tests de lignes NON codées codées ensuite à la main restent (le formulaire les
// reçoit encore d'une saisie, l'assistant n'en pose plus).
// ---------------------------------------------------------------------------

describe('Assistant TVA (82-1b) : lignes insérées', () => {
	const ACHAT = JEU.find((c) => c.kind === 'purchase' && c.rateCategory === 'normal' && c.deductiblePct === '100.00')!;
	afterEach(() => {
		delete (globalThis as { __vatAssistantStubLines?: unknown[] }).__vatAssistantStubLines;
		delete (globalThis as { __vatAssistantStubSettled?: unknown }).__vatAssistantStubSettled;
	});
	function lignesCodees() {
		(globalThis as { __vatAssistantStubLines?: unknown[] }).__vatAssistantStubLines = [
			{
				accountId: CHARGE,
				debit: '100.00',
				credit: '',
				projectId: null,
				vat: { codeId: ACHAT.id, role: 'base', group: 1, baseAmount: '', source: 'chosen', provenance: 'account', storedCodeId: null, activityId: null },
			},
			{
				accountId: IMPOT_PREALABLE,
				debit: '8.10',
				credit: '',
				projectId: null,
				vat: { codeId: ACHAT.id, role: 'tax', group: 1, baseAmount: '', source: 'chosen', provenance: 'account', storedCodeId: null, activityId: null },
			},
			{ accountId: BANQUE, debit: '', credit: '108.10', projectId: null },
		];
	}

	it('codes « choisis » : aucune proposition, un changement de compte ne les retire pas ; envoyés', async () => {
		lignesCodees();
		mount({ recoverableAccountId: IMPOT_PREALABLE });
		await settle();
		await fireEvent.click(screen.getByTestId('stub-vat-apply'));
		await settle();
		expect(proposeMock).not.toHaveBeenCalled();
		expect(champCode(0).value).toContain(ACHAT.code);
		expect(champCode(0).value).not.toMatch(/^Selon compte/);
		await pick(0, '3000');
		expect(champCode(0).value).toContain(ACHAT.code);
		await pick(0, '4000');
		await libelle('Achat');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0].vat).toEqual({ codeId: ACHAT.id, role: 'base', group: 1 });
		expect(body.lines[1].vat).toEqual({ codeId: ACHAT.id, role: 'tax', group: 1 });
		expect(body.lines[2].vat).toBeUndefined();
	});

	it('changement de date : les codes « choisis » ne sont ni reproposés ni retirés (revue P1, L-7 b)', async () => {
		statusMock.mockImplementation(async (d: string) => statut({ date: d }));
		lignesCodees();
		mount({ recoverableAccountId: IMPOT_PREALABLE });
		await settle();
		await fireEvent.click(screen.getByTestId('stub-vat-apply'));
		await settle();
		proposeMock.mockClear();
		await saisir(document.getElementById('entry-date') as HTMLInputElement, '2026-04-01');
		await new Promise((r) => setTimeout(r, 350));
		await settle();
		expect(proposeMock).not.toHaveBeenCalled();
		expect(champCode(0).value).toContain(ACHAT.code);
		expect(champCode(0).value).not.toMatch(/^Selon compte/);
		expect(champCode(1).value).toContain(ACHAT.code);
	});

	it('`settled(true)` à l’insertion directe', async () => {
		const settled = vi.fn();
		(globalThis as { __vatAssistantStubSettled?: unknown }).__vatAssistantStubSettled = settled;
		mount();
		await settle();
		await fireEvent.click(screen.getByTestId('stub-vat-apply'));
		await settle();
		expect(settled).toHaveBeenCalledWith(true);
		expect(settled).toHaveBeenCalledTimes(1);
	});

	// Revue de code P1 de 81-5a, M-1 : lignes non codées codées ensuite à la main, avec le
	// compte désigné avec et sans le rôle ; puis la ligne d'impôt préalable codée à la main.
	function lignesAssistant(compteImpot: number) {
		(globalThis as { __vatAssistantStubLines?: unknown[] }).__vatAssistantStubLines = [
			{ accountId: CHARGE, debit: '100.00', credit: '', projectId: null },
			{ accountId: compteImpot, debit: '8.10', credit: '', projectId: null },
			{ accountId: BANQUE, debit: '', credit: '108.10', projectId: null },
		];
	}

	it.each([
		['compte désigné sans le rôle', DESIGNE, '1171'],
		['compte désigné qui porte le rôle', IMPOT_PREALABLE, '1170'],
	])('charge codée à la main en `IPM` (%s) : pas de bouton, avis du compte désigné', async (_n, compteImpot, numero) => {
		lignesAssistant(compteImpot);
		mount({ recoverableAccountId: compteImpot });
		await settle();
		await fireEvent.click(screen.getByTestId('stub-vat-apply'));
		await settle();
		await choisirCode(0, 'IPM');
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.getByTestId('journal-entries-vat-notices').textContent).toContain(
			`Une ligne de TVA est déjà saisie sur le compte ${numero}`,
		);
	});

	it('ligne d’impôt préalable (compte `VatRecoverable`) codée à la main en `IPM` : ligne `tax` du groupe, pas de bouton', async () => {
		lignesAssistant(IMPOT_PREALABLE);
		mount({ recoverableAccountId: IMPOT_PREALABLE });
		await settle();
		await fireEvent.click(screen.getByTestId('stub-vat-apply'));
		await settle();
		await choisirCode(0, 'IPM');
		await choisirCode(1, 'IPM');
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-declared-base-missing-1')).toBeNull();
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0].vat).toEqual({ codeId: id('IPM'), role: 'base', group: 1 });
		expect(body.lines[1].vat).toEqual({ codeId: id('IPM'), role: 'tax', group: 1 });
	});
});

// ---------------------------------------------------------------------------
// Revue de code P1 — H-1 (groupe orphelin) et M-1 (tests manquants des AC-1, AC-3, AC-4, AC-7)
// ---------------------------------------------------------------------------

/** Vente de 100.00 au compte 3000 (code `TVA` proposé), contrepartie 1020 de `banque`. */
async function venteProposee(banque = '108.10') {
	await pick(0, '3000');
	await saisir(credit(0), '100.00');
	await pick(1, '1020');
	await saisir(debit(1), banque);
	await settle();
}

describe('Story 83-4a (AC-15) — la famille d’acquisition proposée, en tête du sélecteur', () => {
	const options = (i: number) =>
		screen
			.queryAllByTestId(new RegExp(`^journal-entry-line-${i}-vat-code-option-APSET`))
			.map((o) => (o.getAttribute('data-testid') ?? '').split('-option-')[1]);

	it('la proposition met APSETRM en tête du groupe, sans rien sélectionner', async () => {
		proposeMock.mockResolvedValue({
			vatCodeId: null,
			source: null,
			method: 'effective',
			acquisitionCodeId: id('APSETRM'),
		});
		mount();
		await settle();
		await pick(0, '4000');
		await fireEvent.click(champCode(0));
		expect(options(0)[0]).toBe('APSETRM');
		expect(champCode(0).value).toBe('Aucune');
	});

	it('sans proposition de famille : l’ordre reçu (APSETRI en tête)', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await fireEvent.click(champCode(0));
		expect(options(0)[0]).toBe('APSETRI');
	});

	it('compte changé alors qu’un code est choisi : la famille de l’ancien compte est oubliée', async () => {
		proposeMock.mockResolvedValue({
			vatCodeId: null,
			source: null,
			method: 'effective',
			acquisitionCodeId: id('APSETRM'),
		});
		mount();
		await settle();
		await pick(0, '4000');
		await choisirCode(0, 'IPI');
		await pick(0, '3200');
		await fireEvent.click(champCode(0));
		expect(options(0)[0]).toBe('APSETRI');
	});
});

describe('revue de code P1', () => {
	it('H-1 : compte corrigé puis rétabli, la base retrouve sa ligne de TVA (ni bouton, ni base déclarée manquante)', async () => {
		mount();
		await settle();
		await venteProposee();
		await fireEvent.click(screen.getByTestId('journal-entries-vat-add-tax-line-0'));
		await settle();
		await pick(0, '3200');
		expect(champCode(0).value).toBe('Aucune');
		// La ligne de TVA reste, sans base : l'écran le dit.
		expect(screen.getByTestId('journal-entries-vat-declared-base-missing-1')).toBeTruthy();
		await pick(0, '3000');
		expect(champCode(0).value).toContain('Selon compte');
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-declared-base-missing-1')).toBeNull();
		await libelle('Vente');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0].vat).toEqual({ codeId: id('TVA'), role: 'base', group: 1 });
		expect(body.lines[1].vat).toEqual({ codeId: id('TVA'), role: 'tax', group: 1 });
	});

	// Revue de code P3, M-1 (choix C-0-12) : l'utilisateur suit l'invite de la base déclarée,
	// puis ajoute la base. Un seul groupe, base déclarée effacée, ni bouton ni « aucune ligne de TVA ».
	async function tvaDeclareePuisBase(tva: string) {
		mount();
		await settle();
		await pick(0, '2200');
		await saisir(credit(0), tva);
		await choisirCode(0, 'TVA');
		expect(screen.getByTestId('journal-entries-vat-declared-base-missing-0')).toBeTruthy();
		await saisir(screen.getByTestId('journal-entries-vat-declared-base-0') as HTMLInputElement, '100.00');
		await settle();
		await pick(1, '3000');
		await saisir(credit(1), '100.00');
		await settle();
	}

	it('P3-M-1 : TVA codée avant sa base, base déclarée tapée, puis base ajoutée : un seul groupe', async () => {
		await tvaDeclareePuisBase('8.10');
		expect(champCode(1).value).toContain('Selon compte');
		expect(screen.queryByTestId('journal-entries-vat-declared-base-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-1')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-missing-1')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-deviation-0')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: /Ajouter une ligne/ }));
		await pick(2, '1020');
		await saisir(debit(2), '108.10');
		await libelle('Vente');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0].vat).toEqual({ codeId: id('TVA'), role: 'tax', group: 1 });
		expect(body.lines[1].vat).toEqual({ codeId: id('TVA'), role: 'base', group: 1 });
	});

	it('P2-M-1 repris : TVA à base déclarée qui ne correspond pas à la base ajoutée : l’écart s’affiche', async () => {
		await tvaDeclareePuisBase('9.10');
		expect(screen.queryByTestId('journal-entries-vat-declared-base-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-1')).toBeNull();
		expect(screen.getByTestId('journal-entries-vat-deviation-0').textContent).toContain('TVA attendue 8.10, saisie 9.10');
	});

	it('P3-M-1 : écriture relue, code de la base changé puis remis : ni bouton ni avis, base déclarée effacée', async () => {
		mount({ initialEntry: RELUE });
		await settle();
		expect(screen.getByTestId('journal-entries-vat-declared-base-1')).toBeTruthy();
		await choisirCode(0, 'TVARED');
		await choisirCode(0, 'TVA');
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-missing-0')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-declared-base-1')).toBeNull();
		await valider();
		const body = updateMock.mock.calls[0][1];
		expect(body.lines[0].vat).toEqual({ codeId: id('TVA'), role: 'base', group: 2 });
		expect(body.lines[1].vat).toEqual({ codeId: id('TVA'), role: 'tax', group: 2 });
	});

	// Revue de code P2, L-1 : le chemin 3 au formulaire (ligne de TVA codée avant sa base).
	it('H-1, chemin 3 : ligne de TVA codée avant sa base, la base la rejoint (aucun bouton)', async () => {
		mount();
		await settle();
		await pick(0, '2200');
		await saisir(credit(0), '8.10');
		await choisirCode(0, 'TVA');
		await pick(1, '3000');
		await saisir(credit(1), '100.00');
		await settle();
		expect(champCode(1).value).toContain('Selon compte');
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-1')).toBeNull();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: /Ajouter une ligne/ }));
		await pick(2, '1020');
		await saisir(debit(2), '108.10');
		await libelle('Vente');
		await valider();
		const body = createMock.mock.calls[0][0];
		expect(body.lines[0].vat).toEqual({ codeId: id('TVA'), role: 'tax', group: 1 });
		expect(body.lines[1].vat).toEqual({ codeId: id('TVA'), role: 'base', group: 1 });
	});

	it('AC-1 : ligne relue codée sous `not_registered` : colonne, et l’avis', async () => {
		statusMock.mockResolvedValue(NON_INSCRITE);
		mount({ initialEntry: RELUE });
		await settle();
		expect(enTete()).not.toBeNull();
		expect(champCode(0).value).toContain('TVA');
		expect(screen.getByTestId('journal-entries-vat-notice-not-subject')).toBeTruthy();
	});

	it('AC-3 : voie multi-devises de `selectAccount` : proposition posée, puis retirée', async () => {
		mount({ multiCurrency: true });
		await settle();
		await pick(0, '3000');
		expect(proposeMock).toHaveBeenCalledWith(VENTES, DATE);
		expect(champCode(0).value).toBe('Selon compte : Ventes au taux normal, 8,1 % (TVA · 303)');
		await pick(0, '3200');
		expect(champCode(0).value).toBe('Aucune');
	});

	it('AC-4 : bouton désactivé hors des états de saisie (envoi en cours)', async () => {
		let fin!: (r: unknown) => void;
		createMock.mockImplementationOnce(() => new Promise((r) => (fin = r)));
		mount();
		await settle();
		await venteProposee('100.00');
		await libelle('Vente');
		expect((screen.getByTestId('journal-entries-vat-add-tax-line-0') as HTMLButtonElement).disabled).toBe(false);
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await settle();
		expect(createMock).toHaveBeenCalled();
		expect((screen.getByTestId('journal-entries-vat-add-tax-line-0') as HTMLButtonElement).disabled).toBe(true);
		fin({ id: 1, lines: [] });
		await settle();
	});

	it('AC-4 : compte de rôle différé qui porte déjà un code : sélecteur actif, « Aucune » le retire', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await choisirCode(0, 'IPI');
		await pick(0, '2201');
		expect(champCode(0).disabled).toBe(false);
		expect(champCode(0).value).toContain('(IPI · 405)');
		await fireEvent.click(champCode(0));
		await fireEvent.mouseDown(screen.getByTestId('journal-entry-line-0-vat-code-none'));
		await settle();
		expect(champCode(0).value).toBe('Aucune');
		expect(champCode(0).disabled).toBe(true);
	});

	it('AC-4 : ligne de TVA jamais recalculée quand la date change, ni à l’arrivée des taux de la nouvelle date', async () => {
		statusMock.mockImplementation(async (d: string) => statut({ date: d }));
		mount();
		await settle();
		await venteProposee();
		await fireEvent.click(screen.getByTestId('journal-entries-vat-add-tax-line-0'));
		await settle();
		expect(credit(1).value).toBe('8.10');
		// 2023 : taux normal de 7,7 % (liste datée de la nouvelle date).
		await saisir(document.getElementById('entry-date') as HTMLInputElement, '2023-06-01');
		await new Promise((r) => setTimeout(r, 350));
		await settle();
		expect(listMock).toHaveBeenCalledWith('2023-06-01');
		expect(credit(1).value).toBe('8.10');
		expect(screen.getByTestId('journal-entries-vat-deviation-1').textContent).toContain('TVA attendue 7.70, saisie 8.10');
	});

	it('AC-4 : écriture relue codée `TVA`, base ajoutée au code `TVARED` : bouton de ce groupe offert, sans avis', async () => {
		mount({ initialEntry: RELUE });
		await settle();
		await fireEvent.click(screen.getByRole('button', { name: /Ajouter une ligne/ }));
		await pick(3, '3200');
		await choisirCode(3, 'TVARED');
		await saisir(credit(3), '50.00');
		await settle();
		expect(screen.getByTestId('journal-entries-vat-add-tax-line-3')).toBeTruthy();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		expect(screen.queryByText(/Une ligne de TVA est déjà saisie/)).toBeNull();
	});

	// Release des Epics 81 à 83, revue d'intégration P2 (F4) : sous gel des montants (Epic 88),
	// aucune ligne ne s'ajoute ; le bouton de la ligne de TVA est grisé comme « Ajouter une
	// ligne », le code TVA restant modifiable.
	it('gel des montants : bouton de la ligne de TVA offert mais grisé', async () => {
		const permis = { verdict: 'allowed', cause: null } as const;
		const cause = {
			code: 'ACCOUNT_FROZEN_AMOUNTS',
			label: '3000',
			details: { accountId: VENTES, accountNumber: '3000', through: '2026-12-31' },
		};
		const sansTva = (editPermission: unknown) =>
			({
				...RELUE,
				lines: [RELUE.lines[0], { ...RELUE.lines[2], debit: '100.0000' }],
				editPermission,
			}) as unknown as JournalEntryResponse;
		mount({
			initialEntry: sansTva({
				amounts: { verdict: 'refused', cause },
				vatAttributes: permis,
				otherAttributes: permis,
				attachDocument: permis,
				deleteDocument: permis,
				freezes: [cause],
			}),
		});
		await settle();
		expect((screen.getByTestId('journal-entries-vat-add-tax-line-0') as HTMLButtonElement).disabled).toBe(true);
	});

	it('sans gel : le même bouton de la ligne de TVA est actif', async () => {
		mount({ initialEntry: { ...RELUE, lines: [RELUE.lines[0], { ...RELUE.lines[2], debit: '100.0000' }] } });
		await settle();
		expect((screen.getByTestId('journal-entries-vat-add-tax-line-0') as HTMLButtonElement).disabled).toBe(false);
	});

	it('AC-7 : proposition en vol pour une ligne devant laquelle s’insère une ligne de TVA : elle atteint la bonne ligne', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await choisirCode(0, 'IPI');
		await saisir(debit(0), '100.00');
		let lente!: (r: unknown) => void;
		proposeMock.mockImplementationOnce(() => new Promise((r) => (lente = r)));
		await pick(1, '3000');
		await fireEvent.click(screen.getByTestId('journal-entries-vat-add-tax-line-0'));
		await settle();
		// La ligne de TVA (1170) est au rang 1, la ligne en attente au rang 2.
		expect(debit(1).value).toBe('8.10');
		lente({ vatCodeId: id('TVA'), source: 'account', method: 'effective' });
		await settle();
		expect(champCode(2).value).toContain('Selon compte');
		expect(champCode(1).value).toContain('(IPI · 405)');
	});

	it('AC-7 : proposition en vol pour une ligne retirée : ignorée', async () => {
		mount();
		await settle();
		await pick(0, '4000');
		await pick(1, '1020');
		await fireEvent.click(screen.getByRole('button', { name: /Ajouter une ligne/ }));
		let lente!: (r: unknown) => void;
		proposeMock.mockImplementationOnce(() => new Promise((r) => (lente = r)));
		await pick(2, '3000');
		await fireEvent.click(screen.getAllByRole('button', { name: 'Retirer cette ligne' })[2]);
		await settle();
		lente({ vatCodeId: id('TVA'), source: 'account', method: 'effective' });
		await settle();
		expect(screen.getAllByRole('textbox', { name: 'Compte' })).toHaveLength(2);
		expect(champCode(0).value).toBe('Aucune');
		expect(champCode(1).value).toBe('Aucune');
	});

	it('AC-7 : un refus de ligne suit l’insertion de la ligne de TVA', async () => {
		createMock.mockRejectedValueOnce({
			code: 'VAT_SALE_CODE_ON_EXPENSE_DEBIT',
			status: 400,
			message: 'Ligne 2 : refus de la ligne de banque.',
			details: { line: 2 },
		});
		mount();
		await settle();
		await venteProposee('100.00');
		await libelle('Vente');
		await valider();
		expect(screen.getByTestId('journal-entry-line-refusal-1').textContent).toContain('refus de la ligne de banque');
		await fireEvent.click(screen.getByTestId('journal-entries-vat-add-tax-line-0'));
		await settle();
		expect(screen.queryByTestId('journal-entry-line-refusal-1')).toBeNull();
		expect(screen.getByTestId('journal-entry-line-refusal-2').textContent).toContain('refus de la ligne de banque');
	});
});

// ---------------------------------------------------------------------------
// Story 86-3b (AC-10) — l’activité d’une ligne d’exportation
// ---------------------------------------------------------------------------

function activite(id: number, numero: string, active = true): VatActivity {
	return {
		id,
		activityNumber: numero,
		label: `Activité ${numero}`,
		active,
		inUse: false,
		version: 0,
		createdAt: '',
		updatedAt: '',
	};
}

const champActivite = (i: number) =>
	screen.queryByTestId(`journal-entries-vat-line-${i}-activity`) as HTMLSelectElement | null;


async function exportation() {
	mount();
	await settle();
	await pick(0, '3200');
	await choisirCode(0, 'EXPORT');
	await saisir(credit(0), '100.00');
	await pick(1, '1020');
	await saisir(debit(1), '100.00');
	await settle();
}

describe('champ « Activité » d’une ligne d’exportation (86-3b)', () => {
	beforeEach(() => {
		activitiesMock.mockReset();
		reinitialiserActivites();
		statusMock.mockResolvedValue(statut({}, 'net_tax_rate'));
		proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: 'net_tax_rate' });
		activitiesMock.mockResolvedValue([activite(11, '11111'), activite(22, '22222'), activite(33, '33333', false)]);
	});

	it('TDFN, vente au chiffre 220 : le champ paraît, « Non ventilée » et les activités actives', async () => {
		await exportation();
		const champ = champActivite(0);
		expect(champ).not.toBeNull();
		const options = [...champ!.options].map((o) => o.textContent?.trim());
		expect(options).toEqual(['Non ventilée', '11111 — Activité 11111', '22222 — Activité 22222']);
		expect(champ!.value).toBe('');
		expect(champActivite(1)).toBeNull();
	});

	it('au taux forfaitaire aussi ; en méthode effective, jamais', async () => {
		statusMock.mockResolvedValue(statut({}, 'flat_rate'));
		await exportation();
		expect(champActivite(0)).not.toBeNull();
		cleanup();
		statusMock.mockResolvedValue(statut({}, 'effective'));
		await exportation();
		expect(champActivite(0)).toBeNull();
	});

	it('revue P1, M1 — la date passe en méthode effective : l’activité posée reste visible, signalée, et se retire', async () => {
		await exportation();
		await fireEvent.change(champActivite(0)!, { target: { value: '22' } });
		statusMock.mockResolvedValue(statut({}, 'effective'));
		await saisir(document.getElementById('entry-date') as HTMLInputElement, '2026-04-01');
		await new Promise((r) => setTimeout(r, 350));
		await settle();
		expect(champActivite(0)).not.toBeNull();
		expect(champActivite(0)!.value).toBe('22');
		expect(screen.getByTestId('journal-entries-vat-line-0-activity-not-allowed').textContent).toContain('Non ventilée');
		await fireEvent.change(champActivite(0)!, { target: { value: '' } });
		// Retirée : le champ disparaît (plus rien à lever), et rien n'est envoyé.
		expect(champActivite(0)).toBeNull();
		await libelle('Exportation');
		await valider();
		expect(createMock.mock.calls[0][0].lines[0].vat).toEqual({ codeId: id('EXPORT'), role: 'base', group: 1 });
	});

	it('revue P2, M1 — statut de la nouvelle date en chargement ou en échec : aucune phrase « non admise »', async () => {
		for (const prep of [
			() => statusMock.mockReturnValue(new Promise<VatStatusResponse>(() => {})),
			() => statusMock.mockRejectedValue(new Error('réseau')),
		]) {
			await exportation();
			await fireEvent.change(champActivite(0)!, { target: { value: '22' } });
			prep();
			await saisir(document.getElementById('entry-date') as HTMLInputElement, '2026-04-01');
			await new Promise((r) => setTimeout(r, 350));
			await settle();
			expect(champActivite(0)!.value).toBe('22');
			expect(screen.queryByTestId('journal-entries-vat-line-0-activity-not-allowed')).toBeNull();
			cleanup();
			statusMock.mockResolvedValue(statut({}, 'net_tax_rate'));
		}
	});

	it('revue P3, L2 — liste des codes de la nouvelle date en échec (liste d’une autre date gardée) : aucune phrase', async () => {
		await exportation();
		await fireEvent.change(champActivite(0)!, { target: { value: '22' } });
		statusMock.mockResolvedValue(statut({ date: '2026-04-01' }, 'effective'));
		listMock.mockImplementation(async (date?: string) => {
			if (date === '2026-04-01') throw new Error('réseau');
			return date ? aLaDate(JEU, date) : JEU;
		});
		await saisir(document.getElementById('entry-date') as HTMLInputElement, '2026-04-01');
		await new Promise((r) => setTimeout(r, 350));
		await settle();
		expect(statusMock).toHaveBeenCalledWith('2026-04-01');
		expect(champActivite(0)!.value).toBe('22');
		expect(screen.queryByTestId('journal-entries-vat-line-0-activity-not-allowed')).toBeNull();
	});

	it('revue P4, L-1 — retour à la date de la liste affichée après une lecture échouée : le signal juste reparaît', async () => {
		await exportation();
		await fireEvent.change(champActivite(0)!, { target: { value: '22' } });
		statusMock.mockImplementation(async (date: string) => statut({ date }, 'effective'));
		listMock.mockImplementation(async (date?: string) => {
			if (date === '2026-05-01') throw new Error('réseau');
			return date ? aLaDate(JEU, date) : JEU;
		});
		const changerDate = async (d: string) => {
			await saisir(document.getElementById('entry-date') as HTMLInputElement, d);
			await new Promise((r) => setTimeout(r, 350));
			await settle();
		};
		await changerDate('2026-04-01');
		expect(screen.queryByTestId('journal-entries-vat-line-0-activity-not-allowed')).not.toBeNull();
		await changerDate('2026-05-01');
		expect(screen.queryByTestId('journal-entries-vat-line-0-activity-not-allowed')).toBeNull();
		await changerDate('2026-04-01');
		expect(screen.queryByTestId('journal-entries-vat-line-0-activity-not-allowed')).not.toBeNull();
	});

	it('un code qui n’est pas au chiffre 220 : pas de champ', async () => {
		mount();
		await settle();
		await pick(0, '3200');
		for (const code of ['PSETR', 'TRANSF', 'EXCLU']) {
			await choisirCode(0, code);
			expect(champActivite(0)).toBeNull();
		}
	});

	it('l’activité choisie part dans `vat.activityId` ; « Non ventilée » ne l’envoie pas', async () => {
		await exportation();
		await fireEvent.change(champActivite(0)!, { target: { value: '22' } });
		await libelle('Exportation');
		await valider();
		expect(createMock.mock.calls[0][0].lines[0].vat).toEqual({
			codeId: id('EXPORT'),
			role: 'base',
			group: 1,
			activityId: 22,
		});
		cleanup();
		createMock.mockClear();
		await exportation();
		await libelle('Exportation');
		await valider();
		expect(createMock.mock.calls[0][0].lines[0].vat).toEqual({ codeId: id('EXPORT'), role: 'base', group: 1 });
	});

	// Story 121-5, reprise de la 0.32.0 : l'activité (86-3b) compte dans la saisie en cours (#1317).
	it('en modification, l’activité seule changée retient la sortie de la page', async () => {
		resetUnsavedChangesForTests();
		authState.login({ userId: '1', username: 'c', role: 'Comptable', expiresIn: 3600 });
		gardes.length = 0;
		const [base, , banque] = RELUE.lines;
		mount({
			initialEntry: {
				...RELUE,
				lines: [
					{ ...base, accountId: VENTES_SANS, vat: { codeId: id('EXPORT'), role: 'base', group: 1, activityId: 11 } },
					{ ...banque, debit: '100.0000' },
				],
			},
		});
		await settle();
		const retenue = () => {
			const cancel = vi.fn();
			for (const f of gardes) f({ type: 'link', to: { url: new URL('/accounts', location.origin) }, cancel });
			return cancel.mock.calls.length > 0;
		};
		expect(champActivite(0)!.value).toBe('11');
		expect(retenue()).toBe(false);
		await fireEvent.change(champActivite(0)!, { target: { value: '22' } });
		expect(retenue()).toBe(true);
		await authState.logout();
		resetUnsavedChangesForTests();
	});

	it('le code change : l’activité se retire et n’est pas envoyée', async () => {
		await exportation();
		await fireEvent.change(champActivite(0)!, { target: { value: '11' } });
		await choisirCode(0, 'PSETR');
		expect(champActivite(0)).toBeNull();
		await choisirCode(0, 'EXPORT');
		expect(champActivite(0)!.value).toBe('');
		await libelle('Exportation');
		await valider();
		expect(createMock.mock.calls[0][0].lines[0].vat).not.toHaveProperty('activityId');
	});
});
