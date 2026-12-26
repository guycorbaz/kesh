// Story 83-2b (AC-8) — les lignes non comptées : une ligne avertie et une ligne sans avertissement
// s'y trouvent avec leur mention ; une ligne comptée n'y est pas, même nommée par
// `VAT_FORM_DECLARED_BASE_IGNORED`. Section repliée par défaut.
import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import VatFormUncounted from './VatFormUncounted.svelte';
import { formulaire, ligne } from './vat-form.test-helper';

describe('VatFormUncounted', () => {
	const form = formulaire({
		lines: [
			...formulaire().lines,
			ligne({ lineId: 8, entryId: 13, vatRole: 'tax', credit: '8.10', entryDate: '2025-01-15' }),
		],
		warnings: [
			{ code: 'VAT_FORM_LINE_OUTSIDE_REGISTRATION', lineId: 8, date: '2025-01-15', blocking: true },
			{ code: 'VAT_FORM_DECLARED_BASE_IGNORED', lineId: 9, blocking: false },
		],
	});

	it('repliée par défaut ; liste les lignes sans contribution, avec leur mention', () => {
		render(VatFormUncounted, { form });
		const section = screen.getByTestId('vat-form-uncounted') as HTMLDetailsElement;
		expect(section.open).toBe(false);
		const rangs = [...section.querySelectorAll('tbody tr')].map((r) => r.getAttribute('data-line-id'));
		expect(rangs).toEqual(['6', '8']);
		expect(screen.getByTestId('vat-form-uncounted-note-8').textContent).toContain(
			'Ligne de TVA d’un jour non inscrit au registre',
		);
		expect(screen.getByTestId('vat-form-uncounted-note-6').textContent).toContain('Ne se déclare pas');
		// Liens d'écriture, mêmes colonnes que le détail, sans contribution.
		expect(screen.getByTestId('vat-form-line-entry-8').getAttribute('href')).toBe('/journal-entries/13?lineId=8');
		expect(section.textContent).not.toContain('Contribution');
	});

	it('ouverte quand on le demande', () => {
		render(VatFormUncounted, { form, open: true });
		expect((screen.getByTestId('vat-form-uncounted') as HTMLDetailsElement).open).toBe(true);
	});

	it('Story 86-5b (passe P3, L2) — méthode simple : la mention ne parle ni de ligne de TVA ni d’impôt préalable lu', () => {
		const form = formulaire({
			method: 'net_tax_rate',
			lines: [ligne({ lineId: 6, entryId: 12, debit: '200.00', contributions: [] })],
			warnings: [],
		});
		render(VatFormUncounted, { form, open: true });
		const t = screen.getByTestId('vat-form-uncounted-note-6').textContent ?? '';
		expect(t).toContain('aucun impôt préalable ne se déduit dans cette méthode');
		expect(t).not.toContain('se lit sur sa ligne de TVA');
	});
});
