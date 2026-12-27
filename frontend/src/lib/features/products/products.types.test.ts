/**
 * Story 85-4b (AC-12, AC-17) — test de TYPE : le corps d'un article porte **toujours** `vatCodeId`
 * (`number | null`, non optionnel), sur le modèle de `defaultRevenueAccountId` — le `PUT` remplace
 * tout, une clé omise effacerait le code. `npm run check` (svelte-check) le vérifie ; vitest
 * l'exécute pour que le fichier compte comme une suite. Une directive par cas, sur la ligne qui
 * précède.
 */
import { describe, it, expect } from 'vitest';
import type { CreateProductRequest, UpdateProductRequest } from './products.types';

describe('Corps d’un article — `vatCodeId` jamais omis (85-4b, AC-12)', () => {
	it('refuse en type un corps sans `vatCodeId`', () => {
		// @ts-expect-error (a) une modification sans `vatCodeId`
		const a: UpdateProductRequest = { name: 'x', unitPrice: '1', vatRate: '8.10', defaultRevenueAccountId: null, priceType: 'net', version: 1 };
		// @ts-expect-error (b) une création sans `vatCodeId`
		const b: CreateProductRequest = { name: 'x', unitPrice: '1', vatRate: '8.10', defaultRevenueAccountId: null, priceType: 'net' };
		const c: UpdateProductRequest = { name: 'x', unitPrice: '1', vatRate: '8.10', defaultRevenueAccountId: null, vatCodeId: null, priceType: 'net', version: 1 };
		const d: CreateProductRequest = { name: 'x', unitPrice: '1', vatRate: '8.10', defaultRevenueAccountId: null, vatCodeId: 4, priceType: 'net' };
		expect([a, b, c, d]).toHaveLength(4);
	});
});
