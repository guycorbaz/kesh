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

	// Q7 (Guy, 2026-12-11) : un toast d'erreur durable s'efface au prochain envoi d'un formulaire.
	describe('envoi d’un formulaire (Q7)', () => {
		const envoyer = () =>
			document.body.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));

		it('un événement submit efface les toasts d’erreur durables', async () => {
			render(Toaster);
			toast.error('Erreur un');
			toast.error('Erreur deux');
			await avancer(100);
			expect(compter('error')).toBe(2);
			envoyer();
			await avancer(1000);
			expect(compter('error')).toBe(0);
		});

		it('un toast de réussite et un avertissement ne sont pas touchés', async () => {
			render(Toaster);
			toast.error('Erreur un');
			notifySuccess('Enregistré');
			toast.warning('Attention');
			await avancer(100);
			envoyer();
			await avancer(300);
			expect(compter('error')).toBe(0);
			expect(compter('success')).toBe(1);
			expect(compter('warning')).toBe(1);
		});

		it('l’erreur émise pendant l’envoi (après l’événement) reste', async () => {
			render(Toaster);
			toast.error('Erreur ancienne');
			await avancer(100);
			envoyer();
			toast.error('Erreur nouvelle');
			await avancer(60_000);
			expect(compter('error')).toBe(1);
			expect(document.querySelector('[data-sonner-toast][data-type="error"]')?.textContent).toContain(
				'Erreur nouvelle'
			);
		});
	});
	});
});
