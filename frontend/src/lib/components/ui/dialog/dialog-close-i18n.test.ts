// Story 94-1 (#1727) — le texte d'accessibilité du bouton de fermeture d'un dialogue et le bouton
// du pied viennent de la clé commune `common-close`, non d'un « Close » en dur.

import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';

const cles: string[] = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string) => {
		cles.push(key);
		return fallback;
	}
}));

import Host from './DialogCloseHost.test.svelte';

describe('dialogue — fermeture traduite (Story 94-1, #1727)', () => {
	it('la croix et le bouton du pied disent « Fermer », par la clé common-close', async () => {
		render(Host);
		const boutons = await vi.waitFor(() => {
			const b = Array.from(document.querySelectorAll('button')).filter(
				(e) => (e.textContent ?? '').trim() === 'Fermer'
			);
			expect(b.length).toBe(2);
			return b;
		});
		expect(boutons.some((b) => b.querySelector('.sr-only'))).toBe(true);
		expect(cles.filter((k) => k === 'common-close').length).toBeGreaterThanOrEqual(2);
		expect(document.body.textContent).not.toContain('Close');
	});
});
