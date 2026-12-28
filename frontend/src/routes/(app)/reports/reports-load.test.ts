/**
 * Story 119-5 (#1714) — le `load` des Rapports attend la garde de connexion du layout. SvelteKit lance les deux
 * en même temps : un appel sans session rend 401, et le client d'API quitte alors la page pour
 * `/login?reason=session_expired`, sans l'adresse du lien ouvert.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ listFiscalYears: vi.fn(), fetchCompanyCurrent: vi.fn() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: m.listFiscalYears }));
vi.mock('$lib/features/settings/settings.api', () => ({ fetchCompanyCurrent: m.fetchCompanyCurrent }));

import { load } from './+page';

const charger = (parent: () => Promise<unknown>) => load({ parent } as unknown as Parameters<typeof load>[0]);

describe('chargement des Rapports', () => {
	beforeEach(() => {
		m.listFiscalYears.mockReset().mockResolvedValue([]);
		m.fetchCompanyCurrent.mockReset().mockResolvedValue({ company: { id: 7, name: 'Démo' } });
	});

	// Mutation : `await parent()` retiré, ou placé après les appels → rouge.
	it('le layout redirige (non connecté) : aucun appel à l’API, la redirection remonte', async () => {
		const redirection = { status: 302, location: '/login?next=%2Freports' };
		await expect(charger(() => Promise.reject(redirection))).rejects.toBe(redirection);
		expect(m.listFiscalYears).not.toHaveBeenCalled();
		expect(m.fetchCompanyCurrent).not.toHaveBeenCalled();
	});

	it('connecté : les exercices et la société', async () => {
		await expect(charger(async () => ({}))).resolves.toEqual({ fiscalYears: [], companyName: 'Démo', companyId: 7 });
	});
});
