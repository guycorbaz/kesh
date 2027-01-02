// Story 121-5 (#1318, #2340) — l'adresse `/journal-entries/conversion` renvoie un rôle sans droit d'écriture à la
// liste des écritures, sans message. Modèle : `supplier-invoices/new/new-page-guard.test.ts`.
import { describe, it, expect, vi, afterEach } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';

afterEach(async () => {
	await authState.logout();
});

describe('garde de /journal-entries/conversion', () => {
	for (const role of ['Consultation', null]) {
		it(`load() redirige ${role ?? 'un rôle absent'} vers /journal-entries en 302 (M1 : +page.ts retiré ; M2 : autre cible ; M4 : critère réduit à Admin)`, async () => {
			if (role) authState.login({ userId: '1', username: 'c', role, expiresIn: 3600 });
			const { load } = await import('./+page');
			try {
				load();
				expect.unreachable('redirection attendue');
			} catch (err: unknown) {
				const e = err as { status: number; location: string };
				expect(e.status).toBe(302);
				expect(e.location).toBe('/journal-entries');
			}
		});
	}
	for (const role of ['Admin', 'Comptable']) {
		it(`load() laisse passer ${role}`, async () => {
			authState.login({ userId: '1', username: 'c', role, expiresIn: 3600 });
			const { load } = await import('./+page');
			expect(() => load()).not.toThrow();
		});
	}

	it('hors navigateur, load() ne redirige pas (M3 : `browser &&` retiré)', async () => {
		vi.resetModules();
		vi.doMock('$app/environment', () => ({ browser: false }));
		const { load } = await import('./+page');
		expect(() => load()).not.toThrow();
		vi.doUnmock('$app/environment');
	});
});
