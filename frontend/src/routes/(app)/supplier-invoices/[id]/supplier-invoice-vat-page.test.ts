/**
 * Story 85-7b (AC-11, AC-12, AC-13, AC-14, AC-19) — la fiche d'une facture fournisseur codée :
 *
 * - par ligne : code (`VatCodeLabel`), taux à la forme de la locale, net, TVA, brut **lus au
 *   serveur** ; part non déductible et impôt sur les acquisitions par leur `data-testid` ;
 * - les trois totaux `supplier-total-*` ; la convention ; le numéro TVA du fournisseur ;
 * - les avertissements retenus par le formulaire, montrés en bandeau ;
 * - le dialogue de validation resté ouvert sur `VAT_CODE_REQUIRED` (lignes listées, *Modifier la
 *   facture*) et sur `VAT_RATE_NOT_VALID_AT_DATE` (par valeur décimale) ; fermé sur
 *   `VAT_PERIOD_FILED` (message au bandeau).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { SupplierInvoiceResponse } from '$lib/features/supplier-invoices/supplier-invoices.types';

const gotoMock = vi.fn();
vi.mock('$app/navigation', () => ({ goto: (u: string) => gotoMock(u) }));
vi.mock('$app/state', () => ({
	page: { params: { id: '9' }, url: new URL('http://localhost/supplier-invoices/9') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn(),
	notifyInfo: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));
const getMock = vi.fn();
const validateMock = vi.fn();
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	getSupplierInvoice: (id: number) => getMock(id),
	paySupplierInvoice: vi.fn(),
	cancelSupplierInvoice: vi.fn(),
	cancelSupplierInvoiceSettlement: vi.fn(),
	validateSupplierInvoice: (id: number, v: number) => validateMock(id, v),
	unvalidateSupplierInvoice: vi.fn(),
	deleteSupplierInvoice: vi.fn(),
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({ listBankAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
// #1649 : le lien du compte de charge lit les exercices.
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: vi.fn(async () => []) }));
vi.mock('$lib/features/imported-supplier-invoices/imported-supplier-invoices.api', () => ({
	downloadSupplierInvoiceSourceDocument: vi.fn(),
	fetchSupplierInvoiceSourceDocument: vi.fn(),
	attachSourceDocument: vi.fn(),
	detachSourceDocument: vi.fn(),
	listImported: vi.fn(async () => []),
	fetchImportedSourceDocument: vi.fn(),
}));
const EFFECTIVE = { subject: true, reason: null, registration: null, setting: { method: 'effective', consideration: 'agreed', pricesIncludeVat: true } };
const getVatStatusMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (d: string) => getVatStatusMock(d),
}));
const listVatCodesMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (d?: string) => listVatCodesMock(d),
	proposeVatCode: vi.fn(),
}));

import Page from './+page.svelte';
import { aLaDate, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import { clePiece, retenir } from '$lib/features/invoices/invoice-warnings.svelte';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');
const IPI = par(JEU, 'IPI');
const APSETRM = par(JEU, 'APSETRM');

function inv(partial: Partial<SupplierInvoiceResponse> = {}): SupplierInvoiceResponse {
	return {
		id: 9,
		contactId: 1,
		supplierInvoiceNumber: 'FF-9',
		internalNumber: null,
		status: 'draft',
		invoiceDate: '2026-06-15',
		dueDate: null,
		totalAmount: '1108.10',
		creditorIban: null,
		creditorQrIban: null,
		paymentReference: null,
		expectedPaymentAmount: null,
		projectId: null,
		purchaseJournalEntryId: null,
		settlementType: null,
		settlementBankAccountId: null,
		settlementAccountId: null,
		settlementJournalEntryId: null,
		paidAt: null,
		version: 3,
		createdAt: '2026-06-15T00:00:00',
		pricesIncludeVat: true,
		supplierVatNumber: 'CHE109322551',
		lines: [
			{
				position: 0,
				description: 'Fournitures',
				quantity: '1.0000',
				unitPrice: '108.1000',
				vatRate: '8.1',
				lineTotal: '108.10',
				expenseAccountId: 40,
				vatCodeId: IPI.id,
				vatAmount: null,
				declaredBaseAmount: null,
				lineNet: '100.00',
				lineVat: '8.10',
				lineGross: '108.10',
				deductibleVat: '4.05',
				nonDeductibleVat: '4.05',
				acquisitionTax: '0.00',
			},
			{
				position: 1,
				description: 'Service étranger',
				quantity: '1.0000',
				unitPrice: '1000.0000',
				vatRate: '0.00',
				lineTotal: '1000.00',
				expenseAccountId: 40,
				vatCodeId: APSETRM.id,
				vatAmount: null,
				declaredBaseAmount: null,
				lineNet: '1000.00',
				lineVat: '0.00',
				lineGross: '1000.00',
				deductibleVat: '81.00',
				nonDeductibleVat: '0.00',
				acquisitionTax: '81.00',
			},
		],
		settlementCancellable: false,
		settlementCancelBlockedBy: 'SUPPLIER_INVOICE_NOT_PAID',
		settlementCancelBlockedLabel: null,
		lastConfirmedBatch: null,
		heldByConfirmedBatchId: null,
		openPaymentBatch: null,
		cancellable: false,
		cancelBlockedBy: 'SUPPLIER_INVOICE_DRAFT',
		cancelBlockedLabel: null,
		sourceDocument: null,
		...partial,
	};
}

beforeEach(() => {
	getVatStatusMock.mockResolvedValue(EFFECTIVE);
	listVatCodesMock.mockResolvedValue(JEU);
	getMock.mockResolvedValue(inv());
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

async function rendu() {
	const v = render(Page);
	await v.findByTestId('supplier-invoice-status');
	await waitFor(() => expect(v.queryAllByTestId('supplier-invoice-detail-line-vat-code').length).toBe(2));
	return v;
}

describe('fiche codée — lignes et totaux (AC-11, AC-13)', () => {
	it('code, taux « 8,1 % », net, TVA et brut lus au serveur ; convention et numéro TVA', async () => {
		const v = await rendu();
		const codes = v.getAllByTestId('supplier-invoice-detail-line-vat-code').map((e) => e.textContent ?? '');
		expect(codes[0]).toContain('IPI');
		expect(codes[1]).toContain('APSETRM');
		expect(v.getAllByTestId('supplier-invoice-detail-line-rate')[0].textContent?.trim()).toBe('8,1 %');
		expect(v.getAllByTestId('supplier-invoice-detail-line-net')[0].textContent?.trim()).toBe('100.00');
		expect(v.getAllByTestId('supplier-invoice-detail-line-gross')[0].textContent?.trim()).toBe('108.10');
		expect(v.getByTestId('supplier-invoice-detail-prices').textContent).toContain('TTC');
		expect(v.getByTestId('supplier-invoice-detail-supplier-vat-number').textContent).toContain('CHE-109.322.551');
		// Les en-têtes « HT » et « Total HT » d'avant ne sont plus là.
		expect(v.getByTestId('supplier-invoice-detail-lines').textContent).not.toContain('Total HT');
	});

	it('part non déductible et impôt sur les acquisitions par leur `data-testid` ; les trois totaux', async () => {
		const v = await rendu();
		expect(v.getByTestId('supplier-line-non-deductible').textContent).toContain('4.05');
		expect(v.getByTestId('supplier-line-acquisition-tax').textContent).toContain('81.00');
		expect(v.getByTestId('supplier-total-deductible').textContent).toContain('85.05');
		expect(v.getByTestId('supplier-total-non-deductible').textContent).toContain('4.05');
		expect(v.getByTestId('supplier-total-acquisition-tax').textContent).toContain('81.00');
		expect(v.getByTestId('supplier-total-gross').textContent?.trim()).toBe('1’108.10');
	});

	it('les avertissements retenus par le formulaire s’affichent en bandeau', async () => {
		retenir(clePiece('supplier-invoice', 9), [{ code: 'VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX', line: 2 }]);
		const v = await rendu();
		expect(v.getByTestId('invoice-warnings').textContent).toContain('Ligne 2');
	});

	it('revue P1 M6 — un avertissement de groupe de la validation se dit par son groupe', async () => {
		retenir(clePiece('supplier-invoice', 9), [{ code: 'VAT_AMOUNT_DEVIATION', line: 4, group: 2, expected: '2.03', found: '0.00' }]);
		const v = await rendu();
		const texte = v.getByTestId('invoice-warnings').textContent ?? '';
		// Revue P2 L3 : groupe 2 = le 2e code de la pièce par identifiant (APSETRM puis IPI) → IPI.
		await waitFor(() => expect(v.getByTestId('invoice-warnings').textContent).toContain('code TVA'));
		expect(v.getByTestId('invoice-warnings').textContent).toContain(`(${IPI.code}`);
		expect(texte).not.toContain('Ligne 4');
	});

	it('revue P1 M5 — société non inscrite, aucune ligne codée : ni colonne *Code* ni parts déductible / non déductible', async () => {
		getVatStatusMock.mockResolvedValueOnce({ subject: false, reason: 'not_registered', registration: null, setting: null, date: '2026-06-15' });
		getMock.mockResolvedValue(
			inv({
				pricesIncludeVat: false,
				supplierVatNumber: undefined,
				lines: [{ ...inv().lines[0], vatCodeId: null, vatRate: '8.10', lineTotal: '100.00', unitPrice: '100.0000', deductibleVat: '8.10', nonDeductibleVat: '0.00' }],
			}),
		);
		const v = render(Page);
		await v.findByTestId('supplier-invoice-status');
		await waitFor(() => expect(v.getByTestId('supplier-total-vat').textContent).toContain('8.10'));
		expect(v.queryByTestId('supplier-total-deductible')).toBeNull();
		expect(v.queryByTestId('supplier-total-non-deductible')).toBeNull();
		expect(v.queryAllByTestId('supplier-invoice-detail-line-vat-code')).toHaveLength(0);
	});
});

describe('fiche codée — refus de validation (AC-14)', () => {
	async function valider(v: Awaited<ReturnType<typeof rendu>>) {
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await waitFor(() => expect(validateMock).toHaveBeenCalled());
	}

	it('`VAT_CODE_REQUIRED` : le dialogue reste ouvert, lignes listées, « Modifier la facture »', async () => {
		validateMock.mockRejectedValue({
			code: 'VAT_CODE_REQUIRED',
			status: 400,
			message: 'Un code TVA est exigé à cette date.',
			details: { lines: [{ position: 1, proposedVatCodeId: IPI.id, proposedSource: 'account' }] },
		});
		const v = await rendu();
		await valider(v);
		const liste = await v.findByTestId('supplier-invoice-validate-missing-codes');
		expect(liste.textContent).toContain('Ligne 1 — Fournitures : code proposé');
		expect(v.queryByTestId('supplier-invoice-validate-dialog')).not.toBeNull();
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-edit'));
		expect(gotoMock).toHaveBeenCalledWith('/supplier-invoices/9/edit');
	});

	it('`VAT_RATE_NOT_VALID_AT_DATE` : ligne à 8.1, détails ["8.10"] → listée (valeur décimale)', async () => {
		validateMock.mockRejectedValue({
			code: 'VAT_RATE_NOT_VALID_AT_DATE',
			status: 400,
			message: 'Taux hors vigueur.',
			details: { date: '2026-06-15', rates: ['8.10'], basis: 'documentDate' },
		});
		const v = await rendu();
		await valider(v);
		expect((await v.findByTestId('supplier-invoice-validate-rate-line-1')).textContent).toContain('8,1 %');
		expect(v.queryByTestId('supplier-invoice-validate-rate-line-2')).toBeNull();
	});

	it('`VAT_PERIOD_FILED` : le dialogue se ferme, le message va au bandeau', async () => {
		validateMock.mockRejectedValue({ code: 'VAT_PERIOD_FILED', status: 409, message: 'Période déposée.' });
		const v = await rendu();
		await valider(v);
		expect((await v.findByTestId('supplier-invoice-validate-error')).textContent).toContain('Période déposée.');
		await waitFor(() => expect(v.queryByTestId('supplier-invoice-validate-dialog')).toBeNull());
	});
});

// Story 86-4b (AC-7, mutation M6) — la fiche à une date en TDFN ou au taux forfaitaire convenus : les
// parts déductible et non déductible et l'impôt sur les acquisitions sont masqués, le brut se lit
// « Charge (brut) » ; le statut est lu à la date de la pièce. Reçu : comme l'effective.
describe('fiche en TDFN (Story 86-4b, AC-7)', () => {
	const statut = (method: string, consideration = 'agreed') => ({
		subject: true,
		reason: null,
		registration: null,
		setting: { method, consideration, pricesIncludeVat: true },
	});
	const MASQUES = [
		'supplier-line-non-deductible',
		'supplier-line-acquisition-tax',
		'supplier-total-deductible',
		'supplier-total-non-deductible',
		'supplier-total-acquisition-tax',
	];

	it.each([
		['TDFN', statut('net_tax_rate')],
		['taux forfaitaire', statut('flat_rate')],
	])('%s : inventaire absent, « Charge (brut) », brut et lignes inchangés', async (_n, st) => {
		getVatStatusMock.mockResolvedValue(st);
		const v = await rendu();
		await waitFor(() => expect(v.getByTestId('supplier-invoice-detail-lines').textContent).toContain('Charge (brut)'));
		for (const id of MASQUES) expect(v.queryByTestId(id), id).toBeNull();
		expect(v.getByTestId('supplier-total-gross').textContent?.trim()).toBe('1’108.10');
		expect(v.getAllByTestId('supplier-invoice-detail-line-gross')[0].textContent?.trim()).toBe('108.10');
		expect(v.getByTestId('supplier-total-net')).not.toBeNull();
		expect(v.getByTestId('supplier-total-vat')).not.toBeNull();
	});

	it('reçu : comme l’effective, chaque élément présent', async () => {
		getVatStatusMock.mockResolvedValue(statut('net_tax_rate', 'received'));
		const v = await rendu();
		for (const id of MASQUES) expect(v.getByTestId(id), id).not.toBeNull();
		expect(v.getByTestId('supplier-invoice-detail-lines').textContent).not.toContain('Charge (brut)');
	});
});

// Story 87-1b — la fiche d'une facture fournisseur d'une année en reçu : la mention (site 5), au
// statut lu par le `VatEntry` de la fiche, et les liens de remède d'un refus de compte différé (V3).
describe('fiche en contre-prestations reçues (87-1b)', () => {
	async function enRecu(method: 'effective' | 'net_tax_rate' = 'effective') {
		getVatStatusMock.mockResolvedValue({
			date: '2026-06-15',
			subject: true,
			reason: null,
			registration: null,
			setting: { method, consideration: 'received', pricesIncludeVat: true } as never,
		});
		return getVatStatusMock;
	}

	it('site 5 : la mention « impôt préalable déduit au paiement », sans requête de plus', async () => {
		const lecture = await enRecu();
		const v = await rendu();
		const m = await v.findByTestId('vat-received-notice');
		expect(m.dataset.piece).toBe('purchase');
		expect(m.textContent).toContain('impôt préalable déduit au paiement');
		expect(m.textContent).not.toContain('TVA due');
		expect(lecture).toHaveBeenCalledTimes(1);
	});

	it('site 5 : en TDFN, aucun impôt préalable : pas de mention', async () => {
		await enRecu('net_tax_rate');
		const v = await rendu();
		await new Promise((r) => setTimeout(r, 0));
		expect(v.queryByTestId('vat-received-notice')).toBeNull();
	});

	it('V3 : un refus MISSING ferme le dialogue, le message et les liens sous le bouton', async () => {
		await enRecu();
		validateMock.mockRejectedValue({
			code: 'VAT_DEFERRED_ACCOUNT_MISSING',
			status: 400,
			message: 'Aucun compte ne porte le rôle « Impôt préalable sur dettes ouvertes ».',
			details: { accountRole: 'VatRecoverableDeferred' },
		});
		const v = await rendu();
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		expect((await v.findByTestId('supplier-invoice-validate-error')).textContent).toContain('Aucun compte');
		expect(v.getByTestId('vat-deferred-refusal-chart').getAttribute('href')).toBe('/accounts');
		// Comptable : pas de lien vers les réglages.
		expect(v.queryByTestId('vat-deferred-refusal-settings')).toBeNull();
		await waitFor(() => expect(v.queryByTestId('supplier-invoice-validate-dialog')).toBeNull());
	});

	it('V3 : un autre refus, aucun lien', async () => {
		validateMock.mockRejectedValue({ code: 'DESIGNATED_ACCOUNT_WRONG_TYPE', status: 400, message: 'Compte désigné de mauvais type.' });
		const v = await rendu();
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await v.findByTestId('supplier-invoice-validate-error');
		expect(v.queryByTestId('vat-deferred-refusal-links')).toBeNull();
	});
});
