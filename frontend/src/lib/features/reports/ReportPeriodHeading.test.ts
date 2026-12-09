/**
 * Story 74-5 (#1718) — le rendu de l'en-tête de période : chaque clé d'`enTetePeriode` atteint sa branche du
 * composant, avec ses arguments. `fiscal-year-menu.test.ts` ne fixe que la clé et les arguments ; ce test fixe
 * le texte rendu (repli français, i18n simulé qui substitue les variables).
 *
 * ⚠️ Mutation attrapée : la branche `reports-nav-heading-part-named` retirée de `ReportPeriodHeading.svelte`
 * (l'en-tête tombe dans « hors exercice »), ou ses arguments intervertis.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));

import ReportPeriodHeading from './ReportPeriodHeading.svelte';

const FYS = [
	{ id: 2, name: 'Exercice 2025/2026', startDate: '2025-07-01', endDate: '2026-06-30' },
	{ id: 3, name: 'Compta TVA', startDate: '2026-07-01', endDate: '2027-06-30' },
];

afterEach(() => cleanup());

describe('ReportPeriodHeading — partie d’un exercice (Story 74-5, #1718)', () => {
	it('exercice au nom par défaut : les années, sans guillemets', () => {
		const r = render(ReportPeriodHeading, { from: '2026-01-01', to: '2026-03-31', fiscalYears: FYS });
		expect(r.getByTestId('report-period-heading').textContent?.trim()).toBe(
			'Du 01.01.2026 au 31.03.2026 (partie de l’exercice 2025/2026)',
		);
	});

	it('exercice au nom saisi : le nom, entre les guillemets du message (non du code)', () => {
		const r = render(ReportPeriodHeading, { from: '2026-08-01', to: '2026-08-31', fiscalYears: FYS });
		expect(r.getByTestId('report-period-heading').textContent?.trim()).toBe(
			'Du 01.08.2026 au 31.08.2026 (partie de « Compta TVA »)',
		);
	});

	it('Story 74-6 (AC-5) : un nom saisi commençant par « Exercice » ne redouble pas le mot', () => {
		const fys = [{ id: 4, name: 'Exercice CI 2020-2030', startDate: '2020-01-01', endDate: '2030-12-31' }];
		const r = render(ReportPeriodHeading, { from: '2026-08-01', to: '2026-08-31', fiscalYears: fys });
		const texte = r.getByTestId('report-period-heading').textContent?.trim();
		// Mutation : secours « (partie de l’exercice « { $name } ») » rétabli → rouge.
		expect(texte).toBe('Du 01.08.2026 au 31.08.2026 (partie de « Exercice CI 2020-2030 »)');
		expect(texte).not.toMatch(/exercice Exercice|exercice « Exercice/i);
	});

	// Story 94-8 (#1864, D2) — une période sur plusieurs exercices : la liste mêle des années (nom par
	// défaut) et des noms saisis ; le deux-points sépare le mot de la liste.
	it('Story 94-8 : plusieurs exercices — « (sur les exercices : … ) », jamais « exercices Exercice … »', () => {
		const r = render(ReportPeriodHeading, { from: '2026-01-01', to: '2026-12-31', fiscalYears: FYS });
		const texte = r.getByTestId('report-period-heading').textContent?.trim();
		expect(texte).toBe('Du 01.01.2026 au 31.12.2026 (sur les exercices : 2025/2026 et Compta TVA)');
		cleanup();
		const fys = [
			{ id: 4, name: 'Exercice CI 2020-2030', startDate: '2020-01-01', endDate: '2026-06-30' },
			{ id: 5, name: 'Exercice 2026/2027', startDate: '2026-07-01', endDate: '2027-06-30' },
		];
		const r2 = render(ReportPeriodHeading, { from: '2026-01-01', to: '2026-12-31', fiscalYears: fys });
		const texte2 = r2.getByTestId('report-period-heading').textContent?.trim() ?? '';
		// Mutation : secours « (exercices { $fiscalYears }) » rétabli → rouge.
		expect(texte2).toContain('(sur les exercices : ');
		expect(texte2).not.toMatch(/exercices Exercice/i);
	});
});
