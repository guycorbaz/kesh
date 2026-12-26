/**
 * Story 80-4c (refs #223) — les fonctions pures des immeubles et des objets : page à l'écran, lecture
 * d'une surface ou d'un volume, contrôles, corps envoyés, place de chaque refus.
 */
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
	i18nLocale: () => 'fr-CH'
}));

import {
	buildingBody,
	buildingRefusalPlace,
	lireMesure,
	pageDe,
	unitBody,
	unitFormValues,
	validateBuildingForm,
	validateUnitForm,
	type UnitFormValues
} from './building-helpers';
import type { UnitResponse } from './buildings.types';

const suite = (n: number) => Array.from({ length: n }, (_, i) => i + 1);

describe('pageDe (AC-2, AC-4)', () => {
	it('sans ligne : une page vide, au début', () => {
		expect(pageDe([], 0)).toEqual({ items: [], offset: 0 });
		expect(pageDe([], 50)).toEqual({ items: [], offset: 0 });
	});

	it('50 lignes : une seule page', () => {
		expect(pageDe(suite(50), 0).items).toHaveLength(50);
		expect(pageDe(suite(50), 50)).toEqual({ items: suite(50), offset: 0 });
	});

	it('51 lignes : la seconde page porte la dernière', () => {
		expect(pageDe(suite(51), 0).items).toEqual(suite(50));
		expect(pageDe(suite(51), 50)).toEqual({ items: [51], offset: 50 });
	});

	it('un offset au-delà revient à la dernière page', () => {
		expect(pageDe(suite(51), 5000)).toEqual({ items: [51], offset: 50 });
	});
});

describe('lireMesure (AC-8)', () => {
	it.each([
		['82,5', '82.5'],
		['82.5', '82.5'],
		[' 1’250.75 ', '1250.75']
	])('« %s » se lit %s', (saisie, valeur) => {
		expect(lireMesure(saisie)).toEqual({ ok: true, value: valeur });
	});

	it('vide : null, une mesure est facultative', () => {
		expect(lireMesure('')).toEqual({ ok: true, value: null });
		expect(lireMesure('   ')).toEqual({ ok: true, value: null });
	});

	it.each(['0', '0.00', '-1', 'abc', '82.125', '82.1250', '1.250'])('« %s » est refusé', (saisie) => {
		expect(lireMesure(saisie)).toEqual({ ok: false });
	});
});

describe('contrôles de l’écran (AC-5, AC-8)', () => {
	const objet: UnitFormValues = { label: 'Garage', usage: 'annex', description: '', floorArea: '', volume: '' };

	it('nom et libellé vides sont refusés', () => {
		expect(validateBuildingForm({ name: '  ', address: '' })).toEqual({ name: 'required' });
		expect(validateBuildingForm({ name: 'Tilleuls', address: '' })).toEqual({});
		expect(validateUnitForm({ ...objet, label: ' ' })).toEqual({ label: 'required' });
		expect(validateUnitForm(objet)).toEqual({});
	});

	it('surface et volume illisibles sont refusés, chacun sous son champ', () => {
		expect(validateUnitForm({ ...objet, floorArea: '0', volume: 'abc' })).toEqual({
			floorArea: 'number',
			volume: 'number'
		});
	});
});

describe('corps envoyés', () => {
	it('les facultatifs vides partent à null, les textes rognés', () => {
		expect(buildingBody({ name: ' Tilleuls ', address: '  ' })).toEqual({ name: 'Tilleuls', address: null });
		expect(
			unitBody({ label: ' Garage 3 ', usage: 'annex', description: '', floorArea: ' ', volume: '' })
		).toEqual({ label: 'Garage 3', usage: 'annex', description: null, floorArea: null, volume: null });
	});

	it('les mesures partent en chaînes décimales', () => {
		expect(
			unitBody({ label: 'L', usage: 'dwelling', description: 'Cave', floorArea: '82,5', volume: '200' })
		).toMatchObject({ description: 'Cave', floorArea: '82.5', volume: '200' });
	});

	it('à la modification, surface et volume reprennent la valeur de l’API', () => {
		const u = { label: 'L', usage: 'commercial', description: null, floorArea: '1234.50', volume: null };
		expect(unitFormValues(u as UnitResponse)).toEqual({
			label: 'L',
			usage: 'commercial',
			description: '',
			floorArea: '1234.50',
			volume: ''
		});
		expect(unitFormValues(null)).toEqual({ label: '', usage: 'dwelling', description: '', floorArea: '', volume: '' });
	});
});

describe('place des refus (AC-8)', () => {
	it.each([
		['BUILDING_NAME_TAKEN', undefined, { kind: 'field', key: 'name' }],
		['BUILDING_UNIT_LABEL_TAKEN', undefined, { kind: 'field', key: 'label' }],
		['BUILDING_FIELD_INVALID', { field: 'address' }, { kind: 'field', key: 'address' }],
		['BUILDING_UNIT_FIELD_INVALID', { field: 'floorArea' }, { kind: 'field', key: 'floorArea' }],
		['OPTIMISTIC_LOCK_CONFLICT', undefined, { kind: 'conflict' }],
		['BUILDING_ARCHIVED', undefined, { kind: 'reread' }],
		['BUILDING_NOT_ARCHIVED', undefined, { kind: 'reread' }],
		['BUILDING_UNIT_ARCHIVED', undefined, { kind: 'reread' }],
		['BUILDING_UNIT_NOT_ARCHIVED', undefined, { kind: 'reread' }],
		['BUILDING_IN_USE', { unitCount: 1 }, { kind: 'dialog' }],
		['BUILDING_UNIT_IN_USE', { leaseId: 7 }, { kind: 'dialog' }],
		['NOT_FOUND', undefined, { kind: 'notFound' }],
		['INTERNAL', undefined, { kind: 'general' }]
	])('%s', (code, details, place) => {
		expect(buildingRefusalPlace(code, details)).toEqual(place);
	});

	it('un champ inconnu ou absent retombe sur le message général', () => {
		expect(buildingRefusalPlace('BUILDING_FIELD_INVALID', { field: 'autre' })).toEqual({ kind: 'general' });
		expect(buildingRefusalPlace('BUILDING_UNIT_FIELD_INVALID')).toEqual({ kind: 'general' });
	});
});
