/**
 * Story 115-4 (#1609) — la saisie d'une facture émise ailleurs : contrôles avant l'envoi (AC2), comparaison du pied
 * (AC3), phrases d'un écart refusé (AC7).
 */
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));

import { piedDesLignes } from './document-footer';
import {
	checkExternalEntry,
	comparedText,
	compareWithOriginal,
	emptyExternalEntry,
	externalRequest,
	mismatchText,
	mismatchTextWhileEntering,
	originalAmount,
	originalPdfError,
	proposalFromFileName,
	refusedField,
	rootOf,
	type ExternalEntry,
} from './external-invoice';
import type { VatRounding } from './invoices.types';

const complete = (over: Partial<ExternalEntry> = {}): ExternalEntry => ({
	...emptyExternalEntry(),
	number: 'EXT-1',
	totalInclVat: '32.76',
	vatTotal: '2.46',
	...over,
});

describe('la saisie de l’original (AC2)', () => {
	it.each([
		['number', { number: '  ' }, 'numéro'],
		['totalInclVat', { totalInclVat: '' }, 'total TVA comprise'],
		['totalInclVat', { totalInclVat: '1.250' }, 'ambigu'],
		['totalInclVat', { totalInclVat: 'abc' }, 'illisible'],
		['totalInclVat', { totalInclVat: '-5' }, 'illisible'],
		['vatTotal', { vatTotal: ' ' }, 'ou 0'],
		['vatTotal', { vatTotal: '2.4567' }, 'deux décimales au plus'],
		['vatTotal', { totalInclVat: '2.46', vatTotal: '32.76' }, 'dépasse « Total TVA comprise »'],
		['pdf', { pdfError: 'refusé' }, 'refusé'],
	])('%s %o : refusé', (field, over, text) => {
		const problem = checkExternalEntry(complete(over));
		expect(problem?.field).toBe(field);
		expect(problem?.message).toContain(text);
	});

	it('complète : rien à dire, et la demande normalisée', () => {
		const entry = complete({ number: ' EXT-1 ', totalInclVat: ' 1’250,5 ', vatTotal: '0', paymentReference: '  ' });
		expect(checkExternalEntry(entry)).toBeNull();
		expect(externalRequest(entry)).toEqual({
			number: 'EXT-1',
			totalInclVat: '1250.5',
			vatTotal: '0',
			vatRounding: 'per_rate',
		});
		expect(externalRequest({ ...entry, paymentReference: ' RF18 ' }).paymentReference).toBe('RF18');
	});

	it('une TVA égale au total passe : le serveur l’admet', () => {
		expect(checkExternalEntry(complete({ totalInclVat: '2.46', vatTotal: '2.46' }))).toBeNull();
	});

	it('un montant à zéros finaux est au centime', () => {
		expect(originalAmount('12.5000')).toBe('12.5000');
		expect(originalAmount('12.5010')).toBeNull();
	});
});

describe('le PDF choisi (AC2)', () => {
	it.each([
		['vide', new File([], 'a.pdf'), 'vide'],
		['autre chose', new File(['PK..%PDF-'], 'a.pdf', { type: 'application/pdf' }), 'pas un PDF'],
	])('%s : refusé', async (_nom, file, text) => {
		expect(await originalPdfError(file)).toContain(text);
	});

	it('trop grand : refusé', async () => {
		const file = new File(['%PDF-1.7'], 'a.pdf');
		Object.defineProperty(file, 'size', { value: 10 * 1024 * 1024 + 1 });
		expect(await originalPdfError(file)).toContain('10 Mio');
	});

	it('un PDF, quel que soit son nom : accepté', async () => {
		expect(await originalPdfError(new File(['%PDF-1.7\n…'], 'facture'))).toBeNull();
	});
});

describe('la comparaison du pied (AC3)', () => {
	const footer = (rule: VatRounding) => {
		const line = { montant: '10.10', taux: '8.10', typePrix: 'net' as const };
		const r = piedDesLignes([line, line, line], rule, { fige: '0' });
		if (!r.ok) throw new Error(r.refus);
		return r.pied;
	};
	const original = { totalInclVat: '32.76', vatTotal: '2.46' };

	it('ligne par ligne : aucune différence ; par taux : 0.01', () => {
		const perLine = compareWithOriginal(original, footer('per_line'));
		expect(comparedText(perLine.vat.difference, true)).toBe('0.00');
		expect(comparedText(perLine.total.difference, true)).toBe('0.00');
		const perRate = compareWithOriginal(original, footer('per_rate'));
		expect(comparedText(perRate.vat.kesh)).toBe('2.45');
		expect(comparedText(perRate.vat.difference, true)).toBe('+0.01');
		expect(comparedText(perRate.total.difference, true)).toBe('+0.01');
	});

	it('un montant manque, ou Kesh ne calcule pas : « — »', () => {
		const missing = compareWithOriginal({ totalInclVat: null, vatTotal: '2.46' }, footer('per_line'));
		expect(comparedText(missing.total.original)).toBe('—');
		expect(comparedText(missing.total.difference, true)).toBe('—');
		expect(comparedText(missing.vat.difference, true)).toBe('0.00');
		const noFooter = compareWithOriginal(original, null);
		expect(comparedText(noFooter.vat.kesh)).toBe('—');
		expect(comparedText(noFooter.total.difference)).toBe('—');
	});

	it('jamais arrondi : quatre décimales quand le centime ne suffit pas', () => {
		expect(comparedText('-0.0040', true)).toBe('-0.0040');
		expect(comparedText('1250.0000')).toBe('1’250.00');
	});
});

describe('un écart refusé (AC7)', () => {
	const details = { vatTotal: '2.46', computedVat: '2.55', totalInclVat: '32.76', computedTotal: '33.0000' };

	it('la phrase se compose depuis `details`', () => {
		expect(mismatchText('INVOICE_EXTERNAL_VAT_MISMATCH', details)).toBe(
			'La TVA de l’original est de 2.46, Kesh calcule 2.55.',
		);
		expect(mismatchTextWhileEntering('INVOICE_EXTERNAL_VAT_MISMATCH', details)).toBe(
			'La TVA de l’original est de 2.46, Kesh calcule 2.55. Vérifiez « Arrondi de la TVA », puis les codes TVA des lignes.',
		);
		expect(mismatchTextWhileEntering('INVOICE_EXTERNAL_TOTAL_MISMATCH', details)).toBe(
			'Le total de l’original est de 32.76, Kesh calcule 33.00. Vérifiez les montants de l’original, puis les lignes.',
		);
	});

	it('autre refus, ou montant absent : le message du serveur', () => {
		expect(mismatchText('VALIDATION_ERROR', details)).toBeNull();
		expect(mismatchText('INVOICE_EXTERNAL_VAT_MISMATCH', { vatTotal: '2.46' })).toBeNull();
		expect(mismatchText('INVOICE_EXTERNAL_TOTAL_MISMATCH', undefined)).toBeNull();
	});

	it.each([
		['INVOICE_EXTERNAL_NUMBER_TAKEN', 'number'],
		['INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE', 'number'],
		['INVOICE_EXTERNAL_VAT_MISMATCH', 'vatTotal'],
		['INVOICE_EXTERNAL_TOTAL_MISMATCH', 'totalInclVat'],
		['INVOICE_EXTERNAL_NUMBER_INVALID', 'number'],
		['VALIDATION_ERROR', null],
	])('%s vise %s', (code, field) => {
		expect(refusedField(code)).toBe(field);
	});
});

describe('proposalFromFileName', () => {
	const LONG = 'Lampe-de-bureau-en-laiton-avec-abat-jour-et-ampoule-incluse';
	// Mutations : devise ignorée ; montant à une décimale admis ; espaces admis ; seuil de six signes ou chiffre retiré ;
	// 64 dépassé ; NFC retirée ; chaque condition de la racine retirée.
	it.each([
		['RE-20250304002-Muster-Söhne-Lampe-249.90-CHF.pdf', 'RE-20250304002-Muster-Söhne-Lampe', '249.90'],
		['RE-20250304002-Muster-Söhne-249.90-CHF.PDF'.normalize('NFD'), 'RE-20250304002-Muster-Söhne', '249.90'],
		['RE-77-249.90-EUR.pdf', 'RE-77', ''],
		['RE-77-249.9-CHF.pdf', 'RE-77-249.9-CHF', ''],
		['2503417.pdf', '2503417', ''],
		['K4821736455091827.pdf', 'K4821736455091827', ''],
		['Facture-10.00-CHF.pdf', '', '10.00'],
		['RE-20250304002-249.90-CHF(1).pdf', 'RE-20250304002', '249.90'],
		['2503417 (2).pdf', '2503417', ''],
		['scan 12.pdf', '', ''],
		['facture 2503417.pdf', '', ''],
		['A-1234.pdf', '', ''],
		['facture.pdf', '', ''],
		[`${'1'.repeat(64)}.pdf`, '1'.repeat(64), ''],
		[`${'1'.repeat(65)}.pdf`, '', ''],
		[`RE-20250304002-${LONG}-249.90-CHF.pdf`, 'RE-20250304002', '249.90'],
		[`RE-20250304002-2-${LONG}-249.90-CHF.pdf`, 'RE-20250304002-2', '249.90'],
		// Un autre nom trop long : sa racine aussi. Sans racine, rien : année seule, séquence qui suit, suffixe, trop courte.
		[`RE-20250304002-${LONG}.pdf`, 'RE-20250304002', ''],
		[`RE-20250304002-bis-${LONG}.pdf`, '', ''],
		[`RE-2025-${LONG}.pdf`, '', ''],
		[`RE-20250304-${LONG}-118.pdf`, '', ''],
		[`RE-20250304002-${LONG}-118.pdf`, 'RE-20250304002', ''],
		[`A-118-${LONG}.pdf`, '', ''],
		[`${'1'.repeat(65)}-249.90-CHF.pdf`, '', '249.90'],
	])('%s', (name, number, totalInclVat) => {
		expect(proposalFromFileName(name)).toEqual({ number, totalInclVat });
	});
});

/** Story 115-6 : les cas communs avec `racine` (`matching.rs`), dont le test Rust lit le même fichier. */
describe('la racine d’un numéro, comme au rapprochement', () => {
	const file = '../crates/kesh-reconciliation/tests/fixtures/racines-de-numeros.json';
	const { cas } = JSON.parse(readFileSync(resolve(process.cwd(), file), 'utf-8')) as {
		cas: { nom: string; numero: string; racine: string | null }[];
	};

	it('garde anti-silence : le fichier est lu', () => {
		expect(cas.length).toBeGreaterThanOrEqual(25);
	});

	it.each(cas)('$nom : $numero', ({ numero, racine }) => {
		// Comme `proposalFromFileName`, qui compose les accents avant de chercher la racine.
		expect(rootOf(numero.normalize('NFC'))).toBe(racine ?? '');
	});
});
