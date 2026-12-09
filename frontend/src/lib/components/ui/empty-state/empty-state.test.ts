/**
 * Story 98-3 (#1973) — `EmptyState` : le bloc calme d'une liste vide (AC6). Le texte vient de
 * la page, rendu à l'octet ; le composant n'ajoute ni titre, ni icône, ni bouton.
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
				'border-border',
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

	it('ni titre, ni icône, ni bouton', () => {
		const el = rendre('x');
		expect(el.querySelector('h1,h2,h3,svg,button,a,img')).toBeNull();
	});
});
