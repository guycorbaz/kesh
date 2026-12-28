// Story 83-3b (AC-8) — la section « Part non déductible (information) » : absente sans contenu,
// une ligne par entrée (un code à deux taux), taux inconnu sans attendus et totaux d'attendus
// masqués, phrase de la part d'aujourd'hui.
import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import VatFormNonDeductible from './VatFormNonDeductible.svelte';
import type { VatFormNonDeductible as Entree } from './vat-form.types';

function entree(p: Partial<Entree> & Pick<Entree, 'vatCodeId'>): Entree {
	return {
		vatCode: `N${p.vatCodeId}`,
		kind: 'purchase',
		box: 400,
		category: 'normal',
		rate: '8.10',
		deductiblePct: '50.00',
		base: '1000.00',
		expectedTax: '81.00',
		expectedDeductible: '40.50',
		expectedNonDeductible: '40.50',
		deductedTax: '81.00',
		...p,
	};
}

describe('VatFormNonDeductible', () => {
	it('absente quand la liste est vide ou absente', () => {
		const r = render(VatFormNonDeductible, { entries: [] });
		expect(screen.queryByTestId('vat-form-non-deductible')).toBeNull();
		r.unmount();
		render(VatFormNonDeductible, { entries: undefined });
		expect(screen.queryByTestId('vat-form-non-deductible')).toBeNull();
	});

	it('deux codes, dont un à deux taux : trois lignes dans l’ordre, totaux, phrase de la part d’aujourd’hui', () => {
		render(VatFormNonDeductible, {
			entries: [
				entree({ vatCodeId: 1 }),
				entree({ vatCodeId: 1, rate: '7.70', base: '100.00', expectedTax: '7.70', expectedDeductible: '3.85', expectedNonDeductible: '3.85', deductedTax: '3.85' }),
				entree({ vatCodeId: 2, deductiblePct: '80.00', base: '200.00', expectedTax: '16.20', expectedDeductible: '12.96', expectedNonDeductible: '3.24', deductedTax: '12.96' }),
			],
		});
		const section = screen.getByTestId('vat-form-non-deductible');
		const lignes = screen.getAllByTestId('vat-form-non-deductible-row');
		expect(lignes).toHaveLength(3);
		expect(lignes[0].textContent).toContain('N1');
		// Story 86-5b (AC-26) : taux et part déductible par la règle unique (« 7,7 % », « 80 % »).
		expect(lignes[1].textContent).toContain('7,7 %');
		expect(lignes[1].textContent).not.toContain('7.70 %');
		expect(lignes[2].textContent).toContain('80 %');
		expect(lignes[2].textContent).not.toContain('80.00 %');
		expect(section.textContent).toContain('sans effet sur les chiffres du décompte');
		expect(section.textContent).toContain('aujourd’hui');
		expect(screen.getByTestId('vat-form-non-deductible-total-base').dataset.value).toBe('1300.0000');
		expect(screen.getByTestId('vat-form-non-deductible-total-expectedNonDeductible').dataset.value).toBe('47.5900');
	});

	it('taux inconnu : « taux inconnu à la date », sans attendus ; totaux d’attendus en tiret', () => {
		render(VatFormNonDeductible, {
			entries: [
				entree({ vatCodeId: 1 }),
				entree({ vatCodeId: 3, rate: null, expectedTax: null, expectedDeductible: null, expectedNonDeductible: null, base: '50.00', deductedTax: '4.00' }),
			],
		});
		const lignes = screen.getAllByTestId('vat-form-non-deductible-row');
		expect(lignes[1].textContent).toContain('taux inconnu à la date');
		expect(lignes[1].textContent).toContain('50.00');
		expect(lignes[1].textContent).toContain('4.00');
		expect(screen.getByTestId('vat-form-non-deductible-total-expectedTax').textContent).toBe('—');
		expect(screen.getByTestId('vat-form-non-deductible-total-base').dataset.value).toBe('1050.0000');
		expect(screen.getByTestId('vat-form-non-deductible-total-deductedTax').dataset.value).toBe('85.0000');
	});
});
