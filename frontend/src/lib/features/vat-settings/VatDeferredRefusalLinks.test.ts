// Story 87-1b (AC-8) — les liens de remède sous un refus de compte différé.

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, screen } from '@testing-library/svelte';

const auth = vi.hoisted(() => ({ currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string } | null }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

import VatDeferredRefusalLinks from './VatDeferredRefusalLinks.svelte';

afterEach(() => {
	auth.currentUser = { role: 'Admin' };
});

describe('VatDeferredRefusalLinks', () => {
	it('MISSING et AMBIGUOUS : plan comptable et, pour l’Administrateur, Paramètres → TVA', () => {
		for (const code of ['VAT_DEFERRED_ACCOUNT_MISSING', 'VAT_DEFERRED_ACCOUNT_AMBIGUOUS']) {
			const { unmount } = render(VatDeferredRefusalLinks, { code });
			expect(screen.getByTestId('vat-deferred-refusal-chart').getAttribute('href')).toBe('/accounts');
			expect(screen.getByTestId('vat-deferred-refusal-settings').getAttribute('href')).toBe('/settings/vat');
			unmount();
		}
	});

	it('un Comptable ne voit pas le lien vers les réglages', () => {
		auth.currentUser = { role: 'Comptable' };
		render(VatDeferredRefusalLinks, { code: 'VAT_DEFERRED_ACCOUNT_MISSING' });
		expect(screen.getByTestId('vat-deferred-refusal-chart')).toBeTruthy();
		expect(screen.queryByTestId('vat-deferred-refusal-settings')).toBeNull();
	});

	it('un autre refus, ou aucun : aucun lien (mutation 6)', () => {
		render(VatDeferredRefusalLinks, { code: 'VAT_CODE_REQUIRED' });
		render(VatDeferredRefusalLinks, { code: null });
		expect(screen.queryByTestId('vat-deferred-refusal-links')).toBeNull();
	});
});
