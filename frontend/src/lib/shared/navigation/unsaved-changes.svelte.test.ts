// Story 56-3 (AC-9, D12 récrite le 2026-11-28) — la garde des modifications non enregistrées : quelle
// navigation elle retient, ce que *Rester* et *Quitter sans enregistrer* font de la navigation retenue.
// Les rappels de SvelteKit sont simulés : chaque navigation est UN objet, passé à tous les rappels, comme
// le fait `_before_navigate` (`@sveltejs/kit`, `client.js`).
//
// ⚠️ Chaque cas nomme la mutation qu'il tue.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const nav = vi.hoisted(() => ({
	before: [] as Array<(n: unknown) => void>,
	destroy: [] as Array<() => void>,
	goto: vi.fn(async () => {}),
}));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	goto: (...a: unknown[]) => (nav.goto as (...x: unknown[]) => Promise<void>)(...a),
}));
vi.mock('svelte', async (orig) => ({
	...(await orig<typeof import('svelte')>()),
	onDestroy: (fn: () => void) => nav.destroy.push(fn),
}));
const auth = vi.hoisted(() => ({ ok: true }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get isAuthenticated() {
			return auth.ok;
		},
	},
}));

import {
	guardUnsavedChanges,
	leaveDecision,
	leaveWithoutSaving,
	resetUnsavedChangesForTests,
	stayOnPage,
	unsavedChanges,
} from './unsaved-changes.svelte';

const ORIGIN = window.location.origin;

interface FakeNav {
	type: string;
	to: { url: URL } | null;
	delta?: number;
	cancel: ReturnType<typeof vi.fn>;
}

/** Une navigation, passée à tous les rappels enregistrés ; rend l'objet (et son `cancel`). */
function naviguer(type: string, path: string | null = '/reports', delta?: number): FakeNav {
	const n: FakeNav = {
		type,
		to: path === null ? null : { url: new URL(`${ORIGIN}${path}`) },
		cancel: vi.fn(),
		...(delta !== undefined ? { delta } : {}),
	};
	for (const fn of [...nav.before]) fn(n);
	return n;
}

let dirty = true;

beforeEach(() => {
	nav.before.length = 0;
	nav.destroy.length = 0;
	nav.goto.mockClear();
	auth.ok = true;
	dirty = true;
	resetUnsavedChangesForTests();
	vi.spyOn(history, 'go').mockImplementation(() => {});
});

afterEach(() => vi.restoreAllMocks());

describe('guardUnsavedChanges — ce qui est retenu (Story 56-3, AC-9)', () => {
	for (const type of ['link', 'goto', 'form', 'popstate']) {
		it(`${type}, saisie modifiée : annulée, le dialogue demandé (mutation : type oublié)`, () => {
			guardUnsavedChanges({ isDirty: () => dirty });
			const n = naviguer(type, '/reports', type === 'popstate' ? -1 : undefined);
			expect(n.cancel).toHaveBeenCalledTimes(1);
			expect(unsavedChanges.pending).not.toBeNull();
		});
	}

	it('leave (fermeture, rechargement) : annulée — l’avertissement du navigateur —, sans dialogue de Kesh', () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		const n = naviguer('leave', null);
		expect(n.cancel).toHaveBeenCalledTimes(1);
		expect(unsavedChanges.pending).toBeNull();
	});

	for (const type of ['link', 'goto', 'form', 'popstate', 'leave']) {
		it(`${type}, rien de modifié : rien n’est retenu (mutation : isDirty ignoré)`, () => {
			dirty = false;
			guardUnsavedChanges({ isDirty: () => dirty });
			const n = naviguer(type, type === 'leave' ? null : '/reports', type === 'popstate' ? -1 : undefined);
			expect(n.cancel).not.toHaveBeenCalled();
			expect(unsavedChanges.pending).toBeNull();
		});
	}

	it('session effacée (déconnexion forcée) : rien n’est retenu (mutation : test d’authentification retiré)', () => {
		auth.ok = false;
		guardUnsavedChanges({ isDirty: () => dirty });
		const n = naviguer('link');
		const l = naviguer('leave', null);
		expect(n.cancel).not.toHaveBeenCalled();
		expect(l.cancel).not.toHaveBeenCalled();
		expect(unsavedChanges.pending).toBeNull();
	});

	it('valeur d’origine remise : la garde est levée (isDirty relu à chaque navigation)', () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		expect(naviguer('link').cancel).toHaveBeenCalled();
		stayOnPage();
		dirty = false;
		expect(naviguer('link').cancel).not.toHaveBeenCalled();
	});

	it('deux gardes sales : une seule navigation retenue, un seul dialogue', () => {
		guardUnsavedChanges({ isDirty: () => true });
		guardUnsavedChanges({ isDirty: () => true });
		const n = naviguer('link', '/reports?a=1');
		expect(n.cancel).toHaveBeenCalled();
		expect(unsavedChanges.pending).toEqual({ type: 'link', url: new URL(`${ORIGIN}/reports?a=1`) });
	});

	it('une garde propre et une sale : retenue dès que l’une est sale', () => {
		guardUnsavedChanges({ isDirty: () => false });
		guardUnsavedChanges({ isDirty: () => true });
		expect(naviguer('goto').cancel).toHaveBeenCalled();
	});

	it('garde retirée au démontage de son hôte (mutation : onDestroy oublié)', () => {
		guardUnsavedChanges({ isDirty: () => true });
		for (const fn of nav.destroy) fn();
		const n = naviguer('link');
		expect(n.cancel).not.toHaveBeenCalled();
		expect(unsavedChanges.pending).toBeNull();
	});
});

describe('le choix du dialogue (Story 56-3, AC-9)', () => {
	/** Le `goto` simulé déclenche ses rappels comme le vrai (`_before_navigate`, avant que `goto` se résolve). */
	function gotoQuiNavigue(): { rejouee: FakeNav | null } {
		const r: { rejouee: FakeNav | null } = { rejouee: null };
		nav.goto.mockImplementationOnce((async (href: string) => {
			r.rejouee = naviguer('goto', new URL(href).pathname + new URL(href).search);
		}) as never);
		return r;
	}

	it('Quitter sans enregistrer, lien : goto(to.url), puis la navigation rejouée n’est pas retenue', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		naviguer('link', '/reports?tab=general-ledger&accountId=4');
		const r = gotoQuiNavigue();
		await leaveWithoutSaving();
		expect(nav.goto).toHaveBeenCalledWith(`${ORIGIN}/reports?tab=general-ledger&accountId=4`);
		expect(unsavedChanges.pending).toBeNull();
		// La navigation que le `goto` déclenche passe, la page étant toujours sale.
		expect(r.rejouee?.cancel).not.toHaveBeenCalled();
		// La suivante est de nouveau retenue.
		expect(naviguer('link').cancel).toHaveBeenCalled();
	});

	it('rejouée sans garde même avec deux gardes sales (une seule exemption par navigation)', async () => {
		guardUnsavedChanges({ isDirty: () => true });
		guardUnsavedChanges({ isDirty: () => true });
		naviguer('link');
		const r = gotoQuiNavigue();
		await leaveWithoutSaving();
		expect(r.rejouee?.cancel).not.toHaveBeenCalled();
	});

	// Revue P1 de la 56-3 (R1-2) — un `goto` rejeté, ou qui ne déclenche aucun rappel (navigation déjà en cours),
	// ne laisse pas l'exemption armée pour le départ suivant, et ne laisse aucun rejet non géré.
	it('goto rejeté : aucun rejet propagé, et la navigation suivante est retenue (mutation : exemption restée armée)', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		naviguer('link');
		nav.goto.mockImplementationOnce(async () => {
			throw new Error('navigation interrompue');
		});
		const err = vi.spyOn(console, 'error').mockImplementation(() => {});
		await expect(leaveWithoutSaving()).resolves.toBeUndefined();
		expect(err).toHaveBeenCalledWith('[leaveWithoutSaving]', expect.objectContaining({ message: 'navigation interrompue' })); // revue P2 (R2-2), P3 (R3-1) : l'échec est tracé, non avalé
		expect(naviguer('link').cancel).toHaveBeenCalled();
	});

	it('goto sans rappel (navigation déjà en cours) : la navigation suivante est retenue', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		naviguer('link');
		await leaveWithoutSaving();
		expect(naviguer('link').cancel).toHaveBeenCalled();
	});

	it('Quitter, popstate : history.go(delta), jamais goto (mutation : goto pour un popstate)', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		naviguer('popstate', '/journal-entries', -2);
		await leaveWithoutSaving();
		expect(history.go).toHaveBeenCalledWith(-2);
		expect(nav.goto).not.toHaveBeenCalled();
		expect(naviguer('popstate', '/journal-entries', -2).cancel).not.toHaveBeenCalled();
	});

	it('Rester : rien n’est rejoué, la navigation retenue est oubliée', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		naviguer('link');
		stayOnPage();
		expect(unsavedChanges.pending).toBeNull();
		await leaveWithoutSaving();
		expect(nav.goto).not.toHaveBeenCalled();
		expect(history.go).not.toHaveBeenCalled();
		// Rester ne lève pas la garde.
		expect(naviguer('link').cancel).toHaveBeenCalled();
	});

	it('même route : la page est remontée avant la navigation rejouée ; autre route : non (relecture M1)', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		const vers = (to: string) => {
			const n = {
				type: 'link',
				from: { route: { id: '/(app)/journal-entries' } },
				to: { route: { id: to }, url: new URL(`${ORIGIN}/journal-entries`) },
				cancel: vi.fn(),
			};
			for (const fn of [...nav.before]) fn(n);
		};
		const avant = unsavedChanges.remounts;
		let auGoto = -1;
		nav.goto.mockImplementationOnce(async () => void (auGoto = unsavedChanges.remounts));
		vers('/(app)/journal-entries');
		await leaveWithoutSaving();
		expect(auGoto).toBe(avant + 1);
		vers('/(app)/reports');
		await leaveWithoutSaving();
		expect(unsavedChanges.remounts).toBe(avant + 1);
		vers('/(app)/journal-entries');
		stayOnPage();
		expect(unsavedChanges.remounts).toBe(avant + 1);
	});

	it('un envoi en attente suit le choix ; l’hôte démonté ferme son dialogue (relecture M3, L1)', async () => {
		guardUnsavedChanges({ isDirty: () => dirty });
		expect(await leaveDecision()).toBe(false);
		naviguer('link');
		const quitte = leaveDecision();
		await leaveWithoutSaving();
		expect(await quitte).toBe(true);
		naviguer('link');
		const reste = leaveDecision();
		for (const fn of nav.destroy) fn();
		expect(await reste).toBe(false);
		expect(unsavedChanges.pending).toBeNull();
	});
});
