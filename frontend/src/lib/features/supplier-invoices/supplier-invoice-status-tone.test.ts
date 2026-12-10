// Story 98-1 (#1970, AC2, AC6) — la table « état → ton » des factures fournisseurs, en toutes
// lettres. `open` s'affiche « Validée ».
import { describe, expect, it } from 'vitest';
import { supplierInvoiceStatusTone } from './supplier-invoice-status-tone';

describe('ton de l’état d’une facture fournisseur (98-1)', () => {
	it.each([
		['draft', 'neutral'],
		['open', 'info'],
		['paid', 'success'],
		['cancelled', 'danger'],
	])('%s → %s', (etat, ton) => {
		expect(supplierInvoiceStatusTone(etat)).toBe(ton);
	});

	it.each(['archived', '', 'toString'])('valeur inconnue « %s » → neutral', (etat) => {
		expect(supplierInvoiceStatusTone(etat)).toBe('neutral');
	});
});
