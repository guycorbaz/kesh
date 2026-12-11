// Story 98-1 (#1970, AC5) — `Amount` fixe l'allure d'un montant et n'en change aucun caractère.
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import { Amount } from './index';

afterEach(() => cleanup());

function rendre(value: string, props: Record<string, unknown> = {}): HTMLElement {
	const { container } = render(Amount, { props: { value, ...props } });
	return container.querySelector('span') as HTMLElement;
}

describe('Amount (98-1)', () => {
	it.each(['1’081.00', '100.0040', '-1’250.50', 'CHF 106’230.75', '—', ''])(
		'rend « %s » à l’octet, sans blanc ajouté',
		(texte) => {
			expect(rendre(texte).textContent).toBe(texte);
		},
	);

	it('chiffres de même largeur, graisse moyenne, une seule ligne, police du texte', () => {
		const classes = [...rendre('1’081.00').classList];
		expect(classes).toEqual(
			expect.arrayContaining(['font-medium', 'tabular-nums', 'whitespace-nowrap']),
		);
		expect(classes).not.toContain('font-mono');
	});

	it('transmet les attributs data-*, et garde son allure', () => {
		const el = rendre('1.00', { 'data-testid': 'x', class: 'font-mono' });
		expect(el.getAttribute('data-testid')).toBe('x');
		expect([...el.classList]).not.toContain('font-mono');
		expect([...el.classList]).toContain('tabular-nums');
	});
});
