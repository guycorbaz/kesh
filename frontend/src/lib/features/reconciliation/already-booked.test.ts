/**
 * Story 71-2b (#1020) — `describeTransaction`, la désignation d'une transaction dans le bilan d'un
 * lot et dans la confirmation « déjà comptabilisée » : le montant s'écrit en notation suisse, deux
 * décimales (le serveur normalise `-1450`, `-612.3`). Fichier neuf : la fonction n'avait pas de
 * test direct.
 */
import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import { describeTransaction } from './already-booked';
import type { TransactionSummary } from './reconciliation.types';

function tx(amount: string, counterpartyName: string | null = 'ACME SA'): TransactionSummary {
	return {
		bookingDate: '2026-05-15',
		valueDate: '2026-05-15',
		amount,
		currency: 'CHF',
		counterpartyName,
	};
}

describe('describeTransaction — montant à deux décimales (#1020)', () => {
	it('-1450 → -1’450.00 CHF (apostrophe typographique U+2019)', () => {
		expect(describeTransaction(tx('-1450'))).toBe('15.05.2026 · -1’450.00 CHF · ACME SA');
	});

	it('-612.3 → -612.30 CHF', () => {
		expect(describeTransaction(tx('-612.3'))).toContain('-612.30 CHF');
	});

	it('une fraction de centime reste à quatre décimales', () => {
		expect(describeTransaction(tx('0.0050'))).toContain('0.0050 CHF');
	});

	it('une chaîne illisible est rendue telle quelle', () => {
		expect(describeTransaction(tx('abc'))).toContain('abc CHF');
	});

	it('une contrepartie absente n’est pas nommée', () => {
		expect(describeTransaction(tx('600', null))).toBe('15.05.2026 · 600.00 CHF');
	});
});
