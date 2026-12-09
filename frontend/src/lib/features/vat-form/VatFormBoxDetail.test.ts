// Story 83-2b (AC-7) — le détail d'un chiffre : les lignes qui y contribuent dans l'ordre de
// `lines`, leurs liens d'écriture, la contribution ; deux colonnes et deux totaux pour une ligne
// 3xx/38x ; somme des contributions affichées = montant(s) du chiffre, comparée par valeur.
import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import { parseUnits } from '$lib/features/reconciliation/group-settlement';
import VatFormBoxDetail, { detailTarget } from './VatFormBoxDetail.svelte';
import { formulaire, ligne } from './vat-form.test-helper';

/** La valeur exacte d'un total (attribut `data-value`), comparée par valeur. */
function valeur(testid: string): bigint | null {
	return parseUnits(screen.getByTestId(testid).dataset.value ?? null);
}

describe('VatFormBoxDetail', () => {
	it('une ligne 3xx : base et impôt en deux colonnes, totaux = base et tax de la ligne', () => {
		const form = formulaire();
		render(VatFormBoxDetail, { form, box: 303, rate: '8.1', onClose: vi.fn() });
		const detail = screen.getByTestId('vat-form-detail');
		// L1 (base) et les deux lignes de TVA de la même base (L2, L3), dans l'ordre de `lines`.
		const rangs = detail.querySelectorAll('tbody tr');
		expect([...rangs].map((r) => r.getAttribute('data-line-id'))).toEqual(['1', '2', '3']);
		expect(valeur('vat-form-detail-total-base')).toBe(parseUnits('1000.00'));
		expect(valeur('vat-form-detail-total-tax')).toBe(parseUnits('81.00'));
		expect(screen.getByTestId('vat-form-line-contribution-base-1').textContent).toContain('1’000.00');
		expect(screen.getByTestId('vat-form-line-contribution-tax-1').textContent?.trim()).toBe('');
		// Lien vers l'écriture, la ligne surlignée.
		const lien = screen.getByTestId('vat-form-line-entry-2') as HTMLAnchorElement;
		expect(lien.getAttribute('href')).toBe('/journal-entries/10?lineId=2');
	});

	it('un autre chiffre : une colonne, total = montant du chiffre (200 sur deux taux)', () => {
		const form = formulaire();
		render(VatFormBoxDetail, { form, box: 200, rate: null, onClose: vi.fn() });
		const rangs = screen.getByTestId('vat-form-detail').querySelectorAll('tbody tr');
		expect([...rangs].map((r) => r.getAttribute('data-line-id'))).toEqual(['1', '4']);
		expect(valeur('vat-form-detail-total')).toBe(parseUnits('1500.00'));
		expect(screen.queryByTestId('vat-form-detail-total-base')).toBeNull();
	});

	it('la contribution d’une ligne est la somme de ses contributions du (chiffre, taux, part)', () => {
		const form = formulaire({
			figures: formulaire().figures.map((f) => (f.box === 400 ? { box: 400, amount: '30.00' } : f)),
			lines: [
				ligne({
					lineId: 1,
					entryId: 5,
					contributions: [
						{ box: 400, rate: null, part: 'tax', amount: '10.00' },
						{ box: 400, rate: null, part: 'tax', amount: '20.00' },
					],
				}),
			],
		});
		render(VatFormBoxDetail, { form, box: 400, rate: null, onClose: vi.fn() });
		expect(screen.getByTestId('vat-form-line-contribution-1').textContent).toContain('30.00');
		expect(valeur('vat-form-detail-total')).toBe(parseUnits('30.00'));
	});

	it('deux formulaires dont les chiffres diffèrent (302 et 303) : rien d’écrit en dur', () => {
		const form = formulaire({
			suppliesPerRate: [{ box: 302, category: 'normal', rate: '7.70', base: '100.00', tax: '7.70' }],
			lines: [
				ligne({
					lineId: 1,
					entryId: 5,
					contributions: [{ box: 302, rate: '7.70', part: 'base', amount: '100.00' }],
				}),
				ligne({
					lineId: 2,
					entryId: 5,
					vatRole: 'tax',
					contributions: [{ box: 302, rate: '7.70', part: 'tax', amount: '7.70' }],
				}),
			],
		});
		render(VatFormBoxDetail, { form, box: 302, rate: '7.7', onClose: vi.fn() });
		expect(valeur('vat-form-detail-total-base')).toBe(parseUnits('100.00'));
		expect(valeur('vat-form-detail-total-tax')).toBe(parseUnits('7.70'));
		expect(screen.getByTestId('vat-form-detail').textContent).toMatch(/\b302\b/);
	});

	it('un montant à reste sous le centime se lit à quatre décimales, un autre à deux (revue P1, M1)', () => {
		const form = formulaire({
			lines: [
				ligne({
					lineId: 1,
					entryId: 5,
					declaredBase: '100.0050',
					debit: '12.3000',
					contributions: [{ box: 200, rate: null, part: 'base', amount: '100.0050' }],
				}),
			],
		});
		render(VatFormBoxDetail, { form, box: 200, rate: null, onClose: vi.fn() });
		const rang = screen.getByTestId('vat-form-detail').querySelector('tbody tr')!;
		const texte = rang.textContent ?? '';
		// La base déclarée et la contribution gardent le centième de centime…
		expect(texte).toContain('100.0050');
		expect(texte).not.toMatch(/100\.01(?!\d)/);
		// …un débit au centime reste à deux décimales.
		expect(texte).toContain('12.30');
		expect(texte).not.toContain('12.3000');
		expect(screen.getByTestId('vat-form-detail-total').textContent).toContain('100.0050');
	});

	it('valeur illisible → tiret au pied, sans plantage', () => {
		const form = formulaire({
			lines: [
				ligne({
					lineId: 1,
					entryId: 5,
					contributions: [{ box: 200, rate: null, part: 'base', amount: '1.00001' }],
				}),
			],
		});
		render(VatFormBoxDetail, { form, box: 200, rate: null, onClose: vi.fn() });
		expect(screen.getByTestId('vat-form-detail-total').textContent?.trim()).toBe('—');
	});

	it('détail vide (chiffre à zéro) → vat-form-detail-empty ; Fermer appelle onClose', async () => {
		const onClose = vi.fn();
		render(VatFormBoxDetail, { form: formulaire(), box: 220, rate: null, onClose });
		expect(screen.getByTestId('vat-form-detail').textContent).toContain('Aucune ligne ne contribue à ce chiffre');
		await fireEvent.click(screen.getByTestId('vat-form-detail-close'));
		expect(onClose).toHaveBeenCalledTimes(1);
	});

	it('detailTarget : désigne un chiffre-bouton ou rien', () => {
		const form = formulaire();
		expect(detailTarget(form, 200, null)?.kind).toBe('figure');
		expect(detailTarget(form, 220, null)?.kind).toBe('figure');
		expect(detailTarget(form, 303, '8.1')?.kind).toBe('supply');
		expect(detailTarget(form, 303, '7.7')).toBeNull();
		expect(detailTarget(form, 303, null)).toBeNull();
		// Les totaux ne sont pas des boutons.
		expect(detailTarget(form, 299, null)).toBeNull();
		expect(detailTarget(form, 500, null)).toBeNull();
		expect(detailTarget(form, 399, null)).toBeNull();
		expect(detailTarget(form, 200, '8.1')).toBeNull();
	});

	it('83-3b : le détail d’un chiffre de correction montre le tableau « Corrections » au-dessus des lignes', () => {
		const base = formulaire();
		const form = formulaire({
			lines: [
				...base.lines,
				ligne({ lineId: 40, entryId: 30, vatRole: 'tax', credit: '5.00', contributions: [{ box: 415, rate: null, part: 'tax', amount: '-5.00' }] }),
			],
			corrections: [
				{ box: 415, entryId: 30, entryNumber: 31, entryDate: '2025-06-01', vatCodeId: 9, vatCode: 'COR', reason: 'Part privée', amount: '-5.00' },
			],
		});
		render(VatFormBoxDetail, { form, box: 415, rate: null, onClose: vi.fn() });
		const detail = screen.getByTestId('vat-form-detail');
		const corrections = screen.getByTestId('vat-form-corrections');
		expect(detail.contains(corrections)).toBe(true);
		expect(corrections.textContent).toContain('Part privée');
		// Au-dessus du tableau des lignes de 83-2b, inchangé.
		const lignes = screen.getByTestId('vat-form-detail-table');
		expect(corrections.compareDocumentPosition(lignes) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('83-3b : le détail d’un chiffre sans correction n’a pas de tableau « Corrections »', () => {
		render(VatFormBoxDetail, { form: formulaire(), box: 200, rate: null, onClose: vi.fn() });
		expect(screen.queryByTestId('vat-form-corrections')).toBeNull();
	});
});
