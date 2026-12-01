/**
 * Story 56-1 (AC-3, AC-7) — l'analyseur d'entier strictement positif sûr, partagé par l'URL des Rapports
 * (`accountId`, `entryId`), `ledgerHref` et la vue d'une écriture (56-5). Un module partagé : il n'importe
 * aucune feature.
 */

const POSITIVE_INT = /^[1-9][0-9]*$/;

/**
 * Lit un entier strictement positif inférieur ou égal à `Number.MAX_SAFE_INTEGER` (`^[1-9][0-9]*$`), ou rend
 * `null` : `0`, `-3`, `1.5`, `abc`, `9007199254740992` et `null` sont refusés.
 */
export function parsePositiveSafeInt(raw: string | null | undefined): number | null {
	if (raw == null || !POSITIVE_INT.test(raw)) return null;
	const n = Number(raw);
	return Number.isSafeInteger(n) ? n : null;
}

/** Vrai pour un nombre qui s'écrirait tel quel en entier positif sûr (`String(n)` relu par l'analyseur). */
export function isPositiveSafeInt(n: number | null | undefined): n is number {
	return n != null && parsePositiveSafeInt(String(n)) === n;
}
