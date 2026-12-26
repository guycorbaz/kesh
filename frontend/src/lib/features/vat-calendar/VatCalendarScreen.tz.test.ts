// Story 87-4 (T-30, M-16, moitié « année ») — sans `?year=`, l'écran lit l'année du jour **à
// Zurich**, non celle du poste. Le fichier impose `TZ=UTC` en tête, avant tout usage de `Date`
// (pool `forks` de Vitest 4, que `vite.config.ts` ne change pas : Node relit `TZ` à l'affectation)
// et vérifie sa propre condition : à 2027-12-31 23:30 UTC, le poste est encore en 2027 alors que
// Zurich est déjà au 1er janvier 2028 — sans quoi le test passerait à vide.
process.env.TZ = 'UTC';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import { arriverSur } from '$lib/features/vat-form/vat-form-page.test-helper.svelte';
import { echeancier } from './vat-calendar.test-helper';

const m = vi.hoisted(() => ({ fetchVatCalendar: vi.fn(), getVatSettings: vi.fn() }));

vi.mock('$app/state', async () => {
	const h = await import('$lib/features/vat-form/vat-form-page.test-helper.svelte');
	return { page: h.pageState };
});
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: m.getVatSettings }));
vi.mock('./vat-calendar.api', () => ({ fetchVatCalendar: m.fetchVatCalendar }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatCalendarScreen from './VatCalendarScreen.svelte';

afterEach(() => {
	vi.useRealTimers();
});

describe('VatCalendarScreen — année par défaut sous TZ=UTC', () => {
	it('sans ?year=, l’année de Zurich (2028), et la date servie', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(new Date('2027-12-31T23:30:00Z'));
		// La condition du test : le poste est encore en 2027.
		expect(new Date().getFullYear()).toBe(2027);
		m.getVatSettings.mockResolvedValue({ registrations: [], years: [] });
		m.fetchVatCalendar.mockResolvedValue(echeancier({ year: 2028, today: '2028-03-02' }));
		arriverSur('http://localhost/vat/calendar');
		render(VatCalendarScreen, { isAdmin: false });
		expect((await screen.findByTestId('vat-calendar-today')).textContent).toContain('02.03.2028');
		expect(m.fetchVatCalendar).toHaveBeenCalledWith(2028);
	});
});
