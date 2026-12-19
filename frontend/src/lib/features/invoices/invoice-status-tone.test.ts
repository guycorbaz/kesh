// Story 98-1 (#1970, AC2, AC6) — la table « état → ton » des factures, en toutes lettres.
import { describe, expect, it } from 'vitest';
import { invoiceStatusTone } from './invoice-status-tone';

describe('ton de l’état d’une facture (98-1)', () => {
	it.each([
		['draft', 'neutral'],
		['validated', 'info'],
		['cancelled', 'danger'],
	])('%s → %s', (etat, ton) => {
		expect(invoiceStatusTone(etat)).toBe(ton);
	});

	// `toString` : une lecture directe de la table rendrait la fonction héritée d'`Object`.
	it.each(['archived', '', 'toString'])('valeur inconnue « %s » → neutral', (etat) => {
		expect(invoiceStatusTone(etat)).toBe('neutral');
	});
});
