/**
 * Story tva1-1b (#394, AC-1) — règles proposées par l'écran, miroir de l'AC-4 de tva1-1a.
 * Le miroir exact du serveur est gardé par G31 (`crates/kesh-api/tests/textes_coherents.rs`) ;
 * ici, l'usage qu'en fait le dialogue.
 */
import { describe, it, expect } from 'vitest';
import * as regles from './vat-codes.rules';
import {
	VAT_CODE_RULES,
	GENRES_A_PART_DEDUCTIBLE,
	categoryRule,
	proposedFormBoxes,
	hasDeductible,
	isFormBoxAllowed,
	GENRES_A_AUTOLIQUIDATION,
	CHIFFRES_A_AUTOLIQUIDATION,
	autoliquidationAdmise,
} from './vat-codes.rules';
import { jeuSuisse } from './jeu-suisse.test-helper';

describe('règles des codes TVA', () => {
	// Story 81-6 (AC-2) : le chiffre 200, total que le décompte calcule, n'est le chiffre
	// d'aucun code ; la liste des chiffres non proposés, qui n'avait que lui, disparaît.
	it('la table ne porte pas 200 (miroir exact) et porte la vente sans chiffre', () => {
		expect(VAT_CODE_RULES.some((r) => r.formBox === 200)).toBe(false);
		expect(VAT_CODE_RULES).toContainEqual({ kind: 'sale', formBox: null, category: 'required' });
		expect('CHIFFRES_NON_PROPOSES' in regles).toBe(false);
	});

	it('chiffres proposés par genre, la valeur courante hors table comprise', () => {
		expect(proposedFormBoxes('sale')).toEqual([null, 205, 220, 221, 225, 230, 235, 280]);
		expect(proposedFormBoxes('sale', 200)).toEqual([null, 205, 220, 221, 225, 230, 235, 280, 200]);
		// Story 85-7a (C-0-17) : l'achat sans impôt préalable, sans chiffre.
		expect(proposedFormBoxes('purchase')).toEqual([400, 405, null]);
		// Story 83-4a (AC-12) : l'acquisition propose le chiffre de sa déduction, 400 ou 405.
		expect(proposedFormBoxes('acquisition')).toEqual([400, 405]);
		expect(proposedFormBoxes('outside')).toEqual([900, 910]);
		expect(proposedFormBoxes('correction')).toEqual([410, 415, 420]);
	});

	// Story 81-1c (AC-13) — 235 et 415 à catégorie exigée. Story 83-4a (AC-12) — l'acquisition à
	// 400 ou 405, catégorie exigée ; sans chiffre, ou à 383 ou 410, refusée.
	it('acquisition à 400 ou 405, 235 et 415 à catégorie exigée', () => {
		expect(VAT_CODE_RULES).toContainEqual({ kind: 'acquisition', formBox: 400, category: 'required' });
		expect(VAT_CODE_RULES).toContainEqual({ kind: 'acquisition', formBox: 405, category: 'required' });
		expect(isFormBoxAllowed('acquisition', null)).toBe(false);
		expect(isFormBoxAllowed('acquisition', 383)).toBe(false);
		expect(isFormBoxAllowed('acquisition', 410)).toBe(false);
		expect(categoryRule('sale', 235)).toBe('required');
		expect(categoryRule('correction', 415)).toBe('required');
		expect(categoryRule('correction', 410)).toBe('forbidden');
		expect(categoryRule('correction', 420)).toBe('forbidden');
	});

	it('une valeur courante hors table est montrée aussi', () => {
		expect(proposedFormBoxes('purchase', 999)).toEqual([400, 405, null, 999]);
	});

	it('catégorie exigée ou interdite selon le genre et le chiffre', () => {
		expect(categoryRule('sale', null)).toBe('required');
		expect(categoryRule('sale', 205)).toBe('required');
		expect(categoryRule('sale', 220)).toBe('forbidden');
		expect(categoryRule('purchase', 400)).toBe('required');
		expect(categoryRule('outside', 900)).toBe('forbidden');
		expect(categoryRule('purchase', null)).toBe('forbidden');
		expect(categoryRule('acquisition', null)).toBeNull();
	});

	it('chiffres admis', () => {
		expect(isFormBoxAllowed('sale', null)).toBe(true);
		expect(isFormBoxAllowed('sale', 200)).toBe(false);
		expect(isFormBoxAllowed('purchase', null)).toBe(true);
		expect(isFormBoxAllowed('purchase', 220)).toBe(false);
	});

	it('part déductible : impôt préalable et acquisitions seulement', () => {
		expect(GENRES_A_PART_DEDUCTIBLE).toEqual(['purchase', 'acquisition']);
		expect(hasDeductible('purchase')).toBe(true);
		// Story 85-7a (LOW-4) : l'achat sans impôt préalable n'a pas de part à scinder.
		expect(hasDeductible('purchase', null)).toBe(false);
		expect(hasDeductible('purchase', 405)).toBe(true);
		expect(hasDeductible('acquisition')).toBe(true);
		expect(hasDeductible('sale')).toBe(false);
		expect(hasDeductible('correction')).toBe(false);
	});
});

// Story 85-6b2 (AC-3) — l'attribut d'autoliquidation : vente sans catégorie aux chiffres 220 et
// 221 (le miroir exact de `valider_code` est gardé par G31).
describe('attribut d’autoliquidation', () => {
	it('admis seulement pour une vente sans catégorie à 220 ou 221', () => {
		expect(GENRES_A_AUTOLIQUIDATION).toEqual(['sale']);
		expect(CHIFFRES_A_AUTOLIQUIDATION).toEqual([220, 221]);
		expect(autoliquidationAdmise('sale', 220)).toBe(true);
		expect(autoliquidationAdmise('sale', 221)).toBe(true);
		for (const b of [null, 205, 225, 230, 235, 280]) expect(autoliquidationAdmise('sale', b)).toBe(false);
		expect(autoliquidationAdmise('purchase', 400)).toBe(false);
		expect(autoliquidationAdmise('outside', 900)).toBe(false);
		expect(autoliquidationAdmise('', 221)).toBe(false);
	});

	it('la fixture du jeu suisse : exactement un code à l’attribut, vente, 221, sans catégorie (identifiant 31)', () => {
		const avec = jeuSuisse().filter((c) => c.reverseCharge === true);
		expect(avec).toHaveLength(1);
		expect(avec[0]).toMatchObject({ id: 31, kind: 'sale', formBox: 221, rateCategory: null });
		expect(jeuSuisse().every((c) => typeof c.reverseCharge === 'boolean')).toBe(true);
		expect(jeuSuisse().map((c) => c.id).sort((a, b) => a - b)).toEqual(Array.from({ length: 31 }, (_, i) => i + 1));
	});
});
