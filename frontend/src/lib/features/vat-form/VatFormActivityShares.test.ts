// Story 86-5b (AC-9 (b), M16) — le bloc des parts des activités : les avertissements de la route
// des parts, au texte de 86-3 ; rien sans avertissement ; échec de lecture annoncé avec
// *Réessayer* ; aucun appel pour une année effective.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { vatActivityWarningText } from '$lib/features/vat-activities/vat-activities-labels';
import type { VatActivitySharesResponse } from '$lib/features/vat-activities/vat-activities.types';

const m = vi.hoisted(() => ({ getVatActivityShares: vi.fn() }));
vi.mock('$lib/features/vat-activities/vat-activities.api', () => ({ getVatActivityShares: m.getVatActivityShares }));

import VatFormActivityShares from './VatFormActivityShares.svelte';

function reponse(p: Partial<VatActivitySharesResponse> = {}): VatActivitySharesResponse {
	return {
		year: 2025,
		method: 'net_tax_rate',
		provisional: false,
		thresholdPct: '10.00',
		periodsBeforeLapse: 3,
		years: [],
		activities: [
			{ activityId: 9, activityNumber: '30000', label: 'Atelier', active: true, netRate: null, shares: [] },
			{ activityId: 7, activityNumber: '12345', label: 'Conseil', active: true, netRate: { rate: '6.20', method: 'net_tax_rate', ownRate: true }, shares: [] },
		],
		warnings: [
			{ code: 'VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD', activityId: 9, firstYear: 2023, lastYear: 2025, rateRequiredFrom: 2026 },
			{ code: 'VAT_NET_RATE_LAPSED', activityId: 7, firstYear: 2023, lastYear: 2025, lapsedFrom: 2026 },
		],
		...p,
	} as VatActivitySharesResponse;
}

beforeEach(() => m.getVatActivityShares.mockReset());

describe('VatFormActivityShares', () => {
	it('deux avertissements, un par ligne, au texte de 86-3 ; un seul appel pour l’année de la période', async () => {
		const r = reponse();
		m.getVatActivityShares.mockResolvedValue(r);
		render(VatFormActivityShares, { year: 2025, method: 'net_tax_rate' });
		const items = await screen.findAllByTestId('vat-form-activity-share-warning');
		expect(items).toHaveLength(2);
		expect(items[0].textContent?.trim()).toBe(vatActivityWarningText(r.warnings[0], r.activities[0], r, 'fr-CH'));
		expect(items[1].textContent?.trim()).toBe(vatActivityWarningText(r.warnings[1], r.activities[1], r, 'fr-CH'));
		expect(screen.getByTestId('vat-form-activity-shares').textContent).toContain('Parts des activités en 2025');
		expect(m.getVatActivityShares).toHaveBeenCalledTimes(1);
		expect(m.getVatActivityShares).toHaveBeenCalledWith(2025);
	});

	it('aucun avertissement : aucun bloc', async () => {
		m.getVatActivityShares.mockResolvedValue(reponse({ warnings: [] }));
		render(VatFormActivityShares, { year: 2025, method: 'net_tax_rate' });
		await waitFor(() => expect(m.getVatActivityShares).toHaveBeenCalled());
		await Promise.resolve();
		expect(screen.queryByTestId('vat-form-activity-shares')).toBeNull();
	});

	it('échec : le message, role alert, et *Réessayer* relit (M16)', async () => {
		m.getVatActivityShares.mockRejectedValueOnce(new Error('boom'));
		render(VatFormActivityShares, { year: 2025, method: 'net_tax_rate' });
		const bloc = await screen.findByTestId('vat-form-activity-shares');
		expect(bloc.getAttribute('role')).toBe('alert');
		expect(screen.getByTestId('vat-form-activity-shares-unavailable').textContent).toContain('n’ont pas pu être lues');
		m.getVatActivityShares.mockResolvedValue(reponse());
		await fireEvent.click(screen.getByTestId('vat-form-activity-shares-retry'));
		expect(await screen.findAllByTestId('vat-form-activity-share-warning')).toHaveLength(2);
	});

	it('année effective : aucun appel, aucun bloc (M16)', () => {
		render(VatFormActivityShares, { year: 2025, method: 'effective' });
		expect(m.getVatActivityShares).not.toHaveBeenCalled();
		expect(screen.queryByTestId('vat-form-activity-shares')).toBeNull();
	});
});
