/**
 * Story 85-7b (AC-10, AC-19) — le miroir de `purchase_invoice_totals` et des parts de ligne, lu sur
 * la **table de vecteurs commune** de 85-7a (`crates/kesh-core/tests/fixtures/achat-vecteurs.json`,
 * que `kesh-core` lit aussi : `achat_vecteurs.rs`). Cette story ne crée pas la table : elle la lit.
 *
 * Pour chaque vecteur, chaque ligne est **traduite en ligne d'écran** (`SupplierFormLine` et le code
 * qu'elle porte), puis passée au même chemin que le formulaire (`ligneDuMiroir`, `totauxAchat`) :
 * net, TVA, brut, `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` par ligne, et les Σ.
 *
 * Garde anti-silence : au moins dix vecteurs, les trois formes de ligne et les deux conventions —
 * un fichier vide, absent ou appauvri rougit.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import Big from 'big.js';
import { codeDeFixture } from '$lib/features/vat-codes/jeu-suisse.test-helper';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import { emptyFormLine, ligneDuMiroir, type SupplierFormLine } from './supplier-invoice-form';
import { montantsDeLigneAchat, totauxAchat, type FormeAchat } from './purchase-totals';

type LigneVecteur = {
	form: FormeAchat;
	lineTotal: string;
	vatRate: string;
	vatAmount?: string;
	codeRate: string;
	deductiblePct: string;
	expected: Record<'net' | 'vat' | 'gross' | 'deductibleVat' | 'nonDeductibleVat' | 'acquisitionTax', string>;
};
type Vecteur = {
	name: string;
	pricesIncludeVat: boolean;
	lines: LigneVecteur[];
	totals: Record<'net' | 'vat' | 'gross', string>;
};

const ici = dirname(fileURLToPath(import.meta.url));
const CHEMIN = resolve(ici, '../../../../../crates/kesh-core/tests/fixtures/achat-vecteurs.json');

function lireVecteurs(): Vecteur[] {
	const brut = JSON.parse(readFileSync(CHEMIN, 'utf-8')) as { vectors?: Vecteur[] };
	return brut.vectors ?? [];
}

/** Une ligne du vecteur, telle que l'écran la tient, et le code qu'elle porte. */
function ligneDEcran(l: LigneVecteur, i: number): { ligne: SupplierFormLine; code: VatCodeResponse } {
	const code = codeDeFixture({
		id: 100 + i,
		code: `V${i}`,
		kind: l.form === 'acquisition' ? 'acquisition' : 'purchase',
		rateCategory: new Big(l.codeRate).eq(0) ? null : 'normal',
		deductiblePct: l.deductiblePct,
		atDate: { date: '2026-06-15', rate: new Big(l.codeRate).eq(0) ? null : l.codeRate, formBox: 400 },
	});
	const ligne: SupplierFormLine = {
		...emptyFormLine(l.form === 'vat_only' ? 'vat_only' : 'ordinary'),
		description: `Ligne ${i + 1}`,
		quantity: '1',
		unitPrice: l.lineTotal,
		vatRate: l.vatRate,
		expenseAccountId: 40,
		vatCodeId: code.id,
		vatAmountInput: l.vatAmount ?? '',
		declaredBaseInput: l.form === 'vat_only' ? '1000.00' : '',
	};
	return { ligne, code };
}

const eq = (a: string, b: string) => new Big(a).eq(new Big(b));

describe('purchase-totals — table de vecteurs commune (85-7a AC-15)', () => {
	const vecteurs = lireVecteurs();

	it('garde anti-silence : ≥ 10 vecteurs, trois formes de ligne, deux conventions', () => {
		expect(vecteurs.length).toBeGreaterThanOrEqual(10);
		const formes = new Set(vecteurs.flatMap((v) => v.lines.map((l) => l.form)));
		expect([...formes].sort()).toEqual(['acquisition', 'ordinary', 'vat_only']);
		expect(new Set(vecteurs.map((v) => v.pricesIncludeVat))).toEqual(new Set([true, false]));
	});

	for (const v of lireVecteurs()) {
		it(`vecteur « ${v.name} »`, () => {
			const ecran = v.lines.map(ligneDEcran);
			const codes = ecran.map((e) => e.code);
			const lignes = ecran.map((e) => ligneDuMiroir(e.ligne, codes));
			const t = totauxAchat(v.pricesIncludeVat, lignes);
			v.lines.forEach((l, i) => {
				const m = t.lignes[i];
				for (const [champ, attendu] of [
					['net', l.expected.net],
					['vat', l.expected.vat],
					['gross', l.expected.gross],
					['deductibleVat', l.expected.deductibleVat],
					['nonDeductibleVat', l.expected.nonDeductibleVat],
					['acquisitionTax', l.expected.acquisitionTax],
				] as const) {
					expect(eq(m[champ], attendu), `${v.name}, ligne ${i + 1}, ${champ} : ${m[champ]} ≠ ${attendu}`).toBe(true);
				}
			});
			expect(eq(t.net, v.totals.net)).toBe(true);
			expect(eq(t.vat, v.totals.vat)).toBe(true);
			expect(eq(t.gross, v.totals.gross)).toBe(true);
		});
	}
});

describe('purchase-totals — règles hors table', () => {
	it('TVA facturée : absente = attendue, « 0 » = TVA nulle (jamais l’absence)', () => {
		const base = { form: 'ordinary' as const, lineTotal: '100', vatRate: '8.1', codeRate: '8.1', deductiblePct: '100' };
		expect(montantsDeLigneAchat(false, { ...base, vatAmount: null }).vat).toBe('8.10');
		const nulle = montantsDeLigneAchat(false, { ...base, vatAmount: '0' });
		expect(eq(nulle.vat, '0')).toBe(true);
		expect(eq(nulle.gross, '100')).toBe(true);
		expect(eq(nulle.deductibleVat, '0')).toBe(true);
		// En TTC, le 0 saisi : net = brut.
		const ttc = montantsDeLigneAchat(true, { ...base, lineTotal: '108.10', vatAmount: '0' });
		expect(eq(ttc.net, '108.10')).toBe(true);
	});

	it('la TVA se somme par ligne, jamais regroupée par taux', () => {
		const l = { form: 'ordinary' as const, lineTotal: '0.05', vatRate: '8.1', codeRate: '8.1', deductiblePct: '100' };
		// 0.05 × 8,1 % = 0.00405 → 0.00 par ligne ; regroupé (0.10 × 8,1 %) donnerait 0.01.
		const t = totauxAchat(false, [l, l]);
		expect(eq(t.vat, '0')).toBe(true);
	});

	it('ligne sans code : la TVA retenue est déductible en entier, aucun impôt sur les acquisitions', () => {
		const m = montantsDeLigneAchat(false, { form: 'ordinary', lineTotal: '100', vatRate: '8.1', codeRate: null, deductiblePct: null });
		expect(m.deductibleVat).toBe('8.10');
		expect(eq(m.nonDeductibleVat, '0')).toBe(true);
	});

	it('ligne d’écran : une saisie illisible (prix vide) ne compte pas ; la forme d’acquisition se lit au genre du code', () => {
		const codes = [
			codeDeFixture({ id: 1, code: 'ACQ', kind: 'acquisition', rateCategory: 'normal', atDate: { date: '2026-06-15', rate: '8.10', formBox: 383 } }),
		];
		const vide = { ...emptyFormLine('ordinary'), expenseAccountId: 40 };
		expect(ligneDuMiroir(vide, codes)).toBeNull();
		const acq = ligneDuMiroir({ ...vide, unitPrice: '1000', vatCodeId: 1, vatRate: '8.10', vatAmountInput: '5' }, codes);
		expect(acq?.form).toBe('acquisition');
		// Une TVA saisie avant le changement de code ne compte pas sur une acquisition (AC-6).
		expect(acq?.vatAmount ?? null).toBeNull();
		expect(acq?.vatRate).toBe('0');
	});
});
