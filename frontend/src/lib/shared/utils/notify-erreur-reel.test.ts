// Story 98-7 (#1893, T1) — la prémisse du « point unique » (C-1), essayée contre la VRAIE
// bibliothèque `svelte-sonner` (aucun `vi.mock`) : `toast.error` est une propriété enveloppable,
// et le toast réellement monté garde une durée infinie, un bouton Fermer et un `id` stable.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render } from '@testing-library/svelte';
import { tick } from 'svelte';
import { Toaster, toast } from 'svelte-sonner';

import { configurerToastErreur, notifyError, notifySuccess } from './notify';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

const compter = (type: string) => document.querySelectorAll(`[data-sonner-toast][data-type="${type}"]`).length;

async function avancer(ms: number) {
	await vi.advanceTimersByTimeAsync(ms);
	await tick();
}

describe('toast.error enveloppé — vraie bibliothèque (Story 98-7, T1)', () => {
	beforeEach(() => {
		vi.useFakeTimers();
		vi.stubGlobal(
			'matchMedia',
			vi.fn().mockReturnValue({
				matches: false,
				addEventListener: () => {},
				removeEventListener: () => {}
			})
		);
		configurerToastErreur();
		toast.dismiss();
	});
	afterEach(() => {
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('toast.error est une propriété enveloppable de l’objet exporté', () => {
		const d = Object.getOwnPropertyDescriptor(toast, 'error');
		expect(d?.writable).toBe(true);
		expect(d?.configurable).toBe(true);
	});

	it('un toast d’erreur reste après 60 s simulées, avec un bouton Fermer ; une réussite part', async () => {
		render(Toaster, { props: { closeButtonAriaLabel: 'Fermer' } });
		notifyError('Les données ont été modifiées.');
		notifySuccess('Enregistré');
		await avancer(50);
		expect(compter('error')).toBe(1);
		expect(compter('success')).toBe(1);
		await avancer(60_000);
		expect(compter('error')).toBe(1);
		expect(compter('success')).toBe(0);
		const bouton = document.querySelector('[data-sonner-toast][data-type="error"] [data-close-button]');
		expect(bouton).not.toBeNull();
		expect(bouton?.getAttribute('aria-label')).toBe('Fermer');
	});

	it('le toast d’erreur porte aria-live="assertive"', async () => {
		render(Toaster);
		notifyError('Erreur A');
		await avancer(50);
		const li = document.querySelector('[data-sonner-toast][data-type="error"]');
		expect(li?.getAttribute('aria-live')).toBe('assertive');
	});

	it('un appel direct toast.error est durable lui aussi', async () => {
		render(Toaster);
		toast.error('Appel direct');
		await avancer(60_000);
		expect(compter('error')).toBe(1);
	});

	it('AC5 : le même texte deux fois donne un seul toast, encore présent 60 s après le second appel', async () => {
		render(Toaster);
		toast.error('Même erreur');
		await avancer(100);
		toast.error('Même erreur');
		await avancer(60_000);
		expect(compter('error')).toBe(1);
	});

	it('deux textes différents donnent deux toasts', async () => {
		render(Toaster);
		toast.error('Erreur un');
		toast.error('Erreur deux');
		await avancer(60_000);
		expect(compter('error')).toBe(2);
	});

	it('fermer au bouton retire « Erreur un » et laisse « Erreur deux »', async () => {
		render(Toaster);
		toast.error('Erreur un');
		toast.error('Erreur deux');
		await avancer(100);
		const boutons = document.querySelectorAll('[data-close-button]');
		expect(boutons.length).toBe(2);
		// Le bouton du toast « Erreur un » (l'ordre du DOM place le plus récent en premier).
		const premier = [...document.querySelectorAll('[data-sonner-toast]')].find((t) =>
			t.textContent?.includes('Erreur un')
		);
		(premier!.querySelector('[data-close-button]') as HTMLElement).click();
		await avancer(1000);
		expect(compter('error')).toBe(1);
		const reste = document.querySelector('[data-sonner-toast][data-type="error"]');
		expect(reste?.textContent).toContain('Erreur deux');
		expect(reste?.textContent).not.toContain('Erreur un');
	});

	// Q7, variante A (Guy, 2026-12-11) : un toast d'erreur durable s'efface au prochain clic sur
	// un bouton, n'importe lequel, sauf les boutons du toaster lui-même.
	describe('clic sur un bouton (Q7, variante A)', () => {
		let page: HTMLElement;
		beforeEach(() => {
			page = document.createElement('div');
			page.innerHTML =
				'<button id="b1" type="button">Valider</button>' +
				'<button id="b-icone" type="button"><svg><path id="svg-enfant" d="M0 0" /></svg></button>' +
				'<div id="r" role="button">Rôle bouton</div>' +
				'<form><input id="champ" type="text" /><input id="env" type="submit" value="Envoyer" /></form>' +
				'<span id="a-icone"><i id="icone">i</i></span><p id="texte">du texte</p>';
			document.body.appendChild(page);
		});
		afterEach(() => page.remove());

		const cliquer = (sel: string) =>
			(document.querySelector(sel) as HTMLElement).dispatchEvent(
				new MouseEvent('click', { bubbles: true, cancelable: true })
			);

		it('un clic sur un bouton quelconque efface les toasts d’erreur durables', async () => {
			render(Toaster);
			toast.error('Erreur un');
			toast.error('Erreur deux');
			await avancer(100);
			expect(compter('error')).toBe(2);
			cliquer('#b1');
			await avancer(1000);
			expect(compter('error')).toBe(0);
		});

		it('role=button, input submit et enfant d’un bouton comptent aussi', async () => {
			render(Toaster);
			for (const sel of ['#r', '#env', '#svg-enfant']) {
				toast.error('Erreur ' + sel);
				await avancer(100);
				expect(compter('error')).toBe(1);
				cliquer(sel);
				await avancer(1000);
				expect(compter('error')).toBe(0);
			}
		});

		it('un clic hors bouton (texte, champ) n’efface rien', async () => {
			render(Toaster);
			toast.error('Erreur un');
			await avancer(100);
			cliquer('#texte');
			cliquer('#champ');
			cliquer('#icone');
			await avancer(1000);
			expect(compter('error')).toBe(1);
		});

		it('la croix d’un toast ne ferme que ce toast', async () => {
			render(Toaster);
			toast.error('Erreur un');
			toast.error('Erreur deux');
			await avancer(100);
			const croix = document.querySelector('[data-sonner-toast] [data-close-button]') as HTMLElement;
			expect(croix).not.toBeNull();
			croix.click();
			await avancer(1000);
			expect(compter('error')).toBe(1);
		});

		it('un bouton à l’intérieur du toaster n’efface pas les autres erreurs', async () => {
			render(Toaster);
			const onClick = vi.fn();
			toast.error('Erreur un', { action: { label: 'Agir', onClick } });
			toast.error('Erreur deux');
			await avancer(100);
			const action = document.querySelector('[data-sonner-toaster] [data-button]') as HTMLElement;
			expect(action).not.toBeNull();
			action.click();
			await avancer(300);
			expect(onClick).toHaveBeenCalled();
			expect(document.body.textContent).toContain('Erreur deux');
		});

		it('un toast de réussite et un avertissement ne sont pas touchés', async () => {
			render(Toaster);
			toast.error('Erreur un');
			notifySuccess('Enregistré');
			toast.warning('Attention');
			await avancer(100);
			cliquer('#b1');
			await avancer(300);
			expect(compter('error')).toBe(0);
			expect(compter('success')).toBe(1);
			expect(compter('warning')).toBe(1);
		});

		it('la même erreur réémise juste après le clic s’affiche, et survit à la fin de l’animation de l’ancienne', async () => {
			render(Toaster);
			toast.error('Même erreur serveur');
			await avancer(100);
			cliquer('#b1');
			toast.error('Même erreur serveur'); // 0 ms : l’ancienne vit encore dans l’état
			await avancer(100); // l’ancienne s’efface encore (animation), la nouvelle est déjà là
			expect(document.querySelectorAll('[data-sonner-toast][data-type="error"][data-removed="false"]').length).toBe(1);
			await avancer(1000); // au-delà de la fin d’animation de l’ancienne
			expect(compter('error')).toBe(1);
			expect(document.querySelector('[data-sonner-toast][data-type="error"]')?.textContent).toContain(
				'Même erreur serveur'
			);
			await avancer(60_000);
			expect(compter('error')).toBe(1);
			// la déduplication d’un toast encore affiché demeure
			toast.error('Même erreur serveur');
			await avancer(100);
			expect(compter('error')).toBe(1);
		});

		it('l’erreur émise pendant le clic (après l’écouteur en capture) reste', async () => {
			render(Toaster);
			toast.error('Erreur ancienne');
			await avancer(100);
			document.getElementById('b1')!.addEventListener('click', () => toast.error('Erreur nouvelle'));
			cliquer('#b1');
			await avancer(60_000);
			expect(compter('error')).toBe(1);
			expect(document.querySelector('[data-sonner-toast][data-type="error"]')?.textContent).toContain(
				'Erreur nouvelle'
			);
		});
	});
});
