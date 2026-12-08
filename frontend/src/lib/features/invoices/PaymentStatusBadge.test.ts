// Story 98-2 (#1972, AC6) — l'état de paiement passe par la pastille commune.
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string) => `${key}|${fallback}`,
}));

import PaymentStatusBadge from './PaymentStatusBadge.svelte';

afterEach(() => cleanup());

describe('PaymentStatusBadge (98-2)', () => {
	it.each([
		['paid', 'success', 'Payée'],
		['unpaid', 'neutral', 'Impayée'],
		['overdue', 'warning', 'En retard'],
		['partial', 'info', 'Partiellement payée'],
	] as const)('%s : ton %s, mot « %s », aucun aria-label', (status, ton, mot) => {
		const { container } = render(PaymentStatusBadge, { props: { status } });
		const pastilles = container.querySelectorAll('span');
		expect(pastilles).toHaveLength(1);
		const el = pastilles[0];
		expect([...el.classList].filter((c) => c.includes('badge-')).sort()).toEqual([
			`bg-badge-${ton}`,
			`text-badge-${ton}-text`,
		]);
		expect(el.textContent).toBe(`payment-status-${status}|${mot}`);
		// Copie du texte visible : elle n'apportait rien.
		expect(el.hasAttribute('aria-label')).toBe(false);
	});
});
