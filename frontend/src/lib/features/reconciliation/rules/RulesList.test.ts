// Story 15-5b (AC14, choix C14) — tests Vitest de RulesList.svelte.
//
// Le client d'API lève un `ApiError` OBJET SIMPLE (`code`, `status`,
// `message`), pas une instance d'`Error`. Le motif `e instanceof Error ?
// e.message : String(e)` l'affichait « [object Object] » — en particulier le
// refus 400 `ACCOUNT_NOT_POSTABLE` de la réactivation d'une règle dont le
// compte n'est plus imputable (AC8 b).
//
// ⛔ `isApiError` n'est PAS mocké : il exige `code` (string) ET `status`
// (number) ; une erreur simulée sans `status` retomberait sur `String(e)` et le
// test passerait à côté de la branche qu'il couvre.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { ReconciliationRule } from './rules.types';

vi.mock('./rules.api', () => ({
	updateRule: vi.fn(),
	deleteRule: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

// Story 56-3 (AC-4, R9) — la période du lien de contrepartie, résolue par `AccountLink` (cache de la 56-1).
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(),
}));

import RulesList from './RulesList.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';
import { deleteRule, updateRule } from './rules.api';

const NOT_POSTABLE = {
	code: 'ACCOUNT_NOT_POSTABLE',
	status: 400,
	message: "Le compte 6500 n'est pas imputable.",
};

function rule(overrides: Partial<ReconciliationRule> = {}): ReconciliationRule {
	return {
		id: 1,
		label: 'Loyer',
		matchType: 'counterparty_contains',
		matchValue: 'GERANCE',
		counterpartyAccountId: 10,
		priority: 100,
		active: false,
		defaultProjectId: null,
		providerType: null,
		counterpartyEmail: null,
		direction: null,
		appliedCount: 0,
		lastAppliedAt: null,
		version: 3,
		createdAt: '2026-10-08T00:00:00',
		updatedAt: '2026-10-08T00:00:00',
		...overrides,
	};
}

const accounts: AccountResponse[] = [
	{
		id: 10,
		companyId: 1,
		number: '6500',
		name: 'Frais de bureau',
		accountType: 'Expense',
		active: true,
		role: null,
		postable: false,
	} as AccountResponse,
];

describe('RulesList — refus du serveur lisibles (Story 15-5b, AC14)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it("affiche le message d'un ApiError à la réactivation, pas « [object Object] »", async () => {
		vi.mocked(updateRule).mockRejectedValueOnce(NOT_POSTABLE);
		const { getByTestId, findByTestId } = render(RulesList, {
			rules: [rule()],
			accounts,
			onEdit: () => {},
			onRefresh: () => {},
		});
		await fireEvent.click(getByTestId('toggle-active-button-1'));
		const error = await findByTestId('rules-list-error');
		expect(error.textContent).toBe(NOT_POSTABLE.message);
		expect(updateRule).toHaveBeenCalledWith(1, { expectedVersion: 3, active: true });
	});

	it("affiche le message d'un ApiError à l'archivage", async () => {
		vi.stubGlobal('confirm', () => true);
		vi.mocked(deleteRule).mockRejectedValueOnce({
			code: 'RECONCILIATION_RULE_NOT_FOUND',
			status: 404,
			message: 'Règle introuvable.',
		});
		const { getByTestId, findByTestId } = render(RulesList, {
			rules: [rule({ active: true })],
			accounts,
			onEdit: () => {},
			onRefresh: () => {},
		});
		await fireEvent.click(getByTestId('delete-button-1'));
		const error = await findByTestId('rules-list-error');
		expect(error.textContent).toBe('Règle introuvable.');
	});
});

describe('RulesList — la contrepartie ouvre le grand livre (Story 56-3, AC-4)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		resetLinkPeriodCache();
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		// Un seul exercice : `{ today }` le rend, qu'il contienne le jour ou non (le plus récent).
		vi.mocked(listFiscalYears).mockResolvedValue([
			{ id: 1, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31', status: 'Open' } as FiscalYearResponse,
		]);
	});
	afterEach(() => authState.clearSession({ broadcast: false }));

	function monter(r: ReconciliationRule) {
		return render(RulesList, { rules: [r], accounts, onEdit: () => {}, onRefresh: () => {} });
	}

	it('href sur l’exercice en cours, le libellé d’aujourd’hui (mutation : lien absent)', async () => {
		const { getByTestId } = monter(rule({ id: 1 }));
		await waitFor(() => expect(getByTestId('rule-counterparty-link-1').tagName).toBe('A'));
		const a = getByTestId('rule-counterparty-link-1');
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=10&from=2026-01-01&to=2026-12-31');
		expect(a.textContent).toBe('6500 — Frais de bureau');
	});

	it('contrepartie archivée (absente de la liste) : `#id`, lié (D3)', async () => {
		const { getByTestId } = monter(rule({ id: 2, counterpartyAccountId: 99 }));
		await waitFor(() => expect(getByTestId('rule-counterparty-link-2').tagName).toBe('A'));
		const a = getByTestId('rule-counterparty-link-2');
		expect(a.textContent).toBe('#99');
		expect(a.getAttribute('href')).toContain('accountId=99&');
	});
});
