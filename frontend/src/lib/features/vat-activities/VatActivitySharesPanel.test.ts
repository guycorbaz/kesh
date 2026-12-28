/**
 * Story 86-3 (AC-12) — le panneau des parts des activités : année par défaut, tableau par année
 * (trois ou quatre colonnes, « en cours, non comptée »), lignes de pied, parts et taux à la
 * française, avertissements annuels, phrases hors TDFN et au taux forfaitaire, erreur et
 * *Réessayer*. Le panneau affiche la réponse, il ne recalcule rien.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

const { api } = vi.hoisted(() => ({ api: { getVatActivityShares: vi.fn() } }));
vi.mock('./vat-activities.api', () => api);
vi.mock('$lib/shared/utils/local-date', () => ({ todayLocal: () => '2026-06-15' }));

import VatActivitySharesPanel from './VatActivitySharesPanel.svelte';
import type { VatActivitySharesResponse } from './vat-activities.types';
import type { VatYear } from '$lib/features/vat-settings/vat-settings.types';

const annee = (year: number, method: VatYear['method']) =>
	({ year, method, periodicity: 'half_yearly', consideration: 'agreed' }) as unknown as VatYear;

const ANNEES = [annee(2025, 'net_tax_rate'), annee(2026, 'net_tax_rate'), annee(2022, 'effective')];

function an(year: number, counted: boolean, provisional: boolean) {
	return {
		year,
		method: 'net_tax_rate' as const,
		provisional,
		counted,
		activitiesTurnover: '100.00',
		exemptTurnover: '5.00',
		unallocatedExemptTurnover: '5.00',
		notificationProcedureTurnover: '0.00',
		total: '105.00',
	};
}

function reponse(over: Partial<VatActivitySharesResponse> = {}): VatActivitySharesResponse {
	return {
		year: 2026,
		method: 'net_tax_rate',
		provisional: true,
		thresholdPct: '10.00',
		periodsBeforeLapse: 3,
		years: [an(2023, true, false), an(2024, true, false), an(2025, true, false), an(2026, false, true)],
		activities: [
			{
				activityId: 8,
				activityNumber: '22222',
				label: 'Formation',
				active: false,
				netRate: { rate: '6.20', method: 'net_tax_rate', ownRate: false },
				shares: [
					{ year: 2023, turnover: '11.00', sharePct: '10.48' },
					{ year: 2024, turnover: '11.00', sharePct: '10.48' },
					{ year: 2025, turnover: '1234.50', sharePct: '10.48' },
					{ year: 2026, turnover: '0.00', sharePct: null },
				],
			},
		],
		warnings: [
			{
				code: 'VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD',
				activityId: 8,
				firstYear: 2023,
				lastYear: 2025,
				rateRequiredFrom: 2026,
			},
		],
		...over,
	};
}

beforeEach(() => {
	api.getVatActivityShares.mockReset();
});
afterEach(() => cleanup());

describe('VatActivitySharesPanel', () => {
	it('année du jour par défaut ; quatre colonnes, l’année en cours non comptée ; pied ; avertissement', async () => {
		api.getVatActivityShares.mockResolvedValue(reponse());
		render(VatActivitySharesPanel, { years: ANNEES });
		await waitFor(() => expect(screen.getByTestId('vat-activity-shares-table')).toBeTruthy());
		expect(api.getVatActivityShares).toHaveBeenCalledWith(2026);
		expect(screen.getByTestId('vat-activity-shares-provisional')).toBeTruthy();
		for (const y of [2023, 2024, 2025, 2026]) {
			expect(screen.getByTestId(`vat-activity-shares-year-${y}`).textContent).toContain(String(y));
		}
		expect(screen.getByTestId('vat-activity-shares-year-2026').textContent).toContain('en cours, non comptée');
		expect(screen.getByTestId('vat-activity-shares-year-2025').textContent).not.toContain('non comptée');
		const ligne = screen.getByTestId('vat-activity-shares-row-8').textContent ?? '';
		expect(ligne).toContain('22222');
		expect(ligne).toContain('inactive');
		expect(ligne).toContain('6,2 %');
		expect(ligne).toContain('autre activité');
		expect(ligne).toContain('10,48 %');
		expect(ligne).toContain('1’234.50');
		expect(ligne).toContain('—');
		expect(ligne).not.toContain(String.fromCharCode(0xa0));
		expect(screen.getByTestId('vat-activity-shares-unallocated').textContent).toContain('5.00');
		expect(screen.getByTestId('vat-activity-shares-total').textContent).toContain('105.00');
		const w = screen.getByTestId('vat-activity-shares-warning-8').textContent ?? '';
		expect(w).toContain('L’activité 22222 Formation a dépassé 10 %');
		expect(w).toContain('dès le 1.1.2026');
		expect(screen.getByTestId('vat-activity-shares-info')).toBeTruthy();
	});

	it('année en effective : la phrase, aucun tableau', async () => {
		api.getVatActivityShares.mockResolvedValue(
			reponse({ method: 'effective', activities: [], warnings: [], provisional: false })
		);
		render(VatActivitySharesPanel, { years: ANNEES });
		await waitFor(() => expect(screen.getByTestId('vat-activity-shares-not-served')).toBeTruthy());
		expect(screen.queryByTestId('vat-activity-shares-table')).toBeNull();
	});

	it('au taux forfaitaire : le tableau et la phrase des avertissements réservés à la TDFN', async () => {
		api.getVatActivityShares.mockResolvedValue(reponse({ method: 'flat_rate', warnings: [] }));
		render(VatActivitySharesPanel, { years: ANNEES });
		await waitFor(() => expect(screen.getByTestId('vat-activity-shares-table')).toBeTruthy());
		expect(screen.getByTestId('vat-activity-shares-flat-rate').textContent).not.toMatch(/\d+\s?%/);
		expect(screen.queryByTestId('vat-activity-shares-warnings')).toBeNull();
	});

	it('le changement d’année relit la route', async () => {
		api.getVatActivityShares.mockResolvedValue(reponse());
		render(VatActivitySharesPanel, { years: ANNEES });
		await waitFor(() => expect(api.getVatActivityShares).toHaveBeenCalledWith(2026));
		const select = screen.getByTestId('vat-activity-shares-year') as HTMLSelectElement;
		const option = [...select.options].find((o) => o.textContent === '2025');
		select.value = option?.value ?? '';
		await fireEvent.change(select);
		await waitFor(() => expect(api.getVatActivityShares).toHaveBeenCalledWith(2025));
	});

	it('erreur de chargement : message et Réessayer', async () => {
		api.getVatActivityShares.mockRejectedValueOnce(new Error('panne'));
		render(VatActivitySharesPanel, { years: ANNEES });
		await waitFor(() => expect(screen.getByTestId('vat-activity-shares-error')).toBeTruthy());
		api.getVatActivityShares.mockResolvedValue(reponse());
		await fireEvent.click(screen.getByText('Réessayer'));
		await waitFor(() => expect(screen.getByTestId('vat-activity-shares-table')).toBeTruthy());
	});
});
