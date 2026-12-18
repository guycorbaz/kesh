// Story 94-1 (#1727, D2) — l'`aria-label` du conteneur des notifications (`Toaster` de
// svelte-sonner) vient de la clé `common-notifications`, non du « Notifications alt+T » anglais
// de la bibliothèque (qui ajoute seule le suffixe du raccourci).
// Story 98-7 (#1893, AC2, AC3, AC8) — le bouton de fermeture d'une erreur est nommé par
// `common-close`, l'icône d'erreur porte le texte masqué `common-error-label` (avant le titre),
// le toast d'erreur est `aria-live="assertive"` et reste après 60 s ; une réussite n'a ni l'un ni l'autre.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';
import { toast } from 'svelte-sonner';

vi.mock('$lib/app/stores/session-idle.svelte', () => ({
	sessionIdle: { start: vi.fn(), stop: vi.fn(), stayActive: vi.fn(), warningRemainingMs: null }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => {
	const de: Record<string, string> = {
		'common-notifications': 'Benachrichtigungen',
		'common-close': 'Schliessen',
		'common-error-label': 'Fehler:'
	};
	return {
		i18nMsg: (key: string, f: string) => de[key] ?? f,
		loadI18nMessages: vi.fn()
	};
});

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
	afterEach(() => {
		toast.dismiss();
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('le conteneur des notifications est nommé par common-notifications', async () => {
		const { container } = render(Layout, { props: { children } });
		await tick();
		const sections = Array.from(container.ownerDocument.querySelectorAll('section[aria-label]'));
		const noms = sections.map((s) => s.getAttribute('aria-label'));
		expect(noms.some((n) => n?.startsWith('Benachrichtigungen'))).toBe(true);
		expect(noms.some((n) => n?.startsWith('Notifications'))).toBe(false);
	});

	it('une erreur : bouton « Schliessen », texte masqué « Fehler: » avant le titre, assertive, durable (Story 98-7)', async () => {
		vi.useFakeTimers();
		render(Layout, { props: { children } });
		await tick();
		toast.error('Die Daten wurden geändert.');
		toast.success('Gespeichert');
		await vi.advanceTimersByTimeAsync(60_000);
		await tick();

		const erreur = document.querySelector('[data-sonner-toast][data-type="error"]');
		expect(erreur).not.toBeNull();
		expect(erreur?.getAttribute('aria-live')).toBe('assertive');
		const bouton = erreur?.querySelector('[data-close-button]');
		expect(bouton?.getAttribute('aria-label')).toBe('Schliessen');

		const masque = erreur?.querySelector('[data-icon] .sr-only');
		expect(masque?.textContent).toBe('Fehler:');
		const titre = erreur?.querySelector('[data-title]');
		expect(titre?.textContent).toContain('Die Daten wurden geändert.');
		// Le texte masqué précède le titre dans le DOM.
		expect(
			masque!.compareDocumentPosition(titre!) & Node.DOCUMENT_POSITION_FOLLOWING
		).toBeTruthy();

		// La réussite est partie, et n'avait ni texte masqué ni assertive.
		expect(document.querySelector('[data-sonner-toast][data-type="success"]')).toBeNull();
	});

	it('une réussite n’a ni « Fehler: » ni aria-live assertive', async () => {
		render(Layout, { props: { children } });
		await tick();
		toast.success('Gespeichert');
		await tick();
		const ok = document.querySelector('[data-sonner-toast][data-type="success"]');
		expect(ok).not.toBeNull();
		expect(ok?.getAttribute('aria-live')).not.toBe('assertive');
		expect(ok?.querySelector('.sr-only')).toBeNull();
	});
});
