/**
 * Story 98-4 (#1976, règle D3) — `IconLink` : un vrai lien, nommé, dont la bulle d'aide dit le nom au
 * survol et au focus (AC6, AC8). L'infobulle de `bits-ui` est montée pour de bon.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { IconLink } from './index';

vi.stubGlobal(
	'ResizeObserver',
	class {
		observe() {}
		unobserve() {}
		disconnect() {}
	},
);

afterEach(() => cleanup());

const NOM = 'Voir la facture FF-2026-001';

function rendre() {
	const { container } = render(IconLink, {
		props: {
			href: '/supplier-invoices/7',
			label: NOM,
			'data-testid': 'ouvrir',
			children: createRawSnippet(() => ({ render: () => '<svg aria-hidden="true"></svg>' })),
		},
	});
	return container.querySelector('[data-testid="ouvrir"]') as HTMLElement;
}

const bulle = () => document.querySelector('[data-slot="tooltip-content"]');

describe('IconLink', () => {
	it('rend une ancre nommée, avec son icône, sans type de bouton', () => {
		const lien = rendre();
		expect(lien.tagName).toBe('A');
		expect(lien.getAttribute('href')).toBe('/supplier-invoices/7');
		expect(lien.getAttribute('aria-label')).toBe(NOM);
		expect(lien.querySelector('svg')).not.toBeNull();
		expect(lien.hasAttribute('type')).toBe(false);
	});

	it('la bulle dit le nom au focus, sans le faire lire deux fois (aucun aria-describedby)', async () => {
		const lien = rendre();
		expect(bulle()).toBeNull();
		await fireEvent.focus(lien);
		await waitFor(() => expect(bulle()?.textContent?.trim()).toBe(NOM));
		expect(lien.hasAttribute('aria-describedby')).toBe(false);
		expect(lien.hasAttribute('type')).toBe(false);
	});
});
