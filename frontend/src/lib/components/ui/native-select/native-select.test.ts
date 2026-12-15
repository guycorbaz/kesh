/**
 * Story 98-5 (#1977) — `NativeSelect` : le `<select>` natif habillé comme `Input` (C-3, AC9).
 * ⚠️ jsdom ne charge pas la feuille Tailwind : la HAUTEUR identique à `Input` se mesure au E2E ;
 * ici on prouve que les deux composants partagent la MÊME chaîne de classes (une seule source).
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import Hote from './NativeSelectHost.test.svelte';
import { INPUT_CLASSES } from '../input/input-classes';

afterEach(() => cleanup());

function monter(props: Record<string, unknown> = {}) {
	const r = render(Hote, { props });
	return { ...r, select: r.getByTestId('liste') as HTMLSelectElement };
}

describe('NativeSelect (AC9)', () => {
	it('est un vrai <select> natif portant le data-slot du composant', () => {
		const { select } = monter();
		expect(select.tagName).toBe('SELECT');
		expect(select.getAttribute('data-slot')).toBe('native-select');
	});

	it('son chevron est présent et aria-hidden', () => {
		const { container } = monter();
		const svg = container.querySelector('svg');
		expect(svg).not.toBeNull();
		expect(svg?.getAttribute('aria-hidden')).toBe('true');
	});

	it('reprend la chaîne de classes de Input (hauteur, bord, rayon, focus, aria-invalid)', () => {
		const { select } = monter();
		for (const classe of INPUT_CLASSES.split(/\s+/).filter((c) => !c.startsWith('file:'))) {
			if (/^(w-full|min-w-0|py-1|placeholder:|disabled:|dark:)/.test(classe)) continue;
			expect(select.classList.contains(classe), classe).toBe(true);
		}
		for (const classe of ['h-8', 'rounded-lg', 'border', 'border-input', 'aria-invalid:border-destructive']) {
			expect(select.classList.contains(classe), classe).toBe(true);
		}
		expect(select.classList.contains('appearance-none')).toBe(true);
	});

	it('bind:value : null au départ, puis la valeur numérique choisie, puis null de nouveau', async () => {
		const { select, getByTestId } = monter();
		expect(select.value).toBe('');
		expect(getByTestId('valeur').textContent).toBe('null');
		await fireEvent.change(select, { target: { value: '2' } });
		expect(getByTestId('valeur').textContent).toBe('2');
		select.selectedIndex = 0;
		await fireEvent.change(select);
		expect(getByTestId('valeur').textContent).toBe('null');
	});

	it('une valeur initiale non nulle sélectionne l’option', () => {
		const { select } = monter({ valeur: 1 });
		expect(select.selectedOptions[0].textContent).toBe('Un');
	});

	it('aria-invalid, aria-describedby et id reçus sont posés sur le <select>', () => {
		const { select } = monter({ 'aria-invalid': 'true', 'aria-describedby': 'x-error', id: 'p' });
		expect(select.getAttribute('aria-invalid')).toBe('true');
		expect(select.getAttribute('aria-describedby')).toBe('x-error');
		expect(select.id).toBe('p');
	});

	it('une classe reçue est fusionnée sur l’enveloppe (largeur des filtres) ; le <select> garde la sienne', () => {
		const { select } = monter({ class: 'w-48' });
		const enveloppe = select.parentElement as HTMLElement;
		expect(enveloppe.classList.contains('w-48')).toBe(true);
		expect(enveloppe.classList.contains('w-full')).toBe(false);
		expect(select.classList.contains('h-8')).toBe(true);
	});
});
