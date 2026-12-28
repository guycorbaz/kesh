/**
 * Story v017-4b (#849, AC-22, AC-25) — la fiche d'une facture fournisseur : les actions
 * par statut et par rôle (brouillon, validée, payée, annulée × Administrateur, Comptable,
 * Consultation), puis les gestes Valider, Dévalider, Supprimer le brouillon.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape (M21, M21-bis, M22). Patron :
 * `supplier-settlement-page.test.ts` — mocks hoistés AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type {
	SupplierInvoiceResponse,
	SupplierInvoiceStatus,
} from '$lib/features/supplier-invoices/supplier-invoices.types';

const gotoMock = vi.fn();
vi.mock('$app/navigation', () => ({ goto: (u: string) => gotoMock(u) }));
vi.mock('$app/state', () => ({
	page: { params: { id: '9' }, url: new URL('http://localhost/supplier-invoices/9') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Story 87-6a2 : lu par le bandeau des avertissements (`InvoiceWarnings`).
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
const notifySuccess = vi.fn();
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: (m: string) => notifySuccess(m),
	notifyWarning: vi.fn(),
	notifyInfo: vi.fn(),
}));
const role = { value: 'Comptable' };
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return { role: role.value, username: 'c', userId: '1' };
		},
	},
}));

const getMock = vi.fn();
const validateMock = vi.fn();
const unvalidateMock = vi.fn();
const deleteMock = vi.fn();
const cancelMock = vi.fn();
const cancelSettlementMock = vi.fn();
vi.mock('$lib/features/supplier-invoices/supplier-invoices.api', () => ({
	getSupplierInvoice: (id: number) => getMock(id),
	paySupplierInvoice: vi.fn(),
	cancelSupplierInvoice: (id: number) => cancelMock(id),
	cancelSupplierInvoiceSettlement: (id: number) => cancelSettlementMock(id),
	validateSupplierInvoice: (id: number, v: number) => validateMock(id, v),
	// Story 48-12b (règle du drapeau) : le mock transmet TOUS ses arguments — les
	// assertions `toHaveBeenCalledWith(9, 3)` deviennent strictes (un troisième argument
	// les rougit).
	unvalidateSupplierInvoice: (...args: unknown[]) => unvalidateMock(...args),
	deleteSupplierInvoice: (id: number) => deleteMock(id),
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn(async () => []),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/imported-supplier-invoices/imported-supplier-invoices.api', () => ({
	downloadSupplierInvoiceSourceDocument: vi.fn(),
	fetchSupplierInvoiceSourceDocument: vi.fn(),
	attachSourceDocument: vi.fn(),
	detachSourceDocument: vi.fn(),
	listImported: vi.fn(async () => []),
	fetchImportedSourceDocument: vi.fn(),
}));
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

import Page from './+page.svelte';

function inv(partial: Partial<SupplierInvoiceResponse> = {}): SupplierInvoiceResponse {
	return {
		id: 9,
		contactId: 1,
		supplierInvoiceNumber: 'FF-9',
		internalNumber: null,
		status: 'draft',
		invoiceDate: '2026-06-15',
		dueDate: null,
		totalAmount: '100.00',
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
		lines: [],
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

/** Une facture du statut donné, champs cohérents avec lui. */
function ofStatus(status: SupplierInvoiceStatus): SupplierInvoiceResponse {
	switch (status) {
		case 'draft':
			return inv();
		case 'open':
			return inv({
				status: 'open',
				purchaseJournalEntryId: 41,
				cancellable: true,
				cancelBlockedBy: null,
			});
		case 'paid':
			return inv({
				status: 'paid',
				purchaseJournalEntryId: 41,
				settlementType: 'internal_account',
				settlementAccountId: 1,
				settlementJournalEntryId: 42,
				paidAt: '2026-06-20T00:00:00',
				settlementCancellable: true,
				settlementCancelBlockedBy: null,
				cancellable: true,
				cancelBlockedBy: null,
			});
		case 'cancelled':
			return inv({
				status: 'cancelled',
				purchaseJournalEntryId: 41,
				cancellable: false,
				cancelBlockedBy: 'SUPPLIER_INVOICE_CANCELLED',
			});
	}
}

beforeEach(() => {
	role.value = 'Comptable';
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

async function rendered(status: SupplierInvoiceStatus, r: string) {
	role.value = r;
	getMock.mockResolvedValue(ofStatus(status));
	const view = render(Page);
	await view.findByTestId('supplier-invoice-status');
	return view;
}

const present = (v: Awaited<ReturnType<typeof rendered>>, id: string) => v.queryByTestId(id) !== null;

describe('fiche — actions par statut et par rôle', () => {
	it.each(['Admin', 'Comptable', 'Consultation'])(
		'brouillon (%s) : ni bloc Payer (M21) ni bloc Annuler la facture (M21-bis), ni lien d’écriture d’achat',
		async (r) => {
			const v = await rendered('draft', r);
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Brouillon');
			expect(present(v, 'supplier-invoice-pay')).toBe(false);
			expect(present(v, 'supplier-invoice-cancel-block')).toBe(false);
			expect(present(v, 'supplier-invoice-cancel')).toBe(false);
			expect(present(v, 'supplier-invoice-purchase-entry')).toBe(false);
			expect(present(v, 'supplier-invoice-unvalidate')).toBe(false);
		},
	);

	it.each([
		['Admin', true, true],
		['Comptable', true, false],
		['Consultation', false, false],
	])(
		'brouillon (%s) : Modifier et Valider %s, Supprimer le brouillon à l’Administrateur seul (M22)',
		async (r, writes, deletes) => {
			const v = await rendered('draft', r);
			expect(present(v, 'supplier-invoice-edit')).toBe(writes);
			expect(present(v, 'supplier-invoice-validate')).toBe(writes);
			expect(present(v, 'supplier-invoice-delete')).toBe(deletes);
			if (writes) {
				expect(v.getByTestId('supplier-invoice-edit').getAttribute('href')).toBe(
					'/supplier-invoices/9/edit',
				);
			}
		},
	);

	it.each([
		['Admin', true],
		['Comptable', true],
		['Consultation', false],
	])('validée (%s) : Repasser en brouillon %s ; Payer et Annuler comme avant ; libellé « Validée »', async (r, writes) => {
		const v = await rendered('open', r);
		expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée');
		expect(present(v, 'supplier-invoice-unvalidate')).toBe(writes);
		if (writes) {
			expect(v.getByTestId('supplier-invoice-unvalidate').textContent?.trim()).toBe(
				'Repasser en brouillon',
			);
		}
		expect(present(v, 'supplier-invoice-pay')).toBe(true);
		expect(present(v, 'supplier-invoice-cancel')).toBe(writes);
		expect(present(v, 'supplier-invoice-edit')).toBe(false);
		expect(present(v, 'supplier-invoice-validate')).toBe(false);
		expect(present(v, 'supplier-invoice-delete')).toBe(false);
	});

	it.each(['open', 'paid', 'cancelled'] as const)(
		'%s : le lien « Voir l’écriture d’achat » mène à l’écriture',
		async (s) => {
			const v = await rendered(s, 'Comptable');
			expect(v.getByTestId('supplier-invoice-purchase-entry').getAttribute('href')).toBe(
				'/journal-entries/41',
			);
		},
	);

	// Revue P1 (A-7) : chaque statut × chaque rôle. Story v0172-annulees (#868, AC-12,
	// T12) : *Repasser en brouillon* s'affiche aussi sur une payée et une annulée, aux
	// rôles qui écrivent (M10) ; jamais Modifier, Valider ni Supprimer.
	it.each([
		['paid', 'Admin', true],
		['paid', 'Comptable', true],
		['paid', 'Consultation', false],
		['cancelled', 'Admin', true],
		['cancelled', 'Comptable', true],
		['cancelled', 'Consultation', false],
	] as const)('%s (%s) : Repasser en brouillon %s ; ni Modifier, ni Valider, ni Supprimer', async (s, r, writes) => {
		const v = await rendered(s, r);
		expect(present(v, 'supplier-invoice-unvalidate'), 'M10').toBe(writes);
		if (writes) {
			expect(v.getByTestId('supplier-invoice-unvalidate').textContent?.trim()).toBe(
				'Repasser en brouillon',
			);
		}
		for (const id of ['supplier-invoice-edit', 'supplier-invoice-validate', 'supplier-invoice-delete']) {
			expect(present(v, id), id).toBe(false);
		}
	});
});

describe('fiche — repasser en brouillon une payée ou une annulée (v0172-annulees, T12)', () => {
	it('annulée : la confirmation a son propre corps (deux écritures, deux trous, TVA) ; succès propre', async () => {
		const v = await rendered('cancelled', 'Comptable');
		unvalidateMock.mockResolvedValue(ofStatus('draft'));
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		const dialog = await v.findByTestId('supplier-invoice-unvalidate-dialog');
		expect(dialog.textContent).toContain('Repasser la facture en brouillon ?');
		expect(dialog.textContent).toContain('sa contre-passation seront supprimées');
		expect(dialog.textContent).toContain('deux trous');
		expect(dialog.textContent).toContain('TVA');
		expect(v.getByTestId('supplier-invoice-unvalidate-confirm').textContent?.trim()).toBe(
			'Repasser en brouillon',
		);
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await waitFor(() => expect(unvalidateMock).toHaveBeenCalledWith(9, 3));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Brouillon'),
		);
		expect(notifySuccess).toHaveBeenCalledWith(
			'Facture repassée en brouillon : son écriture d\'achat et sa contre-passation ont été supprimées.',
		);
	});

	it('validée : la confirmation garde son corps, sans les deux trous', async () => {
		const v = await rendered('open', 'Comptable');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		const dialog = await v.findByTestId('supplier-invoice-unvalidate-dialog');
		expect(dialog.textContent).toContain('un trou');
		expect(dialog.textContent).not.toContain('deux trous');
	});

	it('payée : appel direct, sans boîte ; le refus rapproché dit la date de la transaction', async () => {
		const v = await rendered('paid', 'Comptable');
		unvalidateMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_PAID_RECONCILED',
			status: 409,
			message: 'serveur',
			details: {
				documentId: 77,
				documentNumber: 'FF-9',
				batchId: null,
				transactionDate: '2026-06-17',
				entryId: null,
				entryNumber: null,
				entryDate: null,
			},
		});
		getMock.mockResolvedValue(ofStatus('paid'));
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await waitFor(() => expect(unvalidateMock).toHaveBeenCalledWith(9, 3));
		expect(v.queryByTestId('supplier-invoice-unvalidate-dialog')).toBeNull();
		const err = await v.findByTestId('supplier-invoice-unvalidate-error');
		expect(err.textContent?.trim()).toBe(
			'Cette facture fournisseur est payée par la transaction bancaire du 17.06.2026 : annulez d\'abord ce rapprochement, depuis le détail de l\'import bancaire — elle redeviendra validée —, puis repassez-la en brouillon.',
		);
		// La fiche se relit (`isStaleState`).
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
	});

	it('annulée qui avait été payée : le refus nomme le paiement et sa date', async () => {
		const v = await rendered('cancelled', 'Comptable');
		unvalidateMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_DETACHED_PAYMENT',
			status: 409,
			message: 'serveur',
			details: {
				documentId: 90,
				documentNumber: 'FF-9',
				batchId: null,
				transactionDate: null,
				entryId: 90,
				entryNumber: 12,
				entryDate: '2026-06-18',
			},
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		const err = await v.findByTestId('supplier-invoice-unvalidate-error');
		expect(err.textContent?.trim()).toBe(
			'Cette facture a été annulée alors qu\'elle était payée : son paiement (écriture n° 12 du 18.06.2026) reste au grand livre. Si ce paiement n\'a pas eu lieu, contre-passez-le d\'abord depuis sa fiche, puis repassez la facture en brouillon.',
		);
	});
});

describe('fiche — les gestes du cycle', () => {
	it('Valider : confirmation, appel avec la version lue, la facture rendue s’affiche', async () => {
		const v = await rendered('draft', 'Comptable');
		validateMock.mockResolvedValue(ofStatus('open'));
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		const dialog = await v.findByTestId('supplier-invoice-validate-dialog');
		expect(dialog.textContent).toContain('L’écriture d’achat sera passée au journal');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await waitFor(() => expect(validateMock).toHaveBeenCalledWith(9, 3));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée'),
		);
		expect(notifySuccess).toHaveBeenCalled();
	});

	// Story 87-6a2 (reprise du contrat de 87-6a1, revue P2 M-1) : la validation d'une facture
	// d'une année en reçu, après la transition vers le convenu, rend l'avertissement.
	it('Valider : `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` des `warnings` affiché au bandeau (mutation : warnings non retenus)', async () => {
		const v = await rendered('draft', 'Comptable');
		validateMock.mockResolvedValue({
			...ofStatus('open'),
			warnings: [
				{ code: 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION', details: { tax: '81.00', year: 2027, period: 1, side: 'purchase' } },
			],
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		const avis = await v.findByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION');
		expect(avis.textContent?.trim()).toBe(
			"Impôt préalable — Cette opération porte 81.00 de TVA au compte différé après la transition vers les contre-prestations convenues de 2027 : cette TVA sera déclarée à la période de son règlement, et non à la période 1 de 2027. N'écrivez aucune correction à la main, le règlement la compterait une seconde fois ; faites vérifier ce point (manuel utilisateur, § « Limites connues des contre-prestations reçues »). Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la première période de 2027 : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon, faites vérifier ce point.",
		);
	});

	it('Valider sans avertissement : aucun bandeau', async () => {
		const v = await rendered('draft', 'Comptable');
		validateMock.mockResolvedValue({ ...ofStatus('open'), warnings: [] });
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée'),
		);
		expect(v.queryByTestId('invoice-warnings')).toBeNull();
	});

	it('un refus de la validation s’affiche sous son bouton, par le message du serveur', async () => {
		const v = await rendered('draft', 'Comptable');
		validateMock.mockRejectedValue({
			code: 'FISCAL_YEAR_INVALID',
			status: 400,
			message: 'Aucun exercice ouvert pour cette date.',
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-validate-error').textContent?.trim()).toBe(
				'Aucun exercice ouvert pour cette date.',
			),
		);
		expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Brouillon');
	});

	it('Dévalider : la confirmation dit les trois effets ; la facture redevient brouillon', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockResolvedValue(ofStatus('draft'));
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		const dialog = await v.findByTestId('supplier-invoice-unvalidate-dialog');
		expect(dialog.textContent).toContain('supprimée');
		expect(dialog.textContent).toContain('trou');
		expect(dialog.textContent).toContain('modifiable');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await waitFor(() => expect(unvalidateMock).toHaveBeenCalledWith(9, 3));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Brouillon'),
		);
	});

	it('un refus du repassage en brouillon dit son motif et nomme le lot (AC-25 ; v0172-annulees, AC-8)', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_IN_PAYMENT_BATCH',
			status: 409,
			message: 'serveur',
			details: {
				documentId: 4,
				documentNumber: 'FF-9',
				batchId: 4,
				transactionDate: null,
				entryId: null,
				entryNumber: null,
				entryDate: null,
			},
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-unvalidate-error').textContent?.trim()).toBe(
				'Cette facture figure dans le lot de paiement n° 4, en cours : annulez d\'abord ce lot s\'il n\'a pas été téléchargé ; sinon, un administrateur libère la facture du lot, dans Paiements fournisseurs. Puis repassez-la en brouillon.',
			),
		);
	});

	it('Supprimer le brouillon (Administrateur) : confirmation, suppression, retour à la liste', async () => {
		const v = await rendered('draft', 'Admin');
		deleteMock.mockResolvedValue(undefined);
		await fireEvent.click(v.getByTestId('supplier-invoice-delete'));
		await v.findByTestId('supplier-invoice-delete-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-delete-confirm'));
		await waitFor(() => expect(deleteMock).toHaveBeenCalledWith(9));
		await waitFor(() => expect(gotoMock).toHaveBeenCalledWith('/supplier-invoices'));
		expect(notifySuccess).toHaveBeenCalled();
	});

	it('un refus de la suppression s’affiche sous son bouton, par le message du serveur', async () => {
		const v = await rendered('draft', 'Admin');
		deleteMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_HAS_PAYMENT_BATCH_HISTORY',
			status: 409,
			message: 'Ce brouillon figure dans un lot de paiement.',
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-delete'));
		await v.findByTestId('supplier-invoice-delete-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-delete-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-delete-error').textContent?.trim()).toBe(
				'Ce brouillon figure dans un lot de paiement.',
			),
		);
		expect(gotoMock).not.toHaveBeenCalled();
	});
});

// ---------------------------------------------------------------------------
// Revue de code P1 (E-1 = A-6, B-2, B-3 = E-3, E-2 = A-1)
// ---------------------------------------------------------------------------

describe('fiche — refus d’écran périmé et lot confirmé (revue P1)', () => {
	it('un refus de Valider qui relit une facture devenue validée reste lisible (E-1)', async () => {
		const v = await rendered('draft', 'Comptable');
		validateMock.mockRejectedValue({
			code: 'ILLEGAL_STATE_TRANSITION',
			status: 409,
			message: 'Transition d’état interdite',
		});
		getMock.mockResolvedValue(ofStatus('open'));
		await fireEvent.click(v.getByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée'),
		);
		expect(v.getByTestId('supplier-invoice-validate-error').textContent?.trim()).toBe(
			'Transition d’état interdite',
		);
	});

	it('un refus de Supprimer « déjà validée » relit la fiche et reste lisible (E-1, E-3)', async () => {
		const v = await rendered('draft', 'Admin');
		deleteMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST',
			status: 409,
			message: 'Cette facture fournisseur est validée.',
		});
		getMock.mockResolvedValue(ofStatus('open'));
		await fireEvent.click(v.getByTestId('supplier-invoice-delete'));
		await v.findByTestId('supplier-invoice-delete-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-delete-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée'),
		);
		expect(v.getByTestId('supplier-invoice-delete-error').textContent?.trim()).toBe(
			'Cette facture fournisseur est validée.',
		);
		expect(v.queryByTestId('supplier-invoice-delete')).toBeNull();
	});

	it('un refus de Dévalider « payée » relit la fiche, qui ne propose plus de payer (B-3)', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_PAID',
			status: 409,
			message: 'serveur',
			details: { documentId: null, documentNumber: null },
		});
		getMock.mockResolvedValue(ofStatus('paid'));
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Payée'),
		);
		expect(v.queryByTestId('supplier-invoice-pay')).toBeNull();
		expect(v.getByTestId('supplier-invoice-unvalidate-error').textContent?.trim()).toBe(
			"Cette facture fournisseur est payée : annulez d'abord son règlement (bouton « Annuler le règlement » de cette fiche), puis repassez-la en brouillon.",
		);
	});

	it('un refus périmé s’efface au geste réussi suivant (B-2)', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValueOnce({
			code: 'ILLEGAL_STATE_TRANSITION',
			status: 409,
			message: 'x',
		});
		getMock.mockResolvedValue(ofStatus('draft'));
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await v.findByTestId('supplier-invoice-unvalidate-error');
		validateMock.mockResolvedValue(ofStatus('open'));
		await fireEvent.click(await v.findByTestId('supplier-invoice-validate'));
		await v.findByTestId('supplier-invoice-validate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-validate-confirm'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée'),
		);
		expect(v.queryByTestId('supplier-invoice-unvalidate-error')).toBeNull();
	});

	// Revue P2 (B2-1 = A2-1) : un fait historique, jamais « payée par ce lot »
	// (`payment_batches::last_confirmed_batch_for_invoice`).
	const FAIT = 'Cette facture figure dans le lot de paiement n° 12, confirmé le 20.06.2026.';
	const CONSIGNE =
		'Si la banque a exécuté le paiement de cette facture, elle a déjà été payée : vérifiez le relevé avant de changer son montant.';
	const texte = (el: HTMLElement) => (el.textContent ?? '').replace(/\s+/g, ' ').trim();

	it('une facture validée qui figure dans un lot confirmé : la fiche et la confirmation nomment le lot (E-2 = A-1, B2-1)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({
			...ofStatus('open'),
			lastConfirmedBatch: { id: 12, confirmedAt: '2026-06-20T10:00:00' },
		});
		const v = render(Page);
		const warning = await v.findByTestId('supplier-invoice-confirmed-batch-warning');
		expect(texte(warning)).toBe(`${FAIT} ${CONSIGNE}`);
		expect(texte(warning)).not.toMatch(/payée par|règlement a été annulé/);
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		expect(texte(v.getByTestId('supplier-invoice-unvalidate-dialog-batch-warning'))).toBe(
			`${FAIT} ${CONSIGNE}`,
		);
	});

	it('les catalogues disent le fait, jamais « payée par ce lot », aux quatre locales (B2-1)', () => {
		const valeur = (loc: string, cle: string) =>
			readFileSync(join('../crates/kesh-i18n/locales', loc, 'messages.ftl'), 'utf-8')
				.split('\n')
				.find((l) => l.startsWith(`${cle} = `))
				?.slice(cle.length + 3);
		expect(valeur('fr-CH', 'supplier-invoices-unvalidate-batch-warning')).toBe(
			'Cette facture figure dans le lot de paiement n° { $batch }, confirmé le { $date }.',
		);
		expect(valeur('fr-CH', 'supplier-invoices-unvalidate-batch-warning-undated')).toBe(
			'Cette facture figure dans le lot de paiement confirmé n° { $batch }.',
		);
		expect(valeur('fr-CH', 'supplier-invoices-unvalidate-batch-warning-action')).toBe(CONSIGNE);
		// #875 (R3-2) — la condition « si la banque a exécuté » porte déjà le doute :
		// pas de « peut-être » de plus, aux quatre locales ; l'italien au « voi ».
		for (const loc of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			const v = valeur(loc, 'supplier-invoices-unvalidate-batch-warning-action');
			expect(v, loc).toBeDefined();
			expect(v, loc).not.toMatch(/peut-être|vielleicht|forse|may already/i);
		}
		expect(valeur('it-CH', 'supplier-invoices-unvalidate-batch-warning-action')).toMatch(
			/verificate/,
		);
		// La consigne elle-même, par un fragment positif dans chaque autre locale
		// (revue de code 114-3, L2) : une valeur vidée de sa consigne ne passe plus.
		for (const [loc, fragment] of [
			['de-CH', 'wurde sie bereits bezahlt'],
			['it-CH', 'è già stata pagata'],
			['en-CH', 'it has already been paid'],
		] as const) {
			expect(valeur(loc, 'supplier-invoices-unvalidate-batch-warning-action'), loc).toContain(
				fragment,
			);
		}
		for (const loc of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			for (const cle of [
				'supplier-invoices-unvalidate-batch-warning',
				'supplier-invoices-unvalidate-batch-warning-undated',
			]) {
				const v = valeur(loc, cle);
				expect(v, `${loc} ${cle}`).toBeDefined();
				expect(v, `${loc} ${cle}`).not.toMatch(/pay[ée]|bezahlt|paid|pagat|storn|annul/i);
			}
		}
	});

	it('sans date de confirmation, la phrase sans date (B2-3)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({
			...ofStatus('open'),
			lastConfirmedBatch: { id: 12, confirmedAt: null },
		});
		const v = render(Page);
		const warning = await v.findByTestId('supplier-invoice-confirmed-batch-warning');
		expect(texte(warning)).toBe(
			`Cette facture figure dans le lot de paiement confirmé n° 12. ${CONSIGNE}`,
		);
	});

	it('sans lot confirmé, aucun avertissement', async () => {
		const v = await rendered('open', 'Comptable');
		expect(v.queryByTestId('supplier-invoice-confirmed-batch-warning')).toBeNull();
	});

	it('le rôle Consultation voit le lot confirmé, sans la consigne ni Dévalider (E-2 = A-1, B2-5)', async () => {
		role.value = 'Consultation';
		getMock.mockResolvedValue({
			...ofStatus('open'),
			lastConfirmedBatch: { id: 12, confirmedAt: '2026-06-20T10:00:00' },
		});
		const v = render(Page);
		const warning = await v.findByTestId('supplier-invoice-confirmed-batch-warning');
		expect(texte(warning)).toBe(FAIT);
		expect(v.queryByTestId('supplier-invoice-unvalidate')).toBeNull();
	});

	it('Consultation, facture validée sans lot : aucun bloc vide (A2-4 = E2-3)', async () => {
		const v = await rendered('open', 'Consultation');
		expect(v.queryByTestId('supplier-invoice-unvalidate-block')).toBeNull();
	});

	// Revue P2 (B2-2 = A2-2 = E2-1) : les gestes qui changent le statut effacent les refus du
	// cycle, rendus hors des blocs de statut.
	it('Dévalider refusé « payée », puis Annuler le règlement : le refus disparaît', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValue({
			code: 'SUPPLIER_INVOICE_PAID',
			status: 409,
			message: 'serveur',
			details: { documentId: null, documentNumber: null },
		});
		getMock.mockResolvedValue(ofStatus('paid'));
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await v.findByTestId('supplier-invoice-unvalidate-error');
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Payée'),
		);
		const confirmSpy = vi.spyOn(window, 'confirm').mockReturnValue(true);
		cancelSettlementMock.mockResolvedValue({ invoice: ofStatus('open') });
		await fireEvent.click(v.getByTestId('supplier-invoice-settlement-cancel'));
		await waitFor(() =>
			expect(v.getByTestId('supplier-invoice-status').textContent?.trim()).toBe('Validée'),
		);
		expect(v.queryByTestId('supplier-invoice-unvalidate-error')).toBeNull();
		confirmSpy.mockRestore();
	});

	it('Dévalider refusé, puis Annuler la facture : le refus disparaît', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValue({ code: 'PERIOD_LOCKED', status: 409, message: 'serveur' });
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await v.findByTestId('supplier-invoice-unvalidate-error');
		const confirmSpy = vi.spyOn(window, 'confirm').mockReturnValue(true);
		cancelMock.mockResolvedValue(ofStatus('cancelled'));
		// 120-4a : un seul geste à la fois ; la relecture du refus tient encore les boutons.
		await waitFor(() => expect((v.getByTestId('supplier-invoice-cancel') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(v.getByTestId('supplier-invoice-cancel'));
		await waitFor(() => expect(cancelMock).toHaveBeenCalled());
		await waitFor(() => expect(v.queryByTestId('supplier-invoice-unvalidate-error')).toBeNull());
		confirmSpy.mockRestore();
	});

	it('Dévalider refusé, puis Payer : le refus disparaît dès le geste', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValue({ code: 'PERIOD_LOCKED', status: 409, message: 'serveur' });
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		await v.findByTestId('supplier-invoice-unvalidate-error');
		// 120-4a : un seul geste à la fois ; la relecture du refus tient encore les boutons.
		await waitFor(() => expect((v.getByTestId('supplier-invoice-pay-submit') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(v.getByTestId('supplier-invoice-pay-submit'));
		await waitFor(() => expect(v.queryByTestId('supplier-invoice-unvalidate-error')).toBeNull());
	});

	it('LATER_FISCAL_YEAR_CLOSED : le refus nomme l’exercice postérieur clos (E-4)', async () => {
		const v = await rendered('open', 'Comptable');
		unvalidateMock.mockRejectedValue({
			code: 'LATER_FISCAL_YEAR_CLOSED',
			status: 400,
			message: 'serveur',
			details: { fiscalYearId: 7, fiscalYearName: 'Exercice 2027' },
		});
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate'));
		await v.findByTestId('supplier-invoice-unvalidate-dialog');
		await fireEvent.click(v.getByTestId('supplier-invoice-unvalidate-confirm'));
		const err = await v.findByTestId('supplier-invoice-unvalidate-error');
		expect(err.textContent?.trim()).toBe(
			'L’exercice postérieur « Exercice 2027 » est clôturé (le plus proche) : pour pouvoir repasser cette facture en brouillon, un administrateur doit rouvrir les exercices postérieurs clôturés, en commençant par le plus récent.',
		);
	});
});

// Story v0174-correctifs-3 (#889) — à 00 h 30 le 5 novembre à Zurich : la date de paiement
// proposée est le 5 (site 15) ; « confirmé le » d'un lot confirmé à 23 h 30 UTC la veille
// se lit le 5 (j, k) ; la date d'un règlement (minuit) reste la sienne (i).
describe('fiche fournisseur — la date du jour et les instants à l’heure suisse (#889)', () => {
	pinClock();
	const LOT = { id: 12, confirmedAt: '2026-11-04T23:30:00' };

	it('la date de paiement proposée est le 5 novembre (site 15)', async () => {
		const v = await rendered('open', 'Comptable');
		expect((v.getByLabelText('Date de règlement') as HTMLInputElement).value).toBe(
			'2026-11-05',
		);
	});

	it('« confirmé le » du lot, sur la fiche : `05.11.2026` (k)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({ ...ofStatus('open'), lastConfirmedBatch: LOT });
		const v = render(Page);
		const warning = await v.findByTestId('supplier-invoice-confirmed-batch-warning');
		expect(warning.textContent).toContain('confirmé le 05.11.2026');
	});

	// Story 89-1 (#1913, M-10) : le site (j) — la date de confirmation dans le `confirm(message)`
	// de l'annulation du règlement — n'existe plus. La consigne de lot ne nomme que le lot qui
	// retient la facture (`heldByConfirmedBatchId`), sans date ; hors de ce champ, plus de
	// consigne. Le test prouve qu'aucune date ISO ne revient dans la confirmation.
	it('à l’annulation du règlement, la confirmation ne porte plus la date du lot (j, Story 89-1)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({ ...ofStatus('paid'), lastConfirmedBatch: LOT });
		const v = render(Page);
		const confirmSpy = vi.spyOn(window, 'confirm').mockReturnValue(false);
		await fireEvent.click(await v.findByTestId('supplier-invoice-settlement-cancel'));
		const texte = String(confirmSpy.mock.calls[0][0]);
		expect(texte).not.toContain('lot de paiement');
		expect(texte).not.toMatch(/\d{4}-\d{2}-\d{2}/);
		confirmSpy.mockRestore();
	});

	it('« Facture réglée le » d’une date à minuit reste `04.11.2026` (i, conforme)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({ ...ofStatus('paid'), paidAt: '2026-11-04T00:00:00' });
		const v = render(Page);
		expect((await v.findByTestId('supplier-invoice-paid-info')).textContent).toContain(
			'Facture réglée le 04.11.2026.',
		);
	});
});
