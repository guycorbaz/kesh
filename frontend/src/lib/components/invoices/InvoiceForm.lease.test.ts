/**
 * Story 80-5c (AC-14, AC-15) — le brouillon d'une facture de loyer : seuls la désignation, le prix et
 * le code TVA d'une ligne enregistrée sans code restent ouverts ; l'écran dit pourquoi. Un brouillon
 * ordinaire est inchangé.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 3000, number: '3000', name: 'Loyers', companyId: 1, accountType: 'Revenue', active: true, role: null, postable: true, parentId: null, version: 1, createdAt: '', updatedAt: '' },
	]),
}));
const updateInvoiceMock = vi.fn();
const getInvoiceMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: async () => ({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000, roundTo5Centimes: false }),
	getInvoice: (id: number) => getInvoiceMock(id),
	createInvoice: vi.fn(),
	updateInvoice: (id: number, req: unknown) => updateInvoiceMock(id, req),
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(async () => ({ id: 1, name: 'Locataire', addressStructured: { country: 'CH' } })),
	listContacts: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 50 })),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => [{ rate: '8.10' }, { rate: '2.60' }, { rate: '0.00' }]),
}));
vi.mock('$lib/features/projects/projects.api', () => ({
	listProjects: vi.fn(async () => [{ id: 4, code: 'P', name: 'Projet', parentId: null, active: true }]),
}));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: vi.fn(async () => ({ items: [], total: 0, limit: 20, offset: 0 })),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: vi.fn(async () => ({ subject: true, reason: null, setting: { method: 'effective' } })),
}));
const proposeMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: vi.fn(async () => JEU),
	proposeVatCode: (...a: unknown[]) => proposeMock(...a),
}));

import InvoiceForm from './InvoiceForm.svelte';
import { champsVerrouilles } from '$lib/features/invoices/lease-lock';
import { aLaDate, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const JEU = aLaDate(jeuSuisse(), '2027-01-01');
const TVA = par(JEU, 'TVA');

const ligne = (id: number, vatCodeId: number | null, vatRate: string) => ({
	id,
	invoiceId: 7,
	position: id,
	lineType: 'priced',
	description: `Loyer ${id}`,
	quantity: '1',
	unitPrice: '1500.00',
	vatRate,
	lineTotal: '1500.00',
	revenueAccountId: 3000,
	vatCodeId,
	leaseNature: 'rent',
	createdAt: '',
});

/** Un brouillon à deux lignes : la première avec son code enregistré, la seconde sans. */
function brouillon(over: Partial<InvoiceResponse> = {}): InvoiceResponse {
	return {
		id: 7,
		companyId: 1,
		contactId: 1,
		invoiceNumber: null,
		status: 'draft',
		date: '2027-01-01',
		dueDate: '2027-01-01',
		paymentTerms: null,
		projectId: null,
		totalAmount: '3000.00',
		version: 1,
		vatRounding: 'per_rate',
		reverseCharge: null,
		reverseChargeProposed: false,
		leaseId: 3,
		leaseKind: 'rent',
		leasePeriodStart: '2027-01-01',
		leasePeriodEnd: '2027-01-31',
		lines: [ligne(1, TVA.id, '8.10'), ligne(2, null, '0.00')],
		...over,
	} as unknown as InvoiceResponse;
}

async function monter(invoice = brouillon()) {
	const r = render(InvoiceForm, { invoice });
	for (let i = 0; i < 3; i++) await new Promise((ok) => setTimeout(ok, 60));
	return r;
}
const EN_TETE = ['invoice-contact', 'invoice-date', 'invoice-due-date', 'invoice-payment-terms', 'invoice-reverse-charge', 'invoice-project'];
const champ = (c: HTMLElement, id: string) => c.querySelector(`#${id}`) as HTMLInputElement;
const rangee = (c: HTMLElement, i: number) =>
	c.querySelectorAll('[data-testid="invoice-lines-table"] tbody > tr.align-top')[i] as HTMLElement;
const entrees = (tr: HTMLElement) => [...tr.querySelectorAll('input[type="text"]:not([role="combobox"])')] as HTMLInputElement[];
const present = (c: HTMLElement, t: string) => c.querySelector(`[data-testid="${t}"]`) !== null;

/** Chaque contrôle de l'AC-14, sur le brouillon affiché. */
function verrouille(c: HTMLElement) {
	for (const id of EN_TETE) expect(champ(c, id).disabled, id).toBe(true);
	expect(present(c, 'invoice-line-remove-0')).toBe(false);
	expect(c.querySelector('[data-move]')).toBeNull();
	expect(present(c, 'invoice-add-comment-line')).toBe(false);
	expect(c.textContent).not.toContain('Ligne libre');
	expect(c.textContent).not.toContain('Depuis catalogue');
	// Réunion avec l'Epic 70 : ni le bouton des prix du catalogue, ni sa zone d'état.
	expect(present(c, 'invoice-catalog-prices-button')).toBe(false);
	expect(present(c, 'invoice-catalog-prices-status')).toBe(false);
	for (const i of [0, 1]) {
		const [description, quantite, prix] = entrees(rangee(c, i));
		expect([description.disabled, quantite.disabled, prix.disabled], `ligne ${i}`).toEqual([false, true, false]);
	}
	expect((rangee(c, 1).querySelector('[data-testid="invoice-line-vat-rate"]') as HTMLSelectElement).disabled).toBe(true);
	expect(champ(c, 'invoice-line-0-vat-code').disabled).toBe(true);
	expect(champ(c, 'invoice-line-1-vat-code').disabled).toBe(false);
	const comptes = [...c.querySelectorAll('input[aria-label^="Compte de produit"]')] as HTMLInputElement[];
	expect(comptes.map((x) => x.disabled)).toEqual([true, true]);
}

beforeEach(() => {
	vi.clearAllMocks();
	proposeMock.mockResolvedValue({ vatCodeId: null, source: null, method: null });
	updateInvoiceMock.mockResolvedValue({ id: 7, warnings: [] });
});

describe('champsVerrouilles', () => {
	it('un brouillon ordinaire n’a aucun verrou', () => {
		for (const f of [null, undefined, {}, { leaseId: null }]) {
			expect(champsVerrouilles(f, { _codeSource: 'read' })).toEqual({ facture: false, code: false });
		}
	});
	it('une facture de loyer verrouille tout, et le code s’il était enregistré', () => {
		const f = { leaseId: 3 };
		expect(champsVerrouilles(f)).toEqual({ facture: true, code: false });
		expect(champsVerrouilles(f, { _codeSource: 'read' }).code).toBe(true);
		for (const s of ['proposed', 'chosen', undefined] as const) {
			expect(champsVerrouilles(f, { _codeSource: s }).code, String(s)).toBe(false);
		}
	});
});

describe('le brouillon d’une facture de loyer', () => {
	it('éteint ce qui vient de la fiche, et dit pourquoi', async () => {
		const { container, getByTestId } = await monter();
		verrouille(container);
		expect(getByTestId('invoice-lease-note').textContent).toContain('Cette facture vient des « Loyers du mois »');
		// Nouvel onglet, et dit : le prix en cours de saisie reste.
		const lien = getByTestId('invoice-lease-note-link');
		expect([lien.getAttribute('href'), lien.getAttribute('target')]).toEqual(['/leases/3', '_blank']);
		expect(lien.textContent).toContain('nouvel onglet');
	});

	it('enregistrer sans rien changer renvoie les valeurs lues, autoliquidation `null` comprise', async () => {
		const { getByTestId } = await monter();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await vi.waitFor(() => expect(updateInvoiceMock).toHaveBeenCalled());
		const corps = updateInvoiceMock.mock.calls[0][1];
		expect(corps).toMatchObject({ contactId: 1, date: '2027-01-01', dueDate: '2027-01-01', projectId: null, reverseCharge: null });
		expect(corps.paymentTerms ?? null).toBeNull();
		expect(corps.lines.map((l: Record<string, unknown>) => [l.vatCodeId ?? null, l.vatRate, l.revenueAccountId])).toEqual([
			[TVA.id, '8.10', 3000],
			[null, '0.00', 3000],
		]);
	});

	it('le code d’une ligne sans code se propose et s’applique ; retiré, le taux enregistré revient', async () => {
		proposeMock.mockResolvedValue({ vatCodeId: TVA.id, source: 'account', method: 'effective' });
		const { container, getByTestId } = await monter();
		// La ligne déjà codée ne se propose jamais.
		expect(present(container, 'invoice-line-vat-proposal-apply-0')).toBe(false);
		await fireEvent.click(getByTestId('invoice-line-vat-proposal-apply-1'));
		await new Promise((ok) => setTimeout(ok, 60));
		expect(champ(container, 'invoice-line-1-vat-code').disabled, 'il se change jusqu’à l’enregistrement').toBe(false);
		await fireEvent.click(champ(container, 'invoice-line-1-vat-code'));
		await fireEvent.mouseDown(getByTestId('invoice-line-1-vat-code-none'));
		await new Promise((ok) => setTimeout(ok, 60));
		expect((getByTestId('invoice-line-vat-rate') as HTMLSelectElement).value).toBe('0.00');
	});

	it('« Revenir à la proposition » ne s’affiche pas', async () => {
		const { container } = await monter(brouillon({ reverseCharge: true }));
		expect(champ(container, 'invoice-reverse-charge').checked).toBe(true);
		expect(present(container, 'invoice-reverse-charge-reset')).toBe(false);
	});

	it('reste verrouillé après « Recharger » sur un conflit de version', async () => {
		updateInvoiceMock.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'x' });
		getInvoiceMock.mockResolvedValue(brouillon({ version: 2, paymentTerms: '30 jours' }));
		const { container, getByTestId, findByText } = await monter();
		await fireEvent.click(getByTestId('create-invoice-button'));
		await fireEvent.click(await findByText('Recharger'));
		await new Promise((ok) => setTimeout(ok, 150));
		expect(getInvoiceMock).toHaveBeenCalled();
		verrouille(container);
	});
});

it('un brouillon ordinaire reste entièrement ouvert', async () => {
	const { container } = await monter(brouillon({ leaseId: null, leaseKind: null }));
	for (const id of EN_TETE) expect(champ(container, id).disabled, id).toBe(false);
	expect(entrees(rangee(container, 0)).every((e) => !e.disabled)).toBe(true);
	expect(champ(container, 'invoice-line-0-vat-code').disabled).toBe(false);
	for (const t of ['invoice-line-remove-0', 'invoice-add-comment-line']) expect(present(container, t), t).toBe(true);
	expect(present(container, 'invoice-lease-note')).toBe(false);
});
