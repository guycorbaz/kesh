/**
 * Story 98-3 (#1973) — `EmptyState` : le bloc calme d'une liste vide (AC6). Le texte vient de
 * la page, rendu à l'octet ; le composant n'ajoute ni titre, ni icône, ni bouton.
 * Story 80-3 (#2239, charte TA5) — l'emplacement facultatif `action`, sous le texte.
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import Hote from './EmptyStateHost.test.svelte';

afterEach(() => cleanup());

function rendre(texte: string, props: Record<string, unknown> = {}) {
	const { container } = render(Hote, { props: { texte, ...props } });
	return container.firstElementChild as HTMLElement;
}

describe('EmptyState — la forme et le texte (AC6)', () => {
	it('le texte est rendu à l’octet, sans blanc ajouté', () => {
		const t = 'Aucune facture ne correspond à « Müller & Fils ».';
		expect(rendre(t).textContent).toBe(t);
	});

	it('bloc calme à bord pointillé, classes en toutes lettres', () => {
		expect([...rendre('x').classList].sort()).toEqual(
			[
				'rounded-lg',
				'border',
				'border-dashed',
				'border-input',
				'bg-surface-alt',
				'px-6',
				'py-10',
				'text-center',
				'text-sm',
				'text-text-muted',
			].sort(),
		);
	});

	it('transmet data-testid ; une classe reçue est ignorée', () => {
		const el = rendre('x', { 'data-testid': 'projects-empty', class: 'p-0 text-red-500' });
		expect(el.getAttribute('data-testid')).toBe('projects-empty');
		expect([...el.classList]).not.toContain('p-0');
		expect([...el.classList]).not.toContain('text-red-500');
		expect([...el.classList]).toContain('border-dashed');
	});

	it('sans `action` : ni titre, ni icône, ni bouton, ni enveloppe vide', () => {
		const el = rendre('x');
		expect(el.querySelector('h1,h2,h3,svg,button,a,img')).toBeNull();
		expect(el.children.length).toBe(0);
	});

	it('`action` : rendue une fois, après le texte (80-3)', () => {
		const el = rendre('Aucun bail.', { avecAction: true });
		const actions = el.querySelectorAll('[data-testid="vide-action"]');
		expect(actions.length).toBe(1);
		expect(el.textContent?.trim().startsWith('Aucun bail.')).toBe(true);
		expect(el.lastElementChild?.contains(actions[0])).toBe(true);
	});
});
