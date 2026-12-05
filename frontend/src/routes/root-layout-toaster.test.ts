// Story 94-1 (#1727, D2) — l'`aria-label` du conteneur des notifications (`Toaster` de
// svelte-sonner) vient de la clé `common-notifications`, non du « Notifications alt+T » anglais
// de la bibliothèque (qui ajoute seule le suffixe du raccourci).

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';

vi.mock('$lib/app/stores/session-idle.svelte', () => ({
	sessionIdle: { start: vi.fn(), stop: vi.fn(), stayActive: vi.fn(), warningRemainingMs: null }
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, f: string) => (key === 'common-notifications' ? 'Benachrichtigungen' : f),
	loadI18nMessages: vi.fn()
}));

import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));

describe('layout racine — Toaster traduit (Story 94-1, #1727)', () => {
	beforeEach(() => {
		vi.stubGlobal(
			'matchMedia',
			vi.fn().mockReturnValue({
				matches: false,
				addEventListener: () => {},
				removeEventListener: () => {}
			})
		);
		vi.stubGlobal(
			'fetch',
			vi.fn().mockResolvedValue({ ok: true, json: () => Promise.resolve({ db: true }) })
		);
	});
	afterEach(() => vi.unstubAllGlobals());

	it('le conteneur des notifications est nommé par common-notifications', async () => {
		const { container } = render(Layout, { props: { children } });
		await tick();
		const sections = Array.from(container.ownerDocument.querySelectorAll('section[aria-label]'));
		const noms = sections.map((s) => s.getAttribute('aria-label'));
		expect(noms.some((n) => n?.startsWith('Benachrichtigungen'))).toBe(true);
		expect(noms.some((n) => n?.startsWith('Notifications'))).toBe(false);
	});
});
