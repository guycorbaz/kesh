// Story 120-5a — le menu de la coque `(app)` : l'entrée de la page courante (#1881), les entrées
// selon le rôle (#2176) et les pages de prestataires (#1888). `authState` est le vrai store : un
// renouvellement de session pose un objet `currentUser` neuf, ce qu'un simulacre figé cacherait.
//
// Le nom du fichier n'est pas `+layout.test.ts` : SvelteKit réserve le préfixe `+`.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, waitFor } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';

const nav = vi.hoisted(() => ({ pathname: '/' }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
	i18nLocale: { value: 'fr-CH' },
	loadI18nMessages: vi.fn(),
}));
vi.mock('$lib/shared/utils/app-version.svelte', () => ({ appVersion: { value: '9.9.9' } }));
vi.mock('$lib/app/stores/mode.svelte', () => ({
	modeState: { value: 'guided' },
	toggleMode: vi.fn(),
	syncModeFromServer: vi.fn(),
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	onboardingState: { loaded: false, stepCompleted: 0, isDemo: false, isStub: false },
}));
vi.mock('$lib/features/onboarding/onboarding-screens', () => ({ showIncompleteBanner: () => false }));
vi.mock('$lib/app/stores/company-identity.svelte', () => ({
	companyIdentity: { name: '', load: vi.fn(), clear: vi.fn() },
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
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	acknowledgeNotices: vi.fn(),
	getNotices: vi.fn(() => Promise.resolve([])),
}));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: vi.fn(() => Promise.resolve({})),
}));
vi.mock('$app/state', () => ({
	page: {
		url: {
			get pathname() {
				return nav.pathname;
			},
		},
	},
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn() }));
const listBankAccountsMock = vi.fn<() => Promise<unknown[]>>(() => Promise.resolve([]));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: (...a: unknown[]) => (listBankAccountsMock as (...x: unknown[]) => Promise<unknown[]>)(...a),
}));

import { authState } from '$lib/app/stores/auth.svelte';
import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));

function connecter(role: string, userId = '1') {
	authState.login({ userId, username: 'u', role, expiresIn: 3600 });
}

function ouvrir(pathname: string) {
	nav.pathname = pathname;
	return render(Layout, { props: { children } });
}

/** Les entrées marquées `aria-current` : « data-testid=valeur ». */
function courantes(container: HTMLElement): string[] {
	return Array.from(container.querySelectorAll('aside [aria-current]')).map(
		(a) => `${a.getAttribute('data-testid')}=${a.getAttribute('aria-current')}`,
	);
}

beforeEach(() => {
	localStorage.clear();
	nav.pathname = '/';
	listBankAccountsMock.mockReset();
	listBankAccountsMock.mockResolvedValue([]);
});
afterEach(() => {
	authState.clearSession();
});

describe('menu — l’entrée de la page courante (#1881)', () => {
	it('sur la fiche d’une facture : Quotidien ouvert, seule *Factures* porte aria-current', () => {
		// Un autre choix mémorisé : sans lui, *Quotidien* serait ouvert de toute façon.
		localStorage.setItem('kesh:sidebar:open', 'mensuel');
		connecter('Admin');
		const { container, getByTestId } = ouvrir('/invoices/42');
		expect(getByTestId('nav-group-quotidien-toggle').getAttribute('aria-expanded')).toBe('true');
		expect(courantes(container)).toEqual(['nav-link-invoices=true']);
	});

	it('sur la page d’une entrée : aria-current vaut page', () => {
		connecter('Admin');
		const { container } = ouvrir('/invoices/due-dates');
		expect(courantes(container)).toEqual(['nav-link-invoices-due-dates=page']);
	});

	it('l’entrée courante se cherche parmi les entrées visibles du rôle', () => {
		connecter('Comptable');
		const { container } = ouvrir('/settings/invoicing');
		expect(courantes(container)).toEqual(['nav-link-settings=true']);
	});

	it('une page sans entrée mère n’en met aucune en évidence', () => {
		connecter('Admin');
		const { container } = ouvrir('/admin/client-number-issues');
		expect(courantes(container)).toEqual([]);
	});
});

describe('menu — *Réconciliation* selon le rôle (#2176)', () => {
	/** Les entrées de *Mensuel*, dans l'ordre, jusqu'aux rapports. */
	function debutDeMensuel(container: HTMLElement): string[] {
		return Array.from(container.querySelectorAll('#nav-group-mensuel-list a'))
			.map((a) => a.getAttribute('data-testid') ?? '')
			.slice(0, 3);
	}

	it('Consultation ne voit pas l’entrée', () => {
		connecter('Consultation');
		const { container, queryByTestId } = ouvrir('/');
		expect(queryByTestId('nav-link-reconciliation')).toBeNull();
		expect(debutDeMensuel(container)).toEqual([
			'nav-link-journal-entries',
			'nav-link-open-items',
			'nav-link-reports',
		]);
	});

	it.each(['Comptable', 'Admin'])('%s la voit, à sa place', (role) => {
		connecter(role);
		const { container } = ouvrir('/');
		expect(debutDeMensuel(container)).toEqual([
			'nav-link-journal-entries',
			'nav-link-reconciliation',
			'nav-link-open-items',
		]);
	});
});

describe('menu — les pages de prestataires (#1888)', () => {
	const compte = (provider: string, closedOn: string | null = null) => ({
		provider,
		archived: false,
		closedOn,
	});

	/** Les entrées de prestataires présentes. */
	function prestataires(container: HTMLElement): string[] {
		return ['paypal', 'wise', 'stripe'].filter(
			(p) => container.querySelector(`[data-testid="nav-link-reconciliation-${p}"]`) !== null,
		);
	}
	/** Laisse la lecture simulée aboutir et le rendu suivre. */
	async function laisserLire() {
		await new Promise((resolve) => setTimeout(resolve, 0));
		await tick();
	}

	it('sans compte de prestataire : aucune des trois', async () => {
		connecter('Comptable');
		const { container } = ouvrir('/');
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenCalledWith(false, true));
		await laisserLire();
		expect(prestataires(container)).toEqual([]);
	});

	it('un compte Wise clos : *Wise* seul', async () => {
		listBankAccountsMock.mockResolvedValue([compte('wise', '2020-06-30')]);
		connecter('Admin');
		const { container } = ouvrir('/');
		await waitFor(() => expect(prestataires(container)).toEqual(['wise']));
	});

	it('lecture en échec : les trois', async () => {
		vi.spyOn(console, 'error').mockImplementation(() => {});
		listBankAccountsMock.mockRejectedValue(new Error('réseau'));
		connecter('Comptable');
		const { container } = ouvrir('/');
		await waitFor(() => expect(listBankAccountsMock).toHaveBeenCalled());
		await waitFor(() => expect(prestataires(container)).toEqual(['paypal', 'wise', 'stripe']));
	});

	it('Consultation : aucune lecture, aucune entrée', async () => {
		listBankAccountsMock.mockResolvedValue([compte('wise')]);
		connecter('Consultation');
		const { container } = ouvrir('/');
		await laisserLire();
		expect(listBankAccountsMock).not.toHaveBeenCalled();
		expect(prestataires(container)).toEqual([]);
	});

	it('renouvellement de session (objet neuf, même identité) : pas de seconde lecture, le menu ne bouge pas', async () => {
		listBankAccountsMock.mockResolvedValue([compte('wise')]);
		connecter('Comptable', '1');
		const { container } = ouvrir('/');
		await waitFor(() => expect(prestataires(container)).toEqual(['wise']));
		connecter('Comptable', '1');
		await laisserLire();
		expect(listBankAccountsMock).toHaveBeenCalledTimes(1);
		expect(prestataires(container)).toEqual(['wise']);
	});

	it('autre utilisateur : rien du précédent ne reste, puis les comptes sont relus', async () => {
		listBankAccountsMock.mockResolvedValue([compte('wise')]);
		connecter('Comptable', '1');
		const { container } = ouvrir('/');
		await waitFor(() => expect(prestataires(container)).toEqual(['wise']));

		let rendre!: (comptes: unknown[]) => void;
		listBankAccountsMock.mockReturnValue(new Promise((resolve) => (rendre = resolve)));
		connecter('Comptable', '2');
		await tick();
		expect(prestataires(container)).toEqual([]);
		expect(listBankAccountsMock).toHaveBeenCalledTimes(2);
		rendre([compte('paypal')]);
		await waitFor(() => expect(prestataires(container)).toEqual(['paypal']));
	});
});
