// Story 108-3 (#2112) — l'adresse `/bank-import/profiles/new` renvoie un rôle sans droit d'écriture à la
// liste des profils, sans message. Modèle : `invoices/new/new-page-guard.test.ts`.
// Le nom du fichier n'est pas `+page.test.ts` : SvelteKit réserve le préfixe `+`.
import { describe, it, expect, vi, afterEach } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';

afterEach(async () => {
	await authState.logout();
});

describe('garde de /bank-import/profiles/new', () => {
	for (const role of ['Consultation', null]) {
		it(`load() redirige ${role ?? 'un rôle absent'} vers /bank-import/profiles en 302 (M5 : +page.ts retiré ; M6 : autre cible)`, async () => {
			if (role) authState.login({ userId: '1', username: 'c', role, expiresIn: 3600 });
			const { load } = await import('./+page');
			try {
				load();
				expect.unreachable('redirection attendue');
			} catch (err: unknown) {
				const e = err as { status: number; location: string };
				expect(e.status).toBe(302);
				expect(e.location).toBe('/bank-import/profiles');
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

	it('hors navigateur, load() ne redirige pas (mutation : `browser &&` retiré)', async () => {
		vi.resetModules();
		vi.doMock('$app/environment', () => ({ browser: false }));
		const { load } = await import('./+page');
		expect(() => load()).not.toThrow();
		vi.doUnmock('$app/environment');
	});
});
