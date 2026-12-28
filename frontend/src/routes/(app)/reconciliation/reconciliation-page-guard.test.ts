// Story 120-5a (#2176) — l'adresse `/reconciliation` renvoie un rôle sans droit d'écriture à la
// liste des imports, sans message. Modèle : `supplier-invoices/import/import-page-guard.test.ts`.
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
import { describe, it, expect, vi, afterEach } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';

afterEach(() => {
	authState.clearSession();
});

describe('garde de /reconciliation', () => {
	for (const role of ['Consultation', null]) {
		it(`load() redirige ${role ?? 'un rôle absent'} vers /bank-import en 302`, async () => {
			if (role) authState.login({ userId: '1', username: 'c', role, expiresIn: 3600 });
			const { load } = await import('./+page');
			try {
				load();
				expect.unreachable('redirection attendue');
			} catch (err: unknown) {
				const e = err as { status: number; location: string };
				expect(e.status).toBe(302);
				expect(e.location).toBe('/bank-import');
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
});
