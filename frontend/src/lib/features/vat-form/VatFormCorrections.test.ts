// Story 83-3b (AC-7) — le tableau « Corrections » au détail d'un chiffre de correction : une ligne
// par entrée de ce chiffre dans l'ordre de la réponse, motif en entier et en texte, total = chiffre,
// rien pour un chiffre sans entrée.
import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import VatFormCorrections from './VatFormCorrections.svelte';
import type { VatFormCorrection } from './vat-form.types';

function correction(p: Partial<VatFormCorrection> & Pick<VatFormCorrection, 'box' | 'entryId'>): VatFormCorrection {
	return {
		entryNumber: p.entryId + 100,
		entryDate: '2025-05-20',
		vatCodeId: 9,
		vatCode: 'COR',
		reason: `Motif ${p.entryId}`,
		amount: '10.00',
		...p,
	};
}

const corrections: VatFormCorrection[] = [
	correction({ box: 415, entryId: 1, reason: 'Part privée du véhicule', amount: '-30.00' }),
	correction({ box: 410, entryId: 2, reason: 'Dégrèvement ultérieur', amount: '12.00' }),
	correction({ box: 415, entryId: 3, reason: 'Usage mixte du local', amount: '-20.50' }),
];

describe('VatFormCorrections', () => {
	it('le 415 rend deux lignes, dans l’ordre, avec leurs motifs ; total = somme exacte', () => {
		render(VatFormCorrections, { corrections, box: 415 });
		const lignes = screen.getAllByTestId('vat-form-correction-row');
		expect(lignes).toHaveLength(2);
		expect(lignes[0].textContent).toContain('Part privée du véhicule');
		expect(lignes[0].textContent).toContain('20.05.2025');
		expect(lignes[0].textContent).toContain('COR');
		expect(lignes[1].textContent).toContain('Usage mixte du local');
		expect(lignes[0].querySelector('a')?.getAttribute('href')).toBe('/journal-entries/1');
		expect(screen.getByTestId('vat-form-corrections-total').dataset.value).toBe('-50.5000');
	});

	it('le 410 rend une ligne', () => {
		render(VatFormCorrections, { corrections, box: 410 });
		expect(screen.getAllByTestId('vat-form-correction-row')).toHaveLength(1);
		expect(screen.getByTestId('vat-form-corrections').textContent).toContain('Dégrèvement ultérieur');
	});

	it('un chiffre sans entrée, ou une période sans correction : aucun tableau', () => {
		const r = render(VatFormCorrections, { corrections, box: 420 });
		expect(screen.queryByTestId('vat-form-corrections')).toBeNull();
		r.unmount();
		render(VatFormCorrections, { corrections: undefined, box: 415 });
		expect(screen.queryByTestId('vat-form-corrections')).toBeNull();
	});

	it('un motif de 500 caractères rendu entier ; un motif <b>x</b> rendu littéralement', () => {
		const long = 'mot '.repeat(125).trim();
		render(VatFormCorrections, {
			corrections: [correction({ box: 415, entryId: 1, reason: long }), correction({ box: 415, entryId: 2, reason: '<b>x</b>' })],
			box: 415,
		});
		const motifs = screen.getAllByTestId('vat-form-correction-reason');
		expect(motifs[0].textContent).toBe(long);
		expect(motifs[1].textContent).toBe('<b>x</b>');
		expect(motifs[1].querySelector('b')).toBeNull();
	});
});
