/**
 * Story v017-4b (#849, AC-23) — la page `/supplier-invoices/[id]/edit` : un brouillon
 * pré-rempli, enregistré par `PUT` avec la version lue ; le mode « document avec QR »
 * seulement pour une facture NÉE de la complétion d'un document à QR ; le scan caché dès
 * que la facture a un document.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape (M34, M35). Patron des
 * `*-page.test.ts` : mocks hoistés AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type {
	SupplierInvoiceResponse,
	SupplierInvoiceSourceDocument,
	SupplierInvoiceSourceQr,
} from '$lib/features/supplier-invoices/supplier-invoices.types';

const gotoMock = vi.fn();
vi.mock('$app/navigation', () => ({ goto: (u: string) => gotoMock(u) }));
vi.mock('$app/state', () => ({
	page: { params: { id: '9' }, url: new URL('http://localhost/supplier-invoices/9/edit') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
const notifySuccess = vi.fn();
const notifyWarning = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: (m: string) => notifySuccess(m),
	notifyWarning: (m: string) => notifyWarning(m),
	notifyInfo: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));

const getMock = vi.fn();
const updateMock = vi.fn();
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	getSupplierInvoice: (id: number) => getMock(id),
	updateSupplierInvoice: (id: number, req: unknown) => updateMock(id, req),
	scanQrSupplierInvoice: vi.fn(),
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: vi.fn(async () => ({
		items: [
			{
				id: 1,
				name: 'Dubarde SA',
				isSupplier: true,
				addressStructured: { street: '', building: '', postalCode: '', city: '', country: 'CH' },
			},
		],
		total: 1,
		limit: 200,
		offset: 0,
	})),
	getContact: vi.fn(),
	createContact: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 40, number: '4000', name: 'Achats', accountType: 'Expense', active: true, postable: true },
	]),
}));
// Story tva1-2b (#395, AC-3, AC-7) : la page charge les taux à la date de la facture par le
// store (vrai), qui appelle l'API (moquée) ; le cache, de module, est vidé avant chaque test.
const listVatRatesMock = vi.fn();
vi.mock('$lib/features/vat-rates/vat-rates.api', () => ({
	listVatRates: (h?: boolean, d?: string) => listVatRatesMock(h, d),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
// Story 85-7b (AC-1, AC-2) : le formulaire lit le statut TVA et les codes de la date ; société non
// inscrite, sans code.
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: vi.fn(async () => ({ subject: false, reason: 'not_registered', registration: null, setting: null })),
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: vi.fn(async () => []),
	proposeVatCode: vi.fn(async () => ({ vatCodeId: null, source: null, method: null })),
}));

import Page from './+page.svelte';
import { resetVatRatesCache } from '$lib/features/vat-rates/vat-rates.store.svelte';
import { listProjects } from '$lib/features/projects/projects.api';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

const QR: SupplierInvoiceSourceQr = {
	creditorIban: 'CH4431999123000889012',
	isQrIban: true,
	referenceType: 'QRR',
	referenceValue: '210000000003139471430009017',
	amount: '100.00',
	currency: 'CHF',
	creditorName: 'Dubarde SA',
	creditorAddressType: 'S',
	creditorLine1: 'Rue du Lac',
	creditorLine2: '12',
	creditorPostalCode: '1000',
	creditorTown: 'Lausanne',
	creditorCountry: 'CH',
};

function doc(over: Partial<SupplierInvoiceSourceDocument>): SupplierInvoiceSourceDocument {
	return {
		importedSupplierInvoiceId: 7,
		originalFilename: 'facture.pdf',
		mimeType: 'application/pdf',
		byteSize: 10,
		linkOrigin: 'completion',
		qr: QR,
		...over,
	};
}

function draft(partial: Partial<SupplierInvoiceResponse> = {}): SupplierInvoiceResponse {
	return {
		id: 9,
		contactId: 1,
		supplierInvoiceNumber: 'FF-9',
		internalNumber: null,
		status: 'draft',
		invoiceDate: '2026-05-10',
		dueDate: null,
		totalAmount: '100.00',
		creditorIban: 'CH9300762011623852957',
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
		version: 5,
		createdAt: '2026-05-10T00:00:00',
		lines: [
			{
				position: 0,
				description: 'Fourniture',
				quantity: '1.0000',
				unitPrice: '100.0000',
				vatRate: '0.00',
				lineTotal: '100.00',
				expenseAccountId: 40,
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
	getMock.mockReset();
	updateMock.mockReset();
	resetVatRatesCache();
	listVatRatesMock.mockReset();
	listVatRatesMock.mockResolvedValue([]);
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('page d’édition d’un brouillon', () => {
	// Story tva1-2b (#395, AC-3, validation P6, L-1) : les taux se chargent à la date de la
	// facture, après une SEULE lecture de la facture ; le formulaire les relit au montage,
	// servis par le cache.
	it('taux chargés à la date de la facture, la facture lue une fois', async () => {
		getMock.mockResolvedValue(draft());
		const { findByTestId } = render(Page);
		await findByTestId('supplier-invoice-form');
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(listVatRatesMock).toHaveBeenCalledWith(false, '2026-05-10');
		expect(listVatRatesMock).toHaveBeenCalledTimes(1);
	});

	it('une facture qui n’est pas brouillon renvoie à sa fiche, avec un message', async () => {
		getMock.mockResolvedValue(draft({ status: 'open', purchaseJournalEntryId: 41 }));
		render(Page);
		await waitFor(() => expect(gotoMock).toHaveBeenCalledWith('/supplier-invoices/9'));
		expect(notifyWarning).toHaveBeenCalled();
	});

	it('sans document : formulaire pré-rempli, scan offert ; Enregistrer envoie le PUT avec la version lue', async () => {
		getMock.mockResolvedValue(draft());
		updateMock.mockResolvedValue(draft({ version: 6 }));
		const { findByTestId, getByTestId } = render(Page);
		await findByTestId('supplier-invoice-form');
		expect(getByTestId('supplier-invoice-scan-btn')).not.toBeNull();
		expect((getByTestId('supplier-invoice-line-unit-price') as HTMLInputElement).value).toBe('100.00');
		await fireEvent.input(getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '99,95' },
		});
		await fireEvent.click(getByTestId('supplier-invoice-submit'));
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
		const [id, req] = updateMock.mock.calls[0];
		expect(id).toBe(9);
		expect(req.version).toBe(5);
		expect(req.lines[0].unitPrice).toBe('99.95');
		expect(req.creditorIban).toBe('CH9300762011623852957');
		await waitFor(() => expect(gotoMock).toHaveBeenCalledWith('/supplier-invoices/9'));
		expect(notifySuccess).toHaveBeenCalled();
	});

	it('née de la complétion d’un document à QR : coordonnées du QR en lecture seule, aucun envoi de coordonnées, pas de scan', async () => {
		getMock.mockResolvedValue(
			draft({
				creditorIban: null,
				creditorQrIban: QR.creditorIban,
				paymentReference: QR.referenceValue,
				sourceDocument: doc({ linkOrigin: 'completion' }),
			}),
		);
		updateMock.mockResolvedValue(draft());
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await findByTestId('supplier-invoice-qr-locked');
		expect((getByTestId('supplier-invoice-iban') as HTMLInputElement).readOnly).toBe(true);
		expect((getByTestId('supplier-invoice-iban') as HTMLInputElement).value).toBe(QR.creditorIban);
		expect(queryByTestId('supplier-invoice-scan-btn')).toBeNull();
		await fireEvent.click(getByTestId('supplier-invoice-submit'));
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(1));
		const req = updateMock.mock.calls[0][1];
		for (const k of ['creditorIban', 'creditorQrIban', 'paymentReference', 'expectedPaymentAmount']) {
			expect(k in req, k).toBe(false);
		}
	});

	it('document joint après coup, même avec QR : saisie libre, sans mode QR (M34) ni scan (M35)', async () => {
		getMock.mockResolvedValue(draft({ sourceDocument: doc({ linkOrigin: 'attachment' }) }));
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await findByTestId('supplier-invoice-form');
		expect(queryByTestId('supplier-invoice-qr-locked')).toBeNull();
		expect(queryByTestId('supplier-invoice-scan-btn')).toBeNull();
		const iban = getByTestId('supplier-invoice-iban') as HTMLInputElement;
		expect(iban.readOnly).toBe(false);
		expect(iban.value).toBe('CH9300762011623852957');
	});

	it('lien antérieur à la 0.17.0 (`linkOrigin` nul) : saisie libre, sans scan', async () => {
		getMock.mockResolvedValue(draft({ sourceDocument: doc({ linkOrigin: null }) }));
		const { findByTestId, queryByTestId } = render(Page);
		await findByTestId('supplier-invoice-form');
		expect(queryByTestId('supplier-invoice-qr-locked')).toBeNull();
		expect(queryByTestId('supplier-invoice-scan-btn')).toBeNull();
	});

	it('née d’un document SANS QR : tout se saisit, sans scan (M35)', async () => {
		getMock.mockResolvedValue(
			draft({ sourceDocument: doc({ linkOrigin: 'completion', qr: null }) }),
		);
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		await findByTestId('supplier-invoice-form');
		expect(queryByTestId('supplier-invoice-qr-locked')).toBeNull();
		expect(queryByTestId('supplier-invoice-scan-btn')).toBeNull();
		expect((getByTestId('supplier-invoice-iban') as HTMLInputElement).readOnly).toBe(false);
		// La date de la facture reste celle du brouillon (l'initial prime).
		expect((getByTestId('supplier-invoice-date') as HTMLInputElement).value).toBe('2026-05-10');
	});

	// Revue P1 (B-7) : un projet archivé n'est offert que s'il est celui du brouillon.
	it('les projets archivés ne sont offerts que s’ils sont celui du brouillon', async () => {
		const p = (id: number, code: string, archived: boolean) => ({
			id,
			parentId: null,
			code,
			name: code,
			description: null,
			archived,
			startDate: null,
			endDate: null,
			version: 1,
			createdAt: '2026-01-01T00:00:00',
		});
		vi.mocked(listProjects).mockResolvedValueOnce([
			p(1, 'ACTIF', false),
			p(2, 'ARCHIVE-DU-BROUILLON', true),
			p(3, 'ARCHIVE-AUTRE', true),
		]);
		getMock.mockResolvedValue(draft({ projectId: 2 }));
		const { findByTestId } = render(Page);
		const sel = (await findByTestId('supplier-invoice-project')) as HTMLSelectElement;
		const codes = [...sel.options].map((o) => o.textContent ?? '');
		expect(codes.some((c) => c.includes('ACTIF'))).toBe(true);
		expect(codes.some((c) => c.includes('ARCHIVE-DU-BROUILLON'))).toBe(true);
		expect(codes.some((c) => c.includes('ARCHIVE-AUTRE'))).toBe(false);
		expect(sel.value).toBe('2');
		// Story v0174-correctifs-3 (#872, AC-3.11) : l'archivé porte la marque, l'actif non.
		expect(codes.find((c) => c.includes('ARCHIVE-DU-BROUILLON'))).toContain('(archivé)');
		expect(codes.find((c) => c.includes('ACTIF'))).not.toContain('(archivé)');
	});

	// Story v0174-correctifs-3 (#872, AC-3.10) — le projet du brouillon est un enfant archivé
	// dont la racine est archivée aussi (donc écartée) : il reste affiché, marqué, et
	// sélectionné ; la racine n'est pas offerte.
	it('un sous-projet archivé sous une racine archivée reste affiché et sélectionné (MC-872)', async () => {
		const p = (id: number, code: string, archived: boolean, parentId: number | null) => ({
			id,
			parentId,
			code,
			name: code,
			description: null,
			archived,
			startDate: null,
			endDate: null,
			version: 1,
			createdAt: '2026-01-01T00:00:00',
		});
		vi.mocked(listProjects).mockResolvedValueOnce([
			p(1, 'R', true, null),
			p(2, 'R-E', true, 1),
			p(3, 'A', false, null),
		]);
		getMock.mockResolvedValue(draft({ projectId: 2 }));
		const { findByTestId } = render(Page);
		const sel = (await findByTestId('supplier-invoice-project')) as HTMLSelectElement;
		const labels = [...sel.options].map((o) => o.textContent ?? '');
		const enfant = labels.find((l) => l.includes('R-E'));
		expect(enfant).toBeDefined();
		expect(enfant).toContain('(archivé)');
		expect(labels.some((l) => /^\s*R — R/.test(l))).toBe(false);
		await waitFor(() => expect(sel.value).toBe('2'));
	});
});

// ---------------------------------------------------------------------------
// Story 48-12b (#975 ; table A, E5, E6 variante « modification »)
// ---------------------------------------------------------------------------

describe('page d’édition — doublon et issue inconnue (Story 48-12b)', () => {
	it('E6 : PUT perdu → texte, lien vers la fiche (nouvel onglet) et libellé de la variante « modification » ; la reprise n’envoie rien', async () => {
		getMock.mockResolvedValue(draft());
		updateMock.mockRejectedValue({ code: 'NETWORK_ERROR', status: 0, message: 'Réseau indisponible' });
		const v = render(Page);
		await v.findByTestId('supplier-invoice-form');
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-unknown-outcome');
		// Mutation « texte de création à la modification ».
		expect(v.getByTestId('supplier-invoice-unknown-outcome-text').textContent).toBe(
			'La modification a peut-être été enregistrée. Vérifiez sur la fiche si votre modification a été enregistrée ; si oui, rechargez cette page avant de modifier encore.',
		);
		const link = v.getByTestId('supplier-invoice-unknown-outcome-link');
		expect(link.getAttribute('href')).toBe('/supplier-invoices/9');
		expect(link.getAttribute('target')).toBe('_blank');
		expect(v.getByTestId('supplier-invoice-resume-entry').textContent?.trim()).toBe(
			'J’ai vérifié, elle n’a pas été enregistrée — reprendre la saisie',
		);
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(true);
		await fireEvent.click(v.getByTestId('supplier-invoice-resume-entry'));
		expect(updateMock).toHaveBeenCalledTimes(1);
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(false);
		expect(gotoMock).not.toHaveBeenCalled();
	});

	it('E5 : doublon probable → confirmation renvoie le corps gardé (version comprise) avec le drapeau, une fois', async () => {
		getMock.mockResolvedValue(draft());
		updateMock.mockRejectedValueOnce({
			code: 'SUPPLIER_INVOICE_PROBABLE_DUPLICATE',
			status: 409,
			message: 'x',
			details: { supplierInvoiceId: 3, internalNumber: 'FF-2026-003', status: 'open', confirmable: true },
		});
		updateMock.mockResolvedValueOnce(draft({ version: 6 }));
		const v = render(Page);
		await v.findByTestId('supplier-invoice-form');
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-probable-duplicate');
		await fireEvent.click(v.getByTestId('supplier-invoice-confirm-not-duplicate'));
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
		expect(updateMock.mock.calls[1][1]).toEqual({ ...updateMock.mock.calls[0][1], confirmNotDuplicate: true });
		expect(updateMock.mock.calls[1][1].version).toBe(5);
	});
});

// ---------------------------------------------------------------------------
// Story 73-1c (#986, D3, D8, AC4, AC4b, AC5) — après un refus de version, la page relit
// la facture, juge (plus un brouillon / déjà enregistrée / modifiée) et le dit, sans
// jamais remplacer la saisie ni nommer une valeur.
//
// ⚠️ Chaque test nomme la mutation (M5 à M24 de la fiche, numérotation locale) qu'il tue.
// ---------------------------------------------------------------------------

const CONFLICT = { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Conflit de version' };
const ILLEGAL = { code: 'ILLEGAL_STATE_TRANSITION', status: 409, message: 'Transition d’état interdite' };

/** Les libellés des `<li>` de l'encart « modifiée depuis son ouverture ». */
function changedItems(v: { getByTestId: (id: string) => HTMLElement }): string[] {
	return [...v.getByTestId('supplier-invoice-edit-changed').querySelectorAll('li')].map(
		(li) => li.textContent?.trim() ?? '',
	);
}

async function openForm() {
	const v = render(Page);
	await v.findByTestId('supplier-invoice-form');
	return v;
}

describe('page d’édition — relecture après un refus de version (#986)', () => {
	it('409 puis saisie égale à l’enregistré : avis « déjà enregistrée », lien, formulaire figé, un seul PUT (M15, M5)', async () => {
		getMock.mockResolvedValueOnce(draft()).mockResolvedValueOnce(draft({ version: 6 }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		const notice = await v.findByTestId('supplier-invoice-edit-already-saved');
		expect(v.getByTestId('supplier-invoice-edit-already-saved-text').textContent).toBe(
			'La facture porte déjà ces valeurs : votre modification est enregistrée.',
		);
		const link = v.getByTestId('supplier-invoice-edit-already-saved-link');
		expect(notice.contains(link)).toBe(true);
		expect(link.getAttribute('href')).toBe('/supplier-invoices/9');
		expect(link.getAttribute('target')).toBe('_blank');
		expect(link.getAttribute('rel')).toContain('noopener');
		// Formulaire figé : saisie et bouton désactivés, aucun renvoi, aucun « rechargez ».
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(true);
		expect(v.getByTestId('supplier-invoice-submit').hasAttribute('disabled')).toBe(true);
		expect(v.queryByTestId('supplier-invoice-form-error')).toBeNull();
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
		expect(updateMock).toHaveBeenCalledTimes(1);
		expect(getMock).toHaveBeenCalledTimes(2);
		expect(gotoMock).not.toHaveBeenCalled();
	});

	it('409 puis valeurs différentes : avis « modifiée depuis son ouverture », champs nommés, saisie intacte', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockResolvedValueOnce(draft({ version: 8, supplierInvoiceNumber: 'AUTRE' }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '80.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		const text = v.getByTestId('supplier-invoice-edit-changed-text').textContent ?? '';
		expect(text).toContain('modifiée depuis son ouverture');
		expect(text).toContain('remplacera');
		// Aucun auteur (F-11).
		expect(text).not.toMatch(/quelqu.un|autre utilisateur|collègue/i);
		expect(changedItems(v)).toEqual(['N° du fournisseur', 'Lignes']);
		// La saisie n'est jamais remplacée.
		expect((v.getByTestId('supplier-invoice-line-unit-price') as HTMLInputElement).value).toBe('80.00');
		expect((v.getByTestId('supplier-invoice-number') as HTMLInputElement).value).toBe('FF-9');
		// Saisie modifiable (E7), jamais « rechargez » ni E6.
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(false);
		expect(v.queryByTestId('supplier-invoice-form-error')).toBeNull();
		expect(v.queryByTestId('supplier-invoice-unknown-outcome')).toBeNull();
		expect(gotoMock).not.toHaveBeenCalled();
	});

	it('409 puis le PUT suivant porte la version relue ; second 409 puis relecture égale au second envoi : « déjà enregistrée » (M7, M18)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockResolvedValueOnce(draft({ version: 8 })) // 1re relecture : ≠ saisie (80.00)
			.mockResolvedValueOnce(
				draft({
					version: 9,
					lines: [{ ...draft().lines[0], unitPrice: '70.0000', lineTotal: '70.00' }],
				}),
			); // 2e relecture : = second envoi (70.00)
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '80.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		expect(updateMock.mock.calls[0][1].version).toBe(5);
		// Le clic suivant remplace sciemment, avec la version fraîche ; l'encart s'efface.
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '70.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-already-saved');
		expect(updateMock).toHaveBeenCalledTimes(2);
		expect(updateMock.mock.calls[1][1].version).toBe(8);
		expect(updateMock.mock.calls[1][1].lines[0].unitPrice).toBe('70.00');
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
	});

	it('ILLEGAL_STATE_TRANSITION puis relecture « validée » aux mêmes valeurs : « n’est plus un brouillon », jamais « déjà enregistrée » (M14, M16)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockResolvedValueOnce(draft({ status: 'open', purchaseJournalEntryId: 41, version: 6 }));
		updateMock.mockRejectedValue(ILLEGAL);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-not-draft');
		expect(v.queryByTestId('supplier-invoice-edit-already-saved')).toBeNull();
		expect(v.getByTestId('supplier-invoice-edit-not-draft-text').textContent).toContain(
			'n’est plus un brouillon',
		);
		const link = v.getByTestId('supplier-invoice-edit-not-draft-link');
		expect(link.getAttribute('href')).toBe('/supplier-invoices/9');
		expect(link.getAttribute('target')).toBe('_blank');
		// Figé : aucun renvoi d'un PUT condamné.
		expect(v.getByTestId('supplier-invoice-submit').hasAttribute('disabled')).toBe(true);
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(true);
		expect(updateMock).toHaveBeenCalledTimes(1);
	});

	it('OPTIMISTIC_LOCK_CONFLICT puis relecture « validée » : « n’est plus un brouillon » aussi', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockResolvedValueOnce(draft({ status: 'cancelled', version: 7 }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '80.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-not-draft');
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
	});

	it('5xx : aucune relecture (getMock une seule fois, au montage), avis E6 (M13)', async () => {
		getMock.mockResolvedValue(draft());
		updateMock.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'Erreur interne' });
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-unknown-outcome');
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
		expect(v.queryByTestId('supplier-invoice-edit-already-saved')).toBeNull();
	});

	it.each([
		['un 409 de doublon', { code: 'SUPPLIER_INVOICE_DUPLICATE', status: 409, message: 'x', details: { supplierInvoiceId: 3, internalNumber: 'FF-2026-003', status: 'open', confirmable: false } }, 'supplier-invoice-duplicate'],
		['un 422', { code: 'VALIDATION_ERROR', status: 422, message: 'Saisie invalide' }, 'supplier-invoice-form-error'],
	])('%s : aucune relecture, E4 / E7 comme avant (M13)', async (_n, err, testid) => {
		getMock.mockResolvedValue(draft());
		updateMock.mockRejectedValue(err);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId(testid);
		expect(getMock).toHaveBeenCalledTimes(1);
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
		expect(v.queryByTestId('supplier-invoice-edit-already-saved')).toBeNull();
	});

	it('OPTIMISTIC_LOCK_CONFLICT, relecture en échec : repli « rechargez la page » en E7, saisie conservée, jamais E6 (AC5, M10)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: 'Réseau indisponible' });
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '80.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-form-error').textContent).toMatch(/rechargez la page/),
		);
		expect(v.queryByTestId('supplier-invoice-unknown-outcome')).toBeNull();
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
		expect((v.getByTestId('supplier-invoice-line-unit-price') as HTMLInputElement).value).toBe('80.00');
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(false);
		expect(gotoMock).not.toHaveBeenCalled();
	});

	it('facture supprimée entre-temps (relecture en 404) : même repli, E7 (AC5)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockRejectedValueOnce({ code: 'NOT_FOUND', status: 404, message: 'Introuvable' });
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-form-error').textContent).toMatch(/rechargez la page/),
		);
		expect(v.queryByTestId('supplier-invoice-unknown-outcome')).toBeNull();
	});

	it('ILLEGAL_STATE_TRANSITION, relecture en échec : le message du serveur, E7, jamais E6 (AC5, P4-7)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: 'Réseau indisponible' });
		updateMock.mockRejectedValue(ILLEGAL);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-form-error').textContent).toBe('Transition d’état interdite'),
		);
		expect(v.queryByTestId('supplier-invoice-unknown-outcome')).toBeNull();
		expect(v.getByTestId('supplier-invoice-line-unit-price').matches(':disabled')).toBe(false);
	});

	// (a) P4-1 — lignes seules : l'encart n'est jamais une liste vide (M21).
	it('lignes seules : en-tête identique, un prix qui diffère → l’encart porte la seule entrée « Lignes » (M21)', async () => {
		getMock.mockResolvedValueOnce(draft()).mockResolvedValueOnce(draft({ version: 8 }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '99.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		expect(changedItems(v)).toEqual(['Lignes']);
	});

	// (b) P4-2, P4-3 — une facture née d'un QR (M22, M11).
	it('facture née d’un QR : le PUT n’envoie aucune coordonnée, la relecture les porte → « déjà enregistrée », jamais « modifiée » (M22)', async () => {
		const born = {
			creditorIban: null,
			creditorQrIban: QR.creditorIban,
			paymentReference: QR.referenceValue,
			expectedPaymentAmount: '100.0000',
			sourceDocument: doc({ linkOrigin: 'completion' }),
		};
		getMock.mockResolvedValueOnce(draft(born)).mockResolvedValueOnce(draft({ ...born, version: 6 }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-already-saved');
		for (const k of ['creditorIban', 'creditorQrIban', 'paymentReference', 'expectedPaymentAmount']) {
			expect(k in updateMock.mock.calls[0][1], k).toBe(false);
		}
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
	});

	it('un `qr` sans IBAN : les coordonnées saisies sont envoyées, donc comparées (P4-3)', async () => {
		const born = {
			creditorIban: 'CH9300762011623852957',
			sourceDocument: doc({ linkOrigin: 'completion', qr: { ...QR, creditorIban: null } }),
		};
		getMock
			.mockResolvedValueOnce(draft(born))
			.mockResolvedValueOnce(draft({ ...born, version: 6, creditorIban: 'CH5604835012345678009' }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		expect('creditorIban' in updateMock.mock.calls[0][1]).toBe(true);
		expect(changedItems(v)).toEqual(['IBAN / QR-IBAN']);
	});

	// (c) D8, P5-2 — les champs nommés, exactement, sans valeur (M20).
	it('les champs nommés, exactement : Fournisseur, Échéance, Compte analytique, sans « (optionnel) » ni valeur (M20)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockResolvedValueOnce(draft({ version: 8, contactId: 2, dueDate: null, projectId: 4 }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-due'), { target: { value: '2026-06-10' } });
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		expect(changedItems(v)).toEqual(['Fournisseur', 'Échéance', 'Compte analytique']);
		const html = v.getByTestId('supplier-invoice-edit-changed').textContent ?? '';
		expect(html).not.toMatch(/optionnel|facultatif/i);
		// Aucune valeur : ni identifiant, ni date, ni nom.
		for (const li of v.getByTestId('supplier-invoice-edit-changed').querySelectorAll('li')) {
			expect(li.textContent).not.toMatch(/\d/);
		}
		expect(html).not.toContain('2026');
	});

	// (f) P5-1, option A — le lien vers la facture enregistrée (M24).
	it('le lien « Ouvrir la facture enregistrée » : /supplier-invoices/<id>, nouvel onglet, hors de la liste, ordre texte-lien-liste ; il disparaît au prochain envoi (M24)', async () => {
		getMock.mockResolvedValueOnce(draft({ id: 47 })).mockResolvedValueOnce(draft({ version: 8, contactId: 2 }));
		updateMock.mockRejectedValueOnce(CONFLICT);
		updateMock.mockResolvedValueOnce(draft({ version: 9 }));
		const v = await openForm();
		await fireEvent.input(v.getByTestId('supplier-invoice-line-unit-price'), {
			target: { value: '80.00' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		const notice = await v.findByTestId('supplier-invoice-edit-changed');
		const link = v.getByTestId('supplier-invoice-edit-changed-link');
		expect(link.textContent).toBe('Ouvrir la facture enregistrée');
		expect(link.getAttribute('href')).toBe('/supplier-invoices/47');
		expect(link.getAttribute('target')).toBe('_blank');
		expect(link.getAttribute('rel')).toContain('noopener');
		expect(link.closest('li')).toBeNull();
		expect(changedItems(v)).toHaveLength(2);
		// Ordre de lecture : texte, lien, liste.
		const text = v.getByTestId('supplier-invoice-edit-changed-text');
		const ul = notice.querySelector('ul') as HTMLElement;
		expect(text.compareDocumentPosition(link) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(link.compareDocumentPosition(ul) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect((v.getByTestId('supplier-invoice-line-unit-price') as HTMLInputElement).value).toBe('80.00');
		// Le prochain envoi efface l'encart et son lien.
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await waitFor(() => expect(updateMock).toHaveBeenCalledTimes(2));
		expect(v.queryByTestId('supplier-invoice-edit-changed')).toBeNull();
		expect(v.queryByTestId('supplier-invoice-edit-changed-link')).toBeNull();
	});

	// (e) F-13, M6 — la relecture portant un document joint ne change rien en pleine saisie.
	it('relecture portant un document joint : le verrou du QR et l’absence de scan ne bougent pas (M6)', async () => {
		const born = {
			creditorIban: null,
			creditorQrIban: QR.creditorIban,
			paymentReference: QR.referenceValue,
			sourceDocument: doc({ linkOrigin: 'completion' }),
		};
		getMock
			.mockResolvedValueOnce(draft(born))
			.mockResolvedValueOnce(
				draft({ ...born, version: 8, contactId: 2, sourceDocument: doc({ linkOrigin: 'attachment' }) }),
			);
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		expect(v.queryByTestId('supplier-invoice-qr-locked')).not.toBeNull();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		expect(v.queryByTestId('supplier-invoice-qr-locked')).not.toBeNull();
		expect((v.getByTestId('supplier-invoice-iban') as HTMLInputElement).readOnly).toBe(true);
		expect(v.queryByTestId('supplier-invoice-scan-btn')).toBeNull();
	});

	it('relecture portant un document sur un brouillon sans document : le scan reste offert (M6)', async () => {
		getMock
			.mockResolvedValueOnce(draft())
			.mockResolvedValueOnce(draft({ version: 8, contactId: 2, sourceDocument: doc({ linkOrigin: 'attachment' }) }));
		updateMock.mockRejectedValue(CONFLICT);
		const v = await openForm();
		expect(v.queryByTestId('supplier-invoice-scan-btn')).not.toBeNull();
		await fireEvent.click(v.getByTestId('supplier-invoice-submit'));
		await v.findByTestId('supplier-invoice-edit-changed');
		expect(v.queryByTestId('supplier-invoice-scan-btn')).not.toBeNull();
		expect(v.queryByTestId('supplier-invoice-edit-document')).toBeNull();
	});
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('page de modification — nom trompeur (Story 120-7a, #2284)', () => {
	it('le document de la facture (mutation : `isolateName` retiré)', async () => {
		getMock.mockResolvedValue(
			draft({ sourceDocument: doc({ linkOrigin: 'attachment', originalFilename: NOM_TROMPEUR }) }),
		);
		const { findByTestId } = render(Page);
		expectNomLisible((await findByTestId('supplier-invoice-edit-document')).textContent);
	});
});
