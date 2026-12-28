// Story 84-4b (AC-8, C-4b-3, C-4b-4, C-4b-12) — l'écart par chiffre d'un rectificatif : lu dans le
// seul champ `delta` servi (aucune soustraction), dans l'ordre servi, écart signé, lignes non nulles
// mises en évidence, lignes par taux changées seulement, totaux par les constantes de 83-2b, « Aucun
// écart » et tableau replié, phrase « non comptabilisé », aucun montant confirmé.

import { describe, expect, it, vi } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec({})(k, f, a), i18nLocale: () => 'fr-CH' };
});

import VatReturnDelta from './VatReturnDelta.svelte';
import { deltaNul, deltaServi } from './vat-returns.test-helper';

describe('VatReturnDelta — AC-8', () => {
	it('une ligne par chiffre dans l’ordre servi, montants tels que servis, écart signé (non recalculé)', () => {
		// L'écart servi (+99.00) diffère volontairement de current − previous (+50.00) : l'écran lit `delta`.
		const d = deltaServi({
			figures: [
				{ box: 200, previous: '1000.00', current: '1050.00', delta: '99.00' },
				{ box: 302, previous: '81.00', current: '81.00', delta: '0.00' },
				{ box: 400, previous: '10.00', current: '5.00', delta: '-5.00' },
			],
		});
		render(VatReturnDelta, { delta: d });
		const lignes = screen.getAllByTestId('vat-return-delta-row');
		expect(lignes.map((l) => l.getAttribute('data-box'))).toEqual(['200', '302', '400']);
		expect(within(lignes[0]).getByTestId('vat-return-delta-amount').textContent?.trim()).toBe('+99.00');
		expect(lignes[0].textContent).toContain('1’000.00');
		expect(lignes[0].textContent).toContain('1’050.00');
		expect(lignes[0].getAttribute('data-delta')).toBe('nonzero');
		expect(lignes[1].getAttribute('data-delta')).toBe('zero');
		expect(within(lignes[2]).getByTestId('vat-return-delta-amount').textContent?.trim()).toBe('-5.00');
	});

	it('en-têtes « Déposé (vN) » et « Rectificatif (vM) » par previousRevision et revision', () => {
		render(VatReturnDelta, { delta: deltaServi({ previousRevision: 1, revision: 2 }) });
		const t = screen.getByTestId('vat-return-delta').textContent ?? '';
		expect(t).toContain('Déposé (v1)');
		expect(t).toContain('Rectificatif (v2)');
	});

	it('lignes par taux : seules celles dont la base ou l’impôt a changé', () => {
		render(VatReturnDelta, {
			delta: deltaServi({
				suppliesPerRate: [
					{ box: 303, category: 'normal', rate: '8.10', previousBase: '1000.00', currentBase: '1050.00', deltaBase: '50.00', previousTax: '81.00', currentTax: '85.05', deltaTax: '4.05' },
					{ box: 312, category: 'reduced', rate: '2.60', previousBase: '10.00', currentBase: '10.00', deltaBase: '0.00', previousTax: '0.26', currentTax: '0.26', deltaTax: '0.00' },
				],
			}),
		});
		const taux = screen.getAllByTestId('vat-return-delta-rate');
		expect(taux).toHaveLength(1);
		expect(taux[0].getAttribute('data-box')).toBe('303');
		expect(taux[0].textContent).toContain('+4.05');
	});

	it('totaux : impôt dû, préalable, à payer, arrondi — aucun montant confirmé', () => {
		render(VatReturnDelta, { delta: deltaServi() });
		const totaux = screen.getAllByTestId('vat-return-delta-total').map((t) => t.getAttribute('data-total'));
		expect(totaux).toEqual(['taxDue', 'inputTax', 'payable', 'payableRounded']);
		expect(screen.getByTestId('vat-return-delta').textContent).not.toMatch(/confirm/i);
		expect(screen.getByTestId('vat-return-delta-not-booked').textContent).toContain('n’est pas comptabilisé par Kesh');
	});

	it('Story 86-5b (revue P5, M1) — méthode simple : l’écart se passe à la main, comptes nommés', () => {
		render(VatReturnDelta, { delta: deltaServi(), method: 'net_tax_rate' });
		const p = screen.getByTestId('vat-return-delta-not-booked').textContent ?? '';
		expect(p).not.toContain('viendra avec la comptabilisation');
		expect(p).toContain('en sens inverse si l’impôt baisse');
		expect(p).toContain('il se passe comme l’écriture du décompte');
		// Revue P7 (L1) : la phrase de l'écriture n'est qu'au panneau de comptabilisation, affiché sur le
		// même écran ; elle n'est pas écrite deux fois.
		expect(p).not.toContain('Passez l’écriture à la main depuis le journal');
	});

	it('aucun écart : la phrase « Aucun écart » et le tableau replié', () => {
		render(VatReturnDelta, { delta: deltaNul() });
		expect(screen.getByTestId('vat-return-delta-none').textContent).toContain('Aucun écart avec la version déposée');
		expect((screen.getByTestId('vat-return-delta-details') as HTMLDetailsElement).open).toBe(false);
	});

	it('un écart non nul : tableau déplié, pas de phrase « Aucun écart »', () => {
		render(VatReturnDelta, { delta: deltaServi() });
		expect(screen.queryByTestId('vat-return-delta-none')).toBeNull();
		expect((screen.getByTestId('vat-return-delta-details') as HTMLDetailsElement).open).toBe(true);
	});

	it('revue P1 (L4) : « -0.00 » servi n’est pas un avoir — libellé du montant à payer', () => {
		const d = deltaServi();
		d.totals.payable = { previous: '10.00', current: '-0.00', delta: '-10.00' };
		render(VatReturnDelta, { delta: d });
		const ligne = screen.getAllByTestId('vat-return-delta-total').find((t) => t.getAttribute('data-total') === 'payable')!;
		expect(ligne.textContent).toContain('Montant à payer');
		expect(ligne.textContent).not.toContain('Avoir');
	});

	it('revue P1 (L4) : un montant devenu négatif se lit « avoir », l’ancien libellé dit aussi le changement de signe', () => {
		const d = deltaServi();
		d.totals.payable = { previous: '10.00', current: '-5.00', delta: '-15.00' };
		render(VatReturnDelta, { delta: d });
		const ligne = screen.getAllByTestId('vat-return-delta-total').find((t) => t.getAttribute('data-total') === 'payable')!;
		expect(ligne.textContent).toContain('Avoir de l’assujetti');
		expect(ligne.textContent).toContain('Montant à payer');
	});
});

describe('VatReturnDelta — par activité (Story 86-5b, AC-14, M12)', () => {
	const activite = (p: Record<string, unknown> = {}) => ({
		box: 323,
		activityId: 7,
		activityNumber: '12345',
		label: 'Conseil',
		rate: '6.2',
		previousBase: '1000.00',
		currentBase: '1100.00',
		deltaBase: '100.00',
		previousTax: '62.00',
		currentTax: '68.20',
		deltaTax: '6.20',
		...p,
	});

	it('la ligne de l’activité changée, taux à la française (espace ordinaire), sans chiffre ni catégorie', () => {
		render(VatReturnDelta, { delta: deltaServi({ suppliesPerActivity: [activite(), activite({ activityId: 3, activityNumber: '20000', deltaBase: '0.00', deltaTax: '0.00' })] }), method: 'net_tax_rate' });
		const lignes = screen.getAllByTestId('vat-return-delta-activity');
		expect(lignes).toHaveLength(1);
		const t = lignes[0].textContent ?? '';
		expect(t).toContain('Activité 12345 — Conseil 6,2 % : base +100.00, impôt');
		expect(t).not.toContain('\u00a0');
		expect(t).toContain('+6.20');
	});

	it('taux net manquant : « taux net manquant », impôts « — », jamais « 0 » ni « null »', () => {
		render(VatReturnDelta, {
			delta: deltaServi({ suppliesPerActivity: [activite({ rate: null, previousTax: null, currentTax: null, deltaTax: null })] }),
			method: 'net_tax_rate',
		});
		const t = screen.getByTestId('vat-return-delta-activity').textContent ?? '';
		expect(t).toContain('taux net manquant :');
		expect(t).not.toContain('null');
		expect(t).not.toContain('%');
		expect(within(screen.getByTestId('vat-return-delta-activity')).getAllByText('—')).toHaveLength(3);
	});

	it('« Aucun écart » tient compte des activités (M12)', () => {
		const nul = deltaNul();
		const { unmount } = render(VatReturnDelta, { delta: { ...nul, suppliesPerActivity: [activite()] }, method: 'net_tax_rate' });
		expect(screen.queryByTestId('vat-return-delta-none')).toBeNull();
		unmount();
		render(VatReturnDelta, { delta: { ...nul, suppliesPerActivity: [activite({ deltaBase: '0.00', deltaTax: '0.00' })] }, method: 'net_tax_rate' });
		expect(screen.getByTestId('vat-return-delta-none')).toBeTruthy();
	});

	it('méthode simple : le 479 sous « Total du crédit d’impôt »', () => {
		render(VatReturnDelta, { delta: deltaServi(), method: 'net_tax_rate' });
		const t = screen.getAllByTestId('vat-return-delta-total').find((x) => x.getAttribute('data-total') === 'inputTax');
		expect(t?.textContent).toContain('Total du crédit d’impôt');
	});
});
