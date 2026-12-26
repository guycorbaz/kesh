// Story 81-5a (AC-6 b) — les avertissements TVA après l'envoi.

import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k: string) => String(args?.[k] ?? '')),
}));

import {
	VAT_ENTRY_WARNING_LABELS,
	peutAllerAuxActivites,
	vatWarningSegments,
	vatWarningText,
} from './vat-entry-warnings';

describe('vatWarningText', () => {
	it('table close : trois codes, et les trois de taux net (Story 86-3)', () => {
		expect(Object.keys(VAT_ENTRY_WARNING_LABELS)).toEqual([
			'VAT_AMOUNT_DEVIATION',
			'VAT_RATE_MISSING_AT_DATE',
			'VAT_PURCHASE_CODE_ON_REVENUE',
			'VAT_NET_RATE_MISSING',
			'VAT_NET_RATE_MISSING_OTHER',
			'VAT_NET_RATE_METHOD_MISMATCH',
			'VAT_LINE_NOT_SERVED_BY_METHOD',
		]);
	});

	it('Story 86-9 (R-10) — ligne non comptée : le texte de la raison du formulaire, au rang du formulaire', () => {
		const w = {
			code: 'VAT_LINE_NOT_SERVED_BY_METHOD',
			line: 2,
			group: 1,
			year: 2025,
			method: 'net_tax_rate',
			reason: 'sale_without_activity',
			variant: 'reduction',
		};
		const t = vatWarningText(w, [0, 2]);
		expect(t).toBe(
			'Ligne 3 : Cette diminution de la contre-prestation n’a pas d’activité : la méthode « Taux de la dette fiscale nette (TDFN) » ne la compte pas. Donnez-lui le code de son activité : sans lui, le décompte de la période ne la comptera pas.',
		);
		expect(t).not.toContain('VAT_LINE_NOT_SERVED_BY_METHOD');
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

// Story 86-3 (AC-13, AC-14, règle VO7) — les avertissements de taux net d'une écriture.
describe('Story 86-3 — avertissements de taux net', () => {
	const MANQUANT = { code: 'VAT_NET_RATE_MISSING', line: 2, group: 1, activityId: 7, year: 2026 };
	const parId = (id: number) => (id === 7 ? { activityNumber: '12345', label: 'Conseil' } : undefined);

	it('Administrateur : l’activité résolue et le chemin du menu en texte', () => {
		expect(vatWarningText(MANQUANT, [0, 1], parId, true)).toBe(
			'Ligne 2 : l’activité 12345 Conseil n’a pas de taux net pour 2026 (à saisir sous Paramètres → TVA → Activités)'
		);
	});

	it('autre rôle : « demandez à l’administrateur… », sans chemin', () => {
		const t = vatWarningText(MANQUANT, [0, 1], parId, false);
		expect(t).toContain('demandez à l’administrateur de saisir le taux net de l’activité');
		expect(t).not.toContain('Paramètres');
		// Le défaut est la phrase sans chemin.
		expect(vatWarningText(MANQUANT, [0, 1], parId)).toBe(t);
	});

	it('activité non résolue (magasin non chargé, introuvable, sans résolveur) : « l’activité de ce code »', () => {
		for (const r of [undefined, () => undefined]) {
			expect(vatWarningText(MANQUANT, [0, 1], r, true)).toContain('l’activité de ce code n’a pas');
		}
		expect(vatWarningText({ ...MANQUANT, activityId: 99 }, [0, 1], parId, true)).toContain('l’activité de ce code');
	});

	it('désaccord de méthode : la méthode du taux libellée', () => {
		const w = { ...MANQUANT, code: 'VAT_NET_RATE_METHOD_MISMATCH', rateMethod: 'flat_rate' };
		expect(vatWarningText(w, [0, 1], parId, true)).toBe(
			'Ligne 2 : le taux net 2026 de l’activité 12345 Conseil est de la méthode Taux forfaitaire, qui n’est pas celle de l’année'
		);
	});

	it('segments : trois noms liés pour l’Administrateur, aucun pour les autres rôles', () => {
		const s = vatWarningSegments(MANQUANT, [0, 1], parId, true);
		expect(s.filter((x) => x.href).map((x) => [x.texte, x.href])).toEqual([
			['Paramètres', '/settings'],
			['TVA', '/settings/vat'],
			['Activités', '/settings/vat#vat-activities'],
		]);
		expect(s.map((x) => x.texte).join('')).toBe(vatWarningText(MANQUANT, [0, 1], parId, true));
		const autre = vatWarningSegments(MANQUANT, [0, 1], parId, false);
		expect(autre).toEqual([{ texte: vatWarningText(MANQUANT, [0, 1], parId, false) }]);
		// La notification, elle, n'est qu'un texte : aucun lien possible.
		expect(typeof vatWarningText(MANQUANT, [0, 1], parId, true)).toBe('string');
	});
});

describe('peutAllerAuxActivites (Story 86-3, revue P1, L4)', () => {
	it('l’Administrateur seul', () => {
		expect(peutAllerAuxActivites('Admin')).toBe(true);
		for (const r of ['Comptable', 'Consultation', null, undefined]) expect(peutAllerAuxActivites(r)).toBe(false);
	});
});
