// Story 56-3 (AC-9, D12 récrite le 2026-11-28) — le dialogue « Vous avez des modifications non
// enregistrées » : il s'ouvre sur une navigation retenue, *Rester sur la page* a le focus et vaut Échap,
// *Quitter sans enregistrer* rejoue la navigation.
//
// ⚠️ Chaque cas nomme la mutation qu'il tue.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';

const nav = vi.hoisted(() => ({
	before: [] as Array<(n: unknown) => void>,
	goto: vi.fn(async () => {}),
}));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	goto: (...a: unknown[]) => (nav.goto as (...x: unknown[]) => Promise<void>)(...a),
}));
vi.mock('svelte', async (orig) => ({
	...(await orig<typeof import('svelte')>()),
	onDestroy: () => {},
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: { isAuthenticated: true } }));
const i18n = vi.hoisted(() => ({ keys: [] as string[] }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string) => {
		i18n.keys.push(key);
		return fallback;
	},
}));

import UnsavedChangesDialog from './UnsavedChangesDialog.svelte';
import { guardUnsavedChanges, resetUnsavedChangesForTests, unsavedChanges } from './unsaved-changes.svelte';

function retenir(): void {
	const n = { type: 'link', to: { url: new URL(`${window.location.origin}/reports?tab=general-ledger`) }, cancel: vi.fn() };
	for (const fn of [...nav.before]) fn(n);
}

beforeEach(() => {
	nav.before.length = 0;
	nav.goto.mockClear();
	i18n.keys.length = 0;
	resetUnsavedChangesForTests();
	guardUnsavedChanges({ isDirty: () => true });
});
afterEach(() => cleanup());

describe('UnsavedChangesDialog (Story 56-3, AC-9)', () => {
	it('fermé tant que rien n’est retenu', () => {
		const r = render(UnsavedChangesDialog);
		expect(r.queryByTestId('unsaved-changes-dialog')).toBeNull();
	});

	it('classe d’empilement `z-[55]` du dialogue et de son voile (Story 56-4, revues P1 à P3 ; mutations : `z-50`, `z-[60]`) — l’ordre entre `z-50` et `z-[60]` se juge à l’E2E', async () => {
		// Le dialogue est monté par le layout ; un dialogue de page monté APRÈS lui (page atteinte par le menu)
		// insère son portail plus loin dans le `body` : à `z-50` égal, il passerait par-dessus la confirmation.
		const r = render(UnsavedChangesDialog);
		retenir();
		const d = await r.findByTestId('unsaved-changes-dialog');
		// Seule la classe est vérifiée (jsdom ne calcule pas l'empilement) ; le rendu se juge à l'E2E.
		expect(d.className.split(' ')).toContain('z-[55]');
		const overlay = document.querySelector('[data-unsaved-changes-overlay]') as HTMLElement;
		expect(overlay.className.split(' ')).toContain('z-[55]');
	});

	it('navigation retenue : alertdialog, titre et deux boutons, textes des trois clés', async () => {
		const r = render(UnsavedChangesDialog);
		retenir();
		const d = await r.findByTestId('unsaved-changes-dialog');
		expect(d.getAttribute('role')).toBe('alertdialog');
		expect(d.textContent).toContain('Vous avez des modifications non enregistrées');
		expect(r.getByTestId('unsaved-changes-stay').textContent?.trim()).toBe('Rester sur la page');
		expect(r.getByTestId('unsaved-changes-leave').textContent?.trim()).toBe('Quitter sans enregistrer');
		for (const k of ['common-unsaved-changes-title', 'common-unsaved-changes-stay', 'common-unsaved-changes-leave']) {
			expect(i18n.keys).toContain(k);
		}
	});

	it('le focus est sur Rester à l’ouverture (mutation : focus par défaut du premier bouton)', async () => {
		const r = render(UnsavedChangesDialog);
		retenir();
		const stay = await r.findByTestId('unsaved-changes-stay');
		await waitFor(() => expect(document.activeElement).toBe(stay));
	});

	it('Échap vaut Rester : le dialogue se ferme, rien n’est rejoué', async () => {
		const r = render(UnsavedChangesDialog);
		retenir();
		const d = await r.findByTestId('unsaved-changes-dialog');
		await fireEvent.keyDown(d, { key: 'Escape' });
		await waitFor(() => expect(r.queryByTestId('unsaved-changes-dialog')).toBeNull());
		expect(unsavedChanges.pending).toBeNull();
		expect(nav.goto).not.toHaveBeenCalled();
	});

	it('Rester : fermé, rien n’est rejoué', async () => {
		const r = render(UnsavedChangesDialog);
		retenir();
		await fireEvent.click(await r.findByTestId('unsaved-changes-stay'));
		await waitFor(() => expect(r.queryByTestId('unsaved-changes-dialog')).toBeNull());
		expect(nav.goto).not.toHaveBeenCalled();
	});

	it('Quitter sans enregistrer : la navigation retenue est rejouée (mutation : bouton sans effet)', async () => {
		const r = render(UnsavedChangesDialog);
		retenir();
		await fireEvent.click(await r.findByTestId('unsaved-changes-leave'));
		await waitFor(() => expect(nav.goto).toHaveBeenCalledWith(`${window.location.origin}/reports?tab=general-ledger`));
		await waitFor(() => expect(r.queryByTestId('unsaved-changes-dialog')).toBeNull());
	});

	it('issue inconnue : la phrase de l’hôte, et « Quitter la page » (relecture L1)', async () => {
		nav.before.length = 0;
		guardUnsavedChanges({ isDirty: () => true, unknownOutcome: () => 'Peut-être enregistrée.' });
		const r = render(UnsavedChangesDialog);
		retenir();
		const d = await r.findByTestId('unsaved-changes-dialog');
		expect(d.textContent).toContain('Peut-être enregistrée.');
		expect(d.textContent).not.toContain('non enregistrées');
		expect(r.getByTestId('unsaved-changes-leave').textContent?.trim()).toBe('Quitter la page');
	});
});
