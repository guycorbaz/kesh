// Story 56-1 (D11, AC-12) — la fenêtre du grand livre : comptes des boutons, requête, fusion sans doublon.
import { describe, expect, it } from 'vitest';
import {
	loadRange,
	mergeLedgerChunk,
	nextCount,
	previousCount,
	showsWindowRange,
} from './ledger-window';
import type { LedgerLine, LedgerSection } from './reports.types';

const ligne = (id: number): LedgerLine =>
	({ lineId: id, entryId: id, entryDate: '2026-01-01', fiscalYearId: 1, runningBalance: String(id) }) as LedgerLine;
const lignes = (from: number, n: number) => Array.from({ length: n }, (_, i) => ligne(from + i));
const section = (offset: number, n: number, lineCount: number): LedgerSection =>
	({ accountId: 5, offset, lines: lignes(offset + 1, n), lineCount, fiscalYearBreaks: [] }) as unknown as LedgerSection;

describe('ledger-window', () => {
	it('comptes : 250 au plus, ou le reste', () => {
		expect(previousCount(section(150, 470, 620))).toBe(150);
		expect(previousCount(section(400, 100, 620))).toBe(250);
		expect(previousCount(section(0, 500, 620))).toBe(0);
		expect(nextCount(section(0, 500, 620))).toBe(120);
		expect(nextCount(section(0, 100, 1000))).toBe(250);
		expect(nextCount(section(150, 470, 620))).toBe(0);
	});

	it('requête : `max(0, offset − 250)` et le reste avant ; la fin des lignes chargées après', () => {
		expect(loadRange(section(150, 470, 620), 'previous')).toEqual({ offset: 0, limit: 150 });
		expect(loadRange(section(400, 100, 620), 'previous')).toEqual({ offset: 150, limit: 250 });
		expect(loadRange(section(0, 500, 620), 'next')).toEqual({ offset: 500, limit: 120 });
	});

	it('fusion : lignes ajoutées dans l’ordre, sans doublon, `offset` suit', () => {
		const s = section(150, 3, 620);
		const avant = { ...section(0, 152, 620) } as LedgerSection; // chevauche la 151ᵉ et la 152ᵉ
		const fusion = mergeLedgerChunk(s, avant, 'previous');
		// Mutation : ajout sans dédoublonnage → 155 lignes, rouge.
		expect(fusion.lines.map((l) => l.lineId)).toEqual([...Array(153).keys()].map((i) => i + 1));
		expect(fusion.offset).toBe(0);
		const apres = mergeLedgerChunk(section(0, 3, 10), section(3, 2, 10), 'next');
		expect(apres.lines.map((l) => l.lineId)).toEqual([1, 2, 3, 4, 5]);
		expect(apres.offset).toBe(0);
	});

	it('les ruptures d’exercice s’unissent par exercice clos', () => {
		const s = { ...section(1, 1, 3), fiscalYearBreaks: [{ date: '2026-01-01', closingFiscalYearId: 1, closingBalance: '0' }] };
		const c = { ...section(0, 1, 3), fiscalYearBreaks: [
			{ date: '2026-01-01', closingFiscalYearId: 1, closingBalance: '0' },
			{ date: '2025-01-01', closingFiscalYearId: 0, closingBalance: '0' },
		] };
		expect(mergeLedgerChunk(s as LedgerSection, c as LedgerSection, 'previous').fiscalYearBreaks.map((b) => b.closingFiscalYearId)).toEqual([0, 1]);
	});

	it('le texte de la fenêtre : section fenêtrée ou de plus de 500 lignes', () => {
		expect(showsWindowRange(section(0, 3, 3))).toBe(false);
		expect(showsWindowRange(section(150, 470, 620))).toBe(true);
		expect(showsWindowRange(section(0, 620, 620))).toBe(true);
		expect(showsWindowRange(section(0, 500, 501))).toBe(true);
	});
});
