/**
 * Story 85-4b (AC-3 à AC-5, AC-9, C-4b-10, C-4b-11) — la colonne *Code* du formulaire de facture :
 *
 * - le statut TVA et les codes ne se lisent que sur une date stockable (garde `estDateStockable`) ;
 * - société non inscrite : ni colonne, ni appel de proposition, aucun code envoyé ;
 * - la proposition part en contexte de vente (compte effectif omis s'il est inconnu, article de
 *   la ligne), se place avec sa provenance si son taux égale celui de la ligne, sinon reste « non
 *   appliquée » avec « Appliquer » ; une réponse périmée est ignorée ;
 * - le code de l'article n'est jamais recopié par l'écran (il part en `productId`) ;
 * - ce qui s'affiche est ce qui part (`vatCodeId`), jamais `_provenance` ni `_productId` ;
 * - `LINE_TABLE_COLUMNS` dérivé (7 ou 8).
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => {
	const NOMS: Record<string, string> = {
		'vat-code-std-tva': 'Ventes au taux normal',
		'vat-code-std-tvared': 'Ventes au taux réduit',
	};
	return {
		i18nLocale: () => 'fr-CH',
		i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
			const brut = NOMS[key] ?? fallback;
			return args ? brut.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : brut;
		},
	};
});
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 3000, number: '3000', name: 'Ventes', companyId: 1, accountType: 'Revenue', active: true, role: null, postable: true, parentId: null, version: 1, createdAt: '', updatedAt: '' },
	]),
}));
const updateInvoiceMock = vi.fn();
const createInvoiceMock = vi.fn();
const getInvoiceSettingsMock = vi.fn();
const REGLAGES = { defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000, roundTo5Centimes: false };
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => getInvoiceSettingsMock(),
	getInvoice: vi.fn(),
	createInvoice: (req: unknown) => createInvoiceMock(req),
	updateInvoice: (id: number, req: unknown) => updateInvoiceMock(id, req),
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(async () => ({ id: 1, name: 'Client', addressStructured: { country: 'DE' } })),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 50 })),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => [{ rate: '8.10' }, { rate: '2.60' }, { rate: '0.00' }]),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
const listProductsMock = vi.fn();
vi.mock('$lib/features/products/products.api', () => ({ listProducts: (q?: unknown) => listProductsMock(q) }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

const getVatStatusMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (d: string) => getVatStatusMock(d),
}));
const listVatCodesMock = vi.fn();
const proposeMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (d?: string) => listVatCodesMock(d),
	proposeVatCode: (...a: unknown[]) => proposeMock(...a),
}));

vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({
	listVatActivities: vi.fn(async () => [
		{ id: 4, activityNumber: '12345', label: 'Conseil', active: true, inUse: true, version: 1, createdAt: '', updatedAt: '' },
	]),
}));

import InvoiceForm from './InvoiceForm.svelte';
import { aLaDate, codeDeFixture, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import { prendre } from '$lib/features/invoices/invoice-warnings.svelte';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');
const TVA = par(JEU, 'TVA');
const TVARED = par(JEU, 'TVARED');
const INSCRITE = { subject: true, reason: null, setting: { method: 'effective' } };
const NON_INSCRITE = { subject: false, reason: 'not_registered', setting: null };

function brouillon(lines: Record<string, unknown>[]): InvoiceResponse {
	return {
		id: 7,
		companyId: 1,
		contactId: 1,
		invoiceNumber: null,
		status: 'draft',
		date: '2026-06-15',
		dueDate: null,
		paymentTerms: null,
		projectId: null,
		totalAmount: '100.00',
		version: 1,
		vatRounding: 'per_rate',
		lines: lines.map((l, i) => ({
			id: i + 1,
			invoiceId: 7,
			position: i,
			description: `Ligne ${i + 1}`,
			quantity: '1',
			unitPrice: '100.00',
			vatRate: '8.10',
			lineTotal: '100.00',
			revenueAccountId: null,
			createdAt: '',
			...l,
		})),
	} as unknown as InvoiceResponse;
}

async function settle() {
	await new Promise((r) => setTimeout(r, 60));
}

function differe<T>() {
	let resoudre!: (v: T) => void;
	const promesse = new Promise<T>((r) => (resoudre = r));
	return { promesse, resoudre };
}

const champDate = (c: HTMLElement) => c.querySelector('#invoice-date') as HTMLInputElement;
const enTetes = (c: HTMLElement) => c.querySelectorAll('[data-testid="invoice-lines-table"] thead th').length;

beforeEach(() => {
	vi.clearAllMocks();
	getInvoiceSettingsMock.mockResolvedValue(REGLAGES);
	getVatStatusMock.mockResolvedValue(INSCRITE);
	listVatCodesMock.mockResolvedValue(JEU);
	proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: null });
	listProductsMock.mockResolvedValue({ items: [], total: 0, limit: 20, offset: 0 });
	updateInvoiceMock.mockResolvedValue({ id: 7, warnings: [] });
});

describe('InvoiceForm — garde de date (AC-3)', () => {
	it('date vide ou année à moitié tapée (`0002-03-04`) : aucune lecture du statut ni des codes', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		getVatStatusMock.mockClear();
		listVatCodesMock.mockClear();
		for (const v of ['', '0002-03-04', '0020-03-04']) {
			await fireEvent.input(champDate(container), { target: { value: v } });
			await settle();
		}
		expect(getVatStatusMock).not.toHaveBeenCalled();
		expect(listVatCodesMock).not.toHaveBeenCalled();
		await fireEvent.input(champDate(container), { target: { value: '2026-07-01' } });
		await settle();
		expect(getVatStatusMock).toHaveBeenCalledWith('2026-07-01');
	});
});

describe('InvoiceForm — société non inscrite (AC-3, AC-4)', () => {
	it('ni colonne *Code* (7 colonnes), ni appel de proposition ; la ligne part sans code', async () => {
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		expect(enTetes(container)).toBe(7);
		expect(container.querySelector('[data-testid="invoice-line-0-vat-code"]')).toBeNull();
		expect(proposeMock).not.toHaveBeenCalled();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(updateInvoiceMock).toHaveBeenCalledTimes(1);
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: Record<string, unknown>[] };
		expect(sent.lines[0].vatCodeId).toBeNull();
	});
});

describe('InvoiceForm — proposition (AC-4, C-4b-11)', () => {
	it('brouillon ouvert, ligne sans code : proposition en contexte de vente, au compte EFFECTIF (celui des réglages) ; placée avec sa provenance ; 8 colonnes', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: TVA.id, source: 'account', method: 'effective' });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await settle();
		expect(enTetes(container)).toBe(8);
		// La ligne n'a pas de compte : le compte effectif est celui des réglages (jamais celui d'un
		// article) ; inconnu, il serait omis (`proposeVatCode`, `vat-codes.api.test.ts`).
		expect(proposeMock).toHaveBeenCalledWith(3000, '2026-06-15', { context: 'sale_document' });
		const champ = getByTestId('invoice-line-0-vat-code') as HTMLInputElement;
		expect(champ.value).toBe('Selon compte : Ventes au taux normal, 8,1 % (TVA · 303)');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: Record<string, unknown>[] };
		expect(sent.lines[0].vatCodeId).toBe(TVA.id);
		expect(Object.keys(sent.lines[0]).filter((k) => k.startsWith('_'))).toEqual([]);
	});

	it('proposition de taux différent : non placée, « Proposé : … — non appliqué » ; « Appliquer » la pose comme choisie', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: TVARED.id, source: 'account', method: 'effective' });
		const { getByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await settle();
		const ligne = getByTestId('invoice-line-vat-proposal-not-applied-0');
		expect(ligne.textContent).toContain('Proposé : Ventes au taux réduit (2,6 %) — non appliqué : le taux de la ligne diffère');
		// Revue P1, L1 : le taux s'écrit une fois.
		expect(ligne.textContent?.match(/2,6 %/g)).toHaveLength(1);
		// Revue P1, M3 : « Appliquer » est un `Button` (variante lien).
		expect(getByTestId('invoice-line-vat-proposal-apply-0').getAttribute('data-slot')).toBe('button');
		expect((getByTestId('invoice-line-0-vat-code') as HTMLInputElement).value).toBe('Aucune');
		await fireEvent.click(getByTestId('invoice-line-vat-proposal-apply-0'));
		await settle();
		expect((getByTestId('invoice-line-0-vat-code') as HTMLInputElement).value).not.toContain('Selon');
		expect(getByTestId('invoice-line-vat-rate-from-code').textContent?.trim()).toBe('2,6 %');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: Record<string, unknown>[] };
		expect(sent.lines[0]).toMatchObject({ vatCodeId: TVARED.id, vatRate: '2.60' });
	});

	it('ligne libre sans compte effectif (ni compte de ligne, ni article, ni compte des réglages) : la proposition part sans compte', async () => {
		getInvoiceSettingsMock.mockResolvedValue({ ...REGLAGES, defaultRevenueAccountId: null });
		render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await settle();
		// `null` : `proposeVatCode` omet alors `accountId` de l'URL (`vat-codes.api.test.ts`).
		expect(proposeMock).toHaveBeenCalledWith(null, '2026-06-15', { context: 'sale_document' });
	});

	it('source `article` (équivalent du code de l’article compris) : placée, « Selon l’article »', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: TVA.id, source: 'article', method: 'effective' });
		const { getByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await settle();
		expect((getByTestId('invoice-line-0-vat-code') as HTMLInputElement).value).toBe(
			'Selon l’article : Ventes au taux normal, 8,1 % (TVA · 303)',
		);
	});

	it('réponse périmée (date changée entre-temps) : ignorée', async () => {
		const lente = differe<unknown>();
		proposeMock.mockReturnValueOnce(lente.promesse).mockResolvedValue({ vatCodeId: null, source: null, method: null });
		const { container, getByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await fireEvent.input(champDate(container), { target: { value: '2026-07-01' } });
		await settle();
		lente.resoudre({ vatCodeId: TVA.id, source: 'account', method: 'effective' });
		await settle();
		expect((getByTestId('invoice-line-0-vat-code') as HTMLInputElement).value).toBe('Aucune');
	});

	it('un code relu d’un brouillon n’est jamais re-proposé', async () => {
		render(InvoiceForm, { invoice: brouillon([{ vatCodeId: TVA.id }]) });
		await settle();
		await settle();
		expect(proposeMock).not.toHaveBeenCalled();
	});
});

describe('InvoiceForm — ligne depuis un article (AC-4, C-4b-4)', () => {
	it('le code de l’article n’est PAS recopié : la ligne demande la proposition avec `productId`, qui part', async () => {
		listProductsMock.mockResolvedValue({
			items: [
				{
					id: 42, companyId: 1, name: 'Conseil', description: null, unitPrice: '150.00', vatRate: '8.10',
					defaultRevenueAccountId: 3000, vatCodeId: TVARED.id, priceType: 'net', active: true, version: 1,
					createdAt: '', updatedAt: '',
				},
			],
			total: 1, limit: 20, offset: 0,
		});
		proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: null });
		const { getByText, getByTestId } = render(InvoiceForm, { invoice: brouillon([{ vatCodeId: TVA.id }]) });
		await settle();
		await fireEvent.click(getByText('Depuis catalogue'));
		await settle();
		const entree = document.querySelector('[role="dialog"] ul li button') as HTMLElement;
		await fireEvent.click(entree);
		await settle();
		await settle();
		// Le compte de l'article est recopié (16-2b), le code non : la ligne reste sans code.
		expect(proposeMock).toHaveBeenCalledWith(3000, '2026-06-15', { context: 'sale_document', productId: 42 });
		expect((getByTestId('invoice-line-1-vat-code') as HTMLInputElement).value).toBe('Aucune');
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		const sent = updateInvoiceMock.mock.calls[0][1] as { lines: Record<string, unknown>[] };
		expect(sent.lines[1]).toMatchObject({ vatCodeId: null, productId: 42, priceType: 'net' });
		expect('_productId' in sent.lines[1]).toBe(false);
	});
});

describe('InvoiceForm — avertissements retenus (AC-8)', () => {
	it('les avertissements de la réponse sont retenus pour la fiche, le pays du client posé', async () => {
		updateInvoiceMock.mockResolvedValue({
			id: 7,
			warnings: [{ code: 'VAT_CODE_COUNTRY_MISMATCH', line: 1, details: { case: 'foreign_customer_with_vat_number' } }],
		});
		const { getByTestId } = render(InvoiceForm, { invoice: brouillon([{ vatCodeId: TVA.id }]) });
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(prendre('invoice:7')).toEqual([
			{ code: 'VAT_CODE_COUNTRY_MISMATCH', line: 1, details: { case: 'foreign_customer_with_vat_number' }, country: 'DE' },
		]);
	});
});

describe('InvoiceForm — refus d’enregistrement nommant une ligne (AC-9)', () => {
	it('`VAT_SALE_CODE_EXPECTED` (`details.line`) : le focus va au code de cette ligne', async () => {
		updateInvoiceMock.mockRejectedValue({
			code: 'VAT_SALE_CODE_EXPECTED',
			status: 400,
			message: 'Ligne 1 : code d’achat sur une vente.',
			details: { line: 1, vatCodeId: TVA.id },
		});
		const { getByTestId } = render(InvoiceForm, { invoice: brouillon([{ vatCodeId: TVA.id }]) });
		await settle();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await settle();
		expect(document.activeElement?.id).toBe('invoice-line-0-vat-code');
	});
});

// Story 86-4b (AC-2) — le sélecteur à une date en TDFN : le code d'activité proposé par le serveur
// (rang « article », `source = "article"`) se place, nommé par son activité (libellé de 86-2) ; à une
// date effective, aucun code d'activité n'est offert. Aucune seconde règle de proposition à l'écran.
describe('InvoiceForm — code d’activité en TDFN (Story 86-4b, AC-2)', () => {
	const ACT = codeDeFixture({
		id: 77,
		code: 'XYZ',
		label: 'Ventes — Conseil',
		kind: 'sale',
		rateCategory: 'normal',
		methods: ['net_tax_rate', 'flat_rate'],
		activityId: 4,
		atDate: { date: '2026-06-15', rate: '8.10', formBox: 303 },
	});
	const TDFN = { subject: true, reason: null, setting: { method: 'net_tax_rate', consideration: 'agreed' } };

	it('date en TDFN, proposition `article` portant un code d’activité : placée, activité nommée', async () => {
		getVatStatusMock.mockResolvedValue(TDFN);
		listVatCodesMock.mockResolvedValue([...JEU, ACT]);
		proposeMock.mockResolvedValue({ vatCodeId: ACT.id, source: 'article', method: 'net_tax_rate' });
		const { getByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await settle();
		await settle();
		expect((getByTestId('invoice-line-0-vat-code') as HTMLInputElement).value).toBe(
			'Selon l’article : Ventes — Conseil, 8,1 % (XYZ · act. 12345 Conseil)',
		);
	});

	it('date effective : aucun code d’activité offert, ni dans les groupes ni dans « Autres codes… »', async () => {
		listVatCodesMock.mockResolvedValue([...JEU, ACT]);
		const { getByTestId, container } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		await settle();
		const champ = getByTestId('invoice-line-0-vat-code') as HTMLInputElement;
		await fireEvent.click(champ);
		await settle();
		const autres = container.querySelector('[data-testid$="-vat-code-others"]');
		if (autres) await fireEvent.mouseDown(autres);
		await settle();
		expect(container.querySelector('[data-testid$="-vat-code-option-XYZ"]')).toBeNull();
		// Sonde : la liste est bien ouverte (un code de vente suisse y est offert).
		expect(container.querySelector('[data-testid$="-vat-code-option-TVA"]')).not.toBeNull();
	});
});

// Story 87-1b (AC-6, site 2) — la mention du mode reçu suit la date du champ, au `statusNow` du
// formulaire : une lecture par date (celle du `VatEntry`), aucune pour une date vide ou incomplète.
describe('InvoiceForm — mention des contre-prestations reçues (87-1b)', () => {
	const RECU = { subject: true, reason: null, setting: { method: 'effective', consideration: 'received' } };
	const CONVENU = { subject: true, reason: null, setting: { method: 'effective', consideration: 'agreed' } };

	it('suit chaque date, une seule lecture par date ; date vide ou incomplète : aucune mention', async () => {
		getVatStatusMock.mockImplementation(async (d: string) => (d.startsWith('2027') ? RECU : CONVENU));
		const { container, queryByTestId } = render(InvoiceForm, { invoice: brouillon([{}]) });
		await settle();
		expect(queryByTestId('vat-received-notice')).toBeNull();
		getVatStatusMock.mockClear();
		await fireEvent.input(champDate(container), { target: { value: '2027-02-01' } });
		await settle();
		expect(queryByTestId('vat-received-notice')?.dataset.piece).toBe('sale');
		expect(getVatStatusMock).toHaveBeenCalledTimes(1);
		await fireEvent.input(champDate(container), { target: { value: '0002-02-01' } });
		await settle();
		expect(queryByTestId('vat-received-notice')).toBeNull();
		await fireEvent.input(champDate(container), { target: { value: '' } });
		await settle();
		expect(queryByTestId('vat-received-notice')).toBeNull();
		expect(getVatStatusMock).toHaveBeenCalledTimes(1);
	});
});
