// Story 67-1b (#401, L2-3) — le message « frais hors bornes » écrit son maximum par le
// formateur commun (apostrophe des milliers). Mutation : `Big.toFixed(2)` nu, qui rend « 1250.00 ».
import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import { readReminderFee, reminderFeeMessage } from './reminder-fee';
import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';

describe('reminderFeeMessage', () => {
	it('« hors bornes » écrit le maximum avec l’apostrophe des milliers', () => {
		const reading = readReminderFee('1300', '1250.00');
		expect(reading.kind).toBe('over');
		const msg = reminderFeeMessage(reading, '1250.00');
		expect(formatExactAmount('1250.00')).not.toBe('1250.00');
		expect(msg).toContain(formatExactAmount('1250.00'));
		expect(msg).not.toContain('1250.00');
	});
});
