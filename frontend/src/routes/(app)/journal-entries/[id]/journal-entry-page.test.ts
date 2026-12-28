// Story 15-1c-ii (AC9, tests 1 et 2) — la fiche d'une écriture montre le
// lettrage de ses lignes, et le motif `ENTRY_LETTERED` porte le lien du groupe.
//
// ⚠️ Cette page n'avait AUCUN test Vitest avant cette story : ses gestes
// (modifier, supprimer, contre-passer) sont couverts par l'E2E. Le harnais est
// calqué sur celui des pages voisines : mocks hoistés AVANT l'import du
// composant, `authState` piloté par `login`.
//
// ⚠️ `i18nMsg` rend le repli : les assertions portent sur le texte français.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, waitFor, fireEvent, cleanup, within } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type {
	EditPermission,
	FreezeCause,
	JournalEntryDetailResponse
} from '$lib/features/journal-entries/journal-entries.types';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { goto } from '$app/navigation';

vi.mock('$app/environment', () => ({ browser: true }));
// Story 56-5 (suite, V7-1) — `afterNavigate` capturé : chaque test rejoue la fin d'une navigation.
const nav = vi.hoisted(() => ({ after: [] as Array<(n: { type: string }) => void> }));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(),
	afterNavigate: (fn: (n: { type: string }) => void) => nav.after.push(fn)
}));
// Revue P1 de la 29-1b (B-1, E-3) — `page` réactif : changer `pageState.params.id`
// simule une navigation d'une écriture à l'autre (même composant, autre paramètre).
vi.mock('$app/state', async () => ({
	page: (await import('./page-state.test-helper.svelte')).pageState
}));
import { pageState } from './page-state.test-helper.svelte';
// Story tva4b-6 — les variables `{ $x }` sont remplacées (le libellé de période d'une écriture de
// décompte passe par le module partagé).
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (m, k: string) => (args && k in args ? String(args[k]) : m))
}));
/** Les clés demandées par la page, pour prouver la clé et non le seul repli. */
const keysAsked = vi.hoisted(() => new Set<string>());
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	// Story 29-1b — les variables `{ $x }` du repli sont remplacées, comme le
	// fait le vrai `i18nMsg` : la confirmation doit NOMMER la date et l'exercice.
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		keysAsked.add(key);
		return fallback.replace(/\{ \$(\w+) \}/g, (m, k: string) =>
			args && k in args ? String(args[k]) : m
		);
	}
}));
const toastMock = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn(), warning: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: toastMock }));

const getJournalEntryMock = vi.fn<() => Promise<JournalEntryDetailResponse>>();
const reverseNextYearMock = vi.fn<(id: number) => Promise<{ id: number }>>();
const reverseTodayMock = vi.fn<(id: number, ack?: boolean) => Promise<{ id: number }>>();
// Story 82-2b (AC-1) — le geste « attributs de ligne » et le statut TVA de la date.
const patchLineAttributesMock = vi.hoisted(() => vi.fn());
const getVatStatusMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (...a: unknown[]) => getVatStatusMock(...a)
}));
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	getJournalEntry: () => getJournalEntryMock(),
	deleteJournalEntry: vi.fn(),
	patchLineAttributes: (...a: unknown[]) => patchLineAttributesMock(...a),
	// Le second argument (87-7a, la confirmation) n'est transmis que s'il est vrai.
	reverseJournalEntry: (id: number, ack?: boolean) => (ack ? reverseTodayMock(id, ack) : reverseTodayMock(id)),
	reverseJournalEntryAtNextFiscalYearStart: (id: number) => reverseNextYearMock(id)
}));
const fetchAccountsMock = vi.fn<() => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: () => fetchAccountsMock()
}));
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: () =>
		Promise.resolve([
			{ id: 3, code: 'P1', name: 'Projet un', parentId: null, active: true }
		])
}));
// Story 29-1b (P3 R7) — la page lit la liste des exercices à son OUVERTURE : le
// mock rend par défaut une liste vide résolue (posée dans `beforeEach`), et les
// cas de T-b8 lui donnent succès, échec ou attente.
const listFiscalYearsMock = vi.fn<() => Promise<FiscalYearResponse[]>>();
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: () => listFiscalYearsMock()
}));
vi.mock('$lib/features/settings/settings.api', () => ({ fetchCompanyCurrent: vi.fn() }));
// Story 74-4b (AC-2) — la lecture de la bulle « i », simulée.
const summaryMock = vi.hoisted(() => vi.fn());
// Story tva4b-6 (revue de code P1, L4 d) — la liste des justificatifs, lue à l'ouverture du dialogue.
// Story 41-5 (#235) — l'effacement d'une pièce, pour éprouver la relecture de la fiche.
const deleteEntryPieceMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/journal-entries/entry-pieces.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/journal-entries/entry-pieces.api')>()),
	deleteEntryPiece: (id: number) => deleteEntryPieceMock(id),
}));
const fetchEntryDocumentsMock = vi.hoisted(() => vi.fn(async (_id: number): Promise<unknown[]> => []));
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('$lib/features/reports/reports.api')>();
	return { ...orig, getAccountSummary: summaryMock, fetchEntryDocuments: fetchEntryDocumentsMock };
});
vi.mock('$lib/features/invoices/invoices.api', () => ({ getInvoiceSettings: vi.fn() }));
// Story 81-5a (AC-1, AC-10) — la liste des codes TVA, sans date, inactifs compris.
const listVatCodesMock = vi.hoisted(() => vi.fn(async (): Promise<unknown[]> => []));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: () => listVatCodesMock(),
	proposeVatCode: vi.fn()
}));
// Story 30-2c (AC21) — l'aperçu du document de la facture fournisseur.
const fetchSupplierDocMock = vi.fn<(id: number) => Promise<Blob>>();
vi.mock('$lib/features/imported-supplier-invoices/imported-supplier-invoices.api', () => ({
	fetchSupplierInvoiceSourceDocument: (id: number) => fetchSupplierDocMock(id)
}));

import Page from './+page.svelte';

type Line = JournalEntryDetailResponse['lines'][number];

function line(over: Partial<Line> = {}): Line {
	return {
		id: 1,
		accountId: 10,
		lineOrder: 1,
		debit: '100.00',
		credit: '0.00',
		projectId: null,
		letteringKey: null,
		letteringCode: null,
		letteringOrigin: null,
		...over
	};
}

function entry(over: Partial<JournalEntryDetailResponse> = {}): JournalEntryDetailResponse {
	return {
		id: 7,
		companyId: 1,
		fiscalYearId: 1,
		entryNumber: 12,
		entryDate: '2026-03-04',
		journal: 'Banque',
		description: 'Acompte',
		version: 1,
		reversesEntryId: null,
		lines: [
			line({ id: 1, accountId: 10, debit: '100.00', credit: '0.00', letteringKey: 4, letteringCode: 'AB', letteringOrigin: 'manual' }),
			line({ id: 2, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 2 })
		],
		createdAt: '2026-03-04T00:00:00',
		updatedAt: '2026-03-04T00:00:00',
		reversedByEntryId: null,
		reversable: true,
		reversalBlockedBy: null,
		reversalBlockedLabel: null,
		modifiable: true,
		modificationBlockedBy: null,
		modificationBlockedLabel: null,
		sourceDocument: null,
		editPermission: SANS_GEL,
		...over
	};
}

/** Story 88-2 (AC-6) — `editPermission` sans gel. */
const PERMIS = { verdict: 'allowed', cause: null } as const;
const SANS_GEL: EditPermission = {
	amounts: PERMIS,
	vatAttributes: PERMIS,
	otherAttributes: PERMIS,
	attachDocument: PERMIS,
	deleteDocument: PERMIS,
	freezes: []
};

/** `editPermission` sous exercice clos, tel que le serveur le rend (revue P1 de 88-2, L3). */
function sousExerciceClos(): EditPermission {
	const cause: FreezeCause = {
		code: 'FISCAL_YEAR_CLOSED',
		label: 'Exercice 2025',
		details: { fiscalYearName: 'Exercice 2025' }
	};
	return {
		amounts: { verdict: 'refused', cause },
		vatAttributes: { verdict: 'refused', cause },
		otherAttributes: { verdict: 'needsAcknowledgement', cause },
		attachDocument: PERMIS,
		deleteDocument: { verdict: 'refused', cause },
		freezes: [cause]
	};
}

/** La somme des `colspan` d'une rangée (1 par cellule sans attribut). */
function span(tr: Element): number {
	return Array.from(tr.children).reduce(
		(acc, td) => acc + Number(td.getAttribute('colspan') ?? '1'),
		0
	);
}

async function renderEntry(e: JournalEntryDetailResponse) {
	getJournalEntryMock.mockResolvedValue(e);
	const r = render(Page);
	await waitFor(() => expect(screen.getByText(`Écriture n° ${e.entryNumber}`)).toBeTruthy());
	return r;
}

beforeEach(() => {
	fetchAccountsMock.mockResolvedValue([]);
	listFiscalYearsMock.mockResolvedValue([]);
	getVatStatusMock.mockResolvedValue(vatStatus(false, 'not_registered'));
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});

/** Story 82-2b — le statut TVA d'une date. */
function vatStatus(subject: boolean, reason: 'not_registered' | 'year_not_set' | null) {
	return {
		date: '2026-03-04',
		subject,
		reason,
		registration: null,
		setting: subject ? { year: 2026, method: 'effective', periodicity: 'quarterly' } : null
	};
}

afterEach(async () => {
	nav.after.length = 0;
	await authState.logout();
	vi.clearAllMocks();
	pageState.params.id = '7';
	pageState.url = new URL('http://localhost/journal-entries/7');
});

describe('fiche d’écriture — colonne « Lettrage » (15-1c-ii, test 1)', () => {
	it('une ligne lettrée montre son code en lien vers le groupe ; une ligne ouverte, rien', async () => {
		await renderEntry(entry());
		const lettered = screen.getByTestId('entry-line-lettering-1');
		const a = lettered.querySelector('a');
		expect(a?.textContent).toBe('AB');
		expect(a?.getAttribute('href')).toBe('/open-items?group=AB');
		const open = screen.getByTestId('entry-line-lettering-2');
		expect(open.textContent?.trim()).toBe('');
		expect(open.querySelector('a')).toBeNull();
	});

	it('l’en-tête est traduit et c’est la dernière colonne', async () => {
		const { container } = await renderEntry(entry());
		const ths = Array.from(container.querySelectorAll('table thead th')).map((th) =>
			th.textContent?.trim()
		);
		expect(ths.at(-1)).toBe('Lettrage');
		expect(keysAsked.has('journal-entries-column-lettering')).toBe(true);
		// La cellule lettrée est la dernière de sa rangée.
		const cell = screen.getByTestId('entry-line-lettering-1');
		expect(cell.parentElement?.lastElementChild).toBe(cell);
	});

	for (const withProject of [false, true]) {
		it(`chaque rangée, pied « Total » compris, couvre les en-têtes — ${withProject ? 'avec' : 'sans'} projets`, async () => {
			const e = entry();
			if (withProject) e.lines[0].projectId = 3;
			const { container } = await renderEntry(e);
			const headers = container.querySelectorAll('table thead th').length;
			expect(headers).toBe(withProject ? 5 : 4);
			const rows = container.querySelectorAll('table tbody tr, table tfoot tr');
			expect(rows.length).toBe(3);
			for (const tr of rows) expect(span(tr)).toBe(headers);
			// Les totaux tombent sous « Débit » et « Crédit », le libellé avant.
			const ths = Array.from(container.querySelectorAll('table thead th')).map((th) =>
				th.textContent?.trim()
			);
			const cols: string[] = [];
			for (const td of Array.from(container.querySelector('table tfoot tr')!.children)) {
				const n = Number(td.getAttribute('colspan') ?? '1');
				for (let i = 0; i < n; i++) cols.push(td.textContent?.trim() ?? '');
			}
			expect(cols[ths.indexOf('Débit')]).toBe('100.00');
			expect(cols[ths.indexOf('Crédit')]).toBe('100.00');
			expect(cols[ths.indexOf('Débit') - 1]).toBe('Total');
			expect(cols.at(-1)).toBe('');
		});
	}
});

describe('fiche d’écriture — motif `ENTRY_LETTERED` (15-1c-ii, test 2)', () => {
	const lettered = () =>
		entry({
			modifiable: false,
			modificationBlockedBy: 'ENTRY_LETTERED',
			modificationBlockedLabel: 'AB'
		});

	it('le code du motif est un lien vers le groupe', async () => {
		await renderEntry(lettered());
		const reason = screen.getByTestId('modification-blocked-reason');
		// Texte exact : le code n'apparaît qu'une fois, dans le lien — jamais
		// suffixé par `modificationMessage` en plus (« (AB) (AB) »).
		expect(reason.textContent?.replace(/\s+/g, ' ').trim()).toBe(
			'Cette écriture est lettrée : délettrez-la d’abord. (AB)'
		);
		const a = reason.querySelector('a');
		expect(a?.textContent).toBe('AB');
		expect(a?.getAttribute('href')).toBe('/open-items?group=AB');
	});

	it('`ENTRY_LETTERED` sans code (libellé nul) : le motif reste du texte, sans lien vide', async () => {
		await renderEntry(
			entry({
				modifiable: false,
				modificationBlockedBy: 'ENTRY_LETTERED',
				modificationBlockedLabel: null
			})
		);
		const reason = screen.getByTestId('modification-blocked-reason');
		expect(reason.textContent).toContain('Cette écriture est lettrée');
		expect(reason.querySelector('a')).toBeNull();
	});

	it('les autres motifs restent du texte (pièce, exercice)', async () => {
		for (const e of [
			entry({
				modifiable: false,
				reversable: false,
				reversalBlockedBy: 'OWNED_BY_INVOICE',
				reversalBlockedLabel: 'F-2026-0001',
				modificationBlockedBy: 'OWNED_BY_INVOICE',
				modificationBlockedLabel: 'F-2026-0001',
				// Même code que la contre-passation : le motif de modification se
				// tait — le motif de contre-passation le dit, en texte.
			}),
			entry({
				modifiable: false,
				modificationBlockedBy: 'OWNED_BY_INVOICE',
				modificationBlockedLabel: 'F-2026-0002'
			}),
			entry({
				modifiable: false,
				modificationBlockedBy: 'FISCAL_YEAR_CLOSED',
				modificationBlockedLabel: null,
				// Story 88-2 (revue P1, L3) — l'état que le serveur rend sous exercice clos.
				editPermission: sousExerciceClos()
			})
		]) {
			const { container, unmount } = await renderEntry(e);
			const reasons = container.querySelectorAll(
				'[data-testid="modification-blocked-reason"], [data-testid="reverse-blocked-reason"]'
			);
			expect(reasons.length).toBeGreaterThan(0);
			for (const r of reasons) expect(r.querySelector('a')).toBeNull();
			unmount();
		}
	});

	it('le rôle Consultation ne voit pas de motif (C-15-8-14), mais voit la colonne', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		await renderEntry(lettered());
		expect(screen.queryByTestId('modification-blocked-reason')).toBeNull();
		expect(screen.getByTestId('entry-line-lettering-1').querySelector('a')?.textContent).toBe('AB');
	});
});

// ---------------------------------------------------------------------------
// Story 29-1b (#232) — T-b8 : « Contre-passer au début de l'exercice suivant »
// ---------------------------------------------------------------------------

function fy(
	id: number,
	name: string,
	startDate: string,
	endDate: string,
	status: 'Open' | 'Closed' = 'Open'
): FiscalYearResponse {
	return {
		id,
		companyId: 1,
		name,
		startDate,
		endDate,
		status,
		multiCurrency: false,
		openingRateKind: 'day',
		closingRateKind: 'day',
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00'
	};
}

/** L'exercice de l'écriture (`fiscalYearId: 1` dans `entry()`). */
const N = fy(1, 'Exercice 2026', '2026-01-01', '2026-12-31');

const BUTTON = 'reverse-entry-next-year';
const REASON = 'reverse-entry-next-year-reason';

/** Rend la fiche, puis laisse la lecture des exercices aboutir. */
async function renderWithYears(e: JournalEntryDetailResponse) {
	const r = await renderEntry(e);
	await waitFor(() => expect(listFiscalYearsMock).toHaveBeenCalled());
	// Une micro-tâche de plus : la réponse de la liste est appliquée après l'appel.
	await new Promise((resolve) => setTimeout(resolve, 0));
	return r;
}

describe('fiche d’écriture — contre-passer au début de l’exercice suivant (29-1b, T-b8)', () => {
	it('liste en cours de lecture : ni bouton ni motif (M-b12)', async () => {
		listFiscalYearsMock.mockReturnValue(new Promise(() => {}));
		await renderWithYears(entry());
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.queryByTestId(REASON)).toBeNull();
		// « Contre-passer » (du jour) ne dépend pas de la liste.
		expect(screen.getByTestId('reverse-entry')).toBeTruthy();
	});

	it('échec de la liste : le motif d’indisponibilité, et « Contre-passer » reste', async () => {
		listFiscalYearsMock.mockRejectedValue(new Error('réseau'));
		await renderWithYears(entry());
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.getByTestId(REASON).textContent?.trim()).toBe(
			'La liste des exercices n’a pas pu être lue : rechargez la page pour contre-passer au début de l’exercice suivant.'
		);
		expect(screen.getByTestId('reverse-entry')).toBeTruthy();
		expect(keysAsked.has('journal-entries-reverse-next-year-reason-unavailable')).toBe(true);
	});

	it('aucun exercice ne suit : le motif le dit (un antérieur n’est pas un suivant)', async () => {
		listFiscalYearsMock.mockResolvedValue([fy(9, 'Exercice 2025', '2025-01-01', '2025-12-31'), N]);
		await renderWithYears(entry());
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.getByTestId(REASON).textContent?.trim()).toBe(
			'Pour contre-passer au début de l’exercice suivant, créez d’abord l’exercice suivant.'
		);
	});

	it('l’exercice suivant est clôturé : le motif le nomme (M-b8)', async () => {
		listFiscalYearsMock.mockResolvedValue([
			N,
			fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31', 'Closed')
		]);
		await renderWithYears(entry());
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.getByTestId(REASON).textContent?.trim()).toBe(
			'L’exercice suivant, « Exercice 2027 », est clôturé : la contre-passation ne peut pas y être datée.'
		);
	});

	it('l’exercice suivant est ouvert : le bouton, sans motif ; la confirmation nomme l’écriture, la date et l’exercice', async () => {
		// Désordre voulu, et un N+2 : c'est le PREMIER suivant qui compte.
		listFiscalYearsMock.mockResolvedValue([
			fy(3, 'Exercice 2028', '2028-01-01', '2028-12-31'),
			N,
			fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31')
		]);
		await renderWithYears(entry());
		expect(screen.queryByTestId(REASON)).toBeNull();
		screen.getByTestId(BUTTON).click();
		await waitFor(() =>
			expect(screen.getByTestId('reverse-entry-next-year-dialog-body').textContent?.trim()).toBe(
				'La contre-passation de l’écriture n° 12 « Acompte » sera datée du 01.01.2027, dans « Exercice 2027 ».'
			)
		);
		expect(screen.getByTestId('reverse-entry-next-year-confirm')).toBeTruthy();
	});

	it('confirmer appelle la route neuve et ouvre l’écriture créée', async () => {
		listFiscalYearsMock.mockResolvedValue([N, fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31')]);
		reverseNextYearMock.mockResolvedValue({ id: 99 });
		await renderWithYears(entry());
		screen.getByTestId(BUTTON).click();
		await waitFor(() => expect(screen.getByTestId('reverse-entry-next-year-confirm')).toBeTruthy());
		screen.getByTestId('reverse-entry-next-year-confirm').click();
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/journal-entries/99'));
		expect(reverseNextYearMock).toHaveBeenCalledWith(7);
	});

	it('un refus s’affiche traduit, jamais « [object Object] » (#520)', async () => {
		listFiscalYearsMock.mockResolvedValue([N, fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31')]);
		reverseNextYearMock.mockRejectedValue({
			code: 'NEXT_FISCAL_YEAR_CLOSED',
			status: 409,
			message: 'L’exercice suivant, « Exercice 2027 », est clôturé : la contre-passation ne peut pas y être datée.'
		});
		await renderWithYears(entry());
		screen.getByTestId(BUTTON).click();
		await waitFor(() => expect(screen.getByTestId('reverse-entry-next-year-confirm')).toBeTruthy());
		screen.getByTestId('reverse-entry-next-year-confirm').click();
		await waitFor(() => expect(toastMock.error).toHaveBeenCalled());
		const shown = String(toastMock.error.mock.calls[0][0]);
		expect(shown).toBe(
			'L’exercice suivant, « Exercice 2027 », est clôturé : la contre-passation ne peut pas y être datée.'
		);
		expect(shown).not.toContain('[object Object]');
	});

	it('écriture non contre-passable, aucun suivant : ni bouton ni motif', async () => {
		listFiscalYearsMock.mockResolvedValue([N]);
		await renderWithYears(
			entry({ reversable: false, reversalBlockedBy: 'ALREADY_REVERSED', reversedByEntryId: 8 })
		);
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.queryByTestId(REASON)).toBeNull();
	});

	it('écriture non contre-passable, suivant ouvert : ni bouton ni motif', async () => {
		listFiscalYearsMock.mockResolvedValue([N, fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31')]);
		await renderWithYears(
			entry({ reversable: false, reversalBlockedBy: 'ALREADY_REVERSED', reversedByEntryId: 8 })
		);
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.queryByTestId(REASON)).toBeNull();
	});

	it('rôle Consultation : ni bouton ni motif (C-15-8-14)', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		for (const years of [[N, fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31')], [N]]) {
			listFiscalYearsMock.mockResolvedValue(years);
			const { unmount } = await renderWithYears(entry());
			expect(screen.queryByTestId(BUTTON)).toBeNull();
			expect(screen.queryByTestId(REASON)).toBeNull();
			unmount();
		}
	});
});

// ---------------------------------------------------------------------------
// Revue de code P1 de la 29-1b — navigation, geste du jour, relecture, jeton
// ---------------------------------------------------------------------------

/** N+1 ouvert, la situation où les deux gestes sont offerts. */
const N1 = fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31');

/** Le repli du dialogue du geste DU JOUR (Story 24-4a), tel que la page l'affiche. */
const TODAY_BODY =
	"Kesh créera une écriture inverse à la date du jour. L'écriture d'origine reste intacte dans ses montants, ses comptes, sa date et son libellé — seules ses lignes reçoivent, le cas échéant, la marque de lettrage qui les apparie à l'écriture inverse : c'est la correction qui doit se voir, pas disparaître.";

/** Navigue (historique) vers l'écriture 5 : même composant, autre paramètre. */
async function navigateToEntry5() {
	getJournalEntryMock.mockResolvedValue(
		entry({ id: 5, entryNumber: 10, description: 'Loyer' })
	);
	pageState.params.id = '5';
	await waitFor(() => expect(screen.getByText('Écriture n° 10')).toBeTruthy());
	await new Promise((resolve) => setTimeout(resolve, 0));
}

describe('fiche d’écriture — revue de code P1 de la 29-1b', () => {
	it('« Contre-passer » (du jour) avec un suivant ouvert : le texte du jour, la route du jour (E-1)', async () => {
		listFiscalYearsMock.mockResolvedValue([N, N1]);
		reverseTodayMock.mockResolvedValue({ id: 98 });
		await renderWithYears(entry());
		// Les deux gestes sont offerts : c'est bien la situation où l'un pourrait
		// emprunter le texte de l'autre.
		expect(screen.getByTestId(BUTTON)).toBeTruthy();
		screen.getByTestId('reverse-entry').click();
		await waitFor(() => expect(screen.getByTestId('reverse-entry-confirm')).toBeTruthy());
		expect(screen.queryByTestId('reverse-entry-next-year-dialog-body')).toBeNull();
		expect(screen.queryByTestId('reverse-entry-next-year-confirm')).toBeNull();
		expect(document.getElementById('reverse-confirm-title')?.textContent?.trim()).toBe(
			'Contre-passer cette écriture ?'
		);
		expect(document.getElementById('reverse-confirm-desc')?.textContent?.trim()).toBe(TODAY_BODY);
		screen.getByTestId('reverse-entry-confirm').click();
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/journal-entries/98'));
		expect(reverseTodayMock).toHaveBeenCalledWith(7);
		expect(reverseNextYearMock).not.toHaveBeenCalled();
	});

	it('naviguer vers une autre écriture ferme la confirmation : elle ne se rouvre pas sur celle-là (B-1)', async () => {
		listFiscalYearsMock.mockResolvedValue([N, N1]);
		await renderWithYears(entry());
		screen.getByTestId(BUTTON).click();
		await waitFor(() =>
			expect(screen.getByTestId('reverse-entry-next-year-dialog-body')).toBeTruthy()
		);
		await navigateToEntry5();
		// La fiche 5 est lue, son suivant est ouvert : le bouton est là…
		expect(screen.getByTestId(BUTTON)).toBeTruthy();
		// … mais aucune confirmation n'est ouverte, ni pour 7 ni pour 5.
		expect(screen.queryByRole('dialog')).toBeNull();
		expect(screen.queryByTestId('reverse-entry-next-year-dialog-body')).toBeNull();
		expect(reverseNextYearMock).not.toHaveBeenCalled();
	});

	it('naviguer ferme aussi la confirmation du geste du jour et celle de la suppression (B-1)', async () => {
		listFiscalYearsMock.mockResolvedValue([N, N1]);
		await renderWithYears(entry());
		screen.getByTestId('reverse-entry').click();
		await waitFor(() => expect(screen.getByTestId('reverse-entry-confirm')).toBeTruthy());
		await navigateToEntry5();
		expect(screen.queryByTestId('reverse-entry-confirm')).toBeNull();

		screen.getByTestId('delete-entry').click();
		await waitFor(() => expect(screen.getByTestId('delete-entry-confirm')).toBeTruthy());
		getJournalEntryMock.mockResolvedValue(entry());
		pageState.params.id = '7';
		await waitFor(() => expect(screen.getByText('Écriture n° 12')).toBeTruthy());
		await new Promise((resolve) => setTimeout(resolve, 0));
		expect(screen.queryByTestId('delete-entry-confirm')).toBeNull();
		expect(screen.queryByRole('dialog')).toBeNull();
	});

	it('un refus du geste neuf ferme la confirmation et relit la fiche : le motif prend la place du bouton (E-2, L3)', async () => {
		// Première lecture : N+1 ouvert ; relecture après le refus : N+1 clos.
		listFiscalYearsMock
			.mockResolvedValueOnce([N, N1])
			.mockResolvedValue([N, fy(2, 'Exercice 2027', '2027-01-01', '2027-12-31', 'Closed')]);
		reverseNextYearMock.mockRejectedValue({
			code: 'NEXT_FISCAL_YEAR_CLOSED',
			status: 409,
			message: 'L’exercice suivant, « Exercice 2027 », est clôturé : la contre-passation ne peut pas y être datée.'
		});
		await renderWithYears(entry());
		expect(getJournalEntryMock).toHaveBeenCalledTimes(1);
		screen.getByTestId(BUTTON).click();
		await waitFor(() => expect(screen.getByTestId('reverse-entry-next-year-confirm')).toBeTruthy());
		screen.getByTestId('reverse-entry-next-year-confirm').click();
		await waitFor(() => expect(toastMock.error).toHaveBeenCalled());
		await waitFor(() =>
			expect(screen.getByTestId(REASON).textContent?.trim()).toBe(
				'L’exercice suivant, « Exercice 2027 », est clôturé : la contre-passation ne peut pas y être datée.'
			)
		);
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.queryByRole('dialog')).toBeNull();
		expect(getJournalEntryMock).toHaveBeenCalledTimes(2);
		expect(listFiscalYearsMock).toHaveBeenCalledTimes(2);
	});

	it('l’exercice de l’écriture absent de la liste : le motif d’indisponibilité, non « créez l’exercice » (C-29-1-48, L3)', async () => {
		listFiscalYearsMock.mockResolvedValue([N1]);
		await renderWithYears(entry());
		expect(screen.queryByTestId(BUTTON)).toBeNull();
		expect(screen.getByTestId(REASON).textContent?.trim()).toBe(
			'La liste des exercices n’a pas pu être lue : rechargez la page pour contre-passer au début de l’exercice suivant.'
		);
	});

	it('jeton : la liste d’une écriture quittée, arrivée en retard EN ÉCHEC, n’écrase pas la suivante (E-3, B-4)', async () => {
		let rejectFirst!: (e: unknown) => void;
		listFiscalYearsMock
			.mockReturnValueOnce(
				new Promise<FiscalYearResponse[]>((_, reject) => {
					rejectFirst = reject;
				})
			)
			.mockResolvedValue([N, N1]);
		await renderEntry(entry());
		await navigateToEntry5();
		expect(screen.getByTestId(BUTTON)).toBeTruthy();
		rejectFirst(new Error('réponse tardive'));
		await new Promise((resolve) => setTimeout(resolve, 0));
		expect(screen.getByTestId(BUTTON)).toBeTruthy();
		expect(screen.queryByTestId(REASON)).toBeNull();
	});

	it('jeton : la liste d’une écriture quittée, arrivée en retard EN SUCCÈS, n’écrase pas la suivante (E-3, B-4)', async () => {
		let resolveFirst!: (years: FiscalYearResponse[]) => void;
		listFiscalYearsMock
			.mockReturnValueOnce(
				new Promise<FiscalYearResponse[]>((resolve) => {
					resolveFirst = resolve;
				})
			)
			.mockResolvedValue([N, N1]);
		await renderEntry(entry());
		await navigateToEntry5();
		expect(screen.getByTestId(BUTTON)).toBeTruthy();
		// La réponse tardive ne connaît pas N+1 : appliquée, elle ôterait le bouton.
		resolveFirst([N]);
		await new Promise((resolve) => setTimeout(resolve, 0));
		expect(screen.getByTestId(BUTTON)).toBeTruthy();
		expect(screen.queryByTestId(REASON)).toBeNull();
	});
});

describe('fiche d’écriture — le document de la facture fournisseur (30-2c, AC21)', () => {
	const DOC = {
		supplierInvoiceId: 44,
		supplierInvoiceNumber: 'FF-44',
		internalNumber: 'FF-2026-044',
		originalFilename: 'facture-44.png'
	};

	it('achat ou règlement d’une facture à document : le lien vers la facture et « Voir le document », qui lit le document de CETTE facture', async () => {
		vi.spyOn(URL, 'createObjectURL').mockImplementation(() => 'blob:doc');
		vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
		fetchSupplierDocMock.mockResolvedValue(new Blob(['x'], { type: 'image/png' }));
		await renderEntry(entry({ sourceDocument: DOC }));
		const link = screen.getByTestId('entry-supplier-invoice-link');
		// Story 33-1b (#926) : le numéro interne, non celui du fournisseur.
		expect(link.textContent?.trim()).toBe('Facture fournisseur FF-2026-044');
		expect(link.getAttribute('href')).toBe('/supplier-invoices/44');
		await fireEvent.click(screen.getByTestId('entry-source-document-view'));
		expect(await screen.findByTestId('document-preview-image')).toBeTruthy();
		expect(fetchSupplierDocMock).toHaveBeenCalledWith(44);
		expect(keysAsked.has('journal-entries-supplier-invoice-link')).toBe(true);
		vi.restoreAllMocks();
	});

	it('facture sans numéro : le lien dit son identifiant', async () => {
		await renderEntry(
			entry({ sourceDocument: { ...DOC, supplierInvoiceNumber: null, internalNumber: null } })
		);
		expect(screen.getByTestId('entry-supplier-invoice-link').textContent?.trim()).toBe(
			'Facture fournisseur #44'
		);
	});

	it('`sourceDocument: null` : ni lien ni bouton', async () => {
		await renderEntry(entry());
		expect(screen.queryByTestId('entry-source-document')).toBeNull();
		expect(fetchSupplierDocMock).not.toHaveBeenCalled();
	});

	it('naviguer vers une autre écriture referme l’aperçu', async () => {
		vi.spyOn(URL, 'createObjectURL').mockImplementation(() => 'blob:doc');
		vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
		fetchSupplierDocMock.mockResolvedValue(new Blob(['x'], { type: 'image/png' }));
		await renderEntry(entry({ sourceDocument: DOC }));
		await fireEvent.click(screen.getByTestId('entry-source-document-view'));
		expect(await screen.findByTestId('document-preview')).toBeTruthy();
		getJournalEntryMock.mockResolvedValue(
			entry({ id: 5, entryNumber: 10, sourceDocument: { ...DOC, supplierInvoiceId: 45 } })
		);
		pageState.params.id = '5';
		await waitFor(() => expect(screen.getByText('Écriture n° 10')).toBeTruthy());
		expect(screen.queryByTestId('document-preview')).toBeNull();
		vi.restoreAllMocks();
	});
});

// v0172-correctifs (#880, AC-C2) — la date de l'écriture, en forme suisse sur la fiche.
describe('fiche d’écriture — date en forme suisse (v0172, #880)', () => {
	it('« Date » 04.03.2026, jamais 2026-03-04', async () => {
		await renderEntry(entry());
		const main = document.body.textContent ?? '';
		expect(main).toMatch(/Date\s*04\.03\.2026/);
		expect(main).not.toContain('2026-03-04');
	});
});

// Story 56-2 (E3, AC-1) — le compte de chaque ligne devient un lien vers son grand livre, sur l'exercice
// de l'écriture, l'écriture surlignée (`entryId`) ; le texte est celui d'aujourd'hui. La période est
// résolue par `AccountLink` (cache `fiscalYearsOnce` de la 56-1, vidé avant chaque cas).
describe('fiche d’écriture — le compte en lien vers le grand livre (56-2, AC-1)', () => {
	const FY = {
		id: 1,
		companyId: 1,
		name: '2026',
		startDate: '2026-01-01',
		endDate: '2026-12-31',
		status: 'Open'
	} as FiscalYearResponse;
	const ACCOUNTS = [{ id: 10, number: '1020', name: 'Banque' }] as AccountResponse[];

	beforeEach(async () => {
		const { resetLinkPeriodCache } = await import('$lib/features/reports/link-period');
		resetLinkPeriodCache();
		fetchAccountsMock.mockResolvedValue(ACCOUNTS);
	});

	it('`href` exact (`ledgerHref(…, entry.id)`), texte inchangé ; un libellé `#id` reste un lien (mutations : `entryId` omis, autre période)', async () => {
		listFiscalYearsMock.mockResolvedValue([FY]);
		await renderEntry(entry());
		const a = await waitFor(() => {
			const el = screen.getByTestId('journal-entry-line-account-1');
			expect(el.tagName).toBe('A');
			return el;
		});
		expect(a.getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=10&from=2026-01-01&to=2026-12-31&entryId=7'
		);
		await waitFor(() => expect(a.textContent).toBe('1020 — Banque'));
		const b = screen.getByTestId('journal-entry-line-account-2');
		expect(b.tagName).toBe('A');
		expect(b.textContent).toBe('#11');
		expect(b.getAttribute('href')).toContain('accountId=11&');
	});

	it('exercices non résolus : le texte sans lien (mutation : lien rendu sans période)', async () => {
		let resolve: (v: FiscalYearResponse[]) => void = () => {};
		listFiscalYearsMock.mockImplementation(() => new Promise((r) => (resolve = r)));
		await renderEntry(entry());
		const el = screen.getByTestId('journal-entry-line-account-1');
		expect(el.tagName).toBe('SPAN');
		await waitFor(() => expect(el.textContent).toBe('1020 — Banque'));
		resolve([FY]);
		await waitFor(() => expect(screen.getByTestId('journal-entry-line-account-1').tagName).toBe('A'));
	});

	it('exercices en échec : le texte sans lien, sans erreur', async () => {
		// Revue P1 (R3) : le contrôle du `SPAN` attend que le rejet ait été consommé, sinon il passerait
		// avant toute résolution, quel que soit le comportement en échec.
		const rejet = Promise.reject(new Error('500'));
		rejet.catch(() => {});
		listFiscalYearsMock.mockReturnValue(rejet);
		await renderEntry(entry());
		await waitFor(() => expect(screen.getByTestId('journal-entry-line-account-1').textContent).toBe('1020 — Banque'));
		await waitFor(() => expect(listFiscalYearsMock).toHaveBeenCalled());
		await rejet.catch(() => {});
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('journal-entry-line-account-1').tagName).toBe('SPAN');
		expect(screen.queryAllByRole('link').some((l) => l.getAttribute('href')?.includes('general-ledger'))).toBe(false);
	});

	it('une écriture d’un exercice clos reste liée (mutation : lien réservé aux exercices ouverts)', async () => {
		listFiscalYearsMock.mockResolvedValue([{ ...FY, status: 'Closed' }]);
		await renderEntry(entry());
		await waitFor(() => expect(screen.getByTestId('journal-entry-line-account-1').tagName).toBe('A'));
	});
});

// Story 56-5 (AC-3, AC-7 ; D13 ; R-3) — `?lineId=` surligne la ligne de l'écriture, sans avis (l'amenée à
// l'écran : bloc suivant) ; la page s'ouvre toujours en vue, `editing` remis à faux à chaque changement d'`id` ou de `lineId`.
describe('fiche d’écriture — la ligne surlignée à l’arrivée (56-5, AC-3)', () => {
	const arriver = (search: string) => (pageState.url = new URL(`http://localhost/journal-entries/7${search}`));
	const surlignees = () => screen.queryAllByTestId('entry-line-highlighted');

	it('`?lineId=2` : cette ligne seule porte `aria-current`, le `data-testid` et les classes du surlignage', async () => {
		arriver('?lineId=2');
		await renderEntry(entry());
		const hl = surlignees();
		// Mutation : `lineId` ignoré → aucune ligne, rouge.
		expect(hl).toHaveLength(1);
		expect(hl[0].getAttribute('aria-current')).toBe('true');
		expect(hl[0].querySelector('[data-testid="journal-entry-line-account-2"]')).not.toBeNull();
		expect(hl[0].className).toMatch(/bg-amber-(200|50)/);
		expect(hl[0].querySelector('td')?.className).toContain('border-l-4');
		// Estompage : le fond pâle vient ensuite.
		await waitFor(() => expect(surlignees()[0].className).toContain('bg-amber-50'));
	});

	it('paramètre répété : seule la première valeur compte', async () => {
		arriver('?lineId=1&lineId=2');
		await renderEntry(entry());
		expect(surlignees()).toHaveLength(1);
		expect(surlignees()[0].querySelector('[data-testid="journal-entry-line-account-1"]')).not.toBeNull();
	});

	for (const v of ['0', '-1', '1.5', 'abc', '9007199254740992', '']) {
		it(`\`lineId=${v}\` invalide : rien n’est surligné, sans avis, l’écriture entière à l’écran`, async () => {
			arriver(`?lineId=${v}`);
			await renderEntry(entry());
			expect(surlignees()).toHaveLength(0);
			expect(screen.getByTestId('journal-entry-line-account-1')).toBeTruthy();
			expect(screen.getByTestId('journal-entry-line-account-2')).toBeTruthy();
			// Story 41-5 : le bloc des pièces annonce son chargement, puis plus rien.
			await waitFor(() => expect(screen.queryByRole('status')).toBeNull());
		});
	}

	it('la ligne d’une autre écriture : rien n’est surligné, l’adresse n’est pas réécrite', async () => {
		arriver('?lineId=99');
		await renderEntry(entry());
		expect(surlignees()).toHaveLength(0);
		expect(goto).not.toHaveBeenCalled();
	});

	it('une `lineId` morte (lignes réinsérées par une modification) : rien n’est surligné', async () => {
		arriver('?lineId=1');
		await renderEntry(
			entry({
				version: 2,
				lines: [
					line({ id: 11, accountId: 10, debit: '100.00', credit: '0.00' }),
					line({ id: 12, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 2 }),
				],
			}),
		);
		expect(surlignees()).toHaveLength(0);
	});

	// Revue de code P1 de la 56-5 (R1-5) — l'estompage recommence à chaque arrivée sur une écriture : la clé
	// déjà estompée dans l'instance (12|5 → 13 → *Retour* sur 12|5) ne fait pas arriver la ligne au fond pâle.
	it('retour sur une ligne déjà estompée après une autre écriture : le fond soutenu d’abord (R1-5)', async () => {
		arriver('?lineId=2');
		await renderEntry(entry());
		await waitFor(() => expect(surlignees()[0].className).toContain('bg-amber-50'));
		getJournalEntryMock.mockResolvedValue(entry({ id: 5, entryNumber: 3 }));
		pageState.params.id = '5';
		pageState.url = new URL('http://localhost/journal-entries/5');
		await waitFor(() => expect(screen.getByText('Écriture n° 3')).toBeTruthy());
		// Le cadre suivant ne vient jamais : seul le premier rendu est observé.
		vi.stubGlobal('requestAnimationFrame', () => 0);
		vi.stubGlobal('cancelAnimationFrame', () => undefined);
		try {
			getJournalEntryMock.mockResolvedValue(entry());
			pageState.params.id = '7';
			arriver('?lineId=2');
			await waitFor(() => expect(surlignees()).toHaveLength(1));
			// Mutation : `fadedKey` gardé d'une écriture à l'autre → fond pâle d'emblée, rouge.
			expect(surlignees()[0].className).toContain('bg-amber-200');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('`lineId` seul qui change : la ligne surlignée suit, sans relire l’écriture (V7-3)', async () => {
		arriver('?lineId=1');
		await renderEntry(entry());
		expect(getJournalEntryMock).toHaveBeenCalledTimes(1);
		arriver('?lineId=2');
		await waitFor(() =>
			expect(surlignees()[0]?.querySelector('[data-testid="journal-entry-line-account-2"]')).not.toBeNull(),
		);
		expect(surlignees()).toHaveLength(1);
		// Mutation : `loadEntry` rejoué au changement de `lineId` → deux lectures, rouge.
		expect(getJournalEntryMock).toHaveBeenCalledTimes(1);
	});
});

// Story 56-5 (suite, V7-1) — la ligne de `?lineId=` est amenée au centre de l'écran à la fin de la navigation,
// l'écriture lue ; pas au *Retour* du navigateur, qui rend la position enregistrée.
describe('fiche d’écriture — la ligne surlignée amenée à l’écran (56-5, V7-1)', () => {
	const arriver = (search: string) => (pageState.url = new URL(`http://localhost/journal-entries/7${search}`));
	const finNavigation = (type: string) => {
		for (const fn of [...nav.after]) fn({ type });
	};
	let scroll: ReturnType<typeof vi.fn>;
	beforeEach(() => {
		scroll = vi.fn();
		HTMLElement.prototype.scrollIntoView = scroll as unknown as HTMLElement['scrollIntoView'];
	});
	afterEach(() => {
		delete (HTMLElement.prototype as Partial<HTMLElement>).scrollIntoView;
	});

	it('arrivée par un lien : la ligne surlignée est centrée, une fois (mutation : pas d’amenée à l’écran)', async () => {
		arriver('?lineId=2');
		await renderEntry(entry());
		finNavigation('link');
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(1));
		expect(scroll).toHaveBeenCalledWith({ block: 'center' });
		expect(scroll.mock.contexts[0]).toBe(screen.getByTestId('entry-line-highlighted'));
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).toHaveBeenCalledTimes(1);
	});

	it('fin de navigation avant la lecture de l’écriture : le centrage attend l’écriture', async () => {
		arriver('?lineId=2');
		let rendre: (e: JournalEntryDetailResponse) => void = () => {};
		getJournalEntryMock.mockReturnValue(new Promise((r) => (rendre = r)));
		render(Page);
		finNavigation('goto');
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).not.toHaveBeenCalled();
		rendre(entry());
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(1));
		expect(scroll.mock.contexts[0]).toBe(screen.getByTestId('entry-line-highlighted'));
	});

	it('*Retour* du navigateur : pas de centrage, la position enregistrée reste (mutation : `popstate` centré)', async () => {
		arriver('?lineId=2');
		await renderEntry(entry());
		finNavigation('popstate');
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).not.toHaveBeenCalled();
	});

	for (const search of ['', '?lineId=99']) {
		it(`\`${search || 'sans lineId'}\` : rien n’est centré`, async () => {
			arriver(search);
			await renderEntry(entry());
			finNavigation('link');
			await new Promise((r) => setTimeout(r, 0));
			expect(scroll).not.toHaveBeenCalled();
		});
	}

	it('`lineId` seul qui change (même écriture) : la nouvelle ligne est centrée', async () => {
		arriver('?lineId=1');
		await renderEntry(entry());
		finNavigation('link');
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(1));
		arriver('?lineId=2');
		finNavigation('link');
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(2));
		expect(scroll.mock.contexts[1]).toBe(screen.getByTestId('entry-line-highlighted'));
		expect(screen.getByTestId('entry-line-highlighted').querySelector('[data-testid="journal-entry-line-account-2"]')).not.toBeNull();
	});

	it('d’une écriture à l’autre (composant réutilisé), fin de navigation avant la lecture : la ligne de la nouvelle est centrée (S89-5)', async () => {
		await renderEntry(entry());
		let rendre: (e: JournalEntryDetailResponse) => void = () => {};
		getJournalEntryMock.mockReturnValue(new Promise((r) => (rendre = r)));
		pageState.params.id = '5';
		pageState.url = new URL('http://localhost/journal-entries/5?lineId=31');
		finNavigation('link');
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).not.toHaveBeenCalled();
		rendre(
			entry({
				id: 5,
				entryNumber: 3,
				lines: [
					line({ id: 30, accountId: 10, debit: '100.00', credit: '0.00' }),
					line({ id: 31, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 2 }),
				],
			}),
		);
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(1));
		expect(scroll.mock.contexts[0]).toBe(screen.getByTestId('entry-line-highlighted'));
	});
});

describe('fiche d’écriture — toujours la vue (56-5, AC-7, R-3)', () => {
	it('arrivée par `?lineId=` : la vue, avec « Modifier » pour un rôle qui écrit', async () => {
		pageState.url = new URL('http://localhost/journal-entries/7?lineId=1');
		await renderEntry(entry());
		expect(screen.getByTestId('edit-entry')).toBeTruthy();
		expect(screen.getByTestId('journal-entry-line-account-1')).toBeTruthy();
	});

	it('arrivée par `?lineId=` en Consultation : la vue, sans « Modifier »', async () => {
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		pageState.url = new URL('http://localhost/journal-entries/7?lineId=1');
		await renderEntry(entry());
		expect(screen.queryByTestId('edit-entry')).toBeNull();
		expect(screen.getAllByTestId('entry-line-highlighted')).toHaveLength(1);
	});

	/** Ouvre le formulaire de modification de l'écriture affichée. */
	async function ouvrirModification() {
		listFiscalYearsMock.mockResolvedValue([]);
		const { fetchCompanyCurrent } = await import('$lib/features/settings/settings.api');
		const { getInvoiceSettings } = await import('$lib/features/invoices/invoices.api');
		vi.mocked(fetchCompanyCurrent).mockResolvedValue({ company: { booksLockedThrough: null } } as never);
		vi.mocked(getInvoiceSettings).mockResolvedValue({ defaultVatRecoverableAccountId: null } as never);
		screen.getByTestId('edit-entry').click();
		await waitFor(() => expect(screen.queryByTestId('edit-entry')).toBeNull());
		// Plus de tableau de vue : le formulaire est à l'écran.
		expect(screen.queryByTestId('journal-entry-line-account-1')).toBeNull();
	}

	it('en modification, un changement d’`id` : la vue de l’autre écriture, jamais sa saisie (R-3)', async () => {
		await renderEntry(entry());
		await ouvrirModification();
		getJournalEntryMock.mockResolvedValue(entry({ id: 5, entryNumber: 3 }));
		pageState.params.id = '5';
		pageState.url = new URL('http://localhost/journal-entries/5');
		await waitFor(() => expect(screen.getByText('Écriture n° 3')).toBeTruthy());
		// Mutation : `editing` non remis à faux → le formulaire de l'écriture 5, rouge.
		expect(screen.getByTestId('edit-entry')).toBeTruthy();
		expect(screen.getByTestId('journal-entry-line-account-1')).toBeTruthy();
	});

	// Revue de code P1 de la 56-5 (R1-4) — un `startEdit` en vol (quatre lectures) ne repose pas `editing` à
	// vrai après un changement d'écriture : l'autre écriture s'ouvre en vue.
	it('« Modifier » puis un changement d’`id` avant la fin des lectures : la vue de l’autre écriture (R1-4)', async () => {
		await renderEntry(entry());
		const { fetchCompanyCurrent } = await import('$lib/features/settings/settings.api');
		const { getInvoiceSettings } = await import('$lib/features/invoices/invoices.api');
		vi.mocked(fetchCompanyCurrent).mockResolvedValue({ company: { booksLockedThrough: null } } as never);
		vi.mocked(getInvoiceSettings).mockResolvedValue({ defaultVatRecoverableAccountId: null } as never);
		let resoudre!: (v: FiscalYearResponse[]) => void;
		listFiscalYearsMock.mockReturnValue(new Promise((r) => (resoudre = r)));
		screen.getByTestId('edit-entry').click();
		getJournalEntryMock.mockResolvedValue(entry({ id: 5, entryNumber: 3 }));
		pageState.params.id = '5';
		pageState.url = new URL('http://localhost/journal-entries/5');
		await waitFor(() => expect(screen.getByText('Écriture n° 3')).toBeTruthy());
		resoudre([]);
		await new Promise((r) => setTimeout(r, 10));
		// Mutation : `editing = true` posé sans contrôle à la reprise → le formulaire de l'écriture 5, rouge.
		expect(screen.getByTestId('edit-entry')).toBeTruthy();
		expect(screen.getByTestId('journal-entry-line-account-1')).toBeTruthy();
	});

	it('en modification, un changement de `lineId` seul : la vue', async () => {
		await renderEntry(entry());
		await ouvrirModification();
		pageState.url = new URL('http://localhost/journal-entries/7?lineId=2');
		await waitFor(() => expect(screen.getByTestId('edit-entry')).toBeTruthy());
		expect(screen.getAllByTestId('entry-line-highlighted')).toHaveLength(1);
	});
});

describe('fiche d’écriture — bulle « i » (74-4b, AC-2)', () => {
	it('chaque ligne a sa « i », date = date de l’écriture, liens dans le même onglet', async () => {
		// Revue P1 (A4, B9) — une lecture réussie, avec un mouvement : la bulle a des liens dont on lit `target`.
		summaryMock.mockResolvedValue({
			accountId: 10,
			number: '1020',
			name: 'Banque',
			accountType: 'Asset',
			active: true,
			date: '2026-03-04',
			fiscalYear: null,
			from: '2026-03-04',
			balanceSide: 'debit',
			opening: '0',
			balance: '5.00',
			movementCount: 1,
			lastMovements: [
				{
					lineId: 8,
					entryId: 7,
					entryDate: '2026-03-04',
					entryNumber: 1,
					fiscalYearName: '2026',
					description: 'Achat',
					debit: '5.00',
					credit: '0.00',
					amount: '5.00',
				},
			],
		});
		await renderEntry(entry());
		const btn = screen.getByTestId('journal-entry-line-account-info-1');
		expect(screen.getByTestId('journal-entry-line-account-info-2')).toBeTruthy();
		await fireEvent.click(btn);
		await new Promise((r) => setTimeout(r, 0));
		// Mutation : date = fin de l'exercice → rouge.
		expect(summaryMock).toHaveBeenLastCalledWith(10, '2026-03-04');
		// Page en lecture : liens dans le même onglet. Mutation : `newTab` posé sur le site → rouge.
		for (const id of ['movement-8', 'ledger']) {
			const a = await screen.findByTestId(`journal-entry-line-account-info-1-${id}`);
			expect(a.getAttribute('target')).toBeNull();
			expect(a.getAttribute('rel')).toBeNull();
		}
	});
});

describe('fiche d’écriture — pourquoi en lecture seule (88-2, AC-7, AC-8)', () => {
	const COMPLET: FreezeCause = {
		code: 'ACCOUNT_FROZEN_FULL',
		label: '3000',
		details: { accountId: 9, accountNumber: '3000', through: '2026-03-31' }
	};
	const MONTANTS: FreezeCause = {
		code: 'ACCOUNT_FROZEN_AMOUNTS',
		label: '1000',
		details: { accountId: 8, accountNumber: '1000', through: '2026-03-31' }
	};
	const VERROU: FreezeCause = {
		code: 'PERIOD_LOCKED',
		label: '2026-03-31',
		details: { through: '2026-03-31' }
	};
	function sous(amounts: FreezeCause, freezes: FreezeCause[], attributs: boolean): EditPermission {
		const refuse = { verdict: 'refused', cause: amounts } as const;
		return {
			amounts: refuse,
			vatAttributes: attributs ? PERMIS : refuse,
			otherAttributes: attributs ? PERMIS : refuse,
			attachDocument: attributs ? PERMIS : refuse,
			deleteDocument: attributs ? PERMIS : refuse,
			freezes
		};
	}
	const libre = { lines: [entry().lines[1], { ...entry().lines[1], id: 3, lineOrder: 3 }] };

	it('gel des montants : la cause, ce qui reste permis ; « Modifier » offert, « Supprimer » non', async () => {
		await renderEntry(entry({ ...libre, editPermission: sous(MONTANTS, [MONTANTS], true) }));
		const avis = screen.getByTestId('edit-permission-notice');
		expect(avis.textContent).toContain('sont gelés jusqu’au');
		expect(avis.textContent).toContain(
			'le journal, le libellé, le code TVA et les comptes analytiques restent modifiables'
		);
		expect(screen.queryByTestId('edit-permission-others')).toBeNull();
		expect(screen.getByTestId('edit-entry')).toBeTruthy();
		expect(screen.queryByTestId('delete-entry')).toBeNull();
	});

	// Revue de code P1 (M2) — le motif garde la parole et son remède ; la phrase des
	// gels ne le répète pas.
	it('gel complet : le motif, avec son remède, sans phrase des gels qui le répète', async () => {
		await renderEntry(
			entry({
				...libre,
				modifiable: false,
				modificationBlockedBy: 'ACCOUNT_FROZEN_FULL',
				modificationBlockedLabel: '3000',
				editPermission: sous(COMPLET, [COMPLET], false)
			})
		);
		const motif = screen.getByTestId('modification-blocked-reason');
		expect(motif.textContent).toContain('de cette écriture est gelé complètement');
		expect(motif.textContent).toContain('demandez à un administrateur de lever le gel');
		expect(screen.queryByTestId('edit-permission-notice')).toBeNull();
		expect(screen.queryByTestId('edit-entry')).toBeNull();
		expect(screen.queryByTestId('delete-entry')).toBeNull();
	});

	it('exercice clos : le motif garde son remède (contre-passation)', async () => {
		await renderEntry(
			entry({
				...libre,
				modifiable: false,
				modificationBlockedBy: 'FISCAL_YEAR_CLOSED',
				modificationBlockedLabel: null,
				editPermission: sousExerciceClos()
			})
		);
		expect(screen.getByTestId('modification-blocked-reason').textContent).toContain(
			'Corrigez-les par une contre-passation'
		);
		expect(screen.queryByTestId('edit-permission-notice')).toBeNull();
	});

	it('deux gels : le motif, puis « Aussi : » qui nomme l’autre', async () => {
		await renderEntry(
			entry({
				...libre,
				modifiable: false,
				modificationBlockedBy: 'ACCOUNT_FROZEN_FULL',
				modificationBlockedLabel: '3000',
				editPermission: sous(COMPLET, [COMPLET, VERROU], false)
			})
		);
		expect(screen.getByTestId('modification-blocked-reason')).toBeTruthy();
		expect(screen.queryByTestId('edit-permission-cause')).toBeNull();
		const autres = screen.getByTestId('edit-permission-others');
		expect(autres.textContent).toContain('Aussi :');
		expect(autres.textContent).toContain('La période est verrouillée');
	});

	// Revue de code P1 (M1) — un autre motif ferme « Modifier » : la phrase des gels
	// dit la cause, et ne promet rien de modifiable.
	for (const [motif, label, fragment] of [
		['OWNED_BY_INVOICE', 'F-2026-001', 'facture client'],
		['ENTRY_LETTERED', 'AB', 'est lettrée']
	] as const) {
		it(`${motif} et gel des montants : le motif et la cause, sans « restent modifiables »`, async () => {
			await renderEntry(
				entry({
					...libre,
					modifiable: false,
					reversable: false,
					reversalBlockedBy: null,
					modificationBlockedBy: motif,
					modificationBlockedLabel: label,
					editPermission: sous(MONTANTS, [MONTANTS], true)
				})
			);
			const avis = screen.getByTestId('edit-permission-notice');
			expect(avis.textContent).toContain('sont gelés jusqu’au');
			expect(avis.textContent).not.toContain('restent modifiables');
			expect(screen.getByTestId('modification-blocked-reason').textContent).toContain(fragment);
			expect(screen.queryByTestId('edit-entry')).toBeNull();
		});
	}

	it('rôle Consultation sous deux gels : aucune phrase (C-15-8-14)', async () => {
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		await renderEntry(
			entry({
				...libre,
				modifiable: false,
				modificationBlockedBy: 'ACCOUNT_FROZEN_FULL',
				modificationBlockedLabel: '3000',
				editPermission: sous(COMPLET, [COMPLET, VERROU], false)
			})
		);
		expect(screen.queryByTestId('edit-permission-notice')).toBeNull();
		expect(screen.queryByTestId('modification-blocked-reason')).toBeNull();
	});

	it('en modification sous gel des montants : aucune phrase de la fiche', async () => {
		await renderEntry(entry({ ...libre, editPermission: sous(MONTANTS, [MONTANTS], true) }));
		listFiscalYearsMock.mockResolvedValue([]);
		const { fetchCompanyCurrent } = await import('$lib/features/settings/settings.api');
		const { getInvoiceSettings } = await import('$lib/features/invoices/invoices.api');
		vi.mocked(fetchCompanyCurrent).mockResolvedValue({ company: { booksLockedThrough: null } } as never);
		vi.mocked(getInvoiceSettings).mockResolvedValue({ defaultVatRecoverableAccountId: null } as never);
		screen.getByTestId('edit-entry').click();
		await waitFor(() => expect(screen.queryByTestId('edit-entry')).toBeNull());
		expect(screen.queryByTestId('edit-permission-notice')).toBeNull();
		// Le formulaire porte sa propre explication.
		expect(screen.getByTestId('journal-entry-amounts-frozen')).toBeTruthy();
	});
});

// Story 81-5a (AC-10) — la colonne « Code TVA » de la fiche.
describe('fiche d’écriture — colonne « Code TVA » (81-5a, AC-10)', () => {
	const TVA = {
		id: 5,
		code: 'TVA',
		label: 'Ventes au taux normal',
		kind: 'sale',
		formBox: null,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active: false,
		version: 1,
		inUse: true,
		equivalences: []
	};

	it('sans ligne codée : pas de colonne', async () => {
		listVatCodesMock.mockResolvedValue([TVA]);
		const { container } = await renderEntry(entry());
		const ths = Array.from(container.querySelectorAll('table thead th')).map((th) => th.textContent?.trim());
		expect(ths).not.toContain('Code TVA');
	});

	it('lignes codées : code court (libellé en bulle), « TVA » pour la ligne de TVA, base déclarée, `#id` inconnu ; avant « Lettrage »', async () => {
		listVatCodesMock.mockResolvedValue([TVA]);
		const e = entry({
			lines: [
				line({ id: 1, accountId: 10, debit: '108.10', credit: '0.00' }),
				line({ id: 2, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 2, vat: { codeId: 5, role: 'base', group: 1 } }),
				line({ id: 3, accountId: 12, debit: '0.00', credit: '8.10', lineOrder: 3, vat: { codeId: 5, role: 'tax', group: 1, baseAmount: '100.0000' } }),
				line({ id: 4, accountId: 12, debit: '0.00', credit: '0.00', lineOrder: 4, vat: { codeId: 99, role: 'base', group: 2 } })
			]
		});
		const { container } = await renderEntry(e);
		const ths = Array.from(container.querySelectorAll('table thead th')).map((th) => th.textContent?.trim());
		expect(ths.slice(-2)).toEqual(['Code TVA', 'Lettrage']);
		expect(screen.getByTestId('entry-line-vat-1').textContent?.trim()).toBe('');
		const base = screen.getByTestId('entry-line-vat-2');
		expect(base.textContent).toContain('TVA');
		expect(base.querySelector('[title="Ventes au taux normal"]')).not.toBeNull();
		// Story 87-6a2 (AC-5) : la ligne de base montre son rôle.
		expect(screen.getByTestId('entry-line-vat-role-2').textContent?.trim()).toBe('· Base');
		const tax = screen.getByTestId('entry-line-vat-3');
		expect(tax.textContent).toContain('TVA · TVA');
		expect(tax.textContent).toContain('100.00');
		expect(screen.getByTestId('entry-line-vat-4').textContent).toContain('#99');
		const rows = container.querySelectorAll('table tbody tr, table tfoot tr');
		for (const tr of rows) expect(span(tr)).toBe(ths.length);
	});

	// Story 87-6a2 (AC-5, 87-2a n° 5) — les rôles différés : libellés de `lineRoleLabel`. Mutation :
	// « TVA » pour `tax` et `tax_deferred` seulement, rien pour une base.
	it('rôles : « Base », « TVA », « Base différée », « TVA différée »', async () => {
		listVatCodesMock.mockResolvedValue([TVA]);
		const e = entry({
			lines: [
				line({ id: 1, accountId: 10, debit: '216.20', credit: '0.00' }),
				line({ id: 2, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 2, vat: { codeId: 5, role: 'base', group: 1 } }),
				line({ id: 3, accountId: 12, debit: '0.00', credit: '8.10', lineOrder: 3, vat: { codeId: 5, role: 'tax', group: 1 } }),
				line({ id: 4, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 4, vat: { codeId: 5, role: 'base_deferred', group: 2 } }),
				line({ id: 5, accountId: 12, debit: '0.00', credit: '8.10', lineOrder: 5, vat: { codeId: 5, role: 'tax_deferred', group: 2 } })
			]
		});
		await renderEntry(e);
		const role = (id: number) => screen.getByTestId(`entry-line-vat-role-${id}`).textContent?.replace(/\s+/g, ' ').trim();
		expect(role(2)).toBe('· Base');
		expect(role(3)).toBe('· TVA');
		expect(role(4)).toBe('· Base différée');
		expect(role(5)).toBe('· TVA différée');
	});
});

// Story 82-2b (AC-1) — « Modifier les attributs » sur la fiche : visibilité du bouton, statut
// de la date lu à la demande, phrases des gels, vie du dialogue, focus, version périmée.
describe('fiche d’écriture — « Modifier les attributs » (82-2b, AC-1)', () => {
	const VERROU: FreezeCause = { code: 'PERIOD_LOCKED', label: '2026-03-31', details: { through: '2026-03-31' } };
	const MONTANTS: FreezeCause = {
		code: 'ACCOUNT_FROZEN_AMOUNTS',
		label: '1000',
		details: { accountId: 8, accountNumber: '1000', through: '2026-03-31' }
	};
	const COMPLET: FreezeCause = { code: 'ACCOUNT_FROZEN_FULL', label: '3000', details: null };
	const ACK = (cause: FreezeCause) => ({ verdict: 'needsAcknowledgement' as const, cause });
	const REF = (cause: FreezeCause) => ({ verdict: 'refused' as const, cause });
	// Sous verrou de période : montants et codes TVA refusés, autres attributs avec accusé (Epic 84).
	const sousVerrou: EditPermission = { amounts: REF(VERROU), vatAttributes: REF(VERROU), otherAttributes: ACK(VERROU), attachDocument: PERMIS, deleteDocument: REF(VERROU), freezes: [VERROU] };
	const sousMontants: EditPermission = { amounts: REF(MONTANTS), vatAttributes: PERMIS, otherAttributes: PERMIS, attachDocument: PERMIS, deleteDocument: PERMIS, freezes: [MONTANTS] };
	const sousComplet: EditPermission = { amounts: REF(COMPLET), vatAttributes: REF(COMPLET), otherAttributes: REF(COMPLET), attachDocument: REF(COMPLET), deleteDocument: REF(COMPLET), freezes: [COMPLET] };
	/** Un code actif quelconque : seul `active` compte pour le prédicat. */
	const ACTIF = { id: 1, code: 'X', label: 'x', kind: 'sale', formBox: null, rateCategory: 'normal', methods: ['effective'], deductiblePct: '100.00', active: true, version: 1, inUse: false, equivalences: [] };
	const sansPiece = () => entry({ reversalBlockedBy: null, reversable: false });
	const verrouillee = () =>
		entry({ ...sansPiece(), modifiable: false, modificationBlockedBy: 'PERIOD_LOCKED', modificationBlockedLabel: '2026-03-31', editPermission: sousVerrou });
	const pieceOuverte = () =>
		entry({ modifiable: false, reversable: false, modificationBlockedBy: 'OWNED_BY_INVOICE', reversalBlockedBy: 'OWNED_BY_INVOICE', modificationBlockedLabel: 'F-1', reversalBlockedLabel: 'F-1' });
	const ouvrir = () => screen.queryByTestId('line-attributes-open');

	it('écriture modifiable sans gel : absent', async () => {
		await renderEntry(entry());
		expect(ouvrir()).toBeNull();
	});

	it('verrou de période : présent ; le motif dit figés les montants et les codes TVA, non l’écriture', async () => {
		await renderEntry(verrouillee());
		expect(ouvrir()).toBeTruthy();
		const motif = screen.getByTestId('modification-blocked-reason').textContent ?? '';
		expect(motif).toContain('les montants et les codes TVA');
		expect(motif).toContain('restent figés');
		expect(motif).not.toContain('reste figée');
	});

	it('gel complet : absent', async () => {
		await renderEntry(entry({ ...sansPiece(), modifiable: false, modificationBlockedBy: 'ACCOUNT_FROZEN_FULL', modificationBlockedLabel: '3000', editPermission: sousComplet }));
		expect(ouvrir()).toBeNull();
	});

	it('gel des montants : présent, à côté de « Modifier »', async () => {
		await renderEntry(entry({ ...sansPiece(), editPermission: sousMontants }));
		expect(ouvrir()).toBeTruthy();
		expect(screen.getByTestId('edit-entry')).toBeTruthy();
	});

	it('rôle Consultation : absent', async () => {
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		await renderEntry(verrouillee());
		expect(ouvrir()).toBeNull();
	});

	it('Comptable sous verrou : présent, dialogue informatif', async () => {
		authState.login({ userId: '3', username: 'compta', role: 'Comptable', expiresIn: 3600 });
		await renderEntry(verrouillee());
		await fireEvent.click(ouvrir()!);
		expect((await screen.findByTestId('line-attributes-admin-only')).textContent).toContain('Seul un Administrateur');
		expect((screen.getByTestId('line-attributes-save') as HTMLButtonElement).disabled).toBe(true);
	});

	it('pièce d’un exercice clos : absent (TVA refusée, libellé et projet gardés)', async () => {
		await renderEntry(
			entry({ modifiable: false, reversable: false, modificationBlockedBy: 'FISCAL_YEAR_CLOSED', reversalBlockedBy: 'OWNED_BY_INVOICE', editPermission: sousExerciceClos() })
		);
		expect(ouvrir()).toBeNull();
	});

	it('réévaluation reconnue : absent', async () => {
		await renderEntry(entry({ ...sansPiece(), modifiable: false, modificationBlockedBy: 'ENTRY_IS_FX_REVALUATION', editPermission: sousMontants }));
		expect(ouvrir()).toBeNull();
	});

	it('société non inscrite, pièce d’une période ouverte : absent, après lecture du statut de la date', async () => {
		listVatCodesMock.mockResolvedValue([ACTIF]);
		await renderEntry(pieceOuverte());
		await waitFor(() => expect(getVatStatusMock).toHaveBeenCalledWith('2026-03-04'));
		expect(ouvrir()).toBeNull();
	});

	it('même pièce, société assujettie : présent ; statut en échec : présent', async () => {
		listVatCodesMock.mockResolvedValue([ACTIF]);
		getVatStatusMock.mockResolvedValue(vatStatus(true, null));
		await renderEntry(pieceOuverte());
		await waitFor(() => expect(ouvrir()).toBeTruthy());
		cleanup();
		getVatStatusMock.mockRejectedValue(new Error('réseau'));
		await renderEntry(pieceOuverte());
		await waitFor(() => expect(ouvrir()).toBeTruthy());
	});

	it('aucun appel au statut quand une ligne est codée, ou qu’aucun code n’est actif', async () => {
		listVatCodesMock.mockResolvedValue([]);
		await renderEntry(pieceOuverte());
		cleanup();
		listVatCodesMock.mockResolvedValue([ACTIF]);
		const codee = pieceOuverte();
		codee.lines[1] = { ...codee.lines[1], vat: { codeId: 1, role: 'base', group: 1 } };
		await renderEntry(codee);
		expect(ouvrir()).toBeTruthy();
		expect(getVatStatusMock).not.toHaveBeenCalled();
	});

	it('pièce sous verrou : absent, en lecture seule — le code TVA figé, le libellé gardé par la pièce (Epic 84)', async () => {
		listVatCodesMock.mockResolvedValue([ACTIF]);
		getVatStatusMock.mockResolvedValue(vatStatus(true, null));
		await renderEntry(entry({ ...pieceOuverte(), editPermission: sousVerrou }));
		expect(ouvrir()).toBeNull();
		expect(screen.getByTestId('edit-permission-cause').textContent).toContain('L’écriture est en lecture seule.');
		expect(getVatStatusMock).not.toHaveBeenCalled();
		expect(screen.getByTestId('edit-permission-cause').textContent).not.toContain('Modifier les attributs');
	});

	it('l’ouverture du dialogue ne survit pas à un changement d’écriture', async () => {
		await renderEntry(verrouillee());
		await fireEvent.click(ouvrir()!);
		expect(await screen.findByTestId('line-attributes-dialog')).toBeTruthy();
		getJournalEntryMock.mockResolvedValue({ ...verrouillee(), id: 8, entryNumber: 13 });
		pageState.params.id = '8';
		await waitFor(() => expect(screen.getByText('Écriture n° 13')).toBeTruthy());
		expect(screen.queryByTestId('line-attributes-dialog')).toBeNull();
	});

	it('après succès : la fiche se relit, avertissements affichés, focus sur le bouton ou le titre', async () => {
		await renderEntry(verrouillee());
		await fireEvent.click(ouvrir()!);
		await fireEvent.input(await screen.findByTestId('line-attributes-description'), { target: { value: 'Acompte bis' } });
		patchLineAttributesMock.mockResolvedValue({
			...verrouillee(),
			version: 2,
			warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '8.00' }]
		});
		const lectures = getJournalEntryMock.mock.calls.length;
		await fireEvent.click(screen.getByTestId('line-attributes-save'));
		await waitFor(() => expect(getJournalEntryMock.mock.calls.length).toBeGreaterThan(lectures));
		await waitFor(() => expect(screen.queryByTestId('line-attributes-dialog')).toBeNull());
		// Le texte vient de `vatWarningText` (81-5a), dont le mock i18n rend le repli brut.
		expect(toastMock.warning).toHaveBeenCalledTimes(1);
		expect(toastMock.warning).toHaveBeenCalledWith(expect.stringContaining('TVA attendue'));
		await waitFor(() => {
			const active = document.activeElement;
			expect(active === ouvrir() || active?.tagName === 'H1').toBe(true);
		});
		expect(document.activeElement).not.toBe(document.body);
	});

	it('version périmée : dialogue fermé, GET rejoué, message affiché', async () => {
		await renderEntry(verrouillee());
		await fireEvent.click(ouvrir()!);
		await fireEvent.input(await screen.findByTestId('line-attributes-description'), { target: { value: 'Acompte bis' } });
		patchLineAttributesMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Conflit' });
		const lectures = getJournalEntryMock.mock.calls.length;
		await fireEvent.click(screen.getByTestId('line-attributes-save'));
		await waitFor(() => expect(screen.queryByTestId('line-attributes-dialog')).toBeNull());
		expect(getJournalEntryMock.mock.calls.length).toBeGreaterThan(lectures);
		expect(toastMock.error).toHaveBeenCalledWith('Cette écriture a été modifiée entre-temps : la fiche a été rechargée.');
	});
});

// Story 89-8 (#1938, AC4b) — « Réessayer » sur la fiche d'une écriture en modification : ne relit
// que les comptes (`fetchAccounts(true)`), jamais l'écriture.
describe('fiche d’écriture — liste des comptes en échec (Story 89-8)', () => {
	it('modification : champs en lecture seule, bouton désactivé ; Réessayer rouvre, sans relire l’écriture', async () => {
		fetchAccountsMock.mockRejectedValueOnce(new Error('réseau'));
		const { container } = await renderEntry(entry());
		await fireEvent.click(screen.getByTestId('edit-entry'));
		const champs = () =>
			Array.from(container.querySelectorAll<HTMLInputElement>('input[aria-autocomplete="list"]'));
		await waitFor(() => expect(champs().length).toBe(2));
		for (const c of champs()) expect(c.readOnly).toBe(true);
		expect((screen.getByTestId('journal-entry-submit') as HTMLButtonElement).disabled).toBe(true);

		const lectures = getJournalEntryMock.mock.calls.length;
		fetchAccountsMock.mockResolvedValue([
			{ id: 10, companyId: 1, number: '1000', name: 'Banque', accountType: 'Asset', parentId: null, active: true, postable: true, version: 1, createdAt: '', updatedAt: '' },
			{ id: 11, companyId: 1, number: '2000', name: 'Dettes', accountType: 'Liability', parentId: null, active: true, postable: true, version: 1, createdAt: '', updatedAt: '' }
		] as AccountResponse[]);
		await fireEvent.click(screen.getAllByTestId('account-retry')[0]);
		await waitFor(() => expect(champs().every((c) => !c.readOnly)).toBe(true));
		expect(champs().map((c) => c.value)).toEqual(['1000 — Banque', '2000 — Dettes']);
		expect(screen.queryAllByTestId('account-retry').length).toBe(0);
		expect((screen.getByTestId('journal-entry-submit') as HTMLButtonElement).disabled).toBe(false);
		expect(getJournalEntryMock.mock.calls.length).toBe(lectures);
	});
});

// Story tva4b-6 (AC-9, AC-10, AC-11) — l'écriture de décompte d'un décompte de TVA, reconnue sur sa fiche.
describe('fiche d’écriture — l’écriture de décompte de la TVA (tva4b-6)', () => {
	const SETTLEMENT = {
		vatReturnId: 12,
		year: 2026,
		period: 2,
		periodicity: 'quarterly',
		kind: 'initial',
		revision: 1,
		periodStart: '2026-04-01',
		periodEnd: '2026-06-30'
	};
	const decompte = () =>
		entry({
			vatSettlement: SETTLEMENT,
			reversable: false,
			reversalBlockedBy: 'OWNED_BY_VAT_RETURN',
			modifiable: false,
			modificationBlockedBy: 'OWNED_BY_VAT_RETURN'
		});

	it('le bandeau, le lien vers le décompte et le bouton Justificatifs', async () => {
		await renderEntry(decompte());
		const bandeau = screen.getByTestId('entry-vat-settlement');
		expect(bandeau.textContent).toContain('Écriture de décompte de la TVA — Trimestre 2 de 2026');
		const lien = screen.getByTestId('entry-vat-settlement-link');
		expect(lien.getAttribute('href')).toBe('/vat?returnId=12');
		expect(lien.textContent?.trim()).toBe('Voir le décompte');
		expect(screen.getByTestId('entry-documents-open')).toBeTruthy();
	});

	it('le motif OWNED_BY_VAT_RETURN est dit, sans Modifier ni Contre-passer', async () => {
		await renderEntry(decompte());
		expect(screen.getByTestId('reverse-blocked-reason').textContent).toContain(
			"l'écriture de décompte d'un décompte de TVA"
		);
		expect(screen.queryByTestId('edit-entry')).toBeNull();
		expect(screen.queryByTestId('reverse-entry')).toBeNull();
		expect(screen.queryByTestId('delete-entry')).toBeNull();
	});

	it('rôle Consultation : le bandeau, le lien et le bouton Justificatifs, sans motif', async () => {
		await authState.logout();
		authState.login({ userId: '2', username: 'lecteur', role: 'Consultation', expiresIn: 3600 });
		await renderEntry(decompte());
		expect(screen.getByTestId('entry-vat-settlement')).toBeTruthy();
		expect(screen.getByTestId('entry-vat-settlement-link').getAttribute('href')).toBe('/vat?returnId=12');
		expect(screen.getByTestId('entry-documents-open')).toBeTruthy();
		expect(screen.queryByTestId('reverse-blocked-reason')).toBeNull();
	});

	it('`vatSettlement` nul ou absent : ni bandeau ni bouton', async () => {
		const r = await renderEntry(entry({ vatSettlement: null }));
		expect(screen.queryByTestId('entry-vat-settlement')).toBeNull();
		expect(screen.queryByTestId('entry-documents-open')).toBeNull();
		r.unmount();
		await renderEntry(entry());
		expect(screen.queryByTestId('entry-vat-settlement')).toBeNull();
	});

	// Revue de code P1 (L4 d) — le clic sur « Voir les justificatifs » ouvre le dialogue de l'écriture
	// et lit sa liste (mutation : `openFor` non appelé).
	it('« Voir les justificatifs » ouvre le dialogue et lit la liste de l’écriture', async () => {
		await renderEntry(decompte());
		const bouton = screen.getByTestId('entry-documents-open');
		expect(bouton.textContent?.trim()).toBe('Voir les justificatifs');
		// Story 41-5 — le bloc des pièces lit déjà la liste au montage : c'est la lecture DU CLIC qu'on compte.
		await waitFor(() => expect(fetchEntryDocumentsMock).toHaveBeenCalledTimes(1));
		await fireEvent.click(bouton);
		await waitFor(() => expect(fetchEntryDocumentsMock).toHaveBeenCalledTimes(2));
		expect(fetchEntryDocumentsMock).toHaveBeenLastCalledWith(7);
		await waitFor(() =>
			expect(document.querySelector('[role="dialog"]')?.textContent).toContain("Justificatifs de l'écriture n° 12")
		);
	});

	// Revue de code P1 (M2) — datée d'une période déposée, l'écriture de décompte porte le gel de TVA :
	// le lien vers le décompte déposé reste, la phrase « rouvre … sinon, passez une écriture
	// correctrice » (faux pour elle : elle se défait par l'annulation de la comptabilisation) non.
	const GEL_TVA: FreezeCause = {
		code: 'VAT_PERIOD_FILED',
		label: null,
		details: { vatReturnId: 12, periodStart: '2026-04-01', periodEnd: '2026-06-30' }
	};
	const sousGelTva = (): EditPermission => ({
		amounts: { verdict: 'refused', cause: GEL_TVA },
		vatAttributes: { verdict: 'refused', cause: GEL_TVA },
		otherAttributes: { verdict: 'needsAcknowledgement', cause: GEL_TVA },
		attachDocument: PERMIS,
		deleteDocument: PERMIS,
		freezes: [GEL_TVA]
	});

	it('écriture de décompte d’une période déposée : le lien du gel, sans la phrase « écriture correctrice »', async () => {
		await renderEntry({ ...decompte(), editPermission: sousGelTva() });
		expect(screen.getByTestId('edit-permission-vat-return-link').getAttribute('href')).toBe('/vat?returnId=12');
		expect(screen.queryByTestId('edit-permission-vat-return-remedy')).toBeNull();
		expect(document.body.textContent).not.toContain('écriture correctrice');
		expect(screen.getByTestId('reverse-blocked-reason').textContent).toContain(
			"l'écriture de décompte d'un décompte de TVA"
		);
	});

	it('paire d’une comptabilisation annulée sous gel de TVA : ni la phrase ni « Modifier les attributs »', async () => {
		await renderEntry(
			entry({
				vatSettlement: null,
				vatSettlementCancelledOf: { vatReturnId: 12, role: 'reversal' },
				reversesEntryId: 5,
				reversable: false,
				reversalBlockedBy: 'IS_A_REVERSAL',
				modifiable: false,
				modificationBlockedBy: 'IS_A_REVERSAL',
				editPermission: sousGelTva()
			})
		);
		expect(screen.getByTestId('edit-permission-vat-return-link')).toBeTruthy();
		expect(screen.queryByTestId('edit-permission-vat-return-remedy')).toBeNull();
		expect(screen.queryByTestId('line-attributes-open')).toBeNull();
	});

	it('écriture ordinaire sous gel de TVA : la phrase du remède reste (84-4b)', async () => {
		await renderEntry(entry({ modifiable: false, modificationBlockedBy: 'PERIOD_LOCKED', editPermission: sousGelTva() }));
		expect(screen.getByTestId('edit-permission-vat-return-remedy').textContent).toContain('écriture correctrice');
	});

	// Intégration de la fin de l'Epic 84 — l'écriture de décompte sous verrou de période : le motif
	// reste celui du décompte (le serveur rend `OWNED_BY_VAT_RETURN` avant `PERIOD_LOCKED`), le code
	// TVA figé ne s'annonce jamais corrigeable par « Modifier les attributs ».
	it('écriture de décompte sous verrou de période : le motif du décompte, sans « Modifier les attributs »', async () => {
		const VERROU: FreezeCause = { code: 'PERIOD_LOCKED', label: '2026-06-30', details: { through: '2026-06-30' } };
		await renderEntry({
			...decompte(),
			editPermission: {
				amounts: { verdict: 'refused', cause: VERROU },
				vatAttributes: { verdict: 'refused', cause: VERROU },
				otherAttributes: { verdict: 'needsAcknowledgement', cause: VERROU },
				attachDocument: PERMIS,
				deleteDocument: { verdict: 'refused', cause: VERROU },
				freezes: [VERROU]
			}
		});
		expect(screen.getByTestId('reverse-blocked-reason').textContent).toContain(
			"l'écriture de décompte d'un décompte de TVA"
		);
		expect(screen.queryByTestId('line-attributes-open')).toBeNull();
		expect(document.body.textContent).not.toContain('Modifier les attributs');
		expect(document.body.textContent).not.toContain('écriture correctrice');
		// La phrase des gels nomme le verrou et dit l'écriture en lecture seule, sans rien promettre de modifiable.
		const cause = screen.getByTestId('edit-permission-cause').textContent ?? '';
		expect(cause).toContain('La période est verrouillée jusqu’au');
		expect(cause).toContain('L’écriture est en lecture seule.');
		expect(cause).not.toContain('restent modifiables');
	});
});

// Story 87-7a (AC-2, AC-8, V-1) — une écriture de transition TVA se contre-passe à sa date, et la
// facture qui a bougé depuis se confirme.
describe('fiche d’écriture — contre-passer une transition TVA (87-7a)', () => {
	const refus = (since: unknown[], over: Record<string, unknown> = {}) => ({
		status: 409,
		code: 'VAT_TRANSITION_ENTRY_SETTLED',
		message: 'Depuis cette transition, la facture F-1 a été réglée.',
		details: {
			pieceKind: 'invoice',
			pieceId: 1,
			pieceLabel: 'F-1',
			direction: 'agreed_to_received',
			entryDate: '2027-01-01',
			period: { from: '2027-01-01', to: '2027-03-31' },
			vat: [{ accountNumber: '2200', accountName: 'TVA due', amount: '81.00' }],
			since,
			...over
		}
	});
	const encaissement = { kind: 'settlement', journalEntryId: 42, entryNumber: 12, date: '2027-05-10' };
	const texte = (id: string) => screen.getByTestId(id).textContent?.replace(/\s+/g, ' ').trim();

	beforeEach(() => {
		reverseTodayMock.mockReset();
		toastMock.error.mockReset();
		vi.mocked(goto).mockClear();
	});

	// Mutation M-10b : lire `isVatTransitionEntry` — l'exercice clos masque ce motif-là.
	it.each([
		['exercice ouvert', 'VAT_TRANSITION_ENTRY'],
		['exercice clos', 'FISCAL_YEAR_CLOSED']
	])('%s : la date de la transition dans la fenêtre, pas de geste « exercice suivant » ni de motif', async (_n, motif) => {
		for (const annees of [[N, N1], [N]]) {
			listFiscalYearsMock.mockResolvedValue(annees);
			await renderWithYears(
				entry({
					modifiable: false,
					modificationBlockedBy: motif as JournalEntryDetailResponse['modificationBlockedBy'],
					vatTransitionDate: '2026-01-01'
				})
			);
			expect(screen.queryByTestId(BUTTON)).toBeNull();
			expect(screen.queryByTestId(REASON)).toBeNull();
			await fireEvent.click(screen.getByTestId('reverse-entry'));
			const corps = document.getElementById('reverse-confirm-desc')?.textContent;
			expect(corps).toContain("au 01.01.2026, date de l'écriture");
			expect(corps).not.toContain('date du jour');
			cleanup();
		}
	});

	// Mutation M-10 : confirmation envoyée dès le premier clic.
	it('l’avis garde la fenêtre ouverte ; le second clic confirme', async () => {
		listFiscalYearsMock.mockResolvedValue([N, N1]);
		reverseTodayMock.mockRejectedValueOnce(refus([encaissement])).mockResolvedValueOnce({ id: 98 });
		await renderWithYears(entry({ vatTransitionDate: '2027-01-01' }));
		await fireEvent.click(screen.getByTestId('reverse-entry'));
		await fireEvent.click(screen.getByTestId('reverse-entry-confirm'));
		await waitFor(() => expect(screen.getByTestId('reverse-settled-transition')).toBeTruthy());
		expect(reverseTodayMock).toHaveBeenNthCalledWith(1, 7);
		expect(toastMock.error).not.toHaveBeenCalled();
		expect(texte('reverse-settled-transition-notice')).toContain('la facture F-1 a été réglée');
		expect(texte('reverse-settled-transition-vat')).toBe(
			'TVA retirée du décompte par cette transition : 81.00 (2200 TVA due)'
		);
		expect(texte('reverse-settled-transition')).toContain('Période : du 01.01.2027 au 31.03.2027');
		expect(texte('reverse-settled-transition-since')).toBe('Encaissement du 10.05.2027, écriture n° 12');
		expect(screen.getByTestId('reverse-settled-transition-since').getAttribute('href')).toBe('/journal-entries/42');
		expect(texte('reverse-settled-transition-remedy')).toContain('en commençant par le plus récent');
		expect(texte('reverse-entry-confirm')).toBe('Contre-passer quand même');
		await fireEvent.click(screen.getByTestId('reverse-entry-confirm'));
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/journal-entries/98'));
		expect(reverseTodayMock).toHaveBeenNthCalledWith(2, 7, true);
	});

	it('avec un avoir, sans impôt ni période, reçu → convenu : les phrases propres ; Annuler efface l’avis', async () => {
		listFiscalYearsMock.mockResolvedValue([N, N1]);
		const avoir = { kind: 'credit_note', journalEntryId: 43, entryNumber: 13, date: '2027-06-10' };
		reverseTodayMock.mockRejectedValue(
			refus([avoir, encaissement], { period: null, vat: [], direction: 'received_to_agreed' })
		);
		await renderWithYears(entry({ vatTransitionDate: '2027-01-01' }));
		await fireEvent.click(screen.getByTestId('reverse-entry'));
		await fireEvent.click(screen.getByTestId('reverse-entry-confirm'));
		await waitFor(() => expect(screen.getByTestId('reverse-settled-transition')).toBeTruthy());
		expect(texte('reverse-settled-transition-no-vat')).toContain('que le montant hors TVA');
		expect(texte('reverse-settled-transition')).toContain('Date de la transition : 01.01.2027');
		expect(texte('reverse-settled-transition-remedy')).toBe(
			'Un avoir émis ne s\'annule pas : faites vérifier ce point avant de contre-passer.'
		);
		await fireEvent.click(screen.getByText('Annuler'));
		expect(screen.queryByTestId('reverse-entry-confirm')).toBeNull();
		await fireEvent.click(screen.getByTestId('reverse-entry'));
		expect(screen.queryByTestId('reverse-settled-transition')).toBeNull();
		// Rouverte, la fenêtre repart sans confirmation.
		await fireEvent.click(screen.getByTestId('reverse-entry-confirm'));
		await waitFor(() => expect(reverseTodayMock).toHaveBeenCalledTimes(2));
		expect(reverseTodayMock).toHaveBeenLastCalledWith(7);
	});

	it('reçu → convenu : la TVA est dite portée au décompte', async () => {
		listFiscalYearsMock.mockResolvedValue([N, N1]);
		reverseTodayMock.mockRejectedValueOnce(refus([encaissement], { direction: 'received_to_agreed' }));
		await renderWithYears(entry({ vatTransitionDate: '2027-01-01' }));
		await fireEvent.click(screen.getByTestId('reverse-entry'));
		await fireEvent.click(screen.getByTestId('reverse-entry-confirm'));
		await waitFor(() => expect(texte('reverse-settled-transition-vat')).toContain('TVA portée au décompte'));
	});
});

// Story 41-5 (#235) — les pièces justificatives sur la fiche.
describe('fiche d’écriture — pièces justificatives (41-5)', () => {
	const arriver = (suite: string) => (pageState.url = new URL(`http://localhost/journal-entries/7${suite}`));
	const finNavigation = (type: string) => {
		for (const fn of [...nav.after]) fn({ type });
	};
	let scroll: ReturnType<typeof vi.fn>;
	beforeEach(() => {
		scroll = vi.fn();
		HTMLElement.prototype.scrollIntoView = scroll as unknown as HTMLElement['scrollIntoView'];
	});
	afterEach(() => {
		arriver('');
		delete (HTMLElement.prototype as Partial<HTMLElement>).scrollIntoView;
	});

	it('exercice clos : joindre permis, effacer refusé avec la raison', async () => {
		await renderEntry(entry({ editPermission: sousExerciceClos() }));
		expect(screen.getByTestId('entry-pieces-attach')).toBeTruthy();
		expect(screen.queryByTestId('entry-pieces-attach-refused')).toBeNull();
		expect(screen.getByTestId('entry-pieces-delete-refused').textContent).toContain(
			'Une pièce jointe à cette écriture ne peut pas être effacée : ',
		);
	});

	it('écriture tenue par un objet, non modifiable, sans gel : le bouton est là (M14)', async () => {
		await renderEntry(
			entry({ modifiable: false, modificationBlockedBy: 'OWNED_BY_VAT_RETURN', editPermission: SANS_GEL }),
		);
		expect(screen.queryByTestId('edit-entry')).toBeNull();
		expect(screen.getByTestId('entry-pieces-attach')).toBeTruthy();
	});

	it('la confirmation de suppression de l’écriture parle des pièces, au conditionnel', async () => {
		await renderEntry(entry());
		await fireEvent.click(screen.getByTestId('delete-entry'));
		await waitFor(() => expect(screen.getByTestId('delete-entry-confirm')).toBeTruthy());
		expect(screen.getByTestId('delete-entry-pieces').textContent?.trim()).toBe(
			'Si des pièces y sont jointes, elles ne sont pas effacées : vous les retrouverez dans « Pièces à rattacher ».',
		);
		expect(screen.getByRole('dialog').getAttribute('aria-describedby')).toBe('delete-confirm-desc');
	});

	it('`#pieces` : le bloc vient à l’écran, une fois, même si la navigation finit avant la lecture (M19)', async () => {
		arriver('#pieces');
		let rendre: (e: JournalEntryDetailResponse) => void = () => {};
		getJournalEntryMock.mockReturnValue(new Promise((r) => (rendre = r)));
		render(Page);
		finNavigation('goto');
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).not.toHaveBeenCalled();
		rendre(entry());
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(1));
		expect((scroll.mock.contexts[0] as HTMLElement).id).toBe('pieces');
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).toHaveBeenCalledTimes(1);
	});

	it('un gel posé entre-temps : la fiche est relue, sans ramener le bloc à l’écran une seconde fois (M19)', async () => {
		arriver('#pieces');
		fetchEntryDocumentsMock.mockResolvedValueOnce([
			{ kind: 'entryDocument', id: 12, number: null, fileName: 'ticket.pdf' },
		]);
		await renderEntry(entry({ editPermission: SANS_GEL }));
		finNavigation('goto');
		await waitFor(() => expect(scroll).toHaveBeenCalledTimes(1));
		getJournalEntryMock.mockClear();
		getJournalEntryMock.mockResolvedValue(entry({ editPermission: sousExerciceClos() }));
		deleteEntryPieceMock.mockRejectedValueOnce({
			code: 'JOURNAL_ENTRY_DOCUMENT_FROZEN',
			status: 409,
			message: 'Exercice clos.',
		});
		await fireEvent.click(await screen.findByTestId('entry-pieces-delete-entryDocument-12'));
		await fireEvent.click(await screen.findByTestId('entry-piece-delete-confirm'));
		await waitFor(() => expect(getJournalEntryMock).toHaveBeenCalledTimes(1));
		await waitFor(() => expect(screen.getByTestId('entry-pieces-delete-refused')).toBeTruthy());
		expect(toastMock.error).toHaveBeenCalled();
		await new Promise((r) => setTimeout(r, 0));
		expect(scroll).toHaveBeenCalledTimes(1);
	});

	for (const [suite, type] of [
		['#pieces', 'popstate'],
		['', 'link'],
	]) {
		it(`« ${suite} » par ${type} : aucun défilement`, async () => {
			arriver(suite);
			await renderEntry(entry());
			finNavigation(type);
			await new Promise((r) => setTimeout(r, 0));
			expect(scroll).not.toHaveBeenCalled();
		});
	}
});


// Story 114-6 (#1778) — les en-têtes du tableau des lignes et leurs voisins à clé existante passent
// par le catalogue. `keysAsked` est un `Set` de module jamais vidé, et le formulaire d'édition demande
// les mêmes clés : le test le vide avant son rendu et reste en lecture (aucun clic sur `edit-entry`).
describe('fiche d’écriture — libellés traduits (114-6, #1778)', () => {
	it('les quatre en-têtes, les cinq voisins et la cellule « Total » demandent leur clé', async () => {
		const e = entry();
		e.lines[0].projectId = 3;
		keysAsked.clear();
		await renderEntry(e);
		await waitFor(() => expect(screen.getAllByRole('columnheader').length).toBe(5));
		for (const key of [
			'journal-entry-form-col-account',
			'journal-entry-form-col-project',
			'journal-entry-form-col-debit',
			'journal-entry-form-col-credit',
			'common-back',
			'common-loading',
			'journal-entries-col-date',
			'journal-entries-col-journal',
			'journal-entries-col-description',
			// #2224 : la ligne des sommes a sa clé propre.
			'journal-entry-detail-total-row'
		]) {
			expect(keysAsked.has(key), key).toBe(true);
		}
		// `journal-entries-col-total` vaut « Betrag » en de-CH : elle ne convient pas à la ligne des sommes.
		expect(keysAsked.has('journal-entries-col-total')).toBe(false);
		expect(screen.queryByTestId('journal-entry-fields')).toBeNull();
	});

	// #2231 — le titre, dans la page et dans l'onglet, et les deux refus de lecture.
	it('titre de la fiche et de l’onglet, à la lecture comme en modification : la clé, et le numéro sans séparateur', async () => {
		const { fetchCompanyCurrent } = await import('$lib/features/settings/settings.api');
		const { getInvoiceSettings } = await import('$lib/features/invoices/invoices.api');
		vi.mocked(fetchCompanyCurrent).mockResolvedValue({ company: { booksLockedThrough: null } } as never);
		vi.mocked(getInvoiceSettings).mockResolvedValue({ defaultVatRecoverableAccountId: null } as never);
		keysAsked.clear();
		await renderEntry(entry({ entryNumber: 12345 }));
		expect(keysAsked.has('journal-entry-detail-title')).toBe(true);
		expect(screen.getByRole('heading', { level: 1 }).textContent?.trim()).toBe('Écriture n° 12345');
		await waitFor(() => expect(document.title).toBe('Écriture n° 12345 — Kesh'));
		await fireEvent.click(screen.getByTestId('edit-entry'));
		await waitFor(() => expect(screen.queryByTestId('edit-entry')).toBeNull());
		expect(screen.getByRole('heading', { level: 1 }).textContent?.trim()).toBe('Écriture n° 12345');
	});

	it('identifiant invalide : la phrase et le titre demandent leur clé, rien n’est lu', async () => {
		keysAsked.clear();
		getJournalEntryMock.mockClear();
		pageState.params.id = 'abc';
		render(Page);
		await waitFor(() => expect(screen.getByText("Identifiant d'écriture invalide")).toBeTruthy());
		expect(keysAsked.has('journal-entry-detail-invalid-id')).toBe(true);
		expect(keysAsked.has('journal-entry-detail-title-unknown')).toBe(true);
		expect(document.title).toBe('Écriture — Kesh');
		expect(getJournalEntryMock).not.toHaveBeenCalled();
	});

	it('lecture en échec sans message du serveur : la phrase demande sa clé', async () => {
		keysAsked.clear();
		getJournalEntryMock.mockRejectedValue(new Error('réseau'));
		render(Page);
		await waitFor(() => expect(screen.getByText("Erreur de chargement de l'écriture")).toBeTruthy());
		expect(keysAsked.has('journal-entry-detail-load-error')).toBe(true);
	});
});

// #1848 — *Contre-passer* et *Supprimer* se confirment dans la fenêtre commune (`Dialog`).
describe('fiche d’écriture — les deux fenêtres de confirmation (#1848)', () => {
	const FENETRES = [
		{
			nom: 'Contre-passer',
			bouton: 'reverse-entry',
			confirmer: 'reverse-entry-confirm',
			titre: 'Contre-passer cette écriture ?'
		},
		{
			nom: 'Supprimer',
			bouton: 'delete-entry',
			confirmer: 'delete-entry-confirm',
			titre: "Supprimer l'écriture n° 12 ?"
		}
	];
	const fenetre = () => screen.queryByRole('dialog');

	async function ouvrir(f: (typeof FENETRES)[number]) {
		await renderEntry(entry());
		const bouton = screen.getByTestId(f.bouton);
		// `fireEvent.click` ne donne pas le focus : sans ce geste, il n'y aurait rien à rendre.
		bouton.focus();
		await fireEvent.click(bouton);
		// Le nom accessible de la fenêtre est son titre.
		const dialogue = await screen.findByRole('dialog', { name: f.titre });
		await waitFor(() => expect(dialogue.contains(document.activeElement)).toBe(true));
		return { bouton, dialogue };
	}

	/** Un clic sur le fond : `pointerdown` hors du contenu, jugé 10 ms plus tard (bits-ui). */
	async function cliquerACote() {
		const fond = document.querySelector('[data-slot="dialog-overlay"]') ?? document.body;
		await new Promise((r) => setTimeout(r, 20));
		await fireEvent.pointerDown(fond, { button: 0, pointerType: 'mouse', clientX: 400, clientY: 400 });
		await fireEvent.pointerUp(fond, { button: 0, pointerType: 'mouse', clientX: 400, clientY: 400 });
	}

	async function serveur() {
		const { deleteJournalEntry } = await import('$lib/features/journal-entries/journal-entries.api');
		return { effacer: vi.mocked(deleteJournalEntry), contrePasser: reverseTodayMock };
	}

	const FERMETURES: [string, (d: HTMLElement) => Promise<unknown>][] = [
		['Échap', (d) => fireEvent.keyDown(d, { key: 'Escape' })],
		['la croix', (d) => fireEvent.click(within(d).getByRole('button', { name: 'Fermer' }))],
		['un clic à côté', () => cliquerACote()]
	];

	for (const f of FENETRES) {
		it.each(FERMETURES)(`« ${f.nom} » : %s ferme sans rien envoyer, et le focus revient au bouton`, async (_n, fermer) => {
			const { effacer, contrePasser } = await serveur();
			effacer.mockClear();
			contrePasser.mockClear();
			const { bouton, dialogue } = await ouvrir(f);
			await fermer(dialogue);
			await waitFor(() => expect(fenetre()).toBeNull());
			await waitFor(() => expect(document.activeElement).toBe(bouton));
			expect(effacer).not.toHaveBeenCalled();
			expect(contrePasser).not.toHaveBeenCalled();
			// Rouverte : l'état dérivé a bien été remis.
			await fireEvent.click(bouton);
			expect(await screen.findByRole('dialog', { name: f.titre })).toBeTruthy();
		});

		// Mutation : retirer les deux `…Behavior` ou `showCloseButton`. Le témoin (hors envoi, chacun ferme) est
		// le cas précédent.
		it(`« ${f.nom} » pendant l'envoi : ni Échap ni un clic à côté ne ferment, et la croix n'est plus là`, async () => {
			const { effacer, contrePasser } = await serveur();
			let finir: () => void = () => {};
			const enVol = new Promise<void>((r) => (finir = r));
			effacer.mockReturnValueOnce(enVol as never);
			contrePasser.mockReturnValueOnce(enVol.then(() => ({ id: 99 })));
			const { dialogue } = await ouvrir(f);
			const confirmer = screen.getByTestId(f.confirmer) as HTMLButtonElement;
			await fireEvent.click(confirmer);
			await waitFor(() => expect(confirmer.disabled).toBe(true));
			expect(within(dialogue).queryByRole('button', { name: 'Fermer' })).toBeNull();
			await fireEvent.keyDown(dialogue, { key: 'Escape' });
			await cliquerACote();
			await new Promise((r) => setTimeout(r, 50));
			expect(fenetre()).toBe(dialogue);
			finir();
			await waitFor(() => expect(fenetre()).toBeNull());
			// Le simulacre rendu une seule fois l'a été ici, non dans un test suivant.
			expect(f.nom === 'Supprimer' ? effacer : contrePasser).toHaveBeenCalled();
			effacer.mockReset();
			contrePasser.mockReset();
		});
	}
});

// #2134 — la fiche lit elle aussi la société : sans l'avis, *Supprimer* manquait à une réévaluation sans que
// rien ne le dise.
describe('fiche d’écriture — réglages de la société non lus (#2134)', () => {
	const AVIS = 'journal-entry-company-load-error';
	const reevaluation = () =>
		entry({
			modifiable: false,
			modificationBlockedBy: 'ENTRY_IS_FX_REVALUATION',
			lines: [line({ id: 1 }), line({ id: 2, accountId: 11, debit: '0.00', credit: '100.00', lineOrder: 2 })]
		});

	async function societe() {
		const { fetchCompanyCurrent } = await import('$lib/features/settings/settings.api');
		const m = vi.mocked(fetchCompanyCurrent);
		m.mockReset();
		m.mockResolvedValue({ company: { booksLockedThrough: null } } as never);
		return m;
	}

	it('échec : l’avis, et la fiche reste ; Réessayer réussit : l’avis part, *Supprimer* paraît sur une réévaluation', async () => {
		const m = await societe();
		m.mockRejectedValueOnce(new Error('réseau'));
		await renderEntry(reevaluation());
		const avis = await screen.findByTestId(AVIS);
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('il ne peut pas dire si les livres sont verrouillés');
		expect(screen.getByTestId('journal-entry-line-account-1')).toBeTruthy();
		expect(screen.queryByTestId('delete-entry')).toBeNull();

		const lectures = getJournalEntryMock.mock.calls.length;
		await fireEvent.click(screen.getByTestId('journal-entry-company-retry'));
		expect(await screen.findByTestId('delete-entry')).toBeTruthy();
		expect(screen.queryByTestId(AVIS)).toBeNull();
		// Seule la société est relue.
		expect(getJournalEntryMock.mock.calls.length).toBe(lectures);
	});

	// Mutation : retirer la comparaison de `companySeq`.
	it('deux Réessayer : la réponse tardive du premier n’écrase pas celle du second', async () => {
		let echouer: (e: unknown) => void = () => {};
		const m = await societe();
		m.mockRejectedValueOnce(new Error('réseau')).mockReturnValueOnce(
			new Promise((_, rej) => (echouer = rej)) as never
		);
		await renderEntry(reevaluation());
		const reessayer = await screen.findByTestId('journal-entry-company-retry');
		await fireEvent.click(reessayer);
		await fireEvent.click(reessayer);
		await screen.findByTestId('delete-entry');
		echouer(new Error('tardif'));
		await new Promise((r) => setTimeout(r, 0));
		expect(screen.getByTestId('delete-entry')).toBeTruthy();
		expect(screen.queryByTestId(AVIS)).toBeNull();
	});

	// Revue P2 (L1) — la saisie suit la borne de la page : une seule lecture de référence.
	const VERROU = { company: { booksLockedThrough: '2026-01-31' } } as never;
	async function modifier() {
		const { getInvoiceSettings } = await import('$lib/features/invoices/invoices.api');
		vi.mocked(getInvoiceSettings).mockResolvedValue({ defaultVatRecoverableAccountId: null } as never);
		await fireEvent.click(screen.getByTestId('edit-entry'));
		await waitFor(() => expect(screen.queryByTestId('edit-entry')).toBeNull());
		return document.querySelector<HTMLInputElement>('input[type="date"]')!;
	}

	it('verrou lu par la fiche, lecture de *Modifier* en échec : l’avis, et la borne lue tient au champ de date', async () => {
		const m = await societe();
		m.mockResolvedValueOnce(VERROU);
		await renderEntry(entry());
		await waitFor(() => expect(m).toHaveBeenCalledTimes(1));
		await new Promise((r) => setTimeout(r, 0));
		m.mockRejectedValueOnce(new Error('réseau'));
		const date = await modifier();
		expect(m).toHaveBeenCalledTimes(2);
		expect(await screen.findByTestId(AVIS)).toBeTruthy();
		expect(date.min).toBe('2026-02-01');
	});

	it('les deux lectures en échec, puis Réessayer pendant la saisie : la borne arrive au champ, la saisie reste', async () => {
		const m = await societe();
		m.mockRejectedValueOnce(new Error('réseau')).mockRejectedValueOnce(new Error('réseau'));
		m.mockResolvedValue(VERROU);
		await renderEntry(entry());
		await screen.findByTestId(AVIS);
		const date = await modifier();
		expect(screen.getByTestId(AVIS)).toBeTruthy();
		expect(date.min).toBe('');
		const libelle = document.getElementById('entry-description') as HTMLInputElement;
		await fireEvent.input(libelle, { target: { value: 'Libellé en cours' } });

		await fireEvent.click(screen.getByTestId('journal-entry-company-retry'));
		await waitFor(() => expect(screen.queryByTestId(AVIS)).toBeNull());
		await waitFor(() => expect(date.min).toBe('2026-02-01'));
		expect((document.getElementById('entry-description') as HTMLInputElement).value).toBe('Libellé en cours');
	});

	it('témoin : la société lue, aucun avis', async () => {
		await societe();
		await renderEntry(reevaluation());
		await screen.findByTestId('delete-entry');
		expect(screen.queryByTestId(AVIS)).toBeNull();
	});
});
