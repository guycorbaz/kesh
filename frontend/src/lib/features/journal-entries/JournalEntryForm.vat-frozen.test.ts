// Story 84-3b (AC-11) — le formulaire d'édition sous GEL DES ATTRIBUTS DE TVA (décompte de TVA
// déposé, 84-2) : écriture comptée → code TVA, base déclarée et ajout d'une ligne de TVA figés,
// avis à la cause du décompte, montants figés aussi, libellé actif, et le `PUT` d'un libellé part ;
// écriture sans code d'une période déposée → montants actifs, TVA figée ; sans gel → rien de figé ;
// verrou de période → la TVA aussi (le serveur la refuse déjà à l'écrivain).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, screen, cleanup } from '@testing-library/svelte';

const { updateMock, statusMock, listMock, proposeMock } = vi.hoisted(() => ({
	updateMock: vi.fn(),
	statusMock: vi.fn(),
	listMock: vi.fn(),
	proposeMock: vi.fn(),
}));

function traduire(_k: string, fallback: string, args?: Record<string, string | number>) {
	return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a: string) => String(args[a] ?? '')) : fallback;
}

vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: traduire, i18nLocale: () => 'fr-CH' }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({ i18nMsg: traduire }));
vi.mock('./journal-entries.api', () => ({ createJournalEntry: vi.fn(), updateJournalEntry: updateMock }));
vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), warning: vi.fn() } }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyMissingFiscalYearOrFallback: vi.fn(() => false) }));
vi.mock('$lib/shared/utils/local-date', () => ({ todayLocal: () => '2026-03-15', todayInZurich: () => '2026-03-15' }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatStatus: statusMock }));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: listMock, proposeVatCode: proposeMock }));
vi.mock('./VatAssistant.svelte', async () => ({
	default: (await import('./test-stubs/VatAssistantStub.svelte')).default,
}));

import JournalEntryForm from './JournalEntryForm.svelte';
import type { AccountResponse, AccountRole } from '$lib/features/accounts/accounts.types';
import type { EditPermission, FreezeCause, JournalEntryResponse } from './journal-entries.types';
import { aLaDate, jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';

const DATE = '2026-03-15';
const JEU = jeuSuisse();

function account(id: number, number: string, accountType: AccountResponse['accountType'], role: AccountRole | null = null): AccountResponse {
	return {
		id,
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
	} as AccountResponse;
}

const VENTES = 1;
const TVA_DUE = 2;
const BANQUE = 5;
const VENTES_A_DEFAUT = 6;
const ACCOUNTS = [
	account(VENTES, '3000', 'Revenue'),
	account(TVA_DUE, '2200', 'Liability', 'VatPayable'),
	account(BANQUE, '1020', 'Asset'),
	{ ...account(VENTES_A_DEFAUT, '3200', 'Revenue'), defaultVatCodeId: 1 } as AccountResponse,
];

const statut: VatStatusResponse = {
	date: DATE,
	subject: true,
	reason: null,
	registration: { id: 1, registeredFrom: '2020-01-01', registeredTo: null },
	setting: {
		year: 2026,
		method: 'effective',
		periodicity: 'quarterly',
		consideration: 'agreed',
		receivedAuthorizedOn: null,
		afcReference: null,
		pricesIncludeVat: false,
		roundPayableTo5ct: false,
	},
} as VatStatusResponse;

const PERMIS = { verdict: 'allowed', cause: null } as const;
const COMPTEE: FreezeCause = {
	code: 'VAT_RETURN_FROZEN',
	label: null,
	details: { vatReturnId: 3, periodStart: '2026-01-01', periodEnd: '2026-03-31' },
};
const PERIODE_DEPOSEE: FreezeCause = { ...COMPTEE, code: 'VAT_PERIOD_FILED' };

const GEL_COMPTEE: EditPermission = {
	amounts: { verdict: 'refused', cause: COMPTEE },
	vatAttributes: { verdict: 'refused', cause: COMPTEE },
	otherAttributes: PERMIS,
	attachDocument: PERMIS,
	deleteDocument: PERMIS,
	freezes: [COMPTEE],
};
const GEL_PERIODE: EditPermission = {
	amounts: PERMIS,
	vatAttributes: { verdict: 'refused', cause: PERIODE_DEPOSEE },
	otherAttributes: PERMIS,
	attachDocument: PERMIS,
	deleteDocument: PERMIS,
	freezes: [PERIODE_DEPOSEE],
};
const SANS_GEL: EditPermission = {
	amounts: PERMIS,
	vatAttributes: PERMIS,
	otherAttributes: PERMIS,
	attachDocument: PERMIS,
	deleteDocument: PERMIS,
	freezes: [],
};
const VERROU: FreezeCause = { code: 'PERIOD_LOCKED', label: '2026-03-31', details: { through: '2026-03-31' } };
// La table des gels sous verrou de période (Epic 84, décision du mainteneur) : montants et
// codes TVA refusés, autres attributs avec accusé. ⚠️ Garde de forme seulement : la fiche
// n'offre pas *Modifier* sous verrou (le `PUT` refuse tout geste, `writer_refusal`) ; le
// test vérifie que le formulaire, s'il était monté dans cet état, figerait le code TVA.
const SOUS_VERROU: EditPermission = {
	amounts: { verdict: 'refused', cause: VERROU },
	vatAttributes: { verdict: 'refused', cause: VERROU },
	otherAttributes: { verdict: 'needsAcknowledgement', cause: VERROU },
	attachDocument: PERMIS,
	deleteDocument: { verdict: 'refused', cause: VERROU },
	freezes: [VERROU],
};

/** Une vente codée relue, sa ligne de TVA à base déclarée (la base s'affiche). */
const CODEE: JournalEntryResponse = {
	id: 9,
	companyId: 1,
	fiscalYearId: 1,
	entryNumber: 4,
	entryDate: DATE,
	journal: 'Ventes',
	description: 'Vente comptée',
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

/** Une vente codée SANS ligne de TVA : le bouton « Ajouter la ligne de TVA » serait offert. */
const SANS_LIGNE_DE_TVA: JournalEntryResponse = {
	...CODEE,
	lines: [
		{ ...CODEE.lines[0], credit: '100.0000' },
		{ ...CODEE.lines[2], debit: '100.0000' },
	],
};

/** Une écriture sans code (aucune ligne codée). */
const SANS_CODE: JournalEntryResponse = {
	...CODEE,
	lines: [
		{ ...CODEE.lines[0], credit: '100.0000', vat: undefined },
		{ ...CODEE.lines[2], debit: '100.0000' },
	],
};

const flush = () => new Promise((r) => setTimeout(r, 0));
async function settle() {
	for (let i = 0; i < 5; i++) await flush();
}

function monter(entry: JournalEntryResponse, editPermission: EditPermission) {
	return render(JournalEntryForm, {
		props: {
			accounts: ACCOUNTS,
			accountsLoadError: false,
			onRetryAccounts: () => {},
			vatCodes: JEU,
			initialEntry: { ...entry, editPermission },
			entryFiscalYear: { startDate: '2026-01-01', endDate: '2026-12-31' },
			recoverableAccountId: null,
			onSuccess: vi.fn(),
			onCancel: vi.fn(),
		},
	});
}

const champCode = (i: number) => screen.getByTestId(`journal-entry-line-${i}-vat-code`) as HTMLInputElement;
const debit = (i: number) => screen.getByTestId(`journal-entry-line-debit-${i}`) as HTMLInputElement;
const credit = (i: number) => screen.getByTestId(`journal-entry-line-credit-${i}`) as HTMLInputElement;
const base = (i: number) => screen.getByTestId(`journal-entries-vat-declared-base-${i}`) as HTMLInputElement;
const libelle = () => document.getElementById('entry-description') as HTMLInputElement;

beforeEach(() => {
	for (const f of [updateMock, statusMock, listMock, proposeMock]) f.mockReset();
	statusMock.mockResolvedValue(statut);
	listMock.mockImplementation(async (date?: string) => (date ? aLaDate(JEU, date) : JEU));
	proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: 'effective' });
	updateMock.mockImplementation(async () => ({ id: 9, lines: [] }));
});
afterEach(() => cleanup());

describe('JournalEntryForm — gel des attributs de TVA (84-3b, AC-11)', () => {
	it('écriture comptée : code et base désactivés, avis à la cause, montants désactivés, libellé actif', async () => {
		monter(CODEE, GEL_COMPTEE);
		await settle();
		expect(champCode(0).disabled).toBe(true);
		expect(champCode(1).disabled).toBe(true);
		expect(base(1).disabled).toBe(true);
		const avis = screen.getByTestId('journal-entry-vat-frozen');
		expect(avis.textContent).toContain('Les codes TVA de cette écriture ne se modifient pas : ');
		expect(avis.textContent).toContain('Le décompte de TVA déposé du 01.01.2026 au 31.03.2026 compte cette écriture.');
		expect(debit(2).disabled).toBe(true);
		expect(credit(0).disabled).toBe(true);
		expect(libelle().disabled).toBe(false);
		// Fusion de la v0.26.0 : la phrase des montants gelés ne dit pas le code TVA modifiable
		// quand un gel de TVA le fige (sinon l'écran se contredit).
		const montants = screen.getByTestId('journal-entry-amounts-frozen').textContent ?? '';
		expect(montants).toContain('ni les montants ni les codes TVA');
		expect(montants).not.toContain('le code TVA et les comptes analytiques restent modifiables');
	});

	it('écriture comptée sans ligne de TVA : « Ajouter la ligne de TVA » non offert (offert sans gel)', async () => {
		monter(SANS_LIGNE_DE_TVA, SANS_GEL);
		await settle();
		const offert = screen.queryByTestId('journal-entries-vat-add-tax-line-0') !== null;
		cleanup();
		monter(SANS_LIGNE_DE_TVA, GEL_COMPTEE);
		await settle();
		expect(screen.queryByTestId('journal-entries-vat-add-tax-line-0')).toBeNull();
		// Le témoin : sans gel, le bouton est bien offert pour cette écriture (sinon le test serait muet).
		expect(offert).toBe(true);
	});

	it('écriture sans code d’une période déposée : montants actifs, sélecteur désactivé', async () => {
		monter(SANS_CODE, GEL_PERIODE);
		await settle();
		expect(credit(0).disabled).toBe(false);
		expect(debit(1).disabled).toBe(false);
		expect(champCode(0).disabled).toBe(true);
		expect(screen.getByTestId('journal-entry-vat-frozen').textContent).toContain('est déposée');
		expect(screen.queryByTestId('journal-entry-amounts-frozen')).toBeNull();
	});

	it('sans gel : rien de désactivé, aucun avis', async () => {
		monter(CODEE, SANS_GEL);
		await settle();
		expect(champCode(0).disabled).toBe(false);
		expect(base(1).disabled).toBe(false);
		expect(credit(0).disabled).toBe(false);
		expect(screen.queryByTestId('journal-entry-vat-frozen')).toBeNull();
	});

	it.each([
		['sans gel : la proposition part (témoin)', SANS_GEL, 1],
		['période déposée : aucune proposition sur une ligne ajoutée (revue P1, L3)', GEL_PERIODE, 0],
	])('%s', async (_n, permission, attendus) => {
		monter(SANS_CODE, permission);
		await settle();
		await fireEvent.click(screen.getByRole('button', { name: /Ajouter une ligne/ }));
		await settle();
		const input = screen.getAllByRole('textbox', { name: 'Compte' })[2];
		await fireEvent.focus(input);
		await fireEvent.input(input, { target: { value: '3200' } });
		const option = screen.getAllByRole('option').find((o) => (o.textContent ?? '').includes('3200'));
		await fireEvent.mouseDown(option!);
		await fireEvent.blur(input);
		await settle();
		expect(proposeMock).toHaveBeenCalledTimes(attendus);
	});

	it('cause nulle : la phrase sans « : … »', async () => {
		monter(CODEE, { ...GEL_COMPTEE, vatAttributes: { verdict: 'refused', cause: null } });
		await settle();
		expect(screen.getByTestId('journal-entry-vat-frozen').textContent?.trim()).toBe('Les codes TVA de cette écriture ne se modifient pas.');
	});

	it('garde de forme — verrou de période : la TVA est figée, sans accusé offert, et la phrase le dit (Epic 84)', async () => {
		monter(CODEE, SOUS_VERROU);
		await settle();
		expect(champCode(0).disabled).toBe(true);
		expect(screen.getByTestId('journal-entry-amounts-frozen').textContent?.trim()).toBe(
			'Seuls le journal, le libellé et les comptes analytiques restent modifiables : ni les montants ni les codes TVA.'
		);
		expect(screen.getByTestId('journal-entry-vat-frozen').textContent).toContain(
			'La période est verrouillée jusqu’au 31.03.2026'
		);
		expect(screen.queryByRole('checkbox', { name: /accus|confirm/i })).toBeNull();
	});

	it('gel complet d’un compte : la phrase dit l’écriture en lecture seule, rien de modifiable', async () => {
		const GEL_COMPLET: FreezeCause = {
			code: 'ACCOUNT_FROZEN_FULL',
			label: '1000',
			details: { accountNumber: '1000', through: '2026-06-30' },
		};
		monter(CODEE, {
			amounts: { verdict: 'refused', cause: GEL_COMPLET },
			vatAttributes: { verdict: 'refused', cause: GEL_COMPLET },
			otherAttributes: { verdict: 'refused', cause: GEL_COMPLET },
			attachDocument: { verdict: 'refused', cause: GEL_COMPLET },
			deleteDocument: { verdict: 'refused', cause: GEL_COMPLET },
			freezes: [GEL_COMPLET],
		});
		await settle();
		const montants = screen.getByTestId('journal-entry-amounts-frozen').textContent?.trim();
		expect(montants).toBe('L’écriture est en lecture seule.');
	});

	it('le PUT d’un libellé changé part sous VAT_RETURN_FROZEN, attributs de TVA à l’identique', async () => {
		monter(CODEE, GEL_COMPTEE);
		await settle();
		await fireEvent.input(libelle(), { target: { value: 'Vente comptée, libellé corrigé' } });
		await fireEvent.click(screen.getByTestId('journal-entry-submit'));
		await settle();
		expect(updateMock).toHaveBeenCalledTimes(1);
		const body = updateMock.mock.calls[0][1];
		expect(body.description).toBe('Vente comptée, libellé corrigé');
		expect(body.lines.map((l: { vat?: unknown }) => l.vat)).toEqual([
			{ codeId: 1, role: 'base', group: 2 },
			{ codeId: 1, role: 'tax', group: 2, baseAmount: '100.0000' },
			undefined,
		]);
	});
});
