/**
 * Story 85-7b (AC-1 à AC-10, AC-13, AC-14, AC-19) — le formulaire de facture fournisseur codé :
 *
 * - la convention HT / TTC suit l'année de la date tant que la bascule n'est pas touchée, part
 *   toujours (`pricesIncludeVat`), et reste celle du brouillon à l'édition ;
 * - la colonne *Code* suit `showVatCodeField` ; la proposition part en contexte d'achat, se place si
 *   son taux égale celui de la ligne, sinon « non appliqué » avec *Appliquer* ; `acquisitionCodeId`
 *   n'est jamais posé ; une réponse d'une ligne supprimée est ignorée (`_uid`) ; aucune pour une
 *   ligne de TVA seule ;
 * - la TVA facturée (vide = absente, « 0 » part), la ligne de TVA d'importation et son garde ;
 * - `VAT_RATE_NOT_VALID_AT_DATE` marque les lignes sans code par valeur décimale ;
 * - les `data-testid` de l'inventaire de C-7b-13 ; les taux à la forme de la locale.
 *
 * Le double d'`i18nMsg` substitue les arguments dans le repli français.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor, cleanup } from '@testing-library/svelte';
import type { CreateSupplierInvoiceRequest } from './supplier-invoices.types';
import type { SupplierInvoiceFormInitial } from './supplier-invoice-form';

const locale = { value: 'fr-CH' };
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => locale.value,
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifySuccess: vi.fn(), notifyError: vi.fn(), notifyWarning: vi.fn() }));
vi.mock('./supplier-invoices.api', () => ({ scanQrSupplierInvoice: vi.fn() }));
vi.mock('./supplier-invoice-scan', () => ({ decodeQrFromImageFile: vi.fn(), scanToPrefill: vi.fn() }));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	createContact: vi.fn(),
	listContacts: vi.fn(async () => ({ items: [], total: 0, limit: 20, offset: 0 })),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(() => new Promise(() => {})),
}));
const getVatStatusMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatStatus: (d: string) => getVatStatusMock(d) }));
const listVatCodesMock = vi.fn();
const proposeMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (d?: string) => listVatCodesMock(d),
	proposeVatCode: (...a: unknown[]) => proposeMock(...a),
}));

import SupplierInvoiceForm from './SupplierInvoiceForm.svelte';
import { aLaDate, codeDeFixture, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const JEU_BASE = aLaDate(jeuSuisse(), '2026-06-15');
/** Un code d'achat à 50 % (le jeu suisse est entièrement à 100 %). */
const DEMI = codeDeFixture({
	id: 90,
	code: 'D50',
	kind: 'purchase',
	formBox: 400,
	rateCategory: 'normal',
	deductiblePct: '50.00',
	atDate: { date: '2026-06-15', rate: '8.10', formBox: 400 },
});
const JEU = [...JEU_BASE, DEMI];
const IPI = par(JEU, 'IPI');
const APSETRM = par(JEU, 'APSETRM');
const INSCRITE = (pricesIncludeVat: boolean) => ({
	subject: true,
	reason: null,
	registration: null,
	setting: { method: 'effective', pricesIncludeVat },
});
const NON_INSCRITE = { subject: false, reason: 'not_registered', registration: null, setting: null };

const SUPPLIER = {
	id: 1,
	companyId: 1,
	contactType: 'Entreprise',
	name: 'Alpha SA',
	isClient: false,
	isSupplier: true,
	addressStructured: { street: '', building: '', postalCode: '', city: '', country: 'CH' },
	active: true,
	version: 1,
};
const ACCOUNT = { id: 40, number: '4000', name: 'Achats', accountType: 'Expense', active: true, postable: true };
const ACCOUNT_2 = { id: 41, number: '4100', name: 'Fournitures', accountType: 'Expense', active: true, postable: true };

function renderForm(opts: { initial?: SupplierInvoiceFormInitial | null; onSubmit?: (r: CreateSupplierInvoiceRequest) => Promise<void> } = {}) {
	const onSubmit = vi.fn(opts.onSubmit ?? (async () => {}));
	const r = render(SupplierInvoiceForm, {
		props: {
			// eslint-disable-next-line @typescript-eslint/no-explicit-any
			suppliers: [SUPPLIER as any],
			// eslint-disable-next-line @typescript-eslint/no-explicit-any
			expenseAccounts: [ACCOUNT as any, ACCOUNT_2 as any],
			// eslint-disable-next-line @typescript-eslint/no-explicit-any
			vatRates: [{ id: 1, rate: '8.10' }, { id: 2, rate: '2.60' }] as any,
			projects: [],
			document: null,
			proposals: [],
			onSubmit,
			...(opts.initial !== undefined ? { initial: opts.initial, invoiceId: 9 } : {}),
		},
	});
	return { ...r, onSubmit };
}

const q = <T extends HTMLElement>(c: HTMLElement, id: string) => c.querySelector(`[data-testid="${id}"]`) as T;
const lignes = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>('[data-testid="supplier-invoice-line"]')];
const dans = <T extends HTMLElement>(l: HTMLElement, id: string) => l.querySelector(`[data-testid="${id}"]`) as T;

async function settle() {
	await new Promise((r) => setTimeout(r, 30));
}

async function setDate(c: HTMLElement, v: string) {
	await fireEvent.input(q(c, 'supplier-invoice-date'), { target: { value: v } });
	await settle();
}

async function remplir(l: HTMLElement, prix: string, compte = '40') {
	await fireEvent.input(dans(l, 'supplier-invoice-line-desc'), { target: { value: 'Prestation' } });
	await fireEvent.input(dans(l, 'supplier-invoice-line-unit-price'), { target: { value: prix } });
	const a = dans<HTMLSelectElement>(l, 'supplier-invoice-line-account');
	a.value = compte;
	await fireEvent.change(a);
	await settle();
}

async function fournisseur(c: HTMLElement) {
	const s = q<HTMLSelectElement>(c, 'supplier-invoice-supplier');
	s.value = '1';
	await fireEvent.change(s);
}

async function enregistrer(c: HTMLElement, onSubmit: ReturnType<typeof vi.fn>) {
	await fireEvent.click(q(c, 'supplier-invoice-submit'));
	await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));
	return onSubmit.mock.calls[0][0] as CreateSupplierInvoiceRequest;
}

function differe<T>() {
	let resoudre!: (v: T) => void;
	const promesse = new Promise<T>((r) => (resoudre = r));
	return { promesse, resoudre };
}

beforeEach(() => {
	vi.clearAllMocks();
	locale.value = 'fr-CH';
	getVatStatusMock.mockResolvedValue(INSCRITE(false));
	listVatCodesMock.mockResolvedValue(JEU);
	proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: null, acquisitionCodeId: null });
});
afterEach(() => cleanup());

describe('convention HT / TTC (AC-1, C-7b-4)', () => {
	it('suit l’année de la date tant que la bascule n’est pas touchée, et part toujours', async () => {
		getVatStatusMock.mockImplementation(async (d: string) => INSCRITE(d.startsWith('2026')));
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		expect(q<HTMLInputElement>(container, 'supplier-invoice-prices-gross').checked).toBe(true);
		expect(q(container, 'supplier-invoice-prices-help').textContent).toContain('la TVA est extraite');
		await setDate(container, '2025-06-15');
		expect(q<HTMLInputElement>(container, 'supplier-invoice-prices-net').checked).toBe(true);
		// Touchée : la date ne la change plus.
		await fireEvent.change(q(container, 'supplier-invoice-prices-gross'));
		await setDate(container, '2025-07-15');
		expect(q<HTMLInputElement>(container, 'supplier-invoice-prices-gross').checked).toBe(true);
		await fournisseur(container);
		await remplir(lignes(container)[0], '108.10');
		const req = await enregistrer(container, onSubmit);
		expect(req.pricesIncludeVat).toBe(true);
	});

	it('sans réglage (non inscrite) : HT, et part `false` (mutation : ne pas l’envoyer)', async () => {
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		await fournisseur(container);
		await remplir(lignes(container)[0], '100');
		const req = await enregistrer(container, onSubmit);
		expect(req.pricesIncludeVat).toBe(false);
	});

	it('statut en échec : HT et « convention de l’année non lue : vérifiez »', async () => {
		getVatStatusMock.mockRejectedValue(new Error('réseau'));
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		expect(q(container, 'supplier-invoice-prices-unread')).not.toBeNull();
		expect(q<HTMLInputElement>(container, 'supplier-invoice-prices-net').checked).toBe(true);
	});

	it('édition : la valeur du brouillon relu, jamais recopiée de l’année, même si la date change', async () => {
		getVatStatusMock.mockResolvedValue(INSCRITE(false));
		const initial: SupplierInvoiceFormInitial = {
			contactId: 1,
			supplierInvoiceNumber: null,
			internalNumber: null,
			invoiceDate: '2026-06-15',
			dueDate: null,
			creditorIban: null,
			creditorQrIban: null,
			paymentReference: null,
			expectedPaymentAmount: null,
			projectId: null,
			pricesIncludeVat: true,
			lines: [
				{ position: 0, description: 'x', quantity: '1.0000', unitPrice: '108.1000', vatRate: '8.10', lineTotal: '108.10', expenseAccountId: 40, vatCodeId: IPI.id, vatAmount: null, declaredBaseAmount: null },
			],
		};
		const { container, onSubmit } = renderForm({ initial });
		await settle();
		await setDate(container, '2025-06-15');
		expect(q<HTMLInputElement>(container, 'supplier-invoice-prices-gross').checked).toBe(true);
		const req = await enregistrer(container, onSubmit);
		expect(req.pricesIncludeVat).toBe(true);
		// Le code relu reste et part ; aucune proposition ne le remplace.
		expect(req.lines[0].vatCodeId).toBe(IPI.id);
	});
});

describe('colonne *Code* et proposition (AC-2, AC-3, AC-4)', () => {
	it('société non inscrite : aucune colonne, aucun appel de proposition', async () => {
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		await remplir(lignes(container)[0], '100');
		expect(container.querySelector('[role="combobox"]')).toBeNull();
		expect(proposeMock).not.toHaveBeenCalled();
	});

	it('proposition en contexte d’achat, placée avec sa provenance si le taux égale celui de la ligne', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: IPI.id, source: 'account', method: 'effective', acquisitionCodeId: APSETRM.id });
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		const taux = dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat');
		taux.value = '8.10';
		await fireEvent.change(taux);
		await remplir(l, '100');
		expect(proposeMock).toHaveBeenCalledWith(40, '2026-06-15', { context: 'purchase_document' });
		const champ = l.querySelector('[role="combobox"]') as HTMLInputElement;
		await waitFor(() => expect(champ.value).toMatch(/^Selon compte : /));
		await fournisseur(container);
		const req = await enregistrer(container, onSubmit);
		expect(req.lines[0].vatCodeId).toBe(IPI.id);
		// `acquisitionCodeId` n'est jamais posé ; aucun champ d'écran ne part.
		expect(req.lines[0].vatCodeId).not.toBe(APSETRM.id);
		expect(Object.keys(req.lines[0]).some((k) => k.startsWith('_'))).toBe(false);
	});

	it('revue P1 M3 — ligne neuve au taux non touché : la proposition se place, avec le taux de son code (mutation)', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: IPI.id, source: 'account', method: 'effective' });
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		await remplir(l, '100'); // taux par défaut 0, jamais touché
		await waitFor(() => expect((l.querySelector('input[role="combobox"]') as HTMLInputElement).value).toMatch(/^Selon compte : /));
		expect(dans(l, 'supplier-invoice-line-vat-proposal-not-applied')).toBeNull();
		expect(dans(l, 'supplier-invoice-line-vat-rate-from-code').textContent).toContain('8,1 %');
		await fournisseur(container);
		const req = await enregistrer(container, onSubmit);
		expect(req.lines[0]).toMatchObject({ vatCodeId: IPI.id, vatRate: '8.10' });
	});

	it('taux choisi différent : non posée, « Proposé : … — non appliqué », *Appliquer* la choisit', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: IPI.id, source: 'account', method: 'effective' });
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		// Le taux est choisi par l'utilisateur (2,6 %) : la règle de compatibilité vaut.
		const taux = dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat');
		taux.value = '2.60';
		await fireEvent.change(taux);
		await remplir(l, '100');
		await waitFor(() => expect(dans(l, 'supplier-invoice-line-vat-proposal-not-applied')).not.toBeNull());
		expect(dans(l, 'supplier-invoice-line-vat-proposal-not-applied').textContent).toContain('8,1');
		await fireEvent.click(dans(l, 'supplier-invoice-line-vat-proposal-apply'));
		expect(dans(l, 'supplier-invoice-line-vat-rate-from-code').textContent).toContain('8,1 %');
	});

	// Revue P2 L5 — les cas limites de `_rateTouched`.
	it('ligne relue d’un brouillon (taux 0, sans code) : comptée comme touchée — proposition non appliquée, taux gardé (mutation)', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: IPI.id, source: 'account', method: 'effective' });
		const initial: SupplierInvoiceFormInitial = {
			contactId: 1,
			supplierInvoiceNumber: null,
			internalNumber: null,
			invoiceDate: '2026-06-15',
			dueDate: null,
			creditorIban: null,
			creditorQrIban: null,
			paymentReference: null,
			expectedPaymentAmount: null,
			projectId: null,
			pricesIncludeVat: false,
			lines: [
				{ position: 0, description: 'Relue', quantity: '1.0000', unitPrice: '100.0000', vatRate: '0.00', lineTotal: '100.00', expenseAccountId: 40, vatCodeId: null, vatAmount: null, declaredBaseAmount: null },
			],
		};
		const { container, onSubmit } = renderForm({ initial });
		const l = lignes(container)[0];
		await waitFor(() => expect(dans(l, 'supplier-invoice-line-vat-proposal-not-applied')).not.toBeNull());
		expect(dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat').value).toBe('0');
		const req = await enregistrer(container, onSubmit);
		expect(req.lines[0]).toMatchObject({ vatCodeId: null, vatRate: '0' });
	});

	it('compte changé après le choix d’un taux : la nouvelle proposition reste non appliquée, le taux choisi reste', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: IPI.id, source: 'account', method: 'effective' });
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		const taux = dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat');
		taux.value = '2.60';
		await fireEvent.change(taux);
		await remplir(l, '100');
		await waitFor(() => expect(dans(l, 'supplier-invoice-line-vat-proposal-not-applied')).not.toBeNull());
		await remplir(l, '100', '41');
		expect(proposeMock).toHaveBeenLastCalledWith(41, '2026-06-15', { context: 'purchase_document' });
		await waitFor(() => expect(dans(l, 'supplier-invoice-line-vat-proposal-not-applied')).not.toBeNull());
		expect(dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat').value).toBe('2.60');
	});

	it('la réponse d’une ligne supprimée entre-temps est ignorée (rangée par `_uid`)', async () => {
		const enVol = differe<unknown>();
		proposeMock.mockReturnValueOnce(enVol.promesse);
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		await fireEvent.click(q(container, 'supplier-invoice-add-line'));
		const [premiere, seconde] = lignes(container);
		await remplir(premiere, '100');
		await fireEvent.input(dans(seconde, 'supplier-invoice-line-desc'), { target: { value: 'Restée' } });
		await fireEvent.click(dans(premiere, 'supplier-invoice-line-remove'));
		enVol.resoudre({ vatCodeId: par(JEU, 'SANSIP').id, source: 'account', method: 'effective' });
		await settle();
		const restante = lignes(container)[0];
		expect(dans<HTMLInputElement>(restante, 'supplier-invoice-line-desc').value).toBe('Restée');
		expect((restante.querySelector('[role="combobox"]') as HTMLInputElement).value).toBe('Aucune');
	});

	it('jamais de proposition pour une ligne de TVA seule ; ses codes : impôt préalable seul', async () => {
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		await fireEvent.click(q(container, 'supplier-invoice-add-vat-only-line'));
		const seule = lignes(container)[1];
		const a = dans<HTMLSelectElement>(seule, 'supplier-invoice-line-account');
		a.value = '40';
		await fireEvent.change(a);
		await settle();
		expect(proposeMock).not.toHaveBeenCalled();
	});

	it('un code sans impôt préalable n’est pas placé sur une ligne qui porte une TVA saisie (85-7a P5)', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: par(JEU, 'SANSIP').id, source: 'account', method: 'effective' });
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		await fireEvent.input(dans(l, 'supplier-invoice-line-vat-amount'), { target: { value: '5' } });
		await remplir(l, '100');
		expect((l.querySelector('[role="combobox"]') as HTMLInputElement).value).toBe('Aucune');
	});

	it('revue P1 L1 — sans TVA saisie, le code sans impôt préalable se place : aucun champ *TVA facturée*, aucun `vatAmount` (mutation)', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: par(JEU, 'SANSIP').id, source: 'account', method: 'effective' });
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		await remplir(l, '100');
		await waitFor(() => expect((l.querySelector('input[role="combobox"]') as HTMLInputElement).value).toMatch(/^Selon compte : /));
		expect(dans(l, 'supplier-invoice-line-vat-amount')).toBeNull();
		await fournisseur(container);
		const req = await enregistrer(container, onSubmit);
		expect(req.lines[0].vatCodeId).toBe(par(JEU, 'SANSIP').id);
		expect('vatAmount' in req.lines[0]).toBe(false);
	});

	it('revue P3 MEDIUM-1 — en TDFN et au forfait, le code sans impôt préalable proposé n’est pas placé (mutation)', async () => {
		for (const method of ['net_tax_rate', 'flat_rate'] as const) {
			proposeMock.mockResolvedValue({ vatCodeId: par(JEU, 'SANSIP').id, source: 'account', method });
			const { container, onSubmit, unmount } = renderForm();
			await setDate(container, '2026-06-15');
			const l = lignes(container)[0];
			await remplir(l, '100');
			await waitFor(() => expect(proposeMock).toHaveBeenCalled());
			expect((l.querySelector('input[role="combobox"]') as HTMLInputElement).value).toBe('Aucune');
			expect(l.querySelector('[data-testid="supplier-invoice-line-vat-proposal-apply"]')).toBeNull();
			await fournisseur(container);
			const req = await enregistrer(container, onSubmit);
			expect(req.lines[0].vatCodeId ?? null).toBeNull();
			unmount();
			proposeMock.mockClear();
		}
	});

	it('revue P1 M5 — société non inscrite : ni colonne *Code* ni parts déductible / non déductible au pied', async () => {
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		const taux = dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat');
		taux.value = '8.10';
		await fireEvent.change(taux);
		await remplir(l, '100');
		expect(q(container, 'supplier-total-vat').textContent).toContain('8.10');
		expect(q(container, 'supplier-total-deductible')).toBeNull();
		expect(q(container, 'supplier-total-non-deductible')).toBeNull();
	});
});

describe('TVA facturée, parts, acquisition, TVA seule (AC-5 à AC-9, C-7b-13)', () => {
	async function avecCode(c: HTMLElement, l: HTMLElement, code: string) {
		void c;
		const champ = l.querySelector('[role="combobox"]') as HTMLInputElement;
		await fireEvent.click(champ);
		await fireEvent.input(champ, { target: { value: code } });
		const option = l.querySelector(`[data-testid$="-vat-code-option-${code}"]`);
		expect(option, `option ${code}`).toBeTruthy();
		await fireEvent.mouseDown(option as Element);
		await settle();
	}

	it('vide → `vatAmount` absent ; « 0 » → `"0"` et écart signalé (attendue 8.10)', async () => {
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		await fireEvent.click(q(container, 'supplier-invoice-add-line'));
		const [a, b] = lignes(container);
		await remplir(a, '100');
		await remplir(b, '100');
		await avecCode(container, a, 'IPI');
		await avecCode(container, b, 'IPI');
		await fireEvent.input(dans(b, 'supplier-invoice-line-vat-amount'), { target: { value: '0' } });
		expect(dans(b, 'supplier-invoice-line-vat-amount-note').textContent).toContain('attendue 8.10');
		await fournisseur(container);
		const req = await enregistrer(container, onSubmit);
		expect('vatAmount' in req.lines[0]).toBe(false);
		expect(req.lines[1].vatAmount).toBe('0');
	});

	it('code à 50 % : part déductible et part portée à la charge, par leur `data-testid`', async () => {
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		await remplir(l, '100');
		await avecCode(container, l, 'D50');
		expect(dans(l, 'supplier-line-deductible').textContent).toContain('4.05');
		expect(dans(l, 'supplier-line-non-deductible').textContent).toContain('4.05');
		expect(q(container, 'supplier-total-deductible')).not.toBeNull();
		expect(q(container, 'supplier-total-non-deductible')).not.toBeNull();
	});

	it('acquisition : aucun champ de TVA facturée, `vatRate` 0, impôt dû et note, par leur `data-testid`', async () => {
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		await remplir(l, '1000');
		await fireEvent.input(dans(l, 'supplier-invoice-line-vat-amount'), { target: { value: '9' } });
		await avecCode(container, l, 'APSETRM');
		expect(dans(l, 'supplier-invoice-line-vat-amount')).toBeNull();
		expect(dans(l, 'supplier-line-acquisition-rate').textContent).toContain('8,1 %');
		expect(dans(l, 'supplier-line-acquisition-tax').textContent).toContain('81.00');
		expect(dans(l, 'supplier-line-acquisition-note')).not.toBeNull();
		expect(dans(l, 'supplier-line-deductible')).not.toBeNull();
		expect(q(container, 'supplier-total-acquisition-tax').textContent).toContain('81.00');
		await fournisseur(container);
		const req = await enregistrer(container, onSubmit);
		expect(req.lines[0].vatRate).toBe('0');
		expect('vatAmount' in req.lines[0]).toBe(false);
	});

	it('TVA d’importation : sans valeur déclarée, envoi bloqué et message ; avec, la forme part', async () => {
		const { container, onSubmit } = renderForm();
		await setDate(container, '2026-06-15');
		await remplir(lignes(container)[0], '100');
		await fireEvent.click(q(container, 'supplier-invoice-add-vat-only-line'));
		const seule = lignes(container)[1];
		expect(dans(seule, 'supplier-line-vat-only-note')).not.toBeNull();
		await remplir(seule, '81');
		await fournisseur(container);
		await fireEvent.click(q(container, 'supplier-invoice-submit'));
		await settle();
		expect(onSubmit).not.toHaveBeenCalled();
		expect(dans(seule, 'supplier-invoice-line-declared-base-error')).not.toBeNull();
		expect(document.activeElement).toBe(dans(seule, 'supplier-invoice-line-declared-base'));
		await fireEvent.input(dans(seule, 'supplier-invoice-line-declared-base'), { target: { value: '1000' } });
		const req = await enregistrer(container, onSubmit);
		expect(req.lines[1]).toMatchObject({ quantity: '1', unitPrice: '81', vatRate: '0', declaredBaseAmount: '1000' });
		expect('vatAmount' in req.lines[1]).toBe(false);
	});
});

describe('refus de l’enregistrement (AC-14)', () => {
	it('`VAT_RATE_NOT_VALID_AT_DATE` : ligne sans code à 8.1, `details.rates` ["8.10"] → marquée, message en tête', async () => {
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container, onSubmit } = renderForm({
			onSubmit: async () => {
				throw { code: 'VAT_RATE_NOT_VALID_AT_DATE', status: 400, message: 'Taux hors vigueur', details: { date: '2026-06-15', rates: ['8.10'], basis: 'documentDate' } };
			},
		});
		await setDate(container, '2026-06-15');
		const l = lignes(container)[0];
		const taux = dans<HTMLSelectElement>(l, 'supplier-invoice-line-vat');
		taux.value = '8.10';
		await fireEvent.change(taux);
		await remplir(l, '100');
		await fournisseur(container);
		await fireEvent.click(q(container, 'supplier-invoice-submit'));
		await waitFor(() => expect(onSubmit).toHaveBeenCalled());
		await waitFor(() => expect(dans(lignes(container)[0], 'supplier-invoice-line-rate-not-valid')).not.toBeNull());
		expect(q(container, 'supplier-invoice-form-error').textContent).toContain('Taux hors vigueur');
	});

	it('un refus à `details.line` va sous la ligne, focus sur le champ en cause', async () => {
		const { container } = renderForm({
			onSubmit: async () => {
				throw { code: 'SUPPLIER_LINE_VAT_NOT_BELOW_GROSS', status: 400, message: 'Ligne 1 : TVA trop grande', details: { line: 1 } };
			},
		});
		await setDate(container, '2026-06-15');
		await remplir(lignes(container)[0], '100');
		await fournisseur(container);
		await fireEvent.click(q(container, 'supplier-invoice-submit'));
		await waitFor(() => expect(dans(lignes(container)[0], 'supplier-invoice-line-server-error')).not.toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(dans(lignes(container)[0], 'supplier-invoice-line-vat-amount')));
	});
});

describe('écriture des taux (AC-13)', () => {
	it.each([
		['fr-CH', '8,1 %'],
		['de-CH', '8.1 %'],
	])('options du taux en %s : « %s »', async (loc, attendu) => {
		locale.value = loc;
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container } = renderForm();
		await settle();
		const options = [...dans<HTMLSelectElement>(lignes(container)[0], 'supplier-invoice-line-vat').options].map((o) => o.textContent?.trim());
		expect(options).toContain(attendu);
		expect(options.some((o) => o?.includes('8.10'))).toBe(false);
	});
});

// ============================================================================================
// Story 86-4b (AC-1, AC-7, C-4b-5, mutation M6) — la facture fournisseur à une date en TDFN ou au
// taux forfaitaire convenus : avis `purchase`, inventaire de C-7b-13 masqué ou réécrit, aucun
// calcul neuf (le brut est le même qu'en effective). Reçu et non inscrite : comme l'effective.
// ============================================================================================
describe('facture fournisseur en TDFN (Story 86-4b, AC-7)', () => {
	const statut = (method: string, consideration = 'agreed') => ({
		subject: true,
		reason: null,
		registration: null,
		setting: { method, consideration, pricesIncludeVat: false },
	});
	const TDFN = statut('net_tax_rate');
	const FORFAIT = statut('flat_rate');
	const RECU = statut('net_tax_rate', 'received');
	const EFFECTIVE = statut('effective');

	async function avecCode(l: HTMLElement, code: string) {
		const champ = l.querySelector('[role="combobox"]') as HTMLInputElement;
		await fireEvent.click(champ);
		await fireEvent.input(champ, { target: { value: code } });
		const option = l.querySelector(`[data-testid$="-vat-code-option-${code}"]`);
		expect(option, `option ${code}`).toBeTruthy();
		await fireEvent.mouseDown(option as Element);
		await settle();
	}

	/** Trois lignes : un code à 50 %, une acquisition, une ligne de TVA d'importation. */
	async function monter(st: unknown) {
		getVatStatusMock.mockResolvedValue(st);
		// Les codes de la pièce valables en toute méthode : la même saisie aux deux dates (la règle
		// d'offre par méthode n'est pas l'objet de ce test).
		listVatCodesMock.mockResolvedValue(
			JEU.map((c) => ({ ...c, methods: ['effective', 'net_tax_rate', 'flat_rate'] as typeof c.methods })),
		);
		const r = renderForm();
		await setDate(r.container, '2026-06-15');
		await fireEvent.click(q(r.container, 'supplier-invoice-add-line'));
		const [a, b] = lignes(r.container);
		await remplir(a, '100');
		await avecCode(a, 'D50');
		await remplir(b, '1000');
		await avecCode(b, 'APSETRM');
		await fireEvent.click(q(r.container, 'supplier-invoice-add-vat-only-line'));
		await remplir(lignes(r.container)[2], '81');
		return r;
	}

	const INVENTAIRE_LIGNES = [
		'supplier-line-deductible',
		'supplier-line-non-deductible',
		'supplier-line-acquisition-tax',
		'supplier-line-acquisition-rate',
	];
	const INVENTAIRE_TOTAUX = ['supplier-total-deductible', 'supplier-total-non-deductible', 'supplier-total-acquisition-tax'];

	it('effective : chaque élément de l’inventaire présent, aucun avis', async () => {
		const { container } = await monter(EFFECTIVE);
		for (const id of INVENTAIRE_LIGNES) expect(q(container, id), id).not.toBeNull();
		for (const id of INVENTAIRE_TOTAUX) expect(q(container, id), id).not.toBeNull();
		expect(q(container, 'vat-method-notice-purchase')).toBeNull();
		expect(q(container, 'supplier-invoice-sum-ttc').textContent).toContain('Total TTC des lignes');
	});

	it.each([
		['TDFN', TDFN],
		['taux forfaitaire', FORFAIT],
	])('%s : inventaire masqué, notes réécrites, avis, « Charge (brut) », brut identique (M6)', async (_n, st) => {
		const eff = await monter(EFFECTIVE);
		const brutEffectif = q(eff.container, 'supplier-total-gross').textContent;
		const netEffectif = q(eff.container, 'supplier-total-net').textContent;
		eff.unmount();
		const { container } = await monter(st);
		for (const id of INVENTAIRE_LIGNES) expect(q(container, id), id).toBeNull();
		for (const id of INVENTAIRE_TOTAUX) expect(q(container, id), id).toBeNull();
		expect(q(container, 'supplier-line-acquisition-note').textContent).toContain(
			'Acquisition à l’étranger : aucune écriture de TVA dans cette méthode',
		);
		const tvaSeule = q(container, 'supplier-line-vat-only-note').textContent ?? '';
		expect(tvaSeule).toContain('La TVA d’importation payée entre dans la charge.');
		expect(tvaSeule).not.toContain('part non déductible');
		expect(q(container, 'vat-method-notice-purchase')).not.toBeNull();
		expect(q(container, 'supplier-total-vat').textContent).toContain('TVA facturée (informative)');
		expect(q(container, 'supplier-invoice-sum-ttc').textContent).toContain('Charge (brut)');
		expect(q(container, 'supplier-total-gross').textContent).toBe(brutEffectif);
		expect(q(container, 'supplier-total-net').textContent).toBe(netEffectif);
	});

	it.each([
		['reçu', RECU],
		['non inscrite', NON_INSCRITE],
	])('%s : comme l’effective (aucun avis, notes d’origine)', async (_n, st) => {
		getVatStatusMock.mockResolvedValue(st);
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		expect(q(container, 'vat-method-notice-purchase')).toBeNull();
		expect(q(container, 'supplier-invoice-sum-ttc').textContent).toContain('Total TTC des lignes');
		expect(q(container, 'supplier-total-vat').textContent).not.toContain('informative');
	});
});

// Story 87-1b (AC-6, site 6) — la mention du mode reçu suit la date du champ, au `statusNow` du
// formulaire : une lecture par date (celle du `VatEntry`), aucune pour une date vide.
describe('mention des contre-prestations reçues (87-1b)', () => {
	const RECU = (method: string) => ({
		subject: true,
		reason: null,
		registration: null,
		setting: { method, pricesIncludeVat: false, consideration: 'received' },
	});

	it('impôt préalable déduit au paiement, une seule lecture par date ; date vide : rien', async () => {
		getVatStatusMock.mockImplementation(async (d: string) => (d.startsWith('2027') ? RECU('effective') : INSCRITE(false)));
		const { container } = renderForm();
		await setDate(container, '2026-06-15');
		expect(q(container, 'vat-received-notice')).toBeNull();
		getVatStatusMock.mockClear();
		await setDate(container, '2027-06-15');
		const m = q(container, 'vat-received-notice');
		expect(m.dataset.piece).toBe('purchase');
		expect(m.textContent).toContain('impôt préalable déduit au paiement');
		expect(getVatStatusMock).toHaveBeenCalledTimes(1);
		await setDate(container, '');
		expect(q(container, 'vat-received-notice')).toBeNull();
		expect(getVatStatusMock).toHaveBeenCalledTimes(1);
	});

	it('en TDFN et en reçu : aucune mention (pas d’impôt préalable)', async () => {
		getVatStatusMock.mockResolvedValue(RECU('net_tax_rate'));
		const { container } = renderForm();
		await setDate(container, '2027-06-15');
		expect(q(container, 'vat-received-notice')).toBeNull();
	});
});
