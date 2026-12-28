/** Story 115-2b (#1609) — ce que la page ne montre pas d'elle-même : elle ne rend aucun geste sur un brouillon. */
import { describe, expect, it } from 'vitest';
import { originalPdfState } from './original-pdf';

describe('originalPdfState', () => {
	it('aucun geste sur un brouillon, même après un 410 (mutation : condition de statut retirée)', () => {
		const brouillon = { status: 'draft', pdfOrigin: 'external', pdfFrozenAt: '2026-03-02T09:00:00', emailedAt: null } as const;
		expect(originalPdfState(brouillon, true).gestures).toEqual([]);
		expect(originalPdfState({ ...brouillon, status: 'validated' }, true).gestures).toEqual(['replace', 'reattach']);
	});
});
