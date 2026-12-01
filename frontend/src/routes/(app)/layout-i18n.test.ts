// Story 58-4 (#861, AC3) — la coque `(app)` passe son placeholder de recherche et son pied de
// page par `i18nMsg`. `i18nMsg` est simulé par une marque allemande (`⟦clé⟧`, arguments
// substitués) : un texte resté en dur en français ne porterait pas la marque.
//
// Angle mort assumé (#1788) : le rôle, « Langue », « Mode : » et « Se déconnecter » du menu
// utilisateur restent en français ; ce test ne les asserte pas.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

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
	authState: { currentUser: { role: 'Consultation', username: 'x' }, isAuthenticated: true, logout: vi.fn() },
}));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	onboardingState: { loaded: false, stepCompleted: 0, isDemo: false, isStub: false },
	i18nMsg: (key: string) => `⟦${key}⟧`,
}));
vi.mock('$lib/features/onboarding/onboarding-screens', () => ({
	showIncompleteBanner: () => false,
}));
vi.mock('$lib/app/stores/company-identity.svelte', () => ({
	companyIdentity: { name: '', load: vi.fn(), clear: vi.fn() },
}));
vi.mock('$lib/shared/utils/tab-title', () => ({ watchTabTitle: vi.fn() }));
vi.mock('$lib/features/admin-backup/backup-schedule.svelte', () => ({
	backupScheduleState: {},
	refreshBackupScheduleState: vi.fn(),
}));
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	acknowledgeNotices: vi.fn(),
	getNotices: vi.fn(() => Promise.resolve([])),
}));
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: vi.fn(() => Promise.resolve({})),
}));
vi.mock('$app/state', () => ({ page: { url: { pathname: '/' } } }));
// Fusion de la 0.22.0 dans l'Epic 56 (revue d'intégration, F1 et F2-1) : la coque installe le module de *Retour*
// (56-2, `installReturnScroll`), qui s'abonne aux rappels de navigation ; elle ne monte que le dialogue de la garde
// des modifications non enregistrées (56-3), la garde elle-même étant posée par les pages.
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { info: vi.fn(), error: vi.fn(), success: vi.fn() } }));

import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));

describe('coque (app) — placeholder et pied de page traduits', () => {
	beforeEach(() => {
		document.body.innerHTML = '';
	});

	it('le placeholder de recherche passe par layout-search-placeholder', () => {
		const { container } = render(Layout, { props: { children } });
		const champ = container.querySelector<HTMLInputElement>('input[type="search"]');
		expect(champ?.getAttribute('placeholder')).toBe('⟦layout-search-placeholder⟧');
	});

	it('le pied de page passe par layout-footer-disclaimer, avec la version', () => {
		const { container } = render(Layout, { props: { children } });
		const pied = container.querySelector('footer');
		expect(pied?.textContent).toContain('⟦layout-footer-disclaimer {"version":"9.9.9"}⟧');
		expect(pied?.textContent).not.toContain('Logiciel libre');
		expect(pied?.textContent).not.toContain('fiduciaire');
	});
});
