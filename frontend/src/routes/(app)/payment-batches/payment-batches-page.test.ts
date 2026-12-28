// Story 26-2b (#622, AC9, site D4) — le sélecteur du compte bancaire source d'un
// lot de virements nomme le compte avec sa description.
//
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { goto } from '$app/navigation';
import type { BankAccountSummary } from '$lib/features/bank-accounts/bank-accounts.api';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/payment-batches') } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Story 96-9 (#1879) : le repli s'interpole (`{ $batch }`), comme le vrai `i18nMsg`.
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));
// Story 73-1b (#1356) : `vi.fn` pour compter la relecture de la liste et l'envoi.
const createPaymentBatchMock = vi.fn();
const listPaymentBatchesMock = vi.fn();
vi.mock('$lib/features/payment-batches/payment-batches.api', () => ({
	createPaymentBatch: (b: unknown) => createPaymentBatchMock(b),
	listPaymentBatches: (q: unknown) => listPaymentBatchesMock(q),
}));
const listSupplierInvoicesMock = vi.fn();
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	listSupplierInvoices: (q: unknown) => listSupplierInvoicesMock(q),
}));
const listBankAccountsMock = vi.fn<() => Promise<BankAccountSummary[]>>();
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: () => listBankAccountsMock(),
}));

import Page from './+page.svelte';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

// Story v0174-correctifs-3 (#889, AC-3.6, site 11) — à 00 h 30 le 5 novembre à Zurich, la
// date d'exécution proposée est le 5, non la veille (UTC).
describe('page des lots de virements — date d’exécution locale (#889)', () => {
	pinClock();
	beforeEach(() => {
		vi.clearAllMocks();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listBankAccountsMock.mockResolvedValue([]);
		listSupplierInvoicesMock.mockResolvedValue({ items: [], total: 0 });
	});
	it('la date d’exécution par défaut est le 5 novembre', async () => {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		expect((form.querySelector('input[type="date"]') as HTMLInputElement).value).toBe(
			'2026-11-05',
		);
	});
});

function compte(id: number, description: string | null): BankAccountSummary {
	return {
		id,
		bankName: 'UBS',
		description,
		iban: `CH93007620116238529${50 + id}`,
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
	};
}

describe('page des lots de virements — compte source (Story 26-2b, D4)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel'), compte(2, null)]);
		listSupplierInvoicesMock.mockResolvedValue({ items: [], total: 0 });
	});

	it('l’option nomme le compte décrit, et garde « banque — IBAN » sans description', async () => {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		const labels = Array.from(form.querySelectorAll('select option')).map(
			(o) => o.textContent?.trim() ?? '',
		);
		expect(labels).toContain(`UBS — Personnel — ${compte(1, null).iban}`);
		expect(labels).toContain(`UBS — ${compte(2, null).iban}`);
	});

	// Story 34-11a1 (#972, AC-5) — un compte sans IBAN ne débite pas un pain.001 : il
	// n'est pas proposé comme compte source.
	it('un compte sans IBAN n’est pas proposé', async () => {
		const carte: BankAccountSummary = {
			...compte(3, null),
			bankName: 'Visa',
			iban: null,
			accountKind: 'credit_card',
			cardLast4: '1234',
			isPrimary: false,
		};
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel'), carte]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		const labels = Array.from(form.querySelectorAll('select option')).map(
			(o) => o.textContent?.trim() ?? '',
		);
		expect(labels).toContain(`UBS — Personnel — ${compte(1, null).iban}`);
		expect(labels.some((l) => l.includes('Visa'))).toBe(false);
	});

	// Story 101-1 (#1843, AC-5) — le fichier désigne la banque par l'IID de l'IBAN : un
	// compte à IBAN étranger ou à QR-IBAN n'est pas proposé ; un IBAN suisse ou
	// liechtensteinois ordinaire l'est.
	it('un compte à IBAN étranger ou à QR-IBAN n’est pas proposé', async () => {
		const avecIban = (id: number, bankName: string, iban: string): BankAccountSummary => ({
			...compte(id, null),
			bankName,
			iban,
			isPrimary: false,
		});
		listBankAccountsMock.mockResolvedValue([
			avecIban(1, 'Banque CH', 'CH9300762011623852957'),
			avecIban(2, 'Banque LI', 'LI21088100002324013AA'),
			avecIban(3, 'Banque DE', 'DE89370400440532013000'),
			avecIban(4, 'Banque QR', 'CH4431999123000889012'),
		]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		const labels = Array.from(form.querySelectorAll('select option')).map(
			(o) => o.textContent?.trim() ?? '',
		);
		expect(labels.some((l) => l.includes('Banque CH'))).toBe(true);
		expect(labels.some((l) => l.includes('Banque LI'))).toBe(true);
		expect(labels.some((l) => l.includes('Banque DE'))).toBe(false);
		expect(labels.some((l) => l.includes('Banque QR'))).toBe(false);
	});

	// Story 38-11d (AC-1) — un compte PayPal, même porteur d'un IBAN, n'est pas proposé : le
	// serveur refuse le lot (409 BANK_ACCOUNT_IS_PROVIDER, 38-11b).
	it('un compte de prestataire n’est pas proposé, même avec un IBAN', async () => {
		const paypal: BankAccountSummary = {
			...compte(4, null),
			bankName: 'PayPal',
			provider: 'paypal',
			paypal: { account: 'PayPal www', feeAccountId: null },
		};
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel'), paypal]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		const labels = Array.from(form.querySelectorAll('select option')).map(
			(o) => o.textContent?.trim() ?? '',
		);
		expect(labels).toContain(`UBS — Personnel — ${compte(1, null).iban}`);
		expect(labels.some((l) => l.includes('PayPal'))).toBe(false);
	});

	// Story 40-7d (AC-1) — de même un compte Stripe, même avec un IBAN.
	it('un compte Stripe n’est pas proposé, même avec un IBAN', async () => {
		const stripe: BankAccountSummary = {
			...compte(4, null),
			bankName: 'Stripe',
			provider: 'stripe',
			stripe: { account: 'Stripe boutique', feeAccountId: null, payoutBankAccountId: null },
		};
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel'), stripe]);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		const labels = Array.from(form.querySelectorAll('select option')).map(
			(o) => o.textContent?.trim() ?? '',
		);
		expect(labels).toContain(`UBS — Personnel — ${compte(1, null).iban}`);
		expect(labels.some((l) => l.includes('Stripe'))).toBe(false);
	});
});

// Story v017-4b (#849, AC-27) — l'écran des lots ne propose jamais un brouillon : il
// demande au serveur les seules factures validées (`status=open`, AC-15), et garde le
// filtre client en défense.
describe('page des lots de virements — factures proposées (Story v017-4b, AC-27)', () => {
	function facture(id: number, status: 'draft' | 'open' | 'paid' | 'cancelled') {
		return {
			id,
			contactId: 1,
			contactName: `Fournisseur ${id}`,
			supplierInvoiceNumber: `FF-${id}`,
			status,
			invoiceDate: '2026-05-10',
			dueDate: null,
			totalAmount: '100.00',
			openPaymentBatchId: null,
		};
	}

	beforeEach(() => {
		vi.clearAllMocks();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel')]);
	});

	it('demande les factures validées au serveur (M30)', async () => {
		listSupplierInvoicesMock.mockResolvedValue({ items: [], total: 0 });
		render(Page);
		await vi.waitFor(() => expect(listSupplierInvoicesMock).toHaveBeenCalled());
		// #888 (0.17.4) : la première page porte désormais son `offset`.
		expect(listSupplierInvoicesMock.mock.calls[0][0]).toEqual({
			limit: 200,
			offset: 0,
			status: ['open'],
		});
	});

	it('un brouillon rendu malgré tout n’est jamais proposé (défense)', async () => {
		listSupplierInvoicesMock.mockResolvedValue({
			items: [facture(1, 'draft'), facture(2, 'open')],
			total: 2,
		});
		const { findByTestId, findAllByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const boxes = await findAllByTestId('payment-batch-invoice-checkbox');
		expect(boxes).toHaveLength(1);
		const form = await findByTestId('payment-batch-form');
		expect(form.textContent).toContain('Fournisseur 2');
		expect(form.textContent).not.toContain('Fournisseur 1');
	});
});

// Story v0174-correctifs-3 (#888, AC-3.1 à 3.3) — le formulaire d'un lot propose TOUTES
// les factures validées : l'écran lit les pages de 200 jusqu'à `total`, s'arrête sur une
// page vide, et déduplique par `id` (une facture validée entre deux pages décale l'offset).
describe('page des lots de virements — toutes les factures validées (#888)', () => {
	function facture(id: number) {
		return {
			id,
			contactId: 1,
			contactName: `Fournisseur ${id}`,
			supplierInvoiceNumber: `FF-${id}`,
			status: 'open' as const,
			invoiceDate: '2026-05-10',
			dueDate: null,
			totalAmount: '100.00',
			openPaymentBatchId: null,
		};
	}
	function range(from: number, count: number) {
		return Array.from({ length: count }, (_, i) => facture(from + i));
	}
	function pages(total: number, ...items: ReturnType<typeof facture>[][]) {
		for (const page of items) {
			listSupplierInvoicesMock.mockResolvedValueOnce({ items: page, total, offset: 0, limit: 200 });
		}
	}
	async function boxesOnForm() {
		const { findByTestId, findAllByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		return findAllByTestId('payment-batch-invoice-checkbox');
	}

	beforeEach(() => {
		vi.clearAllMocks();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listSupplierInvoicesMock.mockReset();
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel')]);
	});

	it('AC-3.1 — 450 factures en trois pages : trois appels, 450 cases', async () => {
		pages(450, range(1, 200), range(201, 200), range(401, 50));
		const boxes = await boxesOnForm();
		expect(boxes).toHaveLength(450);
		expect(listSupplierInvoicesMock.mock.calls.map((c) => c[0])).toEqual([
			{ limit: 200, offset: 0, status: ['open'] },
			{ limit: 200, offset: 200, status: ['open'] },
			{ limit: 200, offset: 400, status: ['open'] },
		]);
	});

	it('AC-3.2 — une page vide arrête la lecture (pas de boucle)', async () => {
		pages(450, range(1, 200), []);
		const boxes = await boxesOnForm();
		expect(boxes).toHaveLength(200);
		expect(listSupplierInvoicesMock).toHaveBeenCalledTimes(2);
	});

	it('AC-3.2 bis — une page qui recouvre la précédente : aucune case en double', async () => {
		pages(450, range(1, 200), range(191, 200), range(391, 50));
		const boxes = await boxesOnForm();
		expect(boxes).toHaveLength(440);
	});

	it('AC-3.3 — aucune facture : un appel, le message d’absence', async () => {
		pages(0, []);
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = await findByTestId('payment-batch-form');
		expect(form.textContent).toContain('Aucune facture fournisseur validée à payer.');
		expect(listSupplierInvoicesMock).toHaveBeenCalledTimes(1);
	});
});

// Story 73-1b (#1356, AC6, AC7, AC7bis) — l'envoi d'un lot ne part qu'une fois, et une
// réponse perdue fige l'écran : liste relue, avis, aucun renvoi avant « J'ai vérifié… ».
describe('page des lots de virements — réponse perdue (Story 73-1b, #1356)', () => {
	function facture(id: number) {
		return {
			id,
			contactId: 1,
			contactName: `Fournisseur ${id}`,
			supplierInvoiceNumber: `FF-${id}`,
			status: 'open' as const,
			invoiceDate: '2026-05-10',
			dueDate: null,
			totalAmount: '100.00',
			openPaymentBatchId: null,
		};
	}
	const RESULT = { batch: { id: 9 }, failed: [] };

	beforeEach(() => {
		vi.clearAllMocks();
		createPaymentBatchMock.mockReset();
		listPaymentBatchesMock.mockReset();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listSupplierInvoicesMock.mockReset();
		listSupplierInvoicesMock.mockResolvedValue({ items: [facture(1), facture(2)], total: 2 });
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel')]);
	});

	/** Ouvre le formulaire, choisit le compte, la date et la facture 1. */
	async function remplir() {
		const utils = render(Page);
		await fireEvent.click(await utils.findByTestId('payment-batch-new'));
		const form = await utils.findByTestId('payment-batch-form');
		const [box] = await utils.findAllByTestId('payment-batch-invoice-checkbox');
		const select = form.querySelector('select') as HTMLSelectElement;
		const date = form.querySelector('input[type="date"]') as HTMLInputElement;
		await fireEvent.change(select, { target: { value: '1' } });
		await fireEvent.input(date, { target: { value: '2026-06-30' } });
		await fireEvent.click(box);
		return { ...utils, form, box: box as HTMLInputElement, select, date };
	}
	const soumettre = (form: HTMLElement) =>
		form.dispatchEvent(new Event('submit', { cancelable: true, bubbles: true }));
	const perdue = { code: 'NETWORK_ERROR', status: 0, message: 'réseau' };

	it('AC6 — deux soumissions dans le même tour : une seule requête', async () => {
		createPaymentBatchMock.mockReturnValue(new Promise(() => {}));
		const { form } = await remplir();
		soumettre(form);
		soumettre(form);
		expect(createPaymentBatchMock).toHaveBeenCalledTimes(1);
	});

	it('AC7 — issue inconnue : figé, liste relue, avis, aucun renvoi ; la reprise garde la saisie', async () => {
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		const { form, box, select, date, findByTestId, queryByTestId } = await remplir();
		const lecturesAvant = listPaymentBatchesMock.mock.calls.length;
		soumettre(form);
		const avis = await findByTestId('payment-batch-unknown-outcome');
		expect(avis.textContent).toContain('Le lot a peut-être été créé');
		await vi.waitFor(() =>
			expect(listPaymentBatchesMock.mock.calls.length).toBe(lecturesAvant + 1),
		);
		expect((form.querySelector('fieldset') as HTMLFieldSetElement).disabled).toBe(true);
		// L'avis et la reprise sont HORS du fieldset (un fieldset désactivé rendrait la reprise inerte).
		expect(form.querySelector('fieldset')?.contains(avis)).toBe(false);
		// Aucun renvoi tant que la reprise n'est pas cliquée.
		soumettre(form);
		expect(createPaymentBatchMock).toHaveBeenCalledTimes(1);

		const reprise = await findByTestId('payment-batch-resume-entry');
		expect((reprise as HTMLButtonElement).disabled).toBe(false);
		await fireEvent.click(reprise);
		expect(queryByTestId('payment-batch-unknown-outcome')).toBeNull();
		expect(createPaymentBatchMock).toHaveBeenCalledTimes(1);
		expect(box.checked).toBe(true);
		expect(select.value).toBe('1');
		expect(date.value).toBe('2026-06-30');
		expect((form.querySelector('fieldset') as HTMLFieldSetElement).disabled).toBe(false);
	});

	it('refus 4xx lisible : erreur ordinaire, formulaire modifiable', async () => {
		createPaymentBatchMock.mockRejectedValueOnce({ code: 'VALIDATION', status: 400, message: 'refusé' });
		const { form, findByTestId, queryByTestId } = await remplir();
		soumettre(form);
		expect((await findByTestId('payment-batch-form-error')).textContent).toContain('refusé');
		expect(queryByTestId('payment-batch-unknown-outcome')).toBeNull();
		expect((form.querySelector('fieldset') as HTMLFieldSetElement).disabled).toBe(false);
		expect((await findByTestId('payment-batch-submit') as HTMLButtonElement).disabled).toBe(false);
	});

	// Story 101-1 (#1843, AC-5) — liste périmée : le serveur refuse le compte (409) ; son
	// message s'affiche, le formulaire reste modifiable.
	it('409 PAYMENT_BATCH_ACCOUNT_NOT_SWISS : le message du serveur s’affiche, formulaire modifiable', async () => {
		createPaymentBatchMock.mockRejectedValueOnce({
			code: 'PAYMENT_BATCH_ACCOUNT_NOT_SWISS',
			status: 409,
			message: 'Ce compte n’a pas d’IBAN suisse ou liechtensteinois',
		});
		const { form, findByTestId, queryByTestId } = await remplir();
		soumettre(form);
		expect((await findByTestId('payment-batch-form-error')).textContent).toContain(
			'Ce compte n’a pas d’IBAN suisse ou liechtensteinois',
		);
		expect(queryByTestId('payment-batch-unknown-outcome')).toBeNull();
		expect((form.querySelector('fieldset') as HTMLFieldSetElement).disabled).toBe(false);
	});

	it('AC7 (106-6) — un 422 en clair : message affiché, saisie gardée, formulaire modifiable', async () => {
		const texte = 'Une valeur saisie est refusée (test)';
		createPaymentBatchMock.mockRejectedValueOnce({ code: 'UNKNOWN_ERROR', status: 422, message: texte });
		const { form, date, findByTestId } = await remplir();
		soumettre(form);
		const err = await findByTestId('payment-batch-form-error');
		expect(err.textContent).toContain(texte);
		expect(err.textContent).not.toContain('Erreur serveur (422)');
		expect(date.value).toBe('2026-06-30');
		expect((form.querySelector('fieldset') as HTMLFieldSetElement).disabled).toBe(false);
	});

	it('AC7bis — lot créé, relecture en échec : pas figé, résultat affiché', async () => {
		createPaymentBatchMock.mockResolvedValueOnce(RESULT);
		const { form, findByTestId, queryByTestId } = await remplir();
		listPaymentBatchesMock.mockRejectedValueOnce({ code: 'INTERNAL', status: 500, message: 'panne' });
		soumettre(form);
		await findByTestId('payment-batch-result');
		await vi.waitFor(() => expect(createPaymentBatchMock).toHaveBeenCalledTimes(1));
		await new Promise((r) => setTimeout(r, 0));
		expect(queryByTestId('payment-batch-unknown-outcome')).toBeNull();
		expect((form.querySelector('fieldset') as HTMLFieldSetElement).disabled).toBe(false);
	});

	it('figé, relecture en échec : avis gardé, aucun rejet non géré', async () => {
		createPaymentBatchMock.mockRejectedValueOnce(perdue);
		const { form, findByTestId } = await remplir();
		listPaymentBatchesMock.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: 'réseau' });
		soumettre(form);
		await findByTestId('payment-batch-unknown-outcome');
		await new Promise((r) => setTimeout(r, 0));
		expect(await findByTestId('payment-batch-unknown-outcome')).toBeTruthy();
		expect(await findByTestId('payment-batch-resume-entry')).toBeTruthy();
	});
});

// #2297 — un nom de fournisseur trop long : aucun lot, le fournisseur nommé, la sélection gardée.
describe('page des lots de virements — nom de fournisseur trop long (#2297)', () => {
	function facture(id: number) {
		return {
			id,
			contactId: id,
			contactName: `Fournisseur ${id}`,
			supplierInvoiceNumber: `FF-${id}`,
			status: 'open' as const,
			invoiceDate: '2026-05-10',
			dueDate: null,
			totalAmount: '100.00',
			openPaymentBatchId: null,
		};
	}
	const refusNom = {
		supplierInvoiceId: 2,
		errorCode: 'SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG',
		details: { contactId: 2, contactName: 'Nom long', length: 83, maxLength: 70 },
	};

	beforeEach(() => {
		vi.clearAllMocks();
		createPaymentBatchMock.mockReset();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel')]);
		listSupplierInvoicesMock.mockReset();
		listSupplierInvoicesMock.mockResolvedValue({ items: [facture(1), facture(2)], total: 2 });
	});

	async function envoyer(reponse: unknown) {
		createPaymentBatchMock.mockResolvedValueOnce(reponse);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-new'));
		await fireEvent.change(await r.findByTestId('payment-batch-bank-select'), {
			target: { value: (r.getByTestId('payment-batch-bank-select') as HTMLSelectElement).options[1].value },
		});
		for (const b of r.getAllByTestId('payment-batch-invoice-checkbox')) await fireEvent.click(b);
		await fireEvent.submit(r.getByTestId('payment-batch-form'));
		await r.findByTestId('payment-batch-result');
		await vi.waitFor(() =>
			expect((r.getByTestId('payment-batch-submit') as HTMLButtonElement).disabled).toBe(false),
		);
		return r;
	}
	const coches = (r: { getAllByTestId: (id: string) => HTMLElement[] }) =>
		r
			.getAllByTestId('payment-batch-invoice-checkbox')
			.map((b) => (b as HTMLInputElement).checked);

	it('dit qu’aucun lot n’est créé, nomme le fournisseur et garde la sélection', async () => {
		const r = await envoyer({ batch: null, failed: [refusNom] });
		const texte = r.getByTestId('payment-batch-result').textContent ?? '';
		expect(texte).toContain("Aucun lot n'a été créé.");
		expect(texte).toContain('« Nom long »');
		expect(texte).not.toContain('Factures non incluses');
		expect(coches(r)).toEqual([true, true]);
	});

	it('le refus s’annonce', async () => {
		const r = await envoyer({ batch: null, failed: [refusNom] });
		expect(r.getByRole('alert').textContent).toContain('« Nom long »');
	});

	it('une facture payée ou prise par un autre lot entre-temps quitte la sélection gardée', async () => {
		listSupplierInvoicesMock.mockReset();
		listSupplierInvoicesMock
			.mockResolvedValueOnce({ items: [facture(1), facture(2), facture(3)], total: 3 })
			.mockResolvedValue({ items: [facture(2), { ...facture(3), openPaymentBatchId: 5 }], total: 2 });
		const r = await envoyer({ batch: null, failed: [refusNom] });
		expect(coches(r)).toEqual([true, false]);
		createPaymentBatchMock.mockResolvedValueOnce({ batch: { id: 9 }, failed: [] });
		await fireEvent.submit(r.getByTestId('payment-batch-form'));
		await vi.waitFor(() => expect(createPaymentBatchMock).toHaveBeenCalledTimes(2));
		expect(createPaymentBatchMock.mock.calls[1][0].supplierInvoiceIds).toEqual([2]);
	});

	it('l’envoi suivant porte les mêmes factures, puis la sélection se vide', async () => {
		const r = await envoyer({ batch: null, failed: [refusNom] });
		createPaymentBatchMock.mockResolvedValueOnce({ batch: { id: 9 }, failed: [] });
		await fireEvent.submit(r.getByTestId('payment-batch-form'));
		await vi.waitFor(() => expect(coches(r)).toEqual([false, false]));
		expect(createPaymentBatchMock.mock.calls[1][0].supplierInvoiceIds).toEqual([1, 2]);
	});

	it('les autres refus s’affichent comme avant et vident la sélection', async () => {
		const r = await envoyer({
			batch: null,
			failed: [{ supplierInvoiceId: 1, errorCode: 'INVALID_IBAN', details: null }],
		});
		const texte = r.getByTestId('payment-batch-result').textContent ?? '';
		expect(texte).toContain('Factures non incluses');
		expect(texte).not.toContain('Aucun lot');
		expect(coches(r)).toEqual([false, false]);
	});
});

// Story 96-9 (#1879, AC 3 à 5) — une facture déjà dans un lot créé reste visible, sa case
// est inactive, et « Déjà dans le lot n° N » renvoie au lot.
describe('page des lots de virements — factures déjà dans un lot (Story 96-9, #1879)', () => {
	function facture(id: number, lot: number | null = null) {
		return {
			id,
			contactId: 1,
			contactName: `Fournisseur ${id}`,
			supplierInvoiceNumber: `FF-${id}`,
			status: 'open' as const,
			invoiceDate: '2026-05-10',
			dueDate: null,
			totalAmount: '100.00',
			openPaymentBatchId: lot,
		};
	}

	beforeEach(() => {
		vi.clearAllMocks();
		createPaymentBatchMock.mockReset();
		listPaymentBatchesMock.mockReset();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listSupplierInvoicesMock.mockReset();
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel')]);
	});

	async function ouvrir() {
		const utils = render(Page);
		await fireEvent.click(await utils.findByTestId('payment-batch-new'));
		const form = await utils.findByTestId('payment-batch-form');
		const boxes = (await utils.findAllByTestId(
			'payment-batch-invoice-checkbox',
		)) as HTMLInputElement[];
		return { ...utils, form, boxes };
	}

	it('case inactive, libellé « Déjà dans le lot n° 7 » et lien vers le lot', async () => {
		listSupplierInvoicesMock.mockResolvedValue({ items: [facture(1, 7), facture(2)], total: 2 });
		const { boxes, form } = await ouvrir();
		expect(boxes.map((b) => b.disabled)).toEqual([true, false]);
		const liens = Array.from(form.querySelectorAll('a'));
		expect(liens).toHaveLength(1);
		expect(liens[0].textContent?.trim()).toBe('Déjà dans le lot n° 7');
		expect(liens[0].getAttribute('href')).toBe('/payment-batches/7');
	});

	it('un clic sur la case grisée ne la sélectionne pas ; l’envoi ne porte pas la facture', async () => {
		listSupplierInvoicesMock.mockResolvedValue({ items: [facture(1, 7), facture(2)], total: 2 });
		createPaymentBatchMock.mockResolvedValue({ batch: { id: 9 }, failed: [] });
		const { boxes, form } = await ouvrir();
		// `click()` natif : sur une case inactive, il ne fait rien (un `fireEvent.click`
		// synthétique, lui, force le `checked` dans jsdom).
		boxes[0].click();
		expect(boxes[0].checked).toBe(false);
		await fireEvent.click(boxes[1]);
		await fireEvent.change(form.querySelector('select') as HTMLSelectElement, {
			target: { value: '1' },
		});
		form.dispatchEvent(new Event('submit', { cancelable: true, bubbles: true }));
		await vi.waitFor(() => expect(createPaymentBatchMock).toHaveBeenCalledTimes(1));
		expect(createPaymentBatchMock.mock.calls[0][0].supplierInvoiceIds).toEqual([2]);
	});

	it('une facture sans lot est inchangée : case active, aucun lien', async () => {
		listSupplierInvoicesMock.mockResolvedValue({ items: [facture(2)], total: 1 });
		const { boxes, form } = await ouvrir();
		expect(boxes[0].disabled).toBe(false);
		expect(form.querySelector('a')).toBeNull();
	});

	it('AC 4 — toutes dans un lot : la liste s’affiche, sans « Aucune facture »', async () => {
		listSupplierInvoicesMock.mockResolvedValue({ items: [facture(1, 7), facture(2, 8)], total: 2 });
		const { boxes, form } = await ouvrir();
		expect(boxes).toHaveLength(2);
		expect(boxes.every((b) => b.disabled)).toBe(true);
		expect(form.textContent).not.toContain('Aucune facture fournisseur validée à payer');
	});

	it('AC 5 — après la création d’un lot, la relecture grise les factures qui y sont entrées', async () => {
		listSupplierInvoicesMock
			.mockResolvedValueOnce({ items: [facture(1), facture(2)], total: 2 })
			.mockResolvedValueOnce({ items: [facture(1, 9), facture(2)], total: 2 });
		createPaymentBatchMock.mockResolvedValue({ batch: { id: 9 }, failed: [] });
		const { boxes, form, findByTestId } = await ouvrir();
		await fireEvent.change(form.querySelector('select') as HTMLSelectElement, {
			target: { value: '1' },
		});
		await fireEvent.click(boxes[0]);
		form.dispatchEvent(new Event('submit', { cancelable: true, bubbles: true }));
		await findByTestId('payment-batch-result');
		await vi.waitFor(() => {
			const apres = Array.from(
				form.querySelectorAll('[data-testid="payment-batch-invoice-checkbox"]'),
			) as HTMLInputElement[];
			expect(apres.map((b) => b.disabled)).toEqual([true, false]);
		});
		expect(form.querySelector('a')?.getAttribute('href')).toBe('/payment-batches/9');
	});
});

// Story 98-8 (#2062) — une ligne de lot s'ouvre au clavier par son lien « Voir ».
describe('page des lots de virements — la ligne au clavier (98-8, #2062)', () => {
	const lot = (id: number, fileState: 'downloaded' | 'never' = 'never') => ({
		id,
		bankAccountId: 1,
		status: 'generated',
		requestedExecutionDate: '2026-03-02',
		totalAmount: '100.00',
		createdAt: '2026-03-01T00:00:00',
		pain001DownloadedAt: null,
		pain001FileState: fileState,
		cancelDeclaration: null,
	});
	beforeEach(() => {
		vi.clearAllMocks();
		listBankAccountsMock.mockResolvedValue([]);
		listSupplierInvoicesMock.mockResolvedValue({ items: [], total: 0 });
		listPaymentBatchesMock.mockResolvedValue({ items: [lot(12), lot(13, 'downloaded')], total: 2 });
	});

	it('AC3/AC4 — un lien « Voir le lot #id » par ligne (mutation : lien retiré)', async () => {
		const { findAllByTestId } = render(Page);
		const liens = await findAllByTestId('payment-batch-open');
		expect(liens.map((l) => l.getAttribute('aria-label'))).toEqual(['Voir le lot #12', 'Voir le lot #13']);
		expect(liens.map((l) => l.getAttribute('href'))).toEqual(['/payment-batches/12', '/payment-batches/13']);
	});

	it('une ligne portant la marque « fichier téléchargé » garde son lien', async () => {
		const { findAllByTestId } = render(Page);
		const lignes = await findAllByTestId('payment-batch-row');
		expect(lignes[1].textContent).toContain('fichier téléchargé');
		expect(lignes[1].querySelector('a')?.getAttribute('aria-label')).toBe('Voir le lot #13');
	});

	it('AC3 — la ligne s’ouvre une fois à la souris ; le lien et son icône n’appellent pas `goto` (mutation : garde `closest` retirée)', async () => {
		const { findAllByTestId } = render(Page);
		const lien = (await findAllByTestId('payment-batch-open'))[0];
		lien.addEventListener('click', (e) => e.preventDefault());
		// Fusion de l'Epic 106 dans release/2026-12-18 : la lecture du montage écrit l'adresse de la
		// page (`goto` en `replaceState`, 106-4) ; seuls les clics qui suivent sont jugés.
		vi.mocked(goto).mockClear();
		await fireEvent.click(lien);
		await fireEvent.click(lien, { ctrlKey: true });
		await fireEvent.click(lien.querySelector('svg') as SVGElement);
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.click((await findAllByTestId('payment-batch-row'))[0].querySelector('td') as HTMLElement);
		expect(vi.mocked(goto).mock.calls).toEqual([['/payment-batches/12']]);
	});

	it('le lien est dans la dernière colonne, après les cellules de données', async () => {
		const { findAllByTestId } = render(Page);
		const cellule = (await findAllByTestId('payment-batch-open'))[0].closest('td') as HTMLElement;
		expect(cellule.nextElementSibling).toBeNull();
		expect(cellule.previousElementSibling?.textContent).toContain('100.00');
	});
});

describe('page des lots de virements — date d’exécution bornée (Story 106-6, #950)', () => {
	pinClock();
	beforeEach(() => {
		vi.clearAllMocks();
		listPaymentBatchesMock.mockResolvedValue({ items: [], total: 0 });
		listBankAccountsMock.mockResolvedValue([]);
		listSupplierInvoicesMock.mockResolvedValue({ items: [], total: 0 });
	});

	it('AC7 — le champ porte min, max et required', async () => {
		const { findByTestId } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const champ = await findByTestId('payment-batch-execution-date');
		expect(champ.tagName).toBe('INPUT');
		expect(champ.getAttribute('type')).toBe('date');
		expect(champ.getAttribute('min')).toBe('1000-01-01');
		expect(champ.getAttribute('max')).toBe('9999-12-31');
		expect(champ.hasAttribute('required')).toBe(true);
	});

	// Revue P1 (M-1) : les attributs ne prouvent rien si le formulaire porte `novalidate`. On
	// clique donc le vrai bouton d'envoi, avec un lot qui partirait sans cela (compte et facture
	// choisis) : seule la validation native du navigateur retient l'envoi. Sonde positive d'abord.
	it('M-1 — une date vide ou hors bornes est retenue par le navigateur, aucun envoi', async () => {
		listBankAccountsMock.mockResolvedValue([compte(1, 'Personnel')]);
		listSupplierInvoicesMock.mockResolvedValue({
			items: [
				{
					id: 2,
					contactId: 1,
					contactName: 'Fournisseur 2',
					supplierInvoiceNumber: 'FF-2',
					status: 'open' as const,
					invoiceDate: '2026-05-10',
					dueDate: null,
					totalAmount: '100.00',
					openPaymentBatchId: null,
				},
			],
			total: 1,
		});
		createPaymentBatchMock.mockReset();
		createPaymentBatchMock.mockResolvedValue({ batch: { id: 9 }, failed: [] });
		const { findByTestId, findAllByTestId, container } = render(Page);
		await fireEvent.click(await findByTestId('payment-batch-new'));
		const form = (await findByTestId('payment-batch-form')) as HTMLFormElement;
		const box = (await findAllByTestId('payment-batch-invoice-checkbox'))[0];
		await fireEvent.click(box);
		await fireEvent.change(form.querySelector('select') as HTMLSelectElement, {
			target: { value: '1' },
		});
		const date = (await findByTestId('payment-batch-execution-date')) as HTMLInputElement;
		const envoyer = () => (container.ownerDocument.querySelector('[data-testid="payment-batch-submit"]') as HTMLButtonElement).click();

		await fireEvent.input(date, { target: { value: '' } });
		expect(date.validity.valid).toBe(false);
		envoyer();
		await new Promise((r) => setTimeout(r, 20));
		expect(createPaymentBatchMock).not.toHaveBeenCalled();

		await fireEvent.input(date, { target: { value: '0026-01-01' } });
		expect(date.validity.rangeUnderflow).toBe(true);
		envoyer();
		await new Promise((r) => setTimeout(r, 20));
		expect(createPaymentBatchMock).not.toHaveBeenCalled();

		// Sonde positive : une date valide part, le même clic.
		await fireEvent.input(date, { target: { value: '2026-06-30' } });
		envoyer();
		await vi.waitFor(() => expect(createPaymentBatchMock).toHaveBeenCalledTimes(1));
	});
});
