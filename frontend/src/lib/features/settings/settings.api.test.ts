// Story 20-3b2 — tests Vitest du wrapper e-mail société (Reply-To).
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/api-client', () => ({
	apiClient: {
		get: vi.fn(),
		post: vi.fn(),
		put: vi.fn(),
		patch: vi.fn(),
		delete: vi.fn(),
	},
}));

import { apiClient } from '$lib/shared/utils/api-client';
import {
	EMAIL_TEST_TIMEOUT_MS,
	sendTestEmail,
	updateCompanyAddress,
	updateCompanyContactDetails,
	updateCompanyEmail,
	updateCompanyIde,
	updateCompanyName,
} from './settings.api';

describe('settings.api — updateCompanyName (v0190-nom-societe, #1097)', () => {
	// Le seul lien entre l'écran et la route est ce littéral de chemin.
	it('PUT name + version au bon path', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({ id: 1, version: 4 });
		await updateCompanyName({ name: 'Démo SA', version: 3 });
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/name', {
			name: 'Démo SA',
			version: 3,
		});
	});
});

describe('settings.api — updateCompanyIde (96-6, #1959)', () => {
	// Le seul lien entre l'écran et la route est ce littéral de chemin.
	it('PUT ideNumber + version au bon path', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({ id: 1, version: 4 });
		await updateCompanyIde({ ideNumber: 'CHE-109.322.551 MWST', version: 3 });
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/ide', {
			ideNumber: 'CHE-109.322.551 MWST',
			version: 3,
		});
	});

	// La clé n'est jamais omise : `null` est l'effacement, et part tel quel.
	it('null part tel quel : c’est l’effacement', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({ id: 1, version: 5 });
		await updateCompanyIde({ ideNumber: null, version: 4 });
		expect(apiClient.put).toHaveBeenLastCalledWith('/api/v1/companies/current/ide', {
			ideNumber: null,
			version: 4,
		});
	});
});

describe('settings.api — updateCompanyEmail (20-3b2)', () => {
	it('PUT email + version au bon path', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({
			id: 1,
			email: 'info@pme.ch',
			version: 2,
		});
		const company = await updateCompanyEmail({ email: 'info@pme.ch', version: 1 });
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/email', {
			email: 'info@pme.ch',
			version: 1,
		});
		expect(company.version).toBe(2);
	});

	it('effacement : email null transmis tel quel (Reply-To omis)', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({ id: 1, email: null, version: 3 });
		await updateCompanyEmail({ email: null, version: 2 });
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/email', {
			email: null,
			version: 2,
		});
	});
});

describe('settings.api — updateCompanyAddress (33-5, #909)', () => {
	// Le seul lien entre l'écran et la route est ce littéral de chemin.
	it('PUT address + version au bon path', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({ id: 1, version: 4 });
		const address = {
			street: 'Rue Test',
			building: '1',
			postalCode: '1000',
			city: 'Lausanne',
			country: 'CH',
		};
		await updateCompanyAddress({ address, version: 3 });
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/address', {
			address,
			version: 3,
		});
	});
});

describe('settings.api — updateCompanyContactDetails (16-3a, #151)', () => {
	// ⚠️ Le SEUL lien entre l'écran de réglages et la nouvelle route est ce
	// littéral de chemin. Une faute de frappe, un `/company/` au singulier, un
	// renommage côté Rust : `npm run check` valide le TypeScript contre lui-même,
	// et les tests Rust construisent leur propre URL — aucun gate ne le verrait.
	// Le défaut n'apparaîtrait qu'à l'usage, en 404 sur « Enregistrer ».
	// *(Revue de code, passe 3 — le jumeau e-mail avait ce test, pas celui-ci.)*
	it('PUT phone + website + version au bon path', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({
			id: 1,
			phone: '+41 21 123 45 67',
			website: 'https://demo.ch',
			version: 4,
		});
		const company = await updateCompanyContactDetails({
			phone: '+41 21 123 45 67',
			website: 'https://demo.ch',
			version: 3,
		});
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/contact-details', {
			phone: '+41 21 123 45 67',
			website: 'https://demo.ch',
			version: 3,
		});
		expect(company.version).toBe(4);
	});

	it('effacement : null transmis tel quel sur les deux champs', async () => {
		(apiClient.put as ReturnType<typeof vi.fn>).mockResolvedValue({
			id: 1,
			phone: null,
			website: null,
			version: 5,
		});
		await updateCompanyContactDetails({ phone: null, website: null, version: 4 });
		expect(apiClient.put).toHaveBeenCalledWith('/api/v1/companies/current/contact-details', {
			phone: null,
			website: null,
			version: 4,
		});
	});
});

describe('settings.api — sendTestEmail (Story 66-1b, #1771)', () => {
	it('POST au bon chemin, avec le délai explicite de 40 s (sans retry)', async () => {
		(apiClient.post as ReturnType<typeof vi.fn>).mockResolvedValue({ status: 'delivered' });
		await sendTestEmail({ to: 'a@b.ch', language: 'DE' });
		expect(EMAIL_TEST_TIMEOUT_MS).toBe(40_000);
		expect(apiClient.post).toHaveBeenCalledWith(
			'/api/v1/admin/email-test',
			{ to: 'a@b.ch', language: 'DE' },
			{ timeoutMs: EMAIL_TEST_TIMEOUT_MS }
		);
	});
});
