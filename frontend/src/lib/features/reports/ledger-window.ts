/**
 * Story 56-1 (D11, AC-12) — la fenêtre du grand livre à l'écran : une section porte les lignes de rang
 * `offset` à `offset + lines.length − 1` parmi ses `lineCount` lignes, et l'écran en charge 250 de plus,
 * avant ou après. Fonctions pures : la page fait la requête, la vue affiche.
 */

import type { LedgerSection } from './reports.types';

/** Le nombre de lignes qu'un bouton « Charger » demande au plus. */
export const LEDGER_LOAD_STEP = 250;

/** La taille d'une page d'écran du serveur (`MAX_LEDGER_LIMIT`). */
export const LEDGER_SCREEN_PAGE = 500;

/** Le sens d'un chargement. */
export type LoadDirection = 'previous' | 'next';

/** Le nombre de lignes que « Charger les … précédentes » ajouterait (0 : pas de bouton). */
export function previousCount(s: LedgerSection): number {
	return Math.min(LEDGER_LOAD_STEP, Math.max(0, s.offset ?? 0));
}

/** Le nombre de lignes que « Charger les … suivantes » ajouterait (0 : pas de bouton). */
export function nextCount(s: LedgerSection): number {
	return Math.min(LEDGER_LOAD_STEP, Math.max(0, s.lineCount - (s.offset ?? 0) - s.lines.length));
}

/**
 * La requête d'un chargement : `offset` et `limit` (AC-12) — `max(0, offset − 250)` et le reste pour les
 * précédentes, la fin des lignes chargées pour les suivantes.
 */
export function loadRange(s: LedgerSection, direction: LoadDirection): { offset: number; limit: number } {
	const offset = s.offset ?? 0;
	if (direction === 'previous') {
		const count = previousCount(s);
		return { offset: offset - count, limit: count };
	}
	return { offset: offset + s.lines.length, limit: nextCount(s) };
}

/**
 * Ajoute à une section les lignes d'un chargement, avant ou après, **sans doublon** (`lineId`) ; les
 * ruptures d'exercice s'unissent (par exercice clos) ; `offset` suit. Le solde progressif vient du
 * serveur ; ouverture, totaux et clôture restent ceux de la section.
 */
export function mergeLedgerChunk(
	s: LedgerSection,
	chunk: LedgerSection,
	direction: LoadDirection,
): LedgerSection {
	const known = new Set(s.lines.map((l) => l.lineId));
	const added = chunk.lines.filter((l) => !known.has(l.lineId));
	const lines = direction === 'previous' ? [...added, ...s.lines] : [...s.lines, ...added];
	const breaks = [...s.fiscalYearBreaks];
	for (const b of chunk.fiscalYearBreaks) {
		if (!breaks.some((x) => x.closingFiscalYearId === b.closingFiscalYearId)) breaks.push(b);
	}
	breaks.sort((a, b) => a.date.localeCompare(b.date));
	const offset =
		direction === 'previous' ? Math.min(s.offset ?? 0, chunk.offset ?? 0) : (s.offset ?? 0);
	return { ...s, lines, fiscalYearBreaks: breaks, offset };
}

/** Vrai si le texte « Lignes N à M sur T » se montre : la section est ou a été fenêtrée. */
export function showsWindowRange(s: LedgerSection): boolean {
	return (s.offset ?? 0) > 0 || s.lines.length < s.lineCount || s.lineCount > LEDGER_SCREEN_PAGE;
}
