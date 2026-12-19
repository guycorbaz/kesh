// Story 19-6a — tests Vitest pour ProjectExpensesView.svelte.
// Couvre le rendu des sections + le drill-down expandable (code-review Pass 1).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
// Story 56-5 (AC-10, Q1) — l'icône « Grand livre » en mode cumulé résout l'exercice courant.
// Par défaut, aucun exercice : en mode cumulé, l'icône ne se rend pas.
const fy = vi.hoisted(() => ({ list: vi.fn(async () => [] as unknown[]) }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: fy.list }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Admin' } },
}));
vi.mock('$lib/shared/utils/local-date', async (orig) => ({
	...(await orig<typeof import('$lib/shared/utils/local-date')>()),
	todayInZurich: () => '2026-05-10',
}));

import ProjectExpensesView from './ProjectExpensesView.svelte';
import { LINK_CLASS } from '$lib/shared/navigation/link-class';
import type { ProjectExpensesDto } from './reports.types';

function makeReport(): ProjectExpensesDto {
	return {
		reportType: 'project-expenses',
		project: { id: 1, code: 'RENOV', name: 'Rénovation' },
		mode: 'fiscal_year',
		periodLabel: 'Exercice 2026',
		grandTotal: '340.00',
		sections: [
			{
				project: { id: 1, code: 'RENOV', name: 'Rénovation' },
				isRoot: true,
				subtotal: '140.00',
				rows: [
					{
						accountId: 10,
						accountNumber: '4000',
						accountName: 'Charges',
						amount: '140.00',
						entries: [
							{
								entryId: 5,
								entryNumber: 42,
								entryDate: '2026-03-01',
								description: 'Matériaux chantier',
								amount: '140.00',
							},
						],
					},
				],
			},
			{
				project: { id: 2, code: 'RENOV-CHALET', name: 'Chalet' },
				isRoot: false,
				subtotal: '200.00',
				rows: [
					{
						accountId: 10,
						accountNumber: '4000',
						accountName: 'Charges',
						amount: '200.00',
						entries: [],
					},
				],
			},
		],
	};
}

describe('ProjectExpensesView', () => {
	it('rend les sections (racine + sous-projet), sous-totaux et total', async () => {
		const { findByTestId, getByTestId } = render(ProjectExpensesView, { report: makeReport() });
		await findByTestId('project-expenses-view');
		await findByTestId('project-expenses-section-1');
		await findByTestId('project-expenses-section-2');
		expect(getByTestId('project-expenses-grand-total').textContent?.trim()).toBe('340.00');
	});

	it("déplie une ligne de compte pour montrer les écritures (drill-down)", async () => {
		const { findByTestId, queryByTestId } = render(ProjectExpensesView, { report: makeReport() });
		// Avant clic : l'écriture n'est pas affichée.
		expect(queryByTestId('project-expenses-entry-5')).toBeNull();
		// Clic sur la ligne de compte de la section racine.
		const row = await findByTestId('project-expenses-row-1-10');
		await fireEvent.click(row);
		// Après clic : l'écriture contributrice apparaît.
		await findByTestId('project-expenses-entry-5');
	});

	it('affiche l’état vide quand aucune section', async () => {
		const empty = { ...makeReport(), sections: [], grandTotal: '0.00' };
		const { findByTestId } = render(ProjectExpensesView, { report: empty });
		await findByTestId('project-expenses-empty');
	});
});

// Story 56-5 (AC-2, BE3) — « #n » ouvre l'écriture, souligné ; la date et le libellé restent du texte.
describe('ProjectExpensesView — « #n » ouvre l’écriture (56-5, BE3)', () => {
	it('seul « #42 » est lié, vers `/journal-entries/5`, classe `LINK_CLASS` soulignée', async () => {
		const { findByTestId, getByTestId } = render(ProjectExpensesView, { report: makeReport() });
		await fireEvent.click(await findByTestId('project-expenses-row-1-10'));
		const a = getByTestId('project-expenses-entry-link-5');
		// Mutation : le numéro resté en texte → rouge.
		expect(a.tagName).toBe('A');
		expect(a.getAttribute('href')).toBe('/journal-entries/5');
		expect(a.textContent).toBe('#42');
		const cls = (a.getAttribute('class') ?? '').split(' ');
		for (const c of LINK_CLASS.split(' ')) expect(cls).toContain(c);
		expect(cls).toContain('underline');
		const cell = getByTestId('project-expenses-entry-5');
		expect(cell.textContent).toContain('Matériaux chantier');
		expect(cell.querySelectorAll('a')).toHaveLength(1);
	});
});

// Story 56-5 (AC-10, Q1) — l'icône « Grand livre » à côté du bouton d'une ligne de compte, hors du bouton.
describe('ProjectExpensesView — l’icône « Grand livre » (56-5, Q1)', () => {
	beforeEach(async () => {
		(await import('./link-period')).resetLinkPeriodCache();
		fy.list.mockClear();
	});

	it('période passée : le grand livre du compte sur la période, hors du bouton ; `testId` unique par sous-projet', async () => {
		const { getByTestId } = render(ProjectExpensesView, {
			report: makeReport(),
			period: { from: '2026-01-01', to: '2026-06-30' },
		});
		const a = getByTestId('project-expenses-ledger-1-10');
		expect(a.tagName).toBe('A');
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=10&from=2026-01-01&to=2026-06-30');
		// Mutation : l'icône dans le bouton (un lien dans un bouton) → rouge.
		expect(getByTestId('project-expenses-row-1-10').contains(a)).toBe(false);
		// Le même compte sous le sous-projet 2 : un autre `testId`.
		expect(getByTestId('project-expenses-ledger-2-10').getAttribute('href')).toBe(a.getAttribute('href'));
	});

	it('mode cumulé (`period` nul) : l’exercice courant (`{ today }`)', async () => {
		fy.list.mockResolvedValue([
			{ id: 2, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31' },
			{ id: 1, name: '2025', startDate: '2025-01-01', endDate: '2025-12-31' },
		]);
		const { findByTestId } = render(ProjectExpensesView, { report: makeReport(), period: null });
		const a = await findByTestId('project-expenses-ledger-1-10');
		await vi.waitFor(() => expect(a.tagName).toBe('A'));
		expect((await findByTestId('project-expenses-ledger-1-10')).getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=10&from=2026-01-01&to=2026-12-31',
		);
	});
});
