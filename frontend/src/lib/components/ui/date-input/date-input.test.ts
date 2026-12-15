/**
 * Story 98-6 (#1978) — `DateInput` : texte interne à la forme suisse, `value` toujours `AAAA-MM-JJ`
 * ou `''`, lecture au `blur` et à Entrée, jamais à la frappe.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { tick } from 'svelte';
import Hote from './DateInputHost.test.svelte';
import * as Module from './index';

afterEach(() => cleanup());

function monter(props: Record<string, unknown> = {}) {
	const r = render(Hote, { props });
	const input = r.getByTestId('champ') as HTMLInputElement;
	const valeur = () => r.getByTestId('valeur').textContent;
	const invalide = () => r.getByTestId('invalide').textContent;
	const taper = async (texte: string) => {
		await fireEvent.input(input, { target: { value: texte } });
	};
	return { ...r, input, valeur, invalide, taper };
}

describe('DateInput — affichage (AC2)', () => {
	it('une value ISO s’affiche JJ.MM.AAAA', () => {
		const { input } = monter({ value: '2026-12-04' });
		expect(input.value).toBe('04.12.2026');
		expect(input.type).toBe('text');
	});

	it('value vide : champ vide, indication posée', () => {
		const { input } = monter({ value: '' });
		expect(input.value).toBe('');
		expect(input.getAttribute('placeholder')).toBe('JJ.MM.AAAA');
	});

	it('disabled, id, data-testid et aria-describedby atteignent l’<input> ; aria-invalid vient de l’hôte', () => {
		const { input } = monter({ disabled: true, id: 'mon-id', 'aria-describedby': 'msg', 'aria-invalid': 'true' });
		expect(input.disabled).toBe(true);
		expect(input.id).toBe('mon-id');
		expect(input.getAttribute('aria-describedby')).toBe('msg');
		expect(input.getAttribute('aria-invalid')).toBe('true');
	});

	it('le composant n’exporte pas reset()', () => {
		const { component } = monter();
		expect((component as unknown as Record<string, unknown>).reset).toBeUndefined();
		expect(Module.DateInput).toBeDefined();
		expect(Module.Root).toBe(Module.DateInput);
	});
});

describe('DateInput — lecture (AC3)', () => {
	it('frappe sans lecture ; blur : value posée et texte réécrit en entier', async () => {
		const onchange = vi.fn();
		const { input, valeur, taper } = monter({ onchange });
		await taper('4.12.2026');
		expect(valeur()).toBe('');
		expect(onchange).not.toHaveBeenCalled();
		await fireEvent.blur(input);
		expect(valeur()).toBe('2026-12-04');
		expect(input.value).toBe('04.12.2026');
		expect(onchange).toHaveBeenCalledExactlyOnceWith('2026-12-04');
	});

	it('4.12 et 4.12.26 quittés : invalide, value gardée', async () => {
		const onchange = vi.fn();
		const { input, valeur, invalide, taper } = monter({ value: '2026-06-01', onchange });
		for (const t of ['4.12', '4.12.26']) {
			await taper(t);
			await fireEvent.blur(input);
			expect(invalide()).toBe('true');
			expect(valeur()).toBe('2026-06-01');
			expect(input.value).toBe(t);
			// C-4 : le composant ne pose pas aria-invalid.
			expect(input.hasAttribute('aria-invalid')).toBe(false);
		}
		expect(onchange).not.toHaveBeenCalled();
	});

	it('illisible puis corrigé : invalide retombe', async () => {
		const { input, invalide, valeur, taper } = monter();
		await taper('abc');
		await fireEvent.blur(input);
		expect(invalide()).toBe('true');
		await taper('01.02.2027');
		await fireEvent.blur(input);
		expect(invalide()).toBe('false');
		expect(valeur()).toBe('2027-02-01');
	});

	it('Entrée lit comme blur et laisse partir le submit', async () => {
		const onsubmitVu = vi.fn();
		const { input, valeur, taper } = monter({ onsubmitVu });
		await taper('4.1.2026');
		await fireEvent.keyDown(input, { key: 'Enter' });
		expect(valeur()).toBe('2026-01-04');
		expect(input.value).toBe('04.01.2026');
		const form = input.closest('form') as HTMLFormElement;
		await fireEvent.submit(form);
		expect(onsubmitVu).toHaveBeenCalledTimes(1);
	});

	it('Entrée n’empêche pas l’envoi (événement non annulé)', async () => {
		const { input, taper } = monter();
		await taper('4.12.2026');
		const ok = await fireEvent.keyDown(input, { key: 'Enter' });
		expect(ok).toBe(true);
	});

	it('champ vidé puis blur : value vide, onchange(\'\')', async () => {
		const onchange = vi.fn();
		const { input, valeur, taper } = monter({ value: '2026-12-04', onchange });
		await taper('');
		await fireEvent.blur(input);
		expect(valeur()).toBe('');
		expect(onchange).toHaveBeenCalledExactlyOnceWith('');
	});

	it('une valeur inchangée n’appelle pas onchange', async () => {
		const onchange = vi.fn();
		const { input, taper } = monter({ value: '2026-12-04', onchange });
		await taper('4.12.2026');
		await fireEvent.blur(input);
		expect(onchange).not.toHaveBeenCalled();
		expect(input.value).toBe('04.12.2026');
	});

	it('commit() lit le texte courant sans blur', async () => {
		const { component, valeur, taper } = monter();
		await taper('4.12.2026');
		component.commit();
		await tick();
		expect(valeur()).toBe('2026-12-04');
	});

	it('l’onblur de la page est appelé APRÈS la lecture (C-5)', async () => {
		const vus: string[] = [];
		const { input, taper } = monter({ onblurLu: (v: string) => vus.push(v) });
		await taper('4.12.2026');
		await fireEvent.blur(input);
		expect(vus).toEqual(['2026-12-04']);
	});
});

describe('DateInput — value changée de l’extérieur (AC2)', () => {
	it('le texte suit, invalide retombe', async () => {
		const { component, input, invalide, taper } = monter({ value: '2026-06-01' });
		await taper('xx');
		await fireEvent.blur(input);
		expect(invalide()).toBe('true');
		component.ecrire('');
		await tick();
		expect(input.value).toBe('');
		expect(invalide()).toBe('false');
		component.ecrire('2027-01-02');
		await tick();
		expect(input.value).toBe('02.01.2027');
	});

	it('la même valeur réaffectée ne réécrit pas un texte en cours de frappe', async () => {
		const { component, input, taper } = monter({ value: '2026-06-01' });
		await taper('4.12.20');
		component.ecrire('2026-06-01');
		await tick();
		expect(input.value).toBe('4.12.20');
	});
});
