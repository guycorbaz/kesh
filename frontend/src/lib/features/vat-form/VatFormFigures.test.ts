// Story 84-3b (C-3b-4, T2) — les trois sections extraites de l'écran du décompte : interactives
// (formulaire : boutons de détail, `data-testid` de 83-2b), ou non (instantané : aucun bouton,
// préfixe propre). La non-régression du formulaire est tenue par `VatFormScreen.test.ts`, inchangé
// dans ses assertions.

import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, f: string, a?: Record<string, unknown>) =>
		a ? f.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(a[k] ?? '')) : f,
	i18nLocale: () => 'fr-CH',
}));

import VatFormFigures from './VatFormFigures.svelte';
import { formulaire } from './vat-form.test-helper';

function props(interactive: boolean, extra: Record<string, unknown> = {}) {
	const f = formulaire();
	return {
		figures: f.figures,
		suppliesPerRate: f.suppliesPerRate,
		acquisitions: f.acquisitions,
		totals: f.totals,
		roundPayableTo5ct: true,
		interactive,
		...extra,
	};
}

describe('VatFormFigures', () => {
	it('interactif : les boutons de détail du formulaire, aux data-testid de 83-2b', async () => {
		const onOpenDetail = vi.fn();
		render(VatFormFigures, props(true, { onOpenDetail }));
		expect(screen.getByTestId('vat-form-section-turnover')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('vat-form-box-button-200'));
		expect(onOpenDetail).toHaveBeenCalledWith(200, null);
		await fireEvent.click(screen.getByTestId('vat-form-box-button-303-8.10'));
		expect(onOpenDetail).toHaveBeenCalledWith(303, '8.10');
		expect(screen.getByTestId('vat-form-row-payable-rounded')).toBeTruthy();
	});

	it('instantané : aucun bouton, montants en texte, préfixe propre', () => {
		render(VatFormFigures, props(false, { testIdPrefix: 'snap' }));
		expect(screen.queryAllByRole('button')).toHaveLength(0);
		expect(screen.getByTestId('snap-row-200').textContent).toContain('1’500.00');
		expect(screen.getByTestId('snap-row-303-8.10').textContent).toContain('81.00');
		expect(screen.queryByTestId('vat-form-section-turnover')).toBeNull();
		expect(screen.getByTestId('snap-section-other')).toBeTruthy();
	});
});
