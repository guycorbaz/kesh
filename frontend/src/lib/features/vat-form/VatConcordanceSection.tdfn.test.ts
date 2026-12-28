// Story 86-5b (AC-25, M19) — l'impôt calculé d'une période en méthode simple, sous le tableau de
// la concordance ; aucune ligne en méthode effective.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import { concordance } from './vat-concordance.test-helper';

const m = vi.hoisted(() => ({ getVatConcordance: vi.fn(), fetchAccounts: vi.fn() }));
vi.mock('./vat-concordance.api', () => ({ getVatConcordance: m.getVatConcordance }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: m.fetchAccounts }));
const auth = vi.hoisted(() => ({ authState: { currentUser: { role: 'Comptable' } as { role: string } | null } }));
vi.mock('$lib/app/stores/auth.svelte', () => auth);

import VatConcordanceSection from './VatConcordanceSection.svelte';

beforeEach(() => {
	m.getVatConcordance.mockReset();
	m.fetchAccounts.mockReset();
	m.fetchAccounts.mockResolvedValue([]);
});

describe('VatConcordanceSection — impôt calculé (Story 86-5b)', () => {
	it('TDFN : la ligne de l’impôt calculé, montant formaté (chaîne du serveur)', async () => {
		m.getVatConcordance.mockResolvedValue(
			concordance({
				method: 'net_tax_rate',
				computedTotals: { taxDue: '113.5124', inputTax: '-10.00' },
				form: { taxDue: '0.00', inputTax: '0.00' },
				discrepancies: [],
				status: 'concordant',
			}),
		);
		render(VatConcordanceSection, { year: 2025, period: 1 });
		const p = await screen.findByTestId('vat-form-concordance-computed-tax');
		expect(p.textContent).toContain('Impôt calculé par le formulaire : 113.51');
		expect(p.textContent).toContain('qu’à l’écriture du décompte');
	});

	it('passe P3 (M1) — TDFN avec une correction 415 : le 479 vaut −10, la ligne des comptes d’impôt préalable 0 au formulaire, sous leur nom, jamais celui du 479', async () => {
		m.getVatConcordance.mockResolvedValue(
			concordance({
				method: 'net_tax_rate',
				computedTotals: { taxDue: '120.00', inputTax: '-10.00' },
				form: { taxDue: '0.00', inputTax: '0.00' },
				ledger: { ...concordance().ledger, inputTax: '5.00' },
				difference: { taxDue: '0.00', inputTax: '-5.00' },
				designatedAccountMismatches: [
					{ side: 'taxDue', designatedAccountId: 1, roleAccountId: null },
					{ side: 'inputTax', designatedAccountId: 2, roleAccountId: null },
				],
			}),
		);
		render(VatConcordanceSection, { year: 2025, period: 1 });
		const ligne = await screen.findByTestId('vat-concordance-row-inputTax');
		expect(ligne.textContent).toContain('Solde des comptes d’impôt préalable (n’entre pas au décompte)');
		expect(ligne.textContent).not.toContain('crédit d’impôt');
		expect(ligne.querySelectorAll('td')[0].textContent).toBe('0.00');
		expect(ligne.querySelectorAll('td')[1].textContent).toBe('5.00');
		expect(screen.getByTestId('vat-concordance-table').textContent).toContain('Effet sur les comptes d’impôt préalable');
		expect(screen.getByTestId('vat-concordance-table').textContent).not.toContain('crédit d’impôt');
		// Passe P4 (M1) : l'avis de la TVA due reste, au texte de la méthode simple (une diminution d'une
		// vente à TVA séparée y écrit encore) ; celui de l'impôt préalable est masqué (aucun geste n'y écrit).
		const avis = await screen.findByTestId('vat-concordance-designated-taxDue');
		expect(avis.textContent).toContain('l’avoir ou le solde d’une vente à TVA séparée');
		expect(avis.textContent).not.toContain('la TVA des factures y est passée');
		expect(screen.queryByTestId('vat-concordance-designated-inputTax')).toBeNull();
	});

	it('passe P3 (M1) — TDFN, comptes d’impôt préalable à zéro : la ligne ne s’affiche pas', async () => {
		m.getVatConcordance.mockResolvedValue(
			concordance({
				method: 'net_tax_rate',
				computedTotals: { taxDue: '120.00', inputTax: '-10.00' },
				form: { taxDue: '0.00', inputTax: '0.00' },
				ledger: { ...concordance().ledger, inputTax: '0.00' },
				difference: { taxDue: '0.00', inputTax: '0.00' },
				discrepancies: [],
			}),
		);
		render(VatConcordanceSection, { year: 2025, period: 1 });
		await screen.findByTestId('vat-concordance-row-taxDue');
		expect(screen.queryByTestId('vat-concordance-row-inputTax')).toBeNull();
	});

	it('passe P2 (M1) — effective : libellés et avis d’avant', async () => {
		m.getVatConcordance.mockResolvedValue(
			concordance({
				method: 'effective',
				designatedAccountMismatches: [
					{ side: 'taxDue', designatedAccountId: 1, roleAccountId: null },
					{ side: 'inputTax', designatedAccountId: 2, roleAccountId: null },
				],
			}),
		);
		render(VatConcordanceSection, { year: 2025, period: 2 });
		expect((await screen.findByTestId('vat-concordance-row-inputTax')).textContent).toContain('Impôt préalable');
		expect(screen.getByTestId('vat-concordance-designated-inputTax')).toBeTruthy();
		// Passe P4 : en méthode effective, l'avis de la TVA due garde son texte d'avant.
		const avis = screen.getByTestId('vat-concordance-designated-taxDue').textContent ?? '';
		expect(avis).toContain('la TVA des factures y est passée hors de la concordance');
		expect(avis).not.toContain('vente à TVA séparée');
	});

	it('effective : aucune ligne', async () => {
		m.getVatConcordance.mockResolvedValue(concordance({ method: 'effective' }));
		render(VatConcordanceSection, { year: 2025, period: 2 });
		await screen.findByTestId('vat-concordance-status');
		expect(screen.queryByTestId('vat-form-concordance-computed-tax')).toBeNull();
	});
});
