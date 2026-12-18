// Story 84-4b (AC-12, AC-13) — l'historique d'une période : lu par `?year=&period=`, une ligne par
// version dans l'ordre servi, nature et statut par les libellés de 84-3b, « fait foi », auteurs par
// le libellé du serveur (vide s'il est nul), réouverture et motif, « remplacée par la version n »,
// lien *Lire*, absent sans version déposée, erreur locale avec *Relire*.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const m = vi.hoisted(() => ({ listVatReturnsOfPeriod: vi.fn() }));

vi.mock('./vat-returns.api', () => ({ listVatReturnsOfPeriod: m.listVatReturnsOfPeriod }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec({})(k, f, a), i18nLocale: () => 'fr-CH' };
});

import VatReturnHistory from './VatReturnHistory.svelte';
import { annee, erreur, resume } from './vat-returns.test-helper';
import type { VatReturnSummary } from './vat-returns.types';

const onOpen = vi.fn();

function servir(returns: VatReturnSummary[]) {
	m.listVatReturnsOfPeriod.mockResolvedValue({ ...annee(2025), returns });
}

function rendre(refreshKey = 0) {
	return render(VatReturnHistory, { year: 2025, period: 2, refreshKey, onOpen });
}

beforeEach(() => {
	m.listVatReturnsOfPeriod.mockReset();
	onOpen.mockReset();
});

const V1 = resume({ id: 8, revision: 1, status: 'superseded', supersededById: 9 });
const V2 = resume({
	id: 9,
	revision: 2,
	kind: 'correction',
	status: 'filed',
	supersedesId: 8,
	filedByLabel: null,
	filedAt: '2025-08-01T10:00:00',
});

describe('VatReturnHistory — AC-12', () => {
	it('lit les versions de la période (année, période)', async () => {
		servir([V1, V2]);
		rendre();
		await waitFor(() => expect(m.listVatReturnsOfPeriod).toHaveBeenCalledWith(2025, 2));
	});

	it('une ligne par version dans l’ordre servi, libellés de 84-3b, « fait foi » sur la version déposée', async () => {
		servir([V1, V2]);
		rendre();
		const lignes = await screen.findAllByTestId('vat-return-history-row');
		expect(lignes.map((l) => l.getAttribute('data-id'))).toEqual(['8', '9']);
		expect(lignes[0].textContent).toContain('Remplacée');
		expect(lignes[0].textContent).toContain('Décompte initial');
		expect(lignes[0].textContent).toContain('remplacée par la version 2');
		expect(lignes[1].textContent).toContain('Déposée');
		expect(lignes[1].textContent).toContain('Décompte rectificatif');
		expect(within(lignes[1]).getByTestId('vat-return-history-authoritative').textContent).toContain('fait foi');
		expect(within(lignes[0]).queryByTestId('vat-return-history-authoritative')).toBeNull();
	});

	it('auteurs par le libellé du serveur ; libellé nul : colonne vide, jamais un identifiant', async () => {
		servir([V1, V2]);
		rendre();
		const lignes = await screen.findAllByTestId('vat-return-history-row');
		expect(within(lignes[0]).getByTestId('vat-return-history-filed-by').textContent?.trim()).toBe('admin');
		expect(within(lignes[1]).getByTestId('vat-return-history-filed-by').textContent?.trim()).toBe('');
		expect(lignes[1].textContent).not.toContain('#1');
	});

	it('réouverture : date, auteur et motif (échappé)', async () => {
		servir([
			resume({
				id: 8,
				status: 'reopened',
				reopenedAt: '2025-07-20T14:05:00',
				reopenedByLabel: 'chef',
				reopenReason: '<b>taux</b> erroné',
			}),
		]);
		rendre();
		const ligne = await screen.findByTestId('vat-return-history-row');
		const r = within(ligne).getByTestId('vat-return-history-reopened');
		expect(r.textContent).toContain('20.07.2025');
		expect(r.textContent).toContain('chef');
		expect(r.textContent).toContain('<b>taux</b> erroné');
		expect(r.querySelector('b')).toBeNull();
	});

	it('Lire ouvre la version', async () => {
		servir([V1, V2]);
		rendre();
		await fireEvent.click(await screen.findByTestId('vat-return-history-open-8'));
		expect(onOpen).toHaveBeenCalledWith(8);
	});

	it('revue P1 (L3) : pas de Lire sur la version courante ni le brouillon, déjà affichés par le panneau', async () => {
		servir([V1, V2]);
		render(VatReturnHistory, { year: 2025, period: 2, refreshKey: 0, onOpen, shownIds: [9] });
		await screen.findAllByTestId('vat-return-history-row');
		expect(screen.getByTestId('vat-return-history-open-8')).toBeTruthy();
		expect(screen.queryByTestId('vat-return-history-open-9')).toBeNull();
	});

	it('pas de colonne de montant (aucun montant confirmé, C-4b-12)', async () => {
		servir([V1, V2]);
		rendre();
		await screen.findAllByTestId('vat-return-history-row');
		expect(screen.getByTestId('vat-return-history').textContent).not.toContain('338.89');
	});

	it('aucune version déposée (brouillon seul) : section absente', async () => {
		servir([resume({ status: 'draft', filedAt: null })]);
		rendre();
		await waitFor(() => expect(m.listVatReturnsOfPeriod).toHaveBeenCalled());
		await new Promise((r) => setTimeout(r, 0));
		expect(screen.queryByTestId('vat-return-history')).toBeNull();
	});

	it('erreur de lecture : message local et Relire, qui relit', async () => {
		m.listVatReturnsOfPeriod.mockRejectedValueOnce(erreur(500, 'INTERNAL_ERROR', undefined, 'Erreur du serveur'));
		rendre();
		expect((await screen.findByTestId('vat-return-history-error')).textContent).toContain('Erreur du serveur');
		servir([V1, V2]);
		await fireEvent.click(screen.getByTestId('vat-return-history-reload'));
		expect(await screen.findAllByTestId('vat-return-history-row')).toHaveLength(2);
	});

	it('relit quand refreshKey change (après un geste)', async () => {
		servir([V1]);
		const r = rendre(0);
		await screen.findAllByTestId('vat-return-history-row');
		servir([V1, V2]);
		await r.rerender({ year: 2025, period: 2, refreshKey: 1, onOpen });
		await waitFor(() => expect(screen.getAllByTestId('vat-return-history-row')).toHaveLength(2));
	});
});
