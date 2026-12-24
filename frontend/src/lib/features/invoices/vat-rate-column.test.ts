/**
 * Story fix-2218 (#2218) — le miroir de la colonne TVA et le taux par défaut d'une ligne neuve.
 */
import { describe, expect, it } from 'vitest';
import { colonneTauxVisible, tauxParDefautDeLigneNeuve } from './vat-rate-column';

describe('colonneTauxVisible', () => {
	const nuls = ['0', '0.00'];
	const unPositif = ['0.00', '8.10'];
	const illisibles = ['', 'abc'];

	it('hors inscription, aucun taux positif : pas de colonne', () => {
		expect(colonneTauxVisible('not_registered', nuls)).toBe(false);
		expect(colonneTauxVisible('not_registered', [])).toBe(false);
		expect(colonneTauxVisible('not_registered', illisibles)).toBe(false);
	});

	it('hors inscription, un taux positif : la colonne revient (comparé en valeur)', () => {
		expect(colonneTauxVisible('not_registered', unPositif)).toBe(true);
		expect(colonneTauxVisible('not_registered', ['8.1'])).toBe(true);
		expect(colonneTauxVisible('not_registered', ['0.01'])).toBe(true);
	});

	it('inscrite, en attente ou illisible : la colonne reste, 0 % compris', () => {
		for (const etat of ['registered', 'pending', 'unknown'] as const) {
			expect(colonneTauxVisible(etat, nuls)).toBe(true);
			expect(colonneTauxVisible(etat, unPositif)).toBe(true);
			expect(colonneTauxVisible(etat, illisibles)).toBe(true);
		}
	});
});

describe('tauxParDefautDeLigneNeuve', () => {
	const liste2026 = ['8.10', '2.60', '3.80', '0.00'];

	it('hors inscription avec une option 0 : 0', () => {
		expect(tauxParDefautDeLigneNeuve(liste2026, 'not_registered')).toBe('0.00');
		expect(tauxParDefautDeLigneNeuve(['8.10', '0'], 'not_registered')).toBe('0');
	});

	it('hors inscription sans option 0 (désactivé, Q3) : 8.10 s’il est dans la liste', () => {
		expect(tauxParDefautDeLigneNeuve(['2.60', '8.10'], 'not_registered')).toBe('8.10');
	});

	it('inscrite : 8.10 s’il est dans la liste, même s’il n’est pas le premier (unification)', () => {
		expect(tauxParDefautDeLigneNeuve(liste2026, 'registered')).toBe('8.10');
		expect(tauxParDefautDeLigneNeuve(['2.60', '8.10', '0.00'], 'registered')).toBe('8.10');
	});

	it('en attente ou illisible : comme une société inscrite', () => {
		expect(tauxParDefautDeLigneNeuve(liste2026, 'pending')).toBe('8.10');
		expect(tauxParDefautDeLigneNeuve(liste2026, 'unknown')).toBe('8.10');
	});

	it('liste vide : 8.10', () => {
		expect(tauxParDefautDeLigneNeuve([], 'registered')).toBe('8.10');
		expect(tauxParDefautDeLigneNeuve([], 'not_registered')).toBe('8.10');
	});

	it('liste d’avant 2024 sans 8.10 : la première valeur', () => {
		const liste2023 = ['7.70', '2.50', '3.70'];
		expect(tauxParDefautDeLigneNeuve(liste2023, 'registered')).toBe('7.70');
		expect(tauxParDefautDeLigneNeuve(liste2023, 'not_registered')).toBe('7.70');
		expect(tauxParDefautDeLigneNeuve([...liste2023, '0.00'], 'not_registered')).toBe('0.00');
	});
});
