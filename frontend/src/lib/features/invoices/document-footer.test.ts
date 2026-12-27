/**
 * Story 85-4b (AC-7, C-4b-1) — le miroir frontal du pied, tenu par la **table de vecteurs
 * commune** de 85-3 (`crates/kesh-core/tests/fixtures/pied-vecteurs.json`, que `kesh-core` lit
 * aussi : `pied_tests.rs`). Cette story ne crée pas la table : elle la lit.
 *
 * Pour chaque vecteur : `net`, `par_taux` filtré aux taux strictement positifs (`vatByRate`),
 * `brut`, `arrondi`, `total` — égalité de **valeurs** (`Big.eq`), les répartitions `par_code`
 * n'étant pas calculées à l'écran. Garde anti-silence : au moins vingt vecteurs lus.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import Big from 'big.js';
import {
	REGLE_D_ARRONDI_PIECE_NEUVE,
	piedDesLignes,
	type ArrondiDuPied,
	type LigneDuPied,
} from './document-footer';
import type { VatRounding } from './invoices.types';

type Vecteur = {
	nom: string;
	regle: VatRounding;
	arrondi: { calcule: boolean } | { fige: string };
	lignes: { montant: string; taux: string; type_prix: 'net' | 'gross' }[];
	attendu: {
		net: string;
		par_taux: { taux: string; net: string; tva: string; brut: string }[];
		brut: string;
		arrondi: string;
		total: string;
	};
};

const ici = dirname(fileURLToPath(import.meta.url));
const CHEMIN = resolve(ici, '../../../../../crates/kesh-core/tests/fixtures/pied-vecteurs.json');

function lireVecteurs(): Vecteur[] {
	const brut = JSON.parse(readFileSync(CHEMIN, 'utf-8')) as { cas?: Vecteur[] };
	return brut.cas ?? [];
}

const VECTEURS = lireVecteurs();

const egal = (a: string, b: string) => new Big(a).eq(new Big(b));

describe('miroir du pied — table de vecteurs commune de 85-3 (AC-7)', () => {
	it('garde anti-silence : au moins vingt vecteurs lus', () => {
		expect(VECTEURS.length).toBeGreaterThanOrEqual(20);
	});

	it.each(VECTEURS.map((v) => [v.nom, v] as const))('%s', (_nom, v) => {
		const lignes: LigneDuPied[] = v.lignes.map((l) => ({ montant: l.montant, taux: l.taux, typePrix: l.type_prix }));
		const arrondi: ArrondiDuPied = 'fige' in v.arrondi ? { fige: v.arrondi.fige } : { calcule: v.arrondi.calcule };
		const r = piedDesLignes(lignes, v.regle, arrondi);
		if (v.lignes.some((l) => l.type_prix === 'gross')) {
			expect(r.ok).toBe(false);
			return;
		}
		if (!r.ok) throw new Error(`refus inattendu : ${r.refus}`);
		const p = r.pied;
		expect(egal(p.net, v.attendu.net), `net ${p.net} ≠ ${v.attendu.net}`).toBe(true);
		const positifs = v.attendu.par_taux.filter((t) => new Big(t.taux).gt(0));
		expect(p.vatByRate.map((t) => new Big(t.rate).toFixed(2))).toEqual(positifs.map((t) => new Big(t.taux).toFixed(2)));
		p.vatByRate.forEach((t, i) => {
			expect(egal(t.net, positifs[i].net), `net du taux ${t.rate}`).toBe(true);
			expect(egal(t.vat, positifs[i].tva), `TVA du taux ${t.rate} : ${t.vat} ≠ ${positifs[i].tva}`).toBe(true);
			expect(egal(t.gross, positifs[i].brut), `brut du taux ${t.rate}`).toBe(true);
		});
		expect(egal(p.gross, v.attendu.brut), `brut ${p.gross} ≠ ${v.attendu.brut}`).toBe(true);
		expect(egal(p.rounding, v.attendu.arrondi), `arrondi ${p.rounding} ≠ ${v.attendu.arrondi}`).toBe(true);
		expect(egal(p.total, v.attendu.total), `total ${p.total} ≠ ${v.attendu.total}`).toBe(true);
	});
});

describe('miroir du pied — règles propres à l’écran', () => {
	it('une pièce neuve prend `per_rate` (miroir de `VatRounding::POUR_UNE_PIECE_NEUVE`)', () => {
		expect(REGLE_D_ARRONDI_PIECE_NEUVE).toBe('per_rate');
	});

	it('une ligne `gross` rend le refus déclaré, sans calcul (8.3 non servie)', () => {
		const r = piedDesLignes(
			[
				{ montant: '100.0000', taux: '8.10', typePrix: 'net' },
				{ montant: '50.0000', taux: '8.10', typePrix: 'gross' },
			],
			'per_rate',
			{ calcule: true },
		);
		expect(r).toEqual({ ok: false, refus: 'TYPE_NON_SERVI' });
	});

	it('aucune ligne : pied nul, aucune TVA', () => {
		const r = piedDesLignes([], 'per_rate', { calcule: true });
		expect(r.ok && r.pied.vatByRate).toEqual([]);
		expect(r.ok && new Big(r.pied.total).eq(0)).toBe(true);
	});
});
