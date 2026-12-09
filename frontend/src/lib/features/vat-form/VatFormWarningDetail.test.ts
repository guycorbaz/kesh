// Story 83-3b (AC-9) — le message détaillé d'un avertissement : les deux codes de 83-4a et le taux
// d'une autre période (reprise croisée Q-4a-1), à valeurs ; rien pour un autre code.
import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import VatFormWarningDetail from './VatFormWarningDetail.svelte';

describe('VatFormWarningDetail', () => {
	it('part non déductible non scindée : déduit et attendu', () => {
		render(VatFormWarningDetail, { warning: { code: 'VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT', lineId: 7, expected: '40.50', found: '81.00', blocking: false } });
		expect(screen.getByTestId('vat-form-warning-detail').textContent).toBe(
			'L’impôt préalable déduit (81.00) dépasse la part déductible attendue (40.50) : la part non déductible n’a peut-être pas été portée à la charge.',
		);
	});

	it('correction négative : chiffre et libellé', () => {
		render(VatFormWarningDetail, { warning: { code: 'VAT_FORM_CORRECTION_NEGATIVE', box: 415, lineId: 3, blocking: false } });
		const t = screen.getByTestId('vat-form-warning-detail').textContent ?? '';
		expect(t).toContain('Le chiffre 415 (');
		expect(t).toContain(') est négatif pour la période.');
	});

	it('taux d’une autre période : taux attendu et trouvé', () => {
		render(VatFormWarningDetail, {
			warning: { code: 'VAT_FORM_RATE_OF_OTHER_PERIOD', lineId: 2, category: 'normal', date: '2024-02-01', expected: '8.10', found: '7.70', blocking: false },
		});
		const t = screen.getByTestId('vat-form-warning-detail').textContent ?? '';
		expect(t).toContain('8.10');
		expect(t).toContain('7.70');
	});

	it('taux d’une autre période sans taux attendu : variante sans tiret ni « % » orphelin', () => {
		render(VatFormWarningDetail, {
			warning: { code: 'VAT_FORM_RATE_OF_OTHER_PERIOD', lineId: 2, category: 'normal', date: '2024-02-01', found: '7.70', blocking: false },
		});
		const t = screen.getByTestId('vat-form-warning-detail').textContent ?? '';
		expect(t).toBe('Taux attendu à la date de l’écriture : aucun ; taux trouvé : 7.70 %.');
		expect(t).not.toContain('—');
	});

	it('un autre code : aucun message', () => {
		render(VatFormWarningDetail, { warning: { code: 'VAT_FORM_BOX_UNRESOLVED', blocking: true } });
		expect(screen.queryByTestId('vat-form-warning-detail')).toBeNull();
	});
});
