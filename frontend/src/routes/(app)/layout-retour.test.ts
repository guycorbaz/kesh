/**
 * Story 119-5 (#1714) — la garde de connexion de `(app)/+layout.ts` : non connecté, l'adresse demandée
 * passe à `/login`, encodée ; connecté, `url` n'est PAS lue (la lire ferait rejouer le `load` à chaque
 * navigation).
 *
 * ⚠️ Sous Vitest, `browser` vaut faux et `load` ne ferait rien : d'où le simulacre `browser: true`.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { auth, onboarding } = vi.hoisted(() => ({
	auth: { isAuthenticated: false },
	onboarding: { loaded: true, uiMode: null, stepCompleted: 8, isDemo: false, fetchState: vi.fn() },
}));

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
vi.mock('$lib/app/stores/mode.svelte', () => ({ syncModeFromServer: vi.fn() }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({ onboardingState: onboarding }));

import { load } from './+layout';

type Entree = Parameters<typeof load>[0];

/** Le `redirect` levé par `load`, ou `null`. */
async function renvoi(entree: Entree): Promise<{ status: number; location: string } | null> {
	try {
		await load(entree);
		return null;
	} catch (e) {
		const r = e as { status: number; location: string };
		return { status: r.status, location: r.location };
	}
}
const a = (adresse: string) => ({ url: new URL(adresse, 'http://localhost') }) as Entree;

beforeEach(() => {
	auth.isAuthenticated = false;
});

describe('garde de connexion (#1714)', () => {
	it('non connecté : la page et sa recherche passent à /login, encodées', async () => {
		const r = await renvoi(a('/reports?tab=journals&from=2026-01-01'));
		expect(r).toEqual({ status: 302, location: '/login?next=%2Freports%3Ftab%3Djournals%26from%3D2026-01-01' });
		expect(new URL(r!.location, 'http://localhost').searchParams.get('next')).toBe(
			'/reports?tab=journals&from=2026-01-01',
		);
	});

	it('non connecté, à l’accueil : /login nu', async () => {
		expect(await renvoi(a('/'))).toEqual({ status: 302, location: '/login' });
	});

	it('connecté : aucun renvoi, et `url` n’est jamais lue', async () => {
		auth.isAuthenticated = true;
		const entree = {
			get url(): URL {
				throw new Error('`url` lue dans la branche connectée');
			},
		} as unknown as Entree;
		expect(await renvoi(entree)).toBeNull();
	});
});
