/**
 * Story 86-2 (AC-1, AC-3, AC-4, AC-5, AC-8, AC-9) — client des activités TVA : URL, verbes,
 * corps et `version`.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const get = vi.fn();
const post = vi.fn();
const put = vi.fn();
const del = vi.fn();
vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: {
		get: (...a: unknown[]) => get(...a),
		post: (...a: unknown[]) => post(...a),
		put: (...a: unknown[]) => put(...a),
		delete: (...a: unknown[]) => del(...a),
	},
}));

import {
	confirmCodes,
	createVatActivity,
	deleteNetRate,
	deleteVatActivity,
	getCodeProposal,
	getVatActivity,
	getVatActivityShares,
	listNetRates,
	listVatActivities,
	putNetRate,
	updateVatActivity,
} from './vat-activities.api';

beforeEach(() => {
	for (const f of [get, post, put, del]) {
		f.mockReset();
		f.mockResolvedValue(undefined);
	}
});

describe('client des activités', () => {
	it('liste : toujours includeInactive=true', async () => {
		await listVatActivities();
		expect(get).toHaveBeenCalledWith('/api/v1/vat-activities?includeInactive=true');
	});

	it('lecture, création, modification, suppression', async () => {
		await getVatActivity(4);
		expect(get).toHaveBeenCalledWith('/api/v1/vat-activities/4');
		await createVatActivity({ activityNumber: '12345', label: 'Conseil' });
		expect(post).toHaveBeenCalledWith('/api/v1/vat-activities', { activityNumber: '12345', label: 'Conseil' });
		await updateVatActivity(4, { activityNumber: '12345', label: 'X', active: false, version: 3 });
		expect(put).toHaveBeenCalledWith('/api/v1/vat-activities/4', {
			activityNumber: '12345',
			label: 'X',
			active: false,
			version: 3,
		});
		await deleteVatActivity(4, 3);
		expect(del).toHaveBeenCalledWith('/api/v1/vat-activities/4', { version: 3 });
	});

	it('taux nets : liste, écriture par année, suppression avec version', async () => {
		await listNetRates(4);
		expect(get).toHaveBeenCalledWith('/api/v1/vat-activities/4/net-rates');
		const corps = {
			method: 'net_tax_rate' as const,
			rate: '7.8',
			ownRate: true,
			grantedOn: null,
			afcReference: null,
		};
		await putNetRate(4, 2026, corps);
		expect(put).toHaveBeenCalledWith('/api/v1/vat-activities/4/net-rates/2026', corps);
		await deleteNetRate(4, 2026, 2);
		expect(del).toHaveBeenCalledWith('/api/v1/vat-activities/4/net-rates/2026', { version: 2 });
	});

	it('proposition et confirmation des codes', async () => {
		await getCodeProposal(4);
		expect(get).toHaveBeenCalledWith('/api/v1/vat-activities/4/code-proposal');
		const corps = { codes: [] };
		await confirmCodes(4, corps);
		expect(post).toHaveBeenCalledWith('/api/v1/vat-activities/4/codes', corps);
	});

	it('Story 86-3 — les parts d’une année', async () => {
		await getVatActivityShares(2026);
		expect(get).toHaveBeenCalledWith('/api/v1/vat-activities/shares?year=2026');
	});
});
