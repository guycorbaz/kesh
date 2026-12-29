// Story 14-4 — tests Vitest pour la page « Soldes de départ ».
//
// Couvre AC-E/AC-H côté frontend :
// - grille visible SEULEMENT si `canEnter` (statut READY) ;
// - état verrouillé + message selon chacune des 4 `reason` ;
// - état de chargement puis échec du fetch statut → message `status-error` +
//   bouton Réessayer, PAS de grille (P3-BH3-2) ;
// - filtre de grille : comptes actifs + postables + Asset/Liability seulement ;
// - bouton Générer désactivé tant que non équilibré, actif une fois équilibré ;
// - submit appelle `generateOpeningBalances` avec les lignes non vides
//   uniquement ;
// - succès → rechargement du statut → état verrouillé in-place (P1-M2-BH) ;
// - Consultation (statut 403) → état d'erreur, pas de grille (403 backend =
//   filet, l'entrée de menu est masquée par le layout).
//
// Mocks (hoistés AVANT l'import du composant) : API opening-balances +
// accounts + i18n (fallback) + notify.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { OpeningBalancesStatus } from '$lib/features/opening-balances/opening-balances.types';

vi.mock('$app/environment', () => ({ browser: true }));

// i18nMsg renvoie le fallback (déterministe, couvre la copie fallback svelte),
// variables interpolées — les messages de la Story 25-7 nomment des comptes et
// des montants, que les tests vérifient.
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m: string, k: string) => String(args?.[k] ?? '')),
}));

const notifySuccessMock = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: (...args: unknown[]) => notifySuccessMock(...args),
	notifyError: vi.fn(),
}));

const getStatusMock = vi.fn<() => Promise<OpeningBalancesStatus>>();
const generateMock = vi.fn();
const completeMock = vi.fn();
vi.mock('$lib/features/opening-balances/opening-balances.api', () => ({
	getOpeningBalancesStatus: () => getStatusMock(),
	generateOpeningBalances: (req: unknown) => generateMock(req),
	completeOpeningBalances: (req: unknown) => completeMock(req),
}));

const fetchAccountsMock = vi.fn<() => Promise<AccountResponse[]>>();
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: () => fetchAccountsMock(),
}));

// Story 37-3b (AC-1) — exercices (genre d'ouverture) et cours de la société.
const listFiscalYearsMock = vi.fn<() => Promise<unknown[]>>(() =>
	Promise.resolve([{ id: 12, startDate: '2026-01-01', openingRateKind: 'day' }]),
);
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: () => listFiscalYearsMock(),
}));
const lookupRateMock = vi.fn();
const fetchRatesMock = vi.fn();
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	lookupRate: (...a: unknown[]) => lookupRateMock(...a),
	fetchRates: (...a: unknown[]) => fetchRatesMock(...a),
}));

import Page from './+page.svelte';

// `window.confirm` est espionné par certains tests : le restaurer après chacun,
// pour qu'un test futur qui l'appellerait sans le simuler ne l'hérite pas
// (revue de code P3, F-7).
afterEach(() => {
	if (vi.isMockFunction(window.confirm)) vi.mocked(window.confirm).mockRestore();
});

function acc(overrides: Partial<AccountResponse>): AccountResponse {
	return {
		id: 1,
		companyId: 1,
		number: '1000',
		name: 'Banque',
		accountType: 'Asset',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...overrides,
	};
}

const ASSET = acc({ id: 1, number: '1000', name: 'Banque', accountType: 'Asset' });
const RETAINED = acc({
	id: 2,
	number: '2970',
	name: 'Report à nouveau',
	accountType: 'Liability',
	role: 'RetainedEarnings',
});
const LIABILITY = acc({ id: 6, number: '2000', name: 'Dettes', accountType: 'Liability' });
const REVENUE = acc({ id: 3, number: '3000', name: 'Ventes', accountType: 'Revenue' });
const NON_POSTABLE = acc({
	id: 4,
	number: '2979',
	name: 'Résultat',
	accountType: 'Liability',
	postable: false,
});
const ARCHIVED = acc({ id: 5, number: '1090', name: 'Ancien', accountType: 'Asset', active: false });

/**
 * Champs du mode « compléter » (Story 25-7) pour les statuts qui ne
 * l'exercent pas. `NO_ENTRIES` est la raison d'une société vierge.
 */
const NO_COMPLEMENT = {
	canComplete: false,
	completeReason: 'NO_ENTRIES',
	completableAccounts: [],
	complementDate: null,
	complementDateKind: null,
	complementFiscalYear: null,
	retainedEarningsAccount: null,
} as const satisfies Partial<OpeningBalancesStatus>;

function readyStatus(): OpeningBalancesStatus {
	return {
		fiscalYear: { id: 12, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Open' },
		canEnter: true,
		reason: 'READY',
	...NO_COMPLEMENT,
	};
}

beforeEach(() => {
	getStatusMock.mockReset();
	generateMock.mockReset();
	completeMock.mockReset();
	fetchAccountsMock.mockReset();
	notifySuccessMock.mockReset();
	fetchAccountsMock.mockResolvedValue([
		ASSET,
		RETAINED,
		LIABILITY,
		REVENUE,
		NON_POSTABLE,
		ARCHIVED,
	]);
});

describe('états chargement / erreur (P3-BH3-2)', () => {
	it('affiche le chargement tant que le statut est en vol, sans grille', async () => {
		// Promesse jamais résolue pendant le test.
		getStatusMock.mockReturnValue(new Promise(() => {}));
		fetchAccountsMock.mockReturnValue(new Promise(() => {}));

		render(Page);

		expect(await screen.findByTestId('opening-balances-loading')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('échec du fetch statut → message status-error + Réessayer, PAS de grille', async () => {
		getStatusMock.mockRejectedValue({ code: 'NETWORK_ERROR', message: 'boom' });

		render(Page);

		expect(await screen.findByTestId('opening-balances-status-error')).toBeTruthy();
		expect(screen.getByTestId('opening-balances-retry')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('Réessayer relance le chargement et affiche la grille en cas de succès', async () => {
		getStatusMock.mockRejectedValueOnce({ code: 'NETWORK_ERROR', message: 'boom' });
		getStatusMock.mockResolvedValue(readyStatus());

		render(Page);

		const retry = await screen.findByTestId('opening-balances-retry');
		await fireEvent.click(retry);

		expect(await screen.findByTestId('opening-balances-grid')).toBeTruthy();
	});

	it('double-clic sur Réessayer → UN SEUL load() (bouton désactivé pendant le chargement, Pass 3 ECH3-1)', async () => {
		// Mount : échec immédiat → écran d'erreur avec Réessayer.
		getStatusMock.mockRejectedValueOnce({ code: 'NETWORK_ERROR', message: 'boom', status: 0 });
		getStatusMock.mockResolvedValue(readyStatus());

		render(Page);
		const retry = await screen.findByTestId('opening-balances-retry');
		// Double-clic rapide (pas d'await entre les deux) : `loading = true` est
		// posé synchroniquement par le 1er load() et Svelte 5 flushe le
		// re-render AVANT le 2e clic — la branche d'erreur (et son bouton) est
		// DÉMONTÉE, le 2e clic tombe dans le vide (Pass 4 BH4-LOW : c'est le
		// démontage qui protège, pas un attribut disabled). La course
		// last-writer-wins est fermée à la source ; le jeton `loadGen` du
		// composant reste la défense en profondeur.
		fireEvent.click(retry);
		fireEvent.click(retry);

		expect(await screen.findByTestId('opening-balances-grid')).toBeTruthy();
		// mount (échec) + UN retry — pas deux.
		expect(getStatusMock).toHaveBeenCalledTimes(2);
		expect(screen.queryByTestId('opening-balances-status-error')).toBeNull();
	});

	it('Consultation (403 backend) → état erreur, pas de grille', async () => {
		getStatusMock.mockRejectedValue({ code: 'FORBIDDEN', message: 'Accès refusé' });

		render(Page);

		expect(await screen.findByTestId('opening-balances-status-error')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
		expect(screen.queryByTestId('opening-balances-generate')).toBeNull();
	});
});

describe('état verrouillé — les 4 reasons (D6)', () => {
	it('NO_FISCAL_YEAR → verrou avec message, pas de grille', async () => {
		getStatusMock.mockResolvedValue({ fiscalYear: null, canEnter: false, reason: 'NO_FISCAL_YEAR', ...NO_COMPLEMENT });

		render(Page);

		const locked = await screen.findByTestId('opening-balances-locked');
		expect(locked.getAttribute('data-reason')).toBe('NO_FISCAL_YEAR');
		expect(locked.textContent).toContain('Aucun exercice comptable');
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('FIRST_YEAR_CLOSED → verrou avec message, pas de grille', async () => {
		getStatusMock.mockResolvedValue({
			fiscalYear: { id: 12, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Closed' },
			canEnter: false,
			reason: 'FIRST_YEAR_CLOSED',
		...NO_COMPLEMENT,
		});

		render(Page);

		const locked = await screen.findByTestId('opening-balances-locked');
		expect(locked.getAttribute('data-reason')).toBe('FIRST_YEAR_CLOSED');
		expect(locked.textContent).toContain('clôturé');
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('ALREADY_HAS_ENTRIES → verrou + liens journal et bilan', async () => {
		getStatusMock.mockResolvedValue({
			fiscalYear: { id: 12, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Open' },
			canEnter: false,
			reason: 'ALREADY_HAS_ENTRIES',
		...NO_COMPLEMENT,
		});

		render(Page);

		const locked = await screen.findByTestId('opening-balances-locked');
		expect(locked.getAttribute('data-reason')).toBe('ALREADY_HAS_ENTRIES');
		expect(screen.getByTestId('opening-balances-goto-journal')).toBeTruthy();
		expect(screen.getByTestId('opening-balances-goto-balance-sheet')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('READY → grille visible, pas de verrou', async () => {
		getStatusMock.mockResolvedValue(readyStatus());

		render(Page);

		expect(await screen.findByTestId('opening-balances-grid')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-locked')).toBeNull();
	});
});

describe('grille — filtre des comptes (D4)', () => {
	it('liste seulement les comptes actifs + postables de type Asset/Liability', async () => {
		getStatusMock.mockResolvedValue(readyStatus());

		render(Page);

		await screen.findByTestId('opening-balances-grid');
		expect(screen.getByTestId('opening-balances-row-1000')).toBeTruthy();
		expect(screen.getByTestId('opening-balances-row-2970')).toBeTruthy();
		// Revenue exclu (fausserait le P&L), non-postable exclu, archivé exclu.
		expect(screen.queryByTestId('opening-balances-row-3000')).toBeNull();
		expect(screen.queryByTestId('opening-balances-row-2979')).toBeNull();
		expect(screen.queryByTestId('opening-balances-row-1090')).toBeNull();
	});

	it('0 compte éligible → message empty-grid explicite, pas de table ni de bouton (Pass 1 ECH-LOW)', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		// Plan atypique : seulement des comptes inéligibles (Revenue, non-postable, archivé).
		fetchAccountsMock.mockResolvedValue([REVENUE, NON_POSTABLE, ARCHIVED]);

		render(Page);

		expect(await screen.findByTestId('opening-balances-empty-grid')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
		expect(screen.queryByTestId('opening-balances-generate')).toBeNull();
	});

	it('affiche le badge de rôle quand le compte en a un', async () => {
		getStatusMock.mockResolvedValue(readyStatus());

		render(Page);

		await screen.findByTestId('opening-balances-grid');
		expect(screen.getByTestId('opening-balances-row-2970-role-badge')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-row-1000-role-badge')).toBeNull();
	});
});

describe('équilibre et génération (D3)', () => {
	async function renderReadyGrid() {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
	}

	it('bouton Générer désactivé tant que non équilibré', async () => {
		await renderReadyGrid();

		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		expect(btn.disabled).toBe(true);

		// Saisie déséquilibrée : débit seul.
		await fireEvent.input(screen.getByTestId('opening-balances-debit-1000'), {
			target: { value: '100' },
		});
		expect((screen.getByTestId('opening-balances-generate') as HTMLButtonElement).disabled).toBe(
			true
		);
	});

	it('bouton actif une fois équilibré, submit envoie SEULEMENT les lignes non vides', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();

		await fireEvent.input(screen.getByTestId('opening-balances-debit-1000'), {
			target: { value: '100' },
		});
		await fireEvent.input(screen.getByTestId('opening-balances-credit-2970'), {
			target: { value: '100' },
		});

		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));

		await fireEvent.click(btn);

		await waitFor(() => expect(generateMock).toHaveBeenCalledTimes(1));
		expect(generateMock).toHaveBeenCalledWith({
			lines: [
				{ accountId: 1, debit: '100', credit: '0' },
				{ accountId: 2, debit: '0', credit: '100' },
			],
		});
	});

	it('une ligne « 0 » explicite est traitée comme vide : non envoyée au POST (Pass 2 ECH2-2)', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();

		await fireEvent.input(screen.getByTestId('opening-balances-debit-1000'), {
			target: { value: '100' },
		});
		await fireEvent.input(screen.getByTestId('opening-balances-credit-2970'), {
			target: { value: '100' },
		});
		// « 0 » tapé explicitement dans une ligne inutilisée — le serveur
		// rejetterait cette ligne (EntryLineDebitCreditExclusive) si envoyée.
		await fireEvent.input(screen.getByTestId('opening-balances-debit-2000'), {
			target: { value: '0' },
		});

		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);

		await waitFor(() => expect(generateMock).toHaveBeenCalledTimes(1));
		// SEULES les 2 lignes à montant > 0 partent — la ligne « 0 » est filtrée.
		expect(generateMock).toHaveBeenCalledWith({
			lines: [
				{ accountId: 1, debit: '100', credit: '0' },
				{ accountId: 2, debit: '0', credit: '100' },
			],
		});
	});

	it('saisir un débit vide le crédit de la même ligne (exclusivité)', async () => {
		await renderReadyGrid();

		const debit = screen.getByTestId('opening-balances-debit-1000') as HTMLInputElement;
		const credit = screen.getByTestId('opening-balances-credit-1000') as HTMLInputElement;

		await fireEvent.input(credit, { target: { value: '50' } });
		await fireEvent.input(debit, { target: { value: '100' } });

		await waitFor(() => expect(credit.value).toBe(''));
		expect(debit.value).toBe('100');
	});

	it('succès → toast + rechargement statut → verrou ALREADY_HAS_ENTRIES in-place (P1-M2-BH)', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		getStatusMock.mockResolvedValueOnce(readyStatus());
		getStatusMock.mockResolvedValue({
			fiscalYear: { id: 12, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Open' },
			canEnter: false,
			reason: 'ALREADY_HAS_ENTRIES',
		...NO_COMPLEMENT,
		});

		render(Page);
		await screen.findByTestId('opening-balances-grid');

		await fireEvent.input(screen.getByTestId('opening-balances-debit-1000'), {
			target: { value: '100' },
		});
		await fireEvent.input(screen.getByTestId('opening-balances-credit-2970'), {
			target: { value: '100' },
		});
		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);

		// Verrou in-place : pas de redirection, liens bilan + journal proposés.
		const locked = await screen.findByTestId('opening-balances-locked');
		expect(locked.getAttribute('data-reason')).toBe('ALREADY_HAS_ENTRIES');
		expect(notifySuccessMock).toHaveBeenCalledTimes(1);
		expect(screen.getByTestId('opening-balances-goto-balance-sheet')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('échec 409 (course perdue) → rechargement du statut → verrou in-place (Pass 3 BH3-LOW)', async () => {
		generateMock.mockRejectedValue({
			code: 'ILLEGAL_STATE_TRANSITION',
			message: 'La société contient déjà des écritures.',
			status: 409,
		});
		getStatusMock.mockResolvedValueOnce(readyStatus());
		getStatusMock.mockResolvedValue({
			fiscalYear: { id: 12, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Open' },
			canEnter: false,
			reason: 'ALREADY_HAS_ENTRIES',
		...NO_COMPLEMENT,
		});

		render(Page);
		await screen.findByTestId('opening-balances-grid');

		await fireEvent.input(screen.getByTestId('opening-balances-debit-1000'), {
			target: { value: '100' },
		});
		await fireEvent.input(screen.getByTestId('opening-balances-credit-2970'), {
			target: { value: '100' },
		});
		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);

		// L'écran se verrouille in-place comme le chemin succès — la grille ne
		// reste pas active à rejouer un POST voué au même 409.
		const locked = await screen.findByTestId('opening-balances-locked');
		expect(locked.getAttribute('data-reason')).toBe('ALREADY_HAS_ENTRIES');
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
	});

	it('échec serveur → err.message affiché inline tel quel (AC-E)', async () => {
		generateMock.mockRejectedValue({
			code: 'ILLEGAL_STATE_TRANSITION',
			message: 'La société contient déjà des écritures.',
			status: 409,
		});
		await renderReadyGrid();

		await fireEvent.input(screen.getByTestId('opening-balances-debit-1000'), {
			target: { value: '100' },
		});
		await fireEvent.input(screen.getByTestId('opening-balances-credit-2970'), {
			target: { value: '100' },
		});
		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);

		const err = await screen.findByTestId('opening-balances-submit-error');
		expect(err.textContent).toContain('La société contient déjà des écritures.');
	});
});

// ---------------------------------------------------------------------------
// Story 25-7 (#445) — avertissement, totaux, complément
// ---------------------------------------------------------------------------

async function type(testId: string, value: string) {
	await fireEvent.input(screen.getByTestId(testId), { target: { value } });
}

describe('AC 1 — avertissement du report à-nouveau', () => {
	it('saisie équilibrée sans rien sur 2970 → avertissement NO_AMOUNT qui nomme le compte, Générer reste actif', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');

		await type('opening-balances-debit-1000', '100');
		await type('opening-balances-credit-2000', '100');

		const warning = await screen.findByTestId('opening-balances-no-retained-earnings');
		expect(warning.getAttribute('data-kind')).toBe('NO_AMOUNT');
		expect(warning.textContent).toContain('2970');
		const btn = screen.getByTestId('opening-balances-generate') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
	});

	it('montant porté sur 2970 → pas d’avertissement', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');

		await type('opening-balances-debit-1000', '100');
		await type('opening-balances-credit-2970', '100');

		await waitFor(() =>
			expect(
				(screen.getByTestId('opening-balances-generate') as HTMLButtonElement).disabled
			).toBe(false)
		);
		expect(screen.queryByTestId('opening-balances-no-retained-earnings')).toBeNull();
	});

	it('saisie non équilibrée → pas d’avertissement', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await type('opening-balances-debit-1000', '100');
		expect(screen.queryByTestId('opening-balances-no-retained-earnings')).toBeNull();
	});

	it('aucun compte ne porte le rôle → variante NO_ROLE', async () => {
		fetchAccountsMock.mockResolvedValue([ASSET, LIABILITY]);
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await type('opening-balances-debit-1000', '100');
		await type('opening-balances-credit-2000', '100');
		const warning = await screen.findByTestId('opening-balances-no-retained-earnings');
		expect(warning.getAttribute('data-kind')).toBe('NO_ROLE');
	});

	it('compte de report non imputable → variante NOT_POSTABLE', async () => {
		fetchAccountsMock.mockResolvedValue([ASSET, LIABILITY, { ...RETAINED, postable: false }]);
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		expect(screen.queryByTestId('opening-balances-debit-2970')).toBeNull();
		await type('opening-balances-debit-1000', '100');
		await type('opening-balances-credit-2000', '100');
		const warning = await screen.findByTestId('opening-balances-no-retained-earnings');
		expect(warning.getAttribute('data-kind')).toBe('NOT_POSTABLE');
		expect(warning.textContent).toContain('2970');
	});
});

describe('AC 2 — totaux actif / passif et montant à porter', () => {
	it('montant à porter = actifs − passifs, au crédit du report', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');

		await type('opening-balances-debit-1000', '1000');
		await type('opening-balances-credit-2000', '600');

		expect(screen.getByTestId('opening-balances-total-assets').textContent).toBe('1’000.00');
		expect(screen.getByTestId('opening-balances-total-liabilities').textContent).toBe('600.00');
		const carry = screen.getByTestId('opening-balances-amount-to-carry');
		expect(carry.getAttribute('data-side')).toBe('credit');
		expect(carry.textContent).toContain('400.00');

		await type('opening-balances-credit-2970', '400');
		expect(screen.getByTestId('opening-balances-retained-entered').textContent).toBe('400.00');
		expect(screen.getByTestId('opening-balances-remaining-gap').textContent).toBe('0.00');
	});

	it('épingle la limite : équilibrée sans report, le montant à porter vaut 0', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await type('opening-balances-debit-1000', '1000');
		await type('opening-balances-credit-2000', '1000');
		const carry = screen.getByTestId('opening-balances-amount-to-carry');
		expect(carry.getAttribute('data-side')).toBe('none');
		expect(carry.textContent).toContain('0.00');
	});
});

function completableStatus(overrides: Partial<OpeningBalancesStatus> = {}): OpeningBalancesStatus {
	return {
		fiscalYear: { id: 12, name: 'Exercice 2026', startDate: '2026-01-01', status: 'Open' },
		canEnter: false,
		reason: 'ALREADY_HAS_ENTRIES',
		canComplete: true,
		completeReason: 'READY',
		completableAccounts: [
			{ id: 7, number: '1100', name: 'Poste', accountType: 'Asset' },
			{ id: 6, number: '2000', name: 'Dettes', accountType: 'Liability' },
		],
		complementDate: '2026-01-01',
		complementDateKind: 'OPENING_DAY',
		complementFiscalYear: { id: 12, name: 'Exercice 2026' },
		retainedEarningsAccount: { id: 2, number: '2970', name: 'Report à nouveau' },
		...overrides,
	};
}

describe('AC 6 — le mode « compléter »', () => {
	it('sous ALREADY_HAS_ENTRIES : le bandeau reste, la grille de complément ne liste que les comptes du status', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		expect(screen.getByTestId('opening-balances-locked').getAttribute('data-reason')).toBe(
			'ALREADY_HAS_ENTRIES'
		);
		expect(screen.getByTestId('opening-balances-complete-debit-1100')).toBeTruthy();
		expect(screen.getByTestId('opening-balances-complete-credit-2000')).toBeTruthy();
		// 1000 (mouvementé) n'est pas proposé ; la grille d'ouverture est absente.
		expect(screen.queryByTestId('opening-balances-complete-debit-1000')).toBeNull();
		expect(screen.queryByTestId('opening-balances-grid')).toBeNull();
		expect(screen.queryByTestId('opening-balances-debit-1100')).toBeNull();
	});

	it('contrepartie en direct : actif → crédit du report, passif → débit, équilibre → aucune', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		const cp = () => screen.getByTestId('opening-balances-complete-counterpart');

		await type('opening-balances-complete-debit-1100', '250');
		await waitFor(() => expect(cp().getAttribute('data-side')).toBe('credit'));
		expect(cp().textContent).toContain('250.00');
		expect(cp().textContent).toContain('2970');

		await type('opening-balances-complete-credit-2000', '300');
		await waitFor(() => expect(cp().getAttribute('data-side')).toBe('debit'));
		expect(cp().textContent).toContain('50.00');

		await type('opening-balances-complete-credit-2000', '250');
		await waitFor(() => expect(cp().getAttribute('data-side')).toBe('none'));
		expect(cp().textContent).toContain('aucune contrepartie');
	});

	it('Compléter envoie les seules lignes saisies, puis recharge le status', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockResolvedValue({ id: 9 });
		getStatusMock.mockResolvedValueOnce(completableStatus());
		getStatusMock.mockResolvedValue(
			completableStatus({
				completableAccounts: [{ id: 6, number: '2000', name: 'Dettes', accountType: 'Liability' }],
			})
		);
		render(Page);
		await screen.findByTestId('opening-balances-complete');

		await type('opening-balances-complete-debit-1100', '250,5');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);

		await waitFor(() =>
			expect(completeMock).toHaveBeenCalledWith({
				lines: [{ accountId: 7, debit: '250.5', credit: '0' }],
			})
		);
		await waitFor(() =>
			expect(screen.queryByTestId('opening-balances-complete-debit-1100')).toBeNull()
		);
		expect(notifySuccessMock).toHaveBeenCalledTimes(1);
	});

	it('Compléter désactivé tant que rien n’est saisi', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		expect((screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('canComplete faux → texte qui dit pourquoi, avec la raison', async () => {
		getStatusMock.mockResolvedValue(
			completableStatus({ canComplete: false, completeReason: 'NO_COMPLETABLE_ACCOUNT', completableAccounts: [] })
		);
		render(Page);
		const unavailable = await screen.findByTestId('opening-balances-complete-unavailable');
		expect(unavailable.getAttribute('data-reason')).toBe('NO_COMPLETABLE_ACCOUNT');
		expect(unavailable.textContent).toContain('aucun compte à compléter');
		expect(screen.queryByTestId('opening-balances-complete')).toBeNull();
	});

	it('sous NO_FISCAL_YEAR / FIRST_YEAR_CLOSED : aucune section de complément', async () => {
		getStatusMock.mockResolvedValue({ fiscalYear: null, canEnter: false, reason: 'NO_FISCAL_YEAR', ...NO_COMPLEMENT });
		render(Page);
		await screen.findByTestId('opening-balances-locked');
		expect(screen.queryByTestId('opening-balances-complete')).toBeNull();
		expect(screen.queryByTestId('opening-balances-complete-unavailable')).toBeNull();
	});

	// Story 120-8 (#1326) — la variante par défaut, l'autre face de `TODAY`.
	it('premier jour de l’ouverture : variante OPENING_DAY', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		const date = await screen.findByTestId('opening-balances-complete-date');
		expect(date.getAttribute('data-kind')).toBe('OPENING_DAY');
		expect(date.textContent).toContain('faisait partie de l’ouverture');
		expect(date.textContent).toContain('01.01.2026');
	});

	it('date du jour (régularisation) : variante TODAY', async () => {
		getStatusMock.mockResolvedValue(
			completableStatus({ complementDate: '2026-10-06', complementDateKind: 'TODAY' })
		);
		render(Page);
		const date = await screen.findByTestId('opening-balances-complete-date');
		expect(date.getAttribute('data-kind')).toBe('TODAY');
		expect(date.textContent).toContain('régularisation');
		expect(date.textContent).toContain('06.10.2026');
	});

	it('confirmation refusée → aucun envoi', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(false);
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '10');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		expect(completeMock).not.toHaveBeenCalled();
	});

	it('refus serveur → message affiché ET status rechargé (la liste périmée disparaît)', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockRejectedValue({
			code: 'OPENING_COMPLEMENT_ACCOUNT_MOVED',
			message: 'Le compte 1100 a déjà des mouvements.',
			status: 409,
		});
		getStatusMock.mockResolvedValueOnce(completableStatus());
		getStatusMock.mockResolvedValue(
			completableStatus({
				completableAccounts: [{ id: 6, number: '2000', name: 'Dettes', accountType: 'Liability' }],
			})
		);
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '10');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);

		const err = await screen.findByTestId('opening-balances-complete-error');
		expect(err.textContent).toContain('1100 a déjà des mouvements');
		await waitFor(() =>
			expect(screen.queryByTestId('opening-balances-complete-debit-1100')).toBeNull()
		);
		expect(getStatusMock).toHaveBeenCalledTimes(2);
		expect(screen.getByTestId('opening-balances-complete-error')).toBeTruthy();
	});

	it('refus de FORME → ni rechargement ni saisie perdue', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockRejectedValue({
			code: 'OPENING_COMPLEMENT_INVALID_AMOUNT',
			message: 'Montant invalide.',
			status: 400,
		});
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '10');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		await screen.findByTestId('opening-balances-complete-error');
		expect(getStatusMock).toHaveBeenCalledTimes(1);
		expect(
			(screen.getByTestId('opening-balances-complete-debit-1100') as HTMLInputElement).value
		).toBe('10');
	});

	it('refus métier → la saisie des comptes encore proposés est conservée', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockRejectedValue({
			code: 'OPENING_COMPLEMENT_ACCOUNT_MOVED',
			message: 'Le compte 1100 a déjà des mouvements.',
			status: 409,
		});
		getStatusMock.mockResolvedValueOnce(completableStatus());
		getStatusMock.mockResolvedValue(
			completableStatus({
				completableAccounts: [{ id: 6, number: '2000', name: 'Dettes', accountType: 'Liability' }],
			})
		);
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '10');
		await type('opening-balances-complete-credit-2000', '25');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		await waitFor(() =>
			expect(screen.queryByTestId('opening-balances-complete-debit-1100')).toBeNull()
		);
		expect(
			(screen.getByTestId('opening-balances-complete-credit-2000') as HTMLInputElement).value
		).toBe('25');
	});

	it('complément qui vide la liste → texte NO_COMPLETABLE_ACCOUNT', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockResolvedValue({ id: 9 });
		getStatusMock.mockResolvedValueOnce(
			completableStatus({
				completableAccounts: [{ id: 7, number: '1100', name: 'Poste', accountType: 'Asset' }],
			})
		);
		getStatusMock.mockResolvedValue(
			completableStatus({ canComplete: false, completeReason: 'NO_COMPLETABLE_ACCOUNT', completableAccounts: [] })
		);
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '10');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		const unavailable = await screen.findByTestId('opening-balances-complete-unavailable');
		expect(unavailable.getAttribute('data-reason')).toBe('NO_COMPLETABLE_ACCOUNT');
	});

	it('les comptes ne se chargent pas → le complément reste disponible', async () => {
		fetchAccountsMock.mockRejectedValue({ code: 'NETWORK_ERROR', message: 'boom' });
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		expect(await screen.findByTestId('opening-balances-complete')).toBeTruthy();
		expect(screen.queryByTestId('opening-balances-status-error')).toBeNull();
	});

	it('grille de génération : les champs portent eux aussi un nom accessible', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		expect(screen.getByLabelText('Débit du compte 1000 « Banque »')).toBeTruthy();
		expect(screen.getByLabelText('Crédit du compte 2970 « Report à nouveau »')).toBeTruthy();
	});

	it('un rechargement qui échoue ne perd pas la saisie', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockRejectedValue({
			code: 'OPENING_COMPLEMENT_ACCOUNT_MOVED',
			message: 'Le compte 1100 a déjà des mouvements.',
			status: 409,
		});
		getStatusMock.mockResolvedValueOnce(completableStatus());
		getStatusMock.mockRejectedValueOnce({ code: 'NETWORK_ERROR', message: 'boom' });
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-credit-2000', '25');
		await type('opening-balances-complete-debit-1100', '10');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		await fireEvent.click(await screen.findByTestId('opening-balances-retry'));
		await screen.findByTestId('opening-balances-complete');
		expect(
			(screen.getByTestId('opening-balances-complete-credit-2000') as HTMLInputElement).value
		).toBe('25');
	});

	it('la confirmation nomme la date de l’écriture', async () => {
		const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false);
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '10');
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		expect(confirm.mock.calls[0][0]).toContain('01.01.2026');
	});

	it('chaque champ de montant porte un nom accessible', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		expect(
			screen.getByTestId('opening-balances-complete-debit-1100').getAttribute('aria-label')
		).toBe('Débit du compte 1100 « Poste »');
		expect(screen.getByLabelText('Crédit du compte 2000 « Dettes »')).toBeTruthy();
	});

	it('montant invalide → Compléter désactivé', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '12.345678');
		expect((screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement).disabled).toBe(
			true
		);
	});

	it('une contrepartie à quatre décimales s’affiche exacte', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '0.0040');
		await waitFor(() =>
			expect(screen.getByTestId('opening-balances-complete-counterpart').textContent).toContain(
				'0.0040'
			)
		);
	});

	it('le bandeau ne propose plus de supprimer toutes les écritures', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		const locked = await screen.findByTestId('opening-balances-locked');
		expect(locked.textContent).not.toContain('supprimez');
		expect(locked.textContent).toContain('ci-dessous');
	});
});

// ---------------------------------------------------------------------------
// Story 37-3b (AC-1) — soldes d'ouverture en devise
// ---------------------------------------------------------------------------

describe('37-3b — soldes en devise (AC-1)', () => {
	const USD = acc({ id: 20, number: '1022', name: 'Banque USD', accountType: 'Asset', currency: 'USD' });
	const lookupOk = (rate: string, source = 'afc') => (currency: string, date: string, kind: string) =>
		Promise.resolve({
			currency,
			kind,
			rateDate: date,
			effectiveRate: rate,
			source,
			publishedRate: null,
			publishedUnit: null,
			sourceDate: null,
		});
	const val = (id: string) => (screen.getByTestId(id) as HTMLInputElement).value;

	beforeEach(() => {
		lookupRateMock.mockReset();
		listFiscalYearsMock.mockReset();
		listFiscalYearsMock.mockResolvedValue([{ id: 12, startDate: '2026-01-01', openingRateKind: 'day' }]);
		fetchAccountsMock.mockResolvedValue([ASSET, RETAINED, LIABILITY, USD]);
	});

	it('genre day : cours journalier de la veille proposé, provenance affichée, corps manual avec la devise', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		generateMock.mockResolvedValue({});
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.8846'));
		expect(lookupRateMock).toHaveBeenCalledWith('USD', '2025-12-31', 'day');
		expect(screen.getByTestId('opening-balances-fx-provenance-1022').textContent).toContain(
			'proposé : cours journalier du 31.12.2025',
		);
		await type('opening-balances-fx-debit-1022', '100');
		expect(val('opening-balances-fx-chf-1022')).toBe('88.46');
		await type('opening-balances-credit-2000', '88.46');
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		await waitFor(() => expect(generateMock).toHaveBeenCalled());
		const lines = generateMock.mock.calls[0][0].lines;
		expect(lines).toContainEqual({
			accountId: 20,
			debit: '88.46',
			credit: '0',
			foreign: { currency: 'USD', amount: '100', rate: '0.8846', rateSource: 'manual' },
		});
	});

	it('genre month : cours mensuel du dernier mois de l’exercice précédent ; cours saisi (ecb) affiché tel', async () => {
		listFiscalYearsMock.mockResolvedValue([{ id: 12, startDate: '2026-01-01', openingRateKind: 'month' }]);
		lookupRateMock.mockImplementation(lookupOk('0.88', 'ecb'));
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.88'));
		expect(lookupRateMock).toHaveBeenCalledWith('USD', '2025-12-01', 'month');
		expect(screen.getByTestId('opening-balances-fx-provenance-1022').textContent).toContain('cours saisi (ecb)');
	});

	it('montant en devise sans cours : ligne jamais retirée, bouton désactivé, aucun appel', async () => {
		lookupRateMock.mockRejectedValue({ code: 'X', status: 500, message: '' });
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await type('opening-balances-fx-debit-1022', '100');
		await type('opening-balances-debit-1000', '10');
		await type('opening-balances-credit-2000', '10');
		expect((screen.getByTestId('opening-balances-generate') as HTMLButtonElement).disabled).toBe(true);
		expect(screen.getByTestId('opening-balances-fx-incomplete')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		expect(generateMock).not.toHaveBeenCalled();
	});

	// Intégration de la v0.18.0 (Story 36-18a, #1050) : le montant en devise se lit par la
	// lecture du journal (`readForeignAmount` → `readJournalAmount`) — « 1.250 » est ambigu,
	// jamais lu 1,25 ; et une ligne CHF ambiguë garde son message sous une grille qui porte
	// des comptes en devise.
	it('montant en devise « 1.250 » : ambigu, problème affiché, bouton désactivé, aucun appel', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.8846'));
		await type('opening-balances-fx-debit-1022', '1.250');
		expect(screen.getByTestId('opening-balances-fx-problem-1022')).toBeTruthy();
		expect(val('opening-balances-fx-chf-1022')).toBe('');
		await type('opening-balances-credit-2000', '1.11');
		expect((screen.getByTestId('opening-balances-generate') as HTMLButtonElement).disabled).toBe(true);
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		expect(generateMock).not.toHaveBeenCalled();
		// « 1'250 » se lit mille deux cent cinquante.
		await type('opening-balances-fx-debit-1022', "1'250");
		expect(val('opening-balances-fx-chf-1022')).toBe('1105.75');
	});

	it('ligne CHF « 1.250 » à côté d’un compte en devise : message ambigu, Générer désactivé', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.8846'));
		await type('opening-balances-fx-debit-1022', '100');
		await type('opening-balances-credit-2000', '1.250');
		expect(await screen.findByTestId('opening-balances-amount-ambiguous')).toBeTruthy();
		expect((screen.getByTestId('opening-balances-generate') as HTMLButtonElement).disabled).toBe(true);
	});

	it('exercices illisibles : aucun cours proposé, message', async () => {
		listFiscalYearsMock.mockRejectedValue(new Error('réseau'));
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		expect(screen.getByTestId('opening-balances-fx-no-proposal')).toBeTruthy();
		expect(lookupRateMock).not.toHaveBeenCalled();
	});

	it('refus MULTI_CURRENCY_DISABLED affiché traduit sur la grille, saisie conservée', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		generateMock.mockRejectedValue({
			code: 'MULTI_CURRENCY_DISABLED',
			status: 409,
			message: 'serveur',
			details: { fiscalYearId: 12 },
		});
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.8846'));
		await type('opening-balances-fx-debit-1022', '100');
		await type('opening-balances-credit-2000', '88.46');
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		const err = await screen.findByTestId('opening-balances-submit-error');
		expect(err.textContent).toContain('mono-devise');
		expect(val('opening-balances-fx-debit-1022')).toBe('100');
	});

	it('refus FX_CURRENCY_MISMATCH posé sur la ligne fautive (rang du corps envoyé)', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		generateMock.mockRejectedValue({
			code: 'FX_CURRENCY_MISMATCH',
			status: 400,
			message: 'serveur',
			details: { line: 2, expected: 'EUR', provided: 'USD' },
		});
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.8846'));
		await type('opening-balances-credit-2000', '88.46');
		await type('opening-balances-fx-debit-1022', '100');
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		// Corps : 2000 puis 1022 (ordre de la grille) — rang 2 = la ligne USD.
		const msg = await screen.findByTestId('opening-balances-row-refusal-1022');
		expect(msg.textContent).toContain('Rechargez la page');
	});

	it('#1316 : « Cours » et « CHF » d’un solde en devise nomment leur compte', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		const nom = (id: string) => screen.getByTestId(id).getAttribute('aria-label');
		expect(nom('opening-balances-fx-rate-1022')).toContain('Cours du compte');
		expect(nom('opening-balances-fx-chf-1022')).toContain('Montant CHF du compte');
	});

	/** Un refus posé sur la ligne du compte 1022, puis la saisie `field` → `value`. */
	async function refusedThenTyped(field: string, value: string) {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(readyStatus());
		generateMock.mockRejectedValue({
			code: 'FX_CURRENCY_MISMATCH',
			status: 400,
			message: 'serveur',
			details: { line: 2, expected: 'EUR', provided: 'USD' },
		});
		render(Page);
		await screen.findByTestId('opening-balances-grid');
		await waitFor(() => expect(val('opening-balances-fx-rate-1022')).toBe('0.8846'));
		await type('opening-balances-credit-2000', '88.46');
		await type('opening-balances-fx-debit-1022', '100');
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		await screen.findByTestId('opening-balances-row-refusal-1022');
		expect(screen.queryByTestId('opening-balances-row-refusal-2000')).toBeNull();
		expect(screen.getByTestId('opening-balances-submit-error')).toBeTruthy();
		await type(field, value);
	}

	for (const [field, value] of [
		['opening-balances-fx-debit-1022', '200'],
		['opening-balances-fx-credit-1022', '200'],
		['opening-balances-fx-rate-1022', '0.9'],
		['opening-balances-fx-chf-1022', '90'],
	]) {
		it(`#1315 : le refus s’efface dès qu’on corrige sa ligne (${field})`, async () => {
			await refusedThenTyped(field, value);
			expect(screen.queryByTestId('opening-balances-row-refusal-1022')).toBeNull();
			// Le même message, répété au pied, s'efface avec lui.
			expect(screen.queryByTestId('opening-balances-submit-error')).toBeNull();
		});
	}

	it('#1315 : corriger une autre ligne garde le refus', async () => {
		await refusedThenTyped('opening-balances-credit-2000', '90');
		expect(screen.getByTestId('opening-balances-row-refusal-1022')).toBeTruthy();
		expect(screen.getByTestId('opening-balances-submit-error')).toBeTruthy();
	});

	it('#1315 : le refus d’une ligne en CHF s’efface à la saisie, à la grille comme au complément', async () => {
		getStatusMock.mockResolvedValue(readyStatus());
		const refusal = { code: 'ACCOUNT_NOT_POSTABLE', status: 400, message: 'serveur', details: { line: 1 } };
		generateMock.mockRejectedValue(refusal);
		const first = render(Page);
		await screen.findByTestId('opening-balances-grid');
		await type('opening-balances-debit-1000', '10');
		await type('opening-balances-credit-2000', '10');
		await fireEvent.click(screen.getByTestId('opening-balances-generate'));
		await screen.findByTestId('opening-balances-row-refusal-1000');
		await type('opening-balances-debit-1000', '20');
		expect(screen.queryByTestId('opening-balances-row-refusal-1000')).toBeNull();
		expect(screen.queryByTestId('opening-balances-submit-error')).toBeNull();
		first.unmount();

		getStatusMock.mockResolvedValue(
			completableStatus({
				completableAccounts: [{ id: 20, number: '1022', name: 'Banque CHF', accountType: 'Asset' }],
			}),
		);
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockRejectedValueOnce(refusal);
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-credit-1022', '50');
		await fireEvent.click(screen.getByTestId('opening-balances-complete-submit'));
		await screen.findByTestId('opening-balances-complete-row-refusal-1022');
		await type('opening-balances-complete-credit-1022', '60');
		expect(screen.queryByTestId('opening-balances-complete-row-refusal-1022')).toBeNull();
		expect(screen.queryByTestId('opening-balances-complete-error')).toBeNull();
	});

	// Story 120-8 (#1326) — le compte en devise n'est que dans le complément : sans
	// lui, `load()` demanderait le cours pour la grille et l'assertion serait vraie
	// quelle que soit la date retenue par le complément.
	it('complément daté du premier jour : cours proposé à la veille', async () => {
		fetchAccountsMock.mockResolvedValue([ASSET, RETAINED, LIABILITY]);
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(
			completableStatus({
				completableAccounts: [{ id: 20, number: '1022', name: 'Banque USD', accountType: 'Asset', currency: 'USD' }],
			}),
		);
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await waitFor(() => expect(lookupRateMock).toHaveBeenCalledWith('USD', '2025-12-31', 'day'));
	});

	it('complément : corps avec la devise du compte ; refus MULTI_CURRENCY_DISABLED affiché', async () => {
		lookupRateMock.mockImplementation(lookupOk('0.8846'));
		getStatusMock.mockResolvedValue(
			completableStatus({
				completableAccounts: [{ id: 20, number: '1022', name: 'Banque USD', accountType: 'Asset', currency: 'USD' }],
			}),
		);
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockRejectedValueOnce({
			code: 'MULTI_CURRENCY_DISABLED',
			status: 409,
			message: 'serveur',
			details: { fiscalYearId: 12 },
		});
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await waitFor(() => expect(val('opening-balances-complete-fx-rate-1022')).toBe('0.8846'));
		await type('opening-balances-complete-fx-credit-1022', '50');
		await fireEvent.click(screen.getByTestId('opening-balances-complete-submit'));
		await waitFor(() => expect(completeMock).toHaveBeenCalled());
		expect(completeMock.mock.calls[0][0].lines[0]).toEqual({
			accountId: 20,
			debit: '0',
			credit: '44.23',
			foreign: { currency: 'USD', amount: '50', rate: '0.8846', rateSource: 'manual' },
		});
		const err = await screen.findByTestId('opening-balances-complete-error');
		expect(err.textContent).toContain('mono-devise');
		expect(val('opening-balances-complete-fx-credit-1022')).toBe('50');
	});
});

// Story 36-18a (#1050 ; D3, D5 ; AC2, AC6) — un solde de départ se lit comme le montant
// d'une écriture : « 1.250 » est ambigu, plus lu 1,25 franc en silence.
describe('Story 36-18a — les soldes de départ « 1.250 » (#1050)', () => {
	const AMBIGU =
		"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'250 pour mille deux cent cinquante, ou 1.25 pour un franc vingt-cinq.";
	const ILLISIBLE_4 =
		"Montant illisible : chiffres, apostrophe des milliers (1'250), point ou virgule décimale, 4 décimales au plus.";
	async function renderReadyGrid() {
		getStatusMock.mockResolvedValue(readyStatus());
		render(Page);
		await screen.findByTestId('opening-balances-grid');
	}
	const generate = () => screen.getByTestId('opening-balances-generate') as HTMLButtonElement;

	it('« 1.250 » au débit de l’actif, « 1.25 » au report (équilibré sous l’ancienne lecture) : message, Générer désactivé, aucun appel (M3, M4, M5)', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();
		await type('opening-balances-debit-1000', '1.250');
		await type('opening-balances-credit-2970', '1.25');
		const msg = await screen.findByTestId('opening-balances-amount-ambiguous');
		expect(msg.textContent?.trim()).toBe(AMBIGU);
		expect(generate().disabled).toBe(true);
		await fireEvent.click(generate());
		expect(generateMock).not.toHaveBeenCalled();
		// Le message est nommé par les deux champs de la ligne (V1-6).
		expect(msg.id).not.toBe('');
		expect(screen.getByTestId('opening-balances-debit-1000').getAttribute('aria-describedby')).toBe(msg.id);
		expect(screen.getByTestId('opening-balances-credit-1000').getAttribute('aria-describedby')).toBe(msg.id);
		expect(screen.getByTestId('opening-balances-debit-1000').getAttribute('aria-invalid')).toBe('true');
	});

	it('« 1’250 » au débit et au crédit du report → Générer envoie debit 1250', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();
		await type('opening-balances-debit-1000', "1'250");
		await type('opening-balances-credit-2970', '1’250');
		await waitFor(() => expect(generate().disabled).toBe(false));
		expect(screen.queryByTestId('opening-balances-amount-ambiguous')).toBeNull();
		await fireEvent.click(generate());
		await waitFor(() =>
			expect(generateMock).toHaveBeenCalledWith({
				lines: [
					{ accountId: 1, debit: '1250', credit: '0' },
					{ accountId: 2, debit: '0', credit: '1250' },
				],
			})
		);
	});

	it('« 12’50 » : message illisible, quatre décimales au plus', async () => {
		await renderReadyGrid();
		await type('opening-balances-debit-1000', "12'50");
		expect((await screen.findByTestId('opening-balances-amount-unreadable')).textContent?.trim()).toBe(
			ILLISIBLE_4
		);
	});

	it('totaux : 1250 pour « 1’250 », 0 pour « 1.250 » (M6)', async () => {
		await renderReadyGrid();
		await type('opening-balances-debit-1000', "1'250");
		expect(screen.getByTestId('opening-balances-total-assets').textContent).toBe('1’250.00');
		expect(screen.getByTestId('opening-balances-total-debit').textContent).toBe('1’250.00');
		await type('opening-balances-debit-1000', '1.250');
		expect(screen.getByTestId('opening-balances-total-assets').textContent).toBe('0.00');
		expect(screen.getByTestId('opening-balances-total-debit').textContent).toBe('0.00');
	});

	it.each([
		['1.25', '1.25'],
		['1250', '1250'],
		["1'250.50", '1250.50'],
		['1’250', '1250'],
		['1,25', '1.25'],
		['0.50', '0.50'],
	])('« %s » : aucun message, envoyé %s (AC6)', async (raw, sent) => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();
		await type('opening-balances-debit-1000', raw);
		await type('opening-balances-credit-2970', raw);
		await waitFor(() => expect(generate().disabled).toBe(false));
		expect(screen.queryByTestId('opening-balances-amount-ambiguous')).toBeNull();
		expect(screen.queryByTestId('opening-balances-amount-unreadable')).toBeNull();
		await fireEvent.click(generate());
		await waitFor(() =>
			expect(generateMock).toHaveBeenCalledWith({
				lines: [
					{ accountId: 1, debit: sent, credit: '0' },
					{ accountId: 2, debit: '0', credit: sent },
				],
			})
		);
	});

	// Revue P1 (B4, C-36-18-13) : les soldes rognent désormais, comme le prix, le montant
	// attendu et le règlement — un solde collé depuis un tableur n'est plus refusé pour son blanc.
	it('une saisie bordée de blancs est lue rognée : aucun message, envoyée 1250 (M24)', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();
		await type('opening-balances-debit-1000', ' 1250 ');
		await type('opening-balances-credit-2970', "1'250\t");
		await waitFor(() => expect(generate().disabled).toBe(false));
		expect(screen.queryByTestId('opening-balances-amount-unreadable')).toBeNull();
		expect(screen.getByTestId('opening-balances-debit-1000').getAttribute('aria-invalid')).not.toBe('true');
		expect(screen.getByTestId('opening-balances-total-debit').textContent).toBe('1’250.00');
		await fireEvent.click(generate());
		await waitFor(() =>
			expect(generateMock).toHaveBeenCalledWith({
				lines: [
					{ accountId: 1, debit: '1250', credit: '0' },
					{ accountId: 2, debit: '0', credit: '1250' },
				],
			})
		);
	});

	// Revue P2 (R2) : un blanc seul, lu comme une cellule vide, n'efface pas l'autre côté.
	it('un blanc seul au débit n’efface pas le crédit de la ligne (M26)', async () => {
		await renderReadyGrid();
		await type('opening-balances-credit-2970', '100');
		await type('opening-balances-debit-2970', ' ');
		expect((screen.getByTestId('opening-balances-credit-2970') as HTMLInputElement).value).toBe('100');
		await type('opening-balances-debit-2970', '5');
		expect((screen.getByTestId('opening-balances-credit-2970') as HTMLInputElement).value).toBe('');
	});

	it('mode Compléter : un blanc seul au crédit n’efface pas le débit (M27)', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '250');
		await type('opening-balances-complete-credit-1100', '  ');
		expect((screen.getByTestId('opening-balances-complete-debit-1100') as HTMLInputElement).value).toBe('250');
	});

	it('une saisie de blancs seuls vaut une ligne vide, non envoyée', async () => {
		generateMock.mockResolvedValue({ id: 1 });
		await renderReadyGrid();
		await type('opening-balances-debit-1000', '100');
		await type('opening-balances-credit-2970', '100');
		await type('opening-balances-debit-2000', '   ');
		await waitFor(() => expect(generate().disabled).toBe(false));
		await fireEvent.click(generate());
		await waitFor(() =>
			expect(generateMock).toHaveBeenCalledWith({
				lines: [
					{ accountId: 1, debit: '100', credit: '0' },
					{ accountId: 2, debit: '0', credit: '100' },
				],
			})
		);
	});

	it('mode Compléter : « 1.250 » seul → aucune contrepartie annoncée (E3, M25)', async () => {
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '1.250');
		await screen.findByTestId('opening-balances-amount-ambiguous');
		const cp = screen.getByTestId('opening-balances-complete-counterpart');
		expect(cp.getAttribute('data-side')).toBe('invalid');
		expect(cp.textContent?.trim()).toBe('');
		// Corrigé, la contrepartie revient.
		await type('opening-balances-complete-debit-1100', "1'250");
		await waitFor(() => expect(cp.getAttribute('data-side')).toBe('credit'));
		expect(cp.textContent).toContain('1’250.00');
	});

	it('mode Compléter : « 1.250 » au débit d’un actif → message, aucun appel', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockResolvedValue({ id: 9 });
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', '1.250');
		const msg = await screen.findByTestId('opening-balances-amount-ambiguous');
		expect(msg.textContent?.trim()).toBe(AMBIGU);
		expect(
			screen.getByTestId('opening-balances-complete-debit-1100').getAttribute('aria-describedby')
		).toBe(msg.id);
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		expect(btn.disabled).toBe(true);
		await fireEvent.click(btn);
		expect(completeMock).not.toHaveBeenCalled();
	});

	it('mode Compléter : « 1’250 » → debit 1250', async () => {
		vi.spyOn(window, 'confirm').mockReturnValue(true);
		completeMock.mockResolvedValue({ id: 9 });
		getStatusMock.mockResolvedValue(completableStatus());
		render(Page);
		await screen.findByTestId('opening-balances-complete');
		await type('opening-balances-complete-debit-1100', "1'250");
		const btn = screen.getByTestId('opening-balances-complete-submit') as HTMLButtonElement;
		await waitFor(() => expect(btn.disabled).toBe(false));
		await fireEvent.click(btn);
		await waitFor(() =>
			expect(completeMock).toHaveBeenCalledWith({
				lines: [{ accountId: 7, debit: '1250', credit: '0' }],
			})
		);
	});
});
