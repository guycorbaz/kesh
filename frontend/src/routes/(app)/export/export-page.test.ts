/**
 * La garde de l'écran Export global — Story 96-7 (#1982).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape (M5 : `load()` sans
 * redirection). Patron : `audit-log/audit-log-page.test.ts`.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';

describe('la garde', () => {
	afterEach(async () => {
		await authState.logout();
	});

	it('load() redirige un rôle Consultation vers / (mutation M5 : garde retirée)', async () => {
		authState.login({ userId: '1', username: 'c', role: 'Consultation', expiresIn: 3600 });
		const { load } = await import('./+page');
		try {
			load();
			expect.unreachable('redirection attendue');
		} catch (err: unknown) {
			const e = err as { status: number; location: string };
			expect(e.status).toBe(302);
			expect(e.location).toBe('/');
		}
	});

	it('load() redirige quand personne n\'est connecté (mutation : garde réduite à Consultation)', async () => {
		const { load } = await import('./+page');
		expect(() => load()).toThrow();
	});

	it('load() laisse passer un Comptable', async () => {
		authState.login({ userId: '1', username: 'c', role: 'Comptable', expiresIn: 3600 });
		const { load } = await import('./+page');
		expect(() => load()).not.toThrow();
	});

	it('load() laisse passer un Administrateur', async () => {
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 3600 });
		const { load } = await import('./+page');
		expect(() => load()).not.toThrow();
	});
});
