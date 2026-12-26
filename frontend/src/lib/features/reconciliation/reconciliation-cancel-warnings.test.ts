/**
 * Story 87-6c (AC-4, AC-8, AC-11) — la règle des deux écrans d'un dé-rapprochement : ce qu'ils
 * montrent de ses avertissements, ce qu'ils retiennent pour la fiche d'une pièce seule, et quand le
 * côté se nomme. ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, beforeEach } from 'vitest';
import { avertissementsDuDerapprochement } from './reconciliation-cancel-warnings';
import { clePiece, prendre } from '$lib/features/invoices/invoice-warnings.svelte';
import type { CancelReconciliationResponse } from './reconciliation.types';

const avis = (tax: string, side: string) => ({
	code: 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION',
	details: { tax, year: 2028, period: 1, side },
});

function reponse(partiel: Partial<CancelReconciliationResponse>): CancelReconciliationResponse {
	return {
		bankTransaction: { id: 42, status: 'pending', matchedEntryId: null },
		reversalJournalEntryId: 9,
		invoiceId: null,
		supplierInvoiceId: null,
		kind: 'entry',
		cancelledInvoices: [],
		warnings: [],
		...partiel,
	};
}

beforeEach(() => {
	for (const id of [5, 6, 7, 8]) {
		prendre(clePiece('invoice', id));
		prendre(clePiece('supplier-invoice', id));
	}
});

describe('avertissementsDuDerapprochement (87-6c)', () => {
	it('règlement client unitaire : montré, retenu sous la facture, sans côté (mutation : retenue retirée)', () => {
		const w = [avis('40.50', 'sale')];
		const r = avertissementsDuDerapprochement(reponse({ kind: 'invoice_settlement', invoiceId: 5, warnings: w }));
		expect(r).toEqual({ warnings: w, piece: undefined, pieces: [] });
		expect(prendre(clePiece('invoice', 5))).toEqual(w);
	});

	it('paiement fournisseur unitaire : retenu sous la facture fournisseur, côté nommé (mutation : piece omise)', () => {
		const w = [avis('81.00', 'purchase')];
		const r = avertissementsDuDerapprochement(
			reponse({ kind: 'supplier_settlement', supplierInvoiceId: 6, warnings: w }),
		);
		expect(r.piece).toBe('supplier-invoice');
		expect(prendre(clePiece('supplier-invoice', 6))).toEqual(w);
		expect(prendre(clePiece('invoice', 6))).toEqual([]);
	});

	it('groupe : un total, ses pièces listées, rien de retenu (mutation : groupe retenu sur une fiche)', () => {
		const w = [avis('121.50', 'sale')];
		const pieces = [
			{ kind: 'invoice' as const, id: 7, number: 'F-7' },
			{ kind: 'invoice' as const, id: 8, number: null },
		];
		const r = avertissementsDuDerapprochement(
			reponse({ kind: 'grouped_settlement', cancelledInvoices: pieces, warnings: w }),
		);
		expect(r).toEqual({ warnings: w, piece: undefined, pieces });
		for (const id of [7, 8]) expect(prendre(clePiece('invoice', id))).toEqual([]);
	});

	it('groupe fournisseur : le côté se nomme (`cancelledInvoices[].kind`)', () => {
		const r = avertissementsDuDerapprochement(
			reponse({
				kind: 'grouped_settlement',
				cancelledInvoices: [{ kind: 'supplier_invoice', id: 7, number: 'FF-7' }],
				warnings: [avis('121.50', 'purchase')],
			}),
		);
		expect(r.piece).toBe('supplier-invoice');
	});

	it('aucun avertissement, ou réponse d’un serveur antérieur : rien, ni liste ni retenue', () => {
		const vide = avertissementsDuDerapprochement(
			reponse({ kind: 'grouped_settlement', cancelledInvoices: [{ kind: 'invoice', id: 7, number: 'F-7' }] }),
		);
		expect(vide).toEqual({ warnings: [], piece: undefined, pieces: [] });
		const ancien = reponse({ kind: 'invoice_settlement', invoiceId: 5 });
		delete ancien.warnings;
		expect(avertissementsDuDerapprochement(ancien).warnings).toEqual([]);
		expect(avertissementsDuDerapprochement(undefined).warnings).toEqual([]);
		expect(prendre(clePiece('invoice', 5))).toEqual([]);
	});
});
