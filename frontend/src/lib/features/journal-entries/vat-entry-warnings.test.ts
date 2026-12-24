// Story 81-5a (AC-6 b) — les avertissements TVA après l'envoi.

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k: string) => String(args?.[k] ?? '')),
}));

import { VAT_ENTRY_WARNING_LABELS, vatWarningText } from './vat-entry-warnings';

describe('vatWarningText', () => {
	it('table close : trois codes', () => {
		expect(Object.keys(VAT_ENTRY_WARNING_LABELS)).toEqual([
			'VAT_AMOUNT_DEVIATION',
			'VAT_RATE_MISSING_AT_DATE',
			'VAT_PURCHASE_CODE_ON_REVENUE',
		]);
	});

	it('Story 85-8a1 — code d’achat sur un produit : rang du formulaire, effet au chiffre 200 dit en clair', () => {
		const w = { code: 'VAT_PURCHASE_CODE_ON_REVENUE', line: 2, group: 1 };
		const t = vatWarningText(w, [0, 2]);
		expect(t).toMatch(/^Ligne 3 : /);
		// Revue de code P1, L1 : texte neutre, juste au débit comme au crédit.
		expect(t).toContain('ce montant ne sera pas pris en compte au chiffre 200');
		expect(t).toContain('un code d’acquisition modifie en outre la base des acquisitions (chiffres 382/383)');
		expect(t).not.toMatch(/vente|réduit/);
	});

	it('écart : rang du formulaire (ligne vide sautée), montants au format suisse', () => {
		const w = { code: 'VAT_AMOUNT_DEVIATION', line: 2, group: 1, expected: '1234.50', found: '1235.50' };
		// Lignes envoyées : 0 et 2 (la ligne 1 du formulaire était vide).
		expect(vatWarningText(w, [0, 2])).toBe('Ligne 3 : TVA attendue 1’234.50, saisie 1’235.50');
	});

	it('taux manquant : catégorie traduite (repli : la catégorie brute)', () => {
		const w = { code: 'VAT_RATE_MISSING_AT_DATE', line: 1, group: 1, category: 'normal' };
		expect(vatWarningText(w, [0])).toBe('Ligne 1 : aucun taux de la catégorie normal à cette date');
	});

	it('code inconnu : affiché par son code', () => {
		expect(vatWarningText({ code: 'VAT_NOUVEAU', line: 1, group: 1 }, [0])).toBe('VAT_NOUVEAU');
	});
});
