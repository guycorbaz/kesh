// Story 56-5 (AC-1) — le lien vers une écriture : `href` (avec ou sans `lineId`), classe, `data-testid`.
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';

import EntryLink from './EntryLink.svelte';
import { LINK_CLASS } from './link-class';

describe('EntryLink (56-5, AC-1)', () => {
	it('sans `lineId` : `/journal-entries/<id>`, le texte pour nom accessible, sans titre', () => {
		const { getByRole } = render(EntryLink, { entryId: 42, label: '#12' });
		const a = getByRole('link', { name: '#12' });
		expect(a.getAttribute('href')).toBe('/journal-entries/42');
		// D9 : pas de titre.
		expect(a.hasAttribute('title')).toBe(false);
	});

	it('avec `lineId` : `?lineId=<n>` en fin', () => {
		const { getByRole } = render(EntryLink, { entryId: 42, label: '12', lineId: 7 });
		// Mutation : `lineId` ignoré → rouge.
		expect(getByRole('link').getAttribute('href')).toBe('/journal-entries/42?lineId=7');
	});

	it('`lineId` nul : omis', () => {
		const { getByRole } = render(EntryLink, { entryId: 42, label: '12', lineId: null });
		expect(getByRole('link').getAttribute('href')).toBe('/journal-entries/42');
	});

	it('`lineId` invalide (0, négatif, non entier, au-delà du sûr) : omis', () => {
		for (const lineId of [0, -3, 1.5, Number.MAX_SAFE_INTEGER + 1, Number.NaN]) {
			const { getByRole, unmount } = render(EntryLink, { entryId: 42, label: '12', lineId });
			// Mutation : `lineId != null` au lieu de l'entier positif sûr → rouge.
			expect(getByRole('link').getAttribute('href')).toBe('/journal-entries/42');
			unmount();
		}
	});

	it('classe par défaut `LINK_CLASS`, et classe passée', () => {
		const a = render(EntryLink, { entryId: 1, label: '1' });
		// Mutation : une autre classe par défaut → rouge.
		expect(a.getByRole('link').getAttribute('class')).toBe(LINK_CLASS);
		a.unmount();
		const b = render(EntryLink, { entryId: 1, label: '1', linkClass: 'text-primary underline' });
		expect(b.getByRole('link').getAttribute('class')).toBe('text-primary underline');
	});

	it('`data-testid` sur le lien', () => {
		const { getByTestId } = render(EntryLink, { entryId: 3, label: '3', testId: 'lien-3' });
		expect(getByTestId('lien-3').tagName).toBe('A');
	});

	it('`onclick` facultatif : appelé avec l’événement du clic', async () => {
		const onclick = vi.fn((e: MouseEvent) => e.preventDefault());
		const { getByRole } = render(EntryLink, { entryId: 3, label: '3', onclick });
		await fireEvent.click(getByRole('link'));
		expect(onclick).toHaveBeenCalledTimes(1);
		expect(onclick.mock.calls[0][0]).toBeInstanceOf(MouseEvent);
	});

	it('74-4a (AC-10) : `newTab` — `target="_blank"`, `rel="noopener"`, mention lue ; sans, aucun des deux', () => {
		const { getAllByRole } = render(EntryLink, { entryId: 42, label: 'Loyer', newTab: true });
		const a = getAllByRole('link')[0];
		// Mutation : `newTab` ignoré → rouge.
		expect(a.getAttribute('target')).toBe('_blank');
		expect(a.getAttribute('rel')).toBe('noopener');
		expect(a.querySelector('.sr-only')?.textContent).toContain("(s'ouvre dans un nouvel onglet)");
		const b = render(EntryLink, { entryId: 43, label: 'Vente' }).getAllByRole('link').at(-1)!;
		expect(b.hasAttribute('target')).toBe(false);
		expect(b.hasAttribute('rel')).toBe(false);
		expect(b.textContent).toBe('Vente');
	});
});
