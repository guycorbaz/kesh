/**
 * Story 82-3c (AC-1, AC-11) — la garde de route de `/journal-entries/vat-recoding` : la
 * Consultation retourne à la liste des écritures ; l'Administrateur et le Comptable entrent.
 * Le `load` ne redirige que si `browser` est vrai : il est simulé ici (patron de
 * `admin-mcp-page.test.ts`). Le serveur reste l'autorité (`403`).
 */
import { describe, it, expect, vi, afterEach } from 'vitest';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';
import { load, ssr } from './+page';

function redirection(): { status: number; location: string } | null {
	try {
		load();
		return null;
	} catch (err: unknown) {
		return err as { status: number; location: string };
	}
}

describe('/journal-entries/vat-recoding — la garde', () => {
	afterEach(async () => {
		await authState.logout();
	});

	it('pas de rendu serveur', () => {
		expect(ssr).toBe(false);
	});

	it('Consultation : redirigée vers la liste des écritures (302)', () => {
		authState.login({ userId: '1', username: 'v', role: 'Consultation', expiresIn: 3600 });
		const r = redirection();
		expect(r?.status).toBe(302);
		expect(r?.location).toBe('/journal-entries');
	});

	it('Administrateur et Comptable : aucune redirection', () => {
		for (const role of ['Admin', 'Comptable'] as const) {
			authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 });
			expect(redirection()).toBeNull();
		}
	});
});
