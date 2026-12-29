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

// Story 86-2 (AC-10, C-2-10, M8) — les règles d'un code d'activité (miroir de `valider_code`,
// 86-1b AC-2) et la règle de l'epic : une vente imposable sans chiffre valide en TDFN ou au taux
// forfaitaire exige une activité — seulement pour un code `CH`, et sans refuser au `PUT` un code
// lu déjà dans ce cas qui n'ajoute aucune de ces méthodes (tolérance de l'existant, C-1-11).
describe('code d’activité', () => {
	const tdfn = (over: Partial<VatCodeFormInput> = {}) => form({ methods: ['net_tax_rate'], ...over });

	it('code d’activité valide : vente sans chiffre, catégorie, TDFN ou taux forfaitaire', () => {
		expect(validateVatCodeForm(tdfn({ activityId: 4 }))).toBeNull();
		expect(validateVatCodeForm(tdfn({ activityId: 4, methods: ['net_tax_rate', 'flat_rate'] }))).toBeNull();
	});

	it('méthode effective cochée, chiffre posé, genre autre que la vente, catégorie absente', () => {
		expect(validateVatCodeForm(tdfn({ activityId: 4, methods: ['effective', 'net_tax_rate'] }))).toBe(
			'activity-methods',
		);
		expect(validateVatCodeForm(tdfn({ activityId: 4, formBox: 220, rateCategory: '' }))).toBe('activity-form-box');
		expect(
			validateVatCodeForm(tdfn({ activityId: 4, kind: 'purchase', formBox: 400, deductible: '100' })),
		).toBe('activity-form-box');
		expect(validateVatCodeForm(tdfn({ activityId: 4, rateCategory: '' }))).toBe('category-required');
	});

	it('vente sans chiffre ni activité valide en TDFN ou au taux forfaitaire : activité exigée', () => {
		expect(validateVatCodeForm(tdfn())).toBe('activity-required');
		expect(validateVatCodeForm(tdfn({ methods: ['effective', 'flat_rate'] }))).toBe('activity-required');
		expect(validateVatCodeForm(form())).toBeNull();
		// Un chiffre posé (exportation, 220) n'est pas une vente imposable : aucune activité exigée.
		expect(validateVatCodeForm(tdfn({ formBox: 220, rateCategory: '' }))).toBeNull();
	});

	it('code d’une autre juridiction : jamais exigée (M8)', () => {
		expect(validateVatCodeForm(tdfn({ jurisdiction: 'DE' }))).toBeNull();
		expect(validateVatCodeForm(tdfn({ jurisdiction: 'CH' }))).toBe('activity-required');
	});

	it('tolérance de l’existant : code lu déjà vente sans activité valide en TDFN (M8)', () => {
		const original = { kind: 'sale' as const, formBox: null, activityId: null, methods: ['net_tax_rate' as const] };
		// Libellé seul changé : aucune erreur.
		expect(validateVatCodeForm(tdfn({ label: 'Autre libellé', original }))).toBeNull();
		// On retire une méthode : toujours toléré.
		expect(validateVatCodeForm(tdfn({ methods: ['effective'], original }))).toBeNull();
		// On ajoute le taux forfaitaire : exigée.
		expect(validateVatCodeForm(tdfn({ methods: ['net_tax_rate', 'flat_rate'], original }))).toBe(
			'activity-required',
		);
	});

	it('code lu achat dont on change le genre en vente, méthodes inchangées : exigée', () => {
		const original = { kind: 'purchase' as const, formBox: 400, activityId: null, methods: ['net_tax_rate' as const] };
		expect(validateVatCodeForm(tdfn({ original }))).toBe('activity-required');
	});

	it('code lu d’activité dont on retire l’activité : exigée', () => {
		const original = { kind: 'sale' as const, formBox: null, activityId: 4, methods: ['net_tax_rate' as const] };
		expect(validateVatCodeForm(tdfn({ original }))).toBe('activity-required');
	});
});
