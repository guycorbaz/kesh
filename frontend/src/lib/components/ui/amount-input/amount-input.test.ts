/**
 * Story 80-3 (#2237, charte FO7) — `AmountInput` : le montant à droite, réécrit `1’250.00` à la
 * sortie du champ quand la saisie est claire, et laissé tel quel sinon.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import Hote from './AmountInputHost.test.svelte';

afterEach(() => cleanup());

function rendre(props: Record<string, unknown> = {}) {
	const r = render(Hote, { props });
	return { ...r, champ: r.getByTestId('montant') as HTMLInputElement };
}

describe('AmountInput', () => {
	it('texte à droite, clavier décimal, attributs transmis', () => {
		const { champ } = rendre({ id: 'm', 'aria-invalid': 'true' });
		expect(champ.classList.contains('text-right')).toBe(true);
		expect(champ.type).toBe('text');
		expect(champ.getAttribute('inputmode')).toBe('decimal');
		expect([champ.id, champ.getAttribute('aria-invalid')]).toEqual(['m', 'true']);
	});

	it.each([
		['1250', '1’250.00'],
		['1250.5', '1’250.50'],
		['1250,5', '1’250.50'],
		[' 1250 ', '1’250.00'],
		["1'250", '1’250.00'],
		['1’250.00', '1’250.00'],
		['1250.5000', '1’250.50'],
		['0', '0.00']
	])('%j devient %j à la sortie, valeur liée comprise', async (saisie, attendu) => {
		const { champ, getByTestId } = rendre();
		await fireEvent.input(champ, { target: { value: saisie } });
		expect(champ.value).toBe(saisie); // rien pendant la frappe
		await fireEvent.blur(champ);
		expect(champ.value).toBe(attendu);
		expect(getByTestId('valeur').textContent).toBe(attendu);
	});

	it.each(['', '   ', '1.250', 'abc', '-5', '12.3456', '1 250'])('%j reste tel quel', async (saisie) => {
		const { champ, getByTestId } = rendre();
		await fireEvent.input(champ, { target: { value: saisie } });
		await fireEvent.blur(champ);
		expect(champ.value).toBe(saisie);
		expect(getByTestId('valeur').textContent).toBe(saisie);
	});

	it('`onblur` de la page est appelé une fois', async () => {
		const onblur = vi.fn();
		const { champ, getByTestId } = rendre({ onblur });
		await fireEvent.input(champ, { target: { value: '1250' } });
		await fireEvent.blur(champ);
		expect(onblur).toHaveBeenCalledTimes(1);
		expect(getByTestId('valeur').textContent).toBe('1’250.00');
	});
});
