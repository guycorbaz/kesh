// Story 87-1b (AC-1, AC-1 bis, AC-2, AC-3, AC-9, AC-15) — le bloc des comptes différés.
//
// Chaque test nomme la mutation qu'il attrape (fiche, « Mutations prescrites »). Le test (d)
// (bloc absent sans année en reçu) et le (g) (bouton jamais désactivé) vivent dans
// `VatSettingsScreen.test.ts` : la condition d'affichage et le bouton sont à l'écran.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import type { DeferredAccountsState } from './vat-settings.types';

const { accounts } = vi.hoisted(() => ({ accounts: { fetchAccounts: vi.fn() } }));
vi.mock('$lib/features/accounts/accounts.api', () => accounts);
vi.mock('$lib/features/reports/link-period', () => ({
	resolveLinkPeriod: vi.fn(async () => ({ from: '2031-01-01', to: '2031-12-31' })),
}));

import VatDeferredAccounts from './VatDeferredAccounts.svelte';

function compte(id: number, number: string, name: string) {
	return { id, number, name, companyId: 1, accountType: 'Liability', parentId: null, active: true, role: null, postable: true, letterable: false };
}

const ok: DeferredAccountsState = {
	payable: { status: 'ok', accountIds: [11] },
	recoverable: { status: 'ok', accountIds: [12] },
};

beforeEach(() => {
	accounts.fetchAccounts.mockReset();
	accounts.fetchAccounts.mockResolvedValue([
		compte(11, '2201', 'TVA due différée'),
		compte(12, '1171', 'Impôt préalable différé'),
		compte(13, '2202', 'TVA due différée bis'),
	]);
});

describe('VatDeferredAccounts', () => {
	it('(a) un compte par rôle : deux lignes, chacune avec son lien vers le grand livre', async () => {
		render(VatDeferredAccounts, { deferred: ok });
		await waitFor(() => expect(screen.getByTestId('vat-deferred-accounts-payable-account').tagName).toBe('A'));
		expect(screen.getByTestId('vat-deferred-accounts-payable-account').textContent).toBe('2201');
		expect(screen.getByTestId('vat-deferred-accounts-payable').textContent).toContain('TVA due sur créances ouvertes');
		expect(screen.getByTestId('vat-deferred-accounts-payable').textContent).toContain('TVA due différée');
		await waitFor(() =>
			expect(screen.getByTestId('vat-deferred-accounts-recoverable-account').tagName).toBe('A'),
		);
		expect(accounts.fetchAccounts).toHaveBeenCalledWith(true);
		expect(screen.queryByRole('status')).toBeNull();
	});

	it('(b) aucun compte d’un rôle : avertissement (code en `data-code`, jamais dans le texte : charte ME6) et plan comptable, l’autre rôle intact (mutation 5)', async () => {
		render(VatDeferredAccounts, {
			deferred: { payable: { status: 'missing', accountIds: [] }, recoverable: { status: 'ok', accountIds: [12] } },
		});
		const ligne = screen.getByTestId('vat-deferred-accounts-payable');
		expect(ligne.dataset.status).toBe('missing');
		expect(ligne.querySelector('[role="status"]')?.getAttribute('data-code')).toBe('VAT_DEFERRED_ACCOUNT_MISSING');
		expect(ligne.textContent).toContain('Aucun compte actif');
		expect(ligne.textContent).not.toContain('VAT_DEFERRED');
		expect(screen.getByTestId('vat-deferred-accounts-chart-link').getAttribute('href')).toBe('/accounts');
		// L'autre rôle reste au vert.
		expect(screen.getByTestId('vat-deferred-accounts-recoverable').dataset.status).toBe('ok');
		expect(screen.getByTestId('vat-deferred-accounts-recoverable').textContent).not.toContain('VAT_DEFERRED');
	});

	it('(b bis) les deux rôles avertissent indépendamment', () => {
		render(VatDeferredAccounts, {
			deferred: {
				payable: { status: 'missing', accountIds: [] },
				recoverable: { status: 'ambiguous', accountIds: [12, 13] },
			},
		});
		const code = (cle: string) =>
			screen.getByTestId(`vat-deferred-accounts-${cle}`).querySelector('[role="status"]')?.getAttribute('data-code');
		expect(code('payable')).toBe('VAT_DEFERRED_ACCOUNT_MISSING');
		expect(code('recoverable')).toBe('VAT_DEFERRED_ACCOUNT_AMBIGUOUS');
	});

	it('(c) plusieurs comptes : « plusieurs », la liste des deux, le code en `data-code` (mutation 4)', async () => {
		render(VatDeferredAccounts, {
			deferred: { payable: { status: 'ambiguous', accountIds: [11, 13] }, recoverable: { status: 'ok', accountIds: [12] } },
		});
		const ligne = screen.getByTestId('vat-deferred-accounts-payable');
		expect(ligne.dataset.status).toBe('ambiguous');
		expect(ligne.querySelector('[role="status"]')?.getAttribute('data-code')).toBe('VAT_DEFERRED_ACCOUNT_AMBIGUOUS');
		expect(ligne.textContent).not.toContain('VAT_DEFERRED');
		expect(ligne.textContent).toContain('Plusieurs comptes');
		const liste = screen.getByTestId('vat-deferred-accounts-payable-list');
		await waitFor(() => expect(liste.textContent).toContain('2202'));
		expect(liste.textContent).toContain('2201');
		expect(liste.querySelectorAll('li')).toHaveLength(2);
	});

	it('(e) variante compacte : un compte retenu se tait, l’avertissement s’affiche', () => {
		render(VatDeferredAccounts, {
			deferred: { payable: { status: 'ok', accountIds: [11] }, recoverable: { status: 'missing', accountIds: [] } },
			compact: true,
		});
		expect(screen.queryByTestId('vat-deferred-accounts-payable')).toBeNull();
		expect(screen.getByTestId('vat-deferred-accounts-recoverable').textContent).toContain('Aucun compte actif');
		expect(screen.getByTestId('vat-deferred-accounts-hint').textContent).toContain('Un compte par rôle suffit');
	});

	it('(f) un nom de compte se rend comme texte, jamais en HTML (mutation 7)', async () => {
		accounts.fetchAccounts.mockResolvedValue([compte(11, '2201', '<b>x</b>'), compte(12, '1171', 'b')]);
		render(VatDeferredAccounts, { deferred: ok });
		const ligne = screen.getByTestId('vat-deferred-accounts-payable');
		await waitFor(() => expect(ligne.textContent).toContain('<b>x</b>'));
		expect(ligne.querySelector('b')).toBeNull();
	});

	it('(h) `deferredAccounts` absent : rien n’est rendu, aucune lecture', () => {
		render(VatDeferredAccounts, { deferred: undefined });
		expect(screen.queryByTestId('vat-deferred-accounts')).toBeNull();
		expect(accounts.fetchAccounts).not.toHaveBeenCalled();
	});

	it('(i) les textes « aucun » et « plusieurs » nomment actif, imputable et en CHF', () => {
		render(VatDeferredAccounts, {
			deferred: {
				payable: { status: 'missing', accountIds: [] },
				recoverable: { status: 'ambiguous', accountIds: [12, 13] },
			},
		});
		expect(screen.getByTestId('vat-deferred-accounts-payable').textContent).toContain('actif, imputable et en CHF');
		expect(screen.getByTestId('vat-deferred-accounts-recoverable').textContent).toContain(
			'actifs, imputables et en CHF',
		);
	});

	it('(j) un identifiant absent de la liste de la société s’affiche « compte n° ? » (AC-15)', async () => {
		render(VatDeferredAccounts, {
			deferred: { payable: { status: 'ok', accountIds: [999] }, recoverable: { status: 'ok', accountIds: [12] } },
		});
		await waitFor(() =>
			expect(screen.getByTestId('vat-deferred-accounts-recoverable-account').tagName).toBe('A'),
		);
		const inconnu = screen.getByTestId('vat-deferred-accounts-payable-account');
		expect(inconnu.textContent).toBe('compte n° ?');
		expect(inconnu.tagName).toBe('SPAN');
	});

	it('(j bis) lecture des comptes en échec : « compte n° ? », sans planter', async () => {
		accounts.fetchAccounts.mockRejectedValue(new Error('réseau'));
		render(VatDeferredAccounts, { deferred: ok });
		await waitFor(() => expect(accounts.fetchAccounts).toHaveBeenCalled());
		expect(screen.getByTestId('vat-deferred-accounts-payable-account').textContent).toBe('compte n° ?');
	});

	it('aucun compte nommé : la liste des comptes n’est pas lue', () => {
		render(VatDeferredAccounts, {
			deferred: { payable: { status: 'missing', accountIds: [] }, recoverable: { status: 'missing', accountIds: [] } },
		});
		expect(accounts.fetchAccounts).not.toHaveBeenCalled();
	});

	it('(k) variante compacte : liens en nouvel onglet ; bloc de l’écran : liens ordinaires', async () => {
		const etat: DeferredAccountsState = {
			payable: { status: 'ambiguous', accountIds: [11, 13] },
			recoverable: { status: 'ok', accountIds: [12] },
		};
		const { unmount } = render(VatDeferredAccounts, { deferred: etat, compact: true });
		expect(screen.getByTestId('vat-deferred-accounts-chart-link').getAttribute('target')).toBe('_blank');
		expect(screen.getByTestId('vat-deferred-accounts-chart-link').getAttribute('rel')).toBe('noopener');
		await waitFor(() => expect(screen.getByTestId('vat-deferred-accounts-payable-account-0').tagName).toBe('A'));
		expect(screen.getByTestId('vat-deferred-accounts-payable-account-0').getAttribute('target')).toBe('_blank');
		unmount();

		render(VatDeferredAccounts, { deferred: etat });
		expect(screen.getByTestId('vat-deferred-accounts-chart-link').getAttribute('target')).toBeNull();
		await waitFor(() => expect(screen.getByTestId('vat-deferred-accounts-payable-account-0').tagName).toBe('A'));
		expect(screen.getByTestId('vat-deferred-accounts-payable-account-0').getAttribute('target')).toBeNull();
	});
});
