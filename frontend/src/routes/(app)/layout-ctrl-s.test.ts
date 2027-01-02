/**
 * Et Ctrl+N (recette 0.34.0) : ni affiché ni actif pour Consultation.
 *
 * Story 80-3 (#2238, D5) — Ctrl+S dans la coque : l'enregistrement de page du navigateur est toujours
 * retenu ; `kesh:save` part une fois par pression, jamais pour la touche maintenue (`repeat`).
 *
 * Montage de `layout-menu-loyers.test.ts` (coque simulée).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

const monde = vi.hoisted(() => ({
	page: { url: { pathname: '/' } },
	auth: {
		currentUser: { role: 'Admin', username: 'x' } as { role: string; username: string } | null,
		isAuthenticated: true,
		logout: () => Promise.resolve(),
		logoutAndLeave: () => Promise.resolve(),
	},
	mode: { value: 'guided' },
	onboarding: { loaded: false, stepCompleted: 0, isDemo: false, isStub: false },
	goto: vi.fn(),
	societe: { name: '', managesLeases: true, load: () => Promise.resolve(), clear: () => {} },
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, _fallback: string, args?: Record<string, string | number>) =>
		`⟦${key}${args ? ' ' + JSON.stringify(args) : ''}⟧`,
	i18nLocale: { value: 'de-CH' },
	loadI18nMessages: vi.fn(),
}));
vi.mock('$lib/shared/utils/app-version.svelte', () => ({
	appVersion: { value: '9.9.9' },
}));
vi.mock('$lib/app/stores/mode.svelte', () => ({
	modeState: monde.mode,
	toggleMode: vi.fn(),
	syncModeFromServer: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: monde.auth,
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	onboardingState: monde.onboarding,
	i18nMsg: (key: string) => `⟦${key}⟧`,
}));
vi.mock('$lib/features/onboarding/onboarding-screens', () => ({
	showIncompleteBanner: () => false,
}));
vi.mock('$lib/app/stores/company-identity.svelte', () => ({
	companyIdentity: monde.societe,
}));
vi.mock('$lib/shared/utils/tab-title', () => ({ watchTabTitle: vi.fn() }));
vi.mock('$lib/features/admin-backup/backup-schedule.svelte', () => ({
	backupScheduleState: {},
	refreshBackupScheduleState: vi.fn(),
}));
vi.mock('$lib/features/contacts/client-number-issues.svelte', () => ({
	clientNumberIssuesState: {},
	refreshClientNumberIssuesState: vi.fn(),
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn(() => Promise.resolve([])),
}));
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	acknowledgeNotices: vi.fn(),
	getNotices: vi.fn(() => Promise.resolve([])),
}));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: vi.fn(() => Promise.resolve({})),
}));
vi.mock('$app/state', () => ({ page: monde.page }));
vi.mock('$app/navigation', () => ({ goto: monde.goto, beforeNavigate: vi.fn(), afterNavigate: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { info: vi.fn(), error: vi.fn(), success: vi.fn() } }));

import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));
const enregistrer = vi.fn();

beforeEach(() => {
	enregistrer.mockReset();
	monde.goto.mockReset();
	monde.mode.value = 'guided';
	Object.assign(monde.onboarding, { loaded: false, stepCompleted: 0 });
	monde.auth.currentUser = { role: 'Admin', username: 'x' };
	window.addEventListener('kesh:save', enregistrer);
});
afterEach(() => {
	window.removeEventListener('kesh:save', enregistrer);
	cleanup();
});

describe('Ctrl+S dans la coque (80-3)', () => {
	it.each([{ ctrlKey: true }, { metaKey: true }])('une pression : `kesh:save` une fois, navigateur retenu (%j)', async (touche) => {
		render(Layout, { props: { children } });
		// `fireEvent` rend `false` quand un écouteur a annulé l'événement.
		expect(await fireEvent.keyDown(window, { key: 's', ...touche })).toBe(false);
		expect(enregistrer).toHaveBeenCalledTimes(1);
	});

	it('touche maintenue : rien de plus, navigateur toujours retenu', async () => {
		render(Layout, { props: { children } });
		await fireEvent.keyDown(window, { key: 's', ctrlKey: true });
		for (let i = 0; i < 3; i++) {
			expect(await fireEvent.keyDown(window, { key: 's', ctrlKey: true, repeat: true })).toBe(false);
		}
		expect(enregistrer).toHaveBeenCalledTimes(1);
	});

	it('« s » sans Ctrl : ni émission ni retenue', async () => {
		render(Layout, { props: { children } });
		expect(await fireEvent.keyDown(window, { key: 's' })).toBe(true);
		expect(enregistrer).not.toHaveBeenCalled();
	});
});

describe('Ctrl+N dans la coque (recette 0.34.0)', () => {
	const ouvrir = (role: string) => {
		monde.mode.value = 'expert';
		Object.assign(monde.onboarding, { loaded: true, stepCompleted: 10 });
		monde.auth.currentUser = { role, username: 'x' };
		return render(Layout, { props: { children } });
	};

	it.each(['Admin', 'Comptable'])('%s, mode Expert : affiché, et mène aux écritures', async (role) => {
		const r = ouvrir(role);
		expect(r.container.querySelector('footer')?.textContent).toContain('⟦shortcut-new-entry⟧');
		expect(await fireEvent.keyDown(window, { key: 'n', ctrlKey: true })).toBe(false);
		await waitFor(() => expect(monde.goto).toHaveBeenCalledWith('/journal-entries'));
	});

	it('Consultation : ni affiché, ni actif ; la touche reste au navigateur', async () => {
		const r = ouvrir('Consultation');
		expect(r.container.querySelector('footer')?.textContent).not.toContain('shortcut-new-entry');
		expect(await fireEvent.keyDown(window, { key: 'n', ctrlKey: true })).toBe(true);
		await new Promise((ok) => setTimeout(ok, 0));
		expect(monde.goto).not.toHaveBeenCalled();
	});
});
