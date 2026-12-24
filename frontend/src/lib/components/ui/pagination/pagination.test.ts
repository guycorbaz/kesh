/**
 * Story 98-3 (#1973) — `Pagination` : le nombre d'éléments, la plage « 51–100 sur 120 » et
 * les deux boutons (AC3 à AC5, AC7). `i18nMsg` est simulé par une MARQUE (`⟦clé args⟧`) : un
 * texte resté littéral ne porterait pas la marque, et le composant qui ne monte pas ne rend rien.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, _fallback: string, args?: Record<string, string | number>) =>
		`⟦${key}${args ? ' ' + JSON.stringify(args) : ''}⟧`,
}));

import { Pagination } from './index';

afterEach(() => cleanup());

function rendre(total: number, offset: number, limit = 50, extra: Record<string, unknown> = {}) {
	const onoffset = vi.fn();
	const { container, rerender } = render(Pagination, {
		props: { total, offset, limit, count: `${total} factures`, onoffset, ...extra },
	});
	const boutons = [...container.querySelectorAll('button')] as HTMLButtonElement[];
	return {
		container,
		rerender,
		onoffset,
		nav: container.querySelector('nav'),
		boutons,
		prev: boutons.find((b) => b.textContent?.includes('common-previous')),
		next: boutons.find((b) => b.textContent?.includes('common-next')),
		texte: container.textContent ?? '',
	};
}

const plage = (from: number, to: number, total: number) =>
	`⟦common-pagination-range {"from":${from},"to":${to},"total":${total}}⟧`;

describe('Pagination — plusieurs pages (AC3)', () => {
	it('120 éléments, page 1 : nombre, plage 1–50, navigation nommée, Précédent éteint', () => {
		const r = rendre(120, 0);
		expect(r.texte).toContain('120 factures');
		expect(r.texte).toContain(plage(1, 50, 120));
		expect(r.nav?.getAttribute('aria-label')).toBe('⟦common-pagination⟧');
		expect(r.prev?.disabled).toBe(true);
		expect(r.prev?.hasAttribute('disabled')).toBe(true);
		expect(r.next?.disabled).toBe(false);
		expect(r.boutons.length).toBe(2);
	});

	it('page du milieu : plage 51–100, les deux boutons actifs', () => {
		const r = rendre(120, 50);
		expect(r.texte).toContain(plage(51, 100, 120));
		expect(r.prev?.disabled).toBe(false);
		expect(r.next?.disabled).toBe(false);
	});

	it('dernière page : plage 101–120 (to = total), Suivant éteint', () => {
		const r = rendre(120, 100);
		expect(r.texte).toContain(plage(101, 120, 120));
		expect(r.next?.disabled).toBe(true);
		expect(r.prev?.disabled).toBe(false);
	});

	it('onoffset reçoit 50, puis 100 en avant, puis 50 et 0 en arrière', async () => {
		const a = rendre(120, 0);
		await fireEvent.click(a.next!);
		expect(a.onoffset).toHaveBeenLastCalledWith(50);
		cleanup();
		const b = rendre(120, 50);
		await fireEvent.click(b.next!);
		expect(b.onoffset).toHaveBeenLastCalledWith(100);
		await fireEvent.click(b.prev!);
		expect(b.onoffset).toHaveBeenLastCalledWith(0);
		cleanup();
		const c = rendre(120, 100);
		await fireEvent.click(c.prev!);
		expect(c.onoffset).toHaveBeenLastCalledWith(50);
	});

	it('Précédent ne passe jamais sous 0 (AC5) ; aux extrémités, le bouton est éteint par l’attribut natif', async () => {
		const r = rendre(120, 20);
		await fireEvent.click(r.prev!);
		expect(r.onoffset).toHaveBeenLastCalledWith(0);
		cleanup();
		// Un bouton `disabled` ne reçoit aucun clic d'un navigateur : l'attribut seul le garantit (jsdom
		// laisse passer un clic simulé, d'où l'absence de clic ici).
		expect(rendre(120, 100).next?.hasAttribute('disabled')).toBe(true);
		cleanup();
		expect(rendre(120, 0).prev?.hasAttribute('disabled')).toBe(true);
	});

	it('total multiple de limit (100 sur 2 pages) : Suivant éteint exactement à la dernière page', () => {
		expect(rendre(100, 0).next?.disabled).toBe(false);
		cleanup();
		const r = rendre(100, 50);
		expect(r.texte).toContain(plage(51, 100, 100));
		expect(r.next?.disabled).toBe(true);
	});

	it('limit + 1 éléments : la navigation apparaît, la plage dit 1–limit', () => {
		const r = rendre(51, 0);
		expect(r.nav).not.toBeNull();
		expect(r.texte).toContain(plage(1, 50, 51));
		expect(r.next?.disabled).toBe(false);
	});

	it('les textes fixes viennent du composant : common-previous, common-next, common-pagination', () => {
		const r = rendre(120, 50);
		expect(r.prev?.textContent?.trim()).toBe('⟦common-previous⟧');
		expect(r.next?.textContent?.trim()).toBe('⟦common-next⟧');
		expect(r.nav?.getAttribute('aria-label')).toBe('⟦common-pagination⟧');
	});
});

describe('Pagination — une seule page (AC4)', () => {
	it.each([0, 1, 50])('total %i, offset 0, limit 50 : le nombre seul, ni plage ni bouton ni navigation', (total) => {
		const r = rendre(total, 0);
		expect(r.texte).toContain(`${total} factures`);
		expect(r.texte).not.toContain('common-pagination-range');
		expect(r.boutons.length).toBe(0);
		expect(r.nav).toBeNull();
	});
});

describe('Pagination — offset hors borne (AC5)', () => {
	it('total 0 avec offset 50 (échec de chargement) : aucune plage, les boutons restent, Précédent actif', () => {
		const r = rendre(0, 50);
		expect(r.texte).not.toContain('common-pagination-range');
		expect(r.nav).not.toBeNull();
		expect(r.prev?.disabled).toBe(false);
		expect(r.next?.disabled).toBe(true);
	});

	it('offset au-delà du total (500 sur 120) : aucune plage, Précédent actif', () => {
		const r = rendre(120, 500);
		expect(r.texte).not.toContain('common-pagination-range');
		expect(r.prev?.disabled).toBe(false);
		expect(r.next?.disabled).toBe(true);
	});
});

describe('Pagination — data-testid déduits', () => {
	it('data-testid="liste" donne liste-count, liste-prev et liste-next', () => {
		const r = rendre(120, 0, 50, { 'data-testid': 'liste' });
		expect(r.container.querySelector('[data-testid="liste-count"]')?.textContent?.trim()).toBe(
			'120 factures',
		);
		expect(r.container.querySelector('[data-testid="liste-prev"]')).toBe(r.prev);
		expect(r.container.querySelector('[data-testid="liste-next"]')).toBe(r.next);
	});

	it('sans data-testid : aucun attribut data-testid dans le rendu', () => {
		expect(rendre(120, 0).container.querySelector('[data-testid]')).toBeNull();
	});

	it('à une seule page, le compteur garde son data-testid', () => {
		const r = rendre(3, 0, 20, { 'data-testid': 'liste' });
		expect(r.container.querySelector('[data-testid="liste-count"]')?.textContent?.trim()).toBe(
			'3 factures',
		);
		expect(r.container.querySelector('[data-testid="liste-prev"]')).toBeNull();
	});
});

describe('Pagination — le focus ne se perd pas quand son bouton s’éteint (Story 114-5, #2063)', () => {
	it('Suivant focalisé, dernière page atteinte : le focus passe sur Précédent', async () => {
		const r = rendre(120, 50);
		r.next!.focus();
		expect(document.activeElement).toBe(r.next);
		await r.rerender({ offset: 100 });
		expect(r.next!.disabled).toBe(true);
		expect(document.activeElement).toBe(r.prev);
	});

	it('Précédent focalisé, première page atteinte : le focus passe sur Suivant', async () => {
		const r = rendre(120, 50);
		r.prev!.focus();
		await r.rerender({ offset: 0 });
		expect(r.prev!.disabled).toBe(true);
		expect(document.activeElement).toBe(r.next);
	});

	it('Suivant focalisé et toujours actif : le focus ne bouge pas', async () => {
		const r = rendre(170, 0);
		r.next!.focus();
		await r.rerender({ offset: 50 });
		expect(r.next!.disabled).toBe(false);
		expect(document.activeElement).toBe(r.next);
	});

	it('focus hors de la pagination (champ de filtre) : la dernière page atteinte ne le vole pas', async () => {
		const r = rendre(120, 50);
		const champ = document.createElement('input');
		document.body.appendChild(champ);
		try {
			champ.focus();
			expect(document.activeElement).toBe(champ);
			await r.rerender({ offset: 100 });
			expect(r.next!.disabled).toBe(true);
			expect(document.activeElement).toBe(champ);
		} finally {
			champ.remove();
		}
	});

	it('la liste repasse à une seule page : les boutons disparaissent, le focus ne va sur aucun', async () => {
		// Les deux boutons éteints à la fois, c'est une seule page : ils ne sont plus rendus.
		const r = rendre(120, 50);
		r.next!.focus();
		await r.rerender({ total: 30, offset: 0 });
		expect(r.container.querySelectorAll('button')).toHaveLength(0);
		expect(document.activeElement).not.toBe(r.prev);
		expect(document.activeElement).not.toBe(r.next);
	});
});
