// Story 87-4 (T-32) — chaque valeur des énumérations de l'échéancier a son libellé ; une valeur
// inconnue est rendue brute. Les statuts de paiement ne sont pas ici (Epic 104).

import { describe, expect, it, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import {
	vatCorrectionStatusLabel,
	vatDeadlineStatusLabel,
	vatDeadlineStatusTone,
	vatInstalmentExpectedLabel,
	vatInstalmentShareLabel,
	vatTurnoverBasisLabel,
} from './vat-calendar-labels';

const STATUTS = ['not_registered', 'filed', 'reopened', 'overdue', 'draft', 'to_file', 'upcoming'];

describe('libellés de l’échéancier', () => {
	it('les sept statuts d’échéance ont un libellé distinct', () => {
		const l = STATUTS.map(vatDeadlineStatusLabel);
		expect(new Set(l).size).toBe(7);
		for (let i = 0; i < 7; i++) expect(l[i]).not.toBe(STATUTS[i]);
		expect(vatDeadlineStatusTone('overdue')).toBe('danger');
		expect(vatDeadlineStatusTone('inconnu')).toBe('neutral');
	});

	it('une valeur inconnue est rendue brute', () => {
		const w = vi.spyOn(console, 'warn').mockImplementation(() => {});
		expect(vatDeadlineStatusLabel('autre')).toBe('autre');
		expect(vatCorrectionStatusLabel('autre')).toBe('autre');
		expect(vatTurnoverBasisLabel('autre')).toBe('autre');
		expect(vatInstalmentShareLabel('0.33')).toBe('0.33');
		w.mockRestore();
	});

	it('statuts de délai, bases, parts et statut attendu', () => {
		expect(vatCorrectionStatusLabel('open')).toBe('Ouvert');
		expect(vatCorrectionStatusLabel('finalized')).toBe('Finalisé');
		expect(vatCorrectionStatusLabel('deadline_passed')).toBe('Délai passé');
		expect(vatTurnoverBasisLabel('vat_codes')).toBe('d’après les ventes codées');
		expect(vatTurnoverBasisLabel('revenue_accounts')).toBe('d’après les comptes de produits');
		expect(vatInstalmentShareLabel('0.25')).toBe('un quart de l’impôt attendu');
		expect(vatInstalmentShareLabel('0.50')).toBe('la moitié de l’impôt attendu');
		expect(vatInstalmentExpectedLabel()).toBe('Attendu');
	});

	it('les statuts de paiement ne sont pas définis ici', () => {
		const src = readFileSync(resolve(__dirname, 'vat-calendar-labels.ts'), 'utf8');
		expect(src).not.toMatch(/'nothing_due'|payment-status/);
	});
});
