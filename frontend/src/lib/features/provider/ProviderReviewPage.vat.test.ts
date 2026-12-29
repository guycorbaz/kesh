// Story 82-5b (AC-1, AC-2, AC-4, AC-8) — la page commune des prestataires et le code TVA de ses
// propositions : la ligne rendue une fois sous « Ce qui sera fait », la liste des codes et les
// inscriptions lues une fois par chargement de la revue (lot tolérant), les choix gardés par clé
// et passés en troisième argument d'`acceptBodies`, remis à zéro à chaque relecture, et les
// avertissements des acceptées dans le compte rendu.
//
// ⚠️ Aucun nom de code écrit en dur (81-1c) : codes retrouvés par genre, catégorie et chiffre.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn(async () => [{ id: 1 }]),
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({
	listFiscalYears: vi.fn(async () => [
		{ id: 5, companyId: 1, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open', multiCurrency: true },
	]),
}));
vi.mock('$lib/features/reconciliation/reconciliation.api', () => ({
	getLinkCandidates: vi.fn(async () => ({ bankTransactionId: 0, candidates: [] })),
	getEntryCandidates: vi.fn(async () => ({ bankTransactionId: 0, candidates: [] })),
	linkEntry: vi.fn(),
	linkTransaction: vi.fn(),
}));

import { jeuSuisse } from '$lib/features/vat-codes/jeu-suisse.test-helper';
const JEU = jeuSuisse();
const VENTE_NORMALE = JEU.find((c) => c.kind === 'sale' && c.rateCategory === 'normal' && c.formBox === null)!;
const HORS_CHAMP = JEU.find((c) => c.kind === 'outside')!;

const listVatCodesMock = vi.fn(async () => JEU);
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: () => listVatCodesMock() }));
const getVatSettingsMock = vi.fn(async () => ({
	registrations: [{ id: 1, registeredFrom: '2020-01-01', registeredTo: null, vatNumber: 'CHE000000000' }],
	years: [],
	rules: {},
}));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: () => getVatSettingsMock() }));

import ProviderReviewPage from './ProviderReviewPage.svelte';
import type { ProviderProposalBase, VatProposalView } from './provider-review.types';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

type P = ProviderProposalBase & { bankTransactionId: number; ruleId?: number; counterpartyAccountId?: number };

const tx = (id: number, currency = 'CHF') => ({
	id,
	bankAccountId: 1,
	date: '2026-03-10',
	amount: '108.10',
	currency,
	providerType: null,
	name: 'Client',
	transactionId: `T${id}`,
	counterpartyEmail: null,
});
const VAT: VatProposalView = {
	status: 'coded',
	vatCodeId: VENTE_NORMALE.id,
	code: VENTE_NORMALE.code,
	label: VENTE_NORMALE.label,
	source: 'account',
	method: 'effective',
	taxLine: { accountId: 20, amount: '8.10', computed: true },
	baseAmount: '100.00',
	category: 'normal',
	role: 'VatPayable',
};
const codee: P = { type: 'rule', bankTransactionId: 1, ruleId: 2, counterpartyAccountId: 10, transaction: tx(1), vat: VAT };
const sansCode: P = { type: 'rule', bankTransactionId: 3, ruleId: 2, counterpartyAccountId: 10, transaction: tx(3) };
const rattachement: P = { type: 'link_entry', bankTransactionId: 4, transaction: tx(4) };

const ACCOUNTS = [
	{ id: 10, number: '3200', name: 'Ventes', accountType: 'Revenue', active: true, postable: true },
	{ id: 20, number: '2200', name: 'TVA due', accountType: 'Liability', active: true, postable: true },
] as AccountResponse[];

function props(over: Record<string, unknown> = {}) {
	const getReview = vi.fn(async () => ({
		account: 'Compte Fictif',
		fiscalYearId: 5,
		proposals: [codee, sansCode, rattachement],
		gaps: [],
		toReview: [],
	}));
	const accept = vi.fn(async () => ({
		accepted: [
			{
				type: 'rule',
				bankTransactionIds: [1],
				journalEntryIds: [77],
				warnings: [{ code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '8.10', found: '8.15' }],
			},
		],
		failed: [],
	}));
	const acceptBodies = vi.fn(
		(
			proposals: readonly ProviderProposalBase[],
			selected: ReadonlySet<string>,
			choices: ReadonlyMap<string, number | null>,
		) =>
			proposals
				.filter((p) => selected.has(String(p.transaction.id)))
				.map((p) => ({ id: p.transaction.id, choice: choices.has(String(p.transaction.id)) ? choices.get(String(p.transaction.id)) : 'aucun' })),
	);
	return {
		testId: 'pp',
		texts: { title: 'P', subtitle: 'S', noAccount: 'Aucun', accountLabel: 'Compte', importButton: 'Importer', idColumn: 'Id' },
		api: { importFile: vi.fn(), getReview, accept },
		accountLabels: () => ['Compte Fictif'],
		importErrorLines: () => [],
		acceptBodies,
		accounts: ACCOUNTS,
		...over,
	};
}

describe('page commune — la devise de la pastille « Montant identique » (Story 110-10, A1)', () => {
	it('la phrase colle la devise de la proposition (EUR) au montant', async () => {
		const eur: P = { type: 'link_entry', bankTransactionId: 8, transaction: tx(8, 'EUR') };
		const base = props();
		const getReview = vi.fn(async () => ({
			account: 'Compte Fictif',
			fiscalYearId: 5,
			proposals: [eur],
			gaps: [],
			toReview: [],
			sameAmountReceived: [
				{
					proposedTransactionId: 8,
					bankTransactionId: 7,
					journalEntryId: 99,
					entryNumber: 12,
					bookingDate: '2026-03-01',
					bankAccountId: 3,
					bankAccountLabel: 'Compte courant',
					amount: '1000.00',
				},
			],
		}));
		const r = render(ProviderReviewPage, { props: { ...base, api: { ...base.api, getReview } } });
		const ligne = await r.findByTestId('pp-same-amount-8');
		expect(ligne.textContent).toContain('1’000.00 EUR');
		expect(ligne.textContent).not.toContain('CHF');
	});
});

describe('page commune — un refus nomme le mouvement (Story 120-6a, comme #2292)', () => {
	it('date, montant, nom et identifiant relevés avant la relecture ; l’identifiant seul pour un mouvement inconnu', async () => {
		const base = props();
		const nommee: P = { ...codee, transaction: { ...tx(1), name: 'Client Fictif' } };
		const revue = { account: 'Compte Fictif', fiscalYearId: 5, gaps: [], toReview: [] };
		// La relecture qui suit l'acceptation ne rend plus la ligne.
		const getReview = vi
			.fn()
			.mockResolvedValueOnce({ ...revue, proposals: [nommee] })
			.mockResolvedValue({ ...revue, proposals: [] });
		const accept = vi.fn(async () => ({
			accepted: [],
			failed: [
				{ bankTransactionId: 1, errorCode: 'REFUS', details: null },
				{ bankTransactionId: 999, errorCode: 'REFUS', details: null },
			],
		}));
		const r = render(ProviderReviewPage, { props: { ...base, api: { ...base.api, getReview, accept } } });
		await fireEvent.click(await r.findByTestId('pp-check-1'));
		await fireEvent.click(r.getByTestId('pp-accept'));
		const lignes = [...(await r.findByTestId('pp-accept-failed')).querySelectorAll('li')];
		await waitFor(() => expect(getReview).toHaveBeenCalledTimes(2));
		const t = nommee.transaction;
		const [a, m, j] = t.date.split('-');
		expect(lignes.map((l) => l.textContent)).toEqual([
			`${j}.${m}.${a} · ${t.amount} ${t.currency} · Client Fictif · T1 — REFUS`,
			'#999 — REFUS',
		]);
	});
});

describe('page commune — le code TVA des propositions (Story 82-5b)', () => {
	beforeEach(() => {
		listVatCodesMock.mockClear();
		getVatSettingsMock.mockClear();
	});

	it('une ligne sous chaque proposition codable, aucune sous un rattachement ; codes et inscriptions lus une fois', async () => {
		const r = render(ProviderReviewPage, { props: props() });
		expect(await r.findByTestId('provider-vat-1-line')).toBeTruthy();
		expect(r.getByTestId('provider-vat-1-line').textContent).toContain('dont TVA 8.10 CHF (compte 2200 — TVA due)');
		// Sans `vat`, société inscrite à code actif : le sélecteur seul, sur « Aucune ».
		expect((r.getByTestId('provider-vat-3-vat-code') as HTMLInputElement).value).toBe('Aucune');
		expect(r.queryByTestId('provider-vat-4-vat')).toBeNull();
		expect(listVatCodesMock).toHaveBeenCalledTimes(1);
		expect(getVatSettingsMock).toHaveBeenCalledTimes(1);
	});

	it('liste des codes illisible : la page reste utilisable, la ligne sans sélecteur', async () => {
		listVatCodesMock.mockRejectedValueOnce(new Error('indisponible'));
		const r = render(ProviderReviewPage, { props: props() });
		const lignes = await r.findAllByTestId('provider-vat-1-line');
		expect(lignes[0].textContent).toBe(`TVA : ${VENTE_NORMALE.label} (${VENTE_NORMALE.code})`);
		expect(r.queryByTestId('provider-vat-1-vat-code')).toBeNull();
		expect(r.getByTestId('pp-proposals-table')).toBeTruthy();
	});

	it('société non inscrite à la date : aucun contrôle neuf sur une proposition sans vat', async () => {
		getVatSettingsMock.mockResolvedValueOnce({ registrations: [], years: [], rules: {} });
		const r = render(ProviderReviewPage, { props: props() });
		expect(await r.findByTestId('provider-vat-1-line')).toBeTruthy();
		expect(r.queryByTestId('provider-vat-3-vat')).toBeNull();
	});

	it('les choix passent en troisième argument d’acceptBodies (clé absente = aucun choix) ; les avertissements s’affichent ; la relecture vide les choix', async () => {
		const p = props();
		const r = render(ProviderReviewPage, { props: p });
		const champ = (await r.findByTestId('provider-vat-1-vat-code')) as HTMLInputElement;
		await fireEvent.click(champ);
		await fireEvent.mouseDown(r.getByTestId(`provider-vat-1-vat-code-option-${HORS_CHAMP.code}`));
		await waitFor(() => expect(r.getByTestId('provider-vat-1-line').textContent).toContain('TVA calculée à l’acceptation'));
		await fireEvent.click(r.getByTestId('pp-check-1'));
		await fireEvent.click(r.getByTestId('pp-check-3'));
		await fireEvent.click(r.getByTestId('pp-accept'));
		await waitFor(() => expect(p.acceptBodies).toHaveBeenCalled());
		const bodies = p.acceptBodies.mock.results[0].value;
		expect(bodies).toEqual([
			{ id: 1, choice: HORS_CHAMP.id },
			{ id: 3, choice: 'aucun' },
		]);
		// Avertissement : rang de la ligne tel quel (« Ligne 2 », non 3), lien vers l'écriture.
		const avert = await r.findByTestId('pp-accept-warning');
		expect(avert.textContent).toContain('Ligne 2');
		expect(avert.querySelector('a')?.getAttribute('href')).toBe('/journal-entries/77');
		// La relecture qui suit l'acceptation remet les choix à zéro.
		await waitFor(() => expect(p.api.getReview).toHaveBeenCalledTimes(2));
		await waitFor(() =>
			expect(r.getByTestId('provider-vat-1-line').textContent).toContain('dont TVA 8.10 CHF'),
		);
		expect(getVatSettingsMock).toHaveBeenCalledTimes(2);
	});
});
