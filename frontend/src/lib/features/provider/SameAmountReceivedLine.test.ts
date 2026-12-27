// Story 110-4 (#1850) — la ligne à pastille bleue d'une proposition de prestataire : un `StatusBadge` de ton
// `info` (le mot écrit) et le texte, avec le montant et la date au format suisse, le compte et le
// numéro de l'écriture. Ciblée par `data-testid`, jamais par un libellé traduit.

import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import SameAmountReceivedLine from './SameAmountReceivedLine.svelte';
import type { SameAmountReceived } from './provider-review.types';

const VUE: SameAmountReceived = {
	proposedTransactionId: 42,
	bankTransactionId: 7,
	journalEntryId: 99,
	entryNumber: 12,
	bookingDate: '2020-02-06',
	bankAccountId: 3,
	bankAccountLabel: 'UBS · Compte courant',
	amount: '1234.50',
};

describe('SameAmountReceivedLine', () => {
	it('porte les testid de la ligne et de la pastille', () => {
		const { getByTestId } = render(SameAmountReceivedLine, { view: VUE, testId: 'stripe', currency: 'CHF' });
		expect(getByTestId('stripe-same-amount-42')).toBeTruthy();
		expect(getByTestId('stripe-same-amount-badge-42')).toBeTruthy();
	});

	it('la pastille est de ton info et dit le mot', () => {
		const { getByTestId } = render(SameAmountReceivedLine, { view: VUE, testId: 'stripe', currency: 'CHF' });
		const badge = getByTestId('stripe-same-amount-badge-42');
		expect(badge.textContent).toBe('Montant identique');
		expect(badge.className).toMatch(/info/);
	});

	it('le texte montre le montant et la date au format suisse, le compte et le numéro', () => {
		const { getByTestId } = render(SameAmountReceivedLine, { view: VUE, testId: 'stripe', currency: 'CHF' });
		const t = getByTestId('stripe-same-amount-42').textContent ?? '';
		expect(t).toContain('1’234.50 CHF');
		expect(t).toContain('06.02.2020');
		expect(t).toContain('UBS · Compte courant');
		expect(t).toContain('écriture n° 12');
		expect(t).toContain('Vérifiez');
	});

	it('la devise reçue est collée au montant (EUR)', () => {
		const { getByTestId } = render(SameAmountReceivedLine, { view: VUE, testId: 'stripe', currency: 'EUR' });
		const t = getByTestId('stripe-same-amount-42').textContent ?? '';
		expect(t).toContain('1’234.50 EUR');
		expect(t).not.toContain('CHF');
	});
});
