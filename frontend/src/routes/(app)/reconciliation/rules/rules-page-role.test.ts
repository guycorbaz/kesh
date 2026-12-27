/**
 * Story 108-3 (#2111) : au rôle Consultation, la page des règles d'affectation ne montre ni *Nouvelle règle*
 * ni, sur aucune ligne, *Modifier*, *Désactiver* ou *Réactiver*, *Archiver* ; la colonne *Actions* disparaît.
 * Admin et Comptable gardent tout.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. `authState` est modifiable par test (`vi.hoisted`).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, waitFor } from '@testing-library/svelte';
import type { ReconciliationRule } from '$lib/features/reconciliation/rules/rules.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({ i18nMsg: (_k: string, fallback: string) => fallback }));
const auth = vi.hoisted(() => ({
	currentUser: { role: 'Admin', username: 'a', userId: '1' } as { role: string; username: string; userId: string },
}));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

const listRulesMock = vi.fn();
vi.mock('$lib/features/reconciliation/rules/rules.api', () => ({
	listRules: (...a: unknown[]) => listRulesMock(...a),
	createRule: vi.fn(),
	updateRule: vi.fn(),
	deleteRule: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: async () => [] }));
// Le rôle est connecté : l'`AccountLink` de la contrepartie lit les exercices (link-period.ts).
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(),
}));

import Page from './+page.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';

const regle = (id: number, label: string, active: boolean): ReconciliationRule =>
	({
		id,
		label,
		matchType: 'counterparty_contains',
		matchValue: 'GERANCE',
		counterpartyAccountId: 10,
		priority: 100,
		active,
		defaultProjectId: null,
		providerType: null,
		counterpartyEmail: null,
		direction: null,
		appliedCount: 0,
		lastAppliedAt: null,
		version: 1,
		createdAt: '2026-10-08T00:00:00',
		updatedAt: '2026-10-08T00:00:00',
	}) as ReconciliationRule;

const nombre = (id: string) => document.querySelectorAll(`[data-testid="${id}"]`).length;
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;

async function rendre(role: string) {
	auth.currentUser = { role, username: 'u', userId: '1' };
	render(Page);
	await waitFor(() => expect(nombre('rule-row-1')).toBe(1));
}

beforeEach(() => {
	vi.clearAllMocks();
	resetLinkPeriodCache();
	vi.mocked(listFiscalYears).mockResolvedValue([]);
	listRulesMock.mockResolvedValue({
		items: [regle(1, 'Loyer actif', true), regle(2, 'Ancienne règle', false)],
		total: 2,
	});
});
afterEach(() => cleanup());

describe('règles d’affectation — rôles (108-3, #2111)', () => {
	for (const role of ['Admin', 'Comptable']) {
		it(`${role} : Nouvelle règle, et par ligne Modifier, Désactiver/Réactiver, Archiver (règle active seule) (M1, M2, M13, M14, M15)`, async () => {
			await rendre(role);
			expect(nombre('rules-create-button')).toBe(1);
			expect(nombre('edit-button-1') + nombre('edit-button-2')).toBe(2);
			expect(nombre('toggle-active-button-1') + nombre('toggle-active-button-2')).toBe(2);
			expect(nombre('delete-button-1')).toBe(1);
			expect(nombre('delete-button-2')).toBe(0);
		});
	}

	it('Consultation : lignes lisibles, aucun des quatre contrôles (M1, M2, M13, M15)', async () => {
		await rendre('Consultation');
		expect(nom('Loyer actif')).toBe(true);
		expect(nom('Ancienne règle')).toBe(true);
		for (const t of [
			'rules-create-button',
			'edit-button-1',
			'edit-button-2',
			'toggle-active-button-1',
			'toggle-active-button-2',
			'delete-button-1',
		])
			expect(nombre(t), t).toBe(0);
	});

	it('colonnes : 7 au Consultation, 8 aux autres, en-têtes = cellules (M3)', async () => {
		for (const [role, n] of [
			['Consultation', 7],
			['Comptable', 8],
			['Admin', 8],
		] as const) {
			await rendre(role);
			expect(document.querySelectorAll('thead th').length, role).toBe(n);
			for (const tr of document.querySelectorAll('tbody tr')) expect(tr.querySelectorAll('td').length, role).toBe(n);
			cleanup();
		}
	});
});
