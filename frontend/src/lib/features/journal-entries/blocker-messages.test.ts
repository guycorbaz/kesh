// Story 15-8a (#532, D8) — les motifs traduits de la fiche d'une écriture.
//
// ⛔ Un test PAR CODE : le `switch` est exhaustif au type-check (affectation à
// `never`), mais seule l'exécution prouve que chaque code rend SON message, et
// non une chaîne vide ou celui d'un voisin. Le mock i18n rend le repli, ce qui
// permet d'asserter la phrase française.

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_: string, k: string) => String(args[k] ?? ''))
			: fallback
}));

import {
	MODIFICATION_LABEL_IN_MESSAGE,
	modificationBlockerLabel,
	reversalBlockerLabel
} from './blocker-messages';
import type { ModificationBlocker } from './journal-entries.types';

/** Les quatorze codes d'écran, et un fragment propre à chacun. */
const ATTENDU: ReadonlyArray<[ModificationBlocker, string]> = [
	['FISCAL_YEAR_CLOSED', 'exercice de cette écriture est clôturé'],
	['LATER_FISCAL_YEAR_CLOSED', '« Exercice 2027 », postérieur, est clôturé'],
	// Story 88-2 (AC-6, AC-7) : le numéro du compte est dans le message.
	['ACCOUNT_FROZEN_FULL', 'compte 3000 de cette écriture est gelé complètement'],
	['IS_A_REVERSAL', 'elle-même une contre-passation'],
	['ALREADY_REVERSED', 'déjà été contre-passée'],
	['OWNED_BY_INVOICE', 'facture client'],
	['OWNED_BY_CREDIT_NOTE', "celle d'un avoir"],
	['OWNED_BY_SUPPLIER_INVOICE', 'facture fournisseur : elle se corrige'],
	['OWNED_BY_SETTLEMENT', 'règlement de facture'],
	// Story tva4b-6 (AC-10) — le texte posé par tva4b-1, recopié en repli.
	['OWNED_BY_VAT_RETURN', "l'écriture de décompte d'un décompte de TVA : annulez la comptabilisation depuis le décompte"],
	['MATCHED_BANK_TRANSACTION', 'transaction bancaire'],
	['DETACHED_SUPPLIER_SETTLEMENT', 'facture fournisseur annulée'],
	['ENTRY_IS_FX_REVALUATION', 'réévaluation des comptes en devise'],
	// #908 : le serveur donne la borne en ISO, l'écran la dit en JJ.MM.AAAA.
	['PERIOD_LOCKED', 'verrouillée jusqu’au 31.03.2026'],
	['ENTRY_LETTERED', 'est lettrée : délettrez-la d’abord'],
	// Story 87-3b (AC-5, site 11 ; mutation 18) — l'écriture d'une transition TVA (87-3a, D-18).
	['VAT_TRANSITION_ENTRY', 'appartient à une transition TVA (art. 106 OTVA)']
];

describe('modificationBlockerLabel — un message par code', () => {
	it.each(ATTENDU)('%s', (code, fragment) => {
		const label =
			code === 'LATER_FISCAL_YEAR_CLOSED'
				? 'Exercice 2027'
				: code === 'PERIOD_LOCKED'
					? '2026-03-31'
					: code === 'ACCOUNT_FROZEN_FULL'
						? '3000'
						: null;
		expect(modificationBlockerLabel(code, label)).toContain(fragment);
	});

	it('couvre exactement seize codes, tous distincts (tva4b-6 : + OWNED_BY_VAT_RETURN ; 87-3b : + VAT_TRANSITION_ENTRY)', () => {
		const messages = ATTENDU.map(([c]) => modificationBlockerLabel(c, 'X'));
		expect(ATTENDU).toHaveLength(16);
		expect(new Set(messages).size).toBe(16);
	});

	it('les codes communs rendent le message de la contre-passation (une seule source)', () => {
		for (const code of [
			'IS_A_REVERSAL',
			'ALREADY_REVERSED',
			'OWNED_BY_INVOICE',
			'OWNED_BY_CREDIT_NOTE',
			'OWNED_BY_SUPPLIER_INVOICE',
			'OWNED_BY_SETTLEMENT',
			'OWNED_BY_VAT_RETURN',
			'MATCHED_BANK_TRANSACTION'
		] as const) {
			expect(modificationBlockerLabel(code, null)).toBe(reversalBlockerLabel(code));
		}
	});

	it('un code inconnu (bundle périmé) rend une chaîne vide, jamais le code en clair', () => {
		expect(modificationBlockerLabel('NEUVIEME_CODE' as ModificationBlocker, null)).toBe('');
	});

	// Story 82-2b (AC-1, C-82-2-25) — à côté de « Modifier les attributs », ces quatre motifs
	// ne disent figés que les MONTANTS ; l'exercice postérieur garde son second remède.
	it.each([
		['FISCAL_YEAR_CLOSED', null],
		['LATER_FISCAL_YEAR_CLOSED', 'Exercice 2027'],
		['PERIOD_LOCKED', '2026-03-31'],
		['DETACHED_SUPPLIER_SETTLEMENT', null]
	] as const)('%s ne parle que des montants (82-2b)', (code, label) => {
		const m = modificationBlockerLabel(code, label);
		expect(m).toMatch(/montants/);
		expect(m).toContain('Corrigez-les par une contre-passation');
		expect(m).not.toMatch(/elle est figée|reste figée|il reste figé/);
	});

	it('l’exercice postérieur garde la réouverture comme second remède (82-2b)', () => {
		expect(modificationBlockerLabel('LATER_FISCAL_YEAR_CLOSED', 'Exercice 2027')).toContain(
			'rouvre les exercices postérieurs clôturés'
		);
	});

	it("seuls l'exercice postérieur, le compte gelé et la borne portent l'étiquette dans le message", () => {
		expect([...MODIFICATION_LABEL_IN_MESSAGE].sort()).toEqual([
			'ACCOUNT_FROZEN_FULL',
			'LATER_FISCAL_YEAR_CLOSED',
			'PERIOD_LOCKED'
		]);
	});
});
