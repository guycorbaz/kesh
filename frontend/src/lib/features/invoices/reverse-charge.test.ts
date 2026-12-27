/**
 * Story 85-6b2 (AC-1, AC-2, AC-7) — le miroir de la proposition de la case « autoliquidation par
 * le preneur », tenu par la **table de vecteurs commune** de 85-6b1
 * (`crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json`, que `kesh-core` lit aussi).
 * Cette story ne crée pas la table : elle la lit telle quelle.
 *
 * Gardes anti-silence : le test échoue si le fichier manque, si `territoireTvaUe` manque ou n'a
 * pas vingt-huit éléments, si un cas n'a pas la forme `{ nom, codes: [{ genre, chiffre, attribut }],
 * pays, numero, attendu }`, ou si moins de quinze cas sont lus (ceux d'AC-5 de 85-6b1).
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
	TERRITOIRE_TVA_DE_L_UE,
	codesDesLignes,
	lienRetourVisible,
	ligneDeFiche,
	noteProposeeVisible,
	proposerAutoliquidation,
	type CodeDAutoliquidation,
} from './reverse-charge';
import { codeDeFixture } from '$lib/features/vat-codes/jeu-suisse.test-helper';

type Cas = {
	nom: string;
	codes: CodeDAutoliquidation[];
	pays: string | null;
	numero: string | null;
	attendu: boolean;
};

const ici = dirname(fileURLToPath(import.meta.url));
const CHEMIN = resolve(ici, '../../../../../crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json');

/** Le nombre de cas écrits par 85-6b1 (AC-5) : jamais moins. */
const CAS_MINIMUM = 15;

function chaineOuNull(v: unknown): boolean {
	return v === null || typeof v === 'string';
}

function estUnCas(c: unknown): c is Cas {
	if (!c || typeof c !== 'object') return false;
	const o = c as Record<string, unknown>;
	return (
		typeof o.nom === 'string' &&
		o.nom !== '' &&
		Array.isArray(o.codes) &&
		o.codes.every(
			(x) =>
				x !== null &&
				typeof x === 'object' &&
				typeof (x as Record<string, unknown>).genre === 'string' &&
				((x as Record<string, unknown>).chiffre === null ||
					typeof (x as Record<string, unknown>).chiffre === 'number') &&
				typeof (x as Record<string, unknown>).attribut === 'boolean',
		) &&
		chaineOuNull(o.pays) &&
		chaineOuNull(o.numero) &&
		typeof o.attendu === 'boolean'
	);
}

// La lecture échoue fort (fichier absent : exception au chargement du module de test).
const TABLE = JSON.parse(readFileSync(CHEMIN, 'utf-8')) as { territoireTvaUe?: unknown; cas?: unknown };

describe('vecteurs communs de l’autoliquidation (AC-1, AC-7, M9)', () => {
	it('`territoireTvaUe` : vingt-huit codes, Monaco compris, égaux au miroir', () => {
		expect(Array.isArray(TABLE.territoireTvaUe)).toBe(true);
		const liste = TABLE.territoireTvaUe as string[];
		expect(liste).toHaveLength(28);
		expect(liste).toContain('MC');
		expect([...TERRITOIRE_TVA_DE_L_UE].sort()).toEqual([...liste].sort());
	});

	it('chaque cas a la forme du contrat, et au moins quinze sont lus', () => {
		expect(Array.isArray(TABLE.cas)).toBe(true);
		const cas = TABLE.cas as unknown[];
		expect(cas.length).toBeGreaterThanOrEqual(CAS_MINIMUM);
		for (const c of cas) expect(estUnCas(c), JSON.stringify(c)).toBe(true);
		const noms = cas.map((c) => (c as Cas).nom);
		expect(new Set(noms).size).toBe(noms.length);
		// Les cas de Monaco, avec et sans numéro, sont là.
		expect(noms).toContain('code_dedie_monaco_avec_numero');
		expect(noms).toContain('code_dedie_monaco_sans_numero');
	});

	for (const c of (Array.isArray(TABLE.cas) ? TABLE.cas : []) as Cas[]) {
		it(`cas « ${c.nom} »`, () => {
			expect(proposerAutoliquidation(c.codes, c.pays, c.numero), c.nom).toBe(c.attendu);
		});
	}
});

describe('codesDesLignes (AC-1, validation P3 L1)', () => {
	const A = codeDeFixture({ id: 1, code: 'A', kind: 'sale', formBox: 221, reverseCharge: true });
	const B = codeDeFixture({ id: 2, code: 'B', kind: 'sale', formBox: 220 });
	const SANS = { ...codeDeFixture({ id: 3, code: 'C' }) } as Record<string, unknown>;
	delete SANS.reverseCharge;

	it('lit genre, chiffre et attribut (`?? false`) dans la liste', () => {
		expect(codesDesLignes([1, 2, 3], [A, B, SANS as never])).toEqual([
			{ genre: 'sale', chiffre: 221, attribut: true },
			{ genre: 'sale', chiffre: 220, attribut: false },
			{ genre: 'sale', chiffre: null, attribut: false },
		]);
		expect(codesDesLignes([], [])).toEqual([]);
	});

	it('un identifiant absent de la liste : non résolu (`null`), jamais « sans attribut »', () => {
		expect(codesDesLignes([1, 99], [A, B])).toBeNull();
	});
});

describe('note et lien de la case (AC-1, M17, M19)', () => {
	it('note seulement si la case suit une proposition positive', () => {
		expect(noteProposeeVisible(null, true)).toBe(true);
		expect(noteProposeeVisible(null, false)).toBe(false);
		expect(noteProposeeVisible(true, true)).toBe(false);
		expect(noteProposeeVisible(false, true)).toBe(false);
	});

	it('lien seulement si le choix s’écarte de la proposition', () => {
		expect(lienRetourVisible(null, true)).toBe(false);
		expect(lienRetourVisible(null, false)).toBe(false);
		expect(lienRetourVisible(true, true)).toBe(false);
		expect(lienRetourVisible(false, false)).toBe(false);
		expect(lienRetourVisible(false, true)).toBe(true);
		expect(lienRetourVisible(true, false)).toBe(true);
	});
});

describe('ligne de la fiche (AC-2, M18)', () => {
	it('facture validée : « oui » si la case figée est cochée, rien sinon (NULL compris)', () => {
		expect(ligneDeFiche({ status: 'validated', reverseCharge: true })).toBe('yes');
		expect(ligneDeFiche({ status: 'validated', reverseCharge: false })).toBeNull();
		expect(ligneDeFiche({ status: 'paid', reverseCharge: null })).toBeNull();
		expect(ligneDeFiche({ status: 'cancelled' })).toBeNull();
	});

	it('brouillon : choix vrai « oui » ; sans choix, « oui (proposée) » seulement si la proposition est vraie', () => {
		expect(ligneDeFiche({ status: 'draft', reverseCharge: true })).toBe('yes');
		expect(ligneDeFiche({ status: 'draft', reverseCharge: null, reverseChargeProposed: true })).toBe('yes-proposed');
		expect(ligneDeFiche({ status: 'draft', reverseCharge: null, reverseChargeProposed: false })).toBeNull();
		// Réponse qui ne calcule pas la proposition (dévalidation) : aucune ligne.
		expect(ligneDeFiche({ status: 'draft', reverseCharge: null })).toBeNull();
	});

	it('brouillon à choix `false` : « non » seulement si une proposition positive a été écartée', () => {
		expect(ligneDeFiche({ status: 'draft', reverseCharge: false, reverseChargeProposed: true })).toBe('no');
		// Brouillon dévalidé sans proposition : aucune ligne.
		expect(ligneDeFiche({ status: 'draft', reverseCharge: false, reverseChargeProposed: false })).toBeNull();
		expect(ligneDeFiche({ status: 'draft', reverseCharge: false })).toBeNull();
	});
});
