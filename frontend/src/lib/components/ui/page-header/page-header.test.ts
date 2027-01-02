/**
 * Story 98-3 (#1973) — `PageHeader` : le titre de page de même forme (AC1, AC2). Un seul `<h1>`
 * dans un `<header>`, l'aide sous le titre, le bouton principal à droite sur la même ligne.
 * Les classes se lisent en toutes lettres : Tailwind ne voit pas une classe assemblée.
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import Hote from './PageHeaderHost.test.svelte';

afterEach(() => cleanup());

function rendre(props: Record<string, unknown> = {}) {
	const { container } = render(Hote, { props: { title: 'Factures fournisseurs', ...props } });
	return container;
}

describe('PageHeader — le titre (AC1)', () => {
	it('un seul <h1>, dans un <header>, de classe text-2xl font-semibold text-text', () => {
		const c = rendre();
		const h1 = c.querySelectorAll('h1');
		expect(h1.length).toBe(1);
		expect(h1[0].closest('header')).not.toBeNull();
		expect([...h1[0].classList].sort()).toEqual(['font-semibold', 'text-2xl', 'text-text']);
	});

	it('le titre est écrit tel quel, sans blanc ajouté', () => {
		expect(rendre({ title: 'Teilweise bezahlte Rechnungen' }).querySelector('h1')?.textContent).toBe(
			'Teilweise bezahlte Rechnungen',
		);
	});

	it('une ligne : le titre se resserre (min-w-0), un écart gap-4, pas de flex-wrap', () => {
		const c = rendre({ avecActions: true });
		const header = c.querySelector('header') as HTMLElement;
		expect([...header.classList].sort()).toEqual(
			['mb-6', 'flex', 'items-center', 'justify-between', 'gap-4'].sort(),
		);
		expect([...header.classList]).not.toContain('flex-wrap');
		const bloc = c.querySelector('h1')?.parentElement as HTMLElement;
		expect(bloc.parentElement).toBe(header);
		expect([...bloc.classList]).toContain('min-w-0');
	});
});

describe('PageHeader — l’aide et l’action (AC2)', () => {
	it('sans aide : aucun <p>', () => {
		expect(rendre().querySelector('p')).toBeNull();
	});

	it('avec aide : un <p> text-sm text-text-muted sous le titre, texte à l’octet', () => {
		const c = rendre({ description: 'Regroupez vos dépenses par compte analytique.' });
		const p = c.querySelector('p') as HTMLElement;
		expect(p.textContent).toBe('Regroupez vos dépenses par compte analytique.');
		expect([...p.classList].sort()).toEqual(['text-sm', 'text-text-muted']);
		expect(p.parentElement).toBe(c.querySelector('h1')?.parentElement);
		expect(c.querySelector('h1')?.nextElementSibling).toBe(p);
	});

	it('sans action : le <header> ne porte que le bloc du titre', () => {
		expect((rendre().querySelector('header') as HTMLElement).children.length).toBe(1);
	});

	it('avec action : le bouton est dans le <header>, après le titre, à droite', () => {
		const c = rendre({ avecActions: true });
		const header = c.querySelector('header') as HTMLElement;
		const bouton = c.querySelector('[data-testid="action-principale"]') as HTMLElement;
		expect(header.contains(bouton)).toBe(true);
		expect(header.children.length).toBe(2);
		expect(header.children[1].contains(bouton)).toBe(true);
		expect(header.children[0].contains(bouton)).toBe(false);
		expect([...header.children[1].classList]).toContain('shrink-0');
	});

	it('transmet un data-*, mais une classe reçue ne change pas la forme (sonde)', () => {
		const c = rendre({ 'data-testid': 'entete', class: 'flex-wrap hidden' });
		const header = c.querySelector('header') as HTMLElement;
		expect(header.getAttribute('data-testid')).toBe('entete');
		expect([...header.classList]).not.toContain('flex-wrap');
		expect([...header.classList]).not.toContain('hidden');
		expect([...header.classList]).toContain('justify-between');
	});
});

describe('PageHeader — la pastille d’état (80-3)', () => {
	it('`status` : à côté du titre, hors du <h1>, avant l’aide ; un seul <h1>', () => {
		const c = rendre({ avecStatut: true, description: 'Aide' });
		const h1 = c.querySelectorAll('h1');
		const statut = c.querySelector('[data-testid="statut"]') as HTMLElement;
		expect(h1.length).toBe(1);
		expect(h1[0].textContent).toBe('Factures fournisseurs');
		expect(h1[0].contains(statut)).toBe(false);
		const suit = (a: Element, b: Element) =>
			Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
		expect(suit(h1[0], statut)).toBe(true);
		expect(suit(statut, c.querySelector('p') as HTMLElement)).toBe(true);
		// Dans le bloc du titre, non dans celui des boutons.
		expect((c.querySelector('header') as HTMLElement).children.length).toBe(1);
	});
});
