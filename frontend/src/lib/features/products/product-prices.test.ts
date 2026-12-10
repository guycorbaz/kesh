// Story 70-1b-1 (AC-2) — la règle du prix à une date.
import { describe, it, expect } from 'vitest';
import { entreeEnVigueur, prochainPrix } from './product-prices';
import type { ProductPriceEntry } from './products.types';

const e = (id: number, validFrom: string, unitPrice = '1.0000'): ProductPriceEntry => ({
	id,
	validFrom,
	unitPrice
});

describe('entreeEnVigueur', () => {
	it('la plus récente entrée dont la date est au plus celle demandée', () => {
		const l = [e(1, '2026-01-01'), e(2, '2026-06-01'), e(3, '2027-01-01')];
		expect(entreeEnVigueur(l, '2026-12-10')?.id).toBe(2);
	});
	it('une date égale à une entrée : cette entrée', () => {
		const l = [e(1, '2026-01-01'), e(2, '2026-06-01')];
		expect(entreeEnVigueur(l, '2026-06-01')?.id).toBe(2);
	});
	it('toutes futures : la plus ancienne', () => {
		const l = [e(2, '2027-06-01'), e(1, '2027-01-01')];
		expect(entreeEnVigueur(l, '2026-12-10')?.id).toBe(1);
	});
	it('liste vide : aucune', () => {
		expect(entreeEnVigueur([], '2026-12-10')).toBeNull();
	});
});

describe('prochainPrix', () => {
	it('le plus proche des prix futurs', () => {
		const l = [e(1, '2026-01-01'), e(3, '2027-06-01'), e(2, '2027-01-01')];
		expect(prochainPrix(l, '2026-12-10')?.id).toBe(2);
	});
	it('aucun prix futur : aucun', () => {
		expect(prochainPrix([e(1, '2026-01-01')], '2026-12-10')).toBeNull();
	});
	it('toutes futures : la plus ancienne est en vigueur, le prochain est la suivante', () => {
		const l = [e(1, '2027-01-01'), e(2, '2027-06-01')];
		expect(prochainPrix(l, '2026-12-10')?.id).toBe(2);
	});
});
