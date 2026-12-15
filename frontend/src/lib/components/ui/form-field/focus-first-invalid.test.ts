/** Story 98-5 (#1977) — `focusFirstInvalid` : le premier champ invalide dans l'ordre du DOM (C-6). */
import { afterEach, describe, expect, it } from 'vitest';
import { focusFirstInvalid } from './focus-first-invalid';

afterEach(() => {
	document.body.innerHTML = '';
});

function monter(html: string): HTMLElement {
	document.body.innerHTML = `<form id="f">${html}</form>`;
	return document.getElementById('f') as HTMLElement;
}

describe('focusFirstInvalid', () => {
	it('focalise le PREMIER [aria-invalid="true"] dans l’ordre du DOM, jamais le dernier', async () => {
		const f = monter(
			'<input id="a"><input id="b" aria-invalid="true"><input id="c" aria-invalid="true">',
		);
		await focusFirstInvalid(f);
		expect(document.activeElement?.id).toBe('b');
	});

	it('ignore aria-invalid="false"', async () => {
		const f = monter('<input id="a" aria-invalid="false"><input id="b" aria-invalid="true">');
		await focusFirstInvalid(f);
		expect(document.activeElement?.id).toBe('b');
	});

	it('sans champ invalide, se replie sur [data-form-alert]', async () => {
		const f = monter('<input id="a"><p id="m" tabindex="-1" data-form-alert>Refus</p>');
		await focusFirstInvalid(f);
		expect(document.activeElement?.id).toBe('m');
	});

	it('un champ invalide passe avant le message de formulaire', async () => {
		const f = monter('<p id="m" tabindex="-1" data-form-alert>Refus</p><input id="a" aria-invalid="true">');
		await focusFirstInvalid(f);
		expect(document.activeElement?.id).toBe('a');
	});

	it('ne fait rien si la racine n’existe plus ou si rien n’est à focaliser', async () => {
		await expect(focusFirstInvalid(null)).resolves.toBeUndefined();
		const f = monter('<input id="a">');
		await focusFirstInvalid(f);
		expect(document.activeElement).toBe(document.body);
	});
});
