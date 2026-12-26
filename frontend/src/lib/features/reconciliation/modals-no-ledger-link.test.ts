// Story 56-3 (AC-6, D6) — **filet** : aucune modale de saisie de la réconciliation ne porte de lien vers
// le grand livre. Un lien y fermerait la modale et perdrait la saisie (D6). Rien n'y est ajouté par la
// story : ce test garde que personne ne l'y ajoute, sans preuve du rouge.
//
// Les comptes passés aux modales sont ceux d'un plan réel (charge, produit) : une modale qui rendrait un
// compte par `AccountLink` produirait un `<a href="/reports…">` au moins pour l'un d'eux.

import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import type { Component } from 'svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { ReconciliationProposal } from './reconciliation.types';

vi.mock('./reconciliation.api', async (orig) => {
	const real = await orig<typeof import('./reconciliation.api')>();
	const stubs: Record<string, unknown> = {};
	for (const [k, v] of Object.entries(real)) stubs[k] = typeof v === 'function' ? vi.fn(() => new Promise(() => {})) : v;
	return stubs;
});
vi.mock('./rules/rules.api', () => ({ createRule: vi.fn(), updateRule: vi.fn() }));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	listInvoices: vi.fn(async () => ({ items: [], total: 0, offset: 0, limit: 20 })),
}));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import ManualMatchModal from './ManualMatchModal.svelte';
import TransactionSplitModal from './TransactionSplitModal.svelte';
import GroupSettlementModal from './GroupSettlementModal.svelte';
import LinkSettlementModal from './LinkSettlementModal.svelte';
import RuleFormModal from './rules/RuleFormModal.svelte';

function compte(id: number, number: string, name: string, accountType: AccountResponse['accountType']): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name,
		accountType,
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
		version: 1,
		createdAt: '2026-01-01T00:00:00Z',
		updatedAt: '2026-01-01T00:00:00Z',
	};
}
const accounts = [compte(1, '1020', 'Banque', 'Asset'), compte(2, '6500', 'Frais', 'Expense'), compte(3, '3000', 'Ventes', 'Revenue')];
const proposal: ReconciliationProposal = {
	bankTransactionId: 42,
	transaction: { bookingDate: '2026-05-15', valueDate: '2026-05-16', amount: '-150.00', currency: 'CHF', counterpartyName: 'ACME', details: '' },
	candidates: [],
	notice: null,
	alreadyBooked: null,
};
const base = { open: true, onOpenChange: () => {}, onSuccess: () => {} };

const cas: Array<[string, Component<never>, Record<string, unknown>]> = [
	['ManualMatchModal', ManualMatchModal as unknown as Component<never>, { ...base, bankAccountId: 1, proposal, accounts }],
	['TransactionSplitModal', TransactionSplitModal as unknown as Component<never>, { ...base, bankAccountId: 1, proposal, accounts }],
	[
		'GroupSettlementModal',
		GroupSettlementModal as unknown as Component<never>,
		{ ...base, bankAccountId: 1, proposal, accounts, bankLedgerAccountId: 1, onStale: () => {}, onLateSuccess: () => {} },
	],
	['LinkSettlementModal', LinkSettlementModal as unknown as Component<never>, { ...base, proposal }],
	[
		'RuleFormModal',
		RuleFormModal as unknown as Component<never>,
		{
			rule: {
				id: 1,
				label: 'Loyer',
				matchType: 'counterparty_contains',
				matchValue: 'X',
				counterpartyAccountId: 2,
				priority: 100,
				active: true,
				defaultProjectId: null,
				providerType: null,
				counterpartyEmail: null,
				direction: null,
				appliedCount: 0,
				lastAppliedAt: null,
				version: 1,
				createdAt: '2026-01-01T00:00:00',
				updatedAt: '2026-01-01T00:00:00',
			},
			accounts,
			onSuccess: () => {},
			onCancel: () => {},
		},
	],
];

afterEach(() => cleanup());

describe('modales de saisie de la réconciliation — aucun lien vers le grand livre (Story 56-3, AC-6, filet)', () => {
	for (const [nom, C, props] of cas) {
		it(nom, async () => {
			render(C as never, { props: props as never });
			await new Promise((r) => setTimeout(r, 20));
			expect(document.body.textContent?.length ?? 0, `${nom} est rendue`).toBeGreaterThan(0);
			expect(document.querySelectorAll('a[href^="/reports"]')).toHaveLength(0);
		});
	}
});
