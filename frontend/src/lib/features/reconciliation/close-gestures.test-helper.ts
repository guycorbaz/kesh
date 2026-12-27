// Story 119-4 (§ 8 à § 10) — les gestes qui ferment une fenêtre, pour les tests de
// `*-close-while-sending.test.ts`.

import { expect } from 'vitest';
import { fireEvent, waitFor } from '@testing-library/svelte';

/**
 * Un appui de souris hors de la fenêtre. bits-ui n'écoute qu'une fois sa couche inscrite dans
 * `bitsDismissableLayers` : tiré avant, l'appui ne ferme rien, et l'absence de fermeture ne
 * prouverait rien. Il traite l'appui après 10 ms.
 */
async function clicACote(): Promise<void> {
	await waitFor(() =>
		expect(
			(globalThis as unknown as { bitsDismissableLayers: Map<unknown, unknown> })
				.bitsDismissableLayers.size,
		).toBe(1),
	);
	await fireEvent(
		document.body,
		new MouseEvent('pointerdown', { bubbles: true, button: 0, clientX: 5, clientY: 5 }),
	);
	await new Promise((r) => setTimeout(r, 50));
}

async function echap(fenetre: HTMLElement): Promise<void> {
	await fireEvent.keyDown(fenetre, { key: 'Escape' });
}

export const GESTES_DE_FERMETURE: [string, (fenetre: HTMLElement) => Promise<void>][] = [
	['Échap', echap],
	['clic à côté', clicACote],
];
