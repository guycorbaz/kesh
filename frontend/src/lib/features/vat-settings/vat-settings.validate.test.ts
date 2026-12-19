// Story tva1-3 (AC-15) — logique du dialogue : périodicités par méthode (lues dans
// `rules`), taux forfaitaire offert à une association seulement, champs du reçu,
// regroupement des avertissements par nature, motif exigé.

import { describe, it, expect } from 'vitest';
import {
	groupWarnings,
	keepPeriodicity,
	needsReason,
	offeredMethods,
	periodicitiesFor,
	showsAuthorization,
	yearPayload,
} from './vat-settings.validate';
import type { VatRules, VatWarning } from './vat-settings.types';

const rules: VatRules = {
	periodicitiesByMethod: {
		effective: ['monthly', 'quarterly', 'yearly'],
		net_tax_rate: ['half_yearly', 'yearly'],
		flat_rate: ['monthly', 'quarterly', 'half_yearly', 'yearly'],
	},
	flatRateAllowed: false,
};

describe('vat-settings.validate', () => {
	it('les périodicités suivent la méthode, telles que le serveur les dit', () => {
		expect(periodicitiesFor(rules, 'effective')).toEqual(['monthly', 'quarterly', 'yearly']);
		expect(periodicitiesFor(rules, 'net_tax_rate')).toEqual(['half_yearly', 'yearly']);
	});

	it('la périodicité gardée au changement de méthode', () => {
		expect(keepPeriodicity(rules, 'net_tax_rate', 'quarterly')).toBe('half_yearly');
		expect(keepPeriodicity(rules, 'net_tax_rate', 'yearly')).toBe('yearly');
		expect(keepPeriodicity(rules, 'effective', 'half_yearly')).toBe('monthly');
	});

	it('le taux forfaitaire est offert à une association seulement', () => {
		expect(offeredMethods(rules)).toEqual(['effective', 'net_tax_rate']);
		expect(offeredMethods({ ...rules, flatRateAllowed: true })).toEqual([
			'effective',
			'net_tax_rate',
			'flat_rate',
		]);
	});

	it("la méthode courante d'une année en taux forfaitaire reste offerte (revue P1, L3)", () => {
		expect(offeredMethods(rules, 'flat_rate')).toEqual(['effective', 'net_tax_rate', 'flat_rate']);
		expect(offeredMethods(rules, 'effective')).toEqual(['effective', 'net_tax_rate']);
	});

	it("les champs d'autorisation ne valent qu'en mode reçu", () => {
		expect(showsAuthorization('received')).toBe(true);
		expect(showsAuthorization('agreed')).toBe(false);
		const base = {
			method: 'effective' as const,
			periodicity: 'quarterly' as const,
			receivedAuthorizedOn: '2030-01-01',
			afcReference: ' AFC-1 ',
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
		};
		expect(yearPayload({ ...base, consideration: 'agreed' })).toMatchObject({
			receivedAuthorizedOn: null,
			afcReference: null,
		});
		expect(yearPayload({ ...base, consideration: 'received' })).toMatchObject({
			receivedAuthorizedOn: '2030-01-01',
			afcReference: 'AFC-1',
		});
		expect(yearPayload({ ...base, consideration: 'received', afcReference: '  ' }).afcReference).toBeNull();
	});

	it('les avertissements se groupent par nature, dans l’ordre, groupes vides omis', () => {
		const w = (code: string, nature: VatWarning['nature']): VatWarning => ({
			code,
			nature,
			params: { year: 2031 },
		});
		const groupes = groupWarnings([
			w('YEARLY_CONDITIONS', 'to_verify'),
			w('MID_YEAR_CHANGE', 'exception'),
			w('YEAR_NOT_REGISTERED', 'information'),
			w('MONTHLY_CONDITIONS', 'to_verify'),
		]);
		expect(groupes.map((g) => [g.nature, g.warnings.length])).toEqual([
			['exception', 1],
			['to_verify', 2],
			['information', 1],
		]);
		expect(groupWarnings([w('YEARLY_CONDITIONS', 'to_verify')]).map((g) => g.nature)).toEqual([
			'to_verify',
		]);
		expect(needsReason([w('YEARLY_CONDITIONS', 'to_verify')])).toBe(false);
		expect(needsReason([w('MID_YEAR_CHANGE', 'exception')])).toBe(true);
	});
});
