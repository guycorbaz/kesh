// Story 37-4 — tests Vitest pour IncomeStatementView.svelte (absents jusque-là) :
// produits, charges, résultat net, et le solde en devise d'un compte en devise ;
// mono-devise, rien de visible ne change (AC-6).

import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	// Story 47-4 — le repli, ses variables `{ $x }` remplacées (mention « Solde de … »).
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k) => String(args[k] ?? '')) : fallback,
}));

// Story 74-4a (AC-11) — un utilisateur connecté : la bulle « i » se rend ; sa lecture est simulée.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Consultation' } },
}));
const api = vi.hoisted(() => ({ getAccountSummary: vi.fn() }));
vi.mock('./reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('./reports.api')>();
	return { ...orig, getAccountSummary: api.getAccountSummary };
});

import IncomeStatementView from './IncomeStatementView.svelte';
import type { AccountBalance, IncomeStatementDto } from './reports.types';

function compte(over: Partial<AccountBalance> = {}): AccountBalance {
	return {
		accountId: 1,
		accountNumber: '3000',
		accountName: 'Ventes',
		accountType: 'Revenue',
		active: true,
		balance: '1000.00',
		role: null,
		...over,
	};
}

function makeDto(over: Partial<IncomeStatementDto> = {}): IncomeStatementDto {
	return {
		period: { fiscalYearId: 1, startDate: '2026-01-01', endDate: '2026-12-31' },
		revenues: [compte()],
		expenses: [
			compte({
				accountId: 2,
				accountNumber: '4000',
				accountName: 'Charges',
				accountType: 'Expense',
				balance: '400.00',
			}),
		],
		totalRevenues: '1000.00',
		totalExpenses: '400.00',
		netResult: '600.00',
		...over,
	};
}

describe('IncomeStatementView', () => {
	it('affiche produits, charges, totaux et résultat net', () => {
		const { container } = render(IncomeStatementView, { dto: makeDto() });
		const text = container.textContent ?? '';
		expect(text).toContain('Ventes');
		expect(text).toContain('Charges');
		expect(text).toContain('1’000.00');
		expect(text).toContain('600.00');
	});

	it('affiche le message vide sans compte', () => {
		const { getByRole } = render(IncomeStatementView, {
			dto: makeDto({ revenues: [], expenses: [] }),
		});
		expect(getByRole('status').textContent).toContain('Aucune écriture');
	});

	it('Story 37-4 — un compte en devise porte « USD 9.00 » à côté du nom, même à CHF 0', () => {
		const usd = compte({
			accountId: 3,
			accountNumber: '3200',
			accountName: 'Ventes USD',
			balance: '0.00',
			currency: 'USD',
			balanceCurrency: '9.0000',
		});
		const { getByTestId, queryByTestId, container } = render(IncomeStatementView, {
			dto: makeDto({ revenues: [compte(), usd] }),
		});
		expect(getByTestId('account-fx-3200').textContent).toBe('USD 9.00');
		expect(queryByTestId('account-fx-3000')).toBeNull();
		// Les totaux restent en devise principale.
		expect(container.querySelector('tfoot')?.textContent).not.toContain('USD');
	});

	it('mono-devise : rien de visible ne change (aucune mention en devise)', () => {
		const { container } = render(IncomeStatementView, { dto: makeDto() });
		expect(container.innerHTML).not.toContain('account-fx-');
		expect(container.textContent).not.toContain('USD');
	});
});

// Story 55-2 (AC-2) — le compte de résultat à plat : le numéro de chaque produit et de chaque charge ouvre
// son grand livre sur la période du rapport. Rouge sans le correctif (aucun lien à plat).
describe('IncomeStatementView — Story 55-2, liens de compte à plat', () => {
	it('produits et charges : le numéro est un lien vers le grand livre, période du rapport', async () => {
		const { LINK_CLASS } = await import('$lib/shared/navigation/link-class');
		const { getByRole } = render(IncomeStatementView, { dto: makeDto() });
		const produit = getByRole('link', { name: '3000' });
		expect(produit.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=1&from=2026-01-01&to=2026-12-31');
		expect(produit.getAttribute('title')).toBe('Voir le détail dans le grand livre');
		expect(produit.getAttribute('class')).toBe(LINK_CLASS);
		const charge = getByRole('link', { name: '4000' });
		expect(charge.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=2&from=2026-01-01&to=2026-12-31');
	});
});

describe('IncomeStatementView — Story 47-4, mention « Solde de … » sous un compte miroir', () => {
	it('charges : « Solde de 6950.1 … » sous 6900.1 ; produits sans mention', () => {
		const miroir = compte({
			accountId: 9,
			accountNumber: '6900.1',
			accountName: 'Pertes de change',
			accountType: 'Expense',
			balance: '250.00',
			mirrorOf: [
				{ accountId: 8, accountNumber: '6950.1', accountName: 'Résultat de change', balance: '-250.00' },
			],
		});
		const dto = makeDto();
		const { getByTestId, queryByTestId } = render(IncomeStatementView, {
			dto: { ...dto, expenses: [...dto.expenses, miroir] },
		});
		const note = getByTestId('mirror-of-6900.1');
		expect(note.textContent).toBe('Solde de 6950.1 Résultat de change');
		expect(note.closest('tr')?.getAttribute('data-testid')).toBe('report-row-6900.1');
		expect(note.closest('a')).toBeNull();
		expect(queryByTestId('mirror-of-3000')).toBeNull();
		expect(queryByTestId('mirror-of-4000')).toBeNull();
		expect(getByTestId('report-row-3000')).toBeTruthy();
		expect(getByTestId('report-row-4000')).toBeTruthy();
	});

	it('produits : plusieurs sources, « Soldes de … »', () => {
		const miroir = compte({
			accountId: 7,
			accountNumber: '3900.1',
			accountName: 'Produits divers',
			balance: '30.00',
			mirrorOf: [
				{ accountId: 5, accountNumber: '4900', accountName: 'Escomptes', balance: '-10.00' },
				{ accountId: 6, accountNumber: '4901', accountName: 'Rabais', balance: '-20.00' },
			],
		});
		const { getByTestId } = render(IncomeStatementView, {
			dto: makeDto({ revenues: [compte(), miroir] }),
		});
		expect(getByTestId('mirror-of-3900.1').textContent).toBe('Soldes de 4900 Escomptes, 4901 Rabais');
	});

	it('sans miroir : aucune mention', () => {
		const { container } = render(IncomeStatementView, { dto: makeDto() });
		expect(container.querySelector('[data-testid^="mirror-of-"]')).toBeNull();
	});
});

describe('IncomeStatementView — bulle « i » (74-4a, AC-11)', () => {
	it('le compte porte sa « i » : survol = nom de la ligne, date = fin de la période', async () => {
		api.getAccountSummary.mockReset();
		api.getAccountSummary.mockRejectedValue(new Error('hors sujet'));
		const { getByTestId } = render(IncomeStatementView, { dto: makeDto() });
		const btn = getByTestId('account-info-3000');
		expect(btn.getAttribute('title')).toBe('Ventes');
		expect(btn.getAttribute('aria-label')).toBe('Informations sur le compte 3000');
		btn.click();
		await new Promise((r) => setTimeout(r, 0));
		// Mutation : date = début de la période → rouge.
		expect(api.getAccountSummary).toHaveBeenLastCalledWith(1, '2026-12-31');
	});
});
