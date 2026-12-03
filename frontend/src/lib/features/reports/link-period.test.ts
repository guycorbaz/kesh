// Story 56-1 (D3, AC-7) — la période d'un lien : fonction pure, et cache des exercices (60 s, relecture
// unique partagée après une résolution manquée, échec non mis en cache, utilisateur).
import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({
	user: { userId: '1', username: 'a', role: 'Admin' } as { userId: string; username: string; role: string } | null,
	listFiscalYears: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return m.user;
		},
	},
}));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: m.listFiscalYears }));

import {
	LINK_PERIOD_CACHE_MS,
	fiscalYearBoundsFor,
	fiscalYearsOnce,
	resetLinkPeriodCache,
	resolveLinkPeriod,
} from './link-period';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';

const fy = (id: number, startDate: string, endDate: string) => ({ id, name: `E${id}`, startDate, endDate }) as FiscalYearResponse;
// Exercice non calendaire (juillet à juin) et un exercice civil.
const FYS = [fy(1, '2024-07-01', '2025-06-30'), fy(2, '2025-07-01', '2026-06-30')];
const T0 = 1_000_000;

beforeEach(() => {
	resetLinkPeriodCache();
	m.user = { userId: '1', username: 'a', role: 'Admin' };
	m.listFiscalYears.mockReset();
	m.listFiscalYears.mockResolvedValue(FYS);
});

describe('fiscalYearBoundsFor (pure)', () => {
	it('{ fiscalYearId } : les bornes, `null` si inconnu', () => {
		expect(fiscalYearBoundsFor(FYS, { fiscalYearId: 2 })).toEqual({ from: '2025-07-01', to: '2026-06-30' });
		expect(fiscalYearBoundsFor(FYS, { fiscalYearId: 9 })).toBeNull();
	});
	it('{ date } : l’exercice qui la contient, bornes incluses ; `null` hors de tout exercice', () => {
		expect(fiscalYearBoundsFor(FYS, { date: '2025-06-30' })).toEqual({ from: '2024-07-01', to: '2025-06-30' });
		expect(fiscalYearBoundsFor(FYS, { date: '2025-07-01' })).toEqual({ from: '2025-07-01', to: '2026-06-30' });
		expect(fiscalYearBoundsFor(FYS, { date: '2027-01-01' })).toBeNull();
	});
	it('{ today } : l’exercice courant, sinon le plus récent ; `null` pour une liste vide', () => {
		expect(fiscalYearBoundsFor(FYS, { today: '2025-01-15' })?.from).toBe('2024-07-01');
		expect(fiscalYearBoundsFor(FYS, { today: '2030-01-01' })?.from).toBe('2025-07-01');
		expect(fiscalYearBoundsFor([], { today: '2025-01-15' })).toBeNull();
	});
});

describe('cache des exercices', () => {
	it('un appel pour deux lectures ; une relecture après 60 s', async () => {
		await fiscalYearsOnce(T0);
		await fiscalYearsOnce(T0 + 1000);
		expect(m.listFiscalYears).toHaveBeenCalledTimes(1);
		await fiscalYearsOnce(T0 + LINK_PERIOD_CACHE_MS);
		expect(m.listFiscalYears).toHaveBeenCalledTimes(2);
	});

	it('trois liens manquants simultanés : une seule relecture', async () => {
		await fiscalYearsOnce(T0);
		const r = await Promise.all([
			resolveLinkPeriod({ fiscalYearId: 3 }, '2025-01-01', T0),
			resolveLinkPeriod({ date: '2027-02-01' }, '2025-01-01', T0),
			resolveLinkPeriod({ fiscalYearId: 4 }, '2025-01-01', T0),
		]);
		expect(r).toEqual([null, null, null]);
		expect(m.listFiscalYears).toHaveBeenCalledTimes(2);
	});

	it('un exercice créé entre-temps est pris par la relecture', async () => {
		await fiscalYearsOnce(T0);
		m.listFiscalYears.mockResolvedValueOnce([...FYS, fy(3, '2026-07-01', '2027-06-30')]);
		expect(await resolveLinkPeriod({ fiscalYearId: 3 }, '2025-01-01', T0)).toEqual({ from: '2026-07-01', to: '2027-06-30' });
	});

	it('dans une liste relue, une date hors de tout exercice : texte, sans seconde relecture', async () => {
		await resolveLinkPeriod({ date: '2030-01-01' }, '2025-01-01', T0);
		expect(m.listFiscalYears).toHaveBeenCalledTimes(2);
		expect(await resolveLinkPeriod({ date: '2031-01-01' }, '2025-01-01', T0 + 10)).toBeNull();
		expect(m.listFiscalYears).toHaveBeenCalledTimes(2);
	});

	it('un échec n’est pas mis en cache : la lecture suivante relit', async () => {
		m.listFiscalYears.mockRejectedValueOnce(new Error('panne'));
		expect(await fiscalYearsOnce(T0)).toBeNull();
		expect(await fiscalYearsOnce(T0 + 1)).toEqual(FYS);
		expect(m.listFiscalYears).toHaveBeenCalledTimes(2);
	});

	it('un changement d’utilisateur relit la liste', async () => {
		await fiscalYearsOnce(T0);
		m.user = { userId: '2', username: 'b', role: 'Comptable' };
		await fiscalYearsOnce(T0 + 1);
		expect(m.listFiscalYears).toHaveBeenCalledTimes(2);
	});

	it('une réponse arrivée pour un autre utilisateur est ignorée', async () => {
		let resoudre!: (v: FiscalYearResponse[]) => void;
		m.listFiscalYears.mockImplementationOnce(() => new Promise((res) => (resoudre = res)));
		const p = resolveLinkPeriod({ fiscalYearId: 1 }, '2025-01-01', T0);
		m.user = { userId: '2', username: 'b', role: 'Comptable' };
		resoudre(FYS);
		expect(await p).toBeNull();
	});

	it('sans utilisateur : aucun cache, aucune requête', async () => {
		m.user = null;
		expect(await fiscalYearsOnce(T0)).toBeNull();
		expect(await resolveLinkPeriod({ today: true }, '2025-01-01', T0)).toBeNull();
		expect(m.listFiscalYears).not.toHaveBeenCalled();
	});
});
