// Story 119-4 (§ 8 à § 10) — les gestes qui ferment une fenêtre, pour les tests de
// `*-close-while-sending.test.ts`.

import { expect } from 'vitest';
import { fireEvent, waitFor } from '@testing-library/svelte';

/**
 * bits-ui inscrit la couche de la fenêtre dans `bitsDismissableLayers` par un minuteur, après l'ouverture.
 * Un clic tiré avant ne ferme rien, et l'absence de fermeture ne prouverait rien. Un test qui finit avant
 * laisse le minuteur inscrire la couche d'une fenêtre démontée : le test suivant en compte deux.
 */
async function coucheInscrite(): Promise<void> {
	await waitFor(() =>
		expect(
			(globalThis as unknown as { bitsDismissableLayers: Map<unknown, unknown> })
				.bitsDismissableLayers.size,
		).toBe(1),
	);
}

/** Un appui de souris hors de la fenêtre, que bits-ui traite après 10 ms. */
async function clicACote(): Promise<void> {
	await coucheInscrite();
	await fireEvent(
		document.body,
		new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 5, clientY: 5 }),
	);
	await new Promise((r) => setTimeout(r, 50));
}

async function echap(fenetre: HTMLElement): Promise<void> {
	await coucheInscrite();
	await fireEvent.keyDown(fenetre, { key: 'Escape' });
}

export const GESTES_DE_FERMETURE: [string, (fenetre: HTMLElement) => Promise<void>][] = [
	['Échap', echap],
	['clic à côté', clicACote],
];
