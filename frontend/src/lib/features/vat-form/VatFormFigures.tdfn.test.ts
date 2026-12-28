// Story 86-5b (AC-2, AC-3, AC-26) — la section II d'une méthode simple : une ligne par activité,
// dans l'ordre de la réponse, au chiffre 323 lu de la réponse (M1) ; en-têtes et libellés du 415
// et du 479 par la méthode (M3, M15) ; taux par la règle unique, contrôlés par `textContent` à la
// chaîne exacte (M20) ; un taux ou un impôt absent ; l'effective inchangée.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';

const loc = vi.hoisted(() => ({ locale: 'fr-CH' }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, f: string, a?: Record<string, unknown>) =>
		a ? f.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(a[k] ?? '')) : f,
	i18nLocale: () => loc.locale,
}));

import VatFormFigures from './VatFormFigures.svelte';
import { formulaire, formulaireTdfn } from './vat-form.test-helper';
import type { VatForm } from './vat-form.types';

beforeEach(() => {
	loc.locale = 'fr-CH';
});

function props(f: VatForm, interactive: boolean, extra: Record<string, unknown> = {}) {
	return {
		figures: f.figures,
		suppliesPerRate: f.suppliesPerRate,
		suppliesPerActivity: f.suppliesPerActivity ?? [],
		method: f.method,
		acquisitions: f.acquisitions,
		totals: f.totals,
		roundPayableTo5ct: f.roundPayableTo5ct,
		interactive,
		...extra,
	};
}

const texte = (id: string) => screen.getByTestId(id).textContent ?? '';

describe('VatFormFigures — méthode simple (Story 86-5b)', () => {
	it('une ligne par activité, dans l’ordre de la réponse, au chiffre 323, avant les acquisitions (M1)', () => {
		render(VatFormFigures, props(formulaireTdfn(), false));
		const section = screen.getByTestId('vat-form-section-tax');
		const ids = [...section.querySelectorAll('tr[data-testid]')].map((r) => r.getAttribute('data-testid'));
		const rang = (id: string) => ids.indexOf(id);
		expect(rang('vat-form-row-activity-7')).toBeGreaterThan(-1);
		expect(rang('vat-form-row-activity-7')).toBeLessThan(rang('vat-form-row-activity-3'));
		expect(rang('vat-form-row-activity-3')).toBeLessThan(rang('vat-form-row-activity-9'));
		expect(rang('vat-form-row-activity-9')).toBeLessThan(rang('vat-form-row-383-8.10'));
		expect(rang('vat-form-row-383-8.10')).toBeLessThan(rang('vat-form-row-399'));
		const a = texte('vat-form-row-activity-7');
		expect(a.startsWith('323')).toBe(true);
		expect(a).toContain('Activité 12345 — Conseil');
		expect(a).toContain('1’200.20');
	});

	it('taux à la française, espace ordinaire avant « % », aucune insécable ni point (M20)', () => {
		render(VatFormFigures, props(formulaireTdfn(), false));
		expect(texte('vat-form-activity-rate-7')).toBe('6,2 %');
		expect(texte('vat-form-activity-rate-7')).not.toContain('\u00a0');
		const acq = texte('vat-form-row-383-8.10');
		expect(acq).toContain('8,1 %');
		expect(acq).not.toContain('8.1 %');
		expect(acq).not.toContain('8.10 %');
	});

	it('revue P1 (T2-L1) : une cellule de taux ne se coupe pas avant « % » (espace ordinaire, cellule insécable par CSS)', () => {
		render(VatFormFigures, props(formulaireTdfn(), false));
		for (const id of ['vat-form-activity-rate-7', 'vat-form-rate-383-8.10']) {
			const cellule = screen.getByTestId(id);
			expect(cellule.className).toContain('whitespace-nowrap');
			expect(cellule.textContent).not.toContain('\u00a0');
		}
	});

	it('taux net manquant : « taux net manquant » et « — » pour l’impôt, jamais « null »', () => {
		render(VatFormFigures, props(formulaireTdfn(), false));
		expect(texte('vat-form-activity-rate-9')).toBe('taux net manquant');
		const c = texte('vat-form-row-activity-9');
		expect(c).toContain('—');
		expect(c).not.toContain('null');
		expect(c).not.toContain('NaN');
	});

	it('l’impôt d’une activité s’arrondit à l’affichage seulement (valeur servie à quatre décimales)', () => {
		render(VatFormFigures, props(formulaireTdfn(), false));
		expect(texte('vat-form-row-activity-7')).toContain('74.41');
		expect(texte('vat-form-row-activity-7')).not.toContain('74.4124');
	});

	it('en-CH : « 6.2 % » (forme de la langue, 85-9)', () => {
		loc.locale = 'en-CH';
		render(VatFormFigures, props(formulaireTdfn(), false));
		expect(texte('vat-form-activity-rate-7')).toBe('6.2 %');
	});

	it('en-têtes « Taux net » et « Chiffre d’affaires TVA comprise » ; 479 « Total du crédit d’impôt » ; 415 en section II (M3, M15)', () => {
		render(VatFormFigures, props(formulaireTdfn(), false));
		expect(texte('vat-form-column-rate')).toBe('Taux net');
		expect(texte('vat-form-column-base')).toBe('Chiffre d’affaires TVA comprise');
		const t479 = texte('vat-form-row-479');
		expect(t479).toContain('Total du crédit d’impôt');
		expect(t479).toContain('-10.00');
		expect(t479).not.toContain('préalable');
		expect(texte('vat-form-row-415')).toContain('procédure de déclaration (art. 38)');
		expect(screen.getByTestId('vat-form-section-tax').querySelector('[data-testid="vat-form-row-415"]')).toBeTruthy();
		expect(screen.getByTestId('vat-form-section-turnover').querySelector('[data-testid="vat-form-row-500"]')).toBeNull();
		expect(texte('vat-form-row-399')).toContain('113.51');
	});

	it('taux forfaitaire : en-tête « Taux forfaitaire », jamais « Taux net » (M15)', () => {
		render(VatFormFigures, props(formulaireTdfn({ method: 'flat_rate' }), false));
		expect(texte('vat-form-column-rate')).toBe('Taux forfaitaire');
	});

	it('interactif : l’impôt de l’activité est un bouton de détail par activité, même sans taux', async () => {
		const onOpenDetail = vi.fn();
		render(VatFormFigures, props(formulaireTdfn(), true, { onOpenDetail }));
		const b = screen.getByTestId('vat-form-box-button-activity-7');
		expect(b.getAttribute('aria-label')).toContain('Activité 12345 — Conseil');
		expect(b.getAttribute('aria-expanded')).toBe('false');
		await fireEvent.click(b);
		expect(onOpenDetail).toHaveBeenCalledWith(323, null, 7);
		expect(screen.getByTestId('vat-form-box-button-activity-9').textContent).toBe('—');
	});

	it('effective : aucune ligne d’activité, en-têtes d’avant, 479 « Total de l’impôt préalable », taux « 8,1 % »', () => {
		render(VatFormFigures, props(formulaire(), false));
		expect(screen.queryByTestId('vat-form-row-activity-7')).toBeNull();
		expect(texte('vat-form-column-rate')).toBe('Taux');
		expect(texte('vat-form-column-base')).toBe('Prestations');
		expect(texte('vat-form-row-479')).toContain('Total de l’impôt préalable');
		expect(texte('vat-form-row-303-8.10')).toContain('8,1 %');
		expect(texte('vat-form-row-303-8.10')).not.toContain('8.10 %');
	});
});
