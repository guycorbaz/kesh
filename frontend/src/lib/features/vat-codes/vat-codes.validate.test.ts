/**
 * Story tva1-1b (#394, AC-1, AC-4) — validation du dialogue d'un code TVA, avant tout
 * envoi : longueurs rognées, genre, méthodes, part déductible lue par `decimalOf`, règles
 * du tableau de l'AC-4 de tva1-1a.
 */
import { describe, it, expect } from 'vitest';
import {
	validateVatCodeForm,
	validateDeductible,
	deductiblePayload,
	type VatCodeFormInput,
} from './vat-codes.validate';

function form(over: Partial<VatCodeFormInput> = {}): VatCodeFormInput {
	return {
		code: 'X1',
		label: 'Vente test',
		kind: 'sale',
		formBox: null,
		rateCategory: 'normal',
		methods: ['effective'],
		deductible: '100',
		...over,
	};
}

describe('part déductible — lue par decimalOf, envoyée au point', () => {
	it.each([
		[50, null],
		[100, null],
		[0, null],
		['12,5', null],
		['12.50', null],
		[12.5, null],
	])('%j est admise', (v, attendu) => {
		expect(validateDeductible(v as string | number | null)).toBe(attendu);
	});

	it.each([
		[null, 'deductible-required'],
		['', 'deductible-required'],
		['   ', 'deductible-required'],
		['abc', 'deductible-invalid'],
		[100.01, 'deductible-range'],
		['100,01', 'deductible-range'],
		[-1, 'deductible-range'],
		[12.345, 'deductible-decimals'],
		['12,345', 'deductible-decimals'],
	])('%j est refusée : %s', (v, attendu) => {
		expect(validateDeductible(v as string | number | null)).toBe(attendu);
	});

	it('la virgule devient point après decimalOf ; 100 hors des genres qui la portent', () => {
		expect(deductiblePayload('purchase', '12,5')).toBe('12.5');
		expect(deductiblePayload('purchase', 50)).toBe('50');
		expect(deductiblePayload('acquisition', '80.25')).toBe('80.25');
		expect(deductiblePayload('sale', '50')).toBe('100');
		expect(deductiblePayload('outside', null)).toBe('100');
	});
});

describe('validateVatCodeForm', () => {
	it('un code valide passe', () => {
		expect(validateVatCodeForm(form())).toBeNull();
		expect(
			validateVatCodeForm(form({ kind: 'purchase', formBox: 400, deductible: 50 })),
		).toBeNull();
		expect(
			validateVatCodeForm(form({ kind: 'sale', formBox: 220, rateCategory: '' })),
		).toBeNull();
	});

	it('code et libellé rognés, puis bornés', () => {
		expect(validateVatCodeForm(form({ code: '   ' }))).toBe('code-required');
		expect(validateVatCodeForm(form({ code: 'A'.repeat(17) }))).toBe('code-too-long');
		expect(validateVatCodeForm(form({ code: ` ${'A'.repeat(16)} ` }))).toBeNull();
		expect(validateVatCodeForm(form({ label: '' }))).toBe('label-required');
		expect(validateVatCodeForm(form({ label: 'L'.repeat(129) }))).toBe('label-too-long');
		expect(validateVatCodeForm(form({ label: ` ${'L'.repeat(128)} ` }))).toBeNull();
	});

	it('genre requis, au moins une méthode', () => {
		expect(validateVatCodeForm(form({ kind: '' }))).toBe('kind-required');
		expect(validateVatCodeForm(form({ methods: [] }))).toBe('methods-required');
	});

	it('règles du tableau : chiffre et catégorie', () => {
		expect(validateVatCodeForm(form({ kind: 'acquisition', formBox: null }))).toBe(
			'form-box-required',
		);
		// Story 85-7a (C-0-17) : l'achat sans impôt préalable, sans chiffre ni catégorie. Une
		// catégorie posée sans chiffre (revue de code P3, LOW-4) : c'est le chiffre qui manque.
		expect(validateVatCodeForm(form({ kind: 'purchase', formBox: null }))).toBe(
			'form-box-required',
		);
		expect(
			validateVatCodeForm(form({ kind: 'purchase', formBox: null, rateCategory: '' })),
		).toBeNull();
		// Sa part déductible n'est pas jugée : elle part à 100.
		expect(
			validateVatCodeForm(
				form({ kind: 'purchase', formBox: null, rateCategory: '', deductible: '50' }),
			),
		).toBeNull();
		expect(deductiblePayload('purchase', '50', null)).toBe('100');
		expect(deductiblePayload('purchase', '50', 400)).toBe('50');
		// Une vente à 220 avec catégorie reste « catégorie de trop » (aucun chiffre oublié).
		expect(validateVatCodeForm(form({ formBox: 220 }))).toBe('category-forbidden');
		expect(validateVatCodeForm(form({ kind: 'purchase', formBox: 220 }))).toBe(
			'form-box-not-allowed',
		);
		expect(validateVatCodeForm(form({ rateCategory: '' }))).toBe('category-required');
		expect(validateVatCodeForm(form({ formBox: 230, rateCategory: 'normal' }))).toBe(
			'category-forbidden',
		);
	});

	it('la part déductible ne se juge que pour les genres qui la portent', () => {
		expect(validateVatCodeForm(form({ deductible: null }))).toBeNull();
		expect(
			validateVatCodeForm(form({ kind: 'purchase', formBox: 400, deductible: null })),
		).toBe('deductible-required');
		expect(
			validateVatCodeForm(form({ kind: 'acquisition', formBox: 405, deductible: 100.01 })),
		).toBe('deductible-range');
	});

	// Story 83-4a (AC-12) — l'acquisition exige le chiffre de sa déduction (400 ou 405) et une
	// catégorie ; 383 est refusé ; le 415 sans catégorie est refusé.
	it('acquisition à chiffre de déduction, 415 à catégorie', () => {
		expect(validateVatCodeForm(form({ kind: 'acquisition', formBox: 400 }))).toBeNull();
		expect(validateVatCodeForm(form({ kind: 'acquisition', formBox: 405 }))).toBeNull();
		expect(validateVatCodeForm(form({ kind: 'acquisition', formBox: null }))).toBe(
			'form-box-required',
		);
		expect(
			validateVatCodeForm(form({ kind: 'acquisition', formBox: 400, rateCategory: '' })),
		).toBe('category-required');
		expect(validateVatCodeForm(form({ kind: 'acquisition', formBox: 383 }))).toBe(
			'form-box-not-allowed',
		);
		expect(
			validateVatCodeForm(form({ kind: 'correction', formBox: 415, rateCategory: '' })),
		).toBe('category-required');
		expect(validateVatCodeForm(form({ kind: 'sale', formBox: 235 }))).toBeNull();
	});
});
