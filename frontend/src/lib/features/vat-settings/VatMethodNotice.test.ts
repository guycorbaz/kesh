/**
 * Story 86-4b (AC-1, C-4-9, C-4b-2) — l'avis de méthode des documents : présentatif, une phrase par
 * `kind`, la méthode nommée par `vatMethodLabel`, aucun taux chiffré, aucun avis hors `parTdfn`,
 * aucune requête propre (mutation M4), `role="note"`.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k) => args[k] ?? '') : fallback,
	i18nLocale: () => 'fr-CH',
}));
const getVatStatus = vi.fn();
vi.mock('./vat-settings.api', () => ({ getVatStatus: (...a: unknown[]) => getVatStatus(...a) }));

import VatMethodNotice from './VatMethodNotice.svelte';
import type { VatStatusResponse } from './vat-settings.types';

const statut = (
	method: 'effective' | 'net_tax_rate' | 'flat_rate',
	consideration: 'agreed' | 'received' = 'agreed',
): VatStatusResponse => ({
	date: '2027-03-15',
	subject: true,
	reason: null,
	registration: null,
	setting: {
		year: 2027,
		method,
		periodicity: 'half_yearly',
		consideration,
		receivedAuthorizedOn: null,
		afcReference: null,
		pricesIncludeVat: false,
		roundPayableTo5ct: false,
	},
});

afterEach(() => {
	cleanup();
	getVatStatus.mockReset();
});

describe('VatMethodNotice', () => {
	it.each([
		['sale', 'La facture affiche le taux légal'],
		['purchase', 'Aucun impôt préalable'],
		['credit-note', 'L’avoir reprend la vente TVA comprise'],
	] as const)('kind %s : la phrase, la méthode nommée après deux-points, role="note"', (kind, extrait) => {
		const r = render(VatMethodNotice, { props: { status: statut('net_tax_rate'), kind } });
		const avis = r.getByTestId(`vat-method-notice-${kind}`);
		expect(avis.getAttribute('role')).toBe('note');
		expect(avis.textContent).toContain('Méthode de l’année : Taux de la dette fiscale nette (TDFN).');
		expect(avis.textContent).toContain(extrait);
		// Aucun taux chiffré dans l'avis (C-0-21).
		expect(avis.textContent).not.toMatch(/\d/);
	});

	it('au taux forfaitaire, la méthode nommée est « Taux forfaitaire »', () => {
		const r = render(VatMethodNotice, { props: { status: statut('flat_rate'), kind: 'sale' } });
		expect(r.getByTestId('vat-method-notice-sale').textContent).toContain('Méthode de l’année : Taux forfaitaire.');
	});

	it('aucun avis hors parTdfn : effective, reçu, statut absent', () => {
		for (const status of [statut('effective'), statut('net_tax_rate', 'received'), null]) {
			const r = render(VatMethodNotice, { props: { status, kind: 'sale' } });
			expect(r.queryByTestId('vat-method-notice-sale')).toBeNull();
			cleanup();
		}
	});

	it('aucune requête propre quand le statut est fourni (mutation M4)', () => {
		render(VatMethodNotice, { props: { status: statut('net_tax_rate'), kind: 'purchase' } });
		expect(getVatStatus).not.toHaveBeenCalled();
	});
});
