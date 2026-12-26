/**
 * Story 85-6b2 (AC-1, AC-7) — la case « Autoliquidation par le preneur » du formulaire de facture :
 *
 * - toujours présente, à côté des conditions de paiement, même sans colonne *Code* (M14) ;
 * - proposée par le miroir (`proposerAutoliquidation`) d'après les codes des lignes et le client ;
 *   tant que la liste des codes ou le contact ne sont pas résolus, la proposition reçue du serveur
 *   (`reverseChargeProposed`) — un code de ligne absent de la liste compris (L1) ;
 * - note « proposée » seulement pour une proposition positive suivie (M17) ; lien « Revenir à la
 *   proposition » seulement quand il changerait la case (M19), bouton qui n'envoie pas le formulaire ;
 * - charge utile `null` tant que la case n'est pas touchée, `true`/`false` ensuite (M13) ;
 * - choix remis à la valeur du serveur par le rechargement d'un conflit (M16) ;
 * - aucun geste pendant le gel de la saisie (issue inconnue d'une création, 75-2).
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
		{ id: 3000, number: '3000', name: 'Ventes', companyId: 1, accountType: 'Revenue', active: true, role: null, postable: true, parentId: null, version: 1, createdAt: '', updatedAt: '' },
	]),
}));
const updateInvoiceMock = vi.fn();
const createInvoiceMock = vi.fn();
const getInvoiceMock = vi.fn();
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: async () => ({ defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000, roundTo5Centimes: false }),
	getInvoice: (id: number) => getInvoiceMock(id),
	createInvoice: (req: unknown) => createInvoiceMock(req),
	updateInvoice: (id: number, req: unknown) => updateInvoiceMock(id, req),
}));
const getContactMock = vi.fn();
const listContactsMock = vi.fn();
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: (id: number) => getContactMock(id),
	listContacts: (q: unknown) => listContactsMock(q),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => [{ rate: '8.10' }, { rate: '2.60' }, { rate: '0.00' }]),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: vi.fn(async () => ({ items: [], total: 0, limit: 20, offset: 0 })),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
const getVatStatusMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (d: string) => getVatStatusMock(d),
}));
const listVatCodesMock = vi.fn();
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (d?: string) => listVatCodesMock(d),
	proposeVatCode: vi.fn(async () => ({ vatCodeId: null, source: null, method: null })),
}));

import InvoiceForm from './InvoiceForm.svelte';
import { aLaDate, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');
/** Le code à l'attribut, retrouvé par son attribut (jamais par son nom). */
const DEDIE = JEU.find((c) => c.reverseCharge === true)!;
const TVA = par(JEU, 'TVA');
const INSCRITE = { subject: true, reason: null, setting: { method: 'effective' } };
const NON_INSCRITE = { subject: false, reason: 'not_registered', setting: null };
const CLIENT_DE = { id: 1, name: 'Kunde GmbH', addressStructured: { country: 'DE' }, vatNumber: 'DE123456789' };
const CLIENT_CH = { id: 1, name: 'Client SA', addressStructured: { country: 'CH' }, vatNumber: 'CHE-123.456.789' };

function brouillon(over: Partial<InvoiceResponse> & { codeId?: number | null; rate?: string } = {}): InvoiceResponse {
	const { codeId = DEDIE.id, rate = '0.00', ...reste } = over;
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
		reverseCharge: null,
		reverseChargeProposed: true,
		lines: [
			{
				id: 1,
				invoiceId: 7,
				position: 0,
				description: 'Conseil',
				quantity: '1',
				unitPrice: '100.00',
				vatRate: rate,
				lineTotal: '100.00',
				revenueAccountId: null,
				vatCodeId: codeId,
				createdAt: '',
			},
		],
		...reste,
	} as unknown as InvoiceResponse;
}

async function settle() {
	await new Promise((r) => setTimeout(r, 60));
}

const caseRc = (c: HTMLElement) => c.querySelector('[data-testid="invoice-reverse-charge"]') as HTMLInputElement;
const note = (c: HTMLElement) => c.querySelector('[data-testid="invoice-reverse-charge-proposed"]');
const lien = (c: HTMLElement) => c.querySelector('[data-testid="invoice-reverse-charge-reset"]') as HTMLButtonElement | null;

async function envoyer(c: HTMLElement): Promise<Record<string, unknown>> {
	await fireEvent.click(c.querySelector('[data-testid="create-invoice-button"]')!);
	await settle();
	const appels = updateInvoiceMock.mock.calls;
	return appels[appels.length - 1][1] as Record<string, unknown>;
}

beforeEach(() => {
	vi.clearAllMocks();
	getVatStatusMock.mockResolvedValue(INSCRITE);
	listVatCodesMock.mockResolvedValue(JEU);
	getContactMock.mockResolvedValue(CLIENT_DE);
	listContactsMock.mockResolvedValue({ items: [], total: 0, offset: 0, limit: 50 });
	updateInvoiceMock.mockResolvedValue({ id: 7, warnings: [] });
});

describe('InvoiceForm — case d’autoliquidation (AC-1)', () => {
	it('code dédié, client allemand avec numéro : cochée, « proposée », aucun lien ; envoyée `null`', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseChargeProposed: false }) });
		await settle();
		await settle();
		const c = caseRc(container);
		expect(c.checked).toBe(true);
		// Case reliée à son libellé (charte AC3).
		expect(container.querySelector(`label[for="${c.id}"]`)?.textContent).toContain('Autoliquidation par le preneur');
		expect(note(container)?.textContent).toContain('Proposée d’après le code et le client');
		expect(lien(container)).toBeNull();
		const corps = await envoyer(container);
		expect(corps).toHaveProperty('reverseCharge', null);
	});

	it('décochée par l’utilisateur : envoyée `false`, lien visible, note retirée', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillon() });
		await settle();
		await settle();
		await fireEvent.click(caseRc(container));
		expect(caseRc(container).checked).toBe(false);
		expect(note(container)).toBeNull();
		const l = lien(container)!;
		expect(l.textContent).toContain('Revenir à la proposition');
		expect(l.getAttribute('type')).toBe('button');
		expect((await envoyer(container)).reverseCharge).toBe(false);
	});

	it('« Revenir à la proposition » remet `null` sans envoyer le formulaire', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillon() });
		await settle();
		await settle();
		await fireEvent.click(caseRc(container));
		await fireEvent.click(lien(container)!);
		await settle();
		expect(updateInvoiceMock).not.toHaveBeenCalled();
		expect(caseRc(container).checked).toBe(true);
		expect(lien(container)).toBeNull();
		expect(note(container)).not.toBeNull();
		expect((await envoyer(container)).reverseCharge).toBeNull();
	});

	it('cochée à la main sans proposition : envoyée `true`, lien visible', async () => {
		getContactMock.mockResolvedValue(CLIENT_CH);
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseChargeProposed: false }) });
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(false);
		await fireEvent.click(caseRc(container));
		expect(lien(container)).not.toBeNull();
		expect((await envoyer(container)).reverseCharge).toBe(true);
	});

	it('rien n’est proposé : case décochée, ni note ni lien (M17)', async () => {
		getContactMock.mockResolvedValue(CLIENT_CH);
		const { container } = render(InvoiceForm, { invoice: brouillon({ codeId: TVA.id, rate: '8.10', reverseChargeProposed: false }) });
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(false);
		expect(note(container)).toBeNull();
		expect(lien(container)).toBeNull();
	});

	it('brouillon à choix du serveur égal à la proposition : cochée, aucun lien (M19) ; envoyé tel quel', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseCharge: true }) });
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(true);
		expect(note(container)).toBeNull();
		expect(lien(container)).toBeNull();
		expect((await envoyer(container)).reverseCharge).toBe(true);
	});

	it('brouillon dévalidé à case `false` sans proposition : décochée, ni lien ni note', async () => {
		getContactMock.mockResolvedValue(CLIENT_CH);
		const { container } = render(InvoiceForm, {
			invoice: brouillon({ codeId: TVA.id, rate: '8.10', reverseCharge: false, reverseChargeProposed: undefined }),
		});
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(false);
		expect(lien(container)).toBeNull();
		expect(note(container)).toBeNull();
		expect((await envoyer(container)).reverseCharge).toBe(false);
	});

	it('la proposition suit le client : le lien reparaît quand le choix s’en écarte', async () => {
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseCharge: false, reverseChargeProposed: false }) });
		await settle();
		await settle();
		// Choix `false`, proposition vraie (client DE avec numéro, code dédié) : lien.
		expect(lien(container)).not.toBeNull();
	});

	it('revue P1, L2 — changer de client après le montage : la case, la note et le lien suivent', async () => {
		const SUISSE = { ...CLIENT_CH, id: 2 };
		const ALLEMAND = { ...CLIENT_DE, id: 3 };
		getContactMock.mockResolvedValue(SUISSE);
		const { container } = render(InvoiceForm, { invoice: brouillon({ contactId: 2, reverseChargeProposed: false }) });
		await settle();
		await settle();
		// Client suisse, code dédié : rien n'est proposé.
		expect(caseRc(container).checked).toBe(false);
		expect(note(container)).toBeNull();
		const choisir = async (contact: typeof SUISSE) => {
			const champ = container.querySelector('input[role="combobox"]') as HTMLInputElement;
			listContactsMock.mockResolvedValueOnce({ items: [contact], total: 1, offset: 0, limit: 50 });
			// Choix sans frappe (patron d'`InvoiceForm.test.ts`) : blur, focus (recherche vide), option.
			await fireEvent.blur(champ);
			await fireEvent.focus(champ);
			await settle();
			const option = container.querySelector('[role="option"]') as HTMLElement | null;
			expect(option, 'la liste doit proposer le client').toBeTruthy();
			await fireEvent.mouseDown(option!);
			await settle();
		};
		await choisir(ALLEMAND);
		// Client allemand avec numéro : proposée, cochée, note.
		expect(caseRc(container).checked).toBe(true);
		expect(note(container)).not.toBeNull();
		expect(lien(container)).toBeNull();
		// L'utilisateur décoche : le choix s'écarte de la proposition, le lien paraît.
		await fireEvent.click(caseRc(container));
		expect(lien(container)).not.toBeNull();
		// Retour au client suisse : la proposition redevient fausse, le choix `false` l'égale, le lien part.
		await choisir(SUISSE);
		expect(caseRc(container).checked).toBe(false);
		expect(lien(container)).toBeNull();
		expect((await envoyer(container)).contactId).toBe(2);
	});

	it('revue P1, L2 — liste des codes non chargée : repli sur `reverseChargeProposed` (mutation : retirer la garde `loaded`)', async () => {
		getContactMock.mockResolvedValue(CLIENT_CH);
		listVatCodesMock.mockReturnValue(new Promise(() => {}));
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseChargeProposed: true }) });
		await settle();
		await settle();
		// Client suisse : le miroir dirait `false` ; la liste en attente laisse la proposition du serveur.
		expect(caseRc(container).checked).toBe(true);
		expect(note(container)).not.toBeNull();
	});

	it('revue P1, L2 — sonde : même brouillon, liste chargée, le miroir l’emporte (`false`)', async () => {
		getContactMock.mockResolvedValue(CLIENT_CH);
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseChargeProposed: true }) });
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(false);
	});

	it('contact non résolu : repli sur `reverseChargeProposed` (pas de clignotement)', async () => {
		getContactMock.mockReturnValue(new Promise(() => {}));
		const { container } = render(InvoiceForm, { invoice: brouillon({ reverseChargeProposed: true }) });
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(true);
		expect(note(container)).not.toBeNull();
	});

	it('code de ligne absent de la liste : non résolu, repli sur `reverseChargeProposed` (L1)', async () => {
		getContactMock.mockResolvedValue(CLIENT_CH);
		const { container } = render(InvoiceForm, { invoice: brouillon({ codeId: 999, reverseChargeProposed: true }) });
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(true);
	});

	it('société non inscrite, sans colonne *Code* : la case est là (M14)', async () => {
		getVatStatusMock.mockResolvedValue(NON_INSCRITE);
		const { container } = render(InvoiceForm, {
			invoice: brouillon({ codeId: null, rate: '0.00', reverseChargeProposed: false }),
		});
		await settle();
		await settle();
		expect(container.querySelectorAll('[data-testid="invoice-lines-table"] thead th').length).toBe(7);
		expect(caseRc(container)).not.toBeNull();
		await fireEvent.click(caseRc(container));
		expect((await envoyer(container)).reverseCharge).toBe(true);
	});

	// Story 86-4b (C-4b-9) — en année TDFN convenue, la case reste affichée et cochable ; l'avis de
	// méthode n'en dit rien.
	it('année TDFN : la case reste affichée et cochable, l’avis n’en parle pas (C-4b-9)', async () => {
		getVatStatusMock.mockResolvedValue({
			subject: true,
			reason: null,
			setting: { method: 'net_tax_rate', consideration: 'agreed' },
		});
		const { container } = render(InvoiceForm, {
			invoice: brouillon({ codeId: null, rate: '8.10', reverseChargeProposed: false }),
		});
		await settle();
		await settle();
		const avis = container.querySelector('[data-testid="vat-method-notice-sale"]');
		expect(avis).not.toBeNull();
		expect(avis!.textContent!.toLowerCase()).not.toContain('autoliquidation');
		expect(caseRc(container)).not.toBeNull();
		expect(caseRc(container).disabled).toBe(false);
		await fireEvent.click(caseRc(container));
		expect((await envoyer(container)).reverseCharge).toBe(true);
	});

	it('rechargement après un conflit de version : le choix reprend la valeur du serveur (M16)', async () => {
		updateInvoiceMock.mockRejectedValueOnce({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' });
		getInvoiceMock.mockResolvedValue(brouillon({ version: 2, reverseCharge: null }));
		const { container, getByText } = render(InvoiceForm, { invoice: brouillon() });
		await settle();
		await settle();
		await fireEvent.click(caseRc(container));
		await fireEvent.click(container.querySelector('[data-testid="create-invoice-button"]')!);
		await settle();
		await fireEvent.click(getByText('Recharger'));
		await settle();
		await settle();
		expect(caseRc(container).checked).toBe(true);
		const corps = await envoyer(container);
		expect(corps.reverseCharge).toBeNull();
		expect(corps.version).toBe(2);
	});
});

describe('InvoiceForm — case d’autoliquidation, création (AC-1)', () => {
	it('création sans client : case montrée, décochée, ni note ni lien', async () => {
		const { container } = render(InvoiceForm);
		await settle();
		expect(caseRc(container).checked).toBe(false);
		expect(note(container)).toBeNull();
		expect(lien(container)).toBeNull();
	});

	it('saisie gelée (issue inconnue d’une création) : case et lien inactifs, aucun geste n’écrit le choix', async () => {
		createInvoiceMock.mockRejectedValueOnce({ code: 'INTERNAL_ERROR', status: 500, message: 'boum' });
		const { container } = render(InvoiceForm);
		await settle();
		// Choisir un client (sans frappe : focus, puis option).
		const champ = container.querySelector('input[role="combobox"]') as HTMLInputElement;
		listContactsMock.mockResolvedValueOnce({ items: [CLIENT_CH], total: 1, offset: 0, limit: 50 });
		await fireEvent.focus(champ);
		await settle();
		await fireEvent.mouseDown(container.querySelector('[role="option"]')!);
		await settle();
		const description = container.querySelector('[data-testid="invoice-lines-table"] tbody tr input[type="text"]') as HTMLInputElement;
		await fireEvent.input(description, { target: { value: 'Prestation' } });
		await fireEvent.click(caseRc(container));
		expect(caseRc(container).checked).toBe(true);
		await fireEvent.submit(container.querySelector('form')!);
		await settle();
		expect(container.querySelector('[data-testid="invoice-unknown-outcome"]')).not.toBeNull();
		expect(caseRc(container).matches(':disabled')).toBe(true);
		expect(lien(container)?.matches(':disabled')).toBe(true);
		// Un clic forcé (événement direct) n'écrit rien : la garde du gestionnaire.
		await fireEvent.click(lien(container)!);
		await fireEvent.change(caseRc(container), { target: { checked: false } });
		expect(caseRc(container).checked).toBe(true);
		expect(lien(container)).not.toBeNull();
	});
});
