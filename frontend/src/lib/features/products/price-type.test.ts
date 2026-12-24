/**
 * Story 85-4b (AC-12) — la constante des types de prix servis et la ligne de texte du type unique.
 *
 * ⚠️ **Ce test est écrit pour être RÉÉCRIT, jamais supprimé, par la story 8.3 de l'Epic 88
 * (88-3b)** : elle retourne `TYPES_DE_PRIX_SERVIS` à `['net', 'gross']` ; les assertions du
 * premier bloc changent alors de valeur, la clé du texte seul disparaît.
 */
import { describe, it, expect } from 'vitest';
import {
	LIBELLES_DES_TYPES,
	TEXTE_DU_TYPE_UNIQUE,
	TYPES_DE_PRIX_SERVIS,
	typeDePrixAEnvoyer,
	unSeulTypeServi,
	type TypeDePrix,
} from './price-type';

describe('TYPES_DE_PRIX_SERVIS (C-0-7, interface avec 88-3b)', () => {
	it('un seul type servi, `net`, jusqu’à la story 8.3 de l’Epic 88', () => {
		expect(TYPES_DE_PRIX_SERVIS).toEqual(['net']);
		expect(unSeulTypeServi()).toBe(true);
	});

	it('la ligne de texte du type unique porte la clé `products-price-type-net-only`', () => {
		expect(TEXTE_DU_TYPE_UNIQUE).toEqual({
			cle: 'products-price-type-net-only',
			repli: 'Prix saisis hors taxe (HT)',
		});
	});

	it('`net` part toujours tant qu’un seul type est servi, même pour un `gross` relu', () => {
		expect(typeDePrixAEnvoyer(null)).toBe('net');
		expect(typeDePrixAEnvoyer(undefined)).toBe('net');
		expect(typeDePrixAEnvoyer('net')).toBe('net');
		expect(typeDePrixAEnvoyer('gross')).toBe('net');
	});
});

describe('TypeDePrix et libellés', () => {
	it('les valeurs de l’API ; un libellé par type servi (`net` « HT »), `gross` attendu avec 8.3', () => {
		const tous: TypeDePrix[] = ['net', 'gross'];
		expect(tous).toContain(TYPES_DE_PRIX_SERVIS[0]);
		expect(Object.keys(LIBELLES_DES_TYPES)).toEqual([...TYPES_DE_PRIX_SERVIS]);
		expect(LIBELLES_DES_TYPES.net).toEqual({ cle: 'products-price-type-net', repli: 'HT' });
	});
});
