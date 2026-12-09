// Story 53-1a (D5, M24) — `confirmNotDuplicate` ne fuit ni vers le `PUT` ni vers les
// **entrées** de la conversion (`entries[i]`) ; le **corps** de la conversion le porte
// (Story 53-1b). Les directives `@ts-expect-error` sont vérifiées par `npm run check` : si
// le champ entrait dans `CreateJournalEntryRequest` (interface commune), elles ne
// signaleraient plus d'erreur, et le contrôle échouerait.

import { describe, it, expect } from 'vitest';
import type {
	CreateConversionRequest,
	CreateJournalEntryBody,
	CreateJournalEntryRequest,
	UpdateJournalEntryRequest
} from './journal-entries.types';

const entree: CreateJournalEntryRequest = {
	entryDate: '2026-03-02',
	journal: 'OD',
	description: 'x',
	lines: []
};

describe('corps de la saisie', () => {
	it('le corps de la saisie et celui de la conversion portent le champ ; le PUT et les entrées de la conversion non', () => {
		const saisie: CreateJournalEntryBody = { ...entree, confirmNotDuplicate: true };

		const put: UpdateJournalEntryRequest = {
			...entree,
			version: 1,
			// @ts-expect-error — le PUT n'a pas `confirmNotDuplicate`
			confirmNotDuplicate: true
		};

		const conversion: CreateConversionRequest = {
			confirmNotDuplicate: true,
			entries: [
				// @ts-expect-error — une entrée de conversion n'a pas `confirmNotDuplicate`
				{ ...entree, confirmNotDuplicate: true },
				entree
			]
		};

		expect(saisie.confirmNotDuplicate).toBe(true);
		expect(put.version).toBe(1);
		expect(conversion.entries).toHaveLength(2);
		expect(conversion.confirmNotDuplicate).toBe(true);
	});

	// Story 81-5a (AC-7, C-4a-v1-1) — les lignes d'une entrée de la conversion n'ont pas
	// `vat` (le serveur la refuse) ; celles de la saisie l'ont.
	it('les lignes de la saisie portent `vat`, celles d’une entrée de la conversion non', () => {
		const ligne = { accountId: 1, debit: '100', credit: '0' };
		const saisie: CreateJournalEntryRequest = {
			...entree,
			lines: [{ ...ligne, vat: { codeId: 1, role: 'base', group: 1 } }]
		};
		const conversion: CreateConversionRequest = {
			entries: [
				{
					...entree,
					lines: [
						// @ts-expect-error — une ligne de conversion n'a pas `vat`
						{ ...ligne, vat: { codeId: 1, role: 'base', group: 1 } }
					]
				},
				entree
			]
		};
		expect(saisie.lines[0].vat?.group).toBe(1);
		expect(conversion.entries).toHaveLength(2);
	});
});
