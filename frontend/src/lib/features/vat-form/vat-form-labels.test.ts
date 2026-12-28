// Story 83-2b (AC-4, AC-6, AC-9, AC-12) — les libellés de l'écran *Décompte TVA* : une table par
// sorte, le renvoi des chiffres d'un code à `formBoxLabel`, les avertissements et les motifs
// complets, la répartition des `figures` en sections.
import { describe, expect, it, vi, beforeEach } from 'vitest';

const table = vi.hoisted(() => ({ marque: false }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		if (table.marque) return `⟦${key}${args ? JSON.stringify(args) : ''}⟧`;
		return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args[k])) : fallback;
	},
	i18nLocale: () => 'fr-CH',
}));

import {
	VAT_FORM_BOX_CREDIT,
	VAT_FORM_BOX_LABELS,
	VAT_FORM_BOX_PAYABLE,
	VAT_FORM_OTHER_FLOWS_BOXES,
	VAT_FORM_PERIOD_LABELS,
	VAT_FORM_TAX_SECTION_FIRST_BOX,
	VAT_FORM_TOTAL_BOXES,
	VAT_FORM_UNAVAILABLE_LABELS,
	VAT_FORM_WARNING_LABELS,
	isAmountZero,
	payableFigure,
	splitFigures,
	vatFormBoxLabel,
	vatFormPeriodLabel,
	vatFormRateLineLabel,
	vatFormUnavailableLabel,
	vatFormWarningTitle,
} from './vat-form-labels';
import type { VatFormFigure } from './vat-form.types';

beforeEach(() => {
	table.marque = false;
});

/** Les 19 chiffres du formulaire, dans l'ordre de `CHIFFRES_DU_FORMULAIRE` (fixture). */
const BOXES = [200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 400, 405, 410, 415, 420, 500, 510, 900, 910];
const figures = (amounts: Record<number, string> = {}): VatFormFigure[] =>
	BOXES.map((box) => ({ box, amount: amounts[box] ?? '0.00' }));

describe('vatFormBoxLabel', () => {
	it('un chiffre d’un code → formBoxLabel (clé vat-codes-box-<n>)', () => {
		table.marque = true;
		expect(vatFormBoxLabel(220)).toBe('⟦vat-codes-box-220⟧');
		expect(vatFormBoxLabel(400)).toBe('⟦vat-codes-box-400⟧');
		expect(vatFormBoxLabel(910)).toBe('⟦vat-codes-box-910⟧');
	});

	it('un total du formulaire → vat-form-box-<n>', () => {
		table.marque = true;
		for (const box of [200, 289, 299, 399, 479, 500, 510]) {
			expect(vatFormBoxLabel(box)).toBe(`⟦vat-form-box-${box}⟧`);
		}
	});

	it('repli français et chiffre inconnu', () => {
		expect(vatFormBoxLabel(399)).toBe('Total de l’impôt dû');
		expect(vatFormBoxLabel(777)).toBe('777');
	});
});

describe('vatFormRateLineLabel', () => {
	it('3xx → catégorie (vat-category-<c>) dans vat-form-supply-rate ; 38x dans vat-form-acquisition-rate', () => {
		expect(vatFormRateLineLabel('supply', 'normal')).toBe('Prestations imposables — normal');
		expect(vatFormRateLineLabel('acquisition', 'reduced')).toBe(
			'Impôt sur les acquisitions — reduced',
		);
		table.marque = true;
		expect(vatFormRateLineLabel('supply', 'normal')).toBe(
			'⟦vat-form-supply-rate{"category":"⟦vat-category-normal⟧"}⟧',
		);
	});

	it('une catégorie sans clé s’affiche telle quelle', () => {
		expect(vatFormRateLineLabel('supply', 'maison')).toBe('Prestations imposables — maison');
	});
});

describe('avertissements et motifs', () => {
	it('treize codes, chacun son titre vat-form-warning-<suffixe> sans variable', () => {
		expect(Object.keys(VAT_FORM_WARNING_LABELS)).toEqual([
			'VAT_FORM_FOREIGN_LINE_IGNORED',
			'VAT_FORM_DECLARED_BASE_IGNORED',
			'VAT_FORM_BOX_UNRESOLVED',
			'VAT_RATE_MISSING_AT_DATE',
			'VAT_TAX_ON_UNTAXED_CODE',
			'VAT_FORM_LINE_OUTSIDE_REGISTRATION',
			'VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT',
			'VAT_FORM_CORRECTION_NEGATIVE',
			'VAT_FORM_RATE_OF_OTHER_PERIOD',
			'VAT_FORM_PURCHASE_CODE_ON_REVENUE',
			// Story 86-5a1 (AC-29) : les trois codes de la méthode simple, en fin d'ordre.
			'VAT_FORM_LINE_NOT_SERVED_BY_METHOD',
			'VAT_NET_RATE_MISSING',
			'VAT_NET_RATE_METHOD_MISMATCH',
		]);
		table.marque = true;
		expect(vatFormWarningTitle('VAT_NET_RATE_MISSING')).toBe('⟦vat-form-warning-net-rate-missing⟧');
		// Story 85-8a1 (AC-6) : le titre du code d'achat sur un produit.
		expect(vatFormWarningTitle('VAT_FORM_PURCHASE_CODE_ON_REVENUE')).toBe(
			'⟦vat-form-warning-purchase-code-on-revenue⟧',
		);
		expect(vatFormWarningTitle('VAT_RATE_MISSING_AT_DATE')).toBe(
			'⟦vat-form-warning-rate-missing-at-date⟧',
		);
		expect(vatFormWarningTitle('VAT_FORM_RATE_OF_OTHER_PERIOD')).toBe(
			'⟦vat-form-warning-rate-of-other-period⟧',
		);
	});

	it('suffixe = règle de cle_du_titre_d_avertissement (préfixe VAT_FORM_ ou VAT_ retiré, kebab)', () => {
		for (const [code, [suffixe]] of Object.entries(VAT_FORM_WARNING_LABELS)) {
			const attendu = (code.startsWith('VAT_FORM_') ? code.slice(9) : code.slice(4))
				.toLowerCase()
				.replaceAll('_', '-');
			expect(suffixe).toBe(attendu);
		}
	});

	it('un code inconnu s’affiche sous son code brut', () => {
		expect(vatFormWarningTitle('VAT_FORM_NEW_CODE')).toBe('VAT_FORM_NEW_CODE');
	});

	it('quatre motifs, chacun vat-form-unavailable-<motif en kebab>', () => {
		expect(Object.keys(VAT_FORM_UNAVAILABLE_LABELS)).toEqual([
			'year_not_set',
			'not_registered',
			'method_not_served',
			'consideration_not_served',
		]);
		table.marque = true;
		expect(vatFormUnavailableLabel('method_not_served')).toBe(
			'⟦vat-form-unavailable-method-not-served⟧',
		);
		table.marque = false;
		expect(vatFormUnavailableLabel('inconnu')).toBe('inconnu');
	});
});

describe('vatFormPeriodLabel', () => {
	it('par périodicité, variables number et year', () => {
		expect(vatFormPeriodLabel('quarterly', 2, 2025)).toBe('Trimestre 2 de 2025');
		expect(vatFormPeriodLabel('yearly', 1, 2025)).toBe('Année 2025');
		table.marque = true;
		expect(vatFormPeriodLabel('half_yearly', 1, 2025)).toBe(
			'⟦vat-form-period-half-yearly{"number":1,"year":2025}⟧',
		);
		expect(Object.keys(VAT_FORM_PERIOD_LABELS)).toEqual(['monthly', 'quarterly', 'half_yearly', 'yearly']);
	});
});

describe('constantes et sections', () => {
	it('les constantes de structure', () => {
		expect(VAT_FORM_TAX_SECTION_FIRST_BOX).toBe(400);
		expect([...VAT_FORM_OTHER_FLOWS_BOXES]).toEqual([900, 910]);
		expect([...VAT_FORM_TOTAL_BOXES]).toEqual([289, 299, 500, 510]);
		expect(Object.keys(VAT_FORM_BOX_LABELS).sort()).toEqual(
			['200', '289', '299', '399', '479', '500', '510'].sort(),
		);
	});

	it('répartition des figures en sections, comme au PDF', () => {
		const s = splitFigures(figures());
		expect(s.turnover.map((f) => f.box)).toEqual([200, 205, 220, 221, 225, 230, 235, 280, 289, 299]);
		expect(s.tax.map((f) => f.box)).toEqual([400, 405, 410, 415, 420]);
		expect(s.other.map((f) => f.box)).toEqual([900, 910]);
	});

	it('500 ou 510 : celui qui n’est pas nul, 500 à zéro si les deux le sont', () => {
		expect(payableFigure(figures({ 500: '120.00' }))).toEqual({ box: VAT_FORM_BOX_PAYABLE, amount: '120.00' });
		expect(payableFigure(figures({ 510: '45.50' }))).toEqual({ box: VAT_FORM_BOX_CREDIT, amount: '45.50' });
		expect(payableFigure(figures())).toEqual({ box: VAT_FORM_BOX_PAYABLE, amount: '0.00' });
	});

	it('isAmountZero', () => {
		expect(isAmountZero('0')).toBe(true);
		expect(isAmountZero('0.0000')).toBe(true);
		expect(isAmountZero('-0.00')).toBe(true);
		expect(isAmountZero('0.01')).toBe(false);
	});
});
