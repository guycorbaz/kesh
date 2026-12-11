/**
 * Story 98-5 (#1977) — `FormField` : le libellé relié au champ, l'aide, l'erreur sous le champ
 * (AC1). Le snippet reçoit des CLÉS D'ATTRIBUT HTML (`id`, `aria-describedby`, `aria-invalid`,
 * `aria-required`) que l'`Input` reçoit par étalement.
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import Hote from './FormFieldHost.test.svelte';

afterEach(() => cleanup());

function champ(props: Record<string, unknown> = {}) {
	const r = render(Hote, { props });
	return { ...r, input: r.getByTestId('champ') as HTMLInputElement };
}

describe('FormField — le libellé (AC1)', () => {
	it('le <label for> est relié au contrôle : cliquer le libellé active le champ (jsdom : clic relayé)', async () => {
		const { container, input } = champ();
		const label = container.querySelector('label') as HTMLLabelElement;
		expect(label.getAttribute('for')).toBe(input.id);
		expect(input.id).not.toBe('');
		expect(label.control).toBe(input);
		let clics = 0;
		input.addEventListener('click', () => clics++);
		await fireEvent.click(label);
		expect(clics).toBe(1);
	});

	it('deux instances n’ont jamais le même id', () => {
		const a = render(Hote, { props: { testid: 'a' } });
		const b = render(Hote, { props: { testid: 'b' } });
		expect(a.getByTestId('a').id).not.toBe(b.getByTestId('b').id);
	});

	it('un id donné est repris tel quel', () => {
		expect(champ({ id: 'mon-champ' }).input.id).toBe('mon-champ');
	});

	it('une classe reçue est ignorée ; un data-* est transmis au conteneur', () => {
		const { container } = champ({ class: 'rouge-vif', 'data-testid-champ': 'x', 'data-x': 'oui' });
		expect(container.innerHTML).not.toContain('rouge-vif');
		expect(container.querySelector('[data-x="oui"]')).not.toBeNull();
		expect(container.querySelector('[data-x="oui"]')?.contains(container.querySelector('label'))).toBe(true);
	});
});

describe('FormField — aria-* (AC1)', () => {
	it('sans aide ni erreur ni required : aucun des trois attributs aria', () => {
		const { input } = champ();
		expect(input.hasAttribute('aria-describedby')).toBe(false);
		expect(input.hasAttribute('aria-invalid')).toBe(false);
		expect(input.hasAttribute('aria-required')).toBe(false);
	});

	it('aria-invalid vaut "true" avec une erreur, et jamais la chaîne "false" sans', () => {
		const { input } = champ({ error: 'Le code est requis.' });
		expect(input.getAttribute('aria-invalid')).toBe('true');
		cleanup();
		const sans = champ({ error: undefined });
		expect(sans.input.getAttribute('aria-invalid')).toBeNull();
		cleanup();
		const vide = champ({ error: '' });
		expect(vide.input.getAttribute('aria-invalid')).toBeNull();
	});

	it('aria-describedby liste l’aide puis l’erreur, séparées par une espace, et chaque id existe', () => {
		const { container, input } = champ({ help: '32 caractères au plus.', error: 'Requis.' });
		const ids = (input.getAttribute('aria-describedby') ?? '').split(' ');
		expect(ids.length).toBe(2);
		const [aide, erreur] = ids.map((i) => container.querySelector(`[id="${i}"]`));
		expect(aide?.textContent).toBe('32 caractères au plus.');
		expect(erreur?.textContent).toContain('Requis.');
		expect(input.id).not.toBe('');
		expect(aide?.id).toBe(`${input.id}-help`);
		expect(erreur?.id).toBe(`${input.id}-error`);
	});

	it('aide seule, puis erreur seule : seulement ce qui existe', () => {
		const a = champ({ help: 'Aide.' });
		expect(a.input.getAttribute('aria-describedby')).toBe(`${a.input.id}-help`);
		cleanup();
		const e = champ({ error: 'Erreur.' });
		expect(e.input.getAttribute('aria-describedby')).toBe(`${e.input.id}-error`);
	});

	it('required pose aria-required="true" et PAS l’attribut natif required', () => {
		const { input } = champ({ required: true });
		expect(input.getAttribute('aria-required')).toBe('true');
		expect(input.hasAttribute('required')).toBe(false);
	});

	it('required et optional ensemble : erreur de développement', () => {
		expect(() => render(Hote, { props: { required: true, optional: true } })).toThrow();
	});
});

describe('FormField — l’erreur et la mention « facultatif » (AC1)', () => {
	it('l’erreur est sous le champ, en text-error, avec une icône aria-hidden puis le texte', () => {
		const { container, input } = champ({ error: 'Le code est requis.' });
		const p = container.querySelector(`[id="${input.id}-error"]`) as HTMLElement;
		expect(p.tagName).toBe('P');
		expect([...p.classList]).toContain('text-error');
		expect(p.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
		expect(p.textContent?.trim()).toBe('Le code est requis.');
		expect(p.firstElementChild?.tagName.toLowerCase()).toBe('svg');
		// sous le champ : le <p> suit l'input dans l'ordre du DOM
		expect(input.compareDocumentPosition(p) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('une erreur qui change met aria-describedby à jour', async () => {
		const { input, rerender } = champ({ error: 'Premier.' });
		const avant = input.getAttribute('aria-describedby');
		await rerender({ error: undefined });
		expect(input.getAttribute('aria-describedby')).toBeNull();
		await rerender({ error: 'Second.' });
		expect(input.getAttribute('aria-describedby')).toBe(avant);
	});

	it('optional ajoute « (facultatif) » au libellé', () => {
		const { container } = champ({ optional: true, label: 'Description' });
		expect(container.querySelector('label')?.textContent?.replace(/\s+/g, ' ').trim()).toBe(
			'Description (facultatif)',
		);
	});

	it('sans optional, le libellé reste nu', () => {
		const { container } = champ({ label: 'Code', required: true });
		expect(container.querySelector('label')?.textContent?.trim()).toBe('Code');
	});
});
