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
import { render, screen, waitFor, fireEvent } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type { JournalEntryDetailResponse } from '$lib/features/journal-entries/journal-entries.types';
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
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback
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
const toastMock = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: toastMock }));

const getJournalEntryMock = vi.fn<() => Promise<JournalEntryDetailResponse>>();
const reverseNextYearMock = vi.fn<(id: number) => Promise<{ id: number }>>();
const reverseTodayMock = vi.fn<(id: number) => Promise<{ id: number }>>();
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	getJournalEntry: () => getJournalEntryMock(),
	deleteJournalEntry: vi.fn(),
	reverseJournalEntry: (id: number) => reverseTodayMock(id),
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
vi.mock('$lib/features/reports/reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('$lib/features/reports/reports.api')>();
	return { ...orig, getAccountSummary: summaryMock };
});
vi.mock('$lib/features/invoices/invoices.api', () => ({ getInvoiceSettings: vi.fn() }));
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
		...over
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
	await waitFor(() => expect(screen.getByText(`Écriture n°${e.entryNumber}`)).toBeTruthy());
	return r;
}

beforeEach(() => {
	fetchAccountsMock.mockResolvedValue([]);
	listFiscalYearsMock.mockResolvedValue([]);
	authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
});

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
				modificationBlockedLabel: null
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
				'La contre-passation de l’écriture n° 12 « Acompte » sera datée du 01.01.2027, dans l’exercice « Exercice 2027 ».'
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
	await waitFor(() => expect(screen.getByText('Écriture n°10')).toBeTruthy());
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
		await waitFor(() => expect(screen.getByText('Écriture n°12')).toBeTruthy());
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
		await waitFor(() => expect(screen.getByText('Écriture n°10')).toBeTruthy());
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
			expect(screen.queryByRole('status')).toBeNull();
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
		await waitFor(() => expect(screen.getByText('Écriture n°3')).toBeTruthy());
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
		await waitFor(() => expect(screen.getByText('Écriture n°3')).toBeTruthy());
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
		await waitFor(() => expect(screen.getByText('Écriture n°3')).toBeTruthy());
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
