import { describe, expect, it } from 'vitest';
import { methodeTdfn, parTdfn } from './tdfn-method';
import type { VatStatusResponse } from './vat-settings.types';

describe('methodeTdfn (Story 86-3, AC-14b)', () => {
	it('vrai en TDFN et au taux forfaitaire seulement', () => {
		expect(methodeTdfn('net_tax_rate')).toBe(true);
		expect(methodeTdfn('flat_rate')).toBe(true);
		expect(methodeTdfn('effective')).toBe(false);
		expect(methodeTdfn(null)).toBe(false);
		expect(methodeTdfn(undefined)).toBe(false);
	});
});

// Story 86-4b (AC-1, C-4b-1) — `parTdfn(status)` : sujet, année réglée, méthode TDFN ou taux
// forfaitaire, contre-prestation convenue. Chaque faux sa ligne (mutation M1).
describe('parTdfn (Story 86-4b, AC-1)', () => {
	const statut = (
		method: 'effective' | 'net_tax_rate' | 'flat_rate',
		consideration: 'agreed' | 'received',
		subject = true,
	): VatStatusResponse => ({
		date: '2027-03-15',
		subject,
		reason: subject ? null : 'not_registered',
		registration: null,
		setting: {
			year: 2027,
			method,
			periodicity: 'half_yearly',
			consideration,
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
		},
	});

	it('vrai en TDFN convenue', () => {
		expect(parTdfn(statut('net_tax_rate', 'agreed'))).toBe(true);
	});
	it('vrai au taux forfaitaire convenu', () => {
		expect(parTdfn(statut('flat_rate', 'agreed'))).toBe(true);
	});
	it('faux en méthode effective', () => {
		expect(parTdfn(statut('effective', 'agreed'))).toBe(false);
	});
	it('faux en TDFN reçue (C-0-11)', () => {
		expect(parTdfn(statut('net_tax_rate', 'received'))).toBe(false);
	});
	it('faux au taux forfaitaire reçu', () => {
		expect(parTdfn(statut('flat_rate', 'received'))).toBe(false);
	});
	it('faux pour une société non assujettie à la date', () => {
		expect(parTdfn(statut('net_tax_rate', 'agreed', false))).toBe(false);
	});
	it("faux pour une année non réglée (setting nul)", () => {
		expect(parTdfn({ ...statut('net_tax_rate', 'agreed'), reason: 'year_not_set', setting: null })).toBe(false);
	});
	it('faux sans statut (en vol ou en échec : null ou undefined)', () => {
		expect(parTdfn(null)).toBe(false);
		expect(parTdfn(undefined)).toBe(false);
	});
});
