// Story 86-5b (AC-3, AC-4, AC-5, AC-10, AC-26) — les libellés et les fonctions pures de l'écran
// *Décompte TVA* d'une méthode simple : répartition des chiffres sans 400 (M14), en-têtes par
// méthode (M15), libellés du 415 et du 479 (M3), libellé d'une activité, causes bloquantes (M4),
// taux net déjà composé.
import { describe, expect, it } from 'vitest';
import {
	VAT_FORM_BOX_INPUT_TAX,
	VAT_FORM_BOX_INPUT_TAX_CORRECTION,
	VAT_FORM_NET_RATE_MISSING_CODE,
	splitFigures,
	vatFormActivityLineLabel,
	vatFormBlockingCauses,
	vatFormBoxLabel,
	vatFormBoxLabelFor,
	vatFormNetRateText,
	vatFormRateColumnLabels,
} from './vat-form-labels';
import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
import { chiffres, chiffresSimples } from './vat-form.test-helper';

const boites = (fs: { box: number }[]) => fs.map((f) => f.box);

describe('splitFigures (AC-3 (a), M14)', () => {
	it('liste TDFN : section I = 200 à 299, section II = 415, 500 et 510 hors de la section I, autres flux 900 et 910', () => {
		const s = splitFigures(chiffresSimples({}));
		expect(boites(s.turnover)).toEqual([200, 205, 220, 221, 225, 230, 235, 280, 289, 299]);
		expect(boites(s.tax)).toEqual([415]);
		expect(boites(s.other)).toEqual([900, 910]);
	});

	it('liste effective : répartition inchangée', () => {
		const s = splitFigures(chiffres({}));
		expect(boites(s.turnover)).toEqual([200, 205, 220, 221, 225, 230, 235, 280, 289, 299]);
		expect(boites(s.tax)).toEqual([400, 405, 410, 415, 420]);
		expect(boites(s.other)).toEqual([900, 910]);
	});

	it('sans aucun chiffre de la section II : 500 et 510 n’entrent pas en section I', () => {
		const s = splitFigures([200, 299, 500, 510, 900].map((box) => ({ box, amount: '0.00' })));
		expect(boites(s.turnover)).toEqual([200, 299]);
		expect(boites(s.tax)).toEqual([]);
	});
});

describe('vatFormRateColumnLabels (AC-3 (b), M15)', () => {
	it('un en-tête par méthode ; le taux forfaitaire ne se lit jamais « Taux net »', () => {
		expect(vatFormRateColumnLabels('effective')).toEqual({ rate: 'Taux', base: 'Prestations' });
		expect(vatFormRateColumnLabels('net_tax_rate')).toEqual({ rate: 'Taux net', base: 'Chiffre d’affaires TVA comprise' });
		expect(vatFormRateColumnLabels('flat_rate')).toEqual({ rate: 'Taux forfaitaire', base: 'Chiffre d’affaires TVA comprise' });
		expect(vatFormRateColumnLabels('autre')).toEqual(vatFormRateColumnLabels('effective'));
	});

	it('accord avec isSimpleVatMethod : les en-têtes diffèrent de l’effective si et seulement si la méthode est simple', () => {
		const effective = vatFormRateColumnLabels('effective');
		for (const m of ['effective', 'net_tax_rate', 'flat_rate', 'autre']) {
			const l = vatFormRateColumnLabels(m);
			expect(l.rate !== effective.rate && l.base !== effective.base).toBe(isSimpleVatMethod(m));
		}
	});
});

describe('vatFormBoxLabelFor (AC-3 (c), M3)', () => {
	it('méthode simple : le 415 et le 479 du formulaire TDFN, jamais « impôt préalable »', () => {
		for (const m of ['net_tax_rate', 'flat_rate']) {
			expect(vatFormBoxLabelFor(VAT_FORM_BOX_INPUT_TAX_CORRECTION, m)).toBe(
				'Corrections en cas de prise en charge dans le cadre de la procédure de déclaration (art. 38)',
			);
			expect(vatFormBoxLabelFor(VAT_FORM_BOX_INPUT_TAX, m)).toBe('Total du crédit d’impôt');
			expect(vatFormBoxLabelFor(VAT_FORM_BOX_INPUT_TAX, m)).not.toContain('préalable');
		}
	});

	it('effective, et tout autre chiffre : le libellé d’avant', () => {
		for (const b of [VAT_FORM_BOX_INPUT_TAX_CORRECTION, VAT_FORM_BOX_INPUT_TAX, 200, 399, 500]) {
			expect(vatFormBoxLabelFor(b, 'effective')).toBe(vatFormBoxLabel(b));
		}
		for (const b of [200, 299, 399, 500, 510]) expect(vatFormBoxLabelFor(b, 'net_tax_rate')).toBe(vatFormBoxLabel(b));
		expect(vatFormBoxLabelFor(VAT_FORM_BOX_INPUT_TAX, 'effective')).toBe('Total de l’impôt préalable');
	});
});

describe('vatFormActivityLineLabel (AC-5)', () => {
	it('« Activité <numéro> — <libellé> »', () => {
		expect(vatFormActivityLineLabel({ activityNumber: '12345', label: 'Conseil' })).toBe('Activité 12345 — Conseil');
	});
});

describe('vatFormNetRateText (AC-26, C-5b-24)', () => {
	it('le taux par la règle unique, « % » compris, espace ordinaire ; « taux net manquant » sans taux', () => {
		expect(vatFormNetRateText('6.20')).toBe('6,2 %');
		expect(vatFormNetRateText('6.20')).not.toContain('\u00a0');
		expect(vatFormNetRateText(null)).toBe('taux net manquant');
	});
});

describe('vatFormBlockingCauses (AC-10, M4)', () => {
	const bloquant = (code: string) => ({ code, blocking: true });
	it('aucun, l’un, l’autre, les deux ; un non bloquant ne compte pas', () => {
		expect(vatFormBlockingCauses([])).toEqual({ uncounted: false, netRateMissing: false });
		expect(vatFormBlockingCauses([bloquant(VAT_FORM_NET_RATE_MISSING_CODE)])).toEqual({ uncounted: false, netRateMissing: true });
		expect(vatFormBlockingCauses([bloquant('VAT_FORM_BOX_UNRESOLVED')])).toEqual({ uncounted: true, netRateMissing: false });
		expect(
			vatFormBlockingCauses([bloquant('VAT_FORM_BOX_UNRESOLVED'), bloquant(VAT_FORM_NET_RATE_MISSING_CODE)]),
		).toEqual({ uncounted: true, netRateMissing: true });
		expect(vatFormBlockingCauses([{ code: 'VAT_NET_RATE_METHOD_MISMATCH', blocking: false }])).toEqual({
			uncounted: false,
			netRateMissing: false,
		});
	});
});
