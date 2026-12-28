/**
 * Story 82-2b (AC-1) — le dialogue « Modifier les attributs » : champs selon le verdict et la
 * garde, cellules de TVA selon le statut de la date, rôle et groupe dérivés au choix,
 * corps envoyé (diff), refus sous la ligne, accusé, version périmée, accessibilité.
 *
 * Les codes de test sont tirés de la fixture du jeu suisse (81-1d) et retrouvés **par genre et
 * catégorie** (`find` local), jamais par un nom écrit en dur.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_: string, k: string) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
const toastMock = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn(), warning: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: toastMock }));

const patchMock = vi.hoisted(() => vi.fn());
vi.mock('./journal-entries.api', () => ({ patchLineAttributes: (...a: unknown[]) => patchMock(...a) }));
const listVatCodesMock = vi.hoisted(() => vi.fn());
const proposeMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (...a: unknown[]) => listVatCodesMock(...a),
	proposeVatCode: (...a: unknown[]) => proposeMock(...a),
}));
const statusMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatStatus: (...a: unknown[]) => statusMock(...a) }));
// Story 86-3b : le magasin des activités (champ « Activité » d'une exportation).
const activitiesMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({
	listVatActivities: (...a: unknown[]) => activitiesMock(...a),
}));
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: () =>
		Promise.resolve([
			{ id: 3, parentId: null, code: 'P1', name: 'Projet un', description: null, archived: false, startDate: null, endDate: null, version: 1, createdAt: '' },
			{ id: 4, parentId: null, code: 'P2', name: 'Projet deux', description: null, archived: true, startDate: null, endDate: null, version: 1, createdAt: '' },
		]),
}));

import LineAttributesDialog from './LineAttributesDialog.svelte';
import { reinitialiserActivites } from '$lib/features/vat-activities/vat-activities-store.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import { aLaDate, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type {
	EditPermission,
	EditVerdict,
	FreezeCause,
	JournalEntryDetailResponse,
	JournalEntryLineResponse,
} from './journal-entries.types';

const DATE = '2026-03-04';
const JEU = jeuSuisse();
const find = (pred: (c: VatCodeResponse) => boolean): VatCodeResponse => {
	const c = JEU.find(pred);
	if (!c) throw new Error('fixture : code absent');
	return c;
};
/** Vente au taux normal, sans chiffre posé ; vente au taux réduit, sans chiffre posé. */
const VENTE = find((c) => c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null);
const VENTE_RED = find((c) => c.kind === 'sale' && c.rateCategory === 'reduced' && c.formBox === null);

function account(id: number, over: Partial<AccountResponse>): AccountResponse {
	return {
		id,
		companyId: 1,
		number: String(id),
		name: `Compte ${id}`,
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		...over,
	} as AccountResponse;
}

const ACCOUNTS = [
	account(1100, { accountType: 'Asset', name: 'Débiteurs' }),
	account(3000, { accountType: 'Revenue', name: 'Ventes', defaultVatCodeId: VENTE.id }),
	account(2200, { accountType: 'Liability', name: 'TVA due', role: 'VatPayable' }),
	account(2201, { accountType: 'Liability', name: 'TVA due différée', role: 'VatPayableDeferred' }),
];

function line(over: Partial<JournalEntryLineResponse>): JournalEntryLineResponse {
	return {
		id: 1,
		accountId: 1100,
		lineOrder: 1,
		debit: '0.00',
		credit: '0.00',
		projectId: null,
		letteringKey: null,
		letteringCode: null,
		letteringOrigin: null,
		...over,
	};
}

const verrou: FreezeCause = { code: 'PERIOD_LOCKED', label: '2026-03-31', details: { through: '2026-03-31' } };
const montants: FreezeCause = {
	code: 'ACCOUNT_FROZEN_AMOUNTS',
	label: '1100',
	details: { accountId: 1100, accountNumber: '1100', through: '2026-03-31' },
};
const clos: FreezeCause = { code: 'FISCAL_YEAR_CLOSED', label: '2025', details: { fiscalYearName: '2025' } };

function perm(amounts: EditVerdict, vat: EditVerdict, other: EditVerdict, cause: FreezeCause | null): EditPermission {
	const v = (verdict: EditVerdict) => ({ verdict, cause: verdict === 'allowed' ? null : cause });
	return {
		amounts: v(amounts),
		vatAttributes: v(vat),
		otherAttributes: v(other),
		// Story 41-5 — sans effet sur les attributs de ligne.
		attachDocument: v('allowed'),
		deleteDocument: v('allowed'),
		freezes: cause ? [cause] : [],
	};
}

const CODED_LINES = [
	line({ id: 1, accountId: 1100, lineOrder: 1, debit: '108.10' }),
	line({ id: 2, accountId: 3000, lineOrder: 2, credit: '100.00', vat: { codeId: VENTE.id, role: 'base', group: 1 } }),
	line({ id: 3, accountId: 2200, lineOrder: 3, credit: '8.10', vat: { codeId: VENTE.id, role: 'tax', group: 1 } }),
];

function entry(over: Partial<JournalEntryDetailResponse> = {}): JournalEntryDetailResponse {
	return {
		id: 7,
		companyId: 1,
		fiscalYearId: 1,
		entryNumber: 12,
		entryDate: DATE,
		journal: 'Ventes',
		description: 'Vente',
		version: 5,
		reversesEntryId: null,
		lines: CODED_LINES,
		createdAt: '',
		updatedAt: '',
		reversedByEntryId: null,
		reversable: true,
		reversalBlockedBy: null,
		reversalBlockedLabel: null,
		// Gel des montants d'un compte : le dialogue est le seul chemin, TVA et libellé ouverts.
		// (Sous verrou de période, le code TVA est figé — décision du mainteneur, Epic 84.)
		modifiable: true,
		modificationBlockedBy: null,
		modificationBlockedLabel: null,
		editPermission: perm('refused', 'allowed', 'allowed', montants),
		sourceDocument: null,
		...over,
	};
}

function status(over: Partial<VatStatusResponse> = {}): VatStatusResponse {
	return {
		date: DATE,
		subject: true,
		reason: null,
		registration: { id: 1, registeredFrom: '2020-01-01', registeredTo: null },
		setting: { year: 2026, method: 'effective', periodicity: 'quarterly' } as VatStatusResponse['setting'],
		...over,
	};
}

const handlers = () => ({
	onSaved: vi.fn(),
	onStale: vi.fn(),
	onCancel: vi.fn(),
	onCloseAutoFocus: vi.fn((e: Event) => e.preventDefault()),
});

function open(props: Partial<Record<string, unknown>> = {}) {
	const h = handlers();
	const r = render(LineAttributesDialog, {
		props: {
			entry: entry(),
			accounts: ACCOUNTS,
			accountsLoadError: false,
			vatCodes: JEU,
			role: 'Admin',
			status: { state: 'ok', status: status() },
			...h,
			...props,
		},
	});
	return { r, ...h };
}

/** Ouvre la liste du sélecteur d'une ligne et choisit l'option du code (testid du composant de 81-1d). */
async function choose(lineId: number, code: VatCodeResponse) {
	const field = await screen.findByTestId(`line-attributes-${lineId}-vat-code`);
	await waitFor(() => expect((field as HTMLInputElement).disabled).toBe(false));
	await fireEvent.click(field);
	const option = await screen.findByTestId(`line-attributes-${lineId}-vat-code-option-${code.code}`);
	await fireEvent.mouseDown(option);
}

const save = () => screen.getByTestId('line-attributes-save') as HTMLButtonElement;

function apiError(code: string, status: number, message: string, details?: Record<string, unknown>) {
	return { code, status, message, details };
}

beforeEach(() => {
	patchMock.mockReset();
	listVatCodesMock.mockReset();
	listVatCodesMock.mockImplementation(async (date: string) => aLaDate(JEU, date));
	proposeMock.mockReset();
	statusMock.mockReset();
	statusMock.mockResolvedValue(status());
	toastMock.error.mockReset();
	scrollSpy.mockReset();
	// jsdom n'a pas `scrollIntoView` : un espion, pour voir ce que le dialogue amène à l'écran.
	Element.prototype.scrollIntoView = scrollSpy as unknown as Element['scrollIntoView'];
});
afterEach(() => {
	cleanup();
	delete (Element.prototype as Partial<Element>).scrollIntoView;
});

const scrollSpy = vi.fn();

describe('LineAttributesDialog — cellule de code (sélecteur de 81-1d)', () => {
	it('les cellules sont des VatCodeSelect chargés à la date de l’écriture ; aucune proposition', async () => {
		open();
		expect(await screen.findByTestId('line-attributes-2-vat-code')).toBeTruthy();
		expect(listVatCodesMock).toHaveBeenCalledWith(DATE);
		expect(proposeMock).not.toHaveBeenCalled();
	});

	it('défaut du compte marqué, aucun « Selon compte » (le geste ne propose rien)', async () => {
		open();
		const field = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		await waitFor(() => expect(field.value).toContain('(défaut du compte)'));
		expect(field.value).not.toContain('Selon compte');
	});

	it('code porté devenu inactif : gardé et marqué', async () => {
		const inactif = JEU.map((c) => (c.id === VENTE.id ? { ...c, active: false } : c));
		listVatCodesMock.mockImplementation(async (date: string) => aLaDate(inactif, date));
		open();
		const field = await screen.findByTestId('line-attributes-2-vat-code');
		await waitFor(() => expect((field as HTMLInputElement).disabled).toBe(false));
		await fireEvent.click(field);
		const option = await screen.findByTestId(`line-attributes-2-vat-code-option-${VENTE.code}`);
		expect(option.textContent).toContain('(inactif)');
	});

	it('ligne tax : sans type de compte, un code de vente en tête et non sous « Autres codes… »', async () => {
		open();
		const field = await screen.findByTestId('line-attributes-3-vat-code');
		await waitFor(() => expect((field as HTMLInputElement).disabled).toBe(false));
		await fireEvent.click(field);
		expect(await screen.findByTestId(`line-attributes-3-vat-code-option-${VENTE_RED.code}`)).toBeTruthy();
	});
});

describe('LineAttributesDialog — rôle et groupe dérivés, corps envoyé', () => {
	it('rien de changé : envoi désactivé', async () => {
		open();
		await screen.findByTestId('line-attributes-2-vat-code');
		expect(save().disabled).toBe(true);
	});

	it('code posé sur une base : rôle base, groupe de groupFor ; seule la ligne changée part, avec la version', async () => {
		const { onSaved } = open();
		await choose(2, VENTE_RED);
		expect(screen.getByTestId('line-attributes-role-2').textContent).toContain('Groupe 2');
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(onSaved).toHaveBeenCalled());
		expect(patchMock).toHaveBeenCalledWith(7, {
			version: 5,
			lines: [{ lineId: 2, vat: { codeId: VENTE_RED.id, role: 'base', group: 2 } }],
		});
	});

	it('code posé sur un compte de TVA : rôle tax', async () => {
		const e = entry({ lines: [CODED_LINES[0], line({ id: 3, accountId: 2200, lineOrder: 2, credit: '8.10' })] });
		open({ entry: e });
		await choose(3, VENTE);
		// Rôle et groupe séparés par « · » entouré d'espaces (texte rendu, pas « TVA ·Groupe »).
		expect(screen.getByTestId('line-attributes-role-3').textContent?.replace(/\s+/g, ' ').trim()).toMatch(
			/^TVA · Groupe \d+$/,
		);
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalled());
		expect(patchMock.mock.calls[0][1].lines[0].vat.role).toBe('tax');
	});

	it('base recodée, ligne tax gardée : refus sous la ligne tax (rang de l’écriture), puis les deux recodées dans un envoi', async () => {
		open();
		await choose(2, VENTE_RED);
		patchMock.mockRejectedValueOnce(
			apiError('VAT_GROUP_MIXED_CODES', 400, 'Codes mêlés dans le groupe', { line: 3 }),
		);
		await fireEvent.click(save());
		expect((await screen.findByTestId('line-attributes-line-error-3')).textContent).toContain('Codes mêlés');
		await choose(3, VENTE_RED);
		patchMock.mockResolvedValueOnce({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalledTimes(2));
		expect(patchMock.mock.calls[1][1].lines.map((l: { lineId: number }) => l.lineId)).toEqual([2, 3]);
	});

	it('refus de forme : rang de la requête traduit en ligne envoyée', async () => {
		open();
		await choose(3, VENTE_RED);
		patchMock.mockRejectedValueOnce(apiError('VALIDATION_ERROR', 400, 'lines[1].vat.baseAmount invalide', { line: 1 }));
		await fireEvent.click(save());
		expect((await screen.findByTestId('line-attributes-line-error-3')).textContent).toContain('baseAmount');
	});

	it('base déclarée : seulement sur une ligne tax ; changée, elle part', async () => {
		open();
		await screen.findByTestId('line-attributes-2-vat-code');
		expect(screen.queryByTestId('line-attributes-base-2')).toBeNull();
		const base = screen.getByTestId('line-attributes-base-3') as HTMLInputElement;
		await waitFor(() => expect(base.disabled).toBe(false));
		await fireEvent.input(base, { target: { value: '100' } });
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalled());
		expect(patchMock.mock.calls[0][1].lines).toEqual([
			{ lineId: 3, vat: { codeId: VENTE.id, role: 'tax', group: 1, baseAmount: '100' } },
		]);
	});

	it('libellé et projet : description rognée et projectId de la seule ligne changée ; projet archivé non proposé', async () => {
		open({ entry: entry({ editPermission: perm('refused', 'allowed', 'allowed', null) }) });
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: ' Vente corrigée ' } });
		const select = screen.getByTestId('line-attributes-project-1') as HTMLSelectElement;
		await waitFor(() => expect(select.options.length).toBe(2));
		await fireEvent.change(select, { target: { value: '3' } });
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalled());
		expect(patchMock.mock.calls[0][1]).toEqual({
			version: 5,
			description: 'Vente corrigée',
			lines: [{ lineId: 1, projectId: 3 }],
		});
	});

	// Story 87-3b (revue P1, L-1) — une écriture de transition TVA : ses codes ne se changent pas (le
	// serveur refuse, rang 5 bis) ; les cellules TVA sont fermées et disent pourquoi ; le libellé reste.
	it('écriture de transition TVA : cellules de code fermées avec le motif, libellé ouvert', async () => {
		open({
			entry: entry({
				modifiable: false,
				modificationBlockedBy: 'VAT_TRANSITION_ENTRY',
				editPermission: perm('allowed', 'allowed', 'allowed', null),
			}),
		});
		const cellule = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		expect(cellule.disabled).toBe(true);
		const texte = screen.getByTestId('line-attributes-dialog').textContent ?? '';
		expect(texte).toContain('Le code TVA d’une écriture de transition TVA');
		// Revue P2 (L-2) : pas la phrase du verrou de la fiche, que le libellé ouvert contredirait.
		expect(texte).not.toContain('ne se modifie ni ne se supprime');
		expect((screen.getByTestId('line-attributes-description') as HTMLInputElement).disabled).toBe(false);
	});

	// Story 87-6a2 (AC-4, 87-3b P3 N-1) — l'en-tête dit ce qui reste modifiable. Mutation : la branche
	// `isVatTransitionEntry` retirée (l'en-tête ordinaire, qui dit le code TVA corrigeable).
	it('en-tête : écriture de transition → libellé et comptes analytiques seulement ; écriture ordinaire → code TVA compris', async () => {
		const { r } = open({
			entry: entry({
				modifiable: false,
				modificationBlockedBy: 'VAT_TRANSITION_ENTRY',
				editPermission: perm('allowed', 'allowed', 'allowed', null),
			}),
		});
		const transition = (await screen.findByTestId('line-attributes-intro')).textContent ?? '';
		expect(transition).toContain('seuls le libellé et les comptes analytiques se corrigent ici');
		expect(transition).not.toContain('seuls le code TVA');
		r.unmount();
		open();
		const ordinaire = (await screen.findByTestId('line-attributes-intro')).textContent ?? '';
		expect(ordinaire).toContain('seuls le code TVA, la base déclarée');
	});
});

// Story 87-6a2 (AC-5, 87-2a n° 5) — le rôle de chaque ligne codée, libellé de `lineRoleLabel`.
// Mutation : le retour à « TVA » pour `tax` et `tax_deferred` seulement (rien pour une base).
describe('LineAttributesDialog — rôles différés (87-6a2, AC-5)', () => {
	it('« Base », « TVA », « Base différée », « TVA différée »', async () => {
		const e = entry({
			lines: [
				line({ id: 1, accountId: 1100, lineOrder: 1, debit: '216.20' }),
				line({ id: 2, accountId: 3000, lineOrder: 2, credit: '100.00', vat: { codeId: VENTE.id, role: 'base', group: 1 } }),
				line({ id: 3, accountId: 2200, lineOrder: 3, credit: '8.10', vat: { codeId: VENTE.id, role: 'tax', group: 1 } }),
				line({ id: 4, accountId: 3000, lineOrder: 4, credit: '100.00', vat: { codeId: VENTE.id, role: 'base_deferred', group: 2 } }),
				line({ id: 5, accountId: 2200, lineOrder: 5, credit: '8.10', vat: { codeId: VENTE.id, role: 'tax_deferred', group: 2 } }),
			],
		});
		open({ entry: e });
		await screen.findByTestId('line-attributes-role-2');
		const role = (id: number) => screen.getByTestId(`line-attributes-role-${id}`).textContent?.replace(/\s+/g, ' ').trim();
		expect(role(2)).toBe('Base · Groupe 1');
		expect(role(3)).toBe('TVA · Groupe 1');
		expect(role(4)).toBe('Base différée · Groupe 2');
		expect(role(5)).toBe('TVA différée · Groupe 2');
	});
});

describe('LineAttributesDialog — cellules selon le statut de la date et la liste des codes', () => {
	const UNCODED = [
		line({ id: 1, accountId: 1100, lineOrder: 1, debit: '100.00' }),
		line({ id: 2, accountId: 3000, lineOrder: 2, credit: '100.00' }),
	];

	it('société non inscrite, aucune ligne codée : aucune cellule de TVA', async () => {
		open({ entry: entry({ lines: UNCODED }), status: { state: 'ok', status: status({ subject: false, reason: 'not_registered', setting: null }) } });
		await screen.findByTestId('line-attributes-description');
		expect(screen.queryByTestId('line-attributes-2-vat-code')).toBeNull();
	});

	it('statut non transmis : lu à l’ouverture, cellules absentes tant qu’il n’est pas arrivé', async () => {
		let resolve: (s: VatStatusResponse) => void = () => {};
		statusMock.mockReturnValue(new Promise((r) => (resolve = r)));
		open({ entry: entry({ lines: UNCODED }), status: null });
		await screen.findByTestId('line-attributes-description');
		expect(statusMock).toHaveBeenCalledWith(DATE);
		expect(screen.queryByTestId('line-attributes-2-vat-code')).toBeNull();
		resolve(status());
		expect(await screen.findByTestId('line-attributes-2-vat-code')).toBeTruthy();
	});

	it('année non réglée : cellules et avis', async () => {
		open({ entry: entry({ lines: UNCODED }), status: { state: 'ok', status: status({ subject: false, reason: 'year_not_set', setting: null }) } });
		expect(await screen.findByTestId('line-attributes-2-vat-code')).toBeTruthy();
		expect(screen.getByTestId('line-attributes-notice-year-not-set')).toBeTruthy();
	});

	it('statut illisible : cellules et avis (le serveur juge)', async () => {
		open({ entry: entry({ lines: UNCODED }), status: { state: 'error', status: null } });
		expect(await screen.findByTestId('line-attributes-2-vat-code')).toBeTruthy();
		expect(screen.getByTestId('line-attributes-notice-status-unreadable')).toBeTruthy();
	});

	it('TDFN : la phrase de 81-5a ; un code sur un compte de TVA rend VAT_TAX_LINE_NOT_ALLOWED sous la ligne', async () => {
		const tdfn = status({ setting: { year: 2026, method: 'net_tax_rate', periodicity: 'half_yearly' } as VatStatusResponse['setting'] });
		open({ status: { state: 'ok', status: tdfn } });
		expect(await screen.findByTestId('line-attributes-notice-net-tax-rate')).toBeTruthy();
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: 'x' } });
		patchMock.mockRejectedValueOnce(apiError('VAT_TAX_LINE_NOT_ALLOWED', 400, 'Aucune ligne de TVA', { line: 3 }));
		await fireEvent.click(save());
		expect((await screen.findByTestId('line-attributes-line-error-3')).textContent).toContain('Aucune ligne de TVA');
	});

	it('comptes non chargés : cellules désactivées, avis ; libellé ouvert', async () => {
		open({ accountsLoadError: true, accounts: [] });
		const field = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		expect(field.disabled).toBe(true);
		expect(screen.getByTestId('line-attributes-2-vat-code-hint').textContent).toContain('Les comptes n’ont pas pu être chargés');
		expect((screen.getByTestId('line-attributes-description') as HTMLInputElement).disabled).toBe(false);
	});

	it('liste des codes en chargement : cellules désactivées, phrase', async () => {
		listVatCodesMock.mockReturnValue(new Promise(() => {}));
		open();
		const field = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		expect(field.disabled).toBe(true);
		expect(screen.getByTestId('line-attributes-2-vat-code-hint').textContent).toContain('Chargement des codes TVA');
	});

	it('liste en échec : phrase, Réessayer recharge, libellé ouvert, aucun vat envoyé ; un rechargement ne re-dérive rien', async () => {
		listVatCodesMock.mockRejectedValueOnce(new Error('réseau'));
		open();
		await waitFor(() =>
			expect(screen.getByTestId('line-attributes-2-vat-code-hint').textContent).toContain('n’ont pas pu être chargés'),
		);
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: 'Vente bis' } });
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(screen.getByTestId('line-attributes-codes-retry'));
		await waitFor(() => expect(listVatCodesMock).toHaveBeenCalledTimes(2));
		await waitFor(() => expect((screen.getByTestId('line-attributes-2-vat-code') as HTMLInputElement).disabled).toBe(false));
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalled());
		expect(patchMock.mock.calls[0][1]).toEqual({ version: 5, description: 'Vente bis' });
	});

	it('rôle différé : ligne sans code désactivée, phrase ; ligne codée réduite au code porté', async () => {
		const e = entry({
			lines: [
				line({ id: 1, accountId: 1100, lineOrder: 1, debit: '10.00' }),
				line({ id: 4, accountId: 2201, lineOrder: 2, credit: '10.00' }),
				line({ id: 5, accountId: 2201, lineOrder: 3, credit: '0.00', vat: { codeId: VENTE.id, role: 'tax_deferred', group: 1 } }),
			],
		});
		open({ entry: e });
		const sans = (await screen.findByTestId('line-attributes-4-vat-code')) as HTMLInputElement;
		await waitFor(() => expect(screen.getByTestId('line-attributes-4-vat-code-hint').textContent).toContain('TVA différée'));
		expect(sans.disabled).toBe(true);
		const avec = screen.getByTestId('line-attributes-5-vat-code') as HTMLInputElement;
		await waitFor(() => expect(avec.disabled).toBe(false));
		await fireEvent.click(avec);
		const listbox = await screen.findByRole('listbox');
		const options = listbox.querySelectorAll('[role="option"]');
		expect(Array.from(options).map((o) => o.getAttribute('data-testid'))).toEqual([
			'line-attributes-5-vat-code-none',
			`line-attributes-5-vat-code-option-${VENTE.code}`,
		]);
	});
});

describe('LineAttributesDialog — verdicts, garde, accusé', () => {
	it('exercice clos, écriture saisie à la main : TVA désactivée par le verdict, libellé et projet ouverts', async () => {
		open({ entry: entry({ modificationBlockedBy: 'FISCAL_YEAR_CLOSED', editPermission: perm('refused', 'refused', 'needsAcknowledgement', clos) }) });
		const field = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		expect(field.disabled).toBe(true);
		expect(screen.getByTestId('line-attributes-2-vat-code-hint').textContent).toContain('« 2025 » est clôturé');
		expect((screen.getByTestId('line-attributes-description') as HTMLInputElement).disabled).toBe(false);
		expect((screen.getByTestId('line-attributes-project-1') as HTMLSelectElement).disabled).toBe(false);
	});

	it('pièce sous gel des montants : TVA active, libellé et projet désactivés avec la phrase de la pièce', async () => {
		open({ entry: entry({ modificationBlockedBy: 'OWNED_BY_INVOICE', reversalBlockedBy: 'OWNED_BY_INVOICE' }) });
		const field = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		await waitFor(() => expect(field.disabled).toBe(false));
		const desc = screen.getByTestId('line-attributes-description') as HTMLInputElement;
		expect(desc.disabled).toBe(true);
		expect((screen.getByTestId('line-attributes-project-1') as HTMLSelectElement).disabled).toBe(true);
		// Accessibilité : le champ désactivé désigne l'élément qui porte la cause.
		const id = desc.getAttribute('aria-describedby')!;
		expect(document.getElementById(id)?.textContent).toContain(
			'Le libellé et les comptes analytiques de cette écriture ne se changent pas ici',
		);
		expect(field.getAttribute('aria-label')).toBe('Code TVA, ligne 2');
	});

	it('contre-passation (aucune pièce) : la phrase de la garde ne parle pas d’une « écriture de pièce »', async () => {
		open({ entry: entry({ modificationBlockedBy: 'IS_A_REVERSAL', reversalBlockedBy: 'IS_A_REVERSAL' }) });
		const reason = await screen.findByTestId('line-attributes-other-reason');
		expect(reason.textContent).toContain('liée à une contre-passation');
		expect(reason.textContent).not.toContain('écriture de pièce');
	});

	/** Sous verrou de période : montants et codes TVA refusés, libellé et projets avec accusé (Epic 84). */
	const sousVerrou = () =>
		entry({
			modifiable: false,
			modificationBlockedBy: 'PERIOD_LOCKED',
			modificationBlockedLabel: '2026-03-31',
			editPermission: perm('refused', 'refused', 'needsAcknowledgement', verrou),
		});

	it('Comptable sous verrou de période : dialogue informatif, champs et envoi désactivés', async () => {
		open({ role: 'Comptable', entry: sousVerrou() });
		expect((await screen.findByTestId('line-attributes-admin-only')).textContent).toContain('Seul un Administrateur');
		expect((screen.getByTestId('line-attributes-2-vat-code') as HTMLInputElement).disabled).toBe(true);
		expect((screen.getByTestId('line-attributes-description') as HTMLInputElement).disabled).toBe(true);
		const hintId = (screen.getByTestId('line-attributes-description') as HTMLInputElement).getAttribute('aria-describedby')!;
		expect(document.getElementById(hintId.split(' ')[0])?.textContent).toContain('Seul un Administrateur');
		expect(save().disabled).toBe(true);
	});

	it('Administrateur sous verrou de période : le code TVA figé avec la phrase du verrou, sans accusé ; le libellé ouvert (Epic 84)', async () => {
		open({ entry: sousVerrou() });
		const field = (await screen.findByTestId('line-attributes-2-vat-code')) as HTMLInputElement;
		expect(field.disabled).toBe(true);
		expect(screen.getByTestId('line-attributes-2-vat-code-hint').textContent).toContain('La période est verrouillée jusqu’au 31.03.2026');
		expect(screen.queryByTestId('line-attributes-admin-only')).toBeNull();
		expect((screen.getByTestId('line-attributes-description') as HTMLInputElement).disabled).toBe(false);
	});

	it('accusé : 409 → avertissement (exercices, borne en forme suisse), Confirmer renvoie avec l’accusé', async () => {
		const { onSaved } = open();
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: 'Vente bis' } });
		patchMock.mockRejectedValueOnce(
			apiError('LINE_ATTRIBUTES_CLOSED_PERIOD', 409, 'Période close', { entryCount: 1, fiscalYears: ['2025'], lockedThrough: '2026-03-31' }),
		);
		await fireEvent.click(save());
		expect((await screen.findByTestId('line-attributes-warning-fiscal-years')).textContent).toContain('2025');
		expect(screen.getByTestId('line-attributes-warning-locked').textContent).toContain('31.03.2026');
		// Le pied qui porte *Confirmer* est amené à l'écran avec l'avertissement.
		await waitFor(() =>
			expect(scrollSpy.mock.contexts).toContain(screen.getByTestId('line-attributes-footer')),
		);
		expect(screen.getByTestId('line-attributes-footer').contains(screen.getByTestId('line-attributes-confirm'))).toBe(true);
		patchMock.mockResolvedValueOnce({ id: 7, version: 6, lines: [] });
		await fireEvent.click(screen.getByTestId('line-attributes-confirm'));
		await waitFor(() => expect(onSaved).toHaveBeenCalled());
		expect(patchMock.mock.calls[1][1]).toEqual({ version: 5, description: 'Vente bis', acknowledgeClosedPeriods: true });
	});

	it('403 ADMIN_ONLY (réponse simulée) : le message du serveur, dialogue ouvert', async () => {
		const { onCancel } = open();
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: 'Vente bis' } });
		patchMock.mockRejectedValueOnce(apiError('LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY', 403, 'Réservé à un Administrateur'));
		await fireEvent.click(save());
		expect((await screen.findByTestId('line-attributes-error')).textContent).toContain('Réservé à un Administrateur');
		expect(screen.getByTestId('line-attributes-error').getAttribute('role')).toBe('alert');
		expect(onCancel).not.toHaveBeenCalled();
	});

	it('refus du serveur (409 ENTRY_NOT_MODIFIABLE) affiché sans fermer le dialogue', async () => {
		const { onCancel, onStale } = open();
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: 'Vente bis' } });
		patchMock.mockRejectedValueOnce(apiError('ENTRY_NOT_MODIFIABLE', 409, 'Écriture d’une pièce'));
		await fireEvent.click(save());
		expect((await screen.findByTestId('line-attributes-error')).textContent).toContain('Écriture d’une pièce');
		expect(onCancel).not.toHaveBeenCalled();
		expect(onStale).not.toHaveBeenCalled();
	});

	it('version périmée : message, puis la fiche se relit (onStale)', async () => {
		const { onStale } = open();
		await fireEvent.input(screen.getByTestId('line-attributes-description'), { target: { value: 'Vente bis' } });
		patchMock.mockRejectedValueOnce(apiError('OPTIMISTIC_LOCK_CONFLICT', 409, 'Conflit'));
		await fireEvent.click(save());
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(toastMock.error).toHaveBeenCalledWith('Cette écriture a été modifiée entre-temps : la fiche a été rechargée.');
	});
});

// ---------------------------------------------------------------------------
// Story 86-3b (AC-10) — rattacher après coup une exportation à son activité
// ---------------------------------------------------------------------------

describe('LineAttributesDialog — activité d’une ligne d’exportation (86-3b)', () => {
	const EXPORT = find((c) => c.kind === 'sale' && c.formBox === 220);
	const tdfn = () =>
		status({ setting: { year: 2026, method: 'net_tax_rate', periodicity: 'half_yearly' } as VatStatusResponse['setting'] });
	const facture = (activityId?: number) =>
		entry({
			lines: [
				line({ id: 1, accountId: 1100, lineOrder: 1, debit: '250.00' }),
				line({
					id: 2,
					accountId: 3000,
					lineOrder: 2,
					credit: '250.00',
					vat: { codeId: EXPORT.id, role: 'base', group: 1, ...(activityId ? { activityId } : {}) },
				}),
			],
		});
	const champ = () => screen.queryByTestId('line-attributes-2-activity') as HTMLSelectElement | null;

	beforeEach(() => {
		reinitialiserActivites();
		activitiesMock.mockReset();
		activitiesMock.mockResolvedValue([
			{ id: 11, activityNumber: '11111', label: 'Conseil', active: true, inUse: false, version: 0, createdAt: '', updatedAt: '' },
			{ id: 33, activityNumber: '33333', label: 'Ancienne', active: false, inUse: true, version: 1, createdAt: '', updatedAt: '' },
		]);
	});

	it('TDFN : poser l’activité envoie le `vat` entier de la ligne, `activityId` compris', async () => {
		const { onSaved } = open({ entry: facture(), status: { state: 'ok', status: tdfn() } });
		await waitFor(() => expect(champ()).not.toBeNull());
		await waitFor(() => expect(champ()!.options.length).toBe(2));
		await fireEvent.change(champ()!, { target: { value: '11' } });
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(onSaved).toHaveBeenCalled());
		expect(patchMock).toHaveBeenCalledWith(7, {
			version: 5,
			lines: [{ lineId: 2, vat: { codeId: EXPORT.id, role: 'base', group: 1, activityId: 11 } }],
		});
	});

	it('une activité inactive déjà posée reste affichée, marquée « inactive » ; la retirer envoie `vat` sans elle', async () => {
		open({ entry: facture(33), status: { state: 'ok', status: tdfn() } });
		await waitFor(() => expect(champ()?.options.length).toBe(3));
		expect(champ()!.value).toBe('33');
		expect([...champ()!.options].map((o) => o.textContent?.trim())).toContain('33333 — Ancienne (inactive)');
		await fireEvent.change(champ()!, { target: { value: '' } });
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalled());
		expect(patchMock.mock.calls[0][1].lines).toEqual([{ lineId: 2, vat: { codeId: EXPORT.id, role: 'base', group: 1 } }]);
	});

	it('revue P1, M1 — activité relue en méthode effective : champ visible, signalé, retirable', async () => {
		open({ entry: facture(11) });
		await waitFor(() => expect(champ()?.options.length).toBe(2));
		expect(champ()!.value).toBe('11');
		expect(screen.getByTestId('line-attributes-2-activity-not-allowed').textContent).toContain('Non ventilée');
		await fireEvent.change(champ()!, { target: { value: '' } });
		patchMock.mockResolvedValue({ id: 7, version: 6, lines: [] });
		await fireEvent.click(save());
		await waitFor(() => expect(patchMock).toHaveBeenCalled());
		expect(patchMock.mock.calls[0][1].lines).toEqual([{ lineId: 2, vat: { codeId: EXPORT.id, role: 'base', group: 1 } }]);
	});

	it('revue P2, M1 — codes en chargement, statut illisible : aucune phrase « non admise » sur une exportation TDFN', async () => {
		listVatCodesMock.mockReturnValue(new Promise(() => {}));
		open({ entry: facture(11), status: { state: 'ok', status: tdfn() } });
		await waitFor(() => expect(champ()?.options.length).toBe(2));
		expect(screen.queryByTestId('line-attributes-2-activity-not-allowed')).toBeNull();
		cleanup();
		listVatCodesMock.mockImplementation(async (date: string) => aLaDate(JEU, date));
		open({ entry: facture(11), status: { state: 'error', status: null } });
		await waitFor(() => expect(champ()?.options.length).toBe(2));
		await screen.findByTestId('line-attributes-2-vat-code');
		expect(screen.queryByTestId('line-attributes-2-activity-not-allowed')).toBeNull();
	});

	it('revue P5, M-1 — « Réessayer » relit la liste du jour, non celle de la date : aucun signal jugé sur elle', async () => {
		// Liste de la date en échec ; « Réessayer » (`recharger`) relit la liste du **jour**, où le code
		// porterait un autre chiffre : le signal ne doit pas se juger sur elle.
		listVatCodesMock.mockImplementation(async (date: string) => {
			if (date === DATE) throw new Error('réseau');
			return aLaDate(JEU, date).map((c) => (c.id === EXPORT.id ? { ...c, formBox: 221 } : c));
		});
		open({ entry: facture(11), status: { state: 'ok', status: tdfn() } });
		await waitFor(() => expect(screen.getByTestId('line-attributes-codes-retry')).toBeTruthy());
		await fireEvent.click(screen.getByTestId('line-attributes-codes-retry'));
		await waitFor(() => expect(listVatCodesMock).toHaveBeenCalledTimes(2));
		expect(listVatCodesMock.mock.calls[1][0]).not.toBe(DATE);
		await waitFor(() => expect(champ()?.options.length).toBe(2));
		await waitFor(() => expect((screen.getByTestId('line-attributes-2-vat-code') as HTMLInputElement).disabled).toBe(false));
		expect(screen.queryByTestId('line-attributes-2-activity-not-allowed')).toBeNull();
	});

	it('méthode effective : pas de champ', async () => {
		open({ entry: facture() });
		await screen.findByTestId('line-attributes-2-vat-code');
		expect(champ()).toBeNull();
	});
});
