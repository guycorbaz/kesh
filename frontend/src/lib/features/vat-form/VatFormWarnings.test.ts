// Story 83-2b (AC-6) — le bloc des avertissements du formulaire : `alert` avec un bloquant,
// `status` sinon, rien sans avertissement ; une ligne par code dans l'ordre de la table, le
// nombre d'avertissements (non de lignes), une entrée par avertissement, le lien vers les lignes
// non comptées réservé aux codes bloquants, un code inconnu sous son code brut.
import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import VatFormWarnings from './VatFormWarnings.svelte';
import { formulaire } from './vat-form.test-helper';
import type { VatFormWarning } from './vat-form.types';

const lignes = formulaire().lines;

function rendre(warnings: VatFormWarning[], onShowUncounted = vi.fn()) {
	render(VatFormWarnings, { warnings, lines: lignes, onShowUncounted });
	return onShowUncounted;
}

describe('VatFormWarnings', () => {
	it('aucun avertissement → pas de bloc', () => {
		rendre([]);
		expect(screen.queryByTestId('vat-form-warnings')).toBeNull();
	});

	it('bloquant → role alert, phrase « à corriger avant le dépôt », lien vers les lignes non comptées', async () => {
		const ouvrir = rendre([
			{ code: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION', lineId: 8, date: '2025-01-15', blocking: true },
		]);
		const bloc = screen.getByTestId('vat-form-warnings');
		expect(bloc.getAttribute('role')).toBe('alert');
		expect(bloc.textContent).toContain('à corriger avant le dépôt');
		expect(bloc.textContent).toContain('Ligne de TVA d’un jour non inscrit au registre');
		await fireEvent.click(screen.getByTestId('vat-form-warning-show-uncounted-VAT_FORM_LINE_OUTSIDE_REGISTRATION'));
		expect(ouvrir).toHaveBeenCalledTimes(1);
	});

	it('non bloquant seul → role status, sans lien vers les lignes non comptées', () => {
		rendre([{ code: 'VAT_FORM_DECLARED_BASE_IGNORED', lineId: 9, blocking: false }]);
		const bloc = screen.getByTestId('vat-form-warnings');
		expect(bloc.getAttribute('role')).toBe('status');
		expect(bloc.textContent).not.toContain('à corriger avant le dépôt');
		expect(screen.queryByTestId('vat-form-warning-show-uncounted-VAT_FORM_DECLARED_BASE_IGNORED')).toBeNull();
	});

	it('deux avertissements d’un code dont un sans lineId → « 2 » et deux entrées', () => {
		rendre([
			{ code: 'VAT_FORM_BOX_UNRESOLVED', lineId: 1, category: 'normal', date: '2025-05-10', blocking: true },
			{ code: 'VAT_FORM_BOX_UNRESOLVED', blocking: true },
		]);
		expect(screen.getByTestId('vat-form-warning-count-VAT_FORM_BOX_UNRESOLVED').textContent).toMatch(/\b2\b/);
		const entrees = screen.getAllByTestId('vat-form-warning-entry');
		expect(entrees).toHaveLength(2);
		// La première porte sa date, sa catégorie et le lien vers l'écriture de sa ligne.
		expect(entrees[0].textContent).toContain('10.05.2025');
		expect(entrees[0].textContent).toContain('normal');
		const lien = entrees[0].querySelector('a');
		expect(lien?.getAttribute('href')).toBe('/journal-entries/10?lineId=1');
		// La seconde ne vise aucune ligne du formulaire.
		expect(entrees[1].querySelector('a')).toBeNull();
		expect(entrees[1].textContent).toContain('ne vise aucune ligne du formulaire');
	});

	it('une ligne par code, dans l’ordre de la table ; un lineId hors de lines ne fait pas de lien', () => {
		rendre([
			{ code: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION', lineId: 999, blocking: true },
			{ code: 'VAT_FORM_FOREIGN_LINE_IGNORED', lineId: 998, blocking: false },
		]);
		const groupes = screen.getAllByTestId(/^vat-form-warning-group-/);
		expect(groupes.map((g) => g.dataset.testid)).toEqual([
			'vat-form-warning-group-VAT_FORM_FOREIGN_LINE_IGNORED',
			'vat-form-warning-group-VAT_FORM_LINE_OUTSIDE_REGISTRATION',
		]);
		for (const e of screen.getAllByTestId('vat-form-warning-entry')) {
			expect(e.querySelector('a')).toBeNull();
			expect(e.textContent).toContain('ne vise aucune ligne du formulaire');
		}
	});

	it('une entrée sans date ni catégorie ne commence pas par un tiret', () => {
		rendre([{ code: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION', lineId: 2, blocking: true }]);
		expect(screen.getByTestId('vat-form-warning-entry').textContent?.trim()).toBe('10');
	});

	it('un code de 83-4a (non bloquant) rendu sous son titre, sans lien vers les lignes non comptées', () => {
		rendre([{ code: 'VAT_FORM_CORRECTION_NEGATIVE', box: 415, blocking: false }]);
		expect(screen.getByTestId('vat-form-warnings').getAttribute('role')).toBe('status');
		expect(screen.getByTestId('vat-form-warning-group-VAT_FORM_CORRECTION_NEGATIVE').textContent).toContain(
			'Chiffre de correction de l’impôt préalable négatif',
		);
		expect(screen.queryByTestId('vat-form-warning-show-uncounted-VAT_FORM_CORRECTION_NEGATIVE')).toBeNull();
	});

	it('Story 85-8a1 — un code d’achat sur un produit : non bloquant, son titre dit l’effet au chiffre 200', () => {
		rendre([{ code: 'VAT_FORM_PURCHASE_CODE_ON_REVENUE', lineId: 2, blocking: false }]);
		const bloc = screen.getByTestId('vat-form-warnings');
		expect(bloc.getAttribute('role')).toBe('status');
		expect(
			screen.getByTestId('vat-form-warning-group-VAT_FORM_PURCHASE_CODE_ON_REVENUE').textContent,
		).toContain('ce montant ne sera pas pris en compte au chiffre 200');
		// Revue de code P1, L1 : texte neutre, juste au débit comme au crédit.
		expect(
			screen.getByTestId('vat-form-warning-group-VAT_FORM_PURCHASE_CODE_ON_REVENUE').textContent,
		).not.toMatch(/vente|réduit/);
		expect(screen.queryByTestId('vat-form-warning-show-uncounted-VAT_FORM_PURCHASE_CODE_ON_REVENUE')).toBeNull();
	});

	it('un code inconnu s’affiche sous son code brut, après les codes connus', () => {
		rendre([
			{ code: 'VAT_FORM_SOMETHING_NEW', blocking: false },
			{ code: 'VAT_FORM_RATE_OF_OTHER_PERIOD', lineId: 2, blocking: false },
		]);
		const groupes = screen.getAllByTestId(/^vat-form-warning-group-/);
		expect(groupes[1].textContent).toContain('VAT_FORM_SOMETHING_NEW');
		expect(groupes[0].textContent).toContain('TVA au taux d’une autre période');
	});

	it('83-3b : les deux codes de 83-4a portent leur message détaillé et le lien de leur entrée', () => {
		rendre([
			{ code: 'VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT', lineId: 7, expected: '8.10', found: '16.20', blocking: false },
			{ code: 'VAT_FORM_CORRECTION_NEGATIVE', box: 415, lineId: 2, blocking: false },
		]);
		expect(screen.getByTestId('vat-form-warnings').getAttribute('role')).toBe('status');
		const nd = screen.getByTestId('vat-form-warning-group-VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT');
		expect(nd.textContent).toContain('Impôt préalable déduit au-delà de la part déductible');
		expect(nd.querySelector('[data-testid="vat-form-warning-detail"]')?.textContent).toContain('(16.20) dépasse la part déductible attendue (8.10)');
		expect(nd.querySelector('a')?.getAttribute('href')).toBe('/journal-entries/12?lineId=7');
		const neg = screen.getByTestId('vat-form-warning-group-VAT_FORM_CORRECTION_NEGATIVE');
		expect(neg.querySelector('[data-testid="vat-form-warning-detail"]')?.textContent).toContain('Le chiffre 415');
		expect(neg.querySelectorAll('a')).toHaveLength(1);
	});

	it('83-3b : deux avertissements du même code → deux entrées, chacune son message ; sans lineId → message et « ne vise aucune ligne »', () => {
		rendre([
			{ code: 'VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT', lineId: 7, expected: '8.10', found: '16.20', blocking: false },
			{ code: 'VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT', expected: '1.00', found: '2.00', blocking: false },
		]);
		const entrees = screen.getAllByTestId('vat-form-warning-entry');
		expect(entrees).toHaveLength(2);
		expect(entrees[0].textContent).toContain('(16.20)');
		expect(entrees[1].textContent).toContain('(2.00)');
		expect(entrees[1].querySelector('a')).toBeNull();
		expect(entrees[1].textContent).toContain('ne vise aucune ligne du formulaire');
	});

	it('83-3b : un avertissement d’un autre code n’a aucun message détaillé', () => {
		rendre([{ code: 'VAT_FORM_DECLARED_BASE_IGNORED', lineId: 9, blocking: false }]);
		expect(screen.queryByTestId('vat-form-warning-detail')).toBeNull();
	});
});
