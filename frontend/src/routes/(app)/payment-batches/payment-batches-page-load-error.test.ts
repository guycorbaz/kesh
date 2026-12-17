/**
 * Story 105-4 (#2130) : la page des lots de paiement dont une des trois lectures du montage (la liste, les
 * factures à payer, les comptes sources) échoue affiche un avis d'erreur avec *Réessayer*, jamais « Aucun lot
 * de paiement. » ni un formulaire « Aucune facture fournisseur validée à payer. ».
 * Le mock d'`i18nMsg` rend le **repli français**. Chaque test nomme la mutation de la fiche qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
const listBatchesMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/payment-batches/payment-batches.api', () => ({
	createPaymentBatch: vi.fn(),
	listPaymentBatches: (q: unknown) => listBatchesMock(q)
}));
const listInvoicesMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	listSupplierInvoices: (q: unknown) => listInvoicesMock(q)
}));
const listBanksMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: () => listBanksMock()
}));

import Page from './+page.svelte';

const lot = (id: number) => ({
	id,
	requestedExecutionDate: '2026-12-01',
	status: 'generated',
	totalAmount: '100.00',
	pain001FileState: null
});
const facture = (id: number) => ({
	id,
	status: 'open',
	invoiceNumber: `FF-${id}`,
	contactName: 'Fournisseur SA',
	totalAmount: '50.00',
	openPaymentBatchId: null
});
const compte = (id: number, over: Partial<BankAccountSummary> = {}): BankAccountSummary =>
	({
		id,
		bankName: `Banque ${id}`,
		description: null,
		iban: 'CH9300762011623852957',
		qrIban: null,
		accountKind: 'bank',
		cardLast4: null,
		provider: null,
		paypal: null,
		wise: null,
		stripe: null,
		isPrimary: id === 1,
		journalAccountId: 1020,
		version: 1,
		archived: false,
		closedOn: null,
		currentBalance: null,
		lastTransactionDate: null,
		statementClosingBalance: null,
		statementDate: null,
		ledgerBalanceAtStatement: null,
		statementGap: null,
		...over
	}) as BankAccountSummary;
const page = (items: unknown[]) => ({ items, total: items.length, offset: 0, limit: 100 });
const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const vide = () => nom('Aucun lot de paiement.');
const sansFacture = () => nom('Aucune facture fournisseur validée à payer.');
const settle = () => new Promise((r) => setTimeout(r, 30));
const reussites = () => {
	listBatchesMock.mockResolvedValue(page([lot(1)]));
	listInvoicesMock.mockResolvedValue(page([facture(11)]));
	listBanksMock.mockResolvedValue([compte(1)]);
};
const LECTURES = [
	['listPaymentBatches', listBatchesMock],
	['listSupplierInvoices', listInvoicesMock],
	['listBankAccounts', listBanksMock]
] as const;

beforeEach(() => {
	vi.clearAllMocks();
	reussites();
});
afterEach(() => cleanup());

describe('lots de paiement — erreur de chargement (105-4, #2130)', () => {
	for (const [nomLecture, mock] of LECTURES) {
		it(`AC1 : ${nomLecture} rejette : l’avis porte son message ; ni vide, ni tableau, ni bouton, ni formulaire (M2, M12, M16)`, async () => {
			mock.mockRejectedValue(apiError(`Panne de ${nomLecture}`));
			render(Page);
			await waitFor(() => expect(tid('payment-batches-load-error')).not.toBeNull());
			const avis = tid('payment-batches-load-error')!;
			expect(avis.getAttribute('role')).toBe('alert');
			expect(avis.textContent).toContain(`Panne de ${nomLecture}`);
			expect(tid('payment-batches-retry')).not.toBeNull();
			expect(vide()).toBe(false);
			expect(sansFacture()).toBe(false);
			expect(tid('payment-batches-table')).toBeNull();
			expect(tid('payment-batch-new')).toBeNull();
			expect(tid('payment-batch-form')).toBeNull();
		});
	}

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli (M11)', async () => {
		listBanksMock.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('payment-batches-load-error')).not.toBeNull());
		const repli =
			"Les lots de paiement et les données du formulaire n'ont pas pu être chargés.";
		expect(tid('payment-batches-load-error')!.textContent).toContain(repli);
		expect(tid('payment-batches-load-error')!.textContent).not.toContain('boom');
		cleanup();
		listBanksMock.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('payment-batches-load-error')).not.toBeNull());
		expect(tid('payment-batches-load-error')!.textContent).toContain(repli);
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit les trois lectures UNE fois chacune ; bouton et formulaire reviennent ; comptes filtrés (M1, M16)', async () => {
		listBanksMock.mockRejectedValueOnce(apiError('Panne'));
		listBanksMock.mockResolvedValue([
			compte(1),
			compte(2, { provider: 'paypal', bankName: 'PayPal Pro' })
		]);
		render(Page);
		await waitFor(() => expect(tid('payment-batches-load-error')).not.toBeNull());
		expect(listBatchesMock).toHaveBeenCalledTimes(1);
		expect(listInvoicesMock).toHaveBeenCalledTimes(1);
		await fireEvent.click(tid('payment-batches-retry')!);
		await waitFor(() => expect(tid('payment-batch-new')).not.toBeNull());
		expect(listBatchesMock).toHaveBeenCalledTimes(2);
		expect(listInvoicesMock).toHaveBeenCalledTimes(2);
		expect(listBanksMock).toHaveBeenCalledTimes(2);
		// 106-4 (fusion dans release/2026-12-18) : la liste se lit par pages de 50, à la page affichée.
		expect(listBatchesMock).toHaveBeenLastCalledWith({ limit: 50, offset: 0 });
		expect(listInvoicesMock).toHaveBeenLastCalledWith({ limit: 200, offset: 0, status: ['open'] });
		expect(tid('payment-batches-load-error')).toBeNull();
		expect(tid('payment-batches-table')).not.toBeNull();
		await fireEvent.click(tid('payment-batch-new')!);
		const form = tid('payment-batch-form')!;
		const options = [...form.querySelectorAll('select option')].map((o) => o.textContent ?? '');
		expect(options.some((o) => o.includes('Banque 1'))).toBe(true);
		expect(options.some((o) => o.includes('PayPal'))).toBe(false);
		expect(form.textContent).toContain('#11');
	});

	it('AC4 : Réessayer n’apparaît qu’après la fin des trois lectures ; rien de la tentative 1 n’est visible (M21)', async () => {
		const liste1 = deferred<ReturnType<typeof page>>();
		listBatchesMock.mockReset();
		listBatchesMock.mockReturnValueOnce(liste1.promise);
		listInvoicesMock.mockReset();
		listInvoicesMock.mockResolvedValueOnce(page([facture(11)]));
		listBanksMock.mockReset();
		listBanksMock.mockRejectedValueOnce(apiError('Panne rapide'));
		render(Page);
		await settle();
		// Une lecture a déjà échoué, la liste est encore en vol : « Chargement… » seul.
		expect(nom('Chargement…')).toBe(true);
		expect(tid('payment-batches-retry')).toBeNull();
		expect(tid('payment-batches-load-error')).toBeNull();
		liste1.resolve(page([lot(1)]));
		await waitFor(() => expect(tid('payment-batches-load-error')).not.toBeNull());
		expect(tid('payment-batches-retry')).not.toBeNull();
		expect(nom('#1')).toBe(false);
		expect(nom('#11')).toBe(false);
		expect(tid('payment-batch-new')).toBeNull();
		expect(tid('payment-batch-form')).toBeNull();
		// Tentative 2, aux données distinctes.
		const liste2 = deferred<ReturnType<typeof page>>();
		listBatchesMock.mockReturnValueOnce(liste2.promise);
		listInvoicesMock.mockResolvedValueOnce(page([facture(22)]));
		listBanksMock.mockResolvedValueOnce([compte(7)]);
		await fireEvent.click(tid('payment-batches-retry')!);
		await waitFor(() => expect(tid('payment-batches-load-error')).toBeNull());
		// M19 : « Chargement… » seul, ni vide ni formulaire.
		expect(nom('Chargement…')).toBe(true);
		expect(vide()).toBe(false);
		expect(sansFacture()).toBe(false);
		expect(tid('payment-batch-new')).toBeNull();
		expect(tid('payment-batch-form')).toBeNull();
		liste2.resolve(page([lot(2)]));
		await waitFor(() => expect(tid('payment-batches-table')).not.toBeNull());
		expect(nom('#2')).toBe(true);
		expect(nom('#1')).toBe(false);
		await fireEvent.click(tid('payment-batch-new')!);
		expect(tid('payment-batch-form')!.textContent).toContain('#22');
		expect(tid('payment-batch-form')!.textContent).toContain('Banque 7');
	});

	it('AC5 : une réponse sans lot reste « Aucun lot de paiement. » ; bouton présent', async () => {
		listBatchesMock.mockResolvedValue(page([]));
		render(Page);
		await waitFor(() => expect(vide()).toBe(true));
		expect(tid('payment-batches-load-error')).toBeNull();
		expect(tid('payment-batch-new')).not.toBeNull();
	});

	it('AC4 : à l’ouverture, ni bouton ni « Aucun lot de paiement. » avant la fin des lectures', async () => {
		listBatchesMock.mockReturnValue(new Promise(() => {}));
		render(Page);
		await settle();
		expect(tid('payment-batch-new')).toBeNull();
		expect(vide()).toBe(false);
		expect(nom('Chargement…')).toBe(true);
	});
});
