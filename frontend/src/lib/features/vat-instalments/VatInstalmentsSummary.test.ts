// Story 87-5b (T-6) — le panneau des acomptes du décompte annuel : tout servi, rien recalculé.

import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatInstalmentsSummary from './VatInstalmentsSummary.svelte';
import type { VatReturnInstalments } from './vat-instalments.types';

function acomptes(p: Partial<VatReturnInstalments> = {}): VatReturnInstalments {
	return { invoicedTotal: '4500.00', paidTotal: '3000.00', annualTax: '10500.00', remainingToPay: '7500.00', count: 3, notices: [], ...p };
}

describe('VatInstalmentsSummary', () => {
	it('nombre, impôt, totaux, reste à payer, lien, phrase du montant calculé', () => {
		render(VatInstalmentsSummary, { year: 2027, instalments: acomptes() });
		expect(screen.getByTestId('vat-return-instalments-count').textContent).toBe('3');
		expect(screen.getByTestId('vat-return-instalments-annual-tax').textContent).toContain('10’500.00');
		expect(screen.getByTestId('vat-return-instalments-invoiced').textContent).toContain('4’500.00');
		expect(screen.getByTestId('vat-return-instalments-paid').textContent).toContain('3’000.00');
		expect(screen.getByTestId('vat-return-instalments-remaining').textContent).toContain('7’500.00 à payer à l’AFC');
		expect(screen.getByTestId('vat-return-instalments-link').getAttribute('href')).toBe('/vat/instalments?year=2027');
		expect(screen.getByTestId('vat-return-instalments-computed-note').textContent).toContain(
			'Le montant calculé du panneau Paiement est ce reste à payer',
		);
	});

	it('reste négatif → « à recevoir de l’AFC »', () => {
		render(VatInstalmentsSummary, { year: 2027, instalments: acomptes({ remainingToPay: '-500.00' }) });
		expect(screen.getByTestId('vat-return-instalments-remaining').textContent).toContain('500.00 à recevoir de l’AFC');
	});

	it('notice de révocation servie', () => {
		render(VatInstalmentsSummary, {
			year: 2027,
			instalments: acomptes({ notices: [{ code: 'VAT_INSTALMENTS_TOO_LOW', params: {}, message: 'Trop bas (servi).' }] }),
		});
		const n = screen.getByTestId('vat-return-instalments-notice');
		expect(n.dataset.code).toBe('VAT_INSTALMENTS_TOO_LOW');
		expect(n.textContent).toContain('Trop bas (servi).');
	});

	// Story 87-6a2 (AC-6, 87-5a L-6) — la mention du rectificatif sur l'initiale remplacée seulement.
	// Mutation : la condition `status === 'superseded'` retirée (mention partout) ou inversée.
	it('initiale remplacée (`superseded`) → « la différence du rectificatif se paie à part »', () => {
		render(VatInstalmentsSummary, { year: 2027, instalments: acomptes(), status: 'superseded' });
		expect(screen.getByTestId('vat-return-instalments-superseded-note').textContent).toContain(
			'la différence du rectificatif se paie à part',
		);
	});

	it('initiale retenue (`filed`), ou statut absent → aucune mention', () => {
		for (const status of ['filed', 'reopened', undefined]) {
			const r = render(VatInstalmentsSummary, { year: 2027, instalments: acomptes(), status });
			expect(screen.queryByTestId('vat-return-instalments-superseded-note')).toBeNull();
			r.unmount();
		}
	});

	it('`annualTax` absent → la ligne est omise, jamais recalculée', () => {
		const { annualTax: _, ...sans } = acomptes();
		render(VatInstalmentsSummary, { year: 2027, instalments: sans });
		expect(screen.queryByTestId('vat-return-instalments-annual-tax')).toBeNull();
	});
});
