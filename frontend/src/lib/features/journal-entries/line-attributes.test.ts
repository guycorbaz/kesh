// Story 82-2b (AC-1) — le corps du geste (diff local) et le rang d'une ligne refusée (deux
// familles, C-82-2a-p6-1).

import { describe, it, expect } from 'vitest';
import type { JournalEntryLineResponse } from './journal-entries.types';
import { lineAttributesRequest, linesOfEntry, refusedLineIndex } from './line-attributes';

function line(over: Partial<JournalEntryLineResponse>): JournalEntryLineResponse {
	return {
		id: 1,
		accountId: 10,
		lineOrder: 1,
		debit: '100.00',
		credit: '0.00',
		projectId: null,
		letteringKey: null,
		letteringCode: null,
		letteringOrigin: null,
		...over
	};
}

const ENTRY = {
	version: 4,
	description: 'Achat',
	lines: [
		line({ id: 21, lineOrder: 2, accountId: 20, debit: '0.00', credit: '108.10' }),
		line({ id: 20, lineOrder: 1, vat: { codeId: 5, role: 'base', group: 1 } }),
		line({ id: 22, lineOrder: 3, accountId: 30, debit: '8.10', vat: { codeId: 5, role: 'tax', group: 1, baseAmount: '100.00' } })
	]
};

describe('linesOfEntry', () => {
	it('trie par lineOrder et identifie chaque ligne par son id (uid)', () => {
		const d = linesOfEntry(ENTRY.lines);
		expect(d.map((l) => l.uid)).toEqual([20, 21, 22]);
		expect(d[0].vat?.source).toBe('read');
		expect(d[2].vat?.baseAmount).toBe('100.00');
	});
});

describe('lineAttributesRequest — seulement ce qui a changé', () => {
	it('rien de changé : null (envoi désactivé)', () => {
		expect(lineAttributesRequest(ENTRY, linesOfEntry(ENTRY.lines), ' Achat ')).toBeNull();
	});

	it('libellé changé seul : description rognée, version de la fiche, aucune ligne', () => {
		expect(lineAttributesRequest(ENTRY, linesOfEntry(ENTRY.lines), ' Achat de matériel ')).toEqual({
			version: 4,
			description: 'Achat de matériel'
		});
	});

	it('code changé sur une ligne : vat entier de cette seule ligne', () => {
		const d = linesOfEntry(ENTRY.lines);
		d[0] = { ...d[0], vat: { ...d[0].vat!, codeId: 9, group: 2 } };
		expect(lineAttributesRequest(ENTRY, d, 'Achat')).toEqual({
			version: 4,
			lines: [{ lineId: 20, vat: { codeId: 9, role: 'base', group: 2 } }]
		});
	});

	it('code retiré : vat null ; projet changé : projectId seul', () => {
		const d = linesOfEntry(ENTRY.lines);
		d[0] = { ...d[0], vat: { ...d[0].vat!, codeId: null, role: null, group: null } };
		d[1] = { ...d[1], projectId: 7 };
		expect(lineAttributesRequest(ENTRY, d, 'Achat')?.lines).toEqual([
			{ lineId: 20, vat: null },
			{ lineId: 21, projectId: 7 }
		]);
	});

	it('base déclarée égale en valeur (« 100 » contre « 100.00 ») : inchangée ; changée : envoyée', () => {
		const d = linesOfEntry(ENTRY.lines);
		d[2] = { ...d[2], vat: { ...d[2].vat!, baseAmount: '100' } };
		expect(lineAttributesRequest(ENTRY, d, 'Achat')).toBeNull();
		d[2] = { ...d[2], vat: { ...d[2].vat!, baseAmount: '120.50' } };
		expect(lineAttributesRequest(ENTRY, d, 'Achat')?.lines).toEqual([
			{ lineId: 22, vat: { codeId: 5, role: 'tax', group: 1, baseAmount: '120.50' } }
		]);
	});

	it('deux lignes recodées dans un même envoi (une base et sa ligne tax)', () => {
		const d = linesOfEntry(ENTRY.lines);
		d[0] = { ...d[0], vat: { ...d[0].vat!, codeId: 9 } };
		d[2] = { ...d[2], vat: { ...d[2].vat!, codeId: 9 } };
		expect(lineAttributesRequest(ENTRY, d, 'Achat')?.lines?.map((l) => l.lineId)).toEqual([20, 22]);
	});
});

describe('lineAttributesRequest — l’activité d’une exportation (86-3b)', () => {
	const EXPORT = {
		version: 2,
		description: 'Facture',
		lines: [line({ id: 30, lineOrder: 1, credit: '250.00', debit: '0.00', vat: { codeId: 8, role: 'base', group: 1, activityId: 4 } })]
	};

	it('relue : rien de changé ; changée ou retirée : `vat` entier, l’activité comprise ou absente', () => {
		const d = linesOfEntry(EXPORT.lines);
		expect(d[0].vat?.activityId).toBe(4);
		expect(lineAttributesRequest(EXPORT, d, 'Facture')).toBeNull();
		d[0] = { ...d[0], vat: { ...d[0].vat!, activityId: 6 } };
		expect(lineAttributesRequest(EXPORT, d, 'Facture')?.lines).toEqual([
			{ lineId: 30, vat: { codeId: 8, role: 'base', group: 1, activityId: 6 } }
		]);
		d[0] = { ...d[0], vat: { ...d[0].vat!, activityId: null } };
		expect(lineAttributesRequest(EXPORT, d, 'Facture')?.lines).toEqual([
			{ lineId: 30, vat: { codeId: 8, role: 'base', group: 1 } }
		]);
	});

	it('le refus de l’activité va sous sa ligne (rang de l’écriture)', () => {
		expect(refusedLineIndex('VAT_LINE_ACTIVITY_NOT_ALLOWED', 1, [30], [30])).toBe(0);
		expect(refusedLineIndex('VAT_ACTIVITY_NOT_FOUND', 1, [30], [30])).toBe(0);
	});
});

describe('refusedLineIndex — les deux sens de details.line', () => {
	// Écriture de quatre lignes affichées ; envoyées : la deuxième et la quatrième.
	const displayed = [101, 102, 103, 104];
	const sent = [102, 104];

	it('refus de forme : rang de la requête → lineId envoyé → ligne affichée', () => {
		// Une base « 0 » sur la seconde ligne changée, qui est la quatrième de l'écriture.
		expect(refusedLineIndex('VALIDATION_ERROR', 2, sent, displayed)).toBe(3);
		expect(refusedLineIndex('VAT_ROLE_DEFERRED_NOT_SUPPORTED', 1, sent, displayed)).toBe(1);
	});

	it('refus de contrôle de la TVA : rang de l’écriture = position affichée', () => {
		expect(refusedLineIndex('VAT_GROUP_MIXED_CODES', 2, sent, displayed)).toBe(1);
		expect(refusedLineIndex('VAT_TAX_LINE_WITHOUT_BASE', 4, sent, displayed)).toBe(3);
	});

	it('sans rang, rang hors bornes, ou autre code : région d’alerte (null)', () => {
		expect(refusedLineIndex('VALIDATION_ERROR', undefined, sent, displayed)).toBeNull();
		expect(refusedLineIndex('VALIDATION_ERROR', 3, sent, displayed)).toBeNull();
		expect(refusedLineIndex('VAT_GROUP_MIXED_CODES', 5, sent, displayed)).toBeNull();
		expect(refusedLineIndex('ENTRY_NOT_MODIFIABLE', 1, sent, displayed)).toBeNull();
		expect(refusedLineIndex('VAT_GROUP_MIXED_CODES', 0, sent, displayed)).toBeNull();
	});
});
