// Story tva1-3 (AC-10, AC-11) — le client API : chemins, `dryRun` en paramètre de
// requête, corps transmis tels quels.

import { describe, it, expect, vi, beforeEach } from 'vitest';

const { client } = vi.hoisted(() => ({
	client: { get: vi.fn(), post: vi.fn(), put: vi.fn(), delete: vi.fn() },
}));
vi.mock('$lib/shared/utils/api-client', () => ({ apiClient: client }));

import {
	createRegistration,
	deleteRegistration,
	deleteYear,
	getVatSettings,
	getVatStatus,
	putYear,
	updateRegistration,
} from './vat-settings.api';

beforeEach(() => {
	for (const f of Object.values(client)) f.mockReset().mockResolvedValue({ warnings: [] });
});

describe('vat-settings.api', () => {
	it('lectures', async () => {
		await getVatSettings();
		expect(client.get).toHaveBeenCalledWith('/api/v1/vat-settings');
		await getVatStatus();
		expect(client.get).toHaveBeenLastCalledWith('/api/v1/vat-settings/status');
		await getVatStatus('2031-03-01');
		expect(client.get).toHaveBeenLastCalledWith('/api/v1/vat-settings/status?date=2031-03-01');
	});

	it('mutations, réelles et simulées', async () => {
		const reg = { registeredFrom: '2031-01-01', registeredTo: null, vatNumber: 'CHE109322551' };
		await createRegistration(reg, true);
		expect(client.post).toHaveBeenCalledWith('/api/v1/vat-settings/registrations?dryRun=true', reg);
		await createRegistration(reg);
		expect(client.post).toHaveBeenLastCalledWith('/api/v1/vat-settings/registrations', reg);
		await updateRegistration(7, { ...reg, version: 2 });
		expect(client.put).toHaveBeenCalledWith('/api/v1/vat-settings/registrations/7', {
			...reg,
			version: 2,
		});
		await deleteRegistration(7, { version: 2, reason: 'm' }, true);
		expect(client.delete).toHaveBeenCalledWith('/api/v1/vat-settings/registrations/7?dryRun=true', {
			version: 2,
			reason: 'm',
		});
		const year = {
			method: 'effective' as const,
			periodicity: 'quarterly' as const,
			consideration: 'agreed' as const,
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
		};
		await putYear(2031, year, true);
		expect(client.put).toHaveBeenLastCalledWith('/api/v1/vat-settings/years/2031?dryRun=true', year);
		await deleteYear(2031, { version: 0 });
		expect(client.delete).toHaveBeenLastCalledWith('/api/v1/vat-settings/years/2031', { version: 0 });
	});
});
