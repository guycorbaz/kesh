/**
 * Story 80-3 (#2236, charte TE3) — `DetailHeader` : le lien de retour, puis le titre, la pastille,
 * l'aide et les gestes, rendus par `PageHeader`. Sans titre, seul le retour est rendu.
 */
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import Hote from './DetailHeaderHost.test.svelte';

afterEach(() => cleanup());

const rendre = (props: Record<string, unknown> = {}) =>
	render(Hote, { props: { backHref: '/leases', backLabel: 'Retour aux baux', ...props } });

describe('DetailHeader', () => {
	it('le retour est un lien, au-dessus du titre ; un seul <h1>', () => {
		const r = rendre({ title: 'Fiche de bail', description: 'Dupont', backTestid: 'lease-back' });
		const retour = r.getByTestId('lease-back');
		expect(retour.tagName).toBe('A');
		expect(retour.getAttribute('href')).toBe('/leases');
		expect(retour.textContent?.trim()).toBe('Retour aux baux');
		expect(retour.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
		const h1 = r.container.querySelectorAll('h1');
		expect(h1.length).toBe(1);
		expect(h1[0].textContent).toBe('Fiche de bail');
		expect(retour.compareDocumentPosition(h1[0]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(r.container.textContent).toContain('Dupont');
	});

	it('la pastille et les gestes sont dans l’en-tête, qui reçoit les attributs', () => {
		const r = rendre({ title: 'Tilleuls', 'data-testid': 'building-title' });
		const entete = r.getByTestId('building-title');
		expect(entete.tagName).toBe('HEADER');
		expect(entete.contains(r.getByTestId('statut'))).toBe(true);
		expect(entete.contains(r.getByTestId('geste'))).toBe(true);
	});

	it('sans titre (chargement, lecture en échec) : le retour seul', () => {
		const r = rendre({ backTestid: 'lease-back' });
		expect(r.getByTestId('lease-back')).toBeTruthy();
		expect(r.container.querySelector('h1, header')).toBeNull();
		expect(r.queryByTestId('statut')).toBeNull();
		expect(r.queryByTestId('geste')).toBeNull();
	});
});
