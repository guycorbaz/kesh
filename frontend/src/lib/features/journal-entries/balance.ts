/**
 * Validation et calcul d'équilibre des écritures en partie double, côté client.
 *
 * Toute l'arithmétique passe par `big.js` — **jamais `parseFloat`** pour
 * préserver l'intégrité décimale conforme au CO art. 957-964.
 *
 * La regex [`AMOUNT_RE`] applique la limite à 4 décimales imposée par
 * la colonne DB `DECIMAL(19,4)` AVANT tout parse, pour éviter qu'un
 * utilisateur voie un indicateur d'équilibre vert pour une saisie qui
 * sera ensuite rejetée côté backend.
 */

import Big from 'big.js';
import {
	readJournalAmount,
	type JournalAmountKind,
	type JournalAmountReading
} from '$lib/shared/utils/amount-reading';

/**
 * Options de format d'un montant — Story v016-2b (#816) : le relevé saisi à la
 * main contrôle ses soldes (signés, requis, treize chiffres, deux décimales) et
 * ses montants de ligne (deux décimales, treize chiffres) par la **même**
 * expression que le journal, paramétrée, et non par une seconde expression.
 * Les défauts sont ceux du journal : `DECIMAL(19,4)`, quinze chiffres entiers,
 * sans signe, vide admis.
 */
export interface AmountFormatOptions {
	/** Décimales au plus (défaut 4). */
	maxDecimals?: number;
	/** Chiffres entiers au plus (défaut 15). */
	maxIntegerDigits?: number;
	/** Admet un `-` en tête (défaut non). */
	allowNegative?: boolean;
	/** La chaîne vide est valide (défaut oui, comme le journal). */
	allowEmpty?: boolean;
}

const AMOUNT_FORMAT_DEFAULTS: Required<AmountFormatOptions> = {
	maxDecimals: 4,
	maxIntegerDigits: 15,
	allowNegative: false,
	allowEmpty: true,
};

/**
 * L'expression d'un format, la seule du module, paramétrée par ses options. Par
 * défaut : 1-15 chiffres entiers + optionnellement un séparateur décimal suivi de
 * 1 à 4 chiffres. Accepte virgule ou point ; la normalisation en point se fait
 * avant parse.
 *
 * P8 : exige au moins 1 chiffre après le séparateur pour rejeter les
 * formes ambigües comme `"100,"` (ni entier ni décimal complet).
 */
function amountRegExp(o: Required<AmountFormatOptions>): RegExp {
	const sign = o.allowNegative ? '-?' : '';
	return new RegExp(`^${sign}\\d{1,${o.maxIntegerDigits}}([.,]\\d{1,${o.maxDecimals}})?$`);
}

const AMOUNT_RE = amountRegExp(AMOUNT_FORMAT_DEFAULTS);

/**
 * Retourne `true` si `raw` est conforme au format — par défaut celui du journal
 * (vide admis, 1-15 chiffres, 1-4 décimales, virgule ou point, sans signe).
 */
export function isValidAmount(raw: string, options?: AmountFormatOptions): boolean {
	const o = options ? { ...AMOUNT_FORMAT_DEFAULTS, ...options } : AMOUNT_FORMAT_DEFAULTS;
	if (raw === '') return o.allowEmpty;
	return (options ? amountRegExp(o) : AMOUNT_RE).test(raw);
}

/** Parse un montant (string avec virgule ou point) en `Big`. Vide → 0. */
export function parseAmount(raw: string): Big {
	if (raw === '') return new Big(0);
	return new Big(raw.replace(',', '.'));
}

// La lecture d'une saisie vit dans `shared/utils` depuis la Story 80-3 (`ui/amount-input` l'emploie, et
// `ui` n'importe rien d'un domaine) ; ré-exportée ici, où ses appelants la prennent.
export { readJournalAmount, type JournalAmountKind, type JournalAmountReading };

/**
 * Story 36-3 (D4) — le message à afficher sous une ligne d'écriture : `ambiguous` si
 * l'un des deux montants l'est, sinon `unreadable` si l'un l'est, sinon `null`.
 */
export function lineAmountProblem(
	debit: string,
	credit: string
): 'ambiguous' | 'unreadable' | null {
	const kinds = [readJournalAmount(debit).kind, readJournalAmount(credit).kind];
	if (kinds.includes('ambiguous')) return 'ambiguous';
	if (kinds.includes('unreadable')) return 'unreadable';
	return null;
}

/**
 * Story 36-3 (D4) — la charge à envoyer pour une saisie du journal : `payload` d'une
 * saisie claire, `'0'` pour le vide ; `null` pour une saisie ambiguë ou illisible,
 * que le formulaire ne laisse jamais partir (`canSubmit`).
 */
export function journalAmountPayload(raw: string): string | null {
	const r = readJournalAmount(raw);
	if (r.kind === 'empty') return '0';
	return r.kind === 'clear' ? r.payload : null;
}

/** Story 36-3 (D3) — un lecteur de montant : `null` hors format, `Big(0)` pour le vide. */
export type AmountReader = (raw: string) => Big | null;

/**
 * Story 36-3 (D3) — la lecture du journal (`readJournalAmount`). Story 36-18a (#1050,
 * C-36-18-11) : seul lecteur depuis que les soldes de départ l'emploient ; l'ancien
 * lecteur par défaut (`isValidAmount` / `parseAmount`, qui lisait « 1.250 » 1,25) est
 * retiré, et `computeBalance` / `classifyLine` exigent leur lecteur.
 */
export const journalAmountReader: AmountReader = (raw) => {
	const r = readJournalAmount(raw);
	if (r.kind === 'empty') return new Big(0);
	return r.kind === 'clear' ? r.value : null;
};

/**
 * Story 36-18a (#1050, #1159, #1172, #1174 ; D1, C-36-18-1) — la charge à envoyer pour
 * un montant saisi hors du journal (solde de départ, prix ou montant attendu d'une
 * facture fournisseur, règlement ; prix unitaire de la 36-3b, ré-exporté par
 * `unit-price.ts`) : le `payload` d'une lecture claire (« 1'250 » → `1250`, « 1,25 » →
 * `1.25`) ; `null` pour une saisie ambiguë, illisible **ou vide** — contrairement à
 * `journalAmountPayload`, qui rend `'0'` pour le vide. La lecture rogne elle-même (#1213).
 */
export function amountEntryPayload(raw: string): string | null {
	const r = readJournalAmount(raw);
	return r.kind === 'clear' ? r.payload : null;
}

/**
 * Story 36-18a (D1) — le refus à afficher sous un champ de montant : `ambiguous`,
 * `unreadable`, ou `null` (saisie claire ou vide : le vide a, s'il le faut, son propre
 * message à l'écran qui l'emploie).
 */
export function amountEntryProblem(raw: string): 'ambiguous' | 'unreadable' | null {
	const kind = readJournalAmount(raw).kind;
	return kind === 'ambiguous' || kind === 'unreadable' ? kind : null;
}

export interface BalanceResult {
	totalDebit: Big;
	totalCredit: Big;
	diff: Big;
	/** `true` uniquement si débits = crédits ET total > 0 ET tous les montants valides. */
	isBalanced: boolean;
	/** `true` si au moins une ligne contient une valeur hors format. */
	hasInvalidAmount: boolean;
}

/**
 * Totaux et équilibre des lignes, chaque montant lu par `read` (Story 36-3, D3 ;
 * l'écriture manuelle et, depuis la Story 36-18a, les soldes de départ passent
 * `journalAmountReader`). Un montant que le lecteur rend `null` compte pour zéro et
 * rend `hasInvalidAmount` vrai.
 */
export function computeBalance(
	lines: { debit: string; credit: string }[],
	read: AmountReader
): BalanceResult {
	const read0 = (raw: string) => read(raw) ?? new Big(0);
	const hasInvalidAmount = lines.some((l) => read(l.debit) === null || read(l.credit) === null);
	const totalDebit = lines.reduce((acc, l) => acc.plus(read0(l.debit)), new Big(0));
	const totalCredit = lines.reduce((acc, l) => acc.plus(read0(l.credit)), new Big(0));
	return {
		totalDebit,
		totalCredit,
		diff: totalDebit.minus(totalCredit),
		isBalanced: !hasInvalidAmount && totalDebit.eq(totalCredit) && totalDebit.gt(0),
		hasInvalidAmount
	};
}

/**
 * Classifie une ligne :
 *
 * - `empty` : ligne complètement vide (ignorée au submit).
 * - `partial` : quelque chose est saisi mais l'état n'est pas valide.
 * - `valid` : compte choisi + exactement un des deux montants > 0.
 */
export type LineStatus = 'empty' | 'partial' | 'valid';

/** `formatSwissAmount` vit dans `$lib/shared/utils/amount-format` (#1518) ; réexportée ici pour ses importeurs. */
export { formatSwissAmount } from '$lib/shared/utils/amount-format';

/**
 * Classe une ligne, ses montants lus par `read` (Story 36-3, D3 ; obligatoire depuis la
 * Story 36-18a). Écrire `lines.map((l) => classifyLine(l, journalAmountReader))` :
 * `lines.map(classifyLine)` donnerait l'indice pour lecteur, ce que le typage refuse.
 */
export function classifyLine(
	line: {
		accountId: number | null;
		debit: string;
		credit: string;
	},
	read: AmountReader
): LineStatus {
	// Un champ fait seulement de blancs est vide, comme pour `readJournalAmount` (#1213).
	const emptyDebit = line.debit.trim() === '';
	const emptyCredit = line.credit.trim() === '';
	if (line.accountId === null && emptyDebit && emptyCredit) return 'empty';

	if (line.accountId === null) return 'partial';
	const debit = read(line.debit);
	const credit = read(line.credit);
	if (debit === null || credit === null) return 'partial';
	if (emptyDebit && emptyCredit) return 'partial';
	if (!emptyDebit && !emptyCredit) return 'partial';

	// Un seul des deux non vide
	const amount = emptyDebit ? credit : debit;
	if (amount.lte(0)) return 'partial';

	return 'valid';
}
