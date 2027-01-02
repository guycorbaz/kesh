/**
 * Story 80-6 (refs #223) — la composition du menu latéral : le groupe « Loyers et baux » (lot A), et
 * le réglage de la société qui le montre (lot B). L'entrée de la page courante, les rôles et les pages
 * de prestataires (Story 120-5a) ont leurs tests dans `layout-menu.test.ts`.
 *
 * Montage de `layout-i18n.test.ts` (coque simulée) ; ici le rôle et l'adresse varient d'un test à
 * l'autre. `i18nMsg` rend une marque `⟦clé⟧` : un libellé se vérifie par sa clé.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

const monde = vi.hoisted(() => ({
	page: { url: { pathname: '/' } },
	auth: {
		currentUser: { role: 'Admin', username: 'x' } as { role: string; username: string } | null,
		isAuthenticated: true,
		logout: () => Promise.resolve(),
		logoutAndLeave: () => Promise.resolve(),
	},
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
	modeState: { value: 'guided' },
	toggleMode: vi.fn(),
	syncModeFromServer: vi.fn(),
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: monde.auth,
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	onboardingState: { loaded: false, stepCompleted: 0, isDemo: false, isStub: false },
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
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { info: vi.fn(), error: vi.fn(), success: vi.fn() } }));

import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));

/** Monte la coque pour un rôle et une adresse ; rend le conteneur. */
function monter(role = 'Admin', pathname = '/'): HTMLElement {
	monde.auth.currentUser = { role, username: 'x' };
	monde.page.url = { pathname };
	return render(Layout, { props: { children } }).container;
}

/** Les clés des groupes, dans l'ordre du menu. */
const groupes = (c: HTMLElement): string[] =>
	[...c.querySelectorAll('aside nav > [data-testid^="nav-group-"]')].map((g) =>
		(g.getAttribute('data-testid') ?? '').replace('nav-group-', ''),
	);

/** Les entrées d'un groupe : adresse et libellé (la marque de sa clé). */
const entrees = (c: HTMLElement, groupe: string): [string | null, string][] =>
	[...c.querySelectorAll(`[data-testid="nav-group-${groupe}"] a`)].map((a) => [
		a.getAttribute('href'),
		(a.textContent ?? '').trim(),
	]);

const bouton = (c: HTMLElement, groupe: string) =>
	c.querySelector(`[data-testid="nav-group-${groupe}-toggle"]`);

describe('menu latéral — le groupe « Loyers et baux » (80-6, lot A)', () => {
	beforeEach(() => {
		localStorage.clear();
		monde.societe.managesLeases = true;
	});
	afterEach(() => cleanup());

	it('le groupe loyers porte Baux, Loyers du mois, Immeubles, entre Mensuel et Administration (AC-1)', () => {
		const c = monter();
		expect(groupes(c)).toEqual(['quotidien', 'mensuel', 'loyers', 'administration']);
		expect(bouton(c, 'loyers')?.textContent?.trim()).toBe('⟦nav-loyers-baux⟧');
		expect(entrees(c, 'loyers')).toEqual([
			['/leases', '⟦nav-leases⟧'],
			['/leases/invoices', '⟦nav-leases-month⟧'],
			['/leases/buildings', '⟦nav-buildings⟧'],
		]);
	});

	// Story 80-4c (AC-1) — l'ordre de la 80-6 : Baux, Loyers du mois (80-5c), Immeubles.
	it.each(['Comptable', 'Consultation'])('le groupe loyers porte Immeubles, à sa place (%s)', (role) => {
		const c = monter(role);
		expect(entrees(c, 'loyers').at(-1)).toEqual(['/leases/buildings', '⟦nav-buildings⟧']);
	});

	it('sur /leases/buildings, le groupe est ouvert', () => {
		const c = monter('Admin', '/leases/buildings');
		expect(bouton(c, 'loyers')?.getAttribute('aria-expanded')).toBe('true');
	});

	it("Quotidien n'a plus d'entrée vers les baux (AC-2)", () => {
		const c = monter();
		const quotidien = entrees(c, 'quotidien');
		expect(quotidien).toHaveLength(11);
		expect(quotidien.map(([href]) => href)).not.toContain('/leases');
		// Une seule entrée mène aux baux, dans tout le menu.
		expect(c.querySelectorAll('aside nav a[href="/leases"]')).toHaveLength(1);
	});

	it.each(['Consultation', 'Comptable', 'Admin'])('%s voit le groupe et ses entrées (AC-4)', (role) => {
		const c = monter(role);
		expect(bouton(c, 'loyers')).not.toBeNull();
		expect(entrees(c, 'loyers').map(([href]) => href)).toEqual(['/leases', '/leases/invoices', '/leases/buildings']);
	});

	it('sur /leases, le groupe est ouvert, seul (AC-1)', () => {
		const c = monter('Admin', '/leases');
		expect(bouton(c, 'loyers')?.getAttribute('aria-expanded')).toBe('true');
		expect(c.querySelector('#nav-group-loyers-list')?.hasAttribute('hidden')).toBe(false);
		expect(c.querySelectorAll('aside nav button[aria-expanded="true"]')).toHaveLength(1);
	});

	it('hors du menu, le choix mémorisé « loyers » rouvre le groupe (AC-1)', () => {
		localStorage.setItem('kesh:sidebar:open', 'loyers');
		const c = monter('Admin', '/admin/client-number-issues');
		expect(bouton(c, 'loyers')?.getAttribute('aria-expanded')).toBe('true');
	});

	// Réunion avec la Story 120-5a (#1881) : une page fille ouvre le groupe de son entrée.
	it.each([
		['/leases/3', '/leases'],
		['/leases/new', '/leases'],
		['/leases/buildings/7', '/leases/buildings'],
		['/leases/invoices', '/leases/invoices'],
	])('sur %s, le groupe est ouvert et %s est l’entrée courante', (adresse, entree) => {
		localStorage.setItem('kesh:sidebar:open', 'mensuel');
		const c = monter('Admin', adresse);
		expect(bouton(c, 'loyers')?.getAttribute('aria-expanded')).toBe('true');
		expect([...c.querySelectorAll('aside [aria-current]')].map((a) => a.getAttribute('href'))).toEqual([entree]);
	});
});

describe('menu latéral — le réglage « Gérer des loyers et des baux » (80-6, lot B, AC-15 et AC-16)', () => {
	beforeEach(() => {
		localStorage.clear();
		monde.societe.managesLeases = false;
	});
	afterEach(() => cleanup());

	const ouverts = (c: HTMLElement) => c.querySelectorAll('aside nav button[aria-expanded="true"]').length;

	it.each(['Consultation', 'Comptable', 'Admin'])('réglage faux : pas de groupe (%s)', (role) => {
		const c = monter(role);
		expect(groupes(c)).toEqual(['quotidien', 'mensuel', 'administration']);
		expect(c.querySelectorAll('aside nav a[href^="/leases"]')).toHaveLength(0);
	});

	it.each(['Consultation', 'Comptable', 'Admin'])('réglage vrai : le groupe (%s)', (role) => {
		monde.societe.managesLeases = true;
		expect(groupes(monter(role))).toEqual(['quotidien', 'mensuel', 'loyers', 'administration']);
	});

	it('sans le groupe, un filet sépare encore chaque groupe du précédent', () => {
		const c = monter();
		expect(c.querySelectorAll('aside nav > [data-testid^="nav-group-"]')).toHaveLength(3);
		expect(c.querySelectorAll('aside nav > [data-slot="separator"]')).toHaveLength(2);
	});

	it('choix mémorisé sur le groupe caché : tous fermés, un clic en ouvre un', async () => {
		localStorage.setItem('kesh:sidebar:open', 'loyers');
		const c = monter('Admin', '/leases/3');
		expect(ouverts(c)).toBe(0);
		// La mémoire n'est pas effacée : recochée, la case rend le groupe ouvert.
		expect(localStorage.getItem('kesh:sidebar:open')).toBe('loyers');
		await fireEvent.click(bouton(c, 'mensuel')!);
		expect(bouton(c, 'mensuel')?.getAttribute('aria-expanded')).toBe('true');
		expect(ouverts(c)).toBe(1);
	});

	// Une fiche appartient à son entrée depuis la Story 120-5a (#1881) : même règle que sa liste.
	it.each(['/leases', '/leases/buildings', '/leases/3'])(
		'réglage faux sur %s, choix mémorisé mensuel : aucun groupe ouvert',
		(adresse) => {
			localStorage.setItem('kesh:sidebar:open', 'mensuel');
			expect(ouverts(monter('Admin', adresse))).toBe(0);
		},
	);
});
