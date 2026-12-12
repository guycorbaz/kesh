// Story tva4b-5 (C-5-14, AC-3) — la prop `alert` de `VatReturnNotices` : `role="alert"` sur le bloc
// (blocages de la proposition) ; absente, le bloc garde `role="status"` (appels existants inchangés).

import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, f: string) => f,
}));

import VatReturnNotices from './VatReturnNotices.svelte';
import { vatReturnServedNoticeLabel } from './vat-returns-labels';

const notices = [{ code: 'VAT_SETTLEMENT_ACCOUNT_MISSING', params: {}, message: 'Aucun compte de décompte.' }];

describe('VatReturnNotices — prop alert', () => {
	it('alert : role="alert" sur le bloc, phrase servie', () => {
		render(VatReturnNotices, { notices, testId: 'bloc', alert: true, label: vatReturnServedNoticeLabel });
		const b = screen.getByTestId('bloc');
		expect(b.getAttribute('role')).toBe('alert');
		expect(b.textContent).toContain('Aucun compte de décompte.');
	});

	it('sans alert : role="status" (défaut inchangé)', () => {
		render(VatReturnNotices, { notices, testId: 'bloc2', label: vatReturnServedNoticeLabel });
		expect(screen.getByTestId('bloc2').getAttribute('role')).toBe('status');
	});
});
