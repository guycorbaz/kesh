/** Story 116-4a (#2277, D8) — où va le curseur quand le panneau de règlement se ferme. */
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { restoreSettleFocus } from './settle-panel-focus';

const title = () => document.querySelector<HTMLElement>('h1')!;
const opener = () => document.querySelector<HTMLButtonElement>('[data-testid="settle-open"]')!;

beforeEach(() => {
	document.body.innerHTML =
		'<h1 tabindex="-1">Facture</h1><button data-testid="settle-open">Régler</button><input />';
});
afterEach(() => {
	document.body.innerHTML = '';
});

describe('restoreSettleFocus', () => {
	it('au bouton d’ouverture, présent et actif', async () => {
		await restoreSettleFocus('settle-open', title());
		expect(document.activeElement).toBe(opener());
	});

	// MUTATION : focus rendu au bouton éteint.
	it('au titre si le bouton est éteint, disparu ou écarté', async () => {
		opener().disabled = true;
		await restoreSettleFocus('settle-open', title());
		expect(document.activeElement).toBe(title());

		title().blur();
		opener().disabled = false;
		await restoreSettleFocus(null, title());
		expect(document.activeElement).toBe(title());

		title().blur();
		opener().remove();
		await restoreSettleFocus('settle-open', title());
		expect(document.activeElement).toBe(title());
	});

	it('un curseur posé ailleurs entre-temps y reste', async () => {
		const field = document.querySelector('input')!;
		field.focus();
		await restoreSettleFocus('settle-open', title());
		expect(document.activeElement).toBe(field);
	});
});
