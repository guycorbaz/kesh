// Story 84-3b (AC-3) — la vue d'ensemble de l'année : statut de chaque période (texte et repère),
// date du dépôt, révision, « brouillon en cours », motif d'indisponibilité, période choisie marquée,
// lien vers l'adresse de la période ; toutes les périodicités ; statut inconnu brut ; année vide.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';

const m = vi.hoisted(() => ({ goto: vi.fn() }));

vi.mock('$app/navigation', () => ({ goto: m.goto }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import VatFilingYearOverview from './VatFilingYearOverview.svelte';
import { annee, periodeDeDepot } from './vat-returns.test-helper';
import type { VatReturnsOfYear } from './vat-returns.types';

beforeEach(() => m.goto.mockReset());

const statut = (n: number) => screen.getByTestId(`vat-returns-overview-status-${n}`).textContent?.trim();

describe('VatFilingYearOverview', () => {
	it('année trimestrielle : T1 déposé, T2 brouillon, T3 et T4 sans rien', () => {
		const data = annee(2025, 'quarterly', {
			1: { status: 'filed', currentReturnId: 3, revision: 1, filedAt: '2025-04-12T10:00:00' },
			2: { status: 'draft', draftId: 4 },
		});
		render(VatFilingYearOverview, { data, period: 2 });
		expect(screen.getByTestId('vat-returns-overview-row-1').textContent).toContain('Trimestre 1 de 2025');
		expect(statut(1)).toBe('Déposée');
		expect(screen.getByTestId('vat-returns-overview-row-1').textContent).toContain('12.04.2025');
		expect(statut(2)).toBe('Brouillon');
		expect(statut(3)).toBe('Non déposée');
		expect(statut(4)).toBe('Non déposée');
		// Repère visuel ET texte.
		expect(screen.getByTestId('vat-returns-overview-status-1').querySelector('[aria-hidden="true"]')).not.toBeNull();
		// La période choisie est marquée ; les autres non.
		expect(screen.getByTestId('vat-returns-overview-link-2').getAttribute('aria-current')).toBe('true');
		expect(screen.getByTestId('vat-returns-overview-link-1').getAttribute('aria-current')).toBeNull();
		// Aucune révision affichée à 1.
		expect(screen.queryByTestId('vat-returns-overview-revision-1')).toBeNull();
	});

	it.each([
		['monthly', 12, 'Mois 12 de 2025'],
		['half_yearly', 2, 'Semestre 2 de 2025'],
		['yearly', 1, 'Année 2025'],
	] as const)('périodicité %s : %i lignes', (periodicity, n, dernier) => {
		render(VatFilingYearOverview, { data: annee(2025, periodicity), period: null });
		const lignes = screen.getAllByTestId(/^vat-returns-overview-row-/);
		expect(lignes).toHaveLength(n);
		expect(lignes[n - 1].textContent).toContain(dernier);
	});

	it('période rouverte avec un brouillon : « Rouverte », version 2, « brouillon en cours »', () => {
		const data = annee(2025, 'quarterly', {
			3: { status: 'reopened', currentReturnId: 5, revision: 2, filedAt: '2025-10-05T10:00:00', draftId: 9 },
		});
		render(VatFilingYearOverview, { data, period: 3 });
		expect(statut(3)).toBe('Rouverte');
		expect(screen.getByTestId('vat-returns-overview-revision-3').textContent).toContain('version 2');
		expect(screen.getByTestId('vat-returns-overview-draft-3').textContent).toContain('brouillon en cours');
	});

	it('statut inconnu : affiché brut ; période indisponible : son motif', () => {
		const data: VatReturnsOfYear = {
			...annee(2025),
			periods: [
				periodeDeDepot(1, { status: 'archived' }),
				periodeDeDepot(2, {}, { available: false, unavailableReason: 'method_not_served' }),
			],
		};
		render(VatFilingYearOverview, { data, period: null });
		expect(statut(1)).toBe('archived');
		expect(screen.getByTestId('vat-returns-overview-unavailable-2').textContent).toContain('Méthode de décompte');
	});

	it('clic sur une ligne : l’adresse de la période, entrée d’historique poussée', async () => {
		render(VatFilingYearOverview, { data: annee(2025), period: 1 });
		const lien = screen.getByTestId('vat-returns-overview-link-3');
		expect(lien.getAttribute('href')).toBe('?year=2025&period=3');
		await fireEvent.click(lien);
		expect(m.goto).toHaveBeenCalledWith('?year=2025&period=3', { keepFocus: true, noScroll: true });
		expect(m.goto.mock.calls[0][1]).not.toHaveProperty('replaceState', true);
	});

	it('année sans période : phrase', () => {
		render(VatFilingYearOverview, { data: { ...annee(2025), periods: [] }, period: null });
		expect(screen.getByTestId('vat-returns-overview-empty').textContent).toContain('Aucune période');
	});
});
