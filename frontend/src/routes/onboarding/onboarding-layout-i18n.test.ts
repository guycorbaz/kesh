// Story 58-4 (#861, AC3) — le pied de page du layout d'onboarding passe par `i18nMsg`
// (`layout-footer-disclaimer`, la clé de la coque `(app)` : un seul texte pour les deux
// layouts). `i18nMsg` est simulé par une marque, arguments compris.
import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, _fallback: string, args?: Record<string, string | number>) =>
		`⟦${key}${args ? ' ' + JSON.stringify(args) : ''}⟧`,
	loadI18nMessages: vi.fn(),
}));
vi.mock('$lib/shared/utils/app-version.svelte', () => ({
	appVersion: { value: '9.9.9' },
}));

import Layout from './+layout.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>contenu</p>' }));

describe('layout d’onboarding — pied de page traduit', () => {
	it('passe par layout-footer-disclaimer, avec la version', () => {
		const { container } = render(Layout, { props: { children } });
		const pied = container.querySelector('footer');
		expect(pied?.textContent).toContain('⟦layout-footer-disclaimer {"version":"9.9.9"}⟧');
		expect(pied?.textContent).not.toContain('Logiciel libre');
	});
});
