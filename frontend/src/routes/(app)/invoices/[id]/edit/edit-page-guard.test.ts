// Story 101-2 (#1986) — l'adresse `/invoices/{id}/edit` renvoie un rôle sans droit d'écriture à la
// liste des factures, sans message. Modèle : `audit-log/audit-log-page.test.ts`.
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
import { describe, it, expect, vi, afterEach } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';

afterEach(async () => {
	await authState.logout();
});

describe('garde de /invoices/{id}/edit', () => {
	for (const role of ['Consultation', null]) {
		it(`load() redirige ${role ?? 'un rôle absent'} vers /invoices en 302 (M6 : +page.ts retiré ; M7 : autre cible)`, async () => {
			if (role) authState.login({ userId: '1', username: 'c', role, expiresIn: 3600 });
			const { load } = await import('./+page');
			try {
				load();
				expect.unreachable('redirection attendue');
			} catch (err: unknown) {
				const e = err as { status: number; location: string };
				expect(e.status).toBe(302);
				expect(e.location).toBe('/invoices');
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
