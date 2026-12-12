import { describe, expect, it } from 'vitest';
import { vatReturnStatusTone } from './vat-return-status-tone';

describe('vatReturnStatusTone', () => {
	it.each([
		['draft', 'neutral'],
		['filed', 'success'],
		['reopened', 'warning'],
		['superseded', 'neutral'],
	] as const)('%s → %s', (statut, ton) => {
		expect(vatReturnStatusTone(statut)).toBe(ton);
	});

	it('un statut inconnu (bundle périmé) est neutre', () => {
		expect(vatReturnStatusTone('autre')).toBe('neutral');
	});
});
