/**
 * Story 98-4 (#1974, #1975) — `ui/table` : en-têtes `scope="col"` (AC1) et en-tête triable (AC2).
 * Le bouton natif donne Tab, Entrée et Espace ; jsdom ne les joue pas, `invoices.spec.ts` le fait.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { Body, Cell, Head, Header, Row, SortHead } from './index';

afterEach(() => cleanup());

const texte = (t: string) => createRawSnippet(() => ({ render: () => `<span>${t}</span>` }));

function trier(props: Record<string, unknown> = {}) {
	const onsort = vi.fn();
	const { container } = render(SortHead, {
		props: { direction: null, onsort, children: texte('Total TTC'), 'data-testid': 'tri', ...props } as never,
	});
	const th = container.querySelector('th') as HTMLElement;
	return { onsort, th, bouton: th.querySelector('button') as HTMLButtonElement };
}

describe('Table.Head', () => {
	it('porte scope="col", qu’un scope reçu remplace', () => {
		const a = render(Head, { props: { children: texte('Date') } });
		expect(a.container.querySelector('th')?.getAttribute('scope')).toBe('col');
		cleanup();
		const b = render(Head, { props: { scope: 'row', children: texte('Date') } });
		expect(b.container.querySelector('th')?.getAttribute('scope')).toBe('row');
	});
});

describe('Table.Row et Table.Header — le survol', () => {
	it('AC9 — la hauteur d’une ligne suit le mode (48 px Guidé, 36 px Expert) ; la cellule est en py-1, l’en-tête sans hauteur propre', () => {
		const ligne = render(Row, { props: {} }).container.querySelector('tr') as HTMLElement;
		expect([...ligne.classList]).toContain('h-(--kesh-table-row-height)');
		const cellule = render(Cell, { props: {} }).container.querySelector('td') as HTMLElement;
		expect([...cellule.classList]).toEqual(expect.arrayContaining(['px-2', 'py-1']));
		expect([...cellule.classList]).not.toContain('p-2');
		const tete = render(Head, { props: { children: texte('Date') } }).container.querySelector('th') as HTMLElement;
		expect([...tete.classList].filter((c) => /^h-/.test(c))).toEqual([]);
	});

	it('une ligne survolée prend bg-surface-hover ; la ligne d’en-tête ne réagit pas', () => {
		const ligne = render(Row, { props: {} }).container.querySelector('tr') as HTMLElement;
		expect([...ligne.classList].filter((c) => c.startsWith('hover:'))).toEqual(['hover:bg-surface-hover']);
		const tete = render(Header, { props: {} }).container.querySelector('thead') as HTMLElement;
		expect([...tete.classList]).toContain('[&_tr]:hover:bg-transparent');
		const corps = render(Body, { props: {} }).container.querySelector('tbody') as HTMLElement;
		expect(corps.className).not.toContain('hover:');
	});
});

describe('Table.SortHead', () => {
	it.each([
		['asc', 'ascending'],
		['desc', 'descending'],
		[null, 'none'],
	])('direction %s : aria-sort="%s" sur le <th scope="col">', (direction, attendu) => {
		const { th } = trier({ direction });
		expect(th.getAttribute('aria-sort')).toBe(attendu);
		expect(th.getAttribute('scope')).toBe('col');
	});

	it('un bouton natif, nommé par le libellé seul, qui porte le data-testid', () => {
		const { th, bouton } = trier({ direction: 'asc' });
		expect(bouton.getAttribute('type')).toBe('button');
		expect(bouton.textContent?.trim()).toBe('Total TTC');
		expect(bouton.getAttribute('aria-label')).toBeNull();
		expect(bouton.dataset.testid).toBe('tri');
		expect(th.dataset.testid).toBeUndefined();
	});

	it('une icône décorative dans les trois états, une par état', () => {
		const icones = ['asc', 'desc', null].map((direction) => {
			const svg = trier({ direction }).bouton.querySelectorAll('svg');
			expect(svg.length).toBe(1);
			expect(svg[0].getAttribute('aria-hidden')).toBe('true');
			const dessin = svg[0].innerHTML;
			cleanup();
			return dessin;
		});
		expect(new Set(icones).size).toBe(3);
	});

	it('un clic appelle onsort une fois', async () => {
		const { onsort, bouton } = trier();
		await fireEvent.click(bouton);
		expect(onsort).toHaveBeenCalledTimes(1);
	});

	it('le bouton reste le même nœud quand le sens change (le focus ne se perd pas)', async () => {
		const props = { direction: null, onsort: vi.fn(), children: texte('Date') };
		const { container, rerender } = render(SortHead, { props: props as never });
		const avant = container.querySelector('button') as HTMLButtonElement;
		avant.focus();
		await rerender({ direction: 'desc' } as never);
		expect(container.querySelector('button')).toBe(avant);
		expect(document.activeElement).toBe(avant);
	});

	it('la zone du bouton couvre la cellule, sans onclick sur le <th> (rendu : invoices.spec.ts)', async () => {
		const { th, bouton, onsort } = trier();
		expect([...th.classList]).toContain('relative');
		expect([...bouton.classList]).toEqual(expect.arrayContaining(['after:absolute', 'after:inset-0']));
		expect([...bouton.classList]).not.toContain('relative');
		await fireEvent.click(th);
		expect(onsort).not.toHaveBeenCalled();
	});

	it('à droite : le <th> s’aligne à droite et l’icône passe avant le libellé', () => {
		const gauche = trier();
		expect([...gauche.th.classList]).toContain('text-left');
		expect([...gauche.bouton.classList]).not.toContain('flex-row-reverse');
		cleanup();
		const droite = trier({ align: 'right' });
		expect([...droite.th.classList]).toContain('text-right');
		expect([...droite.th.classList]).not.toContain('text-left');
		expect([...droite.bouton.classList]).toContain('flex-row-reverse');
	});
});
