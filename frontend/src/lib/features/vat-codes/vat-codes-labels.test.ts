/**
 * Story tva1-1b (#394, AC-2) — libellés de l'écran : genre, méthode, chiffre du
 * formulaire (tables littérales, gardées par G32 côté serveur), libellé d'un code
 * (clé résolue, texte libre), catégorie par l'assistant partagé.
 */
import { describe, it, expect, vi } from 'vitest';

const calls: Array<[string, string]> = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		calls.push([k, fallback]);
		if (k === 'vat-code-std-tva') return 'Ventes au taux normal';
		if (k === 'vat-code-std-tva-description') return 'Livraisons et prestations au taux normal';
		return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a])) : fallback;
	},
}));

import * as libelles from './vat-codes-labels';
import {
	VAT_CODE_KIND_LABELS,
	VAT_CODE_FORM_BOX_LABELS,
	kindLabel,
	formBoxLabel,
	codeLabel,
	codeDescription,
	formBoxDisplay,
} from './vat-codes-labels';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';

describe('libellés de l’écran des codes TVA', () => {
	it('genre et chiffre par leur famille de clés', () => {
		calls.length = 0;
		expect(kindLabel('purchase')).toBe('Impôt préalable');
		expect(formBoxLabel(220)).toBe(VAT_CODE_FORM_BOX_LABELS['220'][1]);
		expect(calls.map((c) => c[0])).toEqual(['vat-codes-kind-purchase', 'vat-codes-box-220']);
	});

	// Story 81-6 (AC-5) : les méthodes passent à l'assistant partagé `vatMethodLabel`
	// (`lib/shared/utils/vat-method-label.ts`), commun aux réglages et aux codes.
	it('aucun libellé de méthode propre à l’écran', () => {
		expect('methodLabel' in libelles).toBe(false);
		expect('VAT_CODE_METHOD_LABELS' in libelles).toBe(false);
	});

	it('valeur inconnue : rendue brute, sans clé', () => {
		calls.length = 0;
		expect(kindLabel('autre')).toBe('autre');
		expect(formBoxLabel(999)).toBe('999');
		expect(calls).toEqual([]);
	});

	it('tables : les cinq genres, les quatorze chiffres (sans 200)', () => {
		expect(Object.keys(VAT_CODE_KIND_LABELS)).toEqual([
			'sale',
			'purchase',
			'acquisition',
			'outside',
			'correction',
		]);
		// Story 81-6 (AC-2) : 200, total que le décompte calcule, n'est le chiffre d'aucun code.
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).not.toContain('200');
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).toEqual([
			'205', '220', '221', '225', '230', '235', '280', '400', '405', '410', '415', '420', '900',
			'910',
		]);
		expect(formBoxLabel(200)).toBe('200');
		// Story 81-1c (AC-13) : 235 ajouté, 383 retiré (chiffre déduit du taux).
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).toContain('235');
		expect(Object.keys(VAT_CODE_FORM_BOX_LABELS)).not.toContain('383');
		expect(formBoxLabel(383)).toBe('383');
	});

	it('libellé d’un code : clé du jeu résolue, texte libre tel quel', () => {
		expect(codeLabel({ label: 'vat-code-std-tva' })).toBe('Ventes au taux normal');
		expect(codeLabel({ label: 'Ma vente' })).toBe('Ma vente');
	});

	it('description d’un code du jeu ; aucune pour un texte libre (Story 81-1c, AC-13)', () => {
		expect(codeDescription({ label: 'vat-code-std-tva' })).toBe(
			'Livraisons et prestations au taux normal',
		);
		expect(codeDescription({ label: 'vat-code-std-inconnu' })).toBeNull();
		expect(codeDescription({ label: 'Ma vente' })).toBeNull();
	});

	it('chiffre affiché : posé, déduit à la date, déduit sans valeur (Story 81-1c, AC-13)', () => {
		expect(formBoxDisplay({ kind: 'sale', formBox: 220 })).toBe(
			`220 — ${VAT_CODE_FORM_BOX_LABELS['220'][1]}`,
		);
		expect(formBoxDisplay({ kind: 'sale', formBox: null, atDate: { formBox: 303 } })).toBe(
			'déduit du taux (303 aujourd’hui)',
		);
		expect(formBoxDisplay({ kind: 'sale', formBox: null, atDate: { formBox: null } })).toBe(
			'chiffre déduit du taux à la date',
		);
		expect(formBoxDisplay({ kind: 'sale', formBox: null })).toBe('chiffre déduit du taux à la date');
	});

	// Story 85-7a (registre C-0-17) — l'achat sans impôt préalable ne compte à aucun chiffre :
	// jamais « déduit du taux », même avec une valeur à la date.
	it('chiffre absent d’un achat : aucun chiffre', () => {
		expect(formBoxDisplay({ kind: 'purchase', formBox: null })).toBe(
			'aucun chiffre (sans impôt préalable)',
		);
		expect(formBoxDisplay({ kind: 'purchase', formBox: null, atDate: { formBox: 303 } })).toBe(
			'aucun chiffre (sans impôt préalable)',
		);
	});

	it('chiffre d’une acquisition : dette à la date et déduction (Story 83-4a, AC-16)', () => {
		expect(formBoxDisplay({ kind: 'acquisition', formBox: 405, atDate: { formBox: 383 } })).toBe(
			'383 aujourd’hui, déduction au 405',
		);
		expect(formBoxDisplay({ kind: 'acquisition', formBox: 400 })).toBe(
			'chiffre déduit du taux à la date, déduction au 400',
		);
		expect(formBoxDisplay({ kind: 'acquisition', formBox: 400, atDate: { formBox: null } })).toBe(
			'chiffre déduit du taux à la date, déduction au 400',
		);
		// Acquisition antérieure (sans chiffre, ou à 383 posé par SQL) : aucun chiffre du code
		// affiché, aucune déduction nommée.
		for (const formBox of [null, 383]) {
			expect(formBoxDisplay({ kind: 'acquisition', formBox, atDate: { formBox: 383 } })).toBe(
				'déduit du taux (383 aujourd’hui)',
			);
			expect(formBoxDisplay({ kind: 'acquisition', formBox })).toBe('chiffre déduit du taux à la date');
		}
	});

	it('catégorie : clé vat-category-, la catégorie pour repli', () => {
		calls.length = 0;
		expect(vatCategoryLabel('normal')).toBe('normal');
		expect(calls).toEqual([['vat-category-normal', 'normal']]);
	});
});
