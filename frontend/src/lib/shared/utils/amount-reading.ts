/**
 * Lire une saisie de montant — module partagé (Story 80-3, D3).
 *
 * `readJournalAmount` (déplacée de `features/journal-entries/balance.ts`, qui la ré-exporte) et
 * `formatAmountInput`, la forme d'un montant dans son champ. Ce module n'importe rien de `features/`.
 */

import Big from 'big.js';
import { isAmbiguousThousands } from './amount-ambiguity';
import { formatSwissAmount } from './amount-format';

/** Story 36-3 — le classement d'une saisie du journal. */
export type JournalAmountKind = 'empty' | 'clear' | 'ambiguous' | 'unreadable';

/** Story 36-3 — la lecture d'une saisie du journal ; `value` et `payload` pour une saisie claire. */
export type JournalAmountReading =
	| { kind: 'clear'; value: Big; payload: string }
	| { kind: 'empty' | 'ambiguous' | 'unreadable' };

/**
 * Story 36-3 (D2, C-36-3-2, C-36-3-7) — la grammaire d'un montant du journal :
 * une partie entière **groupée** (premier groupe de un à trois chiffres sans zéro de
 * tête, puis des groupes de trois chiffres exactement, chacun précédé d'une apostrophe
 * droite U+0027 ou typographique U+2019) ou **non groupée** (un à quinze chiffres),
 * puis, facultativement, un point ou une virgule et une à quatre décimales. Aucun
 * signe, aucun blanc : ceux du bord sont ôtés avant (`readJournalAmount`).
 */
const JOURNAL_AMOUNT_RE = /^([1-9]\d{0,2}(?:['’]\d{3})+|\d{1,15})(?:[.,](\d{1,4}))?$/;
const APOSTROPHES = /['’]/g;
/** Chiffres entiers au plus, apostrophes retirées (`DECIMAL(19,4)`, comme `AMOUNT_RE`). */
const JOURNAL_MAX_INTEGER_DIGITS = 15;

/**
 * Story 36-3 (#1051, D2) — lit une saisie de montant de l'écriture manuelle et de
 * l'Assistant TVA :
 *
 * - `empty` : la chaîne vide, ou faite seulement de blancs ;
 * - `unreadable` : hors de la grammaire (`JOURNAL_AMOUNT_RE`), ou plus de quinze
 *   chiffres entiers une fois les apostrophes retirées ;
 * - `ambiguous` : le prédicat partagé avec la 35-6 (`isAmbiguousThousands`) —
 *   « 1.234 », « 12,500 » ;
 * - `clear` : `value` et `payload`, chiffres entiers sans apostrophe puis `.` et la
 *   fraction telle que saisie (« 1'234,50 » → `1234.50` ; zéros de tête gardés).
 *
 * #1213 : les blancs avant et après sont ignorés, insécables, tabulations et retours à
 * la ligne d'un collage compris ; entre les chiffres, ils restent refusés.
 *
 * Une écriture rouverte en édition porte les montants du serveur à quatre décimales
 * (« 1.2340 ») : jamais ambigus.
 */
export function readJournalAmount(raw: string): JournalAmountReading {
	const saisie = raw.trim();
	if (saisie === '') return { kind: 'empty' };
	const m = JOURNAL_AMOUNT_RE.exec(saisie);
	if (m === null) return { kind: 'unreadable' };
	const integerPart = m[1];
	const fraction = m[2] ?? '';
	const integerDigits = integerPart.replace(APOSTROPHES, '');
	if (integerDigits.length > JOURNAL_MAX_INTEGER_DIGITS) return { kind: 'unreadable' };
	const grouped = integerDigits.length !== integerPart.length;
	if (isAmbiguousThousands({ integerDigits, fraction, grouped })) return { kind: 'ambiguous' };
	const payload = fraction === '' ? integerDigits : `${integerDigits}.${fraction}`;
	return { kind: 'clear', value: new Big(payload), payload };
}

/**
 * Story 80-3 (D3, D4) — un montant tel qu'il s'écrit dans son champ (`ui/amount-input`) : une saisie
 * claire d'au plus deux décimales utiles devient `1’250.00` ; tout autre texte (vide, ambigu, illisible,
 * négatif, plus de deux décimales) est rendu **tel quel**, blancs compris : rien ne s'arrondit en
 * silence, et le refus porte sur ce que l'utilisateur a écrit.
 *
 * Un formulaire qui ouvre une fiche met ses montants sous cette forme avant de les montrer : sinon,
 * traverser le champ les réécrirait et la fiche paraîtrait modifiée.
 */
export function formatAmountInput(raw: string): string {
	const r = readJournalAmount(raw);
	return r.kind === 'clear' && r.value.round(2).eq(r.value) ? formatSwissAmount(r.value) : raw;
}
