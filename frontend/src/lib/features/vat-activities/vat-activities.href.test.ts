/** Story 86-2 (AC-18, C-2-14) — l'adresse de la section des activités. */
import { describe, it, expect } from 'vitest';
import { VAT_ACTIVITIES_HREF, vatActivitiesHref } from './vat-activities.href';

describe('adresse des activités', () => {
	it('constante', () => {
		expect(VAT_ACTIVITIES_HREF).toBe('/settings/vat#vat-activities');
	});
	it('avec activité et année : la requête avant l’ancre', () => {
		expect(vatActivitiesHref(7, 2026)).toBe('/settings/vat?activity=7&year=2026#vat-activities');
	});
	it('sans paramètre (ou un seul) : la constante', () => {
		expect(vatActivitiesHref()).toBe(VAT_ACTIVITIES_HREF);
		expect(vatActivitiesHref(7)).toBe(VAT_ACTIVITIES_HREF);
	});
});
