// Story 8-4 (FR44) — H1 Pass 1 code review : tests Vitest pour
// ReconciliationProposals.svelte. Couvre AC #55 (rendu propositions
// + score badges) et AC #58 (état neutre tx sans candidate).
//
// Pattern : mock du module `reconciliation.api` + render via
// `@testing-library/svelte` (Svelte 5 supporté par 5.3.1). On
// vérifie le contrat data-attributes (data-testid) et les flows
// onAccept top-1.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, within, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type {
	GetProposalsResponse,
	AcceptResponse,
	RejectResponse,
	VatLiabilityCandidateVatReturn,
} from './reconciliation.types';

// Mock du module API : doit être défini AVANT l'import du composant
// (hoisting Vitest applique vi.mock avant les imports).
// Story 29-9 (#649, AC9 étape 0) — `importOriginal` : le composant importe aussi les
// constantes `PROPOSALS_DEFAULT_LIMIT` / `PROPOSALS_MAX_LIMIT`, qu'une fabrique sans
// l'original n'exporterait pas (Vitest lèverait à l'accès). Les fonctions restent des
// doublures ; seules les constantes sont les vraies.
vi.mock('./reconciliation.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('./reconciliation.api')>()),
	getProposals: vi.fn(),
	acceptProposals: vi.fn(),
	rejectProposals: vi.fn(),
	manualMatchTransaction: vi.fn(),
}));

// Story 8-5a-base — accounts API mocked (les comptes sont chargés par
// ReconciliationProposals au mount pour passer au ManualMatchModal).
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn().mockResolvedValue([]),
}));

// Story 101-9c (#2050) — le panneau de traitement d'un écart lit les réglages de facturation
// (seuil, plafond, comptes désignés) ; la ligne « perte » est soldée après le lot
// (`writeOffAfterPayment` : relecture de la facture, puis `write-off`).
const invoicesMock = vi.hoisted(() => ({
	getInvoiceSettings: vi.fn(),
	getInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	writeOffInvoice: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => invoicesMock);

// Story 15-6d (AC4, test 11) — le composant résout le compte comptable du compte bancaire par
// `listBankAccounts` ; sans ce mock, l'appel partirait sur l'`apiClient` réel.
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn().mockResolvedValue([]),
}));

// Revue de code P1 de la 15-5c (B1, E3) — les deux modales sont remplacées par une doublure
// qui appelle `onSuccess` d'un clic : seul le bilan du parent est en cause ici, et les
// modales ont leurs propres tests.
// Story 34-4, revue P1 (E1-3) : une enveloppe par modale, qui marque la doublure
// (`data-modal` = `manual`, `split`, `link`).
vi.mock('./ManualMatchModal.svelte', async () => ({
	default: (await import('./ModalSuccessStubManual.test.svelte')).default,
}));
vi.mock('./TransactionSplitModal.svelte', async () => ({
	default: (await import('./ModalSuccessStubSplit.test.svelte')).default,
}));
// Story 29-8 (#670) — la modale de rattachement, même doublure.
vi.mock('./LinkSettlementModal.svelte', async () => ({
	default: (await import('./ModalSuccessStubLink.test.svelte')).default,
}));
// Story 43-3 (#823) — la modale du règlement groupé, même doublure (`data-modal="group"`).
vi.mock('./GroupSettlementModal.svelte', async () => ({
	default: (await import('./ModalSuccessStubGroup.test.svelte')).default,
}));

// Mock i18n util pour rendre le composant déterministe (renvoie le
// fallback fourni en deuxième argument, variables `{ $x }` interpolées).
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

// Story 82-5b (AC-3) — la liste des codes TVA et les inscriptions, lues à chaque chargement des
// propositions. Par défaut, aucune : l'écran d'une société sans code ne change pas.
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn().mockResolvedValue([]) }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatSettings: vi.fn().mockResolvedValue({ registrations: [], years: [], rules: {} }),
}));

// Story 56-3 (AC-10, R1) — la période du lien de contrepartie, résolue par `AccountLink` (cache de la 56-1).
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(),
}));

import * as api from './reconciliation.api';
import * as bankAccountsApi from '$lib/features/bank-accounts/bank-accounts.api';
import { fetchAccounts as fetchAccountsMock } from '$lib/features/accounts/accounts.api';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';
import ReconciliationProposals from './ReconciliationProposals.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
import { jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';

// Story 82-5b — les deux lectures de la TVA reposées avant chaque test : un `restoreAllMocks`
// d'un bloc précédent efface l'implémentation des doublures (elles rendraient `undefined`).
beforeEach(() => {
	vi.mocked(listVatCodes).mockResolvedValue([]);
	vi.mocked(getVatSettings).mockResolvedValue({ registrations: [], years: [], rules: {} } as never);
	// Story 108-3 (#2114) — le composant lit le rôle : Admin par défaut, comme avant. Connecté, `currentUserId()`
	// n'est plus nul (link-period.ts:73) : toute proposition à règle rend un `AccountLink` qui lit les exercices ;
	// `[]` laisse le lien en texte, comme avant (utilisateur nul).
	resetLinkPeriodCache();
	vi.mocked(listFiscalYears).mockResolvedValue([]);
	authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
});
afterEach(() => authState.clearSession({ broadcast: false }));

const mockApi = vi.mocked(api);

function makeProposalWithCandidate(
	bankTransactionId: number,
	invoiceId: number,
	scoreTotal: number,
	amounts: { invoiceAmount: string; invoiceTotalTtc: string | null } = {
		invoiceAmount: '100.00',
		invoiceTotalTtc: null,
	},
): GetProposalsResponse['proposals'][number] {
	return {
		bankTransactionId,
		transaction: {
			bookingDate: '2026-05-15',
			// P-M7 Pass 1 : valueDate exposé par GET /proposals.
			valueDate: '2026-05-15',
			amount: '100.00',
			currency: 'CHF',
			counterpartyName: 'ACME GMBH',
			details: '',
		},
		candidates: [
			{
				candidateType: 'invoice' as const,
				invoiceId,
				supplierInvoiceId: null,
				contactName: null,
				invoiceNumber: `INV-2026-${invoiceId}`,
				internalNumber: null,
				invoiceAmount: amounts.invoiceAmount,
				invoiceTotalTtc: amounts.invoiceTotalTtc,
				invoiceDate: '2026-05-10',
				ruleId: null,
				ruleLabel: null,
				ruleMatchType: null,
				counterpartyAccountId: null,
				counterpartyAccountName: null,
				score: {
					total: scoreTotal,
					amountScore: 1.0,
					referenceScore: scoreTotal >= 0.9 ? 1.0 : 0.5,
					contactScore: 0.0,
				},
			},
		],
		notice: null,
		alreadyBooked: null,
	};
}

function makeProposalWithoutCandidate(
	bankTransactionId: number,
): GetProposalsResponse['proposals'][number] {
	return {
		bankTransactionId,
		transaction: {
			bookingDate: '2026-05-15',
			// P-M7 Pass 1 : valueDate exposé par GET /proposals (null
			// fallback testé séparément dans ManualMatchModal.test.ts).
			valueDate: null,
			amount: '50.00',
			currency: 'CHF',
			counterpartyName: 'UNKNOWN',
			details: '',
		},
		candidates: [],
		notice: null,
		alreadyBooked: null,
	};
}

describe('ReconciliationProposals', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	afterEach(() => {
		vi.restoreAllMocks();
	});

	it('renders proposals with score badges', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				makeProposalWithCandidate(1, 101, 1.0),
				makeProposalWithoutCandidate(2),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);

		const { findAllByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});

		const rows = await findAllByTestId('reconciliation-row');
		expect(rows).toHaveLength(2);

		const badges = await findAllByTestId('score-badge');
		expect(badges.length).toBeGreaterThanOrEqual(1);
		// La proposal 1 a score=1.0 → tier high.
		expect(badges[0].getAttribute('data-score-tier')).toBe('high');
	});

	// Story 25-4-c (#420) — la candidate affiche le RESTE DÛ ; le TTC ne
	// suit, en mention, que pour une facture déjà réglée en partie.
	it('shows the amount due, and the TTC only for a partially settled invoice', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				makeProposalWithCandidate(1, 101, 1.0, { invoiceAmount: '600', invoiceTotalTtc: '1000' }),
				makeProposalWithCandidate(2, 102, 1.0),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);

		const { findAllByTestId, queryAllByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});

		const tops = await findAllByTestId('candidate-top-1');
		expect(tops[0].textContent).toContain('(600.00, reste dû sur 1’000.00)');
		expect(tops[1].textContent).toContain('(100.00)');
		expect(tops[1].textContent).not.toContain('reste dû sur');
		expect(queryAllByTestId('candidate-top-1-amount-due-of')).toHaveLength(1);
	});

	it('shows neutral state for tx without candidates', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);

		const { findByTestId, queryAllByTestId, findByText } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 },
		);

		// La row existe, le texte « Aucune correspondance » est rendu.
		await findByTestId('reconciliation-row');
		await findByText(/Aucune correspondance/i);

		// Story 29-6 (#665, AC10) — une tx sans candidate porte une case, comme
		// les autres : elle se coche pour être rejetée (le γ refactor la rendait
		// non sélectionnable, ce qui rendait le rejet impraticable).
		const checkboxes = queryAllByTestId('tx-checkbox');
		expect(checkboxes).toHaveLength(1);
		expect(checkboxes[0].getAttribute('data-tx-id')).toBe('2');
	});

	it('selects tx via checkbox and triggers accept with top-1 invoice', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(42, 101, 1.0)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 42,
					invoiceId: 101,
					supplierInvoiceId: null,
					journalEntryId: 999,
					score: {
						total: 1.0,
						amountScore: 1.0,
						referenceScore: 1.0,
						contactScore: 0.0,
					},
				},
			],
			failed: [],
		} satisfies AcceptResponse);

		const { findByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});

		const checkbox = await findByTestId('tx-checkbox');
		await fireEvent.click(checkbox);

		const acceptBtn = await findByTestId('reconciliation-accept-btn');
		await fireEvent.click(acceptBtn);

		expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1);
		const [bankAccountId, items] = mockApi.acceptProposals.mock.calls[0];
		expect(bankAccountId).toBe(17);
		// Story 8-5a-bis Q2 breaking — chaque proposal porte un discriminator
		// `type` ('invoice' par défaut depuis ReconciliationProposals).
		expect(items).toEqual([
			{ type: 'invoice', bankTransactionId: 42, invoiceId: 101 },
		]);
	});

	// Story 8-5a-base FR45 — bouton « Écriture manuelle » (geste rebaptisé par la 34-3) présent
	// sur toutes les rows pending (avec ou sans candidate). Décision
	// Pass 1 code review P-M2 : override workflow utile pour frais
	// bancaires (tx sans candidate) ET correction d'un match auto
	// incorrect (tx avec candidate). Cf. L66.
	it('shows manual match button for all pending rows (with and without candidate)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				makeProposalWithoutCandidate(2),
				makeProposalWithCandidate(3, 102, 0.6),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);

		const { findAllByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});

		const buttons = await findAllByTestId('manual-match-button');
		// 2 rows → 2 boutons « Écriture manuelle » (override workflow,
		// même quand candidate auto-proposée existe — cf. L66 Pass 1).
		expect(buttons).toHaveLength(2);
		// Story 34-3 (#967, AC-1) — le nom dit qu'il passe une écriture.
		expect(buttons[0].textContent?.trim()).toBe('Écriture manuelle');
		// Présent sur la tx sans candidate ET sur la tx avec candidate.
		expect(buttons[0].getAttribute('data-tx-id')).toBe('2');
		expect(buttons[1].getAttribute('data-tx-id')).toBe('3');
	});

	it('triggers reject with selected txIds only', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(7, 200, 0.5)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.rejectProposals.mockResolvedValue({
			rejected: [{ bankTransactionId: 7, rejectedAt: '2026-05-15T00:00:00Z' }],
			failed: [],
		} satisfies RejectResponse);

		const { findByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});

		const checkbox = await findByTestId('tx-checkbox');
		await fireEvent.click(checkbox);

		const rejectBtn = await findByTestId('reconciliation-reject-btn');
		await fireEvent.click(rejectBtn);

		expect(mockApi.rejectProposals).toHaveBeenCalledTimes(1);
		const [bankAccountId, ids] = mockApi.rejectProposals.mock.calls[0];
		expect(bankAccountId).toBe(17);
		expect(ids).toEqual([7]);
	});
});

// Story 15-5b (AC14, choix C14) — le client d'API lève un `ApiError` OBJET
// SIMPLE, pas une instance d'`Error` : les trois `catch` du composant
// l'affichaient « [object Object] ». `isApiError` n'est pas mocké — l'erreur
// simulée porte donc `code` ET `status`.
describe('ReconciliationProposals — refus du serveur lisibles (Story 15-5b, AC14)', () => {
	const apiError = (message: string) => ({ code: 'INTERNAL_ERROR', status: 500, message });

	beforeEach(() => {
		vi.clearAllMocks();
	});

	it("affiche le message d'un ApiError au chargement", async () => {
		mockApi.getProposals.mockRejectedValueOnce(apiError('Chargement impossible.'));
		const { findByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		const error = await findByTestId('reconciliation-error');
		expect(error.querySelector('p')?.textContent?.trim()).toBe('Chargement impossible.');
	});

	it("affiche le message d'un ApiError à l'acceptation", async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockRejectedValueOnce(apiError('Acceptation impossible.'));
		const { findByTestId, getByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await fireEvent.click(await findByTestId('tx-checkbox'));
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		const error = await findByTestId('reconciliation-gesture-error');
		expect(error.querySelector('p')?.textContent?.trim()).toBe('Acceptation impossible.');
	});

	it("affiche le message d'un ApiError au rejet", async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.rejectProposals.mockRejectedValueOnce(apiError('Rejet impossible.'));
		const { findByTestId, getByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await fireEvent.click(await findByTestId('tx-checkbox'));
		await fireEvent.click(getByTestId('reconciliation-reject-btn'));
		const error = await findByTestId('reconciliation-gesture-error');
		expect(error.querySelector('p')?.textContent?.trim()).toBe('Rejet impossible.');
	});
});

// Story 15-5c (AC3, #492, choix C38) — les refus d'un lot s'affichent par leur
// LIBELLÉ et désignent la transaction par sa date, son montant et sa
// contrepartie ; ils restent visibles quand le lot a vidé la liste.
// ⚠️ Dans les tests 2 et 3, le second `getProposals` est explicitement distinct du premier
// (liste vidée) : un mock à valeur constante ne verrait pas une transaction sortie de la
// liste. Le test 1 garde la transaction en liste — il ne mord donc pas sur le relevé avant
// rechargement, que les tests 2 et 3 couvrent.
describe('ReconciliationProposals — refus par lot lisibles (Story 15-5c, AC3)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it("affiche le libellé et la transaction d'un refus d'acceptation", async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(42, 101, 1.0)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			// Après le lot, la transaction refusée est toujours en attente.
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(42, 101, 1.0)],
				hasMore: false,
			} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{ bankTransactionId: 42, errorCode: 'ROUNDING_ACCOUNT_NOT_CONFIGURED', details: null },
			],
		} satisfies AcceptResponse);

		const { findByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await findByTestId('tx-checkbox'));
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));

		const item = await findByTestId('reconciliation-failed-item');
		const text = item.textContent ?? '';
		expect(text).toContain('15.05.2026'); // v0172 (#880) : forme suisse (était l’ISO)
		expect(text).not.toContain('2026-05-15');
		expect(text).toContain('100.00 CHF');
		expect(text).toContain('ACME GMBH');
		expect(text).toContain("aucun compte de différences d'arrondi utilisable");
		// Le code brut ne s'affiche plus dans le texte ; il reste pour le support.
		expect(text).not.toContain('ROUNDING_ACCOUNT_NOT_CONFIGURED');
		expect(text).not.toContain('TX #');
		expect(item.getAttribute('title')).toBe('ROUNDING_ACCOUNT_NOT_CONFIGURED');
	});

	it("affiche le libellé et la transaction d'un refus de rejet", async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(7, 200, 0.5)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockResolvedValueOnce({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		mockApi.rejectProposals.mockResolvedValue({
			rejected: [],
			failed: [
				{ bankTransactionId: 7, errorCode: 'RECONCILIATION_ALREADY_RECONCILED', details: null },
			],
		} satisfies RejectResponse);

		const { findByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await findByTestId('tx-checkbox'));
		await fireEvent.click(getByTestId('reconciliation-reject-btn'));

		const item = await findByTestId('reconciliation-failed-item');
		const text = item.textContent ?? '';
		expect(text).toContain('15.05.2026'); // v0172 (#880) : forme suisse (était l’ISO)
		expect(text).not.toContain('2026-05-15');
		expect(text).toContain('100.00 CHF');
		expect(text).toContain('Cette transaction est déjà réconciliée.');
		expect(text).not.toContain('RECONCILIATION_ALREADY_RECONCILED');
	});

	it('garde le compteur et les échecs partiels quand le lot vide la liste', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithCandidate(2, 102, 1.0)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockResolvedValueOnce({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 101,
					supplierInvoiceId: null,
					journalEntryId: 9,
					score: { total: 1.0, amountScore: 1.0, referenceScore: 1.0, contactScore: 0.0 },
				},
			],
			failed: [
				{
					bankTransactionId: 2,
					errorCode: 'ACCOUNT_NOT_POSTABLE',
					details: { rejected: [{ accountId: 5, accountNumber: '3000' }] },
				},
			],
		} satisfies AcceptResponse);

		const { findAllByTestId, findByTestId, getByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		for (const cb of await findAllByTestId('tx-checkbox')) await fireEvent.click(cb);
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));

		// La liste est vide après le lot…
		await findByTestId('reconciliation-empty');
		expect(mockApi.getProposals).toHaveBeenCalledTimes(2);
		// …et le bilan du lot reste affiché.
		expect((await findByTestId('reconciliation-success')).textContent).toMatch(/\b1\s+opération\(s\) réussie\(s\)\./);
		const item = await findByTestId('reconciliation-failed-item');
		expect(item.getAttribute('data-tx-id')).toBe('2');
		expect(item.textContent).toContain('Compte non imputable : 3000');
	});

	// Revue de code P1 (A-3) : une transaction absente du lot relevé garde `TX #<id>` en repli.
	it('désigne par TX #<id> un refus dont la transaction n’a pas été relevée', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(42, 101, 1.0)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockResolvedValueOnce({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{ bankTransactionId: 99, errorCode: 'BANK_TRANSACTION_NOT_FOUND', details: null },
			],
		} satisfies AcceptResponse);

		const { findByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await findByTestId('tx-checkbox'));
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));

		const item = await findByTestId('reconciliation-failed-item');
		expect(item.textContent).toContain('TX #99');
		expect(item.textContent).toContain(
			'Transaction introuvable : elle a été supprimée avec son import, ou n’appartient pas à ce compte bancaire.'
		);
		expect(item.textContent).not.toContain('ACME GMBH');
	});

	// Story 27-4 (AC8, #634) — l'import d'une transaction cochée a été supprimé avant le lot : le
	// serveur rend `200`, la transaction supprimée sort en `failed[]` et l'autre est acceptée.
	// L'écran le dit ligne par ligne, par la date et le montant RELEVÉS avant le lot, sans
	// bandeau d'erreur.
	it('désigne par sa date et son montant relevés une transaction supprimée avec son import', async () => {
		const kept = makeProposalWithCandidate(1, 101, 1.0);
		// Story 101-9c : la facture égale le montant relevé, sans quoi la ligne porterait
		// « Écart à traiter » et retiendrait « Accepter ».
		const base = makeProposalWithCandidate(2, 102, 1.0, { invoiceAmount: '250.00', invoiceTotalTtc: null });
		const deleted = {
			...base,
			transaction: { ...base.transaction, bookingDate: '2026-05-20', amount: '250.00' },
		};
		mockApi.getProposals
			.mockResolvedValueOnce({ proposals: [kept, deleted], hasMore: false } satisfies GetProposalsResponse)
			.mockResolvedValueOnce({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 101,
					supplierInvoiceId: null,
					journalEntryId: 9,
					score: { total: 1.0, amountScore: 1.0, referenceScore: 1.0, contactScore: 0.0 },
				},
			],
			failed: [{ bankTransactionId: 2, errorCode: 'BANK_TRANSACTION_NOT_FOUND', details: null }],
		} satisfies AcceptResponse);

		const { findAllByTestId, findByTestId, getByTestId, queryByTestId } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 }
		);
		for (const cb of await findAllByTestId('tx-checkbox')) await fireEvent.click(cb);
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));

		expect((await findByTestId('reconciliation-success')).textContent).toMatch(/\b1\s+opération\(s\) réussie\(s\)\./);
		const item = await findByTestId('reconciliation-failed-item');
		expect(item.getAttribute('data-tx-id')).toBe('2');
		expect(item.getAttribute('data-error-code')).toBe('BANK_TRANSACTION_NOT_FOUND');
		const text = item.textContent ?? '';
		expect(text).toContain('20.05.2026'); // v0172 (#880) : forme suisse (était l’ISO)
		expect(text).not.toContain('2026-05-20');
		expect(text).toContain('250.00 CHF');
		expect(text).not.toContain('TX #');
		expect(text).toContain('supprimée avec son import');
		expect(queryByTestId('reconciliation-error')).toBeNull();
	});

	// Revue de code P1 (B1, E3) : une écriture manuelle ou un éclatement réussi ouvre un
	// nouveau bilan ; celui du lot précédent ne doit pas lui survivre.
	it.each([
		['une écriture manuelle', 'manual-match-button'],
		['un éclatement', 'split-button'],
	])('efface le bilan du lot précédent après %s', async (_cas, bouton) => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithCandidate(2, 102, 1.0)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockResolvedValue({
				proposals: [makeProposalWithCandidate(2, 102, 1.0)],
				hasMore: false,
			} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 101,
					supplierInvoiceId: null,
					journalEntryId: 9,
					score: { total: 1.0, amountScore: 1.0, referenceScore: 1.0, contactScore: 0.0 },
				},
			],
			failed: [{ bankTransactionId: 2, errorCode: 'PERIOD_LOCKED', details: null }],
		} satisfies AcceptResponse);

		const { findAllByTestId, findByTestId, getByTestId, queryByTestId } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 },
		);
		for (const cb of await findAllByTestId('tx-checkbox')) await fireEvent.click(cb);
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		await findByTestId('reconciliation-failed-item');
		expect(getByTestId('reconciliation-success')).toBeTruthy();

		await fireEvent.click((await findAllByTestId(bouton))[0]);
		await fireEvent.click(await findByTestId('stub-modal-success'));

		await vi.waitFor(() => {
			expect(queryByTestId('reconciliation-failed')).toBeNull();
			expect(queryByTestId('reconciliation-success')).toBeNull();
		});
	});
});

// Story 15-6d (AC4, test 11, #524, choix C-15-6d-1) — le `journalAccountId` du compte bancaire
// monté est passé au dialogue d'écriture manuelle (`bankLedgerAccountId`), qui l'écarte des
// contreparties (test 10, `ManualMatchModal.test.ts`). Repli : échec de l'appel, compte absent
// ou non lié → `null`, aucun filtrage, aucune erreur affichée.
// Story 34-3 (#967, AC-3, C-e342-2) — *Éclater* le reçoit aussi : le filtre des classes 5, 6 et
// 7, qui l'écartait par accident, est retiré.
describe('ReconciliationProposals — compte de la banque passé à la modale (Story 15-6d)', () => {
	const mockBankAccounts = vi.mocked(bankAccountsApi);

	function bankAccount(id: number, journalAccountId: number | null): BankAccountSummary {
		return {
			id,
			bankName: 'UBS',
			description: null,
			iban: `CH00${id}`,
			qrIban: null,
			isPrimary: id === 17,
			journalAccountId,
			version: 1,
			archived: false,
			currentBalance: null,
			lastTransactionDate: null,
		} as BankAccountSummary;
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(1)],
			hasMore: false,
		} satisfies GetProposalsResponse);
	});

	async function ledgerPassedToModal(
		bouton: 'manual-match-button' | 'split-button' = 'manual-match-button',
	): Promise<{ value: string | null; errorShown: boolean }> {
		const { findByTestId, queryByTestId, unmount } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await fireEvent.click(await findByTestId(bouton));
		const stub = await findByTestId('stub-modal-success');
		// Laisse se résoudre la promesse de `listBankAccounts` avant de lire la prop.
		await vi.waitFor(() => expect(mockBankAccounts.listBankAccounts).toHaveBeenCalled());
		await new Promise((r) => setTimeout(r, 0));
		const value = stub.getAttribute('data-bank-ledger-account-id');
		const errorShown =
			queryByTestId('reconciliation-error') !== null ||
			queryByTestId('reconciliation-gesture-error') !== null;
		unmount();
		return { value, errorShown };
	}

	it('passe le journalAccountId du compte bancaire monté', async () => {
		mockBankAccounts.listBankAccounts.mockResolvedValue([bankAccount(18, 43), bankAccount(17, 42)]);
		const r = await ledgerPassedToModal();
		expect(r.value).toBe('42');
		expect(mockBankAccounts.listBankAccounts).toHaveBeenCalledTimes(1);
	});

	it('Story 34-3 (AC-3) — Éclater reçoit le compte de la banque', async () => {
		mockBankAccounts.listBankAccounts.mockResolvedValue([bankAccount(18, 43), bankAccount(17, 42)]);
		const r = await ledgerPassedToModal('split-button');
		expect(r.value).toBe('42');
	});

	it('listBankAccounts en échec → null (aucun filtrage), aucune erreur affichée', async () => {
		mockBankAccounts.listBankAccounts.mockRejectedValue(new Error('boom'));
		const r = await ledgerPassedToModal();
		expect(r.value).toBe('null');
		expect(r.errorShown).toBe(false);
	});

	it.each([
		['absent de la liste (archivé)', [bankAccount(18, 43)]],
		['non lié', [bankAccount(17, null)]],
	])('compte bancaire %s → null', async (_cas, list) => {
		mockBankAccounts.listBankAccounts.mockResolvedValue(list);
		expect((await ledgerPassedToModal()).value).toBe('null');
	});
});

// Story 28-5b (#526, AC6, V4) — l'indication « où retrouver une transaction rejetée » est rendue
// en fin de section, HORS des branches de la liste : un lot qui rejette la dernière ligne vide la
// liste, et c'est précisément là qu'elle sert.
describe('ReconciliationProposals — indication des transactions rejetées (Story 28-5b)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	const HINT = 'Une transaction rejetée quitte cette liste.';

	it('liste vide ⇒ l’indication est rendue (mutation M12 : indication dans la branche « liste non vide »)', async () => {
		mockApi.getProposals.mockResolvedValue({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		const { findByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findByTestId('reconciliation-empty');
		expect((await findByTestId('reconciliation-rejected-hint')).textContent).toContain(HINT);
	});

	it('liste non vide ⇒ l’indication est rendue, et son repli égale le catalogue fr-CH (revue P1, E-4)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const texte = (getByTestId('reconciliation-rejected-hint').textContent ?? '').trim();
		expect(texte).toContain(HINT);
		// Le mock d'`i18nMsg` rend le repli : on le compare mot pour mot à la valeur fr-CH.
		const prefixe = 'reconciliation-labels-rejected-hint = ';
		const attendu = readFileSync(join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'), 'utf-8')
			.split('\n')
			.find((l) => l.startsWith(prefixe))
			?.slice(prefixe.length);
		expect(attendu).toBeDefined();
		expect(texte).toBe(attendu);
	});

	it('liste en erreur ⇒ l’indication est rendue', async () => {
		mockApi.getProposals.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'Panne.', status: 500 });
		const { findByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findByTestId('reconciliation-error');
		expect((await findByTestId('reconciliation-rejected-hint')).textContent).toContain(HINT);
	});

	it('avec des échecs partiels ⇒ l’indication vient APRÈS leur bloc', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(7, 200, 0.5)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockResolvedValueOnce({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		mockApi.rejectProposals.mockResolvedValue({
			rejected: [],
			failed: [{ bankTransactionId: 7, errorCode: 'RECONCILIATION_ALREADY_REJECTED', details: null }],
		} satisfies RejectResponse);
		const { findByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await findByTestId('tx-checkbox'));
		await fireEvent.click(getByTestId('reconciliation-reject-btn'));
		const bloc = await findByTestId('reconciliation-failed');
		const hint = getByTestId('reconciliation-rejected-hint');
		expect(bloc.compareDocumentPosition(hint) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		// Le refus d'un lot dit désormais où annuler le rejet (AC7 b).
		expect((await findByTestId('reconciliation-failed-item')).textContent).toContain(
			'Son rejet s’annule depuis le détail de son import',
		);
	});
});

// Story 29-3 (#527) — l'écran obéit à l'ordre reçu (`candidates[0]`), sans le refaire : c'est le
// serveur qui l'écrit (`order_candidates`). Aucun test ne construisait jusqu'ici une candidate
// RÈGLE : la branche règle d'`onAccept` et le badge n'étaient éprouvés nulle part (AC4).
type Candidate = GetProposalsResponse['proposals'][number]['candidates'][number];

function invoiceCandidate(invoiceId: number): Candidate {
	return makeProposalWithCandidate(0, invoiceId, 0.1).candidates[0];
}

function ruleCandidate(ruleId: number, counterpartyAccountId: number): Candidate {
	return {
		candidateType: 'rule' as const,
		invoiceId: null,
		supplierInvoiceId: null,
		contactName: null,
		invoiceNumber: null,
		internalNumber: null,
		invoiceAmount: null,
		invoiceTotalTtc: null,
		invoiceDate: null,
		ruleId,
		ruleLabel: 'Dubois',
		ruleMatchType: 'counterparty_contains',
		counterpartyAccountId,
		counterpartyAccountName: '3000 Ventes',
		score: { total: 1.0, amountScore: 0.0, referenceScore: 0.0, contactScore: 0.0 },
	};
}

function makeProposalWithCandidates(
	bankTransactionId: number,
	candidates: Candidate[],
): GetProposalsResponse['proposals'][number] {
	return { ...makeProposalWithCandidate(bankTransactionId, 0, 0.1), candidates };
}

describe('ReconciliationProposals — la candidate affichée et acceptée est candidates[0] (Story 29-3)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});

	async function acceptTheOnlyRow(candidates: Candidate[]) {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidates(42, candidates)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await view.findByTestId('tx-checkbox'));
		const badge = view.queryByTestId('candidate-rule-badge');
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1);
		return { badge, items: mockApi.acceptProposals.mock.calls[0][1] };
	}

	it('[règle, facture] ⇒ badge Règle, et « Accepter » envoie la règle, jamais la facture', async () => {
		const { badge, items } = await acceptTheOnlyRow([ruleCandidate(9, 3000), invoiceCandidate(101)]);
		expect(badge).not.toBeNull();
		expect(items).toEqual([
			{ type: 'rule', bankTransactionId: 42, ruleId: 9, counterpartyAccountId: 3000, vatCodeId: null },
		]);
	});

	it('[facture, règle] ⇒ pas de badge Règle, et « Accepter » envoie la facture', async () => {
		const { badge, items } = await acceptTheOnlyRow([invoiceCandidate(101), ruleCandidate(9, 3000)]);
		expect(badge).toBeNull();
		expect(items).toEqual([{ type: 'invoice', bankTransactionId: 42, invoiceId: 101 }]);
	});
});

// Story 29-3 (#527, AC5) — la page dit, au-dessus de la liste, quelle proposition elle affiche ;
// seulement si une ligne au moins a une candidate (C-29-3-14).
describe('ReconciliationProposals — la phrase de priorité (Story 29-3)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	const PRIORITY = 'Une facture proposée passe toujours devant une règle.';

	it('une ligne a une candidate ⇒ la phrase est rendue, avant la table, et son repli égale le catalogue fr-CH', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(2), makeProposalWithCandidate(1, 101, 0.1)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const hint = getByTestId('reconciliation-priority-hint');
		const texte = (hint.textContent ?? '').trim();
		expect(texte).toContain(PRIORITY);
		expect(
			hint.compareDocumentPosition(getByTestId('reconciliation-table')) &
				Node.DOCUMENT_POSITION_FOLLOWING,
		).toBeTruthy();
		const prefixe = 'reconciliation-labels-priority-hint = ';
		const attendu = readFileSync(join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'), 'utf-8')
			.split('\n')
			.find((l) => l.startsWith(prefixe))
			?.slice(prefixe.length);
		expect(attendu).toBeDefined();
		expect(texte).toBe(attendu);
	});

	it('liste vide ⇒ pas de phrase (mutation M9)', async () => {
		mockApi.getProposals.mockResolvedValue({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		const { findByTestId, queryByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findByTestId('reconciliation-empty');
		expect(queryByTestId('reconciliation-priority-hint')).toBeNull();
	});

	it('liste en erreur ⇒ pas de phrase', async () => {
		mockApi.getProposals.mockRejectedValue({ code: 'INTERNAL_ERROR', message: 'Panne.', status: 500 });
		const { findByTestId, queryByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findByTestId('reconciliation-error');
		expect(queryByTestId('reconciliation-priority-hint')).toBeNull();
	});

	it('rechargement en erreur après une liste à candidates ⇒ pas de phrase (mutation M9b : phrase hors de la branche)', async () => {
		// Le rechargement qui suit « Accepter » échoue : `proposals` garde les lignes du premier
		// chargement, et seule la branche « liste non vide » retient la phrase.
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(1, 101, 0.1)],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockRejectedValueOnce({ code: 'INTERNAL_ERROR', message: 'Panne.', status: 500 });
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		const { findByTestId, getByTestId, queryByTestId } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await fireEvent.click(await findByTestId('tx-checkbox'));
		expect(getByTestId('reconciliation-priority-hint')).not.toBeNull();
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		await findByTestId('reconciliation-error');
		expect(queryByTestId('reconciliation-priority-hint')).toBeNull();
	});

	it('aucune ligne n’a de candidate ⇒ pas de phrase (mutation M9)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(1), makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, queryByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		expect(await findAllByTestId('reconciliation-row')).toHaveLength(2);
		expect(queryByTestId('reconciliation-priority-hint')).toBeNull();
	});
});

// Story 29-6 (#665, AC10) — une transaction sans proposition se coche et se rejette ;
// « Accepter » ne la traite pas : il est grisé, et la rangée des boutons le dit.
//
// ⚠️ Un état grisé ou actif se prouve par l'ATTRIBUT `disabled` : `fireEvent.click` livre
// l'événement à un bouton désactivé (jsdom ne bloque que `click()`, et Svelte 5 délègue
// `onclick`) — précédent `DeleteBankImportAction.test.ts`.
describe('ReconciliationProposals — une ligne sans proposition se rejette (Story 29-6)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	const HINT_TESTID = 'reconciliation-unmatched-not-acceptable-hint';

	function checkboxOf(container: HTMLElement, txId: number): HTMLElement {
		const box = container.querySelector<HTMLElement>(
			`[data-testid="tx-checkbox"][data-tx-id="${txId}"]`,
		);
		if (!box) throw new Error(`pas de case pour la transaction ${txId}`);
		return box;
	}

	it('cochée seule ⇒ Rejeter actif et l’envoie, Accepter grisé, indication rendue (M10, M13)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.rejectProposals.mockResolvedValue({
			rejected: [{ bankTransactionId: 2, rejectedAt: '2026-05-15T00:00:00Z' }],
			failed: [],
		} satisfies RejectResponse);
		const { findAllByTestId, getByTestId, container } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await findAllByTestId('reconciliation-row');
		await fireEvent.click(checkboxOf(container, 2));

		const accept = getByTestId('reconciliation-accept-btn') as HTMLButtonElement;
		const reject = getByTestId('reconciliation-reject-btn') as HTMLButtonElement;
		expect(accept.disabled).toBe(true);
		expect(reject.disabled).toBe(false);
		expect(getByTestId(HINT_TESTID)).not.toBeNull();

		await fireEvent.click(reject);
		expect(mockApi.rejectProposals).toHaveBeenCalledTimes(1);
		expect(mockApi.rejectProposals).toHaveBeenCalledWith(17, [2]);
	});

	it('clic sur Accepter grisé ⇒ ni erreur, ni appel, la table reste (M12 : garde de tête)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, getByTestId, queryByTestId, queryAllByTestId, container } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 },
		);
		await findAllByTestId('reconciliation-row');
		await fireEvent.click(checkboxOf(container, 2));
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));

		expect(queryByTestId('reconciliation-error')).toBeNull();
		expect(queryByTestId('reconciliation-gesture-error')).toBeNull();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(queryAllByTestId('tx-checkbox')).toHaveLength(1);
	});

	it('avec et sans proposition cochées ⇒ Accepter grisé ; décocher la seconde ⇒ actif, n’envoie que la première', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		const { findAllByTestId, getByTestId, queryByTestId, container } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 },
		);
		await findAllByTestId('reconciliation-row');
		await fireEvent.click(checkboxOf(container, 1));
		await fireEvent.click(checkboxOf(container, 2));

		const accept = getByTestId('reconciliation-accept-btn') as HTMLButtonElement;
		expect(accept.disabled).toBe(true);
		expect(getByTestId(HINT_TESTID)).not.toBeNull();

		await fireEvent.click(checkboxOf(container, 2));
		expect((getByTestId('reconciliation-accept-btn') as HTMLButtonElement).disabled).toBe(false);
		expect(queryByTestId(HINT_TESTID)).toBeNull();

		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
			{ type: 'invoice', bankTransactionId: 1, invoiceId: 101 },
		]);
	});

	it('seules des lignes avec proposition cochées ⇒ pas d’indication (M11)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, queryByTestId, container } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await findAllByTestId('reconciliation-row');
		expect(queryByTestId(HINT_TESTID)).toBeNull();
		await fireEvent.click(checkboxOf(container, 1));
		expect(queryByTestId(HINT_TESTID)).toBeNull();
	});

	it('l’indication est dans la rangée des boutons, et son repli égale le catalogue fr-CH', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, getByTestId, container } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await findAllByTestId('reconciliation-row');
		await fireEvent.click(checkboxOf(container, 2));
		const hint = getByTestId(HINT_TESTID);
		// C-29-6-18 : dernier enfant de la rangée, après « Rejeter ».
		// Story 29-9 (#678, V22) : l'indication est désormais DANS la région d'annonce, qui est
		// elle-même le dernier enfant de la rangée.
		const region = getByTestId('reconciliation-selection-status');
		const rangee = getByTestId('reconciliation-reject-btn').parentElement;
		expect(hint.parentElement).toBe(region);
		expect(region.parentElement).toBe(rangee);
		expect(rangee?.lastElementChild).toBe(region);
		const prefixe = 'reconciliation-labels-unmatched-not-acceptable-hint = ';
		const attendu = readFileSync(join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'), 'utf-8')
			.split('\n')
			.find((l) => l.startsWith(prefixe))
			?.slice(prefixe.length);
		expect(attendu).toBeDefined();
		expect((hint.textContent ?? '').trim()).toBe(attendu);
	});
});

// Story 29-8 (#670, AC4, C-29-8-14) — le bouton de rattachement, et le bilan après un
// rattachement. Story v017-3a (#671, AC-13) : le bouton, renommé « Rattacher à une écriture
// existante », est sur toute ligne en CHF de montant non nul (miroir de
// `transaction_can_be_linked_to_entry`), débits compris.
describe('ReconciliationProposals — rattacher à une écriture existante (Stories 29-8, v017-3a)', () => {
	function ligne(
		id: number,
		amount: string,
		currency = 'CHF',
	): GetProposalsResponse['proposals'][number] {
		const p = makeProposalWithoutCandidate(id);
		return { ...p, transaction: { ...p.transaction, amount, currency } };
	}

	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('le bouton est sur une ligne en CHF non nulle, débit compris, et absent sur un montant nul ou une autre devise (v017-3a M14)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [ligne(1, '100.03'), ligne(2, '-50.00'), ligne(3, '0.00'), ligne(4, '20.00', 'EUR')],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const boutons = await findAllByTestId('link-settlement-button');
		expect(boutons.map((b) => b.getAttribute('data-tx-id'))).toEqual(['1', '2']);
		expect(boutons[1].textContent?.trim()).toBe('Rattacher à une écriture existante');
	});

	// Story 43-3 (#823, D1, AC1) — « Régler des factures… » suit `canLink` : crédit ou
	// débit (D6) en CHF de montant non nul ; ni montant nul, ni autre devise (sonde négative).
	it('Régler des factures… : même condition que le rattachement (43-3, D1, D6)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [ligne(1, '100.03'), ligne(2, '-50.00'), ligne(3, '0.00'), ligne(4, '20.00', 'EUR')],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const boutons = await findAllByTestId('group-settlement-button');
		expect(boutons.map((b) => b.getAttribute('data-tx-id'))).toEqual(['1', '2']);
		expect(boutons[0].textContent?.trim()).toBe('Régler des factures…');
	});

	// Story 101-9b (#2050, AC19) — la bulle d'aide (bits-ui, positionnée par floating-ui) ne se
	// teste pas dans jsdom, comme les autres infobulles du dépôt : survol, focus clavier, Échap et
	// description du bouton sont prouvés par Playwright (`reconciliation-group.spec.ts`).

	it('un règlement groupé réussi efface le bilan, recharge et affiche « 1 opération(s) réussie(s). »', async () => {
		mockApi.getProposals.mockResolvedValue({ proposals: [ligne(2, '100.03')], hasMore: false });
		const { findByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		const appelsAvant = (await findByTestId('group-settlement-button')) && mockApi.getProposals.mock.calls.length;
		await fireEvent.click(getByTestId('group-settlement-button'));
		const ouverte = await findByTestId('stub-modal-success');
		expect(ouverte.getAttribute('data-modal')).toBe('group');
		await fireEvent.click(ouverte);
		await vi.waitFor(() => {
			expect(getByTestId('reconciliation-success').textContent).toMatch(/\b1\s+opération\(s\) réussie\(s\)\./);
		});
		expect(mockApi.getProposals.mock.calls.length).toBeGreaterThan(appelsAvant);
	});

	it('un rattachement réussi efface le bilan du lot précédent, recharge et affiche « 1 opération(s) réussie(s). »', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(1, 101, 1.0), ligne(2, '100.03')],
				hasMore: false,
			} satisfies GetProposalsResponse)
			.mockResolvedValue({ proposals: [ligne(2, '100.03')], hasMore: false } satisfies GetProposalsResponse);
		mockApi.rejectProposals.mockResolvedValue({
			rejected: [],
			failed: [{ bankTransactionId: 1, errorCode: 'PERIOD_LOCKED', details: null }],
		} satisfies RejectResponse);
		const { findAllByTestId, findByTestId, getByTestId, queryByTestId } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 },
		);
		await fireEvent.click((await findAllByTestId('tx-checkbox'))[0]);
		await fireEvent.click(getByTestId('reconciliation-reject-btn'));
		await findByTestId('reconciliation-failed-item');

		const appelsAvant = mockApi.getProposals.mock.calls.length;
		await fireEvent.click(await findByTestId('link-settlement-button'));
		await fireEvent.click(await findByTestId('stub-modal-success'));
		await vi.waitFor(() => {
			expect(queryByTestId('reconciliation-failed')).toBeNull();
			expect(getByTestId('reconciliation-success').textContent).toMatch(/\b1\s+opération\(s\) réussie\(s\)\./);
			expect(getByTestId('reconciliation-success').textContent).toContain(
				'opération(s) réussie(s).',
			);
		});
		expect(mockApi.getProposals.mock.calls.length).toBeGreaterThan(appelsAvant);
	});
});

// Story 29-9 (#649, AC1-AC3) — s'il reste des transactions au-delà de la liste (`hasMore`),
// l'écran le dit et offre de la porter au plafond (500) ; au plafond, un avis sans bouton.
describe('ReconciliationProposals — la suite de la liste (Story 29-9, #649)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	/** `n` lignes sans proposition, identifiants `from`, `from + 1`, … */
	function lignes(n: number, from = 1): GetProposalsResponse['proposals'] {
		return Array.from({ length: n }, (_, i) => makeProposalWithoutCandidate(from + i));
	}

	it('V1 — hasMore faux ⇒ ni avis, ni bouton, ni avis plafonné', async () => {
		mockApi.getProposals.mockResolvedValue({ proposals: lignes(3), hasMore: false } satisfies GetProposalsResponse);
		const { findAllByTestId, queryByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		expect(queryByTestId('reconciliation-more')).toBeNull();
		expect(queryByTestId('reconciliation-show-older-btn')).toBeNull();
		expect(queryByTestId('reconciliation-more-capped')).toBeNull();
	});

	it('V2 — hasMore vrai ⇒ l’avis dit « 100 », le bouton est là, et la liste a été demandée à 100 (M1)', async () => {
		mockApi.getProposals.mockResolvedValue({ proposals: lignes(100), hasMore: true } satisfies GetProposalsResponse);
		const { findByTestId, getByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		const avis = await findByTestId('reconciliation-more');
		expect(avis.textContent).toMatch(/\b100\b/);
		expect(getByTestId('reconciliation-show-older-btn').textContent).toMatch(/\b500\b/);
		expect(mockApi.getProposals).toHaveBeenCalledWith(17, 100);
	}, 30_000);

	it('V3 — un clic recharge au plafond, en UNE requête (M2, M3, M5)', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({ proposals: lignes(100), hasMore: true } satisfies GetProposalsResponse)
			.mockResolvedValue({ proposals: lignes(150), hasMore: false } satisfies GetProposalsResponse);
		const { findByTestId, findAllByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await findByTestId('reconciliation-show-older-btn'));
		await vi.waitFor(async () => expect(await findAllByTestId('reconciliation-row')).toHaveLength(150));
		// Une requête de trop (M3 : le bouton appelle aussi `load()`) part au tick suivant : compter après lui.
		await tick();
		expect(mockApi.getProposals).toHaveBeenCalledTimes(2);
		expect(mockApi.getProposals.mock.calls[1]).toEqual([17, 500]);
	}, 30_000);

	it('V4 — au plafond, il en reste encore ⇒ avis plafonné, aucun bouton, et il ne conseille pas le rejet (M4)', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({ proposals: lignes(100), hasMore: true } satisfies GetProposalsResponse)
			.mockResolvedValue({ proposals: lignes(500), hasMore: true } satisfies GetProposalsResponse);
		const { findByTestId, queryByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click(await findByTestId('reconciliation-show-older-btn'));
		const capped = await findByTestId('reconciliation-more-capped');
		expect(capped.textContent).toMatch(/\b500\b/);
		expect(capped.textContent?.toLowerCase()).not.toContain('rejet');
		expect(queryByTestId('reconciliation-show-older-btn')).toBeNull();
		expect(queryByTestId('reconciliation-more')).toBeNull();
		// 500 lignes rendues, chacune avec sa bulle d'aide (Story 101-9b) : 0,2 s avant, 1,4 s seul et
		// 4 à 7 s sous la charge du gate complet. Le délai de 5 s par défaut y était trop juste.
	}, 30_000);

	it('V5 — après le clic, un « Accepter » réussi relit la liste au plafond, pas à 100 (M5)', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(1, 101, 1.0), ...lignes(99, 2)],
				hasMore: true,
			} satisfies GetProposalsResponse)
			.mockResolvedValue({
				proposals: [makeProposalWithCandidate(1, 101, 1.0), ...lignes(149, 2)],
				hasMore: false,
			} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		const { findByTestId, findAllByTestId, getByTestId, container } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await fireEvent.click(await findByTestId('reconciliation-show-older-btn'));
		await vi.waitFor(async () => expect(await findAllByTestId('reconciliation-row')).toHaveLength(150));
		const box = container.querySelector<HTMLElement>('[data-testid="tx-checkbox"][data-tx-id="1"]');
		if (!box) throw new Error('pas de case pour la transaction 1');
		await fireEvent.click(box);
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(3));
		expect(mockApi.getProposals.mock.calls[2]).toEqual([17, 500]);
		// Cent lignes ou plus : le délai par défaut est trop juste sous la charge du gate complet (voir V4).
	}, 30_000);

	it('V12 — hasMore retombe après un lot ⇒ ni avis, ni bouton, ni avis plafonné (M14)', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [makeProposalWithCandidate(1, 101, 1.0), ...lignes(99, 2)],
				hasMore: true,
			} satisfies GetProposalsResponse)
			.mockResolvedValue({ proposals: lignes(99, 2), hasMore: false } satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		const { findByTestId, findAllByTestId, getByTestId, queryByTestId, container } = render(
			ReconciliationProposals,
			{ bankAccountId: 17 },
		);
		await findByTestId('reconciliation-more');
		const box = container.querySelector<HTMLElement>('[data-testid="tx-checkbox"][data-tx-id="1"]');
		if (!box) throw new Error('pas de case pour la transaction 1');
		await fireEvent.click(box);
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(async () => expect(await findAllByTestId('reconciliation-row')).toHaveLength(99));
		expect(queryByTestId('reconciliation-more')).toBeNull();
		expect(queryByTestId('reconciliation-show-older-btn')).toBeNull();
		expect(queryByTestId('reconciliation-more-capped')).toBeNull();
	}, 30_000);

	it('V18 — pendant un lot, le bouton est grisé et ne relance rien (M21)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0), ...lignes(99, 2)],
			hasMore: true,
		} satisfies GetProposalsResponse);
		let resolveAccept!: (r: AcceptResponse) => void;
		mockApi.acceptProposals.mockReturnValue(
			new Promise<AcceptResponse>((resolve) => {
				resolveAccept = resolve;
			}),
		);
		const { findByTestId, getByTestId, container } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await findByTestId('reconciliation-more');
		const box = container.querySelector<HTMLElement>('[data-testid="tx-checkbox"][data-tx-id="1"]');
		if (!box) throw new Error('pas de case pour la transaction 1');
		await fireEvent.click(box);
		await fireEvent.click(getByTestId('reconciliation-accept-btn'));
		const btn = getByTestId('reconciliation-show-older-btn') as HTMLButtonElement;
		expect(btn.disabled).toBe(true);
		expect(mockApi.getProposals).toHaveBeenCalledTimes(1);
		resolveAccept({ accepted: [], failed: [] });
		await vi.waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
	}, 30_000);
});

// Story 29-9 (#678, AC11) — chaque case nomme sa transaction pour un lecteur d'écran, et
// l'indication « ne peut pas être acceptée » (Story 29-6) vit dans une région d'annonce
// présente DÈS le rendu de la liste : une région insérée avec son contenu n'est pas annoncée.
describe('ReconciliationProposals — cases nommées et indication annoncée (Story 29-9, #678)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	const HINT_TESTID = 'reconciliation-unmatched-not-acceptable-hint';
	const REGION_TESTID = 'reconciliation-selection-status';

	/** La valeur fr-CH d'une clé, lue au catalogue (C-29-9-25) et remplie de `args`. */
	function libelleFr(cle: string, args: Record<string, string>): string {
		const prefixe = `${cle} = `;
		const brut = readFileSync(join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'), 'utf-8')
			.split('\n')
			.find((l) => l.startsWith(prefixe))
			?.slice(prefixe.length);
		if (brut === undefined) throw new Error(`clé absente du catalogue fr-CH : ${cle}`);
		return brut.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => args[k] ?? '');
	}

	function sansContrepartie(id: number, counterpartyName: string | null) {
		const p = makeProposalWithoutCandidate(id);
		return { ...p, transaction: { ...p.transaction, counterpartyName, details: '' } };
	}

	it('V19 — chaque case porte le nom de sa transaction : date, montant et devise, contrepartie (M22)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, getByRole } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const avec = getByRole('checkbox', {
			name: libelleFr('reconciliation-labels-select-transaction', {
				date: '15.05.2026' /* v0172 (#880, C-v0172b-11) */,
				amount: '100.00',
				currency: 'CHF',
				counterparty: 'ACME GMBH',
			}),
		});
		expect(avec.getAttribute('data-tx-id')).toBe('1');
		const sans = getByRole('checkbox', {
			name: libelleFr('reconciliation-labels-select-transaction', {
				date: '15.05.2026' /* v0172 (#880, C-v0172b-11) */,
				amount: '50.00',
				currency: 'CHF',
				counterparty: 'UNKNOWN',
			}),
		});
		expect(sans.getAttribute('data-tx-id')).toBe('2');
	});

	it('V20 — sans contrepartie (null ou vide), le nom ne la mentionne pas, sans virgule finale (M23, M29)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [sansContrepartie(3, null), sansContrepartie(4, '')],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, container } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const attendu = libelleFr('reconciliation-labels-select-transaction-no-counterparty', {
			date: '15.05.2026' /* v0172 (#880, C-v0172b-11) */,
			amount: '50.00',
			currency: 'CHF',
		});
		expect(attendu.trim().endsWith(',')).toBe(false);
		for (const id of [3, 4]) {
			const box = container.querySelector(`[data-testid="tx-checkbox"][data-tx-id="${id}"]`);
			expect(box?.getAttribute('aria-label')).toBe(attendu);
		}
	});

	it('V21 — la région d’annonce précède le changement : même nœud, vide, puis l’indication en elle (M24-M28)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithoutCandidate(2)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, getByTestId, queryByTestId, container } = render(ReconciliationProposals, {
			bankAccountId: 17,
		});
		await findAllByTestId('reconciliation-row');
		const region = getByTestId(REGION_TESTID);
		expect(region.getAttribute('role')).toBe('status');
		expect(region.getAttribute('aria-live')).toBe('polite');
		expect(region.getAttribute('aria-atomic')).toBe('true');
		expect((region.textContent ?? '').trim()).toBe('');
		expect(queryByTestId(HINT_TESTID)).toBeNull();

		const box = container.querySelector<HTMLElement>('[data-testid="tx-checkbox"][data-tx-id="2"]');
		if (!box) throw new Error('pas de case pour la transaction 2');
		await fireEvent.click(box);
		const hint = getByTestId(HINT_TESTID);
		expect(getByTestId(REGION_TESTID)).toBe(region);
		expect(region.contains(hint)).toBe(true);

		await fireEvent.click(box);
		expect(getByTestId(REGION_TESTID)).toBe(region);
		expect((region.textContent ?? '').trim()).toBe('');
		expect(queryByTestId(HINT_TESTID)).toBeNull();
	});

	// Story 58-5 (#1153) — la colonne se lit « Proposition » en français : le repli Svelte et le
	// catalogue fr-CH disent le même mot. Mutations : « Candidate » remis au seul repli (la
	// première comparaison rougit), puis au seul catalogue (la seconde rougit).
	it('l’en-tête de la colonne vaut « Proposition », comme le catalogue fr-CH (#1153)', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, container } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const entetes = container.querySelectorAll('[data-testid="reconciliation-table"] thead th');
		expect(entetes.length).toBe(7);
		const rendu = (entetes[4].textContent ?? '').trim();
		expect(rendu).toBe('Proposition');
		expect(rendu).toBe(libelleFr('reconciliation-cols-candidate', {}));
	});
});

// Story 58-5 (#1016) — « -1450.00 CHF » ne touche plus « Contrepartie ». Depuis la Story 116-4b, la gouttière
// est celle de `ui/table` (`px-2` de part et d'autre, 16 px entre deux colonnes) : le `pr-4` écrit à l'écran
// l'élargissait à 24 px aux dépens du texte. La garde : aucune cellule ne retire la sienne, sauf la dernière
// (Actions) sa marge de droite, au bord de la table : les boutons en ont besoin pour tenir sur deux rangs.
// Mutation jouée : `px-0` sur le `td` Montant.
describe('ReconciliationProposals — espacement des colonnes (#1016)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('l’en-tête et chaque rangée (avec candidate, notice, sans candidate) gardent la gouttière de `ui/table`', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				makeProposalWithCandidate(1, 101, 1.0),
				noticeRow(2, 'FF-LOT-1'),
				makeProposalWithoutCandidate(3),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, container } = render(ReconciliationProposals, { bankAccountId: 17 });
		const rangees = await findAllByTestId('reconciliation-row');
		expect(rangees.length).toBe(3);
		const table = container.querySelector('[data-testid="reconciliation-table"]');
		if (!table) throw new Error('pas de table');
		const entetes = table.querySelectorAll('thead tr');
		expect(entetes.length).toBe(1);
		for (const tr of [entetes[0], ...rangees]) {
			const cellules = [...tr.children];
			for (const [i, cellule] of cellules.entries()) {
				// La colonne Actions peut retirer sa marge de droite ; un avis ou un panneau (`colspan="6"`), non.
				const derniere = tr.parentElement!.tagName === 'TBODY' && i === cellules.length - 1 && cellule.getAttribute('colspan') !== '6';
				const classes = [...cellule.classList].filter((c) => !(derniere && c === 'pr-0'));
				expect(classes, cellule.outerHTML).toContain('px-2');
				expect(classes.filter((c) => /^(p|px|pl|pr)-/.test(c) && c !== 'px-2')).toEqual([]);
			}
		}
		// Le montant ne passe pas à la ligne à 1280 px (#1016).
		rangees.forEach((tr) => {
			const montant = tr.querySelector('td.text-right');
			expect(montant?.classList.contains('whitespace-nowrap')).toBe(true);
		});
		// Les cellules fusionnées sont bien celles de la notice et de « sans candidate ».
		expect(rangees[1].querySelector('td[colspan="2"][data-testid="proposal-notice"]')).not.toBeNull();
		expect(rangees[2].querySelector('td[colspan="2"]')).not.toBeNull();
	});
});

// ============================================================
// Story 30-1b (#686, AC-b11) — les factures fournisseur d'un débit
// ============================================================

/** Une candidate facture fournisseur. */
function supplierCandidate(
	supplierInvoiceId: number,
	invoiceNumber: string | null,
	contactName: string | null,
	internalNumber: string | null = null,
): Candidate {
	return {
		candidateType: 'supplier_invoice' as const,
		invoiceId: null,
		supplierInvoiceId,
		contactName,
		invoiceNumber,
		internalNumber,
		invoiceAmount: '480',
		invoiceTotalTtc: null,
		invoiceDate: '2026-03-01',
		ruleId: null,
		ruleLabel: null,
		ruleMatchType: null,
		counterpartyAccountId: null,
		counterpartyAccountName: null,
		score: { total: 1.0, amountScore: 1.0, referenceScore: 1.0, contactScore: 1.0 },
	};
}

/** Une ligne de débit qui ne propose rien et porte la `notice` du lot du compte. */
function noticeRow(
	bankTransactionId: number,
	supplierInvoiceNumber: string | null,
	internalNumber: string | null = null,
): GetProposalsResponse['proposals'][number] {
	const p = makeProposalWithoutCandidate(bankTransactionId);
	return {
		...p,
		transaction: { ...p.transaction, amount: '-300' },
		notice: {
			code: 'supplier_invoice_in_payment_batch',
			supplierInvoiceId: 77,
			supplierInvoiceNumber,
			internalNumber,
			paymentBatchId: 12,
		},
	};
}

describe('ReconciliationProposals — factures fournisseur (Story 30-1b)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});

	// T-b26 — la candidate fournisseur : badge, fournisseur, numéro (à défaut #id), montant ;
	// la candidate client reste rendue comme avant.
	it('T-b26 — rend la candidate fournisseur (badge, fournisseur, numéro, montant) et la client inchangée', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				makeProposalWithCandidates(1, [supplierCandidate(55, 'FF-2026-17', 'Garage Bel-Air SA')]),
				makeProposalWithCandidates(2, [supplierCandidate(56, null, null)]),
				makeProposalWithCandidate(3, 101, 1.0),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId, container } = render(ReconciliationProposals, { bankAccountId: 17 });
		await findAllByTestId('reconciliation-row');
		const row = (id: number) =>
			container.querySelector<HTMLElement>(`[data-testid="reconciliation-row"][data-tx-id="${id}"]`)!;

		const first = row(1).querySelector('[data-testid="candidate-top-1"]')!;
		expect(first.getAttribute('data-candidate-type')).toBe('supplier_invoice');
		expect(first.getAttribute('data-supplier-invoice-id')).toBe('55');
		expect(first.textContent).toContain('Garage Bel-Air SA');
		expect(first.textContent).toContain('FF-2026-17');
		expect(first.textContent).toContain('(480.00)');
		expect(row(1).querySelector('[data-testid="candidate-supplier-invoice-badge"]')?.textContent).toContain(
			'Facture fournisseur',
		);

		const second = row(2).querySelector('[data-testid="candidate-top-1"]')!;
		expect(second.textContent).toContain('#56');

		const client = row(3).querySelector('[data-testid="candidate-top-1"]')!;
		expect(client.getAttribute('data-candidate-type')).toBe('invoice');
		expect(client.getAttribute('data-invoice-id')).toBe('101');
		expect(client.textContent).toContain('INV-2026-101');
		expect(row(3).querySelector('[data-testid="candidate-supplier-invoice-badge"]')).toBeNull();
	});

	// T-b27 — le corps d'« Accepter » pour chaque type de candidate (facture client, règle,
	// facture fournisseur), dans un même lot, dans l'ordre de la sélection.
	it('T-b27 — « Accepter » envoie le type de chaque candidate, fournisseur compris', async () => {
		// Story 101-9c : le débit égale le total de la facture fournisseur (480), sans quoi la
		// ligne porterait « Écart à traiter » et retiendrait « Accepter ».
		const fournisseur = makeProposalWithCandidates(1, [supplierCandidate(55, 'FF-1', 'Garage')]);
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				{ ...fournisseur, transaction: { ...fournisseur.transaction, amount: '-480' } },
				makeProposalWithCandidates(2, [invoiceCandidate(101)]),
				makeProposalWithCandidates(3, [ruleCandidate(9, 3000)]),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const boxes = await view.findAllByTestId('tx-checkbox');
		for (const b of boxes) await fireEvent.click(b);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1);
		expect(mockApi.acceptProposals.mock.calls[0][0]).toBe(17);
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'supplier_invoice', bankTransactionId: 1, supplierInvoiceId: 55 },
			{ type: 'invoice', bankTransactionId: 2, invoiceId: 101 },
			{ type: 'rule', bankTransactionId: 3, ruleId: 9, counterpartyAccountId: 3000, vatCodeId: null },
		]);
	});

	// T-b39 — la `notice` est affichée À LA PLACE d'une proposition ; « Accepter » est grisé ;
	// le texte ne conseille pas de confirmer le lot et ne cite aucun numéro d'issue ; le numéro
	// de facture manquant est remplacé par #id.
	it('T-b39 — la notice remplace la proposition, Accepter grisé, sans « confirmez » ni numéro d’issue', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [noticeRow(5, 'FF-LOT-1'), noticeRow(6, null)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const notices = await view.findAllByTestId('proposal-notice');
		expect(notices).toHaveLength(2);
		expect(notices[0].getAttribute('data-notice-code')).toBe('supplier_invoice_in_payment_batch');
		expect(notices[0].textContent).toContain('FF-LOT-1');
		expect(notices[0].textContent).toContain('n° 12');
		expect(notices[1].textContent).toContain('#77');
		for (const n of notices) {
			const texte = (n.textContent ?? '').toLowerCase();
			expect(texte).not.toContain('confirm');
			expect(texte).not.toMatch(/#\d{3,}/);
			// fix-2348 (#2348) : une mise en garde et le manuel, sans geste.
			expect(texte).toContain('elle serait payée deux fois');
			expect(texte).toContain('« quel geste pour quel paiement »');
			expect(texte).not.toContain('annul');
		}
		expect(view.queryAllByTestId('candidate-top-1')).toHaveLength(0);
		expect(view.queryByText('Aucune correspondance')).toBeNull();
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		expect(view.getByTestId('reconciliation-accept-btn').hasAttribute('disabled')).toBe(true);
		expect(view.getByTestId('reconciliation-reject-btn').hasAttribute('disabled')).toBe(false);
	});

	// Story 33-1b (#926) — l'avis nomme par le numéro interne ; la candidate montre les deux.
	it('33-1b — l’avis dit le numéro interne, la candidate les deux numéros', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				noticeRow(5, 'ABC-LOT', 'FF-2026-005'),
				makeProposalWithCandidates(1, [supplierCandidate(55, 'ABC-17', 'Garage', 'FF-2026-017')]),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const [notice] = await view.findAllByTestId('proposal-notice');
		expect(notice.textContent).toContain('FF-2026-005');
		expect(notice.textContent).not.toContain('ABC-LOT');
		const [candidate] = await view.findAllByTestId('candidate-top-1');
		expect(candidate.textContent).toContain('FF-2026-017 (ABC-17)');
	});

	it('T-b39 — le repli de la notice et celui de la priorité égalent le catalogue fr-CH', () => {
		const texte = readFileSync(
			join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'),
			'utf-8',
		);
		const source = readFileSync(
			join('src/lib/features/reconciliation', 'ReconciliationProposals.svelte'),
			'utf-8',
		);
		for (const cle of [
			'reconciliation-labels-notice-supplier-invoice-in-batch',
			'reconciliation-labels-priority-hint',
			'reconciliation-labels-supplier-invoice-badge',
		]) {
			const valeur = texte
				.split('\n')
				.find((l) => l.startsWith(`${cle} = `))
				?.slice(cle.length + 3);
			expect(valeur, cle).toBeDefined();
			expect(source).toContain(valeur!.includes("'") ? `"${valeur}"` : `'${valeur}'`);
		}
	});
});

// ============================================================
// Story 120-1 (#2092) — la référence QR désigne une facture : la règle est écartée, l'avis le dit
// ============================================================

type EtatDesignee = 'open' | 'paid' | 'draft' | 'cancelled';

/** Une ligne de crédit sans candidate, dont la référence QR désigne la facture 88. */
function designatedRow(
	bankTransactionId: number,
	invoiceState: EtatDesignee,
	invoiceNumber: string | null,
): GetProposalsResponse['proposals'][number] {
	return {
		...makeProposalWithoutCandidate(bankTransactionId),
		notice: { code: 'invoice_designated_by_reference', invoiceId: 88, invoiceNumber, invoiceState },
	};
}

describe('ReconciliationProposals — facture désignée par la référence QR (Story 120-1)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it.each([
		['open', 'encore ouverte'],
		['paid', 'déjà payée'],
		['cancelled', 'annulée'],
		['draft', 'qui est un brouillon'],
	] as const)('état %s : l’avis dit le fait et l’état, sans diagnostic', async (etat, contenu) => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [designatedRow(5, etat, 'F-2026-0088')],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const notice = await view.findByTestId('proposal-notice');
		expect(notice.getAttribute('data-notice-code')).toBe('invoice_designated_by_reference');
		const texte = notice.textContent ?? '';
		expect(texte).toContain(`facture F-2026-0088, ${contenu}`);
		expect(texte).toContain('aucune règle d’affectation');
		// D4 : ni diagnostic ni numéro de compte (le manuel porte les gestes).
		expect(texte).not.toContain('deux fois');
		expect(texte.replace('F-2026-0088', '')).not.toMatch(/\d{4}/);
		// Une facture ouverte ou en brouillon n'est pas « déjà au journal » par ce paiement.
		expect(texte.includes('déjà au journal')).toBe(etat === 'paid' || etat === 'cancelled');

		const lien = within(notice).getByTestId('proposal-notice-invoice-link');
		expect(lien.getAttribute('href')).toBe('/invoices/88');
		expect(lien.textContent?.trim()).toBe('Ouvrir la facture');
		expect(view.queryByText('Aucune correspondance')).toBeNull();

		// Texte explicatif (décision de Guy du 2026-12-28) : le même pour les quatre états. Il dit
		// ce que cela signifie et où regarder ; le renvoi au manuel ne s'écrit qu'une fois.
		const explication = within(notice).getByTestId('proposal-notice-explanation').textContent ?? '';
		expect(explication).toContain('concerne peut-être cette facture.');
		expect(explication).toContain('sans tenir compte de la facture');
		expect(explication).toContain('chapitre « Réconciliation bancaire »');
		expect(texte.split('manuel').length - 1).toBe(1);
	});

	it('sans numéro, l’avis cite #id ; les quatre gestes restent actifs, Accepter grisé', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [designatedRow(5, 'draft', null)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const notice = await view.findByTestId('proposal-notice');
		expect(notice.textContent).toContain('facture #88,');
		for (const id of [
			'manual-match-button',
			'split-button',
			'link-settlement-button',
			'group-settlement-button',
		]) {
			expect(view.getByTestId(id).hasAttribute('disabled'), id).toBe(false);
		}
		await fireEvent.click(view.getByTestId('tx-checkbox'));
		expect(view.getByTestId('reconciliation-accept-btn').hasAttribute('disabled')).toBe(true);
	});

	it('les replis égalent le catalogue fr-CH', () => {
		const texte = readFileSync(
			join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'),
			'utf-8',
		);
		const source = readFileSync(
			join('src/lib/features/reconciliation', 'ReconciliationProposals.svelte'),
			'utf-8',
		);
		for (const fin of ['open', 'paid', 'cancelled', 'draft', 'link', 'explanation']) {
			const cle = `reconciliation-labels-notice-invoice-designated-${fin}`;
			const valeur = texte
				.split('\n')
				.find((l) => l.startsWith(`${cle} = `))
				?.slice(cle.length + 3);
			expect(valeur, cle).toBeDefined();
			expect(source, cle).toContain(`'${cle}'`);
			expect(source, cle).toContain(`'${valeur}'`);
		}
	});
});

// v0172-correctifs (#880, AC-C2, C-v0172b-11) — la date de la transaction en forme suisse,
// dans la cellule et dans le nom de sa case (V19, V20 ci-dessus).
describe('ReconciliationProposals — date de la transaction en forme suisse (v0172, #880)', () => {
	it('la cellule de date dit 15.05.2026, jamais 2026-05-15', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidate(1, 101, 1.0)],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const { findAllByTestId } = render(ReconciliationProposals, { bankAccountId: 17 });
		const [row] = await findAllByTestId('reconciliation-row');
		const cells = Array.from(row.querySelectorAll('td')).map((td) => td.textContent?.trim());
		expect(cells).toContain('15.05.2026');
		expect(row.textContent).not.toContain('2026-05-15');
	});
});

// Story 34-4 (#828, AC-5, AC-6) — la transaction qui semble déjà comptabilisée : l'avertissement
// sous la ligne, puis la confirmation avant Accepter, Écriture manuelle et Éclater — et, depuis
// la Story 35-4 (#1023), avant Rejeter.
describe('ReconciliationProposals — transaction déjà comptabilisée (Story 34-4, #828)', () => {
	const TEXTE_UNE =
		'Cette transaction semble déjà comptabilisée : une écriture non rapprochée du compte de la banque lui correspond. Rattachez-la (« Rattacher à une écriture existante ») plutôt que de passer une écriture : elle serait comptée deux fois.';
	const texteDes = (n: number) =>
		`Cette transaction semble déjà comptabilisée : ${n} écritures non rapprochées du compte de la banque lui correspondent. Rattachez-la (« Rattacher à une écriture existante ») plutôt que de passer une écriture : elle serait comptée deux fois.`;
	// Story 34-11b (#972, AC-10) : l'écriture du virement, rapprochée sur un autre compte, est
	// candidate — `matchedElsewhereCount` en est une partie ; le conseil est de la rattacher.
	const TEXTE_VIREMENT =
		'Cette transaction est probablement l’autre côté d’un virement entre vos comptes : l’écriture de ce virement est déjà rapprochée d’une transaction d’un autre de vos comptes bancaires. Rattachez-la à cette écriture (« Rattacher à une écriture existante ») plutôt que de passer une écriture : le virement serait compté deux fois.';
	const texteVirementDes = (n: number) =>
		`Cette transaction est probablement l’autre côté d’un virement entre vos comptes : ${n} écritures de virement sont déjà rapprochées de transactions d’autres de vos comptes bancaires. Rattachez-la à celle de son virement (« Rattacher à une écriture existante ») plutôt que de passer une écriture : le virement serait compté deux fois.`;
	// Revue P1 (B1-1) : (c′) compte à part les non rapprochées et les écritures de virement.
	const TEXTE_PARMI_UNE =
		'S’y ajoute l’écriture d’un virement, déjà rapprochée d’une transaction d’un autre de vos comptes bancaires : si cette transaction est l’autre côté de ce virement, c’est à elle qu’il faut la rattacher.';
	const texteParmiDes = (n: number) =>
		`S’y ajoutent ${n} écritures de virement, déjà rapprochées de transactions d’autres de vos comptes bancaires : si cette transaction est l’autre côté de l’un de ces virements, c’est à son écriture qu’il faut la rattacher.`;

	/**
	 * Une ligne avec candidate, et ses nombres (`null` : pas de champ). Story 74-2 (#1596) : un
	 * quatrième nombre, `providerPostedCount`, zéro s'il est omis.
	 */
	function signalee(
		id: number,
		compte: [number, number, number] | [number, number, number, number] | null,
		counterpartyName = 'ACME GMBH',
		journalEntryIds: number[] = [],
	): GetProposalsResponse['proposals'][number] {
		const p = makeProposalWithCandidate(id, 100 + id, 1.0);
		return {
			...p,
			transaction: { ...p.transaction, counterpartyName, details: '' },
			alreadyBooked: compte
				? {
						settlementCount: compte[0],
						entryCount: compte[1],
						matchedElsewhereCount: compte[2],
						providerPostedCount: compte[3] ?? 0,
						journalEntryIds,
					}
				: null,
		};
	}

	async function monter(proposals: GetProposalsResponse['proposals']) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	/** Le texte de l'avertissement de la transaction `id`, ou `null`. */
	function avertissement(view: Awaited<ReturnType<typeof monter>>, id: number): string | null {
		const el = view
			.queryAllByTestId('already-booked-warning')
			.find((e) => e.getAttribute('data-tx-id') === String(id));
		return el ? (el.textContent ?? '').trim() : null;
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		mockApi.rejectProposals.mockResolvedValue({ rejected: [], failed: [] } satisfies RejectResponse);
	});

	afterEach(() => cleanup());

	// ---------- AC-5 : l'avertissement, quatre cas ----------

	it('AC-5 aucun : alreadyBooked null ou trois zéros ⇒ aucun avertissement, jamais « 0 écriture »', async () => {
		const view = await monter([signalee(1, null), signalee(2, [0, 0, 0])]);
		expect(view.queryAllByTestId('already-booked-warning')).toHaveLength(0);
		expect(view.queryAllByTestId('already-booked-row')).toHaveLength(0);
		expect(document.body.textContent).not.toContain('0 écriture');
	});

	it('AC-5 (a) une écriture ⇒ la clé -one, texte complet, sous la ligne (M8)', async () => {
		const view = await monter([signalee(1, [0, 1, 0])]);
		expect(avertissement(view, 1)).toBe(TEXTE_UNE);
		// Sous la ligne : la rangée d'avertissement suit immédiatement celle de la transaction.
		const [ligne] = view.getAllByTestId('reconciliation-row');
		expect(ligne.nextElementSibling?.getAttribute('data-testid')).toBe('already-booked-row');
		expect(avertissement(view, 1)).not.toMatch(/#\d/);
	});

	it('AC-5 (a) plusieurs ⇒ la clé -other, avec le total règlements + écritures', async () => {
		const view = await monter([signalee(1, [1, 2, 0]), signalee(2, [1, 0, 0])]);
		expect(avertissement(view, 1)).toBe(texteDes(3));
		// Un seul règlement compte comme une seule écriture.
		expect(avertissement(view, 2)).toBe(TEXTE_UNE);
	});

	// Story 34-11b (#972, AC-10) — les cas (b′) et (c′), qui remplacent (b) et (c) de la 34-4.
	it('AC-10 (b′) toutes les candidates sont l’écriture d’un virement ⇒ la phrase du virement seule', async () => {
		const view = await monter([signalee(1, [0, 1, 1]), signalee(2, [0, 2, 2]), signalee(3, [1, 2, 3])]);
		expect(avertissement(view, 1)).toBe(TEXTE_VIREMENT);
		// Revue P2 (E2-3) : au pluriel quand plusieurs écritures de virement sont proposées.
		expect(avertissement(view, 2)).toBe(texteVirementDes(2));
		expect(avertissement(view, 3)).toBe(texteVirementDes(3));
		expect(avertissement(view, 1)).not.toContain('rejetez-la');
	});

	it('AC-10 (b′) k = 0, m = 1 (que le serveur ne rend pas) ⇒ la phrase du virement, jamais une ligne muette', async () => {
		const view = await monter([signalee(1, [0, 0, 1])]);
		expect(avertissement(view, 1)).toBe(TEXTE_VIREMENT);
	});

	// Revue P1 (B1-1) : (a) ne compte que les `k − m` non rapprochées ; les `m` écritures de
	// virement se disent à part, au singulier ou au pluriel — jamais « N non rapprochées » dont
	// « l'une » serait rapprochée.
	it('AC-10 (c′) d’autres candidates aussi ⇒ (a) des seules non rapprochées, puis les écritures de virement (M11)', async () => {
		const view = await monter([
			signalee(1, [0, 2, 1]),
			signalee(2, [1, 2, 2]),
			signalee(3, [0, 3, 1]),
		]);
		expect(avertissement(view, 1)).toBe(`${TEXTE_UNE} ${TEXTE_PARMI_UNE}`);
		expect(avertissement(view, 2)).toBe(`${TEXTE_UNE} ${texteParmiDes(2)}`);
		expect(avertissement(view, 3)).toBe(`${texteDes(2)} ${TEXTE_PARMI_UNE}`);
		expect(avertissement(view, 1)).not.toContain('rejetez-la');
	});

	// ---------- AC-6 : la confirmation ----------

	it('AC-6 Accepter, sélection avec une ligne signalée ⇒ confirmation qui la nomme ; Annuler n’appelle rien', async () => {
		const view = await monter([signalee(1, [0, 1, 0], 'Dubarde SàRL'), signalee(2, null)]);
		const cases = view.getAllByTestId('tx-checkbox');
		await fireEvent.click(cases[0]);
		await fireEvent.click(cases[1]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await view.findByTestId('already-booked-confirm');
		const items = view.getAllByTestId('already-booked-confirm-item');
		expect(items.map((i) => i.getAttribute('data-tx-id'))).toEqual(['1']);
		expect(items[0].textContent?.trim()).toBe('15.05.2026 · 100.00 CHF · Dubarde SàRL');
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();

		await fireEvent.click(view.getByTestId('already-booked-confirm-cancel'));
		await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(mockApi.rejectProposals).not.toHaveBeenCalled();
		expect(mockApi.manualMatchTransaction).not.toHaveBeenCalled();
	});

	it('AC-6 Accepter, Continuer quand même ⇒ le lot entier part, la ligne non signalée comprise', async () => {
		const view = await monter([signalee(1, [0, 1, 0]), signalee(2, null)]);
		const cases = view.getAllByTestId('tx-checkbox');
		await fireEvent.click(cases[0]);
		await fireEvent.click(cases[1]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		const [, items] = mockApi.acceptProposals.mock.calls[0];
		expect(items.map((i) => i.bankTransactionId).sort()).toEqual([1, 2]);
	});

	// #2370 (D2) — chaque élément nomme les écritures que SA ligne a montrées ; une ligne sans
	// écriture semblable, ou refusée d'avance (versement de prestataire), n'envoie pas le champ.
	it('#2370 Accepter joint à chaque ligne les écritures vues, champ omis sinon', async () => {
		const view = await monter([
			signalee(1, [0, 2, 0], undefined, [31, 30]),
			signalee(2, null),
			signalee(3, [0, 0, 0]),
			signalee(4, [0, 1, 1, 1], undefined, [40]),
		]);
		for (const c of view.getAllByTestId('tx-checkbox')) await fireEvent.click(c);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		const [, items] = mockApi.acceptProposals.mock.calls[0];
		expect(items).toEqual([
			{ type: 'invoice', bankTransactionId: 1, invoiceId: 101, acknowledgedEntryIds: [31, 30] },
			{ type: 'invoice', bankTransactionId: 2, invoiceId: 102 },
			{ type: 'invoice', bankTransactionId: 3, invoiceId: 103 },
			{ type: 'invoice', bankTransactionId: 4, invoiceId: 104 },
		]);
	});

	// #2370 (D4) — le refus : le bilan le dit, la ligne relue revient signalée, et *Accepter* passe
	// alors par la confirmation, avec les écritures relues.
	it('#2370 lot refusé : bilan, ligne relue signalée, puis confirmation et envoi de la liste relue', async () => {
		const view = await monter([signalee(1, [0, 0, 0])]);
		mockApi.acceptProposals.mockResolvedValueOnce({
			accepted: [],
			failed: [
				{
					bankTransactionId: 1,
					errorCode: 'RECONCILIATION_POSSIBLY_ALREADY_BOOKED',
					details: { journalEntryIds: [30] },
				},
			],
		});
		mockApi.getProposals.mockResolvedValue({
			proposals: [signalee(1, [0, 1, 0], undefined, [30])],
			hasMore: false,
		});
		await fireEvent.click(view.getByTestId('tx-checkbox'));
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(avertissement(view, 1)).toBe(TEXTE_UNE));
		expect(view.container.textContent).toContain('Rien n’a été enregistré : une écriture qui ressemble');
		expect(mockApi.acceptProposals.mock.calls[0][1][0]).not.toHaveProperty('acknowledgedEntryIds');

		await fireEvent.click(view.getByTestId('tx-checkbox'));
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1);
		await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(2));
		expect(mockApi.acceptProposals.mock.calls[1][1]).toEqual([
			{ type: 'invoice', bankTransactionId: 1, invoiceId: 101, acknowledgedEntryIds: [30] },
		]);
	});

	// #2370 (D4) — les trois fenêtres : fermée sur ce refus, la liste est relue une fois, et la
	// fenêtre se rouvre par la confirmation, sur la ligne relue.
	it.each([
		['manual-match-button', 'manual'],
		['split-button', 'split'],
		['group-settlement-button', 'group'],
	])('#2370 %s refusé : fenêtre fermée, liste relue, réouverture par la confirmation (« %s »)', async (bouton, modale) => {
		const view = await monter([signalee(1, null)]);
		await fireEvent.click(view.getByTestId(bouton));
		expect((await view.findByTestId('stub-modal-success')).getAttribute('data-seen')).toBe('');
		mockApi.getProposals.mockClear();
		mockApi.getProposals.mockResolvedValue({
			proposals: [signalee(1, [0, 1, 0], undefined, [30])],
			hasMore: false,
		});
		await fireEvent.click(view.getByTestId('stub-modal-stale'));
		await vi.waitFor(() => expect(avertissement(view, 1)).toBe(TEXTE_UNE));
		expect(mockApi.getProposals).toHaveBeenCalledTimes(1);
		expect(view.queryByTestId('stub-modal-success')).toBeNull();
		expect(view.queryByTestId('reconciliation-success')).toBeNull();

		await fireEvent.click(view.getByTestId(bouton));
		await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
		const rouverte = await view.findByTestId('stub-modal-success');
		expect(rouverte.getAttribute('data-modal')).toBe(modale);
		expect(rouverte.getAttribute('data-seen')).toBe('30');
	});

	it('AC-6 Accepter sans ligne signalée ⇒ aucun dialogue, le lot part aussitôt', async () => {
		const view = await monter([signalee(1, [0, 0, 0]), signalee(2, null)]);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(view.queryByTestId('already-booked-confirm')).toBeNull();
	});

	// Revue P1 (E1-3, A1-2) : chaque doublure porte le nom de sa modale (`data-modal`), si bien
	// que *Continuer quand même* doit rouvrir **le** geste demandé (mutation M9 : `manual` et
	// `split` intervertis dans `runGesture`).
	// Story 43-3 (#823, D1, AC1) — « Régler des factures… » entre dans la garde (geste `group`).
	it.each([
		['manual-match-button', 'manual'],
		['split-button', 'split'],
		['group-settlement-button', 'group'],
	])(
		'AC-6 %s sur une ligne signalée ⇒ confirmation ; Annuler n’ouvre rien ; Continuer ouvre la modale « %s » (M5, M9)',
		async (bouton, modale) => {
			const view = await monter([signalee(1, [0, 0, 1])]);
			await fireEvent.click(view.getByTestId(bouton));
			await view.findByTestId('already-booked-confirm');
			expect(view.queryByTestId('stub-modal-success')).toBeNull();
			await fireEvent.click(view.getByTestId('already-booked-confirm-cancel'));
			await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
			expect(view.queryByTestId('stub-modal-success')).toBeNull();
			expect(mockApi.manualMatchTransaction).not.toHaveBeenCalled();

			await fireEvent.click(view.getByTestId(bouton));
			await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
			const ouverte = await view.findByTestId('stub-modal-success');
			expect(ouverte.getAttribute('data-modal')).toBe(modale);
			expect(view.queryByTestId('already-booked-confirm')).toBeNull();
		},
	);

	it.each([
		['manual-match-button', 'manual'],
		['split-button', 'split'],
		['group-settlement-button', 'group'],
	])('AC-6 %s sur une ligne non signalée ⇒ la modale « %s » s’ouvre aussitôt', async (bouton, modale) => {
		const view = await monter([signalee(1, null)]);
		await fireEvent.click(view.getByTestId(bouton));
		const ouverte = await view.findByTestId('stub-modal-success');
		expect(ouverte.getAttribute('data-modal')).toBe(modale);
		expect(view.queryByTestId('already-booked-confirm')).toBeNull();
	});

	// Revue P1 (E1-6) : fermer la confirmation par Échap vaut *Annuler* — rien n'est appelé, et
	// le geste la rouvre ensuite (le geste en attente a bien été oublié).
	it('AC-6 Échap ferme la confirmation comme Annuler, et le geste la rouvre ensuite', async () => {
		const view = await monter([signalee(1, [0, 1, 0])]);
		await fireEvent.click(view.getByTestId('manual-match-button'));
		const dialogue = await view.findByTestId('already-booked-confirm');
		await fireEvent.keyDown(dialogue, { key: 'Escape' });
		await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
		expect(view.queryByTestId('stub-modal-success')).toBeNull();
		expect(mockApi.manualMatchTransaction).not.toHaveBeenCalled();
		await fireEvent.click(view.getByTestId('manual-match-button'));
		await view.findByTestId('already-booked-confirm');
	});

	// Story 35-4 (#1023, AC1, AC2) — *Rejeter* passe par la confirmation dès que la sélection
	// contient une ligne signalée (remplace « AC-6 Rejeter une ligne signalée ⇒ aucune
	// confirmation » de la 34-4). L'intro dit le geste et sa portée : le nombre de lignes COCHÉES.
	const INTRO_ECRITURE =
		'Chaque transaction ci-dessous semble déjà comptabilisée (voir l’avertissement de sa ligne). Continuer passerait une écriture pour un mouvement qui est peut-être déjà aux livres : il serait compté deux fois.';
	const INTRO_REJET_UNE =
		'Chaque transaction ci-dessous semble déjà comptabilisée. Rejeter retire la transaction cochée de la liste sans passer d’écriture : si elle est un mouvement réel qui n’est pas encore aux livres, il y manquera ; si elle y est déjà, rattachez-la plutôt (« Rattacher à une écriture existante »). Un rejet s’annule depuis le détail de son import (« Annuler le rejet »).';
	const introRejetDes = (n: number) =>
		`Chaque transaction ci-dessous semble déjà comptabilisée. Rejeter retire les ${n} transactions cochées de la liste sans passer d’écriture : si l’une est un mouvement réel qui n’est pas encore aux livres, il y manquera ; si elle y est déjà, rattachez-la plutôt (« Rattacher à une écriture existante »). Un rejet s’annule depuis le détail de son import (« Annuler le rejet »).`;

	/** Coche les lignes d'indices `indices`, puis clique *Rejeter*. */
	async function cocherEtRejeter(view: Awaited<ReturnType<typeof monter>>, indices: number[]) {
		const cases = view.getAllByTestId('tx-checkbox');
		for (const i of indices) await fireEvent.click(cases[i]);
		await fireEvent.click(view.getByTestId('reconciliation-reject-btn'));
	}

	it('AC1 Rejeter, une ligne signalée parmi deux cochées ⇒ confirmation qui ne nomme qu’elle, intro du rejet au pluriel ; Annuler n’appelle rien (M1, M3, M6, M7, M8)', async () => {
		const view = await monter([signalee(1, [0, 1, 0], 'Dubarde SàRL'), signalee(2, null)]);
		await cocherEtRejeter(view, [0, 1]);
		await view.findByTestId('already-booked-confirm');
		const items = view.getAllByTestId('already-booked-confirm-item');
		expect(items.map((i) => i.getAttribute('data-tx-id'))).toEqual(['1']);
		expect(view.getByTestId('already-booked-confirm-intro').textContent?.trim()).toBe(
			introRejetDes(2),
		);
		expect(view.getByTestId('already-booked-confirm-continue').textContent?.trim()).toBe(
			'Rejeter quand même',
		);
		expect(mockApi.rejectProposals).not.toHaveBeenCalled();

		await fireEvent.click(view.getByTestId('already-booked-confirm-cancel'));
		await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
		expect(mockApi.rejectProposals).not.toHaveBeenCalled();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(view.queryByTestId('stub-modal-success')).toBeNull();
	});

	it('AC1 Rejeter, une seule ligne cochée et signalée ⇒ intro du rejet au singulier (M8)', async () => {
		const view = await monter([signalee(1, [0, 1, 0]), signalee(2, null)]);
		await cocherEtRejeter(view, [0]);
		await view.findByTestId('already-booked-confirm');
		expect(view.getByTestId('already-booked-confirm-intro').textContent?.trim()).toBe(
			INTRO_REJET_UNE,
		);
	});

	// Story 58-6 (#1093) : les bornes du compte. Deux cas (1 cochée → 1, 2 cochées → 2) ne
	// distinguent pas un nombre plafonné à 2 d'un nombre exact : trois cochées, dont une seule
	// signalée, le font ; et toutes les lignes cochées signalées nomment autant d'éléments qu'il y
	// en a.
	it('AC1 Rejeter, une signalée parmi trois cochées ⇒ intro « 3 transactions cochées », un seul élément nommé (#1093)', async () => {
		const view = await monter([signalee(1, null), signalee(2, [0, 1, 0]), signalee(3, null)]);
		await cocherEtRejeter(view, [0, 1, 2]);
		await view.findByTestId('already-booked-confirm');
		expect(
			view.getAllByTestId('already-booked-confirm-item').map((i) => i.getAttribute('data-tx-id')),
		).toEqual(['2']);
		expect(view.getByTestId('already-booked-confirm-intro').textContent?.trim()).toBe(
			introRejetDes(3),
		);
	});

	it.each([2, 3])(
		'AC1 Rejeter, les %i lignes cochées toutes signalées ⇒ autant d’éléments nommés, intro du rejet au pluriel (#1093)',
		async (n) => {
			const ids = Array.from({ length: n }, (_, i) => i + 1);
			const view = await monter(ids.map((id) => signalee(id, [0, 1, 0])));
			await cocherEtRejeter(
				view,
				ids.map((_, i) => i),
			);
			await view.findByTestId('already-booked-confirm');
			expect(
				view.getAllByTestId('already-booked-confirm-item').map((i) => i.getAttribute('data-tx-id')),
			).toEqual(ids.map(String));
			expect(view.getByTestId('already-booked-confirm-intro').textContent?.trim()).toBe(
				introRejetDes(n),
			);
		},
	);

	it('AC1 Rejeter, Rejeter quand même ⇒ toute la sélection part, la ligne non signalée comprise ; aucune modale (M5, M9)', async () => {
		const view = await monter([signalee(1, [0, 1, 0]), signalee(2, null)]);
		await cocherEtRejeter(view, [0, 1]);
		await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
		await vi.waitFor(() => expect(mockApi.rejectProposals).toHaveBeenCalledTimes(1));
		const [compte, ids] = mockApi.rejectProposals.mock.calls[0];
		expect(compte).toBe(17);
		expect([...ids].sort()).toEqual([1, 2]);
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(view.queryByTestId('stub-modal-success')).toBeNull();
		await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
	});

	// #1094 — un double clic sur *Rejeter quand même* ne rejette qu'une fois : `confirmGesture` consomme
	// le geste (`pendingGesture = null`) avant de lancer le lot ; le second clic le trouve vide.
	it('Rejeter quand même cliqué deux fois de suite ⇒ un seul rejet part (#1094, M2)', async () => {
		const view = await monter([signalee(1, [0, 1, 0]), signalee(2, null)]);
		await cocherEtRejeter(view, [0, 1]);
		const continuer = await view.findByTestId('already-booked-confirm-continue');
		// Les deux clics partent avant tout tour de boucle : le second arrive sur le même nœud.
		await Promise.all([fireEvent.click(continuer), fireEvent.click(continuer)]);
		await vi.waitFor(() => expect(mockApi.rejectProposals).toHaveBeenCalledTimes(1));
		await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
		expect(mockApi.rejectProposals).toHaveBeenCalledTimes(1);
	});

	// #1094 — un lot qui n'aboutit qu'en partie, après confirmation : le compteur dit 1, la ligne
	// refusée est nommée par son libellé et sa cause en clair, jamais par son code (M3).
	it('Rejeter quand même, lot partiel ⇒ compteur 1 et la ligne refusée nommée, sans son code (#1094, M3)', async () => {
		mockApi.rejectProposals.mockResolvedValue({
			rejected: [{ bankTransactionId: 1, rejectedAt: '2026-05-15T00:00:00Z' }],
			failed: [{ bankTransactionId: 2, errorCode: 'RECONCILIATION_ALREADY_RECONCILED', details: null }],
		} satisfies RejectResponse);
		const view = await monter([signalee(1, [0, 1, 0]), signalee(2, null, 'AUTRE SARL')]);
		await cocherEtRejeter(view, [0, 1]);
		await fireEvent.click(await view.findByTestId('already-booked-confirm-continue'));
		const item = await view.findByTestId('reconciliation-failed-item');
		expect(item.getAttribute('data-tx-id')).toBe('2');
		expect(item.textContent).toContain('AUTRE SARL');
		expect(item.textContent).toContain('Cette transaction est déjà réconciliée.');
		expect(item.textContent).not.toContain('RECONCILIATION_ALREADY_RECONCILED');
		expect(view.getAllByTestId('reconciliation-failed-item')).toHaveLength(1);
		expect(view.getByTestId('reconciliation-success').textContent?.replace(/\s+/g, ' ').trim()).toBe(
			'1 opération(s) réussie(s).',
		);
	});

	it.each([
		['Échap', 'escape'],
		['le X', 'x'],
	])('AC1 Rejeter : %s ferme la confirmation comme Annuler, rien n’est rejeté', async (_nom, geste) => {
		const view = await monter([signalee(1, [0, 1, 0])]);
		await cocherEtRejeter(view, [0]);
		const dialogue = await view.findByTestId('already-booked-confirm');
		if (geste === 'escape') {
			await fireEvent.keyDown(dialogue, { key: 'Escape' });
		} else {
			await fireEvent.click(within(dialogue).getByRole('button', { name: 'Fermer' }));
		}
		await vi.waitFor(() => expect(view.queryByTestId('already-booked-confirm')).toBeNull());
		expect(mockApi.rejectProposals).not.toHaveBeenCalled();
		// La sélection est intacte : *Rejeter* rouvre la confirmation.
		await fireEvent.click(view.getByTestId('reconciliation-reject-btn'));
		await view.findByTestId('already-booked-confirm');
	});

	it('AC2 Rejeter sans ligne signalée ⇒ aucun dialogue, le rejet part aussitôt (M2)', async () => {
		const view = await monter([signalee(1, [0, 0, 0]), signalee(2, null)]);
		await cocherEtRejeter(view, [0, 1]);
		await vi.waitFor(() => expect(mockApi.rejectProposals).toHaveBeenCalledTimes(1));
		expect([...mockApi.rejectProposals.mock.calls[0][1]].sort()).toEqual([1, 2]);
		expect(view.queryByTestId('already-booked-confirm')).toBeNull();
	});

	// Story 35-4 (AC3, M3) — les gestes qui passent une écriture gardent leur intro et leur bouton.
	it.each([['reconciliation-accept-btn'], ['manual-match-button'], ['split-button']])(
		'AC3 %s sur une ligne signalée ⇒ l’intro d’écriture et « Continuer quand même »',
		async (bouton) => {
			const view = await monter([signalee(1, [0, 1, 0])]);
			if (bouton === 'reconciliation-accept-btn') {
				await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
			}
			await fireEvent.click(view.getByTestId(bouton));
			await view.findByTestId('already-booked-confirm');
			expect(view.getByTestId('already-booked-confirm-intro').textContent?.trim()).toBe(
				INTRO_ECRITURE,
			);
			expect(view.getByTestId('already-booked-confirm-continue').textContent?.trim()).toBe(
				'Continuer quand même',
			);
		},
	);

	it('AC-6 Rattacher à une écriture existante sur une ligne signalée ⇒ aucune confirmation', async () => {
		const view = await monter([signalee(1, [0, 1, 0])]);
		await fireEvent.click(view.getByTestId('link-settlement-button'));
		const ouverte = await view.findByTestId('stub-modal-success');
		expect(ouverte.getAttribute('data-modal')).toBe('link');
		expect(view.queryByTestId('already-booked-confirm')).toBeNull();
	});

	// Story 35-4 (#1024, AC4) — la liste est relue pendant la confirmation (ici, « Afficher aussi
	// les plus anciennes », cliqué derrière la modale : jsdom ne la voit pas ; un navigateur ne le
	// permet pas, cf. l'E2E `reconciliation-already-booked-reject.spec.ts`) et la ligne en a
	// disparu. La relecture referme la confirmation : elle ne peut plus être validée sur des
	// lignes périmées. Remplace le test « Continuer ne rouvre pas le geste… » de la 34-4 (revue P2,
	// B2-5), où la confirmation réapparaissait ouverte et *Continuer* ne faisait rien.
	// Story 58-6 (#1088) : les CINQ gestes, *Régler des factures…* (`group`, 43-3) compris. Ce
	// test est le filet sous `confirmGesture`, qui ne relit plus la ligne dans `proposals` : il
	// suppose qu'une relecture referme toujours la confirmation, et c'est ici qu'on l'éprouve.
	it.each([
		['reconciliation-accept-btn', true],
		['reconciliation-reject-btn', true],
		['manual-match-button', false],
		['split-button', false],
		['group-settlement-button', false],
	])(
		'AC4 %s : une relecture de la liste referme la confirmation, sans geste (M4)',
		async (bouton, cocher) => {
			mockApi.getProposals
				.mockResolvedValueOnce({
					proposals: [signalee(1, [0, 1, 0])],
					hasMore: true,
				} satisfies GetProposalsResponse)
				.mockResolvedValue({
					proposals: [signalee(2, null)],
					hasMore: false,
				} satisfies GetProposalsResponse);
			const view = render(ReconciliationProposals, { bankAccountId: 17 });
			await view.findAllByTestId('reconciliation-row');
			if (cocher) await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
			await fireEvent.click(view.getByTestId(bouton));
			await view.findByTestId('already-booked-confirm');
			await fireEvent.click(view.getByTestId('reconciliation-show-older-btn'));
			await vi.waitFor(() =>
				expect(
					view.getAllByTestId('reconciliation-row').map((r) => r.getAttribute('data-tx-id')),
				).toEqual(['2']),
			);
			await tick();
			expect(view.queryByTestId('already-booked-confirm')).toBeNull();
			expect(mockApi.getProposals).toHaveBeenCalledTimes(2);
			expect(mockApi.acceptProposals).not.toHaveBeenCalled();
			expect(mockApi.rejectProposals).not.toHaveBeenCalled();
			expect(view.queryByTestId('stub-modal-success')).toBeNull();
		},
	);
});

// Story 74-2 (#1596, D6, AC10) — la réception d'un versement de prestataire déjà comptabilisée
// (`providerPostedCount > 0`) : le serveur refuse les gestes d'écriture ; l'écran le dit d'avance.
// Forme « versement » de l'avertissement, *Écriture manuelle*, *Éclater* et *Régler des
// factures…* désactivés (`aria-describedby` vers l'avertissement), *Accepter* sans
// confirmation pour une ligne seulement « versement » (le serveur la rend dans `failed[]`),
// *Rejeter* avec sa confirmation.
describe('ReconciliationProposals — versement de prestataire déjà comptabilisé (Story 74-2, #1596)', () => {
	const VERSEMENT_UNE =
		'La réception de ce versement est déjà comptabilisée : l’écriture du versement, passée par la revue de son prestataire, est rapprochée de son côté prestataire. Kesh refuse d’en passer une seconde : rattachez cette transaction à cette écriture (« Rattacher à une écriture existante »).';
	const versementDes = (n: number) =>
		`La réception de ce versement est déjà comptabilisée : ${n} écritures de versement, passées par la revue de leur prestataire, sont rapprochées de leur côté prestataire. Kesh refuse d’en passer une autre : rattachez cette transaction à celle de son versement (« Rattacher à une écriture existante »).`;
	const NON_RAPPROCHEE_UNE =
		'Cette transaction semble déjà comptabilisée : une écriture non rapprochée du compte de la banque lui correspond. Rattachez-la (« Rattacher à une écriture existante ») plutôt que de passer une écriture : elle serait comptée deux fois.';

	/** Une ligne avec candidate et ses quatre nombres (`null` : pas de champ). */
	function ligne(
		id: number,
		compte: [number, number, number, number] | null,
	): GetProposalsResponse['proposals'][number] {
		const p = makeProposalWithCandidate(id, 100 + id, 1.0);
		return {
			...p,
			alreadyBooked: compte
				? {
						settlementCount: compte[0],
						entryCount: compte[1],
						matchedElsewhereCount: compte[2],
						providerPostedCount: compte[3],
						journalEntryIds: [],
					}
				: null,
		};
	}

	async function monter(proposals: GetProposalsResponse['proposals']) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	/** L'élément de la transaction `id` portant `testId`. */
	function de(view: Awaited<ReturnType<typeof monter>>, testId: string, id: number): HTMLElement {
		const el = view
			.queryAllByTestId(testId)
			.find((e) => e.getAttribute('data-tx-id') === String(id));
		if (!el) throw new Error(`${testId} absent pour ${id}`);
		return el;
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		mockApi.rejectProposals.mockResolvedValue({ rejected: [], failed: [] } satisfies RejectResponse);
	});

	afterEach(() => cleanup());

	it('l’avertissement prend la forme « versement », au singulier, au pluriel, et après la phrase (a)', async () => {
		const view = await monter([ligne(1, [0, 1, 1, 1]), ligne(2, [0, 2, 2, 2]), ligne(3, [0, 2, 1, 1])]);
		expect(de(view, 'already-booked-warning', 1).textContent?.trim()).toBe(VERSEMENT_UNE);
		expect(de(view, 'already-booked-warning', 2).textContent?.trim()).toBe(versementDes(2));
		expect(de(view, 'already-booked-warning', 3).textContent?.trim()).toBe(
			`${NON_RAPPROCHEE_UNE} ${VERSEMENT_UNE}`,
		);
	});

	it.each(['manual-match-button', 'split-button', 'group-settlement-button'])(
		'%s est désactivé sur la ligne « versement », et l’avertissement sous la ligne, qu’il désigne, dit pourquoi',
		async (bouton) => {
			const view = await monter([ligne(1, [0, 1, 1, 1]), ligne(2, [0, 1, 1, 0])]);
			const b = de(view, bouton, 1) as HTMLButtonElement;
			expect(b.disabled).toBe(true);
			// Story 116-4b (D2) — plus de bulle : un bouton éteint ne reçoit pas la souris.
			expect(b.hasAttribute('title')).toBe(false);
			const decrit = b.getAttribute('aria-describedby');
			expect(decrit).not.toBeNull();
			expect(document.getElementById(decrit!)).toBe(de(view, 'already-booked-warning', 1));
			expect(document.getElementById(decrit!)?.textContent?.trim()).toBe(VERSEMENT_UNE);
			await fireEvent.click(b);
			expect(view.queryByTestId('already-booked-confirm')).toBeNull();
			expect(view.queryByTestId('stub-modal-success')).toBeNull();
			// Sonde : la ligne d'un virement ordinaire (providerPostedCount = 0) garde son bouton.
			const autre = de(view, bouton, 2) as HTMLButtonElement;
			expect(autre.disabled).toBe(false);
			expect(autre.getAttribute('title')).toBeNull();
			expect(autre.getAttribute('aria-describedby')).toBeNull();
		},
	);

	it('Rattacher à une écriture existante reste actif sur la ligne « versement » et ouvre sa modale', async () => {
		const view = await monter([ligne(1, [0, 1, 1, 1])]);
		const b = de(view, 'link-settlement-button', 1) as HTMLButtonElement;
		expect(b.disabled).toBe(false);
		await fireEvent.click(b);
		expect((await view.findByTestId('stub-modal-success')).getAttribute('data-modal')).toBe('link');
		expect(view.queryByTestId('already-booked-confirm')).toBeNull();
	});

	it('Accepter, une ligne seulement « versement » cochée ⇒ aucune confirmation, le lot part (le serveur la refusera)', async () => {
		const view = await monter([ligne(1, [0, 1, 1, 1]), ligne(2, null)]);
		const cases = view.getAllByTestId('tx-checkbox');
		await fireEvent.click(cases[0]);
		await fireEvent.click(cases[1]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(view.queryByTestId('already-booked-confirm')).toBeNull();
		const [, items] = mockApi.acceptProposals.mock.calls[0];
		expect(items.map((i) => i.bankTransactionId).sort()).toEqual([1, 2]);
	});

	it('Accepter, une ligne « versement » et une ligne signalée ordinaire ⇒ la confirmation ne nomme que la seconde', async () => {
		const view = await monter([ligne(1, [0, 1, 1, 1]), ligne(2, [0, 1, 0, 0])]);
		const cases = view.getAllByTestId('tx-checkbox');
		await fireEvent.click(cases[0]);
		await fireEvent.click(cases[1]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await view.findByTestId('already-booked-confirm');
		expect(
			view.getAllByTestId('already-booked-confirm-item').map((i) => i.getAttribute('data-tx-id')),
		).toEqual(['2']);
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
	});

	it('sonde — Rejeter, la même ligne « versement » cochée ⇒ la confirmation du rejet reste', async () => {
		const view = await monter([ligne(1, [0, 1, 1, 1])]);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-reject-btn'));
		await view.findByTestId('already-booked-confirm');
		expect(
			view.getAllByTestId('already-booked-confirm-item').map((i) => i.getAttribute('data-tx-id')),
		).toEqual(['1']);
		expect(view.getByTestId('already-booked-confirm-continue').textContent?.trim()).toBe(
			'Rejeter quand même',
		);
		expect(mockApi.rejectProposals).not.toHaveBeenCalled();
	});

	it('le refus du lot s’affiche par son libellé, non par son code', async () => {
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: 1,
					errorCode: 'RECONCILIATION_ALREADY_POSTED_BY_PROVIDER',
					details: { journalEntryId: 9 },
				},
			],
		} satisfies AcceptResponse);
		const view = await monter([ligne(1, [0, 1, 1, 1])]);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		const item = await view.findByTestId('reconciliation-failed-item');
		expect(item.textContent).toContain('« Rattacher à une écriture existante »');
		expect(item.textContent).not.toContain('Refus non reconnu');
	});
});

// Revue P3 de la 116-2a (M1) — la fenêtre du groupe ne se ferme plus pendant l'envoi : la relecture
// différée de la 48-14 (#1262) n'a plus d'objet. Restent les deux fins de la fenêtre, dans l'ordre
// réel de leurs appels : une seule relecture, et le bilan de ce geste seul.
describe('ReconciliationProposals — la fenêtre du groupe se ferme : une relecture, son bilan', () => {
	const ligne = (id: number) => makeProposalWithCandidate(id, 100 + id, 1.0);

	async function monter(proposals = [ligne(1), ligne(2)]) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	/** Laisse passer les microtâches et un rendu. */
	async function laisser(): Promise<void> {
		await new Promise((res) => setTimeout(res, 0));
		await tick();
	}

	/** Le bilan affiché, blancs réduits. */
	function bilan(view: Awaited<ReturnType<typeof monter>>): string {
		return (view.getByTestId('reconciliation-success').textContent ?? '').replace(/\s+/g, ' ').trim();
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});

	afterEach(() => cleanup());

	// Revue P2, L2 et L3 : les échecs d'un lot restent ; le compte de ses succès tombe.
	it('après un lot en partie refusé, paiement non abouti : les échecs restent, le succès ancien tombe', async () => {
		const view = await monter();
		const cases = view.getAllByTestId('tx-checkbox');
		await fireEvent.click(cases[0]);
		await fireEvent.click(cases[1]);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [{ bankTransactionId: 1, journalEntryId: 9, invoiceId: 101 }],
			failed: [{ bankTransactionId: 2, errorCode: 'RECONCILIATION_ALREADY_RECONCILED', details: null }],
		} as never);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(bilan(view)).toContain('1 opération(s) réussie(s).'));
		expect(view.container.textContent).toContain('Échecs partiels');
		await fireEvent.click(view.getAllByTestId('group-settlement-button')[0]);
		await view.findByTestId('stub-modal-success');
		await fireEvent.click(view.getByTestId('stub-group-close-then-stale'));
		await vi.waitFor(() => expect(view.queryByTestId('reconciliation-success')).toBeNull());
		await laisser();
		expect(view.container.textContent).toContain('Échecs partiels');
	});

	it('fenêtre du groupe fermée sur un refus : la liste est relue une fois, aucun succès annoncé', async () => {
		const view = await monter();
		await fireEvent.click(view.getAllByTestId('group-settlement-button')[0]);
		await view.findByTestId('stub-modal-success');
		const avant = mockApi.getProposals.mock.calls.length;
		await fireEvent.click(view.getByTestId('stub-group-close-then-stale'));
		await laisser();
		await laisser();
		expect(mockApi.getProposals).toHaveBeenCalledTimes(avant + 1);
		expect(view.queryByTestId('reconciliation-success')).toBeNull();
	});

	it('fenêtre du groupe fermée sur un succès : une seule relecture, bilan de ce règlement', async () => {
		const view = await monter();
		await fireEvent.click(view.getAllByTestId('group-settlement-button')[0]);
		await view.findByTestId('stub-modal-success');
		const avant = mockApi.getProposals.mock.calls.length;
		await fireEvent.click(view.getByTestId('stub-group-success-then-close'));
		await vi.waitFor(() => expect(bilan(view)).toContain('1 opération(s) réussie(s).'));
		await laisser();
		expect(mockApi.getProposals).toHaveBeenCalledTimes(avant + 1);
	});
});

// Story 56-3 (AC-10, R1) — la contrepartie d'une proposition par règle ouvre le grand livre de l'exercice
// de la TRANSACTION, à la date que prendra l'écriture (`valueDate ?? bookingDate`, `accept_one_rule`) ;
// rien n'est surligné (la proposition n'est pas comptabilisée). Le texte de la candidate est inchangé.
describe('ReconciliationProposals — la contrepartie d’une règle ouvre le grand livre (Story 56-3, AC-10)', () => {
	const exercice = (id: number, y: number): FiscalYearResponse =>
		({ id, name: String(y), startDate: `${y}-01-01`, endDate: `${y}-12-31`, status: 'Open' }) as FiscalYearResponse;

	beforeEach(() => {
		vi.clearAllMocks();
		resetLinkPeriodCache();
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		vi.mocked(listFiscalYears).mockResolvedValue([exercice(1, 2026), exercice(2, 2027)]);
	});
	afterEach(() => authState.clearSession({ broadcast: false }));

	function monter(candidate: Candidate, bookingDate: string, valueDate: string | null) {
		const p = makeProposalWithCandidates(42, [candidate]);
		mockApi.getProposals.mockResolvedValue({
			proposals: [{ ...p, transaction: { ...p.transaction, bookingDate, valueDate } }],
			hasMore: false,
		} satisfies GetProposalsResponse);
		return render(ReconciliationProposals, { bankAccountId: 17 });
	}

	async function lien(v: ReturnType<typeof monter>) {
		await waitFor(() => expect(v.getByTestId('candidate-rule-counterparty-link-42').tagName).toBe('A'));
		return v.getByTestId('candidate-rule-counterparty-link-42');
	}

	it('comptabilisée le 30.12, valorisée le 2.1 : l’exercice suivant (mutation : bookingDate seule)', async () => {
		const v = monter(ruleCandidate(9, 3000), '2026-12-30', '2027-01-02');
		const a = await lien(v);
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=3000&from=2027-01-01&to=2027-12-31');
		expect(a.textContent).toBe('3000 Ventes');
	});

	it('sans date de valeur : l’exercice de la date de comptabilisation', async () => {
		const v = monter(ruleCandidate(9, 3000), '2026-12-30', null);
		expect((await lien(v)).getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=3000&from=2026-01-01&to=2026-12-31',
		);
	});

	it('contrepartie sans nom : `#id`, lié (D3)', async () => {
		const v = monter({ ...ruleCandidate(9, 3000), counterpartyAccountName: null }, '2026-05-15', null);
		const a = await lien(v);
		expect(a.textContent).toBe('#3000');
	});

	it('contrepartie nulle : du texte, sans lien', async () => {
		const v = monter({ ...ruleCandidate(9, 3000), counterpartyAccountId: null, counterpartyAccountName: null }, '2026-05-15', null);
		await v.findByTestId('candidate-top-1');
		await new Promise((r) => setTimeout(r, 20));
		expect(v.getByTestId('candidate-top-1').querySelector('a')).toBeNull();
	});

	it('(filet) le textContent de candidate-top-1 est inchangé, lien posé', async () => {
		const v = monter(ruleCandidate(9, 3000), '2026-05-15', null);
		await lien(v);
		const top = v.getByTestId('candidate-top-1');
		// Relevé sur le composant d'avant la story (2026-11-28, même cas). Les blancs du source, que l'écran réduit
		// à une espace, ne comptent plus (Story 116-4b : le tableau est d'un cran plus à droite dans le fichier).
		expect(top.textContent?.replace(/\s+/g, ' ')).toBe('Dubois → 3000 Ventes');
		expect(top.getAttribute('data-candidate-type')).toBe('rule');
		expect(top.getAttribute('data-rule-id')).toBe('9');
	});
});

// ============================================================
// Story 71-2b (#1020) — les montants de la ligne à deux décimales
// ============================================================
describe('ReconciliationProposals — montants à deux décimales (Story 71-2b, #1020)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});
	afterEach(() => {
		cleanup();
	});

	function ligneMontant(montant: string, counterpartyName: string | null = 'ACME GMBH') {
		const p = makeProposalWithCandidate(1, 101, 1.0, {
			invoiceAmount: '600',
			invoiceTotalTtc: '1000',
		});
		return { ...p, transaction: { ...p.transaction, amount: montant, counterpartyName, details: '' } };
	}

	async function rendre(proposals: GetProposalsResponse['proposals']) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	it('la cellule Montant : -1450 → -1’450.00 CHF, -612.3 → -612.30 CHF', async () => {
		const a = ligneMontant('-1450');
		const b = { ...ligneMontant('-612.3'), bankTransactionId: 2 };
		const { findAllByTestId } = await rendre([a, b]);
		const cellules = (await findAllByTestId('reconciliation-row')).map(
			(tr) => tr.querySelector('td.text-right')?.textContent?.trim() ?? '',
		);
		expect(cellules).toEqual(['-1’450.00 CHF', '-612.30 CHF']);
	});

	it('une fraction de centime reste à quatre décimales, une chaîne illisible telle quelle', async () => {
		const a = ligneMontant('0.0050');
		const b = { ...ligneMontant('abc'), bankTransactionId: 2 };
		const { findAllByTestId } = await rendre([a, b]);
		const cellules = (await findAllByTestId('reconciliation-row')).map(
			(tr) => tr.querySelector('td.text-right')?.textContent?.trim() ?? '',
		);
		expect(cellules).toEqual(['0.0050 CHF', 'abc CHF']);
	});

	it('le nom accessible de la case dit le montant à deux décimales, avec et sans contrepartie', async () => {
		const a = ligneMontant('-1450');
		const b = { ...ligneMontant('-612.3', null), bankTransactionId: 2 };
		const { getByRole } = await rendre([a, b]);
		expect(
			getByRole('checkbox', {
				name: 'Sélectionner la transaction du 15.05.2026, -1’450.00 CHF, ACME GMBH',
			}),
		).toBeTruthy();
		expect(
			getByRole('checkbox', { name: 'Sélectionner la transaction du 15.05.2026, -612.30 CHF' }),
		).toBeTruthy();
	});

	it('la candidate : 600 → 600.00, total d’origine 1000 → 1’000.00', async () => {
		const { findByTestId } = await rendre([ligneMontant('600')]);
		const top = await findByTestId('candidate-top-1');
		expect(top.textContent).toContain('(600.00, reste dû sur 1’000.00)');
	});
});

// Story 82-5b (AC-3, AC-4, AC-8) — le code TVA d'un candidat de règle : le composant partagé
// sous le candidat de tête, un choix par transaction (clé absente = aucun choix), `vatCodeId`
// dans le corps `rule`, la remise à zéro au rechargement, les avertissements du lot.
// ⚠️ Aucun nom de code écrit en dur (81-1c) : codes retrouvés par genre, catégorie et chiffre.
describe('ReconciliationProposals — le code TVA d’une règle (Story 82-5b)', () => {
	const JEU = jeuSuisse();
	const VENTE = JEU.find((c) => c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null)!;
	const HORS_CHAMP = JEU.find((c) => c.kind === 'outside')!;
	const vat = {
		status: 'coded' as const,
		vatCodeId: VENTE.id,
		code: VENTE.code,
		label: VENTE.label,
		source: 'account' as const,
		method: 'effective' as const,
		taxLine: { accountId: 2200, amount: '7.50', computed: true as const },
		baseAmount: '92.50',
		category: 'normal',
		role: 'VatPayable',
	};

	beforeEach(() => {
		vi.clearAllMocks();
		vi.mocked(listVatCodes).mockResolvedValue(JEU);
		vi.mocked(getVatSettings).mockResolvedValue({
			registrations: [{ id: 1, registeredFrom: '2020-01-01', registeredTo: null, vatNumber: 'CHE000000000' }],
			years: [],
			rules: {},
		} as never);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 501,
					score: { total: 1, amountScore: 0, referenceScore: 0, contactScore: 0 },
					warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '7.50', found: '7.55' }],
				},
			],
			failed: [],
		} satisfies AcceptResponse);
	});

	async function rendreDeuxRegles() {
		mockApi.getProposals.mockResolvedValue({
			proposals: [
				makeProposalWithCandidates(1, [{ ...ruleCandidate(9, 3000), vat }]),
				makeProposalWithCandidates(2, [{ ...ruleCandidate(9, 3000), vat }]),
			],
			hasMore: false,
		} satisfies GetProposalsResponse);
		return render(ReconciliationProposals, { bankAccountId: 17 });
	}

	it('la ligne sous le candidat de tête ; un choix par transaction ; vatCodeId dans chaque corps', async () => {
		const view = await rendreDeuxRegles();
		const lignes = await view.findAllByTestId('reconciliation-vat-1-line');
		expect(lignes.map((l) => l.textContent).join(' ')).toContain('dont TVA 7.50 CHF');
		// Transaction 2 : « Aucune » ; transaction 1 : aucun choix (le code proposé).
		await fireEvent.click(view.getByTestId('reconciliation-vat-2-vat-code'));
		await fireEvent.mouseDown(view.getByTestId('reconciliation-vat-2-vat-code-none'));
		await waitFor(() =>
			expect(view.getByTestId('reconciliation-vat-2-line').textContent).toContain('Aucun code TVA'),
		);
		for (const b of await view.findAllByTestId('tx-checkbox')) await fireEvent.click(b);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'rule', bankTransactionId: 1, ruleId: 9, counterpartyAccountId: 3000, vatCodeId: VENTE.id },
			{ type: 'rule', bankTransactionId: 2, ruleId: 9, counterpartyAccountId: 3000, vatCodeId: null },
		]);
		// L'avertissement du lot : « Ligne 2 » (rang tel quel), lien vers l'écriture.
		const avert = await view.findByTestId('reconciliation-accept-warning');
		expect(avert.textContent).toContain('Ligne 2');
		expect(avert.querySelector('a')?.getAttribute('href')).toBe('/journal-entries/501');
	});

	it('le rechargement remet les choix à zéro', async () => {
		const view = await rendreDeuxRegles();
		await fireEvent.click(await view.findByTestId('reconciliation-vat-1-vat-code'));
		await fireEvent.mouseDown(view.getByTestId(`reconciliation-vat-1-vat-code-option-${HORS_CHAMP.code}`));
		await waitFor(() =>
			expect(view.getByTestId('reconciliation-vat-1-line').textContent).toContain('TVA calculée à l’acceptation'),
		);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		// La relecture qui suit le lot : le choix est oublié, le code proposé revient.
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		await waitFor(() =>
			expect(view.getAllByTestId('reconciliation-vat-1-line').map((l) => l.textContent).join(' ')).toContain('dont TVA'),
		);
	});

	it('une société sans code (liste vide) : aucun contrôle neuf sous la règle', async () => {
		vi.mocked(listVatCodes).mockResolvedValue([]);
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidates(1, [ruleCandidate(9, 3000)])],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		expect(await view.findByTestId('candidate-top-1')).toBeTruthy();
		expect(view.queryByTestId('reconciliation-vat-1-vat')).toBeNull();
	});
});

// ============================================================
// Story tva4b-6 (AC-1 à AC-4, AC-7) — le paiement d'un décompte de TVA proposé
// ============================================================

/** Une candidate `vat_liability` (forme de tva4b-4, AC-5). */
function vatCandidate(
	opts: {
		kind?: string;
		id?: number;
		amountDue?: string;
		amountGap?: string | null;
		referenceMatched?: boolean;
		rfReference?: string | null;
		vatReturn?: VatLiabilityCandidateVatReturn | null;
		vatInstalment?: { year: number; sequence: number; dueDate: string } | null;
		score?: number;
	} = {},
): Candidate {
	const amountDue = opts.amountDue ?? '1250.00';
	return {
		candidateType: 'vat_liability' as const,
		invoiceId: null,
		supplierInvoiceId: null,
		contactName: null,
		invoiceNumber: null,
		internalNumber: null,
		invoiceAmount: null,
		invoiceTotalTtc: null,
		invoiceDate: null,
		ruleId: null,
		ruleLabel: null,
		ruleMatchType: null,
		counterpartyAccountId: null,
		counterpartyAccountName: null,
		score: { total: opts.score ?? 1.0, amountScore: 1.0, referenceScore: 1.0, contactScore: 0.0 },
		vatLiability: {
			target: { kind: opts.kind ?? 'vat_return', id: opts.id ?? 12 },
			direction: amountDue.startsWith('-') ? 'refund' : 'payment',
			rfReference: opts.rfReference === undefined ? 'RF18539007547034' : opts.rfReference,
			amountDue,
			amountGap: opts.amountGap ?? null,
			referenceMatched: opts.referenceMatched ?? true,
			vatReturn:
				opts.vatReturn === undefined
					? {
							year: 2026,
							period: 2,
							periodicity: 'quarterly',
							kind: 'initial',
							revision: 1,
							status: 'filed',
							periodStart: '2026-04-01',
							periodEnd: '2026-06-30',
						}
					: opts.vatReturn,
			// Story 87-5b — le frère de `vatReturn`, posé seulement si le test le donne.
			...(opts.vatInstalment === undefined ? {} : { vatInstalment: opts.vatInstalment }),
		},
	};
}

describe('ReconciliationProposals — paiement d’un décompte de TVA (Story tva4b-6)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});

	async function monterTva(proposals: GetProposalsResponse['proposals']) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	function ligne(view: { container: HTMLElement }, id: number): HTMLElement {
		return view.container.querySelector<HTMLElement>(`[data-testid="reconciliation-row"][data-tx-id="${id}"]`)!;
	}

	it('(a) paiement : badge TVA, libellé, montant sans signe, RF, lien vers le décompte', async () => {
		const view = await monterTva([makeProposalWithCandidates(1, [vatCandidate()])]);
		const row = ligne(view, 1);
		const top = row.querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.getAttribute('data-candidate-type')).toBe('vat_liability');
		expect(top.getAttribute('data-target-kind')).toBe('vat_return');
		expect(top.getAttribute('data-target-id')).toBe('12');
		expect(row.querySelector('[data-testid="candidate-vat-liability-badge"]')?.textContent).toContain('TVA');
		expect(top.textContent).toContain('Paiement du décompte TVA Trimestre 2 de 2026');
		expect(top.textContent).toContain('1’250.00');
		expect(top.textContent).toContain('RF18 5390 0754 7034');
		const a = top.querySelector('a')!;
		expect(a.getAttribute('href')).toBe('/vat?returnId=12');
		expect(a.textContent).toBe('Trimestre 2 de 2026');
		expect(a.getAttribute('target')).toBeNull();
		expect(row.querySelector('[data-testid="candidate-vat-liability-gap"]')).toBeNull();
		expect(row.querySelector('[data-testid="candidate-vat-liability-amount-only"]')).toBeNull();
	});

	it('(b) remboursement : libellé « Remboursement… », montant sans « - »', async () => {
		const view = await monterTva([makeProposalWithCandidates(1, [vatCandidate({ amountDue: '-480.50', rfReference: null })])]);
		const top = ligne(view, 1).querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.textContent).toContain('Remboursement du décompte TVA Trimestre 2 de 2026');
		expect(top.textContent).toContain('480.50');
		expect(top.textContent).not.toContain('-480');
		expect(top.textContent).not.toContain('RF');
	});

	it('(c) écart positif, négatif, null, zéros ; proposition au montant seul', async () => {
		const view = await monterTva([
			makeProposalWithCandidates(1, [vatCandidate({ amountGap: '5.00' })]),
			makeProposalWithCandidates(2, [vatCandidate({ amountGap: '-5.00' })]),
			makeProposalWithCandidates(3, [vatCandidate({ amountGap: null })]),
			makeProposalWithCandidates(4, [vatCandidate({ amountGap: '0.00' })]),
			makeProposalWithCandidates(5, [vatCandidate({ referenceMatched: false, score: 0.4 })]),
		]);
		const ecart = (id: number) => ligne(view, id).querySelector('[data-testid="candidate-vat-liability-gap"]');
		expect(ecart(1)?.textContent).toContain('dépasse de 5.00 le montant confirmé du décompte (1’250.00)');
		expect(ecart(2)?.textContent).toContain('est inférieur de 5.00 au montant confirmé du décompte (1’250.00)');
		expect(ecart(3)).toBeNull();
		expect(ecart(4)).toBeNull();
		expect(ligne(view, 5).querySelector('[data-testid="candidate-vat-liability-amount-only"]')?.textContent).toContain(
			'Proposé d’après le montant seulement',
		);
		expect(ligne(view, 1).querySelector('[data-testid="candidate-vat-liability-amount-only"]')).toBeNull();
	});

	// Revue de code P1 (M3) — les deux causes du montant seul : une référence confirmée non retrouvée,
	// ou aucune référence confirmée (un remboursement n'en porte pas) — alors rien n'a été cherché.
	it('(c bis) montant seul : référence confirmée non retrouvée, ou aucune référence confirmée', async () => {
		const view = await monterTva([
			makeProposalWithCandidates(1, [vatCandidate({ referenceMatched: false, score: 0.4 })]),
			makeProposalWithCandidates(2, [vatCandidate({ referenceMatched: false, rfReference: null, score: 0.4 })]),
			makeProposalWithCandidates(3, [vatCandidate({ referenceMatched: false, rfReference: null, amountDue: '-480.50', score: 0.4 })]),
		]);
		const seul = (id: number) => ligne(view, id).querySelector('[data-testid="candidate-vat-liability-amount-only"]')?.textContent ?? '';
		expect(seul(1)).toContain('aucune référence RF correspondante n’a été trouvée');
		for (const id of [2, 3]) {
			expect(seul(id)).toContain('aucune référence RF n’a été confirmée');
			expect(seul(id)).not.toContain('correspondante');
		}
	});

	// Revue de code P1 (Q-0-5) puis P2 (M1, L2) — un décompte non comptabilisé reste proposé, sans
	// refus ; la ligne ne l'avertit (ton d'attention) et ne renvoie au décompte que si le serveur dit le
	// geste ouvert (`settlementPending: true`). Rien n'est dit pour un décompte comptabilisé, rouvert,
	// remplacé ou de méthode non servie (`false`, quel que soit le statut), ni pour un serveur qui ne
	// sert pas le champ (mutations : la condition retirée, inversée, ou relue sur le statut).
	it('(c ter) décompte à comptabiliser : avertissement et lien, la ligne reste acceptable', async () => {
		const vr = (status: string, settlementPending?: boolean): VatLiabilityCandidateVatReturn => ({
			year: 2026,
			period: 2,
			periodicity: 'quarterly',
			kind: 'initial',
			revision: 1,
			status,
			periodStart: '2026-04-01',
			periodEnd: '2026-06-30',
			...(settlementPending === undefined ? {} : { settlementPending }),
		});
		const view = await monterTva([
			makeProposalWithCandidates(1, [vatCandidate({ vatReturn: vr('filed', true) })]),
			// Déposé et comptabilisé, ou de méthode non servie : `false`.
			makeProposalWithCandidates(2, [vatCandidate({ vatReturn: vr('filed', false) })]),
			makeProposalWithCandidates(3, [vatCandidate({ vatReturn: vr('filed') })]),
			makeProposalWithCandidates(4, [vatCandidate({ vatReturn: vr('reopened', false) })]),
			makeProposalWithCandidates(5, [vatCandidate({ vatReturn: vr('superseded', false) })]),
		]);
		const avis = (id: number) => ligne(view, id).querySelector<HTMLElement>('[data-testid="candidate-vat-liability-not-settled"]');
		expect(avis(1)?.textContent).toContain('Ce décompte n’est pas encore comptabilisé');
		expect(avis(1)!.className).toContain('border-warning');
		expect(avis(1)!.className).toContain('bg-warning-soft');
		const a = avis(1)!.querySelector<HTMLAnchorElement>('[data-testid="candidate-vat-liability-settle-link"]')!;
		expect(a.getAttribute('href')).toBe('/vat?returnId=12');
		expect(a.textContent).toBe('Comptabiliser le décompte');
		for (const id of [2, 3, 4, 5]) expect(avis(id), `ligne ${id}`).toBeNull();
		expect(view.queryAllByTestId('candidate-vat-liability-settle-link')).toHaveLength(1);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'vat_liability', bankTransactionId: 1, target: { kind: 'vat_return', id: 12 } },
		]);
	});

	it('(d) Accepter envoie la cible recopiée (kind inconnu compris)', async () => {
		const view = await monterTva([
			makeProposalWithCandidates(1, [vatCandidate()]),
			makeProposalWithCandidates(2, [vatCandidate({ kind: 'vat_future', id: 7, vatReturn: null })]),
		]);
		for (const b of view.getAllByTestId('tx-checkbox')) await fireEvent.click(b);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'vat_liability', bankTransactionId: 1, target: { kind: 'vat_return', id: 12 } },
			{ type: 'vat_liability', bankTransactionId: 2, target: { kind: 'vat_future', id: 7 } },
		]);
	});

	it('(e) lot mixte des quatre genres : quatre corps distincts', async () => {
		// Fusion de l'Epic 101 dans release/2026-12-18 : la ligne fournisseur paie exactement ses
		// 480 (débit), sinon la Story 101-9c la marque « écart » et grise *Accepter*.
		const fournisseur = makeProposalWithCandidates(1, [supplierCandidate(55, 'FF-1', 'Garage')]);
		const view = await monterTva([
			{ ...fournisseur, transaction: { ...fournisseur.transaction, amount: '-480.00' } },
			makeProposalWithCandidates(2, [invoiceCandidate(101)]),
			makeProposalWithCandidates(3, [ruleCandidate(9, 3000)]),
			makeProposalWithCandidates(4, [vatCandidate()]),
		]);
		for (const b of view.getAllByTestId('tx-checkbox')) await fireEvent.click(b);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'supplier_invoice', bankTransactionId: 1, supplierInvoiceId: 55 },
			{ type: 'invoice', bankTransactionId: 2, invoiceId: 101 },
			{ type: 'rule', bankTransactionId: 3, ruleId: 9, counterpartyAccountId: 3000, vatCodeId: null },
			{ type: 'vat_liability', bankTransactionId: 4, target: { kind: 'vat_return', id: 12 } },
		]);
	});

	it('(f) bilan : période relevée avant la relecture, repli « n° id », survit à la relecture, effacé par clearBatchReport', async () => {
		mockApi.getProposals
			.mockResolvedValueOnce({
				proposals: [
					makeProposalWithCandidates(1, [vatCandidate({ amountGap: '-5.00' })]),
					makeProposalWithCandidates(2, [vatCandidate({ id: 13, amountDue: '-80.00' })]),
					makeProposalWithoutCandidate(3),
				],
				hasMore: false,
			} satisfies GetProposalsResponse)
			// La relecture qui suit le lot : les lignes acceptées ont quitté la liste.
			.mockResolvedValue({ proposals: [makeProposalWithoutCandidate(3)], hasMore: false } satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 501,
					score: { total: 1, amountScore: 1, referenceScore: 1, contactScore: 0 },
					vatLiability: { target: { kind: 'vat_return', id: 12 }, direction: 'payment', amountGap: '-5.00', referenceMatched: true },
				},
				{
					bankTransactionId: 2,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 502,
					score: { total: 1, amountScore: 1, referenceScore: 1, contactScore: 0 },
					// Une cible que la candidate relevée ne porte pas : repli « n° id ».
					vatLiability: { target: { kind: 'vat_return', id: 99 }, direction: 'refund', amountGap: null, referenceMatched: true },
				},
			],
			failed: [],
		} satisfies AcceptResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const boxes = await view.findAllByTestId('tx-checkbox');
		await fireEvent.click(boxes[0]);
		await fireEvent.click(boxes[1]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(view.getAllByTestId('reconciliation-vat-liability-accepted')).toHaveLength(2));
		await vi.waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		const lignes = view.getAllByTestId('reconciliation-vat-liability-accepted').map((l) => l.textContent ?? '');
		expect(lignes[0]).toContain('Décompte TVA Trimestre 2 de 2026 : paiement rapproché.');
		expect(lignes[0]).toContain('5.00');
		expect(lignes[1]).toContain('Décompte TVA n° 99 : remboursement rapproché.');
		expect(lignes[1]).not.toContain('Écart');
		// Un nouveau bilan (rattachement réussi) l'efface.
		await fireEvent.click(await view.findByTestId('link-settlement-button'));
		await fireEvent.click(await view.findByTestId('stub-modal-success'));
		await vi.waitFor(() => expect(view.queryByTestId('reconciliation-vat-liability-accepted')).toBeNull());
	});

	it('(g) ligne signalée « déjà comptabilisée » : la confirmation existante', async () => {
		const p = makeProposalWithCandidates(1, [vatCandidate()]);
		const view = await monterTva([
			{ ...p, alreadyBooked: { settlementCount: 0, entryCount: 1, matchedElsewhereCount: 0, providerPostedCount: 0, journalEntryIds: [30] } },
		]);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await view.findByTestId('already-booked-confirm');
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		await fireEvent.click(view.getByTestId('already-booked-confirm-continue'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			// #2370 — avec l'écriture que la ligne a montrée.
			{
				type: 'vat_liability',
				bankTransactionId: 1,
				target: { kind: 'vat_return', id: 12 },
				acknowledgedEntryIds: [30],
			},
		]);
	});

	it('(h) genre de candidate inconnu : ligne neutre, jamais « #null » ; cochée, Accepter grisé, aucun lot', async () => {
		const inconnue = { ...vatCandidate(), candidateType: 'vat_future' as never, vatLiability: undefined };
		const view = await monterTva([makeProposalWithCandidates(1, [inconnue]), makeProposalWithCandidates(2, [invoiceCandidate(101)])]);
		const row = ligne(view, 1);
		const top = row.querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.getAttribute('data-candidate-type')).toBe('vat_future');
		expect(top.textContent).toContain('vat_future');
		expect(row.textContent).not.toContain('#null');
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		expect((view.getByTestId('reconciliation-accept-btn') as HTMLButtonElement).disabled).toBe(true);
		expect(view.getByTestId('reconciliation-unmatched-not-acceptable-hint')).toBeTruthy();
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(view.queryByTestId('reconciliation-error')).toBeNull();
		expect(view.queryByTestId('reconciliation-gesture-error')).toBeNull();
	});

	// Revue de code P1 (L3) — une candidate `vat_liability` sans son objet : genre connu, ligne
	// « incomplète » (non « d'un genre inconnu »), non acceptable (mutation : la condition
	// `vat_liability && !vatLiability` retirée d'`acceptableCandidate` — le lot partirait).
	it('(h bis) candidate vat_liability sans objet : « Proposition incomplète », non acceptable', async () => {
		const sansObjet = { ...vatCandidate(), vatLiability: undefined };
		const view = await monterTva([makeProposalWithCandidates(1, [sansObjet])]);
		const top = ligne(view, 1).querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.getAttribute('data-candidate-type')).toBe('vat_liability');
		expect(top.textContent).toContain('Proposition incomplète');
		expect(top.textContent).not.toContain('genre inconnu');
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		expect((view.getByTestId('reconciliation-accept-btn') as HTMLButtonElement).disabled).toBe(true);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
	});

	// Story 87-5b (T-7) — `vat_instalment` est connu : le genre inconnu passe à `vat_future`.
	it('(i) cible de kind inconnu (vatReturn null) : ligne, écart et bilan neutres, sans « décompte »', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidates(1, [vatCandidate({ kind: 'vat_future', id: 7, vatReturn: null, amountGap: '2.00' })])],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 501,
					score: { total: 1, amountScore: 1, referenceScore: 1, contactScore: 0 },
					vatLiability: { target: { kind: 'vat_future', id: 7 }, direction: 'payment', amountGap: '2.00', referenceMatched: true },
				},
			],
			failed: [],
		} satisfies AcceptResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		const row = ligne(view, 1);
		const top = row.querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.textContent).toContain('Paiement de TVA proposé (cible « vat_future » n° 7)');
		expect(top.textContent).not.toMatch(/décompte/i);
		expect(top.querySelector('a')).toBeNull();
		expect(row.querySelector('[data-testid="candidate-vat-liability-gap"]')?.textContent).not.toMatch(/décompte/i);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		const bilan = await view.findByTestId('reconciliation-vat-liability-accepted');
		expect(bilan.textContent).toContain('Paiement de TVA rapproché (cible « vat_future » n° 7).');
		expect(bilan.textContent).not.toMatch(/décompte/i);
	});

	// Story 87-5b (AC-6, T-7, M-5, M-7, M-11) — la candidate « acompte ».
	const I2 = { year: 2027, sequence: 2, dueDate: '2027-08-30' };
	function acompteCandidate(opts: { amountGap?: string | null; vatInstalment?: typeof I2 | null } = {}) {
		return vatCandidate({
			kind: 'vat_instalment',
			id: 7,
			vatReturn: null,
			amountDue: '1500.00',
			rfReference: null,
			referenceMatched: false,
			amountGap: opts.amountGap ?? null,
			vatInstalment: opts.vatInstalment === undefined ? I2 : opts.vatInstalment,
		});
	}

	it('(j) acompte : « Paiement de l’acompte TVA … », lien vers l’écran des acomptes, montant, attributs de 104-6', async () => {
		const view = await monterTva([makeProposalWithCandidates(1, [acompteCandidate()])]);
		const top = ligne(view, 1).querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.textContent).toContain('Paiement de l’acompte TVA 2027 n° 2 — échéance 30.08.2027');
		expect(top.textContent).not.toMatch(/décompte/i);
		expect(top.textContent).toContain('1’500.00');
		const lien = top.querySelector<HTMLAnchorElement>('[data-testid="candidate-vat-liability-link"]')!;
		expect(lien.getAttribute('href')).toBe('/vat/instalments?year=2027&highlight=7');
		expect(lien.textContent).toBe('2027 n° 2 — échéance 30.08.2027');
		expect(top.getAttribute('data-candidate-type')).toBe('vat_liability');
		expect(top.getAttribute('data-target-kind')).toBe('vat_instalment');
		expect(top.getAttribute('data-target-id')).toBe('7');
		expect(top.getAttributeNames().filter((n) => n.startsWith('data-')).sort()).toEqual([
			'data-candidate-type',
			'data-target-id',
			'data-target-kind',
			'data-testid',
		]);
		expect(ligne(view, 1).querySelector('[data-testid="candidate-vat-liability-settle-link"]')).toBeNull();
	});

	it.each([
		['2.00', 'dépasse de 2.00 le montant de l’acompte'],
		['-2.00', 'est inférieur de 2.00 au montant de l’acompte'],
	])('(k) acompte, écart %s : la phrase de l’acompte dans son sens', async (gap, attendu) => {
		const view = await monterTva([makeProposalWithCandidates(1, [acompteCandidate({ amountGap: gap })])]);
		const p = ligne(view, 1).querySelector('[data-testid="candidate-vat-liability-gap"]')!;
		expect(p.textContent).toContain(attendu);
		expect(p.textContent).not.toMatch(/décompte TVA/);
	});

	it('(l) acompte sans vatInstalment : « Paiement de l’acompte TVA n° 7 », sans lien', async () => {
		const view = await monterTva([makeProposalWithCandidates(1, [acompteCandidate({ vatInstalment: null })])]);
		const top = ligne(view, 1).querySelector<HTMLElement>('[data-testid="candidate-top-1"]')!;
		expect(top.textContent).toContain('Paiement de l’acompte TVA n° 7');
		expect(top.querySelector('a')).toBeNull();
	});

	it('(m) acompte : Accepter envoie la cible, le bilan nomme l’acompte relu de la candidate', async () => {
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidates(1, [acompteCandidate()])],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 501,
					score: { total: 1, amountScore: 1, referenceScore: 0, contactScore: 0 },
					vatLiability: { target: { kind: 'vat_instalment', id: 7 }, direction: 'payment', amountGap: null, referenceMatched: false },
				},
			],
			failed: [],
		} satisfies AcceptResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await vi.waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'vat_liability', bankTransactionId: 1, target: { kind: 'vat_instalment', id: 7 } },
		]);
		const bilan = await view.findByTestId('reconciliation-vat-liability-accepted');
		expect(bilan.textContent).toContain('Acompte TVA 2027 n° 2 — échéance 30.08.2027 : paiement rapproché.');
	});

	// Story 87-6a2 (AC-7, 87-5b n° 1) — la notice servie `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS`, sous la
	// ligne proposée et au bilan, en plus des phrases d'écart. Mutation : la boucle `notices` retirée
	// d'un des deux sites.
	it('(o) acompte à écart : la notice servie sous la ligne et au bilan, en plus de la phrase d’écart', async () => {
		const NOTICE = {
			code: 'VAT_INSTALMENT_PAID_AMOUNT_DIFFERS',
			// Les paramètres du serveur (`notice_d_ecart_de_paiement`, `vat_instalments.rs`).
			params: { amount: '1500.00', paidAmount: '1550.00', gap: '50.00' },
			message: 'Phrase servie par le serveur (écart de l’acompte).',
		};
		const c = acompteCandidate({ amountGap: '50.00' });
		c.vatLiability = { ...c.vatLiability!, notices: [NOTICE] };
		mockApi.getProposals.mockResolvedValue({
			proposals: [makeProposalWithCandidates(1, [c])],
			hasMore: false,
		} satisfies GetProposalsResponse);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: 1,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 501,
					score: { total: 1, amountScore: 0, referenceScore: 1, contactScore: 0 },
					vatLiability: {
						target: { kind: 'vat_instalment', id: 7 },
						direction: 'payment',
						amountGap: '50.00',
						referenceMatched: true,
						notices: [NOTICE],
					},
				},
			],
			failed: [],
		} satisfies AcceptResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		const row = ligne(view, 1);
		expect(row.querySelector('[data-testid="candidate-vat-liability-gap"]')?.textContent).toContain('dépasse de 50.00');
		const n = row.querySelector<HTMLElement>('[data-testid="candidate-vat-liability-notice"]')!;
		expect(n.dataset.code).toBe('VAT_INSTALMENT_PAID_AMOUNT_DIFFERS');
		expect(n.textContent?.trim()).toBe(NOTICE.message);
		await fireEvent.click(view.getAllByTestId('tx-checkbox')[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		const bilan = await view.findByTestId('reconciliation-vat-liability-accepted-notice');
		expect(bilan.textContent?.trim()).toBe(NOTICE.message);
		expect(view.getByTestId('reconciliation-vat-liability-accepted').textContent).toContain('paiement rapproché');
	});

	it('(o2) sans notice (champ omis) : aucune ligne de notice, ni sous la proposition ni au bilan', async () => {
		const view = await monterTva([makeProposalWithCandidates(1, [acompteCandidate({ amountGap: '50.00' })])]);
		expect(ligne(view, 1).querySelector('[data-testid="candidate-vat-liability-notice"]')).toBeNull();
		expect(view.queryByTestId('reconciliation-vat-liability-accepted-notice')).toBeNull();
	});

	it('(n) cible décompte inchangée : lien /vat?returnId= par href', async () => {
		const view = await monterTva([makeProposalWithCandidates(1, [vatCandidate()])]);
		const lien = ligne(view, 1).querySelector<HTMLAnchorElement>('[data-testid="candidate-vat-liability-link"]')!;
		expect(lien.getAttribute('href')).toBe('/vat?returnId=12');
	});
});

// Story 101-9c (#2050) — la liste des propositions : une ligne à écart marquée, qui bloque
// *Accepter* tant qu'elle est cochée et non traitée (Q-k), traitée dans un panneau sous la ligne,
// puis acceptée avec les autres. Montants et comptes inventés ; arrondi 6960, frais bancaires
// 6940, pertes sur créances 3805.
//
// ⚠️ Un état grisé se prouve par l'attribut `disabled` : `fireEvent.click` livre l'événement à
// un bouton désactivé (jsdom), ce qui exerce la garde de tête d'`onAccept`.
describe('ReconciliationProposals — les lignes à écart (Story 101-9c, #2050)', () => {
	const ACCOUNTS = [
		{ id: 6960, number: '6960', name: 'Différences d’arrondi', accountType: 'Expense', active: true, postable: true },
		{ id: 6940, number: '6940', name: 'Frais bancaires', accountType: 'Expense', active: true, postable: true },
		{ id: 6900, number: '6900', name: 'Frais divers', accountType: 'Expense', active: true, postable: true },
		{ id: 3805, number: '3805', name: 'Pertes sur créances', accountType: 'Expense', active: true, postable: true },
	];

	function reglages(over: Record<string, unknown> = {}) {
		return {
			defaultRoundingAccountId: 6960,
			defaultBankFeesAccountId: 6940,
			defaultBadDebtAccountId: 3805,
			differenceRoundingThreshold: '0.05',
			groupSettlementMaxDifference: '5.00',
			...over,
		};
	}

	/** Une ligne client : transaction `montant`, facture `inv` de reste dû `due`, frais `fees`. */
	function ligne(
		txId: number,
		montant: string,
		due = '100.00',
		fees: string | null = '0.00',
	): GetProposalsResponse['proposals'][number] {
		const p = makeProposalWithCandidate(txId, 100 + txId, 0.9, { invoiceAmount: due, invoiceTotalTtc: null });
		return {
			...p,
			transaction: { ...p.transaction, amount: montant, bookingDate: '2026-05-14', valueDate: '2026-05-15' },
			candidates: [{ ...p.candidates[0], unpaidReminderFees: fees }],
		};
	}

	/** Une ligne fournisseur : débit `montant`, facture `sid` au TTC `due`. */
	function ligneFournisseur(txId: number, montant: string, due: string) {
		const p = ligne(txId, montant, due, null);
		return {
			...p,
			candidates: [
				{
					...p.candidates[0],
					candidateType: 'supplier_invoice' as const,
					invoiceId: null,
					supplierInvoiceId: 500 + txId,
				},
			],
		};
	}

	async function monter(proposals: GetProposalsResponse['proposals'], suite?: GetProposalsResponse['proposals']) {
		const first = { proposals, hasMore: false } satisfies GetProposalsResponse;
		mockApi.getProposals.mockResolvedValueOnce(first).mockResolvedValue({
			proposals: suite ?? [],
			hasMore: false,
		} satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	type V = Awaited<ReturnType<typeof monter>>;

	function rangee(view: V, txId: number): HTMLElement {
		const tr = view
			.getAllByTestId('reconciliation-row')
			.find((e) => e.getAttribute('data-tx-id') === String(txId));
		if (!tr) throw new Error(`pas de ligne ${txId}`);
		return tr as HTMLElement;
	}

	async function cocher(view: V, txId: number): Promise<void> {
		await fireEvent.click(within(rangee(view, txId)).getByTestId('tx-checkbox'));
	}

	function accepter(view: V): HTMLButtonElement {
		return view.getByTestId('reconciliation-accept-btn') as HTMLButtonElement;
	}

	function texte(el: Element | null): string {
		return (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
	}

	async function ouvrirPanneau(view: V, txId: number): Promise<HTMLElement> {
		await fireEvent.click(within(rangee(view, txId)).getByTestId('proposal-gap-treat'));
		return view.findByTestId('gap-panel');
	}

	/** L'aide du compte de l'écart : ce que désigne l'`aria-describedby` de son champ, ou `null`. */
	function aideDuCompte(panneau: HTMLElement): HTMLElement | null {
		const champ = panneau.querySelector('input[aria-autocomplete="list"]');
		const id = champ?.getAttribute('aria-describedby');
		return id ? document.getElementById(id) : null;
	}

	async function confirmer(view: V): Promise<void> {
		const b = (await view.findByTestId('gap-panel-confirm')) as HTMLButtonElement;
		await waitFor(() => expect(b.disabled).toBe(false));
		await fireEvent.click(b);
		await waitFor(() => expect(view.queryByTestId('gap-panel')).toBeNull());
	}

	beforeEach(() => {
		vi.clearAllMocks();
		vi.mocked(fetchAccountsMock).mockResolvedValue(ACCOUNTS as never);
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages());
		// Le reste dû relu après le paiement d'une ligne 99.96 pour 100.00 (revue P1, H1).
		invoicesMock.getInvoice.mockResolvedValue({ id: 0, version: 4, amountDue: '0.04' });
		invoicesMock.writeOffInvoice.mockResolvedValue({ journalEntryId: 77 });
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
		mockApi.rejectProposals.mockResolvedValue({ rejected: [], failed: [] } satisfies RejectResponse);
	});

	afterEach(() => cleanup());

	// ---------- AC3 : la marque et la mention ----------

	it('AC3 — une ligne à écart porte la marque et la mention ; ni la ligne exacte ni « reste dû + frais » (M13, M27)', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '100.00'), ligne(3, '1010.00', '1000.00', '10.00')]);
		const marques = view.getAllByTestId('proposal-gap-mark');
		expect(marques).toHaveLength(1);
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-mark')).toBe(marques[0]);
		expect(texte(marques[0])).toContain('Écart à traiter');
		expect(texte(within(rangee(view, 1)).getByTestId('proposal-gap-notice'))).toBe(
			'99.97 payé pour 100.00 dû (écart de 0.03).',
		);
		expect(within(rangee(view, 2)).queryByTestId('proposal-gap-notice')).toBeNull();
		expect(within(rangee(view, 3)).queryByTestId('proposal-gap-mark')).toBeNull();
	});

	it('AC3 — montants illisibles : la ligne est marquée (M32)', async () => {
		const view = await monter([ligne(1, '100.00', 'n/a')]);
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-mark')).toBeTruthy();
	});

	// ---------- AC4 : une ligne marquée bloque Accepter ----------

	it('AC4 — marquée et exacte cochées : Accepter grisé, la phrase dit une ligne ; clic : ni appel ni erreur ; Rejeter actif (M14, M42, M43)', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')]);
		await cocher(view, 1);
		await cocher(view, 2);
		expect(accepter(view).disabled).toBe(true);
		const region = view.getByTestId('reconciliation-selection-status');
		expect(region.getAttribute('role')).toBe('status');
		const phrase = within(region).getByTestId('reconciliation-gap-accept-blocked');
		expect(texte(phrase)).toBe(
			'1 ligne cochée porte « Écart à traiter » : traitez-la (« Traiter l’écart ») si le panneau le permet, sinon décochez-la, avant d’accepter.',
		);
		expect(accepter(view).getAttribute('aria-describedby')).toBeNull();
		await fireEvent.click(accepter(view));
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(view.queryByTestId('reconciliation-error')).toBeNull();
		expect(view.queryByTestId('reconciliation-gesture-error')).toBeNull();
		expect((view.getByTestId('reconciliation-reject-btn') as HTMLButtonElement).disabled).toBe(false);
		// Kesh ne décoche rien de lui-même (M19).
		expect((within(rangee(view, 1)).getByTestId('tx-checkbox') as HTMLInputElement).checked).toBe(true);
		// Décochée : le bouton s'active, la phrase disparaît (M31).
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(false);
		expect(accepter(view).textContent).toContain('(1)');
		expect(view.queryByTestId('reconciliation-gap-accept-blocked')).toBeNull();
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
			{ type: 'invoice', bankTransactionId: 2, invoiceId: 102 },
		]);
	});

	it('AC4 — deux lignes marquées cochées : la phrase dit le nombre (M42)', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '99.98'), ligne(3, '100.00')]);
		await cocher(view, 1);
		await cocher(view, 2);
		await cocher(view, 3);
		expect(texte(view.getByTestId('reconciliation-gap-accept-blocked'))).toBe(
			'2 lignes cochées portent « Écart à traiter » : traitez-les (« Traiter l’écart ») si le panneau le permet, sinon décochez-les, avant d’accepter.',
		);
		expect(accepter(view).disabled).toBe(true);
	});

	it('AC4 — une ligne hors du panneau (frais payés en partie) cochée : Accepter grisé, Confirmer grisé', async () => {
		const view = await monter([ligne(1, '1005.00', '1000.00', '10.00')]);
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		const panneau = await ouvrirPanneau(view, 1);
		await within(panneau).findByTestId('gap-panel-window');
		expect((within(panneau).getByTestId('gap-panel-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('AC4 — trois lignes sans écart : un seul lot de trois, comme avant ; la sélection se vide après le lot', async () => {
		const view = await monter([ligne(1, '100.00'), ligne(2, '100.00'), ligne(3, '100.00')], [ligne(1, '100.00')]);
		await cocher(view, 1);
		await cocher(view, 2);
		await cocher(view, 3);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toHaveLength(3);
		await waitFor(() => expect(accepter(view).textContent).toContain('(0)'));
	});

	// ---------- AC5 : traiter, puis valider ----------

	it('AC5 — le panneau : compte d’arrondi proposé ; Annuler et Échap gardent la marque ; Confirmer la retire ; aucun appel d’écriture (M15, M20)', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')]);
		const panneau = await ouvrirPanneau(view, 1);
		// Sous la ligne.
		expect(rangee(view, 1).nextElementSibling?.contains(panneau)).toBe(true);
		// Le panneau ouvert, la ligne garde sa marque : seul Confirmer la retire (M15).
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-mark')).toBeTruthy();
		await waitFor(() =>
			expect(texte(aideDuCompte(panneau))).toBe(
				'Compte proposé par Kesh ; vous pouvez le changer.',
			),
		);
		expect((panneau.querySelector('input[aria-autocomplete="list"]') as HTMLInputElement).value).toContain('6960');
		expect(texte(panneau)).toContain('La facture sera soldée ; l’écart va au compte choisi.');
		expect(texte(panneau)).toContain('99.97 payé pour 100.00 dû (écart de 0.03).');
		await fireEvent.click(within(panneau).getByTestId('gap-panel-cancel'));
		expect(view.queryByTestId('gap-panel')).toBeNull();
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-mark')).toBeTruthy();
		const encore = await ouvrirPanneau(view, 1);
		await fireEvent.keyDown(encore, { key: 'Escape' });
		await waitFor(() => expect(view.queryByTestId('gap-panel')).toBeNull());
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-mark')).toBeTruthy();
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		expect(within(rangee(view, 1)).queryByTestId('proposal-gap-mark')).toBeNull();
		expect(texte(within(rangee(view, 1)).getByTestId('proposal-gap-treated'))).toContain(
			'Écart de 0.03 au compte 6960',
		);
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-modify')).toBeTruthy();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(invoicesMock.writeOffInvoice).not.toHaveBeenCalled();
		expect(invoicesMock.settleInvoice).not.toHaveBeenCalled();
	});

	it('AC5 — un seul panneau ouvert à la fois', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '99.98')]);
		await ouvrirPanneau(view, 1);
		await ouvrirPanneau(view, 2);
		expect(view.getAllByTestId('gap-panel')).toHaveLength(1);
		expect(rangee(view, 2).nextElementSibling?.contains(view.getByTestId('gap-panel'))).toBe(true);
	});

	it('AC5 — traitée « compte » et une ligne exacte : un seul appel, invoice_group d’une facture avec le compte (M18)', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await cocher(view, 2);
		expect(accepter(view).disabled).toBe(false);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice_group', bankTransactionId: 1, invoiceIds: [101], differenceAccountId: 6960 },
			{ type: 'invoice', bankTransactionId: 2, invoiceId: 102 },
		]);
	});

	it('AC5 — un compte changé dans le panneau : le corps porte le compte choisi', async () => {
		const view = await monter([ligne(1, '99.97')]);
		const panneau = await ouvrirPanneau(view, 1);
		const champ = (await waitFor(() => {
			const c = panneau.querySelector('input[aria-autocomplete="list"]') as HTMLInputElement | null;
			expect(c?.value).toContain('6960');
			return c;
		})) as HTMLInputElement;
		await fireEvent.focus(champ);
		await fireEvent.input(champ, { target: { value: '6900' } });
		const option = (await view.findAllByRole('option')).find((o) => o.textContent?.includes('6900'));
		await fireEvent.mouseDown(option as HTMLElement);
		await waitFor(() => expect(aideDuCompte(panneau)).toBeNull());
		await confirmer(view);
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice_group', bankTransactionId: 1, invoiceIds: [101], differenceAccountId: 6900 },
		]);
	});

	it('AC5 — une ligne fournisseur traitée part en supplier_invoice_group d’une facture (M33)', async () => {
		const view = await monter([ligneFournisseur(1, '-42.20', '42.15')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'supplier_invoice_group', bankTransactionId: 1, supplierInvoiceIds: [501], differenceAccountId: 6960 },
		]);
	});

	it('AC5 — seuil 0.00 : perte, sans sélecteur ; Accepter paie en invoice puis solde à la date de valeur, avant la relecture, sans second paiement (M40)', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ differenceRoundingThreshold: '0.00' }));
		const ordre: string[] = [];
		mockApi.acceptProposals.mockImplementation(async () => {
			ordre.push('accept');
			return {
				accepted: [
					{ bankTransactionId: 1, invoiceId: 101, supplierInvoiceId: null, journalEntryId: 9, score: { total: 0.9, amountScore: 0, referenceScore: 1, contactScore: 0 } },
					{ bankTransactionId: 2, invoiceId: 102, supplierInvoiceId: null, journalEntryId: 10, score: { total: 1, amountScore: 1, referenceScore: 1, contactScore: 0 } },
				],
				failed: [],
			};
		});
		invoicesMock.getInvoice.mockImplementation(async () => {
			ordre.push('get');
			return { id: 101, version: 8, amountDue: '0.04' };
		});
		invoicesMock.writeOffInvoice.mockImplementation(async () => {
			ordre.push('write-off');
			return { journalEntryId: 11 };
		});
		const view = await monter([ligne(1, '99.96'), ligne(2, '100.00')]);
		mockApi.getProposals.mockImplementation(async () => {
			ordre.push('load');
			return { proposals: [], hasMore: false };
		});
		const panneau = await ouvrirPanneau(view, 1);
		await within(panneau).findByTestId('gap-panel-loss');
		expect(panneau.querySelector('input[aria-autocomplete="list"]')).toBeNull();
		expect(texte(panneau)).toContain('La facture sera soldée : 0.04 en perte sur débiteur, au compte 3805 Pertes sur créances.');
		expect(texte(panneau)).toContain('La TVA due est corrigée au prorata des taux de la facture.');
		await confirmer(view);
		expect(texte(within(rangee(view, 1)).getByTestId('proposal-gap-treated'))).toBe(
			'Écart de 0.04 en perte sur débiteur.',
		);
		await cocher(view, 1);
		await cocher(view, 2);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(ordre).toContain('load'));
		expect(ordre).toEqual(['accept', 'get', 'write-off', 'load']);
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice', bankTransactionId: 1, invoiceId: 101 },
			{ type: 'invoice', bankTransactionId: 2, invoiceId: 102 },
		]);
		expect(invoicesMock.writeOffInvoice).toHaveBeenCalledWith(101, {
			nature: 'bad_debt',
			settledOn: '2026-05-15',
			version: 8,
		});
		expect(invoicesMock.settleInvoice).not.toHaveBeenCalled();
	});

	it('AC5 — le solde refusé se dit au bilan, avec le lien vers la fiche ; il survit à la relecture et part au lot suivant (M39)', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ differenceRoundingThreshold: '0.00' }));
		mockApi.acceptProposals.mockResolvedValueOnce({
			accepted: [
				{ bankTransactionId: 1, invoiceId: 101, supplierInvoiceId: null, journalEntryId: 9, score: { total: 0.9, amountScore: 0, referenceScore: 1, contactScore: 0 } },
			],
			failed: [],
		});
		invoicesMock.writeOffInvoice.mockRejectedValueOnce({
			code: 'WRITE_OFF_ACCOUNT_NOT_CONFIGURED',
			message: 'Aucun compte de pertes',
			status: 400,
		});
		const view = await monter([ligne(1, '99.96'), ligne(2, '100.00')], [ligne(2, '100.00')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		const item = await view.findByTestId('reconciliation-loss-failed-item');
		expect(texte(item)).toContain('Paiement enregistré, mais le solde du reste a échoué : Aucun compte de pertes. La facture reste ouverte de 0.04');
		expect(texte(item)).toContain('99.96 CHF');
		const lien = within(item).getByTestId('reconciliation-loss-failed-link') as HTMLAnchorElement;
		expect(lien.getAttribute('href')).toBe('/invoices/101');
		// La relecture a eu lieu (la ligne 1 a quitté la liste) : l'élément reste.
		await waitFor(() => expect(view.getAllByTestId('reconciliation-row')).toHaveLength(1));
		expect(view.getByTestId('reconciliation-loss-failed-item')).toBeTruthy();
		// Le lot suivant ouvre un nouveau bilan : l'élément disparaît.
		await cocher(view, 2);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(view.queryByTestId('reconciliation-loss-failed-item')).toBeNull());
	});

	it('AC5 — le solde non confirmé se dit au bilan par le message unique', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ differenceRoundingThreshold: '0.00' }));
		mockApi.acceptProposals.mockResolvedValueOnce({
			accepted: [
				{ bankTransactionId: 1, invoiceId: 101, supplierInvoiceId: null, journalEntryId: 9, score: { total: 0.9, amountScore: 0, referenceScore: 1, contactScore: 0 } },
			],
			failed: [],
		});
		invoicesMock.writeOffInvoice.mockRejectedValueOnce({ code: 'TIMEOUT', message: 'délai', status: 0 });
		const view = await monter([ligne(1, '99.96')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		const item = await view.findByTestId('reconciliation-loss-failed-item');
		expect(texte(item)).toContain('Kesh ne peut pas confirmer ce qui a été enregistré.');
	});

	it('AC5 — une ligne « perte » refusée par le lot (failed[]) : aucun solde tenté, le refus seul au bilan (revue P1, M1)', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ differenceRoundingThreshold: '0.00' }));
		mockApi.acceptProposals.mockResolvedValueOnce({
			accepted: [
				{ bankTransactionId: 2, invoiceId: 102, supplierInvoiceId: null, journalEntryId: 10, score: { total: 1, amountScore: 1, referenceScore: 1, contactScore: 0 } },
			],
			failed: [{ bankTransactionId: 1, errorCode: 'PERIOD_LOCKED' }],
		} as AcceptResponse);
		const view = await monter([ligne(1, '99.96'), ligne(2, '100.00')], [ligne(1, '99.96')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await cocher(view, 2);
		await fireEvent.click(accepter(view));
		const refus = await view.findByTestId('reconciliation-failed-item');
		expect(refus.getAttribute('data-tx-id')).toBe('1');
		expect(invoicesMock.getInvoice).not.toHaveBeenCalled();
		expect(invoicesMock.writeOffInvoice).not.toHaveBeenCalled();
		expect(view.queryByTestId('reconciliation-loss-failed-item')).toBeNull();
	});

	it('AC5 — le reste dû a changé entre l’affichage et le solde : rien n’est soldé, le bilan le dit avec le lien (revue P1, H1)', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ differenceRoundingThreshold: '0.00' }));
		mockApi.acceptProposals.mockResolvedValueOnce({
			accepted: [
				{ bankTransactionId: 1, invoiceId: 101, supplierInvoiceId: null, journalEntryId: 9, score: { total: 0.9, amountScore: 0, referenceScore: 1, contactScore: 0 } },
			],
			failed: [],
		});
		invoicesMock.getInvoice.mockResolvedValue({ id: 101, version: 9, amountDue: '900.04' });
		const view = await monter([ligne(1, '99.96')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		const item = await view.findByTestId('reconciliation-loss-failed-item');
		expect(item.getAttribute('data-status')).toBe('amount-changed');
		expect(texte(item)).toContain(
			'Paiement enregistré, mais le reste dû de la facture a changé : 900.04 au lieu de 0.04. Rien n’a été passé en perte',
		);
		expect(within(item).getByTestId('reconciliation-loss-failed-link').getAttribute('href')).toBe('/invoices/101');
		expect(invoicesMock.writeOffInvoice).not.toHaveBeenCalled();
	});

	it('AC5 — compte de pertes non désigné : Confirmer grisé, avec la phrase de la 9b', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(
			reglages({ differenceRoundingThreshold: '0.00', defaultBadDebtAccountId: null }),
		);
		const view = await monter([ligne(1, '99.96')]);
		const panneau = await ouvrirPanneau(view, 1);
		const raison = await within(panneau).findByTestId('gap-panel-block');
		expect(texte(raison)).toContain('Aucun compte de pertes sur créances n’est désigné');
		const b = within(panneau).getByTestId('gap-panel-confirm') as HTMLButtonElement;
		expect(b.disabled).toBe(true);
		expect(b.getAttribute('aria-describedby')).toBe(raison.id);
	});

	it('AC5 — plafond 0.00 : Confirmer grisé, « Écart trop grand… » (M30)', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ groupSettlementMaxDifference: '0.00' }));
		const view = await monter([ligne(1, '99.97')]);
		const panneau = await ouvrirPanneau(view, 1);
		const raison = await within(panneau).findByTestId('gap-panel-block');
		expect(texte(raison)).toBe('Écart trop grand : il dépasse l’écart admis de la société.');
		expect((within(panneau).getByTestId('gap-panel-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('AC5 — le traitement survit à la relecture si la candidate n’a pas changé ; changée, la marque revient (M21)', async () => {
		const view = await monter(
			[ligne(1, '99.97'), ligne(2, '99.98'), ligne(3, '100.00')],
			[ligne(1, '99.97'), ligne(2, '99.98', '100.01')],
		);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await ouvrirPanneau(view, 2);
		await confirmer(view);
		await cocher(view, 3);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(view.getAllByTestId('reconciliation-row')).toHaveLength(2));
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-treated')).toBeTruthy();
		expect(within(rangee(view, 1)).queryByTestId('proposal-gap-mark')).toBeNull();
		expect(within(rangee(view, 2)).getByTestId('proposal-gap-mark')).toBeTruthy();
	});

	it('AC5 — Modifier : tant que le panneau est ouvert, la ligne garde son traitement et Accepter part avec lui', async () => {
		const view = await monter([ligne(1, '99.97')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await fireEvent.click(within(rangee(view, 1)).getByTestId('proposal-gap-modify'));
		await view.findByTestId('gap-panel');
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(false);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice_group', bankTransactionId: 1, invoiceIds: [101], differenceAccountId: 6960 },
		]);
	});

	it('AC5 — le panneau ouvert se referme à la relecture d’après le lot, la ligne restée dans la liste (revue P1, L5)', async () => {
		const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')], [ligne(1, '99.97')]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await fireEvent.click(within(rangee(view, 1)).getByTestId('proposal-gap-modify'));
		await view.findByTestId('gap-panel');
		await cocher(view, 2);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(view.getAllByTestId('reconciliation-row')).toHaveLength(1));
		expect(view.queryByTestId('gap-panel')).toBeNull();
		expect(within(rangee(view, 1)).getByTestId('proposal-gap-treated')).toBeTruthy();
	});

	it('AC5 — traitée et « déjà comptabilisée » : la confirmation existante s’ouvre, Annuler n’envoie rien', async () => {
		const p = {
			...ligne(1, '99.97'),
			alreadyBooked: { settlementCount: 0, entryCount: 1, matchedElsewhereCount: 0, providerPostedCount: 0, journalEntryIds: [30] },
		};
		const view = await monter([p]);
		await ouvrirPanneau(view, 1);
		await confirmer(view);
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		await view.findByTestId('already-booked-confirm');
		await fireEvent.click(view.getByTestId('already-booked-confirm-cancel'));
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
	});

	// ---------- Story 108-3 (#2114) : selon le rôle ----------
	// Au Consultation le serveur refuse la lecture des propositions (lib.rs:1283) : la preuve de #2114 est ici,
	// sur le composant, les propositions moquées. Chaque test nomme la mutation qu'il attrape.

	describe('selon le rôle (Story 108-3, #2114)', () => {
		const ROLES_ECRITURE = ['Admin', 'Comptable'] as const;
		const TOUS = [
			'reconciliation-accept-btn',
			'reconciliation-reject-btn',
			'reconciliation-selection-status',
			'manual-match-button',
			'split-button',
			'link-settlement-button',
			'group-settlement-button',
			'proposal-gap-treat',
		];

		function passerA(role: string) {
			authState.login({ userId: '1', username: 'u', role, expiresIn: 900 }, { broadcast: false });
		}

		for (const role of ROLES_ECRITURE) {
			it(`${role} : tous les contrôles (M11, M12, M13, M14)`, async () => {
				passerA(role);
				const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')]);
				for (const t of TOUS) expect(view.queryAllByTestId(t).length, t).toBeGreaterThan(0);
			});
		}

		it('Consultation : lignes, marque et montant de l’écart lisibles ; aucun geste (M11, M12, M13)', async () => {
			passerA('Consultation');
			const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')]);
			// sondes positives : la liste est rendue, l'écart est lisible
			expect(view.getAllByTestId('reconciliation-row')).toHaveLength(2);
			expect(within(rangee(view, 1)).getByTestId('proposal-gap-mark')).toBeTruthy();
			expect(texte(within(rangee(view, 1)).getByTestId('proposal-gap-notice'))).toBe(
				'99.97 payé pour 100.00 dû (écart de 0.03).',
			);
			// l'indication des rejets reste visible au Consultation (reconciliation-unreject.spec.ts:207-210)
			expect(view.getByTestId('reconciliation-rejected-hint')).toBeTruthy();
			for (const t of [...TOUS, 'proposal-gap-modify'])
				expect(view.queryAllByTestId(t).length, t).toBe(0);
		});

		it('Consultation : « Afficher aussi les plus anciennes » est présent quand des transactions sont cachées', async () => {
			passerA('Consultation');
			mockApi.getProposals.mockResolvedValue({
				proposals: [
					makeProposalWithCandidate(1, 101, 1.0),
					...Array.from({ length: 99 }, (_, i) => makeProposalWithoutCandidate(2 + i)),
				],
				hasMore: true,
			} satisfies GetProposalsResponse);
			const view = render(ReconciliationProposals, { bankAccountId: 17 });
			expect((await view.findAllByTestId('reconciliation-row')).length).toBe(100);
			expect(view.queryAllByTestId('reconciliation-show-older-btn')).toHaveLength(1);
			expect(view.queryAllByTestId('reconciliation-accept-btn')).toHaveLength(0);
		});

		it('Consultation, ligne sans proposition : ni Écriture manuelle ni Éclater (M12)', async () => {
			passerA('Consultation');
			const view = await monter([makeProposalWithoutCandidate(7)]);
			expect(view.getAllByTestId('reconciliation-row')).toHaveLength(1);
			expect(view.queryAllByTestId('manual-match-button')).toHaveLength(0);
			expect(view.queryAllByTestId('split-button')).toHaveLength(0);
		});

		it('un écart traité garde son texte quand le rôle passe à Consultation ; seul Modifier disparaît (M12 : garde sur le <p> entier)', async () => {
			const view = await monter([ligne(1, '99.97'), ligne(2, '100.00')]);
			await ouvrirPanneau(view, 1);
			await confirmer(view);
			// sonde positive : en Admin, Modifier est là
			expect(within(rangee(view, 1)).getByTestId('proposal-gap-modify')).toBeTruthy();
			passerA('Consultation');
			await waitFor(() => expect(within(rangee(view, 1)).queryByTestId('proposal-gap-modify')).toBeNull());
			expect(texte(within(rangee(view, 1)).getByTestId('proposal-gap-treated'))).toContain(
				'Écart de 0.03 au compte 6960',
			);
		});
	});
});

// Story 116-5 (#223, AC-10) — la communication du virement sur la ligne de la transaction.
describe('ReconciliationProposals — la communication du virement (Story 116-5)', () => {
	beforeEach(() => vi.clearAllMocks());
	afterEach(() => {
		vi.restoreAllMocks();
		cleanup();
	});

	async function renderWithDetails(details: string) {
		const proposal = makeProposalWithCandidate(1, 101, 1.0);
		proposal.transaction.details = details;
		mockApi.getProposals.mockResolvedValue({ proposals: [proposal], hasMore: false });
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await waitFor(() => expect(view.getByTestId('reconciliation-row')).toBeTruthy());
		return view;
	}

	/** jsdom ne met rien en page : la hauteur du texte entier et celle de la zone coupée sont posées. */
	function stubHeights(full: number, visible: number): void {
		vi.spyOn(Element.prototype, 'scrollHeight', 'get').mockReturnValue(full);
		vi.spyOn(Element.prototype, 'clientHeight', 'get').mockReturnValue(visible);
	}

	it('affiche la communication, sans contrôle quand elle tient en deux lignes', async () => {
		stubHeights(40, 40);
		const view = await renderWithDetails('Facture F-2026-0012');
		const details = view.getByTestId('transaction-details');
		expect(details.textContent?.trim()).toBe('Communication : Facture F-2026-0012');
		expect(details.tagName).toBe('SPAN');
	});

	it.each(['', '   '])('n’affiche rien pour une communication vide (« %s »)', async (details) => {
		const view = await renderWithDetails(details);
		expect(view.queryByTestId('transaction-details')).toBeNull();
	});

	it('échappe les balises et ne résout aucune variable du texte', async () => {
		const text = '<img src=x onerror=alert(1)> <b>F-2026-0012</b> { $text } $&';
		const view = await renderWithDetails(text);
		const details = view.getByTestId('transaction-details');
		expect(details.querySelector('img, b')).toBeNull();
		expect(details.textContent?.trim()).toBe(`Communication : ${text}`);
	});

	it('coupe un texte long à deux lignes et le déplie par un bouton, au clavier comme à la souris', async () => {
		stubHeights(80, 40);
		const long = 'Loyer du mois de mai et charges '.repeat(6) + 'F-2026-0012';
		const view = await renderWithDetails(long);
		const button = await waitFor(() => {
			const el = view.getByTestId('transaction-details');
			expect(el.tagName).toBe('BUTTON');
			return el;
		});
		// Le texte entier est au nom accessible, replié ou non.
		expect(button.textContent?.trim()).toBe(`Communication : ${long}`);
		expect(button.getAttribute('aria-expanded')).toBe('false');
		expect(button.querySelector('.line-clamp-2')).not.toBeNull();
		await fireEvent.click(button);
		expect(button.getAttribute('aria-expanded')).toBe('true');
		expect(button.querySelector('.line-clamp-2')).toBeNull();
		await fireEvent.click(button);
		expect(button.getAttribute('aria-expanded')).toBe('false');
	});
});

// Story 116-6 (#223) — la ligne en attente d'un geste : choisir une facture, confirmer un client.
describe('ReconciliationProposals — la ligne en attente d’un geste (Story 116-6)', () => {
	type P = GetProposalsResponse['proposals'][number];
	const CHOOSE = { kind: 'choose', reason: 'several_customers' } as const;
	const CONFIRM = { kind: 'confirm', reason: 'doubtful_name' } as const;

	/** Une ligne de `amount`, payée par « Rossi Marc », aux factures `[id, client, reste dû]`. */
	function ligne(
		tx: number,
		review: P['review'],
		factures: [number, string, string?][],
		amount = '100.00',
	): P {
		const p = makeProposalWithCandidate(tx, 0, 0.6);
		return {
			...p,
			transaction: { ...p.transaction, amount, counterpartyName: 'Rossi Marc' },
			review,
			candidates: factures.map(([id, contactName, due = '100.00']) => ({
				...p.candidates[0],
				invoiceId: id,
				invoiceNumber: `F-${id}`,
				invoiceAmount: due,
				contactName,
				contactId: id,
				dueDate: id === 21 ? '2026-06-09' : null,
			})),
		};
	}

	const homonymes = (tx = 1) => ligne(tx, CHOOSE, [[21, 'Marc Rossi'], [22, 'Marc Rossi'], [23, 'Marc Rossini']]);
	const douteux = (tx = 1) => ligne(tx, CONFIRM, [[21, 'Marc Antonio Rossi'], [22, 'Anna Müller']]);

	async function monter(proposals: P[], suite?: P[]) {
		mockApi.getProposals
			.mockResolvedValueOnce({ proposals, hasMore: false })
			.mockResolvedValue({ proposals: suite ?? proposals, hasMore: false });
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}
	type V = Awaited<ReturnType<typeof monter>>;

	function rangee(view: V, tx: number) {
		return within(
			view.getAllByTestId('reconciliation-row').find((e) => e.dataset.txId === String(tx)) as HTMLElement,
		);
	}
	const cocher = (view: V, tx: number) => fireEvent.click(rangee(view, tx).getByTestId('tx-checkbox'));
	const accepter = (view: V) => view.getByTestId('reconciliation-accept-btn') as HTMLButtonElement;
	const texte = (el: Element | null) => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
	/** Les textes que désigne `aria-describedby`, tous présents à l'écran. */
	function decrit(el: Element): string[] {
		return (el.getAttribute('aria-describedby') ?? '')
			.split(' ')
			.filter(Boolean)
			.map((id) => {
				const cible = document.getElementById(id);
				if (!cible) throw new Error(`description absente : ${id}`);
				return texte(cible);
			});
	}
	async function choisir(view: V, tx: number, bouton: string, invoiceId: number) {
		await fireEvent.click(rangee(view, tx).getByTestId(bouton));
		const panneau = within(await view.findByTestId('invoice-choice-panel'));
		await fireEvent.click(panneau.getAllByRole('radio').find((r) => (r as HTMLInputElement).value === String(invoiceId))!);
		await fireEvent.click(panneau.getByTestId('invoice-choice-confirm'));
		await waitFor(() => expect(view.queryByTestId('invoice-choice-panel')).toBeNull());
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getProposals.mockReset();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});
	afterEach(() => cleanup());

	it('nom douteux : les deux noms ; Accepter grisé, sa raison visible et reliée, puis actif', async () => {
		const view = await monter([douteux()]);
		const phrase = 'Le nom du payeur ne correspond pas exactement. Banque : Rossi Marc. Client : Marc Antonio Rossi.';
		expect(texte(rangee(view, 1).getByTestId('proposal-review-reason'))).toBe(phrase);
		expect(rangee(view, 1).getByTestId('candidate-top-1')).toBeTruthy();
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		expect(decrit(accepter(view))).toEqual([
			'Des lignes cochées attendent votre choix ou votre confirmation : répondez, ou décochez-les, avant d’accepter.',
			phrase,
		]);
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-confirm'));
		expect(accepter(view).disabled).toBe(false);
		expect(accepter(view).getAttribute('aria-describedby')).toBeNull();
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 21 },
			]),
		);
	});

	it('la confirmation se retire ; un nom absent du relevé se dit', async () => {
		const p = douteux();
		p.transaction.counterpartyName = null;
		const view = await monter([p]);
		expect(texte(rangee(view, 1).getByTestId('proposal-review-reason'))).toContain('Banque : non indiqué.');
		await cocher(view, 1);
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-confirm'));
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-confirm'));
		expect(accepter(view).disabled).toBe(true);
	});

	it('lot mixte : la ligne en attente retient le lot, même par un clic forcé ; décochée, elle ne retient plus', async () => {
		const view = await monter([homonymes(1), ligne(2, null, [[31, 'Zoé Favre']])]);
		await cocher(view, 1);
		await cocher(view, 2);
		expect(accepter(view).disabled).toBe(true);
		// `onAccept` a sa propre garde : le bouton dégrisé de force ne fait rien partir (M5).
		accepter(view).disabled = false;
		await fireEvent.click(accepter(view));
		await Promise.resolve();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		// *Rejeter*, *Régler des factures…* et l'écriture manuelle restent offerts.
		expect((view.getByTestId('reconciliation-reject-btn') as HTMLButtonElement).disabled).toBe(false);
		for (const t of ['group-settlement-button', 'manual-match-button']) {
			expect((rangee(view, 1).getByTestId(t) as HTMLButtonElement).disabled, t).toBe(false);
		}
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 2, invoiceId: 31 },
			]),
		);
	});

	it('avant le choix, ni facture, ni score, ni écart ; après, ceux de la facture choisie', async () => {
		const view = await monter([ligne(1, CHOOSE, [[21, 'Marc Rossi', '100.05'], [22, 'Marc Rossi', '100.10']])]);
		const sans = ['candidate-top-1', 'score-badge', 'proposal-gap-mark', 'proposal-gap-notice'];
		for (const t of sans) expect(rangee(view, 1).queryByTestId(t), t).toBeNull();
		expect(texte(view.getAllByTestId('reconciliation-row')[0])).not.toMatch(/F-2\d|100\.05|Marc Rossi/);
		expect(texte(rangee(view, 1).getByTestId('proposal-review-reason'))).toBe(
			'Le nom du payeur correspond à plusieurs clients. Choisissez la bonne facture.',
		);
		await choisir(view, 1, 'proposal-review-choose', 22);
		for (const t of sans) expect(rangee(view, 1).getByTestId(t), t).toBeTruthy();
		expect(texte(rangee(view, 1).getByTestId('candidate-top-1'))).toContain('Marc Rossi — F-22');
		expect(texte(rangee(view, 1).getByTestId('proposal-gap-notice'))).toContain('100.10');
		// Le choix reste modifiable, et l'écart de la facture choisie attend à son tour.
		expect(rangee(view, 1).getByTestId('proposal-review-other')).toBeTruthy();
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		expect(view.getByTestId('reconciliation-gap-accept-blocked')).toBeTruthy();
		expect(view.queryByTestId('reconciliation-review-missing')).toBeNull();
	});

	it('le panneau : rien de coché, bouton grisé et sa raison reliée ; cocher ne ferme rien ; le choix rend le focus à la ligne', async () => {
		const view = await monter([homonymes()]);
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-choose'));
		const panneau = within(await view.findByTestId('invoice-choice-panel'));
		const radios = panneau.getAllByRole('radio') as HTMLInputElement[];
		expect(radios.map((r) => r.checked)).toEqual([false, false, false]);
		expect(document.activeElement).toBe(radios[0]);
		expect(texte(radios[0].closest('label'))).toBe('Marc Rossi, facture F-21 du 10.05.2026, 100.00 dû, échéance 09.06.2026');
		expect(texte(radios[1].closest('label'))).toContain('échéance —');
		const bouton = panneau.getByTestId('invoice-choice-confirm') as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);
		expect(decrit(bouton)).toEqual(['Choisissez la facture que ce paiement règle.']);
		// Annuler, puis l'action (BO1).
		expect(panneau.getAllByRole('button').map((b) => texte(b))).toEqual(['Annuler', 'Choisir la facture']);
		await fireEvent.click(radios[2]);
		expect(view.getByTestId('invoice-choice-panel')).toBeTruthy();
		expect(rangee(view, 1).queryByTestId('candidate-top-1')).toBeNull();
		expect(bouton.disabled).toBe(false);
		await fireEvent.click(bouton);
		await waitFor(() => expect(view.queryByTestId('invoice-choice-panel')).toBeNull());
		expect(rangee(view, 1).getByTestId('candidate-top-1').dataset.invoiceId).toBe('23');
		await waitFor(() => expect(document.activeElement).toBe(view.getByTestId('reconciliation-row')));
		// Rouvert, il montre la facture en cours.
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-other'));
		await view.findByTestId('invoice-choice-panel');
		const encore = within(view.getByTestId('invoice-choice-panel')).getAllByRole('radio') as HTMLInputElement[];
		expect(encore.map((r) => r.checked)).toEqual([false, false, true]);
	});

	it.each(['Échap', 'Annuler'])('%s : rien ne change, le focus revient au bouton d’ouverture', async (geste) => {
		const view = await monter([douteux()]);
		const ouvrir = rangee(view, 1).getByTestId('proposal-review-other');
		await fireEvent.click(ouvrir);
		const panneau = await view.findByTestId('invoice-choice-panel');
		const radios = within(panneau).getAllByRole('radio') as HTMLInputElement[];
		// Rien n'est coché sans choix, même la facture en cours.
		expect(radios.some((r) => r.checked)).toBe(false);
		await fireEvent.click(radios[0]);
		if (geste === 'Échap') await fireEvent.keyDown(radios[0], { key: 'Escape' });
		else await fireEvent.click(within(panneau).getByTestId('invoice-choice-cancel'));
		await waitFor(() => expect(view.queryByTestId('invoice-choice-panel')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(ouvrir));
		expect(rangee(view, 1).getByTestId('candidate-top-1').dataset.invoiceId).toBe('21');
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
	});

	it('un choix vaut confirmation ; « Choisir une autre facture » seulement s’il y en a une autre', async () => {
		const view = await monter([douteux(1), ligne(2, CONFIRM, [[31, 'Marc Antonio Rossi']])]);
		expect(rangee(view, 2).queryByTestId('proposal-review-other')).toBeNull();
		await choisir(view, 1, 'proposal-review-other', 22);
		expect(rangee(view, 1).queryByTestId('proposal-review-confirm')).toBeNull();
		await cocher(view, 1);
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 22 },
			]),
		);
	});

	it('un seul panneau ouvert à la fois, choix ou écart', async () => {
		const view = await monter([homonymes(1), ligne(2, null, [[31, 'Zoé Favre', '100.05']])]);
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-choose'));
		await view.findByTestId('invoice-choice-panel');
		await fireEvent.click(rangee(view, 2).getByTestId('proposal-gap-treat'));
		await view.findByTestId('gap-panel');
		expect(view.queryByTestId('invoice-choice-panel')).toBeNull();
	});

	/** Répond aux deux premières lignes, puis accepte la troisième : la liste se relit. */
	async function repondrePuisRelire(suite: P[]) {
		const view = await monter([homonymes(1), douteux(2), ligne(3, null, [[31, 'Zoé Favre']])], suite);
		await choisir(view, 1, 'proposal-review-choose', 22);
		await fireEvent.click(rangee(view, 2).getByTestId('proposal-review-confirm'));
		await cocher(view, 3);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(view.getAllByTestId('reconciliation-row')).toHaveLength(2));
		return view;
	}

	it('après rechargement, le geste est gardé', async () => {
		const view = await repondrePuisRelire([homonymes(1), douteux(2)]);
		expect(rangee(view, 1).getByTestId('candidate-top-1').dataset.invoiceId).toBe('22');
		expect((rangee(view, 2).getByTestId('proposal-review-confirm') as HTMLInputElement).checked).toBe(true);
		expect(view.queryAllByTestId('proposal-review-lost')).toHaveLength(0);
		await cocher(view, 1);
		await cocher(view, 2);
		expect(accepter(view).disabled).toBe(false);
	});

	it('après rechargement, l’écart traité sur une facture choisie non première tient (AC-8)', async () => {
		vi.mocked(fetchAccountsMock).mockResolvedValue([
			{ id: 6960, number: '6960', name: 'Différences d’arrondi', accountType: 'Expense', active: true, postable: true },
		] as never);
		invoicesMock.getInvoiceSettings.mockResolvedValue({
			defaultRoundingAccountId: 6960,
			defaultBankFeesAccountId: null,
			defaultBadDebtAccountId: null,
			differenceRoundingThreshold: '0.05',
			groupSettlementMaxDifference: '5.00',
		});
		const aEcart = () => ligne(1, CHOOSE, [[21, 'Marc Rossi'], [22, 'Marc Rossi', '100.05']]);
		const view = await monter([aEcart(), ligne(3, null, [[31, 'Zoé Favre']])], [aEcart()]);
		await choisir(view, 1, 'proposal-review-choose', 22);
		await cocher(view, 1);
		expect(accepter(view).disabled, 'écart non traité').toBe(true);
		await cocher(view, 1);
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-gap-treat'));
		const confirmer = (await view.findByTestId('gap-panel-confirm')) as HTMLButtonElement;
		await waitFor(() => expect(confirmer.disabled).toBe(false));
		await fireEvent.click(confirmer);
		await waitFor(() => expect(view.queryByTestId('gap-panel')).toBeNull());

		// La troisième ligne part : la liste se relit, l'ordre du serveur en tête.
		await cocher(view, 3);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(view.getAllByTestId('reconciliation-row')).toHaveLength(1));
		expect(rangee(view, 1).getByTestId('candidate-top-1').dataset.invoiceId).toBe('22');
		await cocher(view, 1);
		expect(view.queryByTestId('reconciliation-gap-accept-blocked')).toBeNull();
		expect(accepter(view).disabled).toBe(false);
	});

	it('après rechargement, le geste tombe si le reste dû a changé, et la ligne le dit jusqu’au suivant', async () => {
		const view = await repondrePuisRelire([
			ligne(1, CHOOSE, [[21, 'Marc Rossi'], [22, 'Marc Rossi', '60.00']]),
			ligne(2, CONFIRM, [[21, 'Marc Antonio Rossi', '60.00']], '60.00'),
		]);
		for (const tx of [1, 2]) {
			expect(texte(rangee(view, tx).getByTestId('proposal-review-lost'))).toBe(
				'Ce que Kesh propose pour ce paiement a changé : votre réponse n’est plus valable. Vérifiez la ligne.',
			);
		}
		expect(rangee(view, 1).queryByTestId('candidate-top-1')).toBeNull();
		await cocher(view, 1);
		await cocher(view, 2);
		expect(accepter(view).disabled).toBe(true);
		await choisir(view, 1, 'proposal-review-choose', 21);
		await fireEvent.click(rangee(view, 2).getByTestId('proposal-review-confirm'));
		expect(view.queryAllByTestId('proposal-review-lost')).toHaveLength(0);
		expect(accepter(view).disabled).toBe(false);
	});

	it('la facture partie, plus aucune candidate : la ligne le dit ; la cocher lève la phrase', async () => {
		const view = await repondrePuisRelire([ligne(1, null, []), ligne(2, null, [[22, 'Anna Müller']])]);
		for (const tx of [1, 2]) {
			expect(texte(rangee(view, tx).getByTestId('proposal-review-lost')), `${tx}`).toContain('votre réponse n’est plus valable');
		}
		// Plus aucun choix ni confirmation n'est demandé : cocher la ligne vaut geste, et d'elle seule.
		await cocher(view, 1);
		expect(rangee(view, 1).queryByTestId('proposal-review-lost')).toBeNull();
		expect(rangee(view, 2).getByTestId('proposal-review-lost')).toBeTruthy();
		await cocher(view, 2);
		expect(rangee(view, 2).queryByTestId('proposal-review-lost')).toBeNull();
	});

	it('la facture payée entre-temps, l’avis de la référence QR à sa place : la ligne dit aussi la réponse tombée', async () => {
		const view = await repondrePuisRelire([designatedRow(1, 'paid', 'L-2026-0001'), ligne(2, null, [])]);
		expect(rangee(view, 1).getByTestId('proposal-notice')).toBeTruthy();
		expect(texte(rangee(view, 1).getByTestId('proposal-review-lost'))).toContain('votre réponse n’est plus valable');
	});

	it('réponse tombée : la case de la ligne la désigne, jusqu’au geste qui lève la phrase', async () => {
		const view = await repondrePuisRelire([ligne(1, null, []), ligne(2, null, [[22, 'Anna Müller']])]);
		for (const tx of [1, 2]) {
			const caseLigne = rangee(view, tx).getByTestId('tx-checkbox');
			expect(decrit(caseLigne), `${tx}`).toEqual([texte(rangee(view, tx).getByTestId('proposal-review-lost'))]);
			await cocher(view, tx);
			expect(caseLigne.getAttribute('aria-describedby'), `${tx}`).toBeNull();
		}
	});

	it('homonymes : la ligne dit lequel est retenu, comme la liste', async () => {
		const p = homonymes();
		p.candidates[0].clientNumber = 'C-7';
		p.candidates[0].contactCity = 'Lausanne';
		p.candidates[1].contactCity = 'Vevey';
		const view = await monter([p]);
		await choisir(view, 1, 'proposal-review-choose', 22);
		expect(texte(rangee(view, 1).getByTestId('candidate-top-1'))).toContain('Marc Rossi (Vevey) — F-22');
		await choisir(view, 1, 'proposal-review-other', 21);
		expect(texte(rangee(view, 1).getByTestId('candidate-top-1'))).toContain('Marc Rossi (C-7, Lausanne) — F-21');
	});

	it('la phrase tient à la coche tant que la ligne attend une réponse', async () => {
		const view = await repondrePuisRelire([
			ligne(1, CHOOSE, [[21, 'Marc Rossi'], [23, 'Marc Rossini']]),
			ligne(2, CONFIRM, [[22, 'Anna Maria Müller']]),
		]);
		for (const tx of [1, 2]) {
			await cocher(view, tx);
			expect(rangee(view, tx).getByTestId('proposal-review-lost'), `${tx}`).toBeTruthy();
		}
	});
});

// Story 116-2a (#223, AC-3, AC-6 à AC-8, AC-10) — la ligne d'un loyer payé en moins. Montants inventés,
// seuil 0.05, plafond 5.00, arrondi 6960.
describe('ReconciliationProposals — un loyer payé en moins (Story 116-2a)', () => {
	type P = GetProposalsResponse['proposals'][number];
	const reglages = (over: Record<string, unknown> = {}) => ({
		defaultRoundingAccountId: 6960,
		defaultBankFeesAccountId: null,
		defaultBadDebtAccountId: 3805,
		differenceRoundingThreshold: '0.05',
		groupSettlementMaxDifference: '5.00',
		...over,
	});

	/** Le loyer de novembre de « Rossi Marc », dû 1500.00, payé `amount`. */
	function loyer(tx: number, amount: string, over: Partial<P['candidates'][number]> = {}, id = 20 + tx): P {
		const p = makeProposalWithCandidate(tx, id, 0.6, { invoiceAmount: '1500.00', invoiceTotalTtc: null });
		return {
			...p,
			transaction: { ...p.transaction, amount },
			candidates: [
				{
					...p.candidates[0],
					invoiceNumber: `F-${id}`,
					contactName: 'Marc Rossi',
					contactId: 5,
					leaseKind: 'rent' as const,
					leasePeriodStart: '2026-11-01',
					leasePeriodEnd: '2026-11-30',
					leaseAbandonedCount: 0,
					...over,
				},
			],
		};
	}

	async function monter(proposals: P[], suite?: P[]) {
		mockApi.getProposals
			.mockResolvedValueOnce({ proposals, hasMore: false })
			.mockResolvedValue({ proposals: suite ?? proposals, hasMore: false });
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}
	type V = Awaited<ReturnType<typeof monter>>;
	const rangee = (view: V, tx: number) =>
		within(view.getAllByTestId('reconciliation-row').find((e) => e.dataset.txId === String(tx)) as HTMLElement);
	const cocher = (view: V, tx: number) => fireEvent.click(rangee(view, tx).getByTestId('tx-checkbox'));
	const accepter = (view: V) => view.getByTestId('reconciliation-accept-btn') as HTMLButtonElement;
	const texte = (el: Element | null) => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
	const decrit = (el: Element) =>
		(el.getAttribute('aria-describedby') ?? '')
			.split(' ')
			.filter(Boolean)
			.map((id) => texte(document.getElementById(id)))
			.join(' ');

	async function ouvrir(view: V, tx: number) {
		await fireEvent.click(await rangee(view, tx).findByTestId('proposal-gap-treat'));
		return within(await view.findByTestId('rent-rest-panel'));
	}
	async function repondre(view: V, tx: number, sort: 'keep' | 'drop') {
		const panneau = await ouvrir(view, tx);
		await waitFor(() => expect((panneau.getByTestId(`rent-rest-${sort}`) as HTMLInputElement).disabled).toBe(false));
		await fireEvent.click(panneau.getByTestId(`rent-rest-${sort}`));
		await fireEvent.click(panneau.getByTestId('rent-rest-confirm'));
		await waitFor(() => expect(view.queryByTestId('rent-rest-panel')).toBeNull());
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getProposals.mockReset();
		vi.mocked(fetchAccountsMock).mockResolvedValue([
			{ id: 6960, number: '6960', name: 'Différences d’arrondi', accountType: 'Expense', active: true, postable: true },
		] as never);
		invoicesMock.getInvoiceSettings.mockReset();
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages());
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});
	afterEach(() => cleanup());

	it('au-delà du seuil : locataire, période et reste dit, sans marque ; Accepter actif, envoi en `invoice`', async () => {
		const view = await monter([loyer(1, '1400.00')]);
		const phrase = await rangee(view, 1).findByTestId('proposal-rent-partial');
		expect(texte(phrase)).toMatch(/^1.?400\.00 payé pour 1.?500\.00 dû ; il restera 100\.00 à payer\.$/);
		expect(texte(rangee(view, 1).getByTestId('candidate-top-1'))).toContain(
			'Loyer du 01.11.2026 au 30.11.2026, Marc Rossi — F-21',
		);
		for (const t of ['proposal-gap-mark', 'proposal-gap-treat', 'proposal-gap-notice']) {
			expect(rangee(view, 1).queryByTestId(t), t).toBeNull();
		}
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(false);
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 21 },
			]),
		);
		expect(invoicesMock.writeOffInvoice).not.toHaveBeenCalled();
	});

	it('jusqu’au seuil : marque, Accepter grisé et sa raison reliée ; le panneau n’a rien de coché', async () => {
		const view = await monter([loyer(1, '1499.97')]);
		await rangee(view, 1).findByTestId('proposal-gap-mark');
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		expect(decrit(accepter(view))).toContain('1 ligne cochée porte « Écart à traiter »');
		const panneau = await ouvrir(view, 1);
		expect(view.queryByTestId('gap-panel')).toBeNull();
		const radios = panneau.getAllByRole('radio') as HTMLInputElement[];
		expect(radios.map((r) => r.checked)).toEqual([false, false]);
		expect(document.activeElement).toBe(radios[0]);
		const bouton = panneau.getByTestId('rent-rest-confirm') as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);
		expect(decrit(bouton)).toContain('Que faire des 0.03 qui manquent ?');
		expect(panneau.getAllByRole('button').map((b) => texte(b))).toEqual(['Annuler', 'Traiter l’écart']);
	});

	it.each(['Échap', 'Annuler'])('%s ferme le panneau sans réponse et rend le focus au bouton', async (geste) => {
		const view = await monter([loyer(1, '1499.97')]);
		const panneau = await ouvrir(view, 1);
		await fireEvent.click(panneau.getByTestId('rent-rest-keep'));
		if (geste === 'Échap') await fireEvent.keyDown(panneau.getByTestId('rent-rest-keep'), { key: 'Escape' });
		else await fireEvent.click(panneau.getByTestId('rent-rest-cancel'));
		await waitFor(() => expect(view.queryByTestId('rent-rest-panel')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(rangee(view, 1).getByTestId('proposal-gap-treat')));
	});

	it('lot de deux loyers : une réponse chacun, gardé en `invoice`, abandonné au compte d’arrondi, sans perte', async () => {
		const view = await monter([loyer(1, '1499.97'), loyer(2, '1499.96')]);
		await repondre(view, 1, 'keep');
		await waitFor(() => expect(document.activeElement).toBe(view.getAllByTestId('reconciliation-row')[0]));
		await cocher(view, 1);
		await cocher(view, 2);
		expect(accepter(view).disabled, 'le second attend').toBe(true);
		await repondre(view, 2, 'drop');
		expect(texte(rangee(view, 1).getByTestId('proposal-gap-treated'))).toContain('il restera 0.03 à payer.');
		expect(texte(rangee(view, 2).getByTestId('proposal-gap-treated'))).toBe(
			'Écart de 0.04 au compte 6960 Différences d’arrondi.',
		);
		expect(accepter(view).disabled).toBe(false);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [1, 2].map((tx) => ({
				bankTransactionId: tx,
				invoiceId: 20 + tx,
				supplierInvoiceId: null,
				journalEntryId: 9,
				score: { total: 1, amountScore: 0, referenceScore: 0, contactScore: 0 },
			})),
			failed: [],
		} as AcceptResponse);
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 21 },
				{ type: 'invoice_group', bankTransactionId: 2, invoiceIds: [22], differenceAccountId: 6960 },
			]),
		);
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		expect(invoicesMock.writeOffInvoice).not.toHaveBeenCalled();
	});

	/** Garde le reste de la première ligne, puis accepte la seconde : la liste et les réglages se relisent. */
	async function repondrePuisRelire(suite: P[]) {
		const view = await monter([loyer(1, '1499.97'), loyer(3, '1500.00')], suite);
		await repondre(view, 1, 'keep');
		await cocher(view, 3);
		await fireEvent.click(accepter(view));
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(view.getAllByTestId('reconciliation-row')).toHaveLength(1));
		return view;
	}

	it('au rechargement, la réponse est gardée ; elle tombe et se dit si le dû change', async () => {
		const view = await repondrePuisRelire([loyer(1, '1499.97')]);
		await rangee(view, 1).findByTestId('proposal-gap-treated');
		expect(rangee(view, 1).queryByTestId('proposal-review-lost')).toBeNull();
		cleanup();
		mockApi.getProposals.mockReset();
		const autre = await repondrePuisRelire([loyer(1, '1499.97', { invoiceAmount: '1499.99' })]);
		await rangee(autre, 1).findByTestId('proposal-gap-treat');
		expect(rangee(autre, 1).getByTestId('proposal-review-lost')).toBeTruthy();
		// Cocher la ligne ne lève pas la phrase : une réponse est encore attendue.
		await cocher(autre, 1);
		expect(rangee(autre, 1).getByTestId('proposal-review-lost')).toBeTruthy();
		await repondre(autre, 1, 'keep');
		expect(rangee(autre, 1).queryByTestId('proposal-review-lost')).toBeNull();
	});

	it('au rechargement, le seuil mis à 0 : la réponse tombe, le reste demeure dû, Accepter actif', async () => {
		invoicesMock.getInvoiceSettings
			.mockResolvedValueOnce(reglages())
			.mockResolvedValue(reglages({ differenceRoundingThreshold: '0.00' }));
		const view = await repondrePuisRelire([loyer(1, '1499.97')]);
		await rangee(view, 1).findByTestId('proposal-rent-partial');
		expect(rangee(view, 1).getByTestId('proposal-review-lost')).toBeTruthy();
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(false);
	});

	it('liste des comptes pas encore lue, ou illisible : abandonner attend sans rien affirmer', async () => {
		for (const cas of ['en cours', 'échec'] as const) {
			vi.mocked(fetchAccountsMock).mockReset();
			if (cas === 'échec') vi.mocked(fetchAccountsMock).mockRejectedValue(new Error('x'));
			else vi.mocked(fetchAccountsMock).mockReturnValue(new Promise(() => {}));
			invoicesMock.getInvoiceSettings.mockResolvedValue(reglages());
			const view = await monter([loyer(1, '1499.97')]);
			const panneau = await ouvrir(view, 1);
			const abandonner = panneau.getByTestId('rent-rest-drop') as HTMLInputElement;
			expect(abandonner.disabled, cas).toBe(true);
			expect(abandonner.getAttribute('aria-describedby'), cas).toBeNull();
			expect(panneau.queryByTestId('rent-rest-drop-hint'), cas).toBeNull();
			expect((panneau.getByTestId('rent-rest-keep') as HTMLInputElement).disabled, cas).toBe(false);
			view.unmount();
		}
	});

	it('sans compte d’arrondi désigné : abandonner est grisé et dit pourquoi, garder reste offert', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue(reglages({ defaultRoundingAccountId: null }));
		const view = await monter([loyer(1, '1499.97')]);
		const panneau = await ouvrir(view, 1);
		expect((panneau.getByTestId('rent-rest-drop') as HTMLInputElement).disabled).toBe(true);
		expect(texte(panneau.getByTestId('rent-rest-drop-hint'))).toContain('Aucun compte de différences d’arrondi');
		expect((panneau.getByTestId('rent-rest-keep') as HTMLInputElement).disabled).toBe(false);
	});

	it('réglages pas encore lus : Accepter attend sans rien annoncer ; illisibles : aucune question, Accepter actif', async () => {
		let rejeter: (e: unknown) => void = () => {};
		invoicesMock.getInvoiceSettings.mockReturnValue(new Promise((_, ko) => (rejeter = ko)));
		const view = await monter([loyer(1, '1499.97')]);
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		expect(view.queryByTestId('reconciliation-gap-accept-blocked')).toBeNull();
		expect(rangee(view, 1).queryByTestId('proposal-gap-mark')).toBeNull();
		rejeter(new Error('illisible'));
		await rangee(view, 1).findByTestId('proposal-rent-partial');
		expect(rangee(view, 1).queryByTestId('proposal-gap-treat')).toBeNull();
		await waitFor(() => expect(accepter(view).disabled).toBe(false));
	});

	it('rappel des abandons : montré sans rien griser, absent à zéro', async () => {
		const view = await monter([loyer(1, '1499.97', { leaseAbandonedCount: 1 }), loyer(2, '1499.97')]);
		const panneau = await ouvrir(view, 1);
		expect(texte(panneau.getByTestId('rent-rest-history'))).toContain('sur douze mois : 1.');
		await waitFor(() => expect((panneau.getByTestId('rent-rest-drop') as HTMLInputElement).disabled).toBe(false));
		await fireEvent.click(panneau.getByTestId('rent-rest-cancel'));
		await waitFor(() => expect(view.queryByTestId('rent-rest-panel')).toBeNull());
		expect((await ouvrir(view, 2)).queryByTestId('rent-rest-history')).toBeNull();
	});

	it('loyers trop nombreux : une ligne à avis le dit aussi (réunion avec la Story 120-1)', async () => {
		const view = await monter([{ ...designatedRow(1, 'paid', 'L-2026-0001'), rentsTruncated: true }]);
		expect(rangee(view, 1).getByTestId('proposal-notice')).toBeTruthy();
		expect(rangee(view, 1).getByTestId('proposal-rents-truncated')).toBeTruthy();
	});

	it('loyers trop nombreux : la ligne le dit, avec ou sans candidate ; une liste sans loyer ne lit pas les réglages', async () => {
		const sans = { ...makeProposalWithoutCandidate(2), rentsTruncated: true };
		const avec = { ...makeProposalWithCandidate(1, 21, 0.6), rentsTruncated: true };
		const view = await monter([avec, sans, makeProposalWithCandidate(3, 23, 0.6)]);
		for (const tx of [1, 2]) {
			expect(texte(rangee(view, tx).getByTestId('proposal-rents-truncated')), `${tx}`).toContain(
				'Cherchez le loyer par « Régler des factures… ».',
			);
		}
		expect(rangee(view, 3).queryByTestId('proposal-rents-truncated')).toBeNull();
		expect(invoicesMock.getInvoiceSettings).not.toHaveBeenCalled();
	});
});

// Story 116-2b (#223, AC-1, AC-3, AC-6 à AC-9) — loyers ambigus et mois restant dus. Données inventées.
describe('ReconciliationProposals — loyers ambigus (Story 116-2b)', () => {
	type P = GetProposalsResponse['proposals'][number];
	const INCERTAIN = { kind: 'choose', reason: 'rent_uncertain' } as const;
	const VIEUX = { kind: 'confirm', reason: 'old_rent_unknown_payer' } as const;
	const AUTRE_CLIENT = { kind: 'confirm', reason: 'rent_other_customer' } as const;

	/** Les loyers de septembre à décembre 2026 de « Marc Rossi », du même bail. */
	const ouverts = [9, 10, 11, 12].map((m) => ({
		invoiceId: m,
		invoiceNumber: `L-${m}`,
		leaseId: 1,
		unitLabel: 'Appartement 3',
		buildingName: 'Les Tilleuls',
		periodStart: `2026-${String(m).padStart(2, '0')}-01`,
		periodEnd: `2026-${String(m).padStart(2, '0')}-28`,
		amountDue: '1500.00',
		dueDate: `2026-${String(m).padStart(2, '0')}-01`,
	}));

	/** Une ligne de 1500.00 payée le 28 décembre ; candidates : les loyers `mois`, puis `autres`. */
	function ligne(tx: number, mois: number[], review: P['review'] = null, autres: ('voisin' | 'ordinaire')[] = []): P {
		const p = makeProposalWithCandidate(tx, 0, 0.6, { invoiceAmount: '1500.00', invoiceTotalTtc: null });
		const base = { ...p.candidates[0], invoiceAmount: '1500.00', contactName: 'Marc Rossi', contactId: 5 };
		return {
			...p,
			transaction: { ...p.transaction, amount: '1500.00', bookingDate: '2026-12-28', valueDate: null, counterpartyName: 'Tiers' },
			review,
			candidates: [
				...mois.map((m) => {
					const r = ouverts.find((o) => o.invoiceId === m)!;
					return {
						...base,
						invoiceId: m,
						invoiceNumber: r.invoiceNumber,
						invoiceDate: r.periodStart,
						dueDate: r.dueDate,
						leaseId: 1,
						leaseKind: 'rent' as const,
						leasePeriodStart: r.periodStart,
						leasePeriodEnd: r.periodEnd,
						openRents: ouverts,
					};
				}),
				...autres.map((genre) =>
					genre === 'ordinaire'
						? { ...base, invoiceId: 91, invoiceNumber: 'F-91', leaseKind: null }
						: {
								...base,
								invoiceId: 90,
								invoiceNumber: 'L-90',
								contactName: 'Anna Müller',
								contactId: 6,
								leaseId: 2,
								leaseKind: 'rent' as const,
								leasePeriodStart: '2026-12-01',
								leasePeriodEnd: '2026-12-31',
								openRents: [{ ...ouverts[3], invoiceId: 90, leaseId: 2, unitLabel: 'Studio' }],
							},
				),
			],
		};
	}

	async function monter(proposals: P[]) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false });
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}
	type V = Awaited<ReturnType<typeof monter>>;
	const rangee = (view: V, tx: number) =>
		within(view.getAllByTestId('reconciliation-row').find((e) => e.dataset.txId === String(tx)) as HTMLElement);
	const cocher = (view: V, tx: number) => fireEvent.click(rangee(view, tx).getByTestId('tx-checkbox'));
	const accepter = (view: V) => view.getByTestId('reconciliation-accept-btn') as HTMLButtonElement;
	const texte = (el: Element | null) => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
	const lignesDe = (el: Element) => [...el.querySelectorAll('li')].map(texte);

	async function ouvrir(view: V, tx: number, bouton: string) {
		await fireEvent.click(rangee(view, tx).getByTestId(bouton));
		const panneau = within(await view.findByTestId('invoice-choice-panel'));
		return { panneau, radios: panneau.getAllByRole('radio') as HTMLInputElement[] };
	}
	async function choisir(view: V, tx: number, bouton: string, invoiceId: number) {
		const { panneau, radios } = await ouvrir(view, tx, bouton);
		await fireEvent.click(radios.find((r) => r.value === String(invoiceId))!);
		await fireEvent.click(panneau.getByTestId('invoice-choice-confirm'));
		await waitFor(() => expect(view.queryByTestId('invoice-choice-panel')).toBeNull());
	}

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getProposals.mockReset();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] } satisfies AcceptResponse);
	});
	afterEach(() => {
		cleanup();
	});

	it('choix obligatoire : la phrase, rien de coché, aucun mois ; après, le mois réglé et ceux qui restent', async () => {
		const view = await monter([ligne(1, [9, 12], INCERTAIN, ['voisin', 'ordinaire'])]);
		expect(texte(rangee(view, 1).getByTestId('proposal-review-reason'))).toBe(
			'Plusieurs factures peuvent correspondre à ce paiement. Choisissez la bonne.',
		);
		expect(rangee(view, 1).queryByTestId('candidate-top-1')).toBeNull();
		expect(rangee(view, 1).queryByTestId('proposal-rent-summary')).toBeNull();
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		const { panneau, radios } = await ouvrir(view, 1, 'proposal-review-choose');
		expect(radios.map((r) => r.checked)).toEqual([false, false, false, false]);
		const options = panneau.getAllByRole('radio').map((r) => texte(r.closest('label')));
		expect(options[0]).toMatch(
			/^Anna Müller, Les Tilleuls, Studio, loyer du 01\.12\.2026 au 31\.12\.2026, facture L-90, 1.?500\.00 dû, échéance /,
		);
		await fireEvent.click(panneau.getByTestId('invoice-choice-cancel'));
		await choisir(view, 1, 'proposal-review-choose', 12);
		expect(texte(rangee(view, 1).getByTestId('proposal-rent-settles'))).toBe(
			'Ce paiement réglera le loyer : 01.12.2026 – 28.12.2026.',
		);
		expect(lignesDe(rangee(view, 1).getByTestId('proposal-rent-overdue'))).toHaveLength(3);
		expect(accepter(view).disabled).toBe(false);
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 12 },
			]),
		);
	});

	it('choix facultatif : la ligne n’attend rien ; le proposé coché, ni autre client ni facture ordinaire', async () => {
		const view = await monter([ligne(1, [9, 10, 12], null, ['voisin', 'ordinaire'])]);
		const annonce = rangee(view, 1).getByTestId('proposal-rent-summary');
		expect(texte(annonce)).toContain('Resteront dus, sans compter les autres paiements de cette liste :');
		expect(lignesDe(annonce)[0]).toMatch(/^01\.10\.2026 – 28\.10\.2026 : 1.?500\.00, échéance 01\.10\.2026$/);
		expect(texte(rangee(view, 1).getByTestId('proposal-rent-imputation'))).toBe(
			'Kesh propose d’ordinaire le plus ancien loyer échu : vérifiez le mois proposé. Si le locataire a indiqué un autre loyer, choisissez-le.',
		);
		expect(rangee(view, 1).queryByTestId('proposal-review-other')).toBeNull();
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(false);
		const { radios } = await ouvrir(view, 1, 'proposal-rent-choose-other');
		expect(radios.map((r) => [r.value, r.checked])).toEqual([
			['9', true],
			['10', false],
			['12', false],
		]);
		await fireEvent.click(radios[2]);
		expect(rangee(view, 1).getByTestId('candidate-top-1').dataset.invoiceId, 'rien avant le bouton').toBe('9');
		await fireEvent.click(view.getByTestId('invoice-choice-confirm'));
		await waitFor(() =>
			expect(rangee(view, 1).getByTestId('candidate-top-1').dataset.invoiceId).toBe('12'),
		);
		expect(lignesDe(rangee(view, 1).getByTestId('proposal-rent-summary'))[0]).toContain('01.09.2026');
		// Le bouton demeure celui des loyers : le choix se modifie, dans la même liste.
		const encore = await ouvrir(view, 1, 'proposal-rent-choose-other');
		expect(encore.radios.map((r) => r.checked)).toEqual([false, false, true]);
	});

	it('sans autre loyer candidat : les mois, mais ni bouton ni invitation à choisir', async () => {
		const view = await monter([ligne(1, [9], null, ['ordinaire'])]);
		expect(lignesDe(rangee(view, 1).getByTestId('proposal-rent-summary'))).toHaveLength(3);
		expect(rangee(view, 1).queryByTestId('proposal-rent-choose-other')).toBeNull();
		expect(texte(rangee(view, 1).getByTestId('proposal-rent-imputation'))).toBe(
			'Kesh propose d’ordinaire le plus ancien loyer échu : vérifiez le mois proposé.',
		);
	});

	it('ancien loyer, payeur inconnu : sa phrase et les deux noms, la case, puis Accepter', async () => {
		const view = await monter([ligne(1, [9], VIEUX)]);
		expect(texte(rangee(view, 1).getByTestId('proposal-review-reason'))).toBe(
			'Ce loyer est échu depuis plus de 30 jours et le payeur n’est pas reconnu. Banque : Tiers. Client : Marc Rossi.',
		);
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		await fireEvent.click(rangee(view, 1).getByTestId('proposal-review-confirm'));
		expect(accepter(view).disabled).toBe(false);
	});

	// Story 116-2c (#223, AC-6) — le payeur ressemble à un client étranger au bail.
	it('payé par un autre client : ses trois noms, sa propre case ; Accepter grisé puis libéré', async () => {
		const p = ligne(1, [9, 10], AUTRE_CLIENT);
		p.payerCustomerName = 'Boris Savoy';
		p.transaction.counterpartyName = 'Savoy Boris';
		const view = await monter([p]);
		expect(texte(rangee(view, 1).getByTestId('proposal-review-reason'))).toBe(
			'Le nom du payeur, « Savoy Boris », ressemble à celui de votre client Boris Savoy, qui n’est pas noté dans ce bail. Ce loyer est dû par Marc Rossi.',
		);
		const caseACocher = rangee(view, 1).getByTestId('proposal-review-confirm');
		expect(texte(caseACocher.closest('label'))).toBe('Ce paiement règle bien ce loyer');
		expect(rangee(view, 1).getByTestId('proposal-review-other')).toBeTruthy();
		await cocher(view, 1);
		expect(accepter(view).disabled).toBe(true);
		await fireEvent.click(caseACocher);
		expect(accepter(view).disabled).toBe(false);
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 9 },
			]),
		);
	});

	it('les autres confirmations gardent « C’est bien ce client »', async () => {
		const view = await monter([ligne(1, [9], VIEUX), ligne(2, [9], { kind: 'confirm', reason: 'doubtful_name' })]);
		for (const tx of [1, 2]) {
			expect(texte(rangee(view, tx).getByTestId('proposal-review-confirm').closest('label'))).toBe('C’est bien ce client');
		}
	});

	it('deux lignes pour le même loyer : Accepter grisé, sa raison reliée ; un autre loyer sur l’une le rend', async () => {
		const view = await monter([ligne(1, [9, 12]), ligne(2, [9, 12])]);
		await cocher(view, 1);
		expect(view.queryByTestId('reconciliation-rent-same-twice')).toBeNull();
		await cocher(view, 2);
		expect(accepter(view).disabled).toBe(true);
		const phrase = view.getByTestId('reconciliation-rent-same-twice');
		expect(texte(phrase)).toContain('sélectionnés pour Marc Rossi, loyer 01.09.2026 – 28.09.2026, dépassent ce qui reste dû.');
		expect(accepter(view).getAttribute('aria-describedby')).toBe(phrase.id);
		accepter(view).disabled = false;
		await fireEvent.click(accepter(view));
		await Promise.resolve();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		await choisir(view, 2, 'proposal-rent-choose-other', 12);
		expect(view.queryByTestId('reconciliation-rent-same-twice')).toBeNull();
		await waitFor(() => expect(accepter(view).disabled).toBe(false));
		await fireEvent.click(accepter(view));
		await waitFor(() =>
			expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
				{ type: 'invoice', bankTransactionId: 1, invoiceId: 9 },
				{ type: 'invoice', bankTransactionId: 2, invoiceId: 12 },
			]),
		);
	});

	it('deux locataires pour le même mois : chacun est nommé', async () => {
		const voisin = (tx: number) => ligne(tx, [], null, ['voisin']);
		const view = await monter([ligne(1, [12]), ligne(2, [12]), voisin(3), voisin(4)]);
		for (const tx of [1, 2, 3, 4]) await cocher(view, tx);
		const phrases = [...view.getByTestId('reconciliation-rent-same-twice').querySelectorAll('p')].map(texte);
		expect(phrases.map((t) => t.slice(0, t.indexOf(' dépassent')))).toEqual([
			'Les paiements sélectionnés pour Marc Rossi, loyer 01.12.2026 – 28.12.2026,',
			'Les paiements sélectionnés pour Anna Müller, loyer 01.12.2026 – 28.12.2026,',
		]);
	});
});

// Story 120-6a (#2279) — un geste en échec ne remplace plus la liste : elle reste, avec la sélection,
// et l'erreur se lit au-dessus. Une lecture en échec, elle, tient la place de la liste et se relit.
describe('ReconciliationProposals — un échec garde la liste (120-6a, #2279)', () => {
	const panne = { code: 'NETWORK_ERROR', status: 0, message: 'Serveur injoignable.' };
	const deuxLignes = () =>
		({
			proposals: [makeProposalWithCandidate(1, 101, 1.0), makeProposalWithCandidate(2, 102, 1.0)],
			hasMore: false,
		}) satisfies GetProposalsResponse;

	beforeEach(() => vi.clearAllMocks());
	afterEach(() => cleanup());

	const coches = (view: { getAllByTestId: (id: string) => HTMLElement[] }) =>
		(view.getAllByTestId('tx-checkbox') as HTMLInputElement[]).map((c) => c.checked);

	it.each([
		['Accepter', 'reconciliation-accept-btn', mockApi.acceptProposals],
		['Rejeter', 'reconciliation-reject-btn', mockApi.rejectProposals],
	] as const)('%s en échec : lignes et coche restent, l’erreur est au-dessus', async (_nom, bouton, appel) => {
		mockApi.getProposals.mockResolvedValue(deuxLignes());
		(appel as unknown as ReturnType<typeof vi.fn>).mockRejectedValueOnce(panne);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click((await view.findAllByTestId('tx-checkbox'))[1]);
		await fireEvent.click(view.getByTestId(bouton));

		const avis = await view.findByTestId('reconciliation-gesture-error');
		expect(avis.textContent).toContain('Serveur injoignable.');
		expect(avis.getAttribute('role')).toBe('alert');
		expect(view.getAllByTestId('reconciliation-row')).toHaveLength(2);
		expect(coches(view)).toEqual([false, true]);
		expect(view.queryByTestId('reconciliation-error')).toBeNull();
		expect(
			avis.compareDocumentPosition(view.getByTestId('reconciliation-table')) &
				Node.DOCUMENT_POSITION_FOLLOWING,
		).toBeTruthy();
		// Rien n'est relu de soi-même : une relecture viderait la sélection.
		expect(mockApi.getProposals).toHaveBeenCalledTimes(1);
		expect((view.getByTestId(bouton) as HTMLButtonElement).disabled).toBe(false);
	});

	it('le geste recommencé efface l’erreur dès son départ, et part avec la même sélection', async () => {
		mockApi.getProposals.mockResolvedValue(deuxLignes());
		mockApi.rejectProposals.mockRejectedValueOnce(panne);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click((await view.findAllByTestId('tx-checkbox'))[1]);
		await fireEvent.click(view.getByTestId('reconciliation-reject-btn'));
		await view.findByTestId('reconciliation-gesture-error');

		let finir!: (r: RejectResponse) => void;
		mockApi.rejectProposals.mockImplementationOnce(() => new Promise((res) => (finir = res)));
		await fireEvent.click(view.getByTestId('reconciliation-reject-btn'));
		await waitFor(() => expect(view.queryByTestId('reconciliation-gesture-error')).toBeNull());
		expect(mockApi.rejectProposals.mock.calls[1]).toEqual([17, [2]]);
		finir({ rejected: [{ bankTransactionId: 2, rejectedAt: '2026-05-15T00:00:00Z' }], failed: [] });
		await view.findByTestId('reconciliation-success');
		expect(view.queryByTestId('reconciliation-gesture-error')).toBeNull();
	});

	it('une relecture (succès d’une modale) efface l’erreur du geste', async () => {
		mockApi.getProposals.mockResolvedValue(deuxLignes());
		mockApi.acceptProposals.mockRejectedValueOnce(panne);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await fireEvent.click((await view.findAllByTestId('tx-checkbox'))[0]);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		await view.findByTestId('reconciliation-gesture-error');
		await fireEvent.click(view.getAllByTestId('manual-match-button')[0]);
		await fireEvent.click(await view.findByTestId('stub-modal-success'));
		await waitFor(() => expect(mockApi.getProposals).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(view.queryByTestId('reconciliation-gesture-error')).toBeNull());
	});

	it('une lecture en échec offre Réessayer, qui rend la liste', async () => {
		mockApi.getProposals.mockRejectedValueOnce(panne).mockResolvedValue(deuxLignes());
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const avis = await view.findByTestId('reconciliation-error');
		expect(avis.textContent).toContain('Serveur injoignable.');
		expect(view.queryByTestId('reconciliation-table')).toBeNull();
		await fireEvent.click(within(avis).getByRole('button', { name: 'Réessayer' }));
		expect(await view.findAllByTestId('reconciliation-row')).toHaveLength(2);
		expect(view.queryByTestId('reconciliation-error')).toBeNull();
		expect(mockApi.getProposals).toHaveBeenCalledTimes(2);
	});

	it('Consultation : le serveur refuse la lecture ; l’erreur se lit, sans Réessayer', async () => {
		authState.login({ userId: '1', username: 'u', role: 'Consultation', expiresIn: 900 }, { broadcast: false });
		mockApi.getProposals.mockRejectedValue({ code: 'FORBIDDEN', message: 'Accès refusé.', status: 403 });
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const avis = await view.findByTestId('reconciliation-error');
		expect(avis.textContent).toContain('Accès refusé.');
		expect(within(avis).queryByRole('button')).toBeNull();
	});
});

// Story 116-4b (#2278) — la liste se lit : tableau commun, textes à la ligne, couleurs du thème, vrais boutons.
// Aucune règle de proposition, d'acceptation ou de confirmation n'est en cause ici.
describe('ReconciliationProposals — une liste lisible (Story 116-4b, #2278)', () => {
	type P = GetProposalsResponse['proposals'][number];
	const PERDUE = { settlementCount: 0, entryCount: 1, matchedElsewhereCount: 1, providerPostedCount: 1, journalEntryIds: [30] };

	beforeEach(() => vi.clearAllMocks());
	afterEach(() => cleanup());

	async function monter(proposals: P[]) {
		mockApi.getProposals.mockResolvedValue({ proposals, hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		await view.findAllByTestId('reconciliation-row');
		return view;
	}

	/** Une ligne de chaque forme : facture, règle, facture fournisseur, avis, sans candidate, versement, choix à faire. */
	function lignes(): P[] {
		return [
			makeProposalWithCandidate(1, 101, 1.0),
			makeProposalWithCandidates(2, [ruleCandidate(7, 3000)]),
			makeProposalWithCandidates(3, [supplierCandidate(77, 'ABC-1', 'Papeterie Exemple')]),
			noticeRow(4, 'FF-LOT-1'),
			makeProposalWithoutCandidate(5),
			{ ...makeProposalWithCandidate(6, 106, 1.0), alreadyBooked: PERDUE },
		];
	}

	const tons = (el: Element) => [...el.classList].filter((c) => c.startsWith('bg-badge-'));

	it('AC 1 — le tableau est ui/table : chaque en-tête a scope="col" et un nom, colonne de sélection comprise', async () => {
		const view = await monter(lignes());
		const table = view.getByTestId('reconciliation-table');
		expect(table.getAttribute('data-slot')).toBe('table');
		const entetes = [...table.querySelectorAll('thead th')];
		expect(entetes).toHaveLength(7);
		for (const th of entetes) {
			expect(th.getAttribute('scope')).toBe('col');
			expect((th.textContent ?? '').trim()).not.toBe('');
		}
		expect(within(table).getByRole('columnheader', { name: 'Sélection' })).toBe(entetes[0]);
	});

	it('AC 2 — toute cellule passe à la ligne, sauf la case, la date, le montant et le score', async () => {
		const view = await monter(lignes());
		const rangees = view.getAllByTestId('reconciliation-row');
		expect(rangees).toHaveLength(6);
		const uneLigne = (td: Element) => td.classList.contains('whitespace-nowrap');
		const aLaLigne = (td: Element) => td.classList.contains('whitespace-normal');
		for (const tr of rangees) {
			const cellules = [...tr.children];
			// Case, date, montant : une ligne ; puis la contrepartie et ce qui suit.
			expect(cellules.slice(1, 3).every(uneLigne)).toBe(true);
			for (const td of cellules.slice(3)) {
				const score = td.querySelector('[data-testid="score-badge"]') !== null;
				expect(score ? uneLigne(td) : aLaLigne(td), td.textContent ?? '').toBe(true);
			}
		}
		// Les lignes fusionnées des avis et des panneaux aussi.
		fusionneeALaLigne(view.getByTestId('already-booked-row'));
	});

	/** La cellule fusionnée d'un avis ou d'un panneau : à la ligne, et un mot insécable s'y coupe. */
	function fusionneeALaLigne(rangee: HTMLElement): void {
		const cellule = rangee.querySelector('td[colspan="6"]')!;
		expect([...cellule.classList]).toEqual(expect.arrayContaining(['whitespace-normal', '[overflow-wrap:anywhere]']));
	}

	it.each([
		['d’écart', 'proposal-gap-treat', 'gap-panel-row'],
		['de choix', 'proposal-review-choose', 'invoice-choice-row'],
	])('panneau %s au-dessus d’un avis : seul l’avis garde son filet', async (_nom, geste, panneau) => {
		invoicesMock.getInvoiceSettings.mockResolvedValue({
			defaultRoundingAccountId: null,
			defaultBankFeesAccountId: null,
			defaultBadDebtAccountId: null,
			differenceRoundingThreshold: '0.05',
			groupSettlementMaxDifference: '5.00',
		});
		const base = makeProposalWithCandidates(1, [invoiceCandidate(21), invoiceCandidate(22)]);
		const deja = { settlementCount: 0, entryCount: 1, matchedElsewhereCount: 0, providerPostedCount: 0, journalEntryIds: [30] };
		const view = await monter([
			{
				...base,
				alreadyBooked: deja,
				transaction: { ...base.transaction, amount: '99.97' },
				// Le panneau de choix s'ouvre sur une ligne qui attend un choix ; celui d'écart, sur une ligne sans attente.
				...(geste === 'proposal-review-choose' ? { review: { kind: 'choose', reason: 'several_customers' } } : {}),
			} as P,
		]);
		await fireEvent.click(view.getByTestId(geste));
		const rangees = [
			view.getByTestId('reconciliation-row'),
			await view.findByTestId(panneau),
			view.getByTestId('already-booked-row'),
		];
		expect(rangees.map((tr) => tr.classList.contains('border-b-0'))).toEqual([true, true, false]);
	});

	it('AC 2 — le panneau d’écart ouvert sous la ligne passe à la ligne', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue({
			defaultRoundingAccountId: null,
			defaultBankFeesAccountId: null,
			defaultBadDebtAccountId: null,
			differenceRoundingThreshold: '0.05',
			groupSettlementMaxDifference: '5.00',
		});
		const p = makeProposalWithCandidate(1, 101, 1.0);
		const view = await monter([{ ...p, transaction: { ...p.transaction, amount: '99.97' } }]);
		await fireEvent.click(view.getByTestId('proposal-gap-treat'));
		fusionneeALaLigne(await view.findByTestId('gap-panel-row'));
		// Le panneau se rattache à sa ligne.
		expect(view.getByTestId('reconciliation-row').classList.contains('border-b-0')).toBe(true);
	});

	it('aucun filet entre une ligne et son avis ou son panneau ; le filet reste entre deux lignes', async () => {
		const view = await monter(lignes());
		const avis = view.getByTestId('already-booked-row');
		const sansFilet = (tr: Element) => tr.classList.contains('border-b-0');
		const rangees = view.getAllByTestId('reconciliation-row');
		for (const tr of rangees) {
			expect(sansFilet(tr), tr.textContent ?? '').toBe(tr.getAttribute('data-tx-id') === avis.getAttribute('data-tx-id'));
		}
		expect(sansFilet(avis)).toBe(false);
	});

	it('AC 2 — le panneau de choix ouvert sous la ligne passe à la ligne', async () => {
		const p = makeProposalWithCandidates(1, [invoiceCandidate(21), invoiceCandidate(22)]);
		const view = await monter([{ ...p, review: { kind: 'choose', reason: 'several_customers' } } as P]);
		await fireEvent.click(view.getByTestId('proposal-review-choose'));
		fusionneeALaLigne(await view.findByTestId('invoice-choice-row'));
		// Le panneau ouvert se rattache à sa ligne.
		expect(view.getByTestId('reconciliation-row').classList.contains('border-b-0')).toBe(true);
	});

	it('D5 — le conteneur du tableau ne coupe pas ce qui déborde', async () => {
		const view = await monter(lignes());
		const conteneur = view.getByTestId('reconciliation-table').parentElement!;
		expect(conteneur.getAttribute('data-slot')).toBe('table-container');
		expect(conteneur.parentElement!.className).toContain('[&>[data-slot=table-container]]:overflow-visible');
	});

	it('AC 3 — la liste vide est un EmptyState, au même texte', async () => {
		mockApi.getProposals.mockResolvedValue({ proposals: [], hasMore: false } satisfies GetProposalsResponse);
		const view = render(ReconciliationProposals, { bankAccountId: 17 });
		const vide = await view.findByTestId('reconciliation-empty');
		expect(vide.textContent?.trim()).toBe('Aucune transaction en attente de réconciliation.');
		expect(vide.classList.contains('border-dashed')).toBe(true);
	});

	it('D1 — les pastilles Règle (info) et Facture fournisseur (warning) sont des StatusBadge', async () => {
		const view = await monter(lignes());
		const regle = view.getByTestId('candidate-rule-badge');
		expect(regle.textContent).toBe('Règle');
		expect(regle.getAttribute('data-rule-id')).toBe('7');
		expect(tons(regle)).toEqual(['bg-badge-info']);
		const fournisseur = view.getByTestId('candidate-supplier-invoice-badge');
		expect(fournisseur.textContent).toBe('Facture fournisseur');
		expect(tons(fournisseur)).toEqual(['bg-badge-warning']);
	});

	it('D1 — « déjà comptabilisée » est un Notice attention, qui garde son id et sa transaction', async () => {
		const view = await monter(lignes());
		const avis = view.getByTestId('already-booked-warning');
		expect(avis.getAttribute('data-tone')).toBe('attention');
		expect(avis.getAttribute('data-tx-id')).toBe('6');
		expect(avis.id).not.toBe('');
	});

	it('D1 — réussite et échecs partiels prennent les jetons du thème', async () => {
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [{ bankTransactionId: 1 }],
			failed: [{ bankTransactionId: 2, errorCode: 'INVOICE_ALREADY_PAID', details: null }],
		} as unknown as AcceptResponse);
		const view = await monter([makeProposalWithCandidate(1, 101, 1.0), makeProposalWithCandidate(2, 102, 1.0)]);
		for (const c of view.getAllByTestId('tx-checkbox')) await fireEvent.click(c);
		await fireEvent.click(view.getByTestId('reconciliation-accept-btn'));
		expect((await view.findByTestId('reconciliation-success')).classList.contains('text-success')).toBe(true);
		const titre = within(view.getByTestId('reconciliation-failed')).getByRole('heading', { name: 'Échecs partiels' });
		expect(titre.classList.contains('text-error')).toBe(true);
	});

	it('D1 — Accepter est un Button plein, Rejeter un Button en contour', async () => {
		const view = await monter(lignes());
		const accepter = view.getByTestId('reconciliation-accept-btn');
		const rejeter = view.getByTestId('reconciliation-reject-btn');
		expect(accepter.getAttribute('data-slot')).toBe('button');
		expect(accepter.classList.contains('bg-primary')).toBe(true);
		expect(rejeter.getAttribute('data-slot')).toBe('button');
		expect(rejeter.classList.contains('border-input')).toBe(true);
	});

	it('AC 5 — les quatre gestes : Button à libellé, dans l’ordre, rangés dans la dernière cellule', async () => {
		const view = await monter(lignes());
		const derniere = view.getAllByTestId('reconciliation-row')[0].lastElementChild!;
		const gestes = [...derniere.querySelectorAll('button')];
		expect(gestes.map((b) => [b.getAttribute('data-testid'), b.textContent?.trim()])).toEqual([
			['manual-match-button', 'Écriture manuelle'],
			['split-button', 'Éclater'],
			['link-settlement-button', 'Rattacher à une écriture existante'],
			['group-settlement-button', 'Régler des factures…'],
		]);
		for (const b of gestes) {
			// La forme du `Button` sans cadre (variante `link`, taille `xs` : `h-6`, cible de 24 px), `px-0` pour
			// laisser la place au texte ; la bulle de « Régler des factures… » pose son propre `data-slot`.
			expect([...b.classList]).toEqual(expect.arrayContaining(['group/button', 'h-6', 'px-0', 'text-primary', 'underline']));
			expect(b.classList.contains('border-input')).toBe(false);
			expect(b.getAttribute('data-tx-id')).toBe('1');
		}
		expect(new Set(gestes.map((b) => b.parentElement)).size).toBe(1);
		expect([...gestes[0].parentElement!.classList]).toEqual(expect.arrayContaining(['flex', 'flex-wrap']));
	});

	/**
	 * Les couleurs brutes d'un source `.svelte` : une classe de la palette de Tailwind (`text-red-700`), le blanc et
	 * le noir (`text-white`), une valeur arbitraire (`bg-[#fff]`), une couleur en `style`. Angles morts : une classe
	 * composée dans le script, une feuille de style.
	 */
	function couleursBrutes(source: string): string[] {
		const nu = source.replace(/<!--[\s\S]*?-->/g, '');
		const palette =
			'slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose';
		return (
			nu.match(
				new RegExp(
					`\\b[a-z]+(?:-[a-z]+)?-(?:(?:${palette})-\\d{2,3}|white|black)\\b|-\\[(?:#|rgb|hsl|oklch)[^\\]]*\\]|style="[^"]*color[^"]*"`,
					'g',
				),
			) ?? []
		);
	}

	it('sonde : la recherche voit chaque forme de couleur brute, et aucun jeton du thème', () => {
		expect(
			couleursBrutes(
				'<p class="mb-2 text-green-700 hover:bg-amber-50 border-l-red-500">a</p><b class="text-white bg-[#fff]" style="color: red">b</b>',
			),
		).toEqual(['text-green-700', 'bg-amber-50', 'border-l-red-500', 'text-white', '-[#fff]', 'style="color: red"']);
		expect(
			couleursBrutes(
				'<!-- text-red-700 --><p class="text-success bg-warning-soft whitespace-normal text-text-muted text-badge-warning-text">a</p>',
			),
		).toEqual([]);
	});

	it.each(['ReconciliationProposals.svelte', 'ScoreBadge.svelte'])('AC 4 — %s : aucune couleur brute', (fichier) => {
		expect(couleursBrutes(readFileSync(join('src/lib/features/reconciliation', fichier), 'utf-8'))).toEqual([]);
	});
});
