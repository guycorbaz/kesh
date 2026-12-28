// L'avis des factures écrites sans code TVA : la liste, ses liens, le texte qui ne préjuge pas
// d'une correction déjà passée ; rien sans pièce.
import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import type { VatFormUncodedDocument } from './vat-form.types';
import VatFormUncodedDocuments from './VatFormUncodedDocuments.svelte';

function piece(p: Partial<VatFormUncodedDocument> = {}): VatFormUncodedDocument {
	return {
		kind: 'invoice',
		id: 12,
		number: '2027-004',
		contactName: 'Client fictif SA',
		documentDate: '2027-02-10',
		entryId: 88,
		countedOn: '2027-04-15',
		...p,
	};
}

describe('VatFormUncodedDocuments', () => {
	it('rien sans pièce', () => {
		render(VatFormUncodedDocuments, { documents: [] });
		expect(screen.queryByTestId('vat-form-uncoded')).toBeNull();
	});

	it('un avis de statut, une ligne et un lien par pièce, dates suisses', () => {
		render(VatFormUncodedDocuments, {
			// Le même identifiant dans les deux genres : la clé de liste porte le genre.
			documents: [piece(), piece({ kind: 'supplierInvoice', number: null })],
		});
		const avis = screen.getByTestId('vat-form-uncoded');
		expect(avis.getAttribute('role')).toBe('status');
		expect(avis.textContent).toContain('Si vous ne les avez pas déjà corrigées');
		expect(avis.textContent).toContain('ne bloque ni le calcul ni le dépôt');
		expect(screen.getAllByTestId('vat-form-uncoded-entry')).toHaveLength(2);
		const client = screen.getByTestId('vat-form-uncoded-link-invoice-12');
		expect(client.getAttribute('href')).toBe('/invoices/12');
		expect(client.textContent).toBe('Facture client 2027-004');
		const fournisseur = screen.getByTestId('vat-form-uncoded-link-supplierInvoice-12');
		expect(fournisseur.getAttribute('href')).toBe('/supplier-invoices/12');
		expect(fournisseur.textContent).toBe('Facture fournisseur #12');
		expect(avis.textContent).toContain('Client fictif SA, du 10.02.2027, à compter au 15.04.2027');
	});

	it.each([
		[20, 20, null],
		[21, 20, 'et 1 autre facture'],
		[23, 20, 'et 3 autres factures'],
	])('%i pièces : %i lignes, reste « %s »', (total, lignes, reste) => {
		render(VatFormUncodedDocuments, {
			documents: Array.from({ length: total }, (_, i) => piece({ id: i + 1 })),
		});
		expect(screen.getAllByTestId('vat-form-uncoded-entry')).toHaveLength(lignes);
		// L'ordre du serveur : les premières restent, la suite est comptée.
		expect(screen.getByTestId('vat-form-uncoded-link-invoice-1')).toBeTruthy();
		expect(screen.queryByTestId('vat-form-uncoded-link-invoice-21')).toBeNull();
		expect(screen.queryByTestId('vat-form-uncoded-others')?.textContent?.trim() ?? null).toBe(reste);
	});
});
