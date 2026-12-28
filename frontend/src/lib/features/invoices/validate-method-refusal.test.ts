/**
 * Story 86-4b (AC-8, AC-9, mutations M10, M11) — le rendu des refus `VAT_CODE_NOT_VALID_FOR_METHOD`
 * à la validation d'une facture en TDFN ou au taux forfaitaire : `activity_missing` selon le rôle
 * (règle VO7 : liens pour l'Administrateur seul), `option_not_allowed` la même phrase pour tous,
 * sans lien ; toute autre raison, ou `vatCode` absent : `null` (l'écran garde `err.message`).
 */
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
}));

import { refusDeMethodeALaValidation } from './validate-method-refusal';

const refus = (details: Record<string, unknown> | undefined, code = 'VAT_CODE_NOT_VALID_FOR_METHOD') => ({
	code,
	message: 'message du serveur',
	details,
});
const ACTIVITE = { line: 1, vatCodeId: 9, vatCode: 'TVA', reason: 'activity_missing' };
const OPTION = { line: 2, vatCodeId: 11, vatCode: 'TVAOPT', reason: 'option_not_allowed' };

describe('activity_missing (AC-8)', () => {
	it('Administrateur : la phrase nomme le code, deux liens /settings et /settings/vat-codes', () => {
		const r = refusDeMethodeALaValidation(refus(ACTIVITE), true)!;
		expect(r.texte).toContain('« TVA »');
		expect(r.texte).toContain('Paramètres → Codes TVA');
		expect(r.texte).toContain('Choisissez sur la ligne un code d’activité');
		const liens = r.segments.filter((s) => s.href).map((s) => [s.texte, s.href]);
		expect(liens).toEqual([
			['Paramètres', '/settings'],
			['Codes TVA', '/settings/vat-codes'],
		]);
		expect(r.segments.map((s) => s.texte).join('')).toBe(r.texte);
	});

	it('Comptable : choisir un autre code, ou le demander à l’administrateur, le code nommé, aucun lien (M10)', () => {
		const r = refusDeMethodeALaValidation(refus(ACTIVITE), false)!;
		expect(r.texte).toBe('Le code TVA « TVA » n’a pas d’activité. Choisissez sur la ligne un code d’activité ; s’il manque, demandez à l’administrateur de le créer.');
		expect(r.segments.some((s) => s.href)).toBe(false);
	});

	it('le texte de la notification ne porte ni balise ni URL', () => {
		for (const admin of [true, false]) {
			const t = refusDeMethodeALaValidation(refus(ACTIVITE), admin)!.texte;
			expect(t).not.toMatch(/<|\/settings/);
		}
	});
});

describe('option_not_allowed (AC-9)', () => {
	it('Administrateur et Comptable : la même phrase, le code nommé, aucun lien (M11)', () => {
		const a = refusDeMethodeALaValidation(refus(OPTION), true)!;
		const c = refusDeMethodeALaValidation(refus(OPTION), false)!;
		expect(a.texte).toBe(c.texte);
		expect(a.texte).toBe(
			'Le code TVA « TVAOPT » est une vente imposée par option, que Kesh n’admet pas sous la méthode de l’année ; choisissez un code sans option.',
		);
		expect(a.segments.some((s) => s.href)).toBe(false);
		expect(c.segments.some((s) => s.href)).toBe(false);
	});
});

describe('replis sur err.message (sondes négatives)', () => {
	it.each([
		['raison autre', { ...ACTIVITE, reason: 'autre' }],
		['raison absente (rang 4 générique, après la réinstallation du jeu suisse)', { line: 1, vatCodeId: 9, vatCode: 'TVA' }],
		['vatCode absent (activity_missing)', { line: 1, vatCodeId: 9, reason: 'activity_missing' }],
		['vatCode absent (option_not_allowed)', { line: 2, vatCodeId: 11, reason: 'option_not_allowed' }],
		['details absents', undefined],
	])('%s → null', (_n, details) => {
		expect(refusDeMethodeALaValidation(refus(details as Record<string, unknown> | undefined), true)).toBeNull();
		expect(refusDeMethodeALaValidation(refus(details as Record<string, unknown> | undefined), false)).toBeNull();
	});

	it('un autre code de refus → null', () => {
		expect(refusDeMethodeALaValidation(refus(ACTIVITE, 'VAT_CODE_INACTIVE'), true)).toBeNull();
	});
});
