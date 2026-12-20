// Story 85-4b (AC-19 ; revue de code P1, M3) — le panneau de page : titre et marges de la charte
// (DE1, DE2), focus au premier champ (FO10), Échap qui ferme sauf si un champ l'a consommé (TE5).

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';

import PagePanel from './page-panel.svelte';

const children = createRawSnippet(() => ({
	render: () => '<form><input data-testid="premier" /><input data-testid="second" /></form>',
}));

function monter(onclose = vi.fn()) {
	const r = render(PagePanel, { props: { title: 'Nouvel article', testid: 'panneau', onclose, children } });
	return { ...r, onclose };
}

describe('PagePanel', () => {
	it('titre de section en 20 px demi-gras, espacements des variables du mode (DE1, DE2)', () => {
		const { getByTestId } = monter();
		const panneau = getByTestId('panneau');
		const titre = document.getElementById('panneau-title')!;
		expect(titre.tagName).toBe('H2');
		expect(titre.className).toContain('text-xl');
		expect(titre.className).toContain('font-semibold');
		expect(titre.getAttribute('style')).toContain('var(--kesh-gap)');
		expect(panneau.getAttribute('style')).toContain('var(--kesh-padding)');
		expect(panneau.getAttribute('style')).toContain('var(--kesh-section-margin)');
		// Aucune marge ni espacement propres (DE1).
		expect(panneau.className).not.toMatch(/\b(p|m[btxy]?)-\d/);
		expect(titre.className).not.toMatch(/\bm[btxy]?-\d/);
		expect(panneau.getAttribute('aria-labelledby')).toBe('panneau-title');
	});

	it('le focus va au premier champ à l’ouverture (FO10)', async () => {
		const { getByTestId } = monter();
		await tick();
		await tick();
		expect(document.activeElement).toBe(getByTestId('premier'));
	});

	it('Échap ferme le panneau', async () => {
		const { getByTestId, onclose } = monter();
		await fireEvent.keyDown(getByTestId('second'), { key: 'Escape' });
		expect(onclose).toHaveBeenCalledTimes(1);
	});

	it('Échap déjà consommé par un champ (liste ouverte) : le panneau reste ouvert', async () => {
		const { getByTestId, onclose } = monter();
		const champ = getByTestId('second');
		champ.addEventListener('keydown', (e) => e.preventDefault());
		await fireEvent.keyDown(champ, { key: 'Escape' });
		expect(onclose).not.toHaveBeenCalled();
	});
});
