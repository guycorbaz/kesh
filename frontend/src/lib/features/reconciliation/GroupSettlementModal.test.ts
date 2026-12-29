// Story 43-3 (#823) — tests Vitest de GroupSettlementModal.svelte, sur le contrat de la 43-2 :
// ouverture sans facture imputée, recherche (`exclude`, `hasMore`, liste vide, `direction:
// null`, chargement), ajout et retrait, total imputé et écart (sens, libellé, arrondi),
// sélecteur du compte de l'écart (apparition, préremplissage, choix gardé, obligation),
// corps envoyé, contrôle de cohérence, refus (D5) et gardes de concurrence (D4).
//
// Le vrai `AccountAutocomplete` est employé : on choisit un compte par `focus` puis
// `mouseDown` sur l'option, comme `ManualMatchModal.test.ts`.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type {
	AcceptResponse,
	GroupCandidate,
	GroupCandidatesResponse,
	ReconciliationProposal,
} from './reconciliation.types';

vi.mock('./reconciliation.api', () => ({
	getGroupCandidates: vi.fn(),
	acceptProposals: vi.fn(),
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
}));

vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: vi.fn(),
	getInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	writeOffInvoice: vi.fn(),
}));

// Story 67-1b (#401, D32) — le compte de produit des frais de rappel ; désigné par défaut.
const dunning = vi.hoisted(() => ({ getDunningSettings: vi.fn() }));
vi.mock('$lib/features/dunning/dunning.api', () => dunning);

vi.mock('svelte-sonner', () => ({
	toast: { success: vi.fn(), error: vi.fn(), warning: vi.fn() },
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import * as api from './reconciliation.api';
import * as invoicesApi from '$lib/features/invoices/invoices.api';
import { toast } from 'svelte-sonner';
import GroupSettlementModal from './GroupSettlementModal.svelte';

const mockApi = vi.mocked(api);
const mockSettings = vi.mocked(invoicesApi.getInvoiceSettings);
const mockToast = vi.mocked(toast);

const TX = 41;
const BANK_LEDGER = 1020;

function account(id: number, number: string, name: string, over: Partial<AccountResponse> = {}): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name,
		accountType: 'Expense',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over,
	};
}

const ACCOUNTS: AccountResponse[] = [
	account(1020, '1020', 'Banque', { accountType: 'Asset' }),
	account(1100, '1100', 'Débiteurs', { accountType: 'Asset', role: 'Receivable' }),
	account(6940, '6940', 'Frais bancaires'),
	account(6960, '6960', 'Différences d’arrondi'),
	account(6970, '6970', 'Pertes sur débiteurs'),
	account(6941, '6941', 'Frais archivé', { active: false }),
	// Epic 37 — un compte tenu en devise : jamais offert ni prérempli (le rapprochement passe en CHF).
	account(6945, '6945', 'Frais en euros', { currency: 'EUR' }),
];

function proposal(amount = '799.60', id = TX, counterpartyName: string | null = 'Exemple SA'): ReconciliationProposal {
	return {
		bankTransactionId: id,
		transaction: {
			bookingDate: '2026-11-10',
			valueDate: '2026-11-10',
			amount,
			currency: 'CHF',
			counterpartyName,
			details: '',
		},
		candidates: [],
		notice: null,
		alreadyBooked: null,
	};
}

function inv(id: number, raw: string, contact = 'Exemple SA'): GroupCandidate {
	return {
		kind: 'invoice',
		id,
		number: `F-${id}`,
		contactName: contact,
		date: '2026-10-01',
		dueDate: '2026-10-31',
		totalTtc: raw.slice(0, raw.indexOf('.') + 3),
		amountDue: raw.slice(0, raw.indexOf('.') + 3),
		amountDueRaw: raw,
	};
}

function response(
	candidates: GroupCandidate[],
	over: Partial<GroupCandidatesResponse> = {},
): GroupCandidatesResponse {
	return {
		direction: 'client',
		transactionAmount: '799.60',
		maxDifference: '5.00',
		candidates,
		hasMore: false,
		...over,
	};
}

function settings(
	rounding: number | null = 6960,
	bankFees: number | null = 6940,
	badDebt: number | null = 6970,
	threshold = '1.00',
) {
	return {
		defaultRoundingAccountId: rounding,
		defaultBankFeesAccountId: bankFees,
		defaultBadDebtAccountId: badDebt,
		differenceRoundingThreshold: threshold,
	} as unknown as Awaited<ReturnType<typeof invoicesApi.getInvoiceSettings>>;
}

/**
 * La recherche simulée : rend `pool` moins les `exclude`, filtrés par `q` sur le numéro si `q`
 * commence par « F- » (la relecture des montants), tous sinon.
 */
function serve(pool: GroupCandidate[], over: Partial<GroupCandidatesResponse> = {}) {
	mockApi.getGroupCandidates.mockImplementation(async (_tx, query = {}) => {
		const exclude = new Set(query.exclude ?? []);
		const q = query.q ?? '';
		const list = pool.filter(
			(c) => !exclude.has(c.id) && (!q.startsWith('F-') || (c.kind === 'invoice' && c.number === q)),
		);
		return response(list, over);
	});
}

function monter(p: ReconciliationProposal = proposal(), accounts = ACCOUNTS) {
	const cb = {
		onOpenChange: vi.fn<(v: boolean) => void>(),
		onSuccess: vi.fn<() => void>(),
		onStale: vi.fn<() => void>(),
		onSettledInBackground: vi.fn<() => void>(),
	};
	const r = render(GroupSettlementModal, {
		open: true,
		bankAccountId: 17,
		proposal: p,
		accounts,
		bankLedgerAccountId: BANK_LEDGER,
		...cb,
	});
	return { r, cb };
}

type R = ReturnType<typeof monter>['r'];

async function ajouter(r: R, id: number): Promise<void> {
	const boutons = await r.findAllByTestId('group-add');
	const b = boutons.find((x) => x.getAttribute('data-invoice-id') === String(id));
	expect(b, `la facture ${id} doit être proposée`).toBeTruthy();
	await fireEvent.click(b as HTMLElement);
	await waitFor(() =>
		expect(
			r.getAllByTestId('group-imputed-row').some((x) => x.getAttribute('data-invoice-id') === String(id)),
		).toBe(true),
	);
}

function champCompte(): HTMLInputElement | null {
	return document.querySelector('input[aria-autocomplete="list"]');
}

async function choisirCompte(r: R, numero: string): Promise<void> {
	const champ = champCompte() as HTMLInputElement;
	await fireEvent.focus(champ);
	await fireEvent.input(champ, { target: { value: numero } });
	const option = (await r.findAllByRole('option')).find((o) => o.textContent?.includes(numero));
	expect(option, `le compte ${numero} doit être proposé`).toBeTruthy();
	await fireEvent.mouseDown(option as HTMLElement);
}

function texte(r: R, id: string): string {
	return r.getByTestId(id).textContent?.replace(/\s+/g, ' ').trim() ?? '';
}

function submit(r: R): HTMLButtonElement {
	return r.getByTestId('group-submit') as HTMLButtonElement;
}

/** La réponse d'un règlement accepté pour la transaction `TX`. */
function accepte(): AcceptResponse {
	return {
		accepted: [
			{
				bankTransactionId: TX,
				invoiceId: 0,
				supplierInvoiceId: null,
				journalEntryId: 9,
				score: { total: 1, amountScore: 0, referenceScore: 0, contactScore: 0 },
			},
		],
		failed: [],
	};
}

beforeEach(() => {
	vi.clearAllMocks();
	mockSettings.mockResolvedValue(settings());
	dunning.getDunningSettings.mockResolvedValue({
		gracePeriodDays: 5,
		feeIncomeAccountId: 3800,
		seededAt: null,
		version: 1,
	});
});

// Story 67-1b (#401, AC 7, D32) — l'excédent va d'abord aux frais de rappel non encaissés.
describe('GroupSettlementModal — frais de rappel (67-1b)', () => {
	const PRODUIT = account(3800, '3800', 'Frais de rappel', { accountType: 'Revenue' });
	const avecFrais = (id: number, raw: string, fees: string): GroupCandidate => ({
		...(inv(id, raw) as Extract<GroupCandidate, { kind: 'invoice' }>),
		unpaidReminderFees: fees,
	});

	async function groupe(amount: string) {
		serve([avecFrais(12, '500.0000', '10.00'), avecFrais(15, '300.0000', '20.00')]);
		const m = monter(proposal(amount), [...ACCOUNTS, PRODUIT]);
		await ajouter(m.r, 12);
		await ajouter(m.r, 15);
		return m;
	}

	it('(a) payé Σ R + frais : frais dits par facture et au total, avec le compte ; écart nul, aucun compte exigé', async () => {
		const { r } = await groupe('830.00');
		expect(texte(r, 'group-gap')).not.toContain('30.00');
		await waitFor(() => expect(texte(r, 'group-fees')).toContain('30.00'));
		expect(texte(r, 'group-fees')).toContain('3800 Frais de rappel');
		expect(r.getAllByTestId('group-fee-invoice').map((x) => x.textContent?.trim())).toEqual([
			'F-12 : 10.00',
			'F-15 : 20.00',
		]);
		expect(r.queryByTestId('group-account-section')).toBeNull();
		await waitFor(() => expect(submit(r).disabled).toBe(false));
	});

	it('compte non désigné : l’avertissement, *Enregistrer* actif ; absent sans frais', async () => {
		dunning.getDunningSettings.mockResolvedValue({
			gracePeriodDays: 5,
			feeIncomeAccountId: null,
			seededAt: null,
			version: 1,
		});
		const { r } = await groupe('830.00');
		expect(await r.findByTestId('group-fee-account-missing')).toBeTruthy();
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		r.unmount();
		const s = await groupe('800.00');
		expect(s.r.queryByTestId('group-fees')).toBeNull();
		expect(s.r.queryByTestId('group-fee-account-missing')).toBeNull();
	});

	it('refus DUNNING_FEE_ACCOUNT_NOT_CONFIGURED : son libellé, qui cite les frais', async () => {
		const { r } = await groupe('830.00');
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'DUNNING_FEE_ACCOUNT_NOT_CONFIGURED',
					details: { fees: '30.00' },
				},
			],
		});
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		await fireEvent.click(submit(r));
		await waitFor(() => expect(texte(r, 'group-refusals')).toContain('30.00'));
		expect(texte(r, 'group-refusals')).toContain('Rappels débiteurs');
	});

	it('réponse dont `fees` diffère du calcul : l’incohérence est signalée', async () => {
		const { r } = await groupe('830.00');
		const a = accepte();
		a.accepted[0] = {
			...a.accepted[0],
			difference: '0.0000',
			roundingDifference: '0.0000',
			gap: '0.00',
			differenceAccountId: null,
			fees: '20.00',
		};
		mockApi.acceptProposals.mockResolvedValue(a);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockToast.warning).toHaveBeenCalled());
		expect(String(mockToast.warning.mock.calls[0][0])).toContain('Frais de rappel réellement encaissés : 20.00');
	});
});

afterEach(() => {
	vi.useRealTimers();
});

describe('GroupSettlementModal — ouverture et recherche (D2, AC2)', () => {
	it('s’ouvre sans facture imputée ; la première recherche porte le nom de la contrepartie', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter();
		await r.findAllByTestId('group-result-row');
		expect(mockApi.getGroupCandidates).toHaveBeenCalledWith(TX, { q: 'Exemple SA', exclude: [] });
		expect(r.getByTestId('group-imputed-empty')).toBeTruthy();
		expect(r.queryAllByTestId('group-imputed-row')).toHaveLength(0);
		expect(submit(r).disabled).toBe(true);
		expect(texte(r, 'group-block-hint')).toBe('Ajoutez au moins deux factures, ou une seule si le relevé en diffère d’au moins un centime, dans la limite de l’écart admis. Un loyer seul, payé en moins, n’a pas cette limite.');
	});

	// Revue P1 (A M-1, E-M1) : sous deux factures, aucun écart annoncé, aucun sélecteur — le
	// montant entier n'est jamais présenté comme un trop-perçu à imputer.
	it('0 puis 1 facture : aucun écart annoncé, aucun sélecteur, aucun arrondi', async () => {
		serve([inv(12, '10.0049'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter(proposal('799.60'));
		await r.findAllByTestId('group-result-row');
		expect(texte(r, 'group-gap')).toBe('—');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		await ajouter(r, 12);
		expect(texte(r, 'group-gap')).toBe('—');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(r.queryByTestId('group-rounding')).toBeNull();
		expect(texte(r, 'group-block-hint')).toBe('Ajoutez au moins deux factures, ou une seule si le relevé en diffère d’au moins un centime, dans la limite de l’écart admis. Un loyer seul, payé en moins, n’a pas cette limite.');
	});

	// Story 71-2b (#1020, D8, revue P1 L2/L5) : quand un montant d'une facture est illisible, la
	// décomposition manque et le montant du relevé se rend par `displayDue` : la notation de la
	// fenêtre (sans séparateur des milliers, D8) et la forme de la branche décomposée (`|montant|`,
	// sans le signe du débit).
	it('montant du relevé sans décomposition : notation de la fenêtre, valeur absolue', async () => {
		serve([inv(12, '??'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter(proposal('-1450.00'));
		await r.findAllByTestId('group-result-row');
		await ajouter(r, 12);
		expect(texte(r, 'group-transaction-amount')).toBe('1’450.00');
	});

	it('une facture ajoutée part dans exclude et quitte les résultats ; retirée, elle y revient', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter();
		await ajouter(r, 12);
		await waitFor(() =>
			expect(mockApi.getGroupCandidates).toHaveBeenLastCalledWith(TX, { q: 'Exemple SA', exclude: [12] }),
		);
		await waitFor(() =>
			expect(r.getAllByTestId('group-result-row').map((x) => x.getAttribute('data-invoice-id'))).toEqual([
				'15',
			]),
		);
		await fireEvent.click(r.getByTestId('group-remove'));
		await waitFor(() =>
			expect(mockApi.getGroupCandidates).toHaveBeenLastCalledWith(TX, { q: 'Exemple SA', exclude: [] }),
		);
		await waitFor(() => expect(r.getAllByTestId('group-result-row')).toHaveLength(2));
		expect(r.getByTestId('group-imputed-empty')).toBeTruthy();
	});

	it('une frappe relance la recherche après le délai, avec le terme tapé', async () => {
		serve([inv(12, '500.0000')]);
		const { r } = monter();
		await r.findAllByTestId('group-result-row');
		await fireEvent.input(r.getByTestId('group-search-input'), { target: { value: 'F-12' } });
		await waitFor(() =>
			expect(mockApi.getGroupCandidates).toHaveBeenLastCalledWith(TX, { q: 'F-12', exclude: [] }),
		);
	});

	it('aucun résultat → « aucune facture ne correspond »', async () => {
		serve([]);
		const { r } = monter();
		await r.findByTestId('group-results-empty');
		expect(texte(r, 'group-results-empty')).toBe('Aucune facture ne correspond à cette recherche.');
		expect(r.queryByTestId('group-no-direction')).toBeNull();
	});

	it('direction: null → « aucune facture à proposer pour cette transaction », distinct', async () => {
		serve([], { direction: null });
		const { r } = monter();
		await r.findByTestId('group-no-direction');
		expect(texte(r, 'group-no-direction')).toBe('Aucune facture à proposer pour cette transaction.');
		expect(r.queryByTestId('group-results-empty')).toBeNull();
	});

	// Revue P4 de la 43-2 (P4-1) — un lot de paiement en cours retient le montant d'un débit : la
	// liste vide dit pourquoi, nomme le lot, et ne se confond pas avec « aucun résultat ».
	it('heldByPaymentBatch → avis qui nomme le lot et dit de l’annuler ; absent → « aucun résultat »', async () => {
		serve([], { direction: 'supplier', heldByPaymentBatch: { supplierInvoiceId: 7, paymentBatchId: 31 } });
		const { r } = monter(proposal('-800.00'));
		await r.findByTestId('group-held-by-batch');
		expect(texte(r, 'group-held-by-batch')).toBe(
			'Le montant de ce débit est retenu par le lot de paiement n° 31, en cours sur ce compte : ce débit en est peut-être le paiement. Pour régler ses factures ici, annulez d’abord le lot (si son fichier a été téléchargé, un administrateur l’annule en déclarant que son débit figure sur votre relevé).',
		);
		expect(r.queryByTestId('group-results-empty')).toBeNull();
		// La même liste vide sans retenue : la phrase ordinaire.
		serve([], { direction: 'supplier', heldByPaymentBatch: null });
		await fireEvent.input(r.getByTestId('group-search-input'), { target: { value: 'autre' } });
		await r.findByTestId('group-results-empty');
		expect(r.queryByTestId('group-held-by-batch')).toBeNull();
	});

	it('hasMore → phrase qui invite à préciser la recherche', async () => {
		serve([inv(12, '500.0000')], { hasMore: true });
		const { r } = monter();
		await r.findByTestId('group-has-more');
		expect(texte(r, 'group-has-more')).toBe('D’autres factures correspondent : précisez la recherche.');
	});

	it('chargement → état visible', async () => {
		mockApi.getGroupCandidates.mockReturnValue(new Promise(() => {}));
		const { r } = monter();
		await r.findByTestId('group-loading');
		expect(texte(r, 'group-loading')).toBe('Recherche…');
	});

	// Revue P2 (M-1) : pendant le chargement, le plafond n'est pas encore lu ; ce n'est pas un
	// montant illisible, et sous deux factures l'écran n'annonce rien de l'écart.
	it('pendant le chargement, une seule phrase : la phrase des deux factures', async () => {
		mockApi.getGroupCandidates.mockReturnValue(new Promise(() => {}));
		mockSettings.mockReturnValue(new Promise(() => {}));
		const { r } = monter();
		await r.findByTestId('group-loading');
		expect(texte(r, 'group-block-hint')).toBe('Ajoutez au moins deux factures, ou une seule si le relevé en diffère d’au moins un centime, dans la limite de l’écart admis. Un loyer seul, payé en moins, n’a pas cette limite.');
	});
});

describe('GroupSettlementModal — écart, arrondi et compte (D2 bis, D3)', () => {
	async function deuxFactures(amount: string, raws: [string, string], over: Partial<GroupCandidatesResponse> = {}) {
		serve([inv(12, raws[0]), inv(15, raws[1], 'Autre SàRL')], over);
		const m = monter(proposal(amount));
		await ajouter(m.r, 12);
		await ajouter(m.r, 15);
		return m;
	}

	// Q-j (Guy, 2026-12-11) : un paiement qui règle plusieurs factures avec de l'argent en moins,
	// au-delà du seuil : aucun compte proposé ; l'utilisateur choisit.
	it('moins-payé de 0.40 entre deux clients, au-delà du seuil : aucun compte proposé, corps envoyé avec le compte choisi', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940, 6970, '0.05'));
		const { r, cb } = await deuxFactures('799.60', ['500.0000', '300.0000']);
		expect(texte(r, 'group-transaction-amount')).toBe('799.60');
		expect(texte(r, 'group-total-imputed')).toBe('800.00');
		expect(texte(r, 'group-gap')).toBe('Moins-payé de 0.40');
		await r.findByTestId('group-account-section');
		expect(champCompte()?.value).toBe('');
		expect(submit(r).disabled).toBe(true);
		expect(texte(r, 'group-account-hint')).toBe(
			'Kesh ne propose pas de compte pour cet écart : choisissez-en un.',
		);
		await choisirCompte(r, '6970');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		expect(r.queryByTestId('group-account-hint')).toBeNull();
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: TX,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 905,
					score: { total: 1, amountScore: 0, referenceScore: 0, contactScore: 0 },
					difference: '-0.4000',
					roundingDifference: '0.0000',
					gap: '-0.40',
					differenceAccountId: 6970,
					settledInvoices: [
						{ invoiceId: 12, amount: '500.0000' },
						{ invoiceId: 15, amount: '300.0000' },
					],
				},
			],
			failed: [],
		} satisfies AcceptResponse);
		await fireEvent.click(submit(r));
		await waitFor(() => expect(cb.onSuccess).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals).toHaveBeenCalledWith(17, [
			{ type: 'invoice_group', bankTransactionId: TX, invoiceIds: [12, 15], differenceAccountId: 6970 },
		]);
		expect(cb.onOpenChange).toHaveBeenCalledWith(false);
		expect(mockToast.success).toHaveBeenCalledTimes(1);
		// Contrôle de cohérence : gap = e, roundingDifference = r → aucun avertissement.
		expect(mockToast.warning).not.toHaveBeenCalled();
	});

	it('trop-perçu de 0.40 : compte d’arrondi prérempli', async () => {
		const { r } = await deuxFactures('800.40', ['500.0000', '300.0000']);
		expect(texte(r, 'group-gap')).toBe('Trop-perçu de 0.40');
		await waitFor(() => expect(champCompte()?.value).toBe('6960 — Différences d’arrondi'));
	});

	it('écart nul : « Aucun écart », aucun sélecteur, corps sans differenceAccountId', async () => {
		const { r } = await deuxFactures('800.00', ['500.0000', '300.0000']);
		expect(texte(r, 'group-gap')).toBe('Aucun écart');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(r.queryByTestId('group-rounding')).toBeNull();
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice_group', bankTransactionId: TX, invoiceIds: [12, 15] },
		]);
	});

	// Le tableau de decision-difference.md, lu à l'écran (texte de l'écart, de l'arrondi, sélecteur).
	it.each([
		['2 × 10.0050 payés 20.01', '20.01', ['10.0050', '10.0050'], 'Aucun écart', null, false],
		['2 × 10.0050 payés 20.02', '20.02', ['10.0050', '10.0050'], 'Trop-perçu de 0.01', null, true],
		['500.00 + 300.00 payés 799.99', '799.99', ['500.0000', '300.0000'], 'Moins-payé de 0.01', null, true],
		['3 × 10.0050 payés 30.06', '30.06', ['10.0050', '10.0050', '10.0050'], 'Trop-perçu de 0.05', '-0.0050', true],
		['10.0049 + 10.0000 payés 20.00', '20.00', ['10.0049', '10.0000'], 'Aucun écart', '-0.0049', false],
		['10.0050 + 10.0000 payés 20.00', '20.00', ['10.0050', '10.0000'], 'Moins-payé de 0.01', '+0.0050', true],
	] as const)('%s → écart, arrondi, compte demandé', async (_cas, amount, raws, gap, rounding, compte) => {
		const pool = raws.map((raw, i) => inv(20 + i, raw, `Tiers ${i}`));
		serve(pool);
		const { r } = monter(proposal(amount));
		for (const c of pool) await ajouter(r, c.id);
		expect(texte(r, 'group-gap')).toBe(gap);
		if (rounding === null) {
			expect(r.queryByTestId('group-rounding')).toBeNull();
		} else {
			expect(texte(r, 'group-rounding')).toBe(`Arrondi de ${rounding} passé au compte d’arrondi`);
		}
		expect(r.queryByTestId('group-account-section') !== null).toBe(compte);
	});

	it('chaque reste dû imputé s’affiche au brut s’il porte une fraction de centime', async () => {
		const { r } = await deuxFactures('20.02', ['10.0050', '10.0050']);
		expect(r.getAllByTestId('group-imputed-due').map((x) => x.textContent?.trim())).toEqual([
			'10.0050',
			'10.0050',
		]);
		// La somme tombe au centime : elle s'affiche au centime.
		expect(texte(r, 'group-total-imputed')).toBe('20.01');
	});

	it('un total imputé à fraction de centime s’affiche au brut', async () => {
		serve([inv(20, '10.0050'), inv(21, '10.0050', 'B'), inv(22, '10.0050', 'C')]);
		const { r } = monter(proposal('30.06'));
		for (const id of [20, 21, 22]) await ajouter(r, id);
		expect(texte(r, 'group-total-imputed')).toBe('30.0150');
	});

	it('arrondi sans compte d’arrondi désigné : dit avant l’envoi, Enregistrer inactif, même si e = 0', async () => {
		mockSettings.mockResolvedValue(settings(null, 6940));
		const { r } = await deuxFactures('20.00', ['10.0049', '10.0000']);
		await r.findByTestId('group-rounding-not-configured');
		expect(texte(r, 'group-rounding-not-configured')).toBe(
			'Aucun compte de différences d’arrondi n’est désigné : demandez à l’administrateur de le régler.',
		);
		expect(submit(r).disabled).toBe(true);
	});

	it('arrondi automatique avec un plafond réglé à 0.00 : Enregistrer actif', async () => {
		const { r } = await deuxFactures('20.00', ['10.0049', '10.0000'], { maxDifference: '0.00' });
		await waitFor(() => expect(submit(r).disabled).toBe(false));
	});

	it('écart au-delà du plafond lu dans la réponse (1.00) : « Écart trop grand », pas de sélecteur, inactif', async () => {
		const { r } = await deuxFactures('798.99', ['500.0000', '300.0000'], { maxDifference: '1.00' });
		expect(texte(r, 'group-gap')).toBe('Écart trop grand : moins-payé de 1.01 (au plus 1.00)');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(submit(r).disabled).toBe(true);
		// Revue P1 (B-L4) : une phrase dit pourquoi Enregistrer reste inactif.
		expect(texte(r, 'group-block-hint')).toContain('L’écart dépasse le plafond admis');
	});

	// Revue P1 (A M-1, E-M1) : sans compte d'arrondi désigné, l'écart au-delà du plafond reste
	// annoncé « trop grand », sans sélecteur.
	it.each([
		['avec compte d’arrondi désigné', 6960],
		['sans compte d’arrondi désigné', null],
	] as const)('deux factures au-delà du plafond, %s : « Écart trop grand », aucun sélecteur', async (_cas, arrondi) => {
		mockSettings.mockResolvedValue(settings(arrondi, 6940));
		// 10.0049 + 10.0000 payés 26.00 : e = +6.00 (plafond 5.00), r = −0.0049.
		const { r } = await deuxFactures('26.00', ['10.0049', '10.0000']);
		await waitFor(() =>
			expect(texte(r, 'group-gap')).toBe('Écart trop grand : trop-perçu de 6.00 (au plus 5.00)'),
		);
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(submit(r).disabled).toBe(true);
		if (arrondi === null) await r.findByTestId('group-rounding-not-configured');
	});

	it('compte désigné archivé : champ vide, compte demandé, Enregistrer inactif', async () => {
		mockSettings.mockResolvedValue(settings(6941, 6941));
		const { r } = await deuxFactures('799.60', ['500.0000', '300.0000']);
		await r.findByTestId('group-account-section');
		expect(champCompte()?.value).toBe('');
		expect(texte(r, 'group-block-hint')).toBe('Choisissez le compte de l’écart.');
		expect(submit(r).disabled).toBe(true);
		await choisirCompte(r, '6970');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
	});

	it('Epic 37 — un compte en devise n’est ni prérempli ni offert dans le sélecteur', async () => {
		mockSettings.mockResolvedValue(settings(6945, 6945));
		const { r } = await deuxFactures('799.60', ['500.0000', '300.0000']);
		await r.findByTestId('group-account-section');
		expect(champCompte()?.value).toBe('');
		const champ = champCompte() as HTMLInputElement;
		await fireEvent.focus(champ);
		await fireEvent.input(champ, { target: { value: '69' } });
		const options = (await r.findAllByRole('option')).map((o) => o.textContent ?? '');
		expect(options.some((t) => t.includes('6940'))).toBe(true);
		expect(options.some((t) => t.includes('6945'))).toBe(false);
	});

	it('choix gardé : le compte choisi reste quand le signe change et quand le sélecteur disparaît puis revient', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(16, '0.8000'), inv(17, '0.4000')]);
		const { r } = monter(proposal('800.40'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(champCompte()?.value).toBe('6960 — Différences d’arrondi'));
		await choisirCompte(r, '6970');
		await waitFor(() => expect(champCompte()?.value).toBe('6970 — Pertes sur débiteurs'));
		// Le signe change : 800.80 imputés pour 800.40 → moins-payé ; le préremplissage dirait 6940.
		await ajouter(r, 16);
		expect(texte(r, 'group-gap')).toBe('Moins-payé de 0.40');
		await waitFor(() => expect(champCompte()?.value).toBe('6970 — Pertes sur débiteurs'));
		// Retirer 0.80, ajouter 0.40 : écart nul, le sélecteur disparaît.
		const retirer16 = r.getAllByTestId('group-remove').find((x) => x.getAttribute('data-invoice-id') === '16');
		await fireEvent.click(retirer16 as HTMLElement);
		await ajouter(r, 17);
		expect(texte(r, 'group-gap')).toBe('Aucun écart');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		// Retirer 0.40 : le sélecteur revient, avec le choix de l'utilisateur.
		const retirer17 = r.getAllByTestId('group-remove').find((x) => x.getAttribute('data-invoice-id') === '17');
		await fireEvent.click(retirer17 as HTMLElement);
		await r.findByTestId('group-account-section');
		await waitFor(() => expect(champCompte()?.value).toBe('6970 — Pertes sur débiteurs'));
	});

	it('contrôle de cohérence : gap ou arrondi différents de l’écran → un toast dit ce qui a été passé', async () => {
		const { r } = await deuxFactures('799.60', ['500.0000', '300.0000']);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [
				{
					bankTransactionId: TX,
					invoiceId: 0,
					supplierInvoiceId: null,
					journalEntryId: 905,
					score: { total: 1, amountScore: 0, referenceScore: 0, contactScore: 0 },
					difference: '-0.5000',
					roundingDifference: '0.0000',
					gap: '-0.50',
					differenceAccountId: 6940,
					settledInvoices: [],
				},
			],
			failed: [],
		});
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockToast.warning).toHaveBeenCalledTimes(1));
		const message = mockToast.warning.mock.calls[0][0] as string;
		// Revue P1 (B-L7) : l'écart passé est dit avec son sens.
		expect(message).toContain('Moins-payé de 0.50');
		expect(message).toContain('6940 Frais bancaires');
	});

	it('vider le champ prérempli le laisse vide, et le compte est demandé (C-e433-13)', async () => {
		const { r } = await deuxFactures('799.60', ['500.0000', '300.0000']);
		await waitFor(() => expect(champCompte()?.value).toBe('6960 — Différences d’arrondi'));
		const effacer = r
			.getByTestId('group-account-section')
			.querySelector('button[aria-label="Effacer le compte sélectionné"]');
		expect(effacer, 'le bouton « × » du champ').toBeTruthy();
		await fireEvent.mouseDown(effacer as HTMLElement);
		await fireEvent.click(effacer as HTMLElement);
		await waitFor(() => expect(champCompte()?.value).toBe(''));
		expect(texte(r, 'group-block-hint')).toBe('Choisissez le compte de l’écart.');
		expect(submit(r).disabled).toBe(true);
	});

	it('un refus du compte s’efface quand le groupe change (B-L1, E-L4)', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(16, '0.1000')]);
		const { r } = monter(proposal('799.60'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: 'ACCOUNT_NOT_FOUND', details: { missingAccountIds: [6940] } }],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-account-error');
		await ajouter(r, 16);
		expect(r.queryByTestId('group-account-error')).toBeNull();
	});

	it('cinquante factures au plus : Ajouter grisé, la phrase le dit (E-L9)', async () => {
		const pool = Array.from({ length: 51 }, (_, i) => inv(100 + i, '1.0000', `Tiers ${i}`));
		serve(pool);
		const { r } = monter(proposal('50.00'));
		for (let i = 0; i < 50; i += 1) await ajouter(r, 100 + i);
		await r.findByTestId('group-max-reached');
		expect(texte(r, 'group-max-reached')).toBe('Un règlement compte au plus 50 factures.');
		await waitFor(() =>
			expect(r.getAllByTestId('group-add').every((b) => (b as HTMLButtonElement).disabled)).toBe(true),
		);
	}, 30000);
});

describe('GroupSettlementModal — refus (D5, AC4)', () => {
	async function troisFactures() {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(19, '100.0000')]);
		const m = monter(proposal('900.00'));
		await ajouter(m.r, 12);
		await ajouter(m.r, 15);
		await ajouter(m.r, 19);
		await waitFor(() => expect(submit(m.r).disabled).toBe(false));
		return m;
	}

	it('une facture refusée parmi trois est retirée et nommée, la recherche relue', async () => {
		const { r } = await troisFactures();
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_INVOICE_NOT_ELIGIBLE',
					details: { reason: 'invoice_already_paid', invoiceId: 15, invoiceNumber: 'F-15' },
				},
			],
		});
		const avant = mockApi.getGroupCandidates.mock.calls.length;
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		expect(texte(r, 'group-refusal')).toBe(
			"Facture F-15 : Cette facture n'est pas éligible à la réconciliation.",
		);
		expect(r.getAllByTestId('group-imputed-row').map((x) => x.getAttribute('data-invoice-id'))).toEqual([
			'12',
			'19',
		]);
		await waitFor(() => expect(mockApi.getGroupCandidates.mock.calls.length).toBeGreaterThan(avant));
	});

	it('sans invoiceNumber, le numéro vient de la liste imputée', async () => {
		const { r } = await troisFactures();
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: 'INVOICE_NOT_FOUND', details: { invoiceId: 19 } }],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		expect(texte(r, 'group-refusal')).toBe('Facture F-19 : Facture introuvable.');
	});

	it.each([
		['RECONCILIATION_ALREADY_RECONCILED', 'Cette transaction est déjà réconciliée.'],
		['RECONCILIATION_TRANSACTION_NOT_CREDIT', 'Cette transaction n’est pas une entrée d’argent'],
		['RECONCILIATION_CURRENCY_MISMATCH', 'Seules les transactions en CHF'],
		['BANK_TRANSACTION_NOT_FOUND', 'Transaction introuvable'],
	])('refus de transaction %s → toast, puis fermeture et relecture', async (code, phrase) => {
		const { r, cb } = await troisFactures();
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: code, details: null }],
		});
		await fireEvent.click(submit(r));
		await waitFor(() => expect(cb.onStale).toHaveBeenCalledTimes(1));
		expect(mockToast.error).toHaveBeenCalledTimes(1);
		expect(mockToast.error.mock.calls[0][0]).toContain(phrase);
		expect(cb.onOpenChange).toHaveBeenCalledWith(false);
		expect(cb.onSuccess).not.toHaveBeenCalled();
	});

	it.each([
		[
			'VALIDATION_ERROR',
			{ reason: 'counterparty_equals_bank_ledger' },
			'Le compte choisi pour l’écart est le compte de la banque de cette transaction : choisissez-en un autre.',
		],
		['ACCOUNT_NOT_FOUND', { missingAccountIds: [6940] }, 'Le compte choisi pour l’écart est introuvable ou archivé.'],
		[
			'ACCOUNT_IN_FOREIGN_CURRENCY',
			{ accountId: 6960, currency: 'EUR' },
			'Le compte choisi pour l’écart est tenu en EUR : choisissez un compte en CHF.',
		],
		[
			'ACCOUNT_NOT_POSTABLE',
			{ rejected: [{ accountId: 6940, accountNumber: '6940' }] },
			'Le compte choisi pour l’écart n’est pas imputable (6940) : choisissez un compte imputable.',
		],
		[
			'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT',
			{ accountId: 6960, accountNumber: '6960', claim: 'receivable', role: 'counterparty' },
			'Le compte choisi pour l’écart est le compte de créance (ou de dette) d’une facture du groupe : choisissez-en un autre.',
		],
	])('refus du compte de l’écart %s → sous le sélecteur, qui reste ouvert', async (code, details, phrase) => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r, cb } = monter(proposal('799.60'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: code, details }],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-account-error');
		expect(texte(r, 'group-account-error')).toBe(phrase);
		expect(r.queryByTestId('group-refusals')).toBeNull();
		expect(r.getByTestId('group-account-section')).toBeTruthy();
		expect(cb.onOpenChange).not.toHaveBeenCalled();
	});

	it('cas de configuration (bankAccountId présent) → avec les autres refus, pas sous le sélecteur', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter(proposal('799.60'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT',
					details: {
						accountId: 1100,
						accountNumber: '1100',
						claim: 'receivable',
						role: 'counterparty',
						bankAccountId: 3,
						invoiceId: 12,
						invoiceNumber: 'F-12',
					},
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		expect(texte(r, 'group-refusal')).toBe(
			'Facture F-12 : Le compte bancaire est lié au compte débiteurs de la facture : reliez-le à son propre compte de banque.',
		);
		expect(r.queryByTestId('group-account-error')).toBeNull();
	});

	it('difference_account_required : les montants sont relus, l’écart recalculé, la phrase sous le sélecteur', async () => {
		const pool = [inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')];
		serve(pool);
		const { r } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		expect(texte(r, 'group-gap')).toBe('Aucun écart');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		// Entre la recherche et l'envoi, le reste de F-12 a changé (500.40).
		pool[0] = inv(12, '500.4000');
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_INVALID',
					details: { reason: 'difference_account_required', gap: '-0.40' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-account-error');
		expect(texte(r, 'group-gap')).toBe('Moins-payé de 0.40');
		// Le champ porte le compte prérempli (6940) : la phrase dit de le vérifier (revue P3 ciblée, L-B).
		expect(champCompte()?.value).toBe('6960 — Différences d’arrondi');
		expect(texte(r, 'group-account-error')).toBe(
			'Kesh demande un compte pour l’écart : vérifiez le compte indiqué, puis enregistrez de nouveau.',
		);
		expect(mockApi.getGroupCandidates).toHaveBeenCalledWith(TX, { q: 'F-12', limit: 100 });
	});

	// Revue P3 ciblée (L-A) : relus avec succès, les montants ramènent l'écart à zéro ; la demande
	// du serveur reposait sur des montants remplacés — ni sélecteur, ni compte exigé.
	it('difference_account_required, relecture réussie à écart nul : ni sélecteur ni compte exigé', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_INVALID',
					details: { reason: 'difference_account_required', gap: '-0.40' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		expect(texte(r, 'group-refusal')).toBe(
			'Les restes dus ont été relus : vérifiez l’écart, puis enregistrez de nouveau.',
		);
		expect(texte(r, 'group-gap')).toBe('Aucun écart');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(r.queryByTestId('group-block-hint')).toBeNull();
		expect(submit(r).disabled).toBe(false);
	});

	// Story 48-14 (#1263, D1) — après une relecture, une demande de compte sans sélecteur affiché
	// ne dit jamais « Choisissez le compte de l’écart » : rien ne débloquerait l'envoi en en
	// choisissant un. La fenêtre dit que rien n'a été enregistré ; la cause reste dite par l'avis
	// d'arrondi ou la phrase du pied.
	describe('demande de compte après relecture, sans sélecteur (Story 48-14, #1263)', () => {
		const BLOQUE = 'Rien n’a été enregistré : voyez ce qui retient encore l’enregistrement.';
		const CHOISISSEZ = 'Choisissez le compte de l’écart.';

		/** Deux factures envoyées à écart nul ; `changer` modifie la recherche avant le refus. */
		async function refusApresRelecture(
			montants: [string, string],
			amount: string,
			changer: (pool: GroupCandidate[]) => void,
		): Promise<R> {
			const pool = [inv(12, montants[0]), inv(15, montants[1], 'Autre SàRL')];
			serve(pool);
			const { r } = monter(proposal(amount));
			await ajouter(r, 12);
			await ajouter(r, 15);
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			changer(pool);
			mockApi.acceptProposals.mockResolvedValue({
				accepted: [],
				failed: [
					{
						bankTransactionId: TX,
						errorCode: 'RECONCILIATION_GROUP_INVALID',
						details: { reason: 'difference_account_required', gap: '-0.40' },
					},
				],
			});
			await fireEvent.click(submit(r));
			await r.findByTestId('group-refusal');
			return r;
		}

		function refus(r: R): string[] {
			return r.getAllByTestId('group-refusal').map((x) => x.textContent?.replace(/\s+/g, ' ').trim() ?? '');
		}

		function sansChoisissez(r: R): void {
			expect(refus(r)).not.toContain(CHOISISSEZ);
			const modale = r.getByTestId('group-settlement-modal').textContent ?? '';
			expect(modale).not.toContain(CHOISISSEZ);
			expect(r.queryByTestId('group-account-section')).toBeNull();
			expect(champCompte()).toBeNull();
			expect(submit(r).disabled).toBe(true);
		}

		it('T1 (AC1) — relus, écart nul, arrondi sans compte d’arrondi : la phrase neuve, l’avis d’arrondi', async () => {
			mockSettings.mockResolvedValue(settings(null, 6940));
			const r = await refusApresRelecture(['10.0000', '10.0000'], '20.00', (pool) => {
				pool[0] = inv(12, '10.0049');
			});
			expect(refus(r)).toEqual([BLOQUE]);
			expect(texte(r, 'group-gap')).toBe('Aucun écart');
			await r.findByTestId('group-rounding-not-configured');
			sansChoisissez(r);
		});

		it('T2 (AC2) — relus, écart au-delà du plafond : la phrase neuve, la phrase du pied', async () => {
			const r = await refusApresRelecture(['500.0000', '300.0000'], '800.00', (pool) => {
				pool[0] = inv(12, '510.0000');
			});
			expect(refus(r)).toEqual([BLOQUE]);
			expect(texte(r, 'group-block-hint')).toContain('L’écart dépasse le plafond admis');
			sansChoisissez(r);
		});

		it('T3 (AC3) — une relue (écart au-delà du plafond), une non relue : la phrase neuve, « non relue »', async () => {
			const r = await refusApresRelecture(['500.0000', '300.0000'], '800.00', (pool) => {
				pool[0] = inv(12, '510.0000');
				const servi = mockApi.getGroupCandidates.getMockImplementation();
				mockApi.getGroupCandidates.mockImplementation(async (tx, q = {}) => {
					if (q.q === 'F-15') throw { code: 'DATABASE_ERROR', message: 'x', status: 500 };
					return servi!(tx, q);
				});
			});
			expect(refus(r)).toEqual([BLOQUE]);
			expect(texte(r, 'group-block-hint')).toContain('L’écart dépasse le plafond admis');
			expect(r.getAllByTestId('group-not-reread-item')).toHaveLength(1);
			expect(texte(r, 'group-not-reread-item')).toContain('Facture F-15');
			sansChoisissez(r);
		});

		it('T3 bis (AC3 bis) — la relecture rend un reste dû illisible : la phrase neuve, « montant illisible »', async () => {
			const r = await refusApresRelecture(['500.0000', '300.0000'], '800.00', (pool) => {
				pool[0] = inv(12, 'illisible');
			});
			expect(refus(r)).toEqual([BLOQUE]);
			expect(texte(r, 'group-block-hint')).toContain('Kesh n’a pas pu lire un montant');
			sansChoisissez(r);
		});
	});

	// Revue P3 ciblée (L-B) : un compte choisi survit à l'écart nul (fiche D2 bis, C-e433-3) ; le
	// serveur demande un compte (envoi sans compte), relecture impossible : le sélecteur montre ce
	// compte, la phrase dit de le vérifier — jamais « Choisissez le compte » sous un champ rempli.
	it('compte choisi gardé à écart nul, puis compte demandé : la phrase dit de vérifier le compte choisi', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(17, '0.4000')]);
		const { r } = monter(proposal('800.40'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await choisirCompte(r, '6970');
		await waitFor(() => expect(champCompte()?.value).toBe('6970 — Pertes sur débiteurs'));
		await ajouter(r, 17);
		expect(texte(r, 'group-gap')).toBe('Aucun écart');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.getGroupCandidates.mockRejectedValue({ code: 'DATABASE_ERROR', message: 'x', status: 500 });
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_INVALID',
					details: { reason: 'difference_account_required', gap: '-0.40' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-account-error');
		expect(champCompte()?.value).toBe('6970 — Pertes sur débiteurs');
		expect(texte(r, 'group-account-error')).toBe(
			'Kesh demande un compte pour l’écart : vérifiez le compte indiqué, puis enregistrez de nouveau.',
		);
		const modale = r.getByTestId('group-settlement-modal').textContent ?? '';
		expect(modale).not.toContain('Choisissez le compte de l’écart.');
		expect(submit(r).disabled).toBe(false);
	});

	it('PERIOD_LOCKED laisse la sélection intacte, avec son libellé', async () => {
		const { r } = await troisFactures();
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: 'PERIOD_LOCKED', details: null }],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		expect(texte(r, 'group-refusal')).toContain('période verrouillée');
		expect(r.getAllByTestId('group-imputed-row')).toHaveLength(3);
	});

	it.each([
		['NOT_FOUND', 404, 'Transaction introuvable'],
		['RECONCILIATION_TRANSACTION_NOT_PENDING', 404, 'n’est plus en attente'],
	])('recherche refusée %s → toast, fermeture, relecture', async (code, status, phrase) => {
		mockApi.getGroupCandidates.mockRejectedValue({ code, message: 'serveur', status });
		const { cb } = monter();
		await waitFor(() => expect(cb.onStale).toHaveBeenCalledTimes(1));
		expect(mockToast.error.mock.calls[0][0]).toContain(phrase);
		expect(cb.onOpenChange).toHaveBeenCalledWith(false);
	});

	it('recherche refusée 409 BANK_ACCOUNT_CLOSED → erreur affichée, modale ouverte', async () => {
		mockApi.getGroupCandidates.mockRejectedValue({
			code: 'BANK_ACCOUNT_CLOSED',
			message: 'Le compte bancaire est clos.',
			status: 409,
		});
		const { r, cb } = monter();
		await r.findByTestId('group-load-error');
		expect(texte(r, 'group-load-error')).toBe('Le compte bancaire est clos.');
		expect(cb.onStale).not.toHaveBeenCalled();
	});

	// Revue P1 (E-L5) : l'invite « d'autres factures » ne survit pas à une erreur de recherche.
	it('hasMore puis erreur de recherche : l’invite disparaît', async () => {
		serve([inv(12, '500.0000')], { hasMore: true });
		const { r } = monter();
		await r.findByTestId('group-has-more');
		mockApi.getGroupCandidates.mockRejectedValue({ code: 'BANK_ACCOUNT_CLOSED', message: 'Clos.', status: 409 });
		await fireEvent.input(r.getByTestId('group-search-input'), { target: { value: 'x' } });
		await r.findByTestId('group-load-error');
		expect(r.queryByTestId('group-has-more')).toBeNull();
	});

	// Revue P1 (B-M3, E-M2, B-M2, E-L1 ; C-e433-12) : une relecture impossible ne retire rien et
	// ne dit pas la facture « plus réglable ». Revue P2 (L-1, L-2) : l'écran ne reste pas dans
	// l'impasse — le serveur a demandé un compte, le sélecteur s'affiche alors même que l'écart
	// calculé ici est nul ; « Choisissez le compte de l'écart » n'est dit qu'une fois ; la phrase
	// « non relue » dit comment relire, et survit aux refus.
	it('difference_account_required, relecture impossible : sélecteur affiché, phrase dite une fois, envoi possible', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.getGroupCandidates.mockRejectedValue({ code: 'DATABASE_ERROR', message: 'x', status: 500 });
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_INVALID',
					details: { reason: 'difference_account_required', gap: '-0.40' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-account-section');
		expect(r.getAllByTestId('group-imputed-row')).toHaveLength(2);
		expect(r.getAllByTestId('group-not-reread-item').map((x) => x.textContent?.trim())).toEqual([
			'Facture F-12 : son reste dû n’a pas pu être relu, l’écart affiché peut être faux. Retirez-la puis ajoutez-la de nouveau pour le relire.',
			'Facture F-15 : son reste dû n’a pas pu être relu, l’écart affiché peut être faux. Retirez-la puis ajoutez-la de nouveau pour le relire.',
		]);
		// Une seule fois, sous le pied ; ni sous le sélecteur, ni avec les refus.
		const modale = r.getByTestId('group-settlement-modal').textContent ?? '';
		expect(modale.split('Choisissez le compte de l’écart.').length - 1).toBe(1);
		expect(texte(r, 'group-block-hint')).toBe('Choisissez le compte de l’écart.');
		expect(r.queryByTestId('group-account-error')).toBeNull();
		expect(submit(r).disabled).toBe(true);
		// Le compte choisi, l'envoi part avec lui.
		await choisirCompte(r, '6940');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(2));
		expect(mockApi.acceptProposals.mock.calls[1][1][0]).toMatchObject({ differenceAccountId: 6940 });
	});

	// Revue P2 (L-1) : la phrase « non relue » survit aux refus et aux autres changements du
	// groupe ; elle tombe quand la facture est retirée puis ajoutée de nouveau (montant frais).
	it('« non relue » reste tant que la facture n’est pas relue ; retirée puis rajoutée, elle tombe', async () => {
		const pool = [inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(18, '0.4000', 'Tiers')];
		serve(pool);
		const { r } = monter(proposal('800.40'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		// La relecture de F-15 échoue, celle de F-12 passe.
		const servi = mockApi.getGroupCandidates.getMockImplementation();
		mockApi.getGroupCandidates.mockImplementation(async (tx, q = {}) => {
			if (q.q === 'F-15') throw { code: 'DATABASE_ERROR', message: 'x', status: 500 };
			return servi!(tx, q);
		});
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE',
					details: { gap: '6.00', maxDifference: '0.10' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-not-reread-item');
		expect(r.getAllByTestId('group-not-reread-item')).toHaveLength(1);
		expect(texte(r, 'group-not-reread-item')).toContain('Facture F-15');
		// Un autre ajout efface le refus, pas la phrase.
		await ajouter(r, 18);
		expect(r.queryByTestId('group-refusal')).toBeNull();
		expect(texte(r, 'group-not-reread-item')).toContain('Facture F-15');
		// Retirée puis rajoutée : relue, la phrase tombe.
		const retirer = r
			.getAllByTestId('group-remove')
			.find((b) => b.closest('[data-invoice-id]')?.getAttribute('data-invoice-id') === '15');
		await fireEvent.click(retirer as HTMLElement);
		expect(r.queryByTestId('group-not-reread')).toBeNull();
		mockApi.getGroupCandidates.mockImplementation(servi!);
		await ajouter(r, 15);
		expect(r.queryByTestId('group-not-reread')).toBeNull();
	});

	it('relecture : une facture absente de la recherche reste, sans être dite « plus réglable »', async () => {
		const pool = [inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')];
		serve(pool);
		const { r } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		// La recherche par numéro ne retrouve plus F-15 (numéro trop partagé, fenêtre tronquée…).
		pool.splice(1, 1);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE',
					details: { gap: '-6.00', maxDifference: '5.00' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findAllByTestId('group-not-reread-item');
		expect(texte(r, 'group-not-reread-item')).toContain('F-15 : son reste dû n’a pas pu être relu');
		const textes = r.getAllByTestId('group-refusal').map((x) => x.textContent ?? '');
		expect(textes.some((t) => t.includes('n\'est pas éligible'))).toBe(false);
		expect(r.getAllByTestId('group-imputed-row')).toHaveLength(2);
	});
});

describe('GroupSettlementModal — gardes de concurrence (D4, AC3)', () => {
	it('une réponse de recherche hors d’ordre est ignorée', async () => {
		let resolveFirst!: (v: GroupCandidatesResponse) => void;
		mockApi.getGroupCandidates
			.mockImplementationOnce(() => new Promise((res) => (resolveFirst = res)))
			.mockImplementationOnce(async () => response([inv(15, '300.0000', 'Récente')]));
		const { r } = monter();
		await fireEvent.input(r.getByTestId('group-search-input'), { target: { value: 'Récente' } });
		await r.findAllByTestId('group-result-row');
		resolveFirst(response([inv(12, '500.0000', 'Ancienne')]));
		await new Promise((res) => setTimeout(res, 20));
		expect(r.getAllByTestId('group-result-row').map((x) => x.getAttribute('data-invoice-id'))).toEqual(['15']);
	});

	it('fermée pendant l’envoi : rouverte sur une autre transaction, la modale est propre et n’est pas touchée', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r, cb } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		let resolveAccept!: (v: AcceptResponse) => void;
		mockApi.acceptProposals.mockImplementation(() => new Promise((res) => (resolveAccept = res)));
		await fireEvent.click(submit(r));
		await r.rerender({ open: false });
		await r.rerender({ open: true, proposal: proposal('50.00', 77, 'Autre') });
		await waitFor(() =>
			expect(mockApi.getGroupCandidates).toHaveBeenLastCalledWith(77, { q: 'Autre', exclude: [] }),
		);
		expect(r.queryAllByTestId('group-imputed-row')).toHaveLength(0);
		resolveAccept({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: 'PERIOD_LOCKED', details: null }],
		});
		await new Promise((res) => setTimeout(res, 20));
		// Le refus d'une session précédente n'agit pas sur la modale rouverte.
		expect(r.queryByTestId('group-refusal')).toBeNull();
		expect(cb.onSuccess).not.toHaveBeenCalled();
	});

	// Story 48-14 (#1262, D3) : la modale ne choisit plus entre relire et ne rien faire ; elle dit au
	// parent que le règlement a abouti en arrière-plan, et le parent relit dès que rien ne retient
	// la relecture — aucune modale ouverte, aucun lot *Accepter* ou *Rejeter* en cours
	// (`reloadMustWait()`) ; un lot ne lance pas de relecture différée à sa fin (avant : `onSuccess`
	// si la modale restait fermée).
	it('fermée pendant l’envoi, le règlement passé : le parent est averti, en arrière-plan', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r, cb } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		let resolveAccept!: (v: AcceptResponse) => void;
		mockApi.acceptProposals.mockImplementation(() => new Promise((res) => (resolveAccept = res)));
		await fireEvent.click(submit(r));
		await r.rerender({ open: false });
		resolveAccept(accepte());
		await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
		expect(cb.onSuccess).not.toHaveBeenCalled();
		// Revue P1 (E-L7) : le règlement passé est dit, même la modale fermée.
		expect(mockToast.success).toHaveBeenCalledTimes(1);
	});

	// Story 48-14 (#1262, AC6, T4) : rouverte sur une autre transaction pendant l'envoi, la fenêtre
	// garde ce qu'on y a fait ; le règlement abouti avertit le parent sans la toucher.
	it('T4 — rouverte sur une autre transaction, puis succès : onSettledInBackground, la fenêtre intacte', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(31, '50.0000', 'Autre')]);
		const { r, cb } = monter(proposal('800.00'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		let resolveAccept!: (v: AcceptResponse) => void;
		mockApi.acceptProposals.mockImplementation(() => new Promise((res) => (resolveAccept = res)));
		await fireEvent.click(submit(r));
		await r.rerender({ open: false });
		await r.rerender({ open: true, proposal: proposal('50.00', 77, 'Autre') });
		await waitFor(() =>
			expect(mockApi.getGroupCandidates).toHaveBeenLastCalledWith(77, { q: 'Autre', exclude: [] }),
		);
		await ajouter(r, 31);
		await fireEvent.input(r.getByTestId('group-search-input'), { target: { value: 'Tiers' } });
		resolveAccept(accepte());
		await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
		await new Promise((res) => setTimeout(res, 20));
		expect(cb.onSuccess).not.toHaveBeenCalled();
		expect(cb.onOpenChange).not.toHaveBeenCalled();
		expect(mockToast.success).toHaveBeenCalledTimes(1);
		expect(r.getAllByTestId('group-imputed-row').map((x) => x.getAttribute('data-invoice-id'))).toEqual(['31']);
		expect((r.getByTestId('group-search-input') as HTMLInputElement).value).toBe('Tiers');
	});

	// Revue P1 (B-M1) : une recherche avortée par l'envoi ne laisse pas « Recherche… » affiché.
	it('envoi pendant une recherche : « Recherche… » ne reste pas affiché après un refus', async () => {
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		const { r } = monter(proposal('800.00'));
		await ajouter(r, 12);
		// La recherche relancée par le second ajout ne répond jamais.
		mockApi.getGroupCandidates.mockImplementation(() => new Promise(() => {}));
		const boutons = await r.findAllByTestId('group-add');
		await fireEvent.click(boutons.find((b) => b.getAttribute('data-invoice-id') === '15') as HTMLElement);
		await r.findByTestId('group-loading');
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: 'PERIOD_LOCKED', details: null }],
		});
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		// La recherche relancée après le refus (revue P2, L-3) répond, elle.
		serve([inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL')]);
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		await waitFor(() => expect(r.queryByTestId('group-loading')).toBeNull());
	});

	// Revue P2 (L-3) : l'envoi avorte la recherche relancée par un retrait ; après un refus, elle
	// repart, et la facture retirée revient dans les résultats.
	it('retrait puis envoi pendant la recherche : après le refus, la facture retirée revient', async () => {
		const pool = [inv(12, '500.0000'), inv(15, '300.0000', 'Autre SàRL'), inv(18, '0.4000', 'Tiers')];
		serve(pool);
		const { r } = monter(proposal('800.40'));
		await ajouter(r, 12);
		await ajouter(r, 15);
		await ajouter(r, 18);
		await waitFor(() => expect(r.queryByTestId('group-loading')).toBeNull());
		// La recherche relancée par le retrait de F-18 ne répond jamais : l'envoi l'avorte.
		mockApi.getGroupCandidates.mockImplementationOnce(() => new Promise(() => {}));
		const retirer = r.getAllByTestId('group-remove').find((b) => b.getAttribute('data-invoice-id') === '18');
		await fireEvent.click(retirer as HTMLElement);
		await r.findByTestId('group-loading');
		expect(r.queryAllByTestId('group-result-row')).toHaveLength(0);
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [{ bankTransactionId: TX, errorCode: 'PERIOD_LOCKED', details: null }],
		});
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		await waitFor(() =>
			expect(r.getAllByTestId('group-result-row').map((x) => x.getAttribute('data-invoice-id'))).toEqual(['18']),
		);
	});
});

// Story 43-3 (#823, D6, C-43-18) — le côté fournisseur, dans un commit retirable si la 43-1b sort.
describe('GroupSettlementModal — un débit règle plusieurs factures fournisseur (D6)', () => {
	function sup(id: number, raw: string, contact = 'Fournisseur SA'): GroupCandidate {
		return {
			kind: 'supplier_invoice',
			id,
			internalNumber: `FF-${id}`,
			supplierInvoiceNumber: `R-${id}`,
			contactName: contact,
			date: '2026-10-01',
			dueDate: null,
			paymentReference: null,
			amountDue: raw.slice(0, raw.indexOf('.') + 3),
			amountDueRaw: raw,
		};
	}

	async function deuxFournisseurs(amount: string) {
		serve([sup(7, '500.0000'), sup(8, '300.0000', 'Autre fournisseur')], {
			direction: 'supplier',
			transactionAmount: amount,
		});
		const m = monter(proposal(amount));
		await ajouter(m.r, 7);
		await ajouter(m.r, 8);
		return m;
	}

	it('débit supérieur aux factures, au-delà du seuil : frais bancaires préremplis, corps supplier_invoice_group', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940, 6970, '0.05'));
		const { r } = await deuxFournisseurs('-800.40');
		expect(texte(r, 'group-gap')).toBe('Débit supérieur aux factures de 0.40');
		await waitFor(() => expect(champCompte()?.value).toBe('6940 — Frais bancaires'));
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{
				type: 'supplier_invoice_group',
				bankTransactionId: TX,
				supplierInvoiceIds: [7, 8],
				differenceAccountId: 6940,
			},
		]);
	});

	it('débit inférieur aux factures : compte d’arrondi prérempli ; colonne « Fournisseur »', async () => {
		const { r } = await deuxFournisseurs('-799.60');
		expect(texte(r, 'group-gap')).toBe('Débit inférieur aux factures de 0.40');
		await waitFor(() => expect(champCompte()?.value).toBe('6960 — Différences d’arrondi'));
		expect(r.getAllByTestId('group-imputed-row')[0].textContent).toContain('FF-7');
	});

	it('refus d’une facture fournisseur : supplierInvoiceId lu, la facture retirée et nommée', async () => {
		const { r } = await deuxFournisseurs('-800.00');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_SUPPLIER_PAYMENT_HOLD',
					details: { reason: 'other_invoice_in_payment_batch', supplierInvoiceId: 8, invoiceNumber: 'FF-8' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-refusal');
		expect(texte(r, 'group-refusal')).toContain('Facture FF-8 : Une autre facture fournisseur');
		expect(r.getAllByTestId('group-imputed-row').map((x) => x.getAttribute('data-invoice-id'))).toEqual(['7']);
	});
});

// Story 71-4 (#1419) — sans compte d'arrondi désigné, la phrase d'information ne dit plus
// « passé au compte d'arrondi » (elle contredisait l'avertissement placé dessous).
describe('GroupSettlementModal — phrase d’arrondi sans compte désigné (Story 71-4, #1419)', () => {
	async function arrondi() {
		serve([inv(12, '10.0049'), inv(15, '10.0000', 'Autre SàRL')]);
		const m = monter(proposal('20.00'));
		await ajouter(m.r, 12);
		await ajouter(m.r, 15);
		return m;
	}

	it('sans compte désigné : « dès que celui-ci sera désigné », avertissement et blocage inchangés', async () => {
		mockSettings.mockResolvedValue(settings(null, 6940));
		const { r } = await arrondi();
		await r.findByTestId('group-rounding-not-configured');
		expect(texte(r, 'group-rounding')).toBe(
			'Arrondi de -0.0049 : il sera passé au compte d’arrondi dès que celui-ci sera désigné.',
		);
		expect(texte(r, 'group-rounding-not-configured')).toBe(
			'Aucun compte de différences d’arrondi n’est désigné : demandez à l’administrateur de le régler.',
		);
		expect(submit(r).disabled).toBe(true);
	});

	it('compte désigné : la phrase d’origine', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940));
		const { r } = await arrondi();
		expect(texte(r, 'group-rounding')).toBe('Arrondi de -0.0049 passé au compte d’arrondi');
		expect(r.queryByTestId('group-rounding-not-configured')).toBeNull();
	});

	it('réglages en chargement : la phrase d’origine, sans avertissement', async () => {
		mockSettings.mockReturnValue(new Promise(() => {}));
		const { r } = await arrondi();
		expect(texte(r, 'group-rounding')).toBe('Arrondi de -0.0049 passé au compte d’arrondi');
		expect(r.queryByTestId('group-rounding-not-configured')).toBeNull();
	});
});

// Story 101-9b (#2050) — une facture seule : le traitement de l'écart, le compte proposé et la
// perte d'un client qui paie moins (AC12, AC17, AC18, AC20, AC21, AC26, AC27).
describe('GroupSettlementModal — une facture seule (101-9b)', () => {
	const mockInvoice = vi.mocked(invoicesApi);
	const FRAIS = account(3800, '3800', 'Frais de rappel', { accountType: 'Revenue' });
	const PASSIF = account(2030, '2030', 'Acomptes de clients', { accountType: 'Liability' });
	const PERTES = account(3805, '3805', 'Pertes sur créances');

	// `clearAllMocks` ne défait pas les implémentations : celles des gestes d'écriture, à zéro.
	beforeEach(() => {
		for (const f of [
			mockInvoice.getInvoice,
			mockInvoice.settleInvoice,
			mockInvoice.writeOffInvoice,
			mockApi.getLinkCandidates,
			mockApi.linkTransaction,
			mockApi.acceptProposals,
		]) {
			f.mockReset();
		}
	});

	function sup(id: number, raw: string): GroupCandidate {
		return {
			kind: 'supplier_invoice',
			id,
			internalNumber: `FF-${id}`,
			supplierInvoiceNumber: `R-${id}`,
			contactName: 'Fournisseur SA',
			date: '2026-10-01',
			dueDate: null,
			paymentReference: null,
			amountDue: raw.slice(0, raw.indexOf('.') + 3),
			amountDueRaw: raw,
		};
	}

	function ecrans(): { writes: number } {
		return { writes: 0 };
	}
	void ecrans;

	function aucunEcrit(): void {
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(mockInvoice.settleInvoice).not.toHaveBeenCalled();
		expect(mockApi.linkTransaction).not.toHaveBeenCalled();
		expect(mockInvoice.writeOffInvoice).not.toHaveBeenCalled();
	}

	async function client(amount: string, raw = '100.0000', over: Partial<GroupCandidatesResponse> = {}, opts?: { settings?: ReturnType<typeof settings> }) {
		mockSettings.mockResolvedValue(opts?.settings ?? settings(6960, 6940, 3805, '0.05'));
		serve([inv(12, raw)], over);
		const m = monter(proposal(amount), [...ACCOUNTS, FRAIS, PASSIF, PERTES]);
		await ajouter(m.r, 12);
		return m;
	}

	it('AC12/AC18 : écart nul sans frais → grisé, phrase de blocage, rien d’annoncé ; rien d’écrit à l’ouverture', async () => {
		const { r } = await client('100.00');
		expect(texte(r, 'group-gap')).toBe('—');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(submit(r).disabled).toBe(true);
		expect(texte(r, 'group-block-hint')).toContain('ou une seule si le relevé en diffère');
		aucunEcrit();
	});

	it('AC12/AC17/AC18 : écart dans le seuil → compte d’arrondi proposé, phrase, envoi du compte proposé', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940, 3805, '0.05'));
		serve([sup(7, '42.1500')], { direction: 'supplier' });
		const { r } = monter(proposal('-42.20'));
		await ajouter(r, 7);
		await waitFor(() => expect(champCompte()?.value).toBe('6960 — Différences d’arrondi'));
		expect(texte(r, 'group-gap')).toBe('Débit supérieur aux factures de 0.05');
		expect(texte(r, 'group-account-hint')).toBe('Compte proposé par Kesh ; vous pouvez le changer.');
		expect(champCompte()?.getAttribute('aria-describedby')).toContain('group-account-hint');
		aucunEcrit();
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'supplier_invoice_group', bankTransactionId: TX, supplierInvoiceIds: [7], differenceAccountId: 6960 },
		]);
	});

	it('AC17/AC18 : choisir un autre compte retire la phrase et part dans le corps ; vider grise', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940, 3805, '0.05'));
		serve([sup(7, '42.1500')], { direction: 'supplier' });
		const { r } = monter(proposal('-42.20'));
		await ajouter(r, 7);
		await waitFor(() => expect(champCompte()?.value).toBe('6960 — Différences d’arrondi'));
		await choisirCompte(r, '6940');
		await waitFor(() => expect(r.queryByTestId('group-account-hint')).toBeNull());
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect((mockApi.acceptProposals.mock.calls[0][1][0] as { differenceAccountId: number }).differenceAccountId).toBe(6940);
	});

	it('AC12/AC26 : au-delà du plafond → grisé, rien d’annoncé, aucun appel ; au plafond exactement → la perte, active', async () => {
		const { r } = await client('94.99');
		expect(texte(r, 'group-gap')).toBe('—');
		expect(r.queryByTestId('group-loss-notice')).toBeNull();
		expect(submit(r).disabled).toBe(true);
		await fireEvent.click(submit(r));
		aucunEcrit();
		expect(mockInvoice.getInvoice).not.toHaveBeenCalled();
		r.unmount();
		const m = await client('95.00');
		await waitFor(() => expect(m.r.queryByTestId('group-loss-notice')).not.toBeNull());
		expect(submit(m.r).disabled).toBe(false);
	});

	// Revue de code P2 (H1, décision de Guy du 2026-12-13) : écart nul, aucun compte n'est envoyé
	// (le compte de produit des frais ne part plus comme compte de l'écart). Mutation rem2 (b).
	it('AC12 : frais de rappel qui absorbent l’écart → aucun sélecteur, actif, envoi sans aucun compte', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940, 3805, '0.05'));
		serve([{ ...(inv(12, '1000.0000') as Extract<GroupCandidate, { kind: 'invoice' }>), unpaidReminderFees: '10.00' }]);
		const { r } = monter(proposal('1005.00'), [...ACCOUNTS, FRAIS]);
		await ajouter(r, 12);
		await waitFor(() => expect(r.queryByTestId('group-fees')).not.toBeNull());
		expect(submit(r).disabled).toBe(false);
		expect(r.queryByTestId('group-account-section')).toBeNull();
		mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice_group', bankTransactionId: TX, invoiceIds: [12] },
		]);
	});

	// Revue de code P3 (L1) : la course d'une pièce à frais seuls. L'écran n'envoie aucun compte ;
	// entre-temps le rappel a été annulé ailleurs, le serveur refuse `difference_account_required`
	// (écart 5.00) ; la fenêtre relit les restes dus, affiche le sélecteur, et le renvoi porte le
	// compte choisi. (Aucun E2E Playwright ne couvre ce parcours : angle mort écrit à la fiche.)
	it('L1 : pièce à frais seuls, refus difference_account_required → relecture, sélecteur, renvoi avec compte', async () => {
		mockSettings.mockResolvedValue(settings(6960, 6940, 3805, '0.05'));
		const pool = [
			{ ...(inv(12, '1000.0000') as Extract<GroupCandidate, { kind: 'invoice' }>), unpaidReminderFees: '10.00' },
		];
		serve(pool);
		const { r } = monter(proposal('1005.00'), [...ACCOUNTS, FRAIS, PASSIF]);
		await ajouter(r, 12);
		await waitFor(() => expect(r.queryByTestId('group-fees')).not.toBeNull());
		expect(submit(r).disabled).toBe(false);
		expect(r.queryByTestId('group-account-section')).toBeNull();
		// Le rappel est annulé ailleurs : la relecture ne rend plus de frais.
		pool[0] = { ...pool[0], unpaidReminderFees: '0.00' };
		mockApi.acceptProposals.mockResolvedValueOnce({
			accepted: [],
			failed: [
				{
					bankTransactionId: TX,
					errorCode: 'RECONCILIATION_GROUP_INVALID',
					details: { reason: 'difference_account_required', gap: '5.00' },
				},
			],
		});
		await fireEvent.click(submit(r));
		await r.findByTestId('group-account-section');
		expect(mockApi.acceptProposals.mock.calls[0][1]).toEqual([
			{ type: 'invoice_group', bankTransactionId: TX, invoiceIds: [12] },
		]);
		expect(submit(r).disabled).toBe(true);
		await choisirCompte(r, '2030');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		mockApi.acceptProposals.mockResolvedValueOnce({ accepted: [], failed: [] });
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(2));
		expect(mockApi.acceptProposals.mock.calls[1][1][0]).toMatchObject({
			type: 'invoice_group',
			invoiceIds: [12],
			differenceAccountId: expect.any(Number),
		});
	});

	// Revue de code P2 (M1, M2) : réglages des rappels illisibles ou compte non désigné —
	// *Enregistrer* reste actif, aucune phrase de blocage ; le refus du serveur reste le filet.
	it('AC12 : frais de rappel, réglages des rappels illisibles ou compte non désigné → actif, aucun compte envoyé', async () => {
		for (const lecture of ['illisible', 'non désigné'] as const) {
			vi.clearAllMocks();
			if (lecture === 'illisible') dunning.getDunningSettings.mockRejectedValue(new Error('x'));
			else dunning.getDunningSettings.mockResolvedValue({ feeIncomeAccountId: null } as never);
			mockSettings.mockResolvedValue(settings());
			serve([{ ...(inv(12, '1000.0000') as Extract<GroupCandidate, { kind: 'invoice' }>), unpaidReminderFees: '10.00' }]);
			const { r } = monter(proposal('1005.00'), [...ACCOUNTS, FRAIS]);
			await ajouter(r, 12);
			await waitFor(() => expect(r.queryByTestId('group-fees')).not.toBeNull());
			expect(submit(r).disabled, lecture).toBe(false);
			expect(r.queryByTestId('group-block-hint'), lecture).toBeNull();
			if (lecture === 'non désigné') expect(await r.findByTestId('group-fee-account-missing')).toBeTruthy();
			mockApi.acceptProposals.mockResolvedValue({ accepted: [], failed: [] });
			await fireEvent.click(submit(r));
			await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
			expect(mockApi.acceptProposals.mock.calls[0][1], lecture).toEqual([
				{ type: 'invoice_group', bankTransactionId: TX, invoiceIds: [12] },
			]);
			r.unmount();
		}
	});

	it('AC16/AC12 : client payé plus au-delà du seuil → aucun compte proposé, grisé jusqu’au choix d’un compte de passif', async () => {
		const { r } = await client('105.00', '100.0000');
		await r.findByTestId('group-account-section');
		expect(champCompte()?.value).toBe('');
		expect(texte(r, 'group-account-hint')).toBe('Kesh ne propose pas de compte pour cet écart : choisissez-en un.');
		expect(submit(r).disabled).toBe(true);
		await choisirCompte(r, '2030');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
	});

	describe('la perte (AC12, AC20, AC21, AC27)', () => {
		function enchainement() {
			mockInvoice.getInvoice
				.mockResolvedValueOnce({ amountDue: '100.00', version: 3 } as never)
				.mockResolvedValueOnce({ amountDue: '0.40', version: 4 } as never);
			mockInvoice.settleInvoice.mockResolvedValue({ journalEntryId: 900 } as never);
			mockApi.getLinkCandidates.mockResolvedValue({
				bankTransactionId: TX,
				candidates: [
					{ settlementId: 1, journalEntryId: 111 },
					{ settlementId: 2, journalEntryId: 900 },
				],
			} as never);
			mockApi.linkTransaction.mockResolvedValue({} as never);
			mockInvoice.writeOffInvoice.mockResolvedValue({ amount: '0.40' } as never);
		}

		it('la phrase de la perte et de la TVA, aucun sélecteur ; au clic six appels, jamais accept ; succès', async () => {
			enchainement();
			const { r, cb } = await client('99.60');
			await waitFor(() => expect(r.queryByTestId('group-loss-notice')).not.toBeNull());
			expect(texte(r, 'group-loss-notice')).toBe(
				'La facture sera soldée : 0.40 en perte sur débiteur, au compte 3805 Pertes sur créances. La TVA due est corrigée au prorata des taux de la facture.',
			);
			expect(r.queryByTestId('group-account-section')).toBeNull();
			aucunEcrit();
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await waitFor(() => expect(cb.onSuccess).toHaveBeenCalledTimes(1));
			expect(mockInvoice.getInvoice).toHaveBeenCalledTimes(2);
			expect(mockInvoice.settleInvoice).toHaveBeenCalledWith(12, {
				settlementType: 'bank_transfer',
				bankAccountId: 17,
				amount: '99.60',
				settledOn: '2026-11-10',
				version: 3,
			});
			expect(mockApi.linkTransaction).toHaveBeenCalledWith(TX, 2);
			expect(mockInvoice.writeOffInvoice).toHaveBeenCalledWith(12, {
				nature: 'bad_debt',
				settledOn: '2026-11-10',
				version: 4,
			});
			expect(mockApi.acceptProposals).not.toHaveBeenCalled();
			expect(cb.onOpenChange).toHaveBeenCalledWith(false);
		});

		it('compte de pertes non désigné → grisé avec sa phrase ; fraction de centime sans compte d’arrondi → grisé', async () => {
			const { r } = await client('99.60', '100.0000', {}, { settings: settings(6960, 6940, null, '0.05') });
			await waitFor(() =>
				expect(texte(r, 'group-block-hint')).toContain('Aucun compte de pertes sur créances n’est désigné'),
			);
			expect(submit(r).disabled).toBe(true);
			// Revue de code P2, M2 — pas de « au compte — » : la phrase du compte manquant la remplace.
			expect(r.queryByTestId('group-loss-notice')).toBeNull();
			expect(r.container.textContent).not.toContain('au compte —');
			r.unmount();
			const m = await client('99.60', '100.0040', {}, { settings: settings(null, 6940, 3805, '0.05') });
			await waitFor(() => expect(texte(m.r, 'group-block-hint')).toContain('fraction de centime'));
			expect(submit(m.r).disabled).toBe(true);
		});

		it('solde refusé après le paiement : message, lien vers la fiche, grisé, Fermer seul ; à la fermeture, relecture sans succès et message gardé', async () => {
			enchainement();
			// Le code que rend réellement le serveur pour un compte de TVA due non désigné
			// (test d'API `s1019b_les_echecs_apres_le_paiement_et_la_perte_sans_tva`).
			mockInvoice.writeOffInvoice.mockRejectedValue({ status: 400, code: 'CONFIGURATION_REQUIRED', message: 'compte de TVA non désigné' });
			const { r, cb } = await client('99.60');
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.findByTestId('group-loss-outcome');
			expect(texte(r, 'group-loss-outcome')).toContain(
				'Paiement enregistré, mais le solde du reste a échoué : compte de TVA non désigné. La facture reste ouverte de 0.40',
			);
			expect(r.getByTestId('group-loss-invoice-link').getAttribute('href')).toBe('/invoices/12');
			expect(submit(r).disabled).toBe(true);
			expect((r.getByTestId('group-search-input') as HTMLInputElement).disabled).toBe(true);
			expect(r.getByTestId('group-cancel').textContent?.trim()).toBe('Fermer');
			expect(cb.onSuccess).not.toHaveBeenCalled();
			expect(mockInvoice.writeOffInvoice).toHaveBeenCalledTimes(1);
			expect(cb.onStale).not.toHaveBeenCalled();
			await fireEvent.click(r.getByTestId('group-cancel'));
			expect(cb.onStale).toHaveBeenCalledTimes(1);
			expect(cb.onOpenChange).toHaveBeenCalledWith(false);
			expect(cb.onSuccess).not.toHaveBeenCalled();
			expect(mockToast.error).toHaveBeenCalledTimes(1);
			expect(String(mockToast.error.mock.calls[0][0])).toContain('Facture F-12 : Paiement enregistré, mais le solde du reste a échoué');
		});

		it('reste dû changé entre le paiement et le solde : message distinct, aucun solde, grisé, Fermer seul (H1 de la 9c)', async () => {
			enchainement();
			mockInvoice.getInvoice.mockReset();
			mockInvoice.getInvoice
				.mockResolvedValueOnce({ amountDue: '100.00', version: 3 } as never)
				.mockResolvedValueOnce({ amountDue: '900.40', version: 4 } as never);
			const { r } = await client('99.60');
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.findByTestId('group-loss-outcome');
			expect(texte(r, 'group-loss-outcome')).toContain(
				'Paiement enregistré, mais le reste dû de la facture a changé : 900.40 au lieu de 0.40. Rien n’a été passé en perte',
			);
			expect(r.getByTestId('group-loss-invoice-link').getAttribute('href')).toBe('/invoices/12');
			expect(mockInvoice.writeOffInvoice).not.toHaveBeenCalled();
			expect(submit(r).disabled).toBe(true);
			expect(r.getByTestId('group-cancel').textContent?.trim()).toBe('Fermer');
		});

		it('transaction déjà rapprochée ailleurs : message distinct, aucun solde', async () => {
			enchainement();
			mockApi.linkTransaction.mockRejectedValue({ status: 404, code: 'RECONCILIATION_TRANSACTION_NOT_PENDING', message: 'x' });
			const { r } = await client('99.60');
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.findByTestId('group-loss-outcome');
			expect(texte(r, 'group-loss-outcome')).toContain('déjà été rapprochée ailleurs');
			expect(mockInvoice.writeOffInvoice).not.toHaveBeenCalled();
			expect(submit(r).disabled).toBe(true);
		});

		it('rattachement refusé : « la transaction n’a pas été rapprochée », aucun solde', async () => {
			enchainement();
			mockApi.linkTransaction.mockRejectedValue({ status: 409, code: 'RECONCILIATION_SETTLEMENT_NOT_LINKABLE', message: 'plus rattachable' });
			const { r } = await client('99.60');
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.findByTestId('group-loss-outcome');
			expect(texte(r, 'group-loss-outcome')).toContain('la transaction n’a pas été rapprochée : plus rattachable');
			expect(mockInvoice.writeOffInvoice).not.toHaveBeenCalled();
		});

		it('reste dû relu différent (second clic, onglet périmé) : message unique, aucun règlement, Enregistrer actif', async () => {
			mockInvoice.getInvoice.mockResolvedValueOnce({ amountDue: '0.40', version: 4 } as never);
			const { r } = await client('99.60');
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.findByTestId('group-loss-outcome');
			expect(texte(r, 'group-loss-outcome')).toContain('Kesh ne peut pas confirmer ce qui a été enregistré.');
			expect(mockInvoice.settleInvoice).not.toHaveBeenCalled();
			expect(submit(r).disabled).toBe(false);
		});

		it('délai dépassé au règlement : message unique, aucun appel suivant, Enregistrer actif', async () => {
			mockInvoice.getInvoice.mockResolvedValueOnce({ amountDue: '100.00', version: 3 } as never);
			mockInvoice.settleInvoice.mockRejectedValue({ status: 0, code: 'TIMEOUT', message: 'délai' });
			const { r, cb } = await client('99.60');
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.findByTestId('group-loss-outcome');
			expect(texte(r, 'group-loss-outcome')).toContain('Kesh ne peut pas confirmer');
			expect(mockApi.getLinkCandidates).not.toHaveBeenCalled();
			expect(submit(r).disabled).toBe(false);
			await fireEvent.click(r.getByTestId('group-cancel'));
			expect(cb.onStale).toHaveBeenCalledTimes(1);
			expect(cb.onSuccess).not.toHaveBeenCalled();
			expect(String(mockToast.error.mock.calls[0][0])).toContain('Facture F-12 : Kesh ne peut pas confirmer ce qui a été enregistré.');
		});
	});
});

// Story 116-2a (#223, AC-7 à AC-10) — un loyer payé en moins, réglé seul dans la fenêtre : le reste
// demeure dû au-delà du seuil ; jusque-là, Kesh demande. Montants inventés, seuil 0.05, plafond 5.00.
describe('GroupSettlementModal — un loyer payé en moins (116-2a)', () => {
	const mockInvoice = vi.mocked(invoicesApi);

	function loyer(id: number, raw: string, abandons = 0): GroupCandidate {
		return {
			...(inv(id, raw) as Extract<GroupCandidate, { kind: 'invoice' }>),
			leaseKind: 'rent',
			leasePeriodStart: '2026-11-01',
			leasePeriodEnd: '2026-11-30',
			leaseAbandonedCount: abandons,
		};
	}

	const reglages = (rounding: number | null = 6960) => settings(rounding, 6940, 6970, '0.05');

	beforeEach(() => {
		for (const f of [
			mockInvoice.getInvoice,
			mockInvoice.settleInvoice,
			mockInvoice.writeOffInvoice,
			mockApi.getLinkCandidates,
			mockApi.linkTransaction,
			mockApi.acceptProposals,
		]) {
			f.mockReset();
		}
		mockSettings.mockResolvedValue(reglages());
		mockInvoice.getInvoice.mockResolvedValue({ amountDue: '1500.00', version: 3 } as never);
		mockInvoice.settleInvoice.mockResolvedValue({ journalEntryId: 900 } as never);
		mockApi.getLinkCandidates.mockResolvedValue({ candidates: [{ settlementId: 2, journalEntryId: 900 }] } as never);
		mockApi.linkTransaction.mockResolvedValue({} as never);
	});

	async function fenetre(amount: string, pool: GroupCandidate[], ajouts = pool.map((c) => c.id)) {
		serve(pool);
		const m = monter(proposal(amount));
		for (const id of ajouts) await ajouter(m.r, id);
		return m;
	}

	const radio = (r: R, sort: 'keep' | 'drop') => r.getByTestId(`rent-rest-${sort}`) as HTMLInputElement;

	/** Ce que désigne `aria-describedby` d'*Enregistrer*. */
	function raison(r: R): string {
		const id = submit(r).getAttribute('aria-describedby');
		return id === null ? '' : (document.getElementById(id)?.textContent?.replace(/\s+/g, ' ').trim() ?? 'absente');
	}

	it('100 francs en moins : le reste est annoncé, sans sélecteur, ni arrondi, ni perte ; paiement partiel, sans perte', async () => {
		const { r, cb } = await fenetre('1400.00', [loyer(12, '1500.0040')]);
		mockInvoice.getInvoice.mockResolvedValue({ amountDue: '1500.0040', version: 3 } as never);
		const phrase = await r.findByTestId('group-rent-partial');
		expect(phrase.textContent).toContain('1’400.00 payé pour 1’500.0040 dû');
		expect(phrase.textContent).toContain('il restera 100.0040 à payer.');
		for (const t of ['group-account-section', 'group-rounding', 'group-loss-notice', 'rent-rest-question']) {
			expect(r.queryByTestId(t), t).toBeNull();
		}
		expect(submit(r).disabled).toBe(false);
		await fireEvent.click(submit(r));
		await waitFor(() => expect(cb.onSuccess).toHaveBeenCalledTimes(1));
		expect(mockInvoice.settleInvoice.mock.calls[0][1]).toMatchObject({ amount: '1400.00', version: 3 });
		expect(mockApi.linkTransaction).toHaveBeenCalledWith(TX, 2);
		expect(mockInvoice.writeOffInvoice).not.toHaveBeenCalled();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
		expect(mockToast.success).toHaveBeenCalledWith(
			'Paiement partiel de la facture F-12 enregistré ; il reste 100.0040 à payer.',
		);
	});

	// Revue P1, L4 : la même phrase, en ligne et dans la fenêtre, s'écrit de même.
	it('un reste de plus de mille francs : séparateur de milliers dans la phrase et le toast', async () => {
		const { r, cb } = await fenetre('250.00', [loyer(12, '1500.0000')]);
		await waitFor(() =>
			expect(texte(r, 'group-rent-partial')).toBe('250.00 payé pour 1’500.00 dû ; il restera 1’250.00 à payer.'),
		);
		await fireEvent.click(submit(r));
		await waitFor(() => expect(cb.onSuccess).toHaveBeenCalledTimes(1));
		expect(String(mockToast.success.mock.calls[0][0])).toContain('il reste 1’250.00 à payer.');
	});

	// Revue P1, M1 : rien n'est écrit ; la liste se relit, aucun succès ne s'annonce.
	it('paiement refusé puis Annuler : la raison, la liste relue, jamais un succès', async () => {
		mockInvoice.settleInvoice.mockRejectedValue({ status: 400, code: 'PERIOD_LOCKED', message: 'période verrouillée' });
		const { r, cb } = await fenetre('1400.00', [loyer(12, '1500.0000')]);
		await r.findByTestId('group-rent-partial');
		await fireEvent.click(submit(r));
		await r.findByTestId('group-loss-outcome');
		expect(texte(r, 'group-loss-outcome')).toContain('période verrouillée');
		expect(r.getByTestId('group-cancel').textContent?.trim()).toBe('Annuler');
		await fireEvent.click(r.getByTestId('group-cancel'));
		expect(cb.onOpenChange).toHaveBeenCalledWith(false);
		expect(cb.onStale).toHaveBeenCalledTimes(1);
		expect(cb.onSuccess).not.toHaveBeenCalled();
		expect(mockToast.error).not.toHaveBeenCalled();
	});

	it('refusé alors que la fenêtre est fermée pendant l’envoi : la raison en toast, aucun succès compté', async () => {
		let refuser: (e: unknown) => void = () => {};
		mockInvoice.settleInvoice.mockReturnValue(new Promise((_, ko) => (refuser = ko)) as never);
		const { r, cb } = await fenetre('1400.00', [loyer(12, '1500.0000')]);
		await r.findByTestId('group-rent-partial');
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockInvoice.settleInvoice).toHaveBeenCalledTimes(1));
		await r.rerender({ open: false });
		refuser({ status: 400, code: 'PERIOD_LOCKED', message: 'période verrouillée' });
		await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
		expect(cb.onSettledInBackground).toHaveBeenCalledWith(false);
		expect(mockToast.error.mock.calls).toEqual([
			['Facture F-12 : Rien n’a été enregistré. période verrouillée'],
		]);
		expect(mockToast.success).not.toHaveBeenCalled();
		expect(cb.onSuccess).not.toHaveBeenCalled();
	});

	// Revue P2, M1 et M2 — la règle unique, une sortie par cas : fenêtre fermée pendant l'envoi, toute
	// issue autre qu'un succès complet laisse une erreur qui nomme la facture et dit ce qui est
	// enregistré ; la liste se relit, sans succès compté.
	describe('fermée pendant l’envoi, sans succès complet', () => {
		const NON_CONFIRME =
			'Facture F-12 : Kesh ne peut pas confirmer ce qui a été enregistré. Ouvrez la fiche de la facture et vérifiez ses règlements avant toute nouvelle tentative.';

		function verifier(cb: ReturnType<typeof monter>['cb'], message: string): void {
			expect(mockToast.error.mock.calls).toEqual([[expect.stringContaining(message)]]);
			expect(cb.onSettledInBackground.mock.calls).toEqual([[false]]);
			expect(cb.onSuccess).not.toHaveBeenCalled();
			expect(cb.onStale).not.toHaveBeenCalled();
			expect(mockToast.success).not.toHaveBeenCalled();
		}

		/** Le paiement gardé partiel, dont le rattachement répond après la fermeture. */
		it.each([
			[
				'rattachement refusé',
				{ status: 409, code: 'X', message: 'plus rattachable.' },
				'Facture F-12 : Paiement enregistré sur la facture, mais la transaction n’a pas été rapprochée : plus rattachable.',
			],
			[
				'déjà rapprochée ailleurs',
				{ status: 404, code: 'RECONCILIATION_TRANSACTION_NOT_PENDING', message: 'x' },
				'Facture F-12 : Paiement enregistré sur la facture, mais cette transaction a déjà été rapprochée ailleurs',
			],
			['rattachement sans réponse', { status: 0, code: 'TIMEOUT', message: 'délai' }, NON_CONFIRME],
		])('garder, %s', async (_nom, erreur, message) => {
			let echouer: (e: unknown) => void = () => {};
			mockApi.linkTransaction.mockReturnValue(new Promise((_, ko) => (echouer = ko)) as never);
			const { r, cb } = await fenetre('1400.00', [loyer(12, '1500.0000')]);
			await r.findByTestId('group-rent-partial');
			await fireEvent.click(submit(r));
			await waitFor(() => expect(mockApi.linkTransaction).toHaveBeenCalledTimes(1));
			await r.rerender({ open: false });
			echouer(erreur);
			await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
			verifier(cb, message);
		});

		/** *Abandonner* : l'envoi groupé, dont la réponse vient après la fermeture. */
		async function abandonnerPuisFermer() {
			let repondre: (v: AcceptResponse) => void = () => {};
			let echouer: (e: unknown) => void = () => {};
			mockApi.acceptProposals.mockReturnValue(
				new Promise((ok, ko) => {
					repondre = ok;
					echouer = ko;
				}),
			);
			const { r, cb } = await fenetre('1499.97', [loyer(12, '1500.0000')]);
			await r.findByTestId('rent-rest-question');
			await fireEvent.click(radio(r, 'drop'));
			await fireEvent.click(submit(r));
			await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
			return { r, cb, repondre, echouer };
		}

		it.each(['RECONCILIATION_ALREADY_RECONCILED', 'RECONCILIATION_INVOICE_NOT_ELIGIBLE'])(
			'abandonner, refusé (%s)',
			async (errorCode) => {
				const { r, cb, repondre } = await abandonnerPuisFermer();
				await r.rerender({ open: false });
				repondre({ accepted: [], failed: [{ bankTransactionId: TX, errorCode, details: null }] } as never);
				await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
				verifier(cb, 'Facture F-12 : Rien n’a été enregistré. ');
			},
		);

		it('abandonner, refusé, fermée pendant la relecture des restes dus', async () => {
			const { r, cb, repondre } = await abandonnerPuisFermer();
			let relire: (v: never) => void = () => {};
			mockApi.getGroupCandidates.mockReturnValue(new Promise((ok) => (relire = ok)) as never);
			const avant = mockApi.getGroupCandidates.mock.calls.length;
			repondre({
				accepted: [],
				failed: [{ bankTransactionId: TX, errorCode: 'RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE', details: null }],
			} as never);
			await waitFor(() => expect(mockApi.getGroupCandidates.mock.calls.length).toBeGreaterThan(avant));
			await r.rerender({ open: false });
			relire({ candidates: [] } as never);
			await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
			verifier(cb, 'Facture F-12 : Rien n’a été enregistré. ');
		});

		it.each([
			['requête refusée', { status: 409, code: 'RECONCILIATION_ACCOUNT_LOCKED', message: 'compte occupé' }, 'Facture F-12 : Rien n’a été enregistré. compte occupé'],
			['sans réponse', { status: 0, code: 'TIMEOUT', message: 'délai' }, NON_CONFIRME],
			['erreur du serveur', { status: 500, code: 'INTERNAL_ERROR', message: 'x' }, NON_CONFIRME],
		])('abandonner, %s', async (_nom, erreur, message) => {
			const { r, cb, echouer } = await abandonnerPuisFermer();
			await r.rerender({ open: false });
			echouer(erreur);
			await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
			verifier(cb, message);
		});

		it('abandonner, réponse qui ne dit rien de la transaction', async () => {
			const { r, cb, repondre } = await abandonnerPuisFermer();
			await r.rerender({ open: false });
			repondre({ accepted: [], failed: [] });
			await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
			verifier(cb, NON_CONFIRME);
		});

		it('quatre factures : trois numéros nommés, puis des points', async () => {
			let echouer: (e: unknown) => void = () => {};
			mockApi.acceptProposals.mockReturnValue(new Promise((_, ko) => (echouer = ko)) as never);
			const { r, cb } = await fenetre(
				'400.00',
				[12, 13, 14, 15].map((id) => inv(id, '100.0000')),
			);
			await waitFor(() => expect(submit(r).disabled).toBe(false));
			await fireEvent.click(submit(r));
			await r.rerender({ open: false });
			echouer({ status: 500, code: 'INTERNAL_ERROR', message: 'x' });
			await waitFor(() => expect(cb.onSettledInBackground).toHaveBeenCalledTimes(1));
			verifier(cb, 'Factures F-12, F-13, F-14, … : Kesh ne peut pas confirmer');
		});
	});

	// Revue P2, L1 : le message d'une issue inconnue effacé par un ajout, la liste se relit quand même.
	it('issue inconnue, puis une facture ajoutée, puis Annuler : la liste est relue', async () => {
		mockInvoice.settleInvoice.mockRejectedValue({ status: 0, code: 'TIMEOUT', message: 'délai' });
		const { r, cb } = await fenetre('1400.00', [loyer(12, '1500.0000'), inv(15, '1.0000')], [12]);
		await r.findByTestId('group-rent-partial');
		await fireEvent.click(submit(r));
		await r.findByTestId('group-loss-outcome');
		await ajouter(r, 15);
		expect(r.queryByTestId('group-loss-outcome')).toBeNull();
		await fireEvent.click(r.getByTestId('group-cancel'));
		expect(cb.onStale).toHaveBeenCalledTimes(1);
		expect(cb.onSuccess).not.toHaveBeenCalled();
	});

	// Revue P2, L4 et L5.
	it('le pied s’écrit comme la phrase, dans une région annoncée qui existe avant elle', async () => {
		serve([loyer(12, '1500.0000')]);
		const { r } = monter(proposal('1400.00'));
		expect(r.getByTestId('group-rent-live').getAttribute('aria-live')).toBe('polite');
		await ajouter(r, 12);
		expect(r.getByTestId('group-rent-live').contains(await r.findByTestId('group-rent-partial'))).toBe(true);
		expect(texte(r, 'group-transaction-amount')).toBe('1’400.00');
		expect(texte(r, 'group-total-imputed')).toBe('1’500.00');
	});

	// Revue P1, L2 : le refus de « garder » ne reste pas à côté de celui d'« abandonner ».
	it('garder refusé, puis abandonner refusé : un seul message, le dernier', async () => {
		mockInvoice.settleInvoice.mockRejectedValue({ status: 400, code: 'PERIOD_LOCKED', message: 'période verrouillée' });
		mockApi.acceptProposals.mockRejectedValue(new Error('réseau coupé'));
		const { r } = await fenetre('1499.97', [loyer(12, '1500.0000')]);
		await r.findByTestId('rent-rest-question');
		await fireEvent.click(radio(r, 'keep'));
		await fireEvent.click(submit(r));
		await r.findByTestId('group-loss-outcome');
		await fireEvent.click(radio(r, 'drop'));
		await fireEvent.click(submit(r));
		await r.findByTestId('group-error');
		expect(r.queryByTestId('group-loss-outcome')).toBeNull();
	});

	// Revue P1, L6 : sans la liste des comptes, l'écran n'affirme pas qu'aucun n'est désigné.
	it('liste des comptes pas encore lue : abandonner attend sans rien affirmer ; lue, il s’offre', async () => {
		serve([loyer(12, '1500.0000')]);
		const { r } = monter(proposal('1499.97'), []);
		await ajouter(r, 12);
		await r.findByTestId('rent-rest-question');
		expect(radio(r, 'drop').disabled).toBe(true);
		expect(r.queryByTestId('rent-rest-drop-hint')).toBeNull();
		expect(radio(r, 'drop').getAttribute('aria-describedby')).toBeNull();
		// La liste lue : `rerender` rejoue l'ouverture de la fenêtre, d'où la facture à remettre.
		await r.rerender({ accounts: ACCOUNTS });
		await ajouter(r, 12);
		await r.findByTestId('rent-rest-question');
		expect(texte(r, 'rent-rest-drop-hint')).toContain('6960 Différences d’arrondi');
		expect(radio(r, 'drop').disabled).toBe(false);
	});

	it('rattachement refusé : le reste demeure dû, sans inviter à le solder', async () => {
		mockApi.linkTransaction.mockRejectedValue({ status: 409, code: 'X', message: 'plus rattachable.' });
		const { r } = await fenetre('1400.00', [loyer(12, '1500.0000')]);
		await r.findByTestId('group-rent-partial');
		await fireEvent.click(submit(r));
		await r.findByTestId('group-loss-outcome');
		const t = texte(r, 'group-loss-outcome');
		expect(t).toContain('la transaction n’a pas été rapprochée : plus rattachable. Rattachez-la depuis sa ligne');
		expect(t).toContain('Le reste de 100.00 demeure dû.');
		expect(t).not.toMatch(/soldez/i);
		expect(submit(r).disabled).toBe(true);
	});

	it('jusqu’au seuil : rien de coché, Enregistrer grisé et sa raison reliée ; garder enregistre un partiel', async () => {
		const { r, cb } = await fenetre('1499.97', [loyer(12, '1500.0000')]);
		await r.findByTestId('rent-rest-question');
		expect([radio(r, 'keep').checked, radio(r, 'drop').checked]).toEqual([false, false]);
		expect(submit(r).disabled).toBe(true);
		expect(raison(r)).toContain('Que faire des 0.03 qui manquent ?');
		expect(r.queryByTestId('group-account-section')).toBeNull();
		expect(texte(r, 'rent-rest-drop-hint')).toBe('Écart de 0.03 au compte 6960 Différences d’arrondi.');
		await fireEvent.click(radio(r, 'keep'));
		expect(submit(r).disabled).toBe(false);
		expect(submit(r).getAttribute('aria-describedby')).toBeNull();
		await fireEvent.click(submit(r));
		await waitFor(() => expect(cb.onSuccess).toHaveBeenCalledTimes(1));
		expect(mockInvoice.settleInvoice).toHaveBeenCalledTimes(1);
		expect(mockInvoice.writeOffInvoice).not.toHaveBeenCalled();
		expect(mockApi.acceptProposals).not.toHaveBeenCalled();
	});

	it('abandonner envoie le compte d’arrondi, non celui choisi plus tôt pour deux factures', async () => {
		mockApi.acceptProposals.mockResolvedValue(accepte());
		const { r } = await fenetre('1499.97', [loyer(12, '1500.0000'), inv(15, '1.0000')]);
		await waitFor(() => expect(champCompte()).not.toBeNull());
		await choisirCompte(r, '6940');
		const retirer = r
			.getAllByTestId('group-imputed-row')
			.find((x) => x.getAttribute('data-invoice-id') === '15')
			?.querySelector('button') as HTMLButtonElement;
		await fireEvent.click(retirer);
		await r.findByTestId('rent-rest-question');
		await fireEvent.click(radio(r, 'drop'));
		await waitFor(() => expect(submit(r).disabled).toBe(false));
		await fireEvent.click(submit(r));
		await waitFor(() => expect(mockApi.acceptProposals).toHaveBeenCalledTimes(1));
		expect(mockApi.acceptProposals.mock.calls[0][1][0]).toMatchObject({
			type: 'invoice_group',
			invoiceIds: [12],
			differenceAccountId: 6960,
		});
		expect(mockInvoice.settleInvoice).not.toHaveBeenCalled();
		// Revue P1, L5 : le compte des factures, sans accord fautif au singulier.
		await waitFor(() =>
			expect(mockToast.success).toHaveBeenCalledWith(
				'Règlement enregistré ; factures réglées par cette transaction : 1.',
			),
		);
	});

	it('la réponse tombe quand un loyer égal remplace le premier', async () => {
		const { r } = await fenetre('1499.97', [loyer(12, '1500.0000'), loyer(13, '1500.0000')], [12]);
		await r.findByTestId('rent-rest-question');
		await fireEvent.click(radio(r, 'keep'));
		expect(submit(r).disabled).toBe(false);
		await fireEvent.click(r.getByTestId('group-imputed-row').querySelector('button') as HTMLButtonElement);
		await ajouter(r, 13);
		await r.findByTestId('rent-rest-question');
		expect([radio(r, 'keep').checked, radio(r, 'drop').checked]).toEqual([false, false]);
		expect(submit(r).disabled).toBe(true);
	});

	it('aucun compte d’arrondi désigné : abandonner est grisé et dit pourquoi ; garder reste offert', async () => {
		mockSettings.mockResolvedValue(reglages(null));
		const { r } = await fenetre('1499.97', [loyer(12, '1500.0000')]);
		await r.findByTestId('rent-rest-question');
		expect(radio(r, 'drop').disabled).toBe(true);
		expect(texte(r, 'rent-rest-drop-hint')).toContain('Aucun compte de différences d’arrondi n’est désigné');
		expect(radio(r, 'keep').disabled).toBe(false);
	});

	it('réglages pas encore lus : Enregistrer attend, rien n’est annoncé ; illisibles : le reste demeure dû', async () => {
		let rejeter: (e: unknown) => void = () => {};
		mockSettings.mockReturnValue(new Promise((_, ko) => (rejeter = ko)));
		const { r } = await fenetre('1499.97', [loyer(12, '1500.0000')]);
		expect(submit(r).disabled).toBe(true);
		expect(r.queryByTestId('group-rent-partial')).toBeNull();
		expect(r.queryByTestId('rent-rest-question')).toBeNull();
		rejeter(new Error('illisible'));
		await r.findByTestId('group-rent-partial');
		expect(r.queryByTestId('rent-rest-question')).toBeNull();
		expect(submit(r).disabled).toBe(false);
	});

	it('deux loyers payés 3 centimes en moins : champ du compte vide, puis actif une fois le compte choisi', async () => {
		const { r } = await fenetre('2999.97', [loyer(12, '1500.0000'), loyer(13, '1500.0000')]);
		await waitFor(() => expect(texte(r, 'group-account-section')).toContain('Kesh ne propose pas de compte'));
		expect(champCompte()?.value).toBe('');
		expect(r.queryByTestId('rent-rest-question')).toBeNull();
		expect(submit(r).disabled).toBe(true);
		await choisirCompte(r, '6960');
		await waitFor(() => expect(submit(r).disabled).toBe(false));
	});

	it('le rappel des abandons du bail informe sans rien griser ; absent à zéro', async () => {
		const { r } = await fenetre('1499.97', [loyer(12, '1500.0000', 2)]);
		await r.findByTestId('rent-rest-question');
		expect(texte(r, 'rent-rest-history')).toBe(
			'Loyers de ce bail dont une différence a été abandonnée sur douze mois : 2.',
		);
		expect(radio(r, 'drop').disabled).toBe(false);
		r.unmount();
		const s = await fenetre('1499.97', [loyer(12, '1500.0000', 0)]);
		await s.r.findByTestId('rent-rest-question');
		expect(s.r.queryByTestId('rent-rest-history')).toBeNull();
	});
});
