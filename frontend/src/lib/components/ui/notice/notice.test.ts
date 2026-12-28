/**
 * Story 101-3 (#1987) — `Notice` : l'avis standard de la charte (TA7, AC4, AC7, ME4). Une icône et un
 * texte, `role="alert"` pour l'erreur, au plus une action ; Story 87-3b : le ton `attention`, un `status`.
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import Hote from './NoticeHost.test.svelte';

afterEach(() => cleanup());

function rendre(texte: string, props: Record<string, unknown> = {}) {
	const { container } = render(Hote, { props: { texte, ...props } });
	return container.firstElementChild as HTMLElement;
}

describe('Notice — l’avis d’erreur (AC7)', () => {
	it('role="alert" ; le ton erreur est écrit', () => {
		const el = rendre('Les factures n’ont pas pu être chargées.');
		expect(el.getAttribute('role')).toBe('alert');
		expect(el.getAttribute('data-tone')).toBe('erreur');
	});

	it('une icône aria-hidden ET le texte (AC4), rendu à l’octet', () => {
		const t = 'Service indisponible & « réessayez ».';
		const el = rendre(t);
		const icone = el.querySelector('svg');
		expect(icone).not.toBeNull();
		expect(icone!.getAttribute('aria-hidden')).toBe('true');
		expect(el.textContent?.trim()).toBe(t);
	});

	it('transmet data-testid ; une classe reçue est ignorée, la forme de l’erreur est gardée', () => {
		const el = rendre('x', { 'data-testid': 'invoice-list-load-error', class: 'p-0 text-red-500' });
		expect(el.getAttribute('data-testid')).toBe('invoice-list-load-error');
		expect([...el.classList]).not.toContain('p-0');
		expect([...el.classList]).not.toContain('text-red-500');
		for (const c of ['bg-error-soft', 'border-error', 'text-error']) expect([...el.classList]).toContain(c);
	});

	it('l’action est rendue, une seule ; sans action, aucun bouton', () => {
		const sans = rendre('x');
		expect(sans.querySelector('button')).toBeNull();
		cleanup();
		const avec = rendre('x', { avecAction: true });
		expect(avec.querySelectorAll('button').length).toBe(1);
		expect(avec.querySelector('[data-testid="notice-action"]')?.textContent).toBe('Réessayer');
		// L'action n'hérite pas du rouge de l'avis (charte CO2/CO4, BO4).
		expect([...avec.querySelector('[data-testid="notice-action"]')!.parentElement!.classList]).toContain('text-foreground');
	});

	it('un role reçu est ignoré : l’avis d’erreur reste une alerte', () => {
		expect(rendre('x', { role: 'status' }).getAttribute('role')).toBe('alert');
	});
});

// Story 87-3b — le ton `attention` (premier emploi : le panneau de transition TVA et la concordance) :
// un état à connaître avant d'agir, lu poliment (`status`), aux couleurs d'avertissement.
describe('Notice — l’avis d’attention', () => {
	it('role="status", ton écrit, couleurs d’avertissement, une icône aria-hidden ; un role reçu est ignoré', () => {
		const el = rendre('La transition n’est pas passée.', { tone: 'attention', role: 'alert' });
		expect(el.getAttribute('role')).toBe('status');
		expect(el.getAttribute('data-tone')).toBe('attention');
		for (const c of ['bg-warning-soft', 'border-warning', 'text-warning']) expect([...el.classList]).toContain(c);
		expect([...el.classList]).not.toContain('text-error');
		expect(el.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
	});
});
