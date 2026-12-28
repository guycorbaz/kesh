/**
 * Story 80-5c (AC-11) — chaque refus du lot a un texte, et un avertissement ne dit jamais
 * « Refusée ». Les codes **sans message** se lisent dans le guide de l'API, non dans la table : elle
 * ne se prouve pas par elle-même.
 */
import { describe, it, expect, vi } from 'vitest';
import { readFileSync } from 'node:fs';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
import {
	LEASE_BATCH_LABELS,
	lieuDeCorrection,
	texteDAvertissementDuMois,
	texteDeRefus
} from './lease-batch-labels';

const guide = readFileSync('../docs/api-external.md', 'utf-8');

/** Les codes marqués ° des deux tableaux `failed[]` du guide, et `DATABASE_ERROR`. */
function codesSansMessage(): string[] {
	const debut = guide.indexOf('**`POST /api/v1/leases/invoices/prepare`**');
	const fin = guide.indexOf('### Le PDF des loyers d\'un mois');
	expect(debut).toBeGreaterThan(0);
	expect(fin).toBeGreaterThan(debut);
	const codes = [...guide.slice(debut, fin).matchAll(/^\| `([A-Z_]+)` ° \|/gm)].map((m) => m[1]);
	return [...codes, 'DATABASE_ERROR'];
}
const refus = (errorCode: string, message: string | null = null, details: Record<string, unknown> | null = null) =>
	texteDeRefus({ errorCode, message, details });

describe('les refus', () => {
	it('chaque code que le guide dit sans message a son libellé', () => {
		const codes = codesSansMessage();
		expect(codes).toContain('LEASE_PERIOD_ALREADY_INVOICED');
		expect(codes).toContain('LEASE_INVOICE_SET_ASIDE');
		expect(codes.length).toBeGreaterThanOrEqual(8);
		for (const c of codes) {
			expect(refus(c), c).not.toMatch(/^Refusée|^\s*$/);
			expect(Object.hasOwn(LEASE_BATCH_LABELS, c), c).toBe(true);
		}
	});
	it('la table prime le message ; hors table, le message du serveur', () => {
		expect(refus('LEASE_TENANT_ARCHIVED', 'texte du serveur')).toMatch(/réactivez son contact/);
		expect(refus('PERIOD_LOCKED', 'Verrouillé jusqu’au 31.12.2026.')).toBe('Verrouillé jusqu’au 31.12.2026.');
	});
	it('sans libellé ni message, le code : jamais une ligne vide', () => {
		expect(refus('NEUF')).toBe('Refusée (NEUF)');
		expect(refus('NEUF', '  ')).toBe('Refusée (NEUF)');
		expect(refus('toString')).toBe('Refusée (toString)');
	});
	it('un statut TVA à confirmer : se valide depuis la facture, non « quand même »', () => {
		const texte = refus('VAT_STATUS_TO_CONFIRM', 'Vous pouvez valider quand même.');
		expect(texte).toMatch(/ouvrez la facture et validez-la depuis sa fiche/);
		expect(texte).not.toContain('quand même');
		expect(lieuDeCorrection('VAT_STATUS_TO_CONFIRM')).toBe('invoice');
	});
	it('nomme l’année TVA', () => {
		expect(refus('LEASE_VAT_YEAR_NOT_SET', null, { year: 2027 })).toContain('L’année TVA 2027 ');
	});
});

describe('les avertissements', () => {
	it('aucun ne dit « Refusée »', () => {
		const dit = (code: string, details?: Record<string, unknown>) =>
			texteDAvertissementDuMois({ code, line: 1, details }, 'fr-CH');
		expect(dit('LEASE_TENANT_ADDRESS_INCOMPLETE')).toMatch(/^Adresse incomplète/);
		expect(dit('LEASE_OTHER_INVOICE_IN_PERIOD')).toMatch(/peut-être déjà facturé/);
		expect(dit('VAT_AMOUNT_DEVIATION')).toMatch(/s’écarte de la base/);
		expect(dit('VAT_DOCUMENT_NOT_CODED', { reason: 'received' })).toMatch(/taux forfaitaire/);
		expect(dit('CODE_NEUF', { a: 1 })).toBe('CODE_NEUF {"a":1}');
		// Le même code est un refus ailleurs : ici, le texte de l'avertissement.
		expect(dit('VAT_RATE_MISSING_AT_DATE')).toMatch(/le taux saisi est gardé/);
	});
});

it('chaque refus mène où l’on corrige', () => {
	expect(lieuDeCorrection('LEASE_TENANT_ARCHIVED')).toBe('contact');
	expect(lieuDeCorrection('LEASE_VAT_YEAR_NOT_SET')).toBe('vat');
	expect(lieuDeCorrection('VAT_CODE_REQUIRED')).toBe('invoice');
});
