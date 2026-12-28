// Story 86-5b (AC-9 (a), AC-10, M4, M5, M6) — les avertissements d'une méthode simple : le bandeau
// suit la cause, le groupe du taux net manquant n'offre pas « voir les lignes non comptées », mais
// par entrée le lien « Saisir le taux net » (Administrateur) ou la phrase pour les autres rôles ;
// l'entrée nomme l'activité. Et le message détaillé des trois codes de la TDFN.
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import VatFormWarnings from './VatFormWarnings.svelte';
import VatFormWarningDetail from './VatFormWarningDetail.svelte';
import { formulaireTdfn } from './vat-form.test-helper';
import type { VatFormWarning } from './vat-form.types';

const f = formulaireTdfn();
const manquant: VatFormWarning = {
	code: 'VAT_NET_RATE_MISSING',
	lineId: 24,
	date: '2025-03-02',
	expected: 'net_tax_rate',
	activityId: 9,
	blocking: true,
};

function rendre(warnings: VatFormWarning[], isAdmin: boolean) {
	render(VatFormWarnings, {
		warnings,
		lines: f.lines,
		onShowUncounted: vi.fn(),
		activities: f.suppliesPerActivity,
		method: f.method,
		isAdmin,
		year: 2025,
	});
}

describe('VatFormWarnings — taux net manquant (Story 86-5b)', () => {
	it('Administrateur : bandeau du taux net, lien « Saisir le taux net » vers l’activité et l’année, aucun « lignes non comptées » (M4, M5)', () => {
		rendre([manquant], true);
		expect(screen.getByTestId('vat-form-warnings-net-rate-missing').textContent).toContain('ni calculé ni déposé');
		expect(screen.queryByTestId('vat-form-warnings-not-fileable')).toBeNull();
		expect(screen.queryByTestId('vat-form-warning-show-uncounted-VAT_NET_RATE_MISSING')).toBeNull();
		const lien = screen.getByTestId('vat-form-warnings-set-net-rate');
		expect(lien.getAttribute('href')).toBe('/settings/vat?activity=9&year=2025#vat-activities');
		expect(screen.queryByTestId('vat-form-warnings-ask-admin-net-rate')).toBeNull();
		expect(screen.getByTestId('vat-form-warning-detail').textContent).toBe(
			'Aucun taux net pour Activité 30000 — Atelier en 2025 : les lignes de cette activité ne peuvent pas être calculées.',
		);
	});

	it('autre rôle : la phrase, sans lien ni chemin du menu (M6)', () => {
		rendre([manquant], false);
		expect(screen.queryByTestId('vat-form-warnings-set-net-rate')).toBeNull();
		const p = screen.getByTestId('vat-form-warnings-ask-admin-net-rate').textContent ?? '';
		expect(p).toContain('Demandez à l’administrateur');
		expect(p).not.toContain('→');
	});

	it('les deux causes : les deux bandeaux ; le lien « lignes non comptées » sur l’autre groupe seulement', () => {
		rendre([manquant, { code: 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD', lineId: 25, expected: 'net_tax_rate', blocking: true }], true);
		expect(screen.getByTestId('vat-form-warnings-not-fileable')).toBeTruthy();
		expect(screen.getByTestId('vat-form-warnings-net-rate-missing')).toBeTruthy();
		expect(screen.getByTestId('vat-form-warning-show-uncounted-VAT_FORM_LINE_NOT_SERVED_BY_METHOD')).toBeTruthy();
		expect(screen.queryByTestId('vat-form-warning-show-uncounted-VAT_NET_RATE_MISSING')).toBeNull();
	});

	it('une ligne à confirmer au dépôt (Story 86-9) : ni alerte ni bandeau « à corriger », mais le lien vers les lignes', () => {
		rendre(
			[
				{
					code: 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD',
					lineId: 25,
					expected: 'net_tax_rate',
					reason: 'input_tax_line',
					origin: 'reversal',
					remedy: 'none',
					blocking: false,
					confirmationRequired: true,
				},
			],
			true,
		);
		expect(screen.getByTestId('vat-form-warnings').getAttribute('role')).toBe('status');
		expect(screen.queryByTestId('vat-form-warnings-not-fileable')).toBeNull();
		expect(screen.getByTestId('vat-form-warning-show-uncounted-VAT_FORM_LINE_NOT_SERVED_BY_METHOD')).toBeTruthy();
		expect(screen.getByTestId('vat-form-warning-detail').textContent).toContain('Le dépôt vous demandera de confirmer');
	});

	it('une entrée sans ligne dont l’activité est connue ne dit plus « ne vise aucune ligne du formulaire »', () => {
		const { lineId: _, ...sansLigne } = manquant;
		rendre([sansLigne], true);
		expect(screen.getByTestId('vat-form-warnings').textContent).not.toContain('ne vise aucune ligne');
	});
});

describe('VatFormWarningDetail — codes de la TDFN (Story 86-5b)', () => {
	const detail = () => screen.getByTestId('vat-form-warning-detail').textContent;

	it('taux net manquant sans activité connue : la variante', () => {
		render(VatFormWarningDetail, { warning: { ...manquant, activityId: 999 }, activities: f.suppliesPerActivity, method: f.method });
		expect(detail()).toBe('Aucun taux net pour une activité de l’année : les lignes de cette activité ne peuvent pas être calculées.');
	});

	it('taux d’une autre méthode : les deux méthodes nommées', () => {
		render(VatFormWarningDetail, {
			warning: { code: 'VAT_NET_RATE_METHOD_MISMATCH', lineId: 21, expected: 'net_tax_rate', found: 'flat_rate', activityId: 7, blocking: false },
			activities: f.suppliesPerActivity,
			method: f.method,
		});
		expect(detail()).toBe(
			'Le taux de Activité 12345 — Conseil est un taux « Taux forfaitaire », l’année est en « Taux de la dette fiscale nette (TDFN) ».',
		);
	});

	it('ligne non servie par la méthode : le message de la raison (Story 86-9, C-9-19), le texte général sans raison', () => {
		const { unmount } = render(VatFormWarningDetail, {
			warning: { code: 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD', lineId: 25, expected: 'net_tax_rate', reason: 'sale_without_activity', variant: 'taxable', remedy: 'edit_entry', blocking: true },
			method: f.method,
		});
		expect(detail()).toBe(
			'Cette vente n’a pas d’activité : la méthode « Taux de la dette fiscale nette (TDFN) » ne la compte pas. Modifiez l’écriture (« Modifier » sur sa fiche) : saisissez la vente TVA comprise, au code de son activité, sans ligne de TVA séparée. Ne lui retirez pas son code : elle sortirait du chiffre d’affaires déclaré.',
		);
		unmount();
		const r = render(VatFormWarningDetail, {
			warning: { code: 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD', lineId: 26, expected: 'net_tax_rate', reason: 'input_tax_line', origin: 'reversal', remedy: 'none', blocking: false, confirmationRequired: true },
			method: f.method,
		});
		expect(detail()).toContain('vient de la contre-passation d’un achat');
		expect(detail()).toContain('au besoin par l’AFC');
		expect(detail()).not.toContain('retirez');
		r.unmount();
		render(VatFormWarningDetail, {
			warning: { code: 'VAT_FORM_LINE_NOT_SERVED_BY_METHOD', lineId: 25, expected: 'net_tax_rate', blocking: true },
			method: f.method,
		});
		const texte = detail() ?? '';
		expect(texte).toBe(
			'Cette ligne ne se compte pas en méthode « Taux de la dette fiscale nette (TDFN) » : le manuel dit, selon sa nature, le geste qui la fait compter.',
		);
		expect(texte).not.toContain('retirez');
	});

	it('correction négative : en méthode simple le 415 de l’art. 38, jamais « impôt préalable » ; en effective inchangé (M23)', () => {
		const w: VatFormWarning = { code: 'VAT_FORM_CORRECTION_NEGATIVE', box: 415, blocking: false };
		const { unmount } = render(VatFormWarningDetail, { warning: w, method: 'net_tax_rate' });
		expect(detail()).toContain('procédure de déclaration (art. 38)');
		expect(detail()).not.toContain('préalable');
		unmount();
		render(VatFormWarningDetail, { warning: w, method: 'effective' });
		expect(detail()).toContain('préalable');
	});
});
