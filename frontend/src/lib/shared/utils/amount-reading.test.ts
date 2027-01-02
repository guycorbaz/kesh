/**
 * Story 80-3 (D3, D4) — `formatAmountInput` : la forme `1’250.00` d'une saisie claire, la même pour
 * un montant lu du serveur et à la sortie d'un champ. La lecture elle-même (`readJournalAmount`)
 * garde ses tests dans `journal-entries/balance.test.ts`, qui la ré-exporte.
 */
import { describe, expect, it } from 'vitest';
import { formatAmountInput, readJournalAmount } from './amount-reading';
import { readJournalAmount as parBalance } from '$lib/features/journal-entries/balance';

describe('formatAmountInput', () => {
	it.each([
		['1000.00', '1’000.00'],
		['1000.0000', '1’000.00'],
		['1’000.00', '1’000.00'],
		['1000000000', '1’000’000’000.00'],
		['123456789012345.67', '123’456’789’012’345.67']
	])('%j → %j', (lu, attendu) => expect(formatAmountInput(lu)).toBe(attendu));

	it('au-delà de deux décimales utiles, le texte reste : rien ne s’arrondit en silence', () => {
		expect(formatAmountInput('12.3456')).toBe('12.3456');
		expect(formatAmountInput('1250.005')).toBe('1250.005');
	});

	it('deux passages ne changent rien au premier', () => {
		expect(formatAmountInput(formatAmountInput('1250.5'))).toBe('1’250.50');
	});

	it('une seule lecture : `balance.ts` la ré-exporte', () => expect(parBalance).toBe(readJournalAmount));
});
