/**
 * Story 85-4b (AC-12) — le taux que le code impose à l'article, et `vatCodeId` envoyé quand le
 * champ n'est pas rendu (valeur enregistrée, jamais `null` par défaut).
 */
import { describe, it, expect } from 'vitest';
import { tauxDuCodeDeLArticle, vatCodeIdAEnvoyer } from './product-vat-code';
import { aLaDate, codeDeFixture, jeuSuisse, par } from '$lib/features/vat-codes/jeu-suisse.test-helper';

const JEU = aLaDate(jeuSuisse(), '2026-06-15');

describe('tauxDuCodeDeLArticle', () => {
	it('sans code : le champ libre', () => {
		expect(tauxDuCodeDeLArticle(null, JEU)).toEqual({ etat: 'libre' });
	});

	it('code à catégorie : le taux du code au jour, en lecture', () => {
		expect(tauxDuCodeDeLArticle(par(JEU, 'TVA').id, JEU)).toEqual({ etat: 'du-code', taux: '8.10' });
		expect(tauxDuCodeDeLArticle(par(JEU, 'TVARED').id, JEU)).toEqual({ etat: 'du-code', taux: '2.60' });
	});

	it('code sans catégorie (exportation) : 0', () => {
		expect(tauxDuCodeDeLArticle(par(JEU, 'EXPORT').id, JEU)).toEqual({ etat: 'du-code', taux: '0.00' });
	});

	it('catégorie sans taux ce jour : saisissable (85-4a AC-1 (b))', () => {
		const sansTaux = codeDeFixture({
			id: 500,
			code: 'NEUF',
			rateCategory: 'nouvelle',
			atDate: { date: '2026-06-15', rate: null, formBox: null },
		});
		expect(tauxDuCodeDeLArticle(500, [...JEU, sansTaux])).toEqual({ etat: 'sans-taux' });
	});

	it('code absent de la liste, ou liste sans date : inconnu', () => {
		expect(tauxDuCodeDeLArticle(999, JEU)).toEqual({ etat: 'inconnu' });
		expect(tauxDuCodeDeLArticle(par(JEU, 'TVA').id, jeuSuisse())).toEqual({ etat: 'inconnu' });
	});
});

describe('vatCodeIdAEnvoyer (AC-12)', () => {
	it('champ rendu : la valeur du champ, `null` compris', () => {
		expect(vatCodeIdAEnvoyer(true, 4, 7)).toBe(4);
		expect(vatCodeIdAEnvoyer(true, null, 7)).toBeNull();
	});

	it('champ non rendu : la valeur enregistrée de l’article, jamais `null` par défaut', () => {
		expect(vatCodeIdAEnvoyer(false, null, 7)).toBe(7);
		expect(vatCodeIdAEnvoyer(false, 4, 7)).toBe(7);
		expect(vatCodeIdAEnvoyer(false, null, null)).toBeNull();
	});
});
