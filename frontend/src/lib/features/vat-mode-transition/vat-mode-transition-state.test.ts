// Story 87-3b (AC-2, C-3b-10 ; mutation 11) — l'état d'affichage de la transition.
import { describe, expect, it } from 'vitest';
import { aCorrigerSansEtrePassee, etatDeLaTransition } from './vat-mode-transition-state';
import { piece, posted, proposal, vue } from './vat-mode-transition.test-helper';

describe('etatDeLaTransition', () => {
	it('`posted` l’emporte sur `reason` (le mode rechangé depuis la transition)', () => {
		expect(etatDeLaTransition(vue({ direction: null, reason: 'same_consideration', posted: posted(), proposal: null }))).toBe('posted');
	});
	it('`reason` sans `posted` → not_applicable', () => {
		expect(etatDeLaTransition(vue({ direction: null, reason: 'year_not_set', proposal: null }))).toBe('not_applicable');
	});
	it('`proposal` seul → proposed', () => {
		expect(etatDeLaTransition(vue())).toBe('proposed');
	});
	it('vue sans aucun des trois → invalid', () => {
		expect(etatDeLaTransition(vue({ proposal: null }))).toBe('invalid');
	});
	it('aCorrigerSansEtrePassee : proposée avec une pièce seulement', () => {
		expect(aCorrigerSansEtrePassee(vue())).toBe(true);
		expect(aCorrigerSansEtrePassee(vue({ proposal: proposal({ pieces: [] }) }))).toBe(false);
		expect(aCorrigerSansEtrePassee(vue({ posted: posted(), proposal: null }))).toBe(false);
		expect(aCorrigerSansEtrePassee(vue({ proposal: proposal({ pieces: [piece()] }) }))).toBe(true);
	});
	it('Story 87-6a2, 87-7b1 : année aux seules pièces ignorées → faux (rien à passer)', () => {
		expect(aCorrigerSansEtrePassee(vue({ proposal: proposal({ pieces: [], ignored: [{ kind: 'invoice', id: 5, label: 'F-5', reason: 'already_deferred' }] }) }))).toBe(false);
	});
});
