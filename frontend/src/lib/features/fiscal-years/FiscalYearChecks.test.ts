// Story 29-1a (#232, AC5, T-a12) — le panneau « Préparer la clôture ».
//
// i18nMsg rend son repli, variables substituées : les textes vérifiés sont ceux du
// repli français, qui égale le catalogue fr-CH.

import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback
}));

import FiscalYearChecks from './FiscalYearChecks.svelte';
import { closingChecks } from './closing-checks.test-fixtures';

const CODES = [
	'EARLIER_FISCAL_YEAR_OPEN',
	'PENDING_BANK_TRANSACTIONS',
	'BANK_STATEMENT_AT_YEAR_END',
	'DRAFT_INVOICES',
	'IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE',
	'INCONSISTENT_ENTRIES',
	'NEXT_FISCAL_YEAR',
	// Story v017-4b (AC-26) — K8.
	'DRAFT_SUPPLIER_INVOICES',
	// Story 37-5 (AC-9) — K9, en dernier.
	'FOREIGN_ACCOUNTS_NOT_REVALUED'
];

describe('FiscalYearChecks — les trois états', () => {
	it('pendant le chargement : l’état d’attente, aucune ligne, ni « Rien à signaler » (M-a22)', () => {
		render(FiscalYearChecks, { loadState: 'loading', checks: null });
		expect(screen.getByTestId('fiscal-year-checks-loading').textContent).toMatch(
			/Lecture des contrôles/
		);
		expect(screen.queryByTestId('fiscal-year-checks-list')).toBeNull();
		expect(screen.queryByText(/Rien à signaler/)).toBeNull();
	});

	it('un échec se dit « indisponible », jamais « rien à signaler » (M-a10)', () => {
		render(FiscalYearChecks, { loadState: 'error', checks: null });
		expect(screen.getByTestId('fiscal-year-checks-error').textContent).toMatch(/indisponibles/);
		expect(screen.queryByText(/Rien à signaler/)).toBeNull();
		expect(screen.queryByTestId('fiscal-year-checks-list')).toBeNull();
	});

	it('une réponse : neuf lignes, dans l’ordre du serveur', () => {
		render(FiscalYearChecks, { loadState: 'ready', checks: closingChecks() });
		const rows = screen
			.getByTestId('fiscal-year-checks-list')
			.querySelectorAll('[data-testid^="fiscal-year-checks-row-"]');
		expect([...rows].map((r) => r.getAttribute('data-testid')?.replace('fiscal-year-checks-row-', ''))).toEqual(
			CODES
		);
		// K9 `ok` compris (37-5-CR8-P2-4) : la ligne reste, « Rien à signaler ».
		expect(screen.getAllByText('Rien à signaler')).toHaveLength(8);
		expect(screen.getByTestId('fiscal-year-checks-status-NEXT_FISCAL_YEAR').textContent).toMatch(
			/« Exercice 2027 » suit cet exercice/
		);
	});
});

describe('FiscalYearChecks — contenus et liens', () => {
	it('K2 : compteur, détail par compte, lien vers le rapprochement', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			canAct: true,
			checks: closingChecks({
				PENDING_BANK_TRANSACTIONS: {
					status: 'attention',
					count: 3,
					details: {
						accounts: [{ bankAccountId: 5, name: 'UBS', count: 3, rejectedCount: 1 }]
					}
				}
			})
		});
		const status = screen.getByTestId('fiscal-year-checks-status-PENDING_BANK_TRANSACTIONS');
		expect(status.textContent).toMatch(/3 transaction\(s\) bancaire\(s\)/);
		expect(status.textContent).toMatch(/UBS : 3, dont 1 écartée\(s\)/);
		expect(screen.getByTestId('fiscal-year-checks-link-PENDING_BANK_TRANSACTIONS').getAttribute('href')).toBe(
			'/reconciliation'
		);
	});

	// Story 40-7d — un compte Stripe en attente mène à la page Stripe, non à la page PayPal.
	it('K2 : un compte Stripe lie la page Stripe', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			canAct: true,
			checks: closingChecks({
				PENDING_BANK_TRANSACTIONS: {
					status: 'attention',
					count: 2,
					details: {
						accounts: [{ bankAccountId: 7, name: 'Stripe', count: 2, rejectedCount: 0, provider: 'stripe' }]
					}
				}
			})
		});
		expect(screen.getByTestId('fiscal-year-checks-k2-stripe-7').getAttribute('href')).toBe('/reconciliation/stripe');
		expect(screen.queryByTestId('fiscal-year-checks-k2-paypal-7')).toBeNull();
		expect(screen.queryByTestId('fiscal-year-checks-link-PENDING_BANK_TRANSACTIONS')).toBeNull();
	});

	// Story 39-11d (revue P1, L2) — un compte Wise en attente mène à la page Wise, ni à PayPal ni à Stripe.
	it('K2 : un compte Wise lie la page Wise', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			canAct: true,
			checks: closingChecks({
				PENDING_BANK_TRANSACTIONS: {
					status: 'attention',
					count: 4,
					details: {
						accounts: [{ bankAccountId: 8, name: 'Wise', count: 4, rejectedCount: 0, provider: 'wise' }]
					}
				}
			})
		});
		const lien = screen.getByTestId('fiscal-year-checks-k2-wise-8');
		expect(lien.getAttribute('href')).toBe('/reconciliation/wise');
		expect(lien.textContent?.trim()).toBe('Ouvrir la page Wise');
		expect(screen.queryByTestId('fiscal-year-checks-k2-paypal-8')).toBeNull();
		expect(screen.queryByTestId('fiscal-year-checks-k2-stripe-8')).toBeNull();
		expect(screen.queryByTestId('fiscal-year-checks-link-PENDING_BANK_TRANSACTIONS')).toBeNull();
	});

	// Story 38-11d (revue P1, M1) — un compte PayPal en attente mène à la page PayPal ; le lien
	// générique ne paraît que s'il reste un compte ordinaire.
	it('K2 : un compte PayPal lie la page PayPal ; le lien générique seulement pour un compte ordinaire', () => {
		const { unmount } = render(FiscalYearChecks, {
			loadState: 'ready',
			canAct: true,
			checks: closingChecks({
				PENDING_BANK_TRANSACTIONS: {
					status: 'attention',
					count: 4,
					details: {
						accounts: [
							{ bankAccountId: 5, name: 'UBS', count: 1, rejectedCount: 0, provider: null },
							{ bankAccountId: 6, name: 'PayPal', count: 3, rejectedCount: 0, provider: 'paypal' }
						]
					}
				}
			})
		});
		expect(screen.getByTestId('fiscal-year-checks-k2-paypal-6').getAttribute('href')).toBe('/reconciliation/paypal');
		expect(screen.queryByTestId('fiscal-year-checks-k2-paypal-5')).toBeNull();
		expect(screen.getByTestId('fiscal-year-checks-link-PENDING_BANK_TRANSACTIONS').getAttribute('href')).toBe(
			'/reconciliation'
		);
		unmount();
		render(FiscalYearChecks, {
			loadState: 'ready',
			canAct: true,
			checks: closingChecks({
				PENDING_BANK_TRANSACTIONS: {
					status: 'attention',
					count: 3,
					details: {
						accounts: [{ bankAccountId: 6, name: 'PayPal', count: 3, rejectedCount: 0, provider: 'paypal' }]
					}
				}
			})
		});
		expect(screen.queryByTestId('fiscal-year-checks-link-PENDING_BANK_TRANSACTIONS')).toBeNull();
		expect(screen.getByTestId('fiscal-year-checks-k2-paypal-6')).toBeTruthy();
	});

	it('K3 : l’écart rendu par le serveur, au format suisse ; les non vérifiables à part', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				BANK_STATEMENT_AT_YEAR_END: {
					status: 'attention',
					count: 1,
					details: {
						accounts: [
							{
								bankAccountId: 5,
								name: 'UBS',
								reason: 'GAP',
								statementDate: '2026-12-31',
								statementClosingBalance: '100.00',
								ledgerBalanceAtStatement: '0',
								gap: '-100.00'
							}
						],
						notCheckable: [{ bankAccountId: 6, name: 'Poste', reason: 'NO_BALANCE_STATEMENT' }]
					}
				}
			})
		});
		const status = screen.getByTestId('fiscal-year-checks-status-BANK_STATEMENT_AT_YEAR_END');
		expect(status.textContent).toMatch(/UBS : écart de .*100\.00.* entre les livres et le relevé du 31\.12\.2026/);
		expect(screen.getByTestId('fiscal-year-checks-not-checkable').textContent).toMatch(
			/Poste : non vérifiable — aucun relevé ne porte de solde/
		);
		expect(screen.getByTestId('fiscal-year-checks-link-BANK_STATEMENT_AT_YEAR_END').getAttribute('href')).toBe(
			'/bank-accounts'
		);
	});

	// Story 94-10 (#1953, AC-4) — un écart au-dessus de mille : apostrophe, jamais l'espace fine.
	it('K3 : un écart de plus de mille s’écrit avec l’apostrophe des milliers', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				BANK_STATEMENT_AT_YEAR_END: {
					status: 'attention',
					count: 1,
					details: {
						accounts: [
							{
								bankAccountId: 5,
								name: 'UBS',
								reason: 'GAP',
								statementDate: '2026-12-31',
								statementClosingBalance: '17200.00',
								ledgerBalanceAtStatement: '18450.30',
								gap: '-1250.30'
							}
						],
						notCheckable: []
					}
				}
			})
		});
		const texte = screen.getByTestId('fiscal-year-checks-status-BANK_STATEMENT_AT_YEAR_END').textContent ?? '';
		expect(texte).toContain('écart de -1\u2019250.30\u00a0CHF entre les livres et le relevé');
		expect(texte).not.toContain(String.fromCharCode(0x202f));
	});

	it('K3 « ok » avec des comptes non vérifiables : « Rien à signaler » et la liste à part', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				BANK_STATEMENT_AT_YEAR_END: {
					details: {
						accounts: [],
						notCheckable: [{ bankAccountId: 6, name: 'Poste', reason: 'NOT_COMPARABLE' }]
					}
				}
			})
		});
		const status = screen.getByTestId('fiscal-year-checks-status-BANK_STATEMENT_AT_YEAR_END');
		expect(status.textContent).toMatch(/Rien à signaler/);
		expect(status.textContent).toMatch(/Poste : non vérifiable — sans compte de grand livre lié/);
	});

	it('K4 : lien vers les brouillons filtrés sur l’exercice', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				DRAFT_INVOICES: {
					status: 'attention',
					count: 1,
					details: { invoices: [{ id: 9, label: 'Dubarde SàRL', date: '2026-12-31' }] }
				}
			})
		});
		expect(screen.getByTestId('fiscal-year-checks-link-DRAFT_INVOICES').getAttribute('href')).toBe(
			'/invoices?status=draft&dateFrom=2026-01-01&dateTo=2026-12-31'
		);
		expect(screen.getByText('Dubarde SàRL').getAttribute('href')).toBe('/invoices/9');
	});

	// Story v017-4b (#849, AC-26) — K8 : les brouillons fournisseur de l'exercice, chacun
	// vers sa fiche, et la liste des factures fournisseurs.
	it('K8 : chaque brouillon fournisseur mène à sa fiche, un lien vers la liste', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				DRAFT_SUPPLIER_INVOICES: {
					status: 'attention',
					count: 2,
					details: {
						invoices: [
							{ id: 31, label: 'FF-31 — Dubarde SA', date: '2026-03-04' },
							{ id: 32, label: 'Alpha SA', date: '2026-11-30' }
						]
					}
				}
			})
		});
		const status = screen.getByTestId('fiscal-year-checks-status-DRAFT_SUPPLIER_INVOICES');
		expect(status.textContent).toMatch(/2 facture\(s\) fournisseur en brouillon datée\(s\) dans l’exercice/);
		expect(status.textContent).toMatch(/04\.03\.2026/);
		expect(screen.getByText('FF-31 — Dubarde SA').getAttribute('href')).toBe('/supplier-invoices/31');
		expect(screen.getByText('Alpha SA').getAttribute('href')).toBe('/supplier-invoices/32');
		expect(
			screen.getByTestId('fiscal-year-checks-link-DRAFT_SUPPLIER_INVOICES').getAttribute('href')
		).toBe('/supplier-invoices?status=draft'); // v0172 (#870, AC-B3, MB2) : les brouillons, de tous les exercices
		expect(
			screen.getByTestId('fiscal-year-checks-link-DRAFT_SUPPLIER_INVOICES').textContent?.trim()
		).toBe('Ouvrir les brouillons de factures fournisseurs');
		const row = screen.getByTestId('fiscal-year-checks-row-DRAFT_SUPPLIER_INVOICES');
		expect(row.textContent).toMatch(/Factures fournisseur en brouillon/);
		expect(screen.queryByTestId('fiscal-year-checks-k8-more')).toBeNull();
	});

	// Revue P1 (E-10) : le serveur nomme vingt brouillons au plus ; les autres se disent.
	it('K8 : au-delà des brouillons nommés, « … et N autre(s) »', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				DRAFT_SUPPLIER_INVOICES: {
					status: 'attention',
					count: 23,
					details: { invoices: [{ id: 31, label: 'FF-31', date: '2026-03-04' }] }
				}
			})
		});
		expect(screen.getByTestId('fiscal-year-checks-k8-more').textContent?.trim()).toBe(
			'… et 22 autre(s), dans la liste des factures fournisseurs.'
		);
	});

	it('K5 : lien vers les documents à traiter (Story 30-2a : textes neufs, lien inchangé)', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			canAct: true,
			checks: closingChecks({
				IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE: { status: 'attention', count: 2 }
			})
		});
		const link = screen.getByTestId(
			'fiscal-year-checks-link-IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE'
		);
		expect(link.getAttribute('href')).toBe('/supplier-invoices/import');
		expect(link.textContent).toMatch(/Ouvrir les documents à traiter/);
		expect(screen.getByText(/2 document\(s\) à traiter, toutes dates confondues/)).toBeTruthy();
	});

	it('K6 : chaque écriture mène à sa fiche, avec ses motifs', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				INCONSISTENT_ENTRIES: {
					status: 'attention',
					count: 1,
					details: {
						countByReason: {
							UNBALANCED: 1,
							TOO_FEW_LINES: 0,
							DATE_OUTSIDE_ITS_YEAR: 1,
							OTHER_YEAR_DATED_INSIDE: 0
						},
						entries: [
							{
								id: 42,
								entryNumber: 7,
								entryDate: '2027-01-01',
								fiscalYearName: 'Exercice 2026',
								reasons: ['UNBALANCED', 'DATE_OUTSIDE_ITS_YEAR']
							}
						]
					}
				}
			})
		});
		const link = screen.getByTestId('fiscal-year-checks-entry-42');
		expect(link.getAttribute('href')).toBe('/journal-entries/42');
		expect(link.textContent).toMatch(/N° 7 \(Exercice 2026, 01\.01\.2027\)/);
		expect(screen.getByTestId('fiscal-year-checks-status-INCONSISTENT_ENTRIES').textContent).toMatch(
			/déséquilibrée, datée hors de son exercice/
		);
	});

	it('K7 absent : le lien « Créer l’exercice suivant » seulement si le rôle peut créer', async () => {
		const missing = closingChecks({
			NEXT_FISCAL_YEAR: { status: 'attention', count: 1, details: { fiscalYear: null } }
		});
		const onCreate = vi.fn();
		const { unmount } = render(FiscalYearChecks, {
			loadState: 'ready',
			checks: missing,
			onCreateFiscalYear: onCreate
		});
		screen.getByTestId('fiscal-year-checks-link-NEXT_FISCAL_YEAR').click();
		expect(onCreate).toHaveBeenCalledOnce();
		unmount();
		render(FiscalYearChecks, { loadState: 'ready', checks: missing });
		expect(screen.queryByTestId('fiscal-year-checks-link-NEXT_FISCAL_YEAR')).toBeNull();
		expect(screen.getByTestId('fiscal-year-checks-status-NEXT_FISCAL_YEAR').textContent).toMatch(
			/Aucun exercice ne suit celui-ci/
		);
	});

	it('K1 : le plus ancien antérieur ouvert est nommé', () => {
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				EARLIER_FISCAL_YEAR_OPEN: {
					status: 'attention',
					count: 1,
					details: { fiscalYear: { id: 3, name: 'Exercice 2024' } }
				}
			})
		});
		expect(screen.getByTestId('fiscal-year-checks-status-EARLIER_FISCAL_YEAR_OPEN').textContent).toMatch(
			/« Exercice 2024 », plus ancien, est encore ouvert/
		);
	});
});

// Story 119-6 (#2181) — les écrans réservés au Comptable et à l'Administrateur ne s'offrent qu'à eux.
describe('FiscalYearChecks — liens réservés (`canAct`)', () => {
	const RESERVES = [
		'fiscal-year-checks-k2-paypal-6',
		'fiscal-year-checks-k2-wise-7',
		'fiscal-year-checks-k2-stripe-8',
		'fiscal-year-checks-link-PENDING_BANK_TRANSACTIONS',
		'fiscal-year-checks-link-IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE'
	];
	const checks = () =>
		closingChecks({
			PENDING_BANK_TRANSACTIONS: {
				status: 'attention',
				count: 10,
				details: {
					accounts: [
						{ bankAccountId: 5, name: 'UBS', count: 1, rejectedCount: 0, provider: null },
						{ bankAccountId: 6, name: 'Compte PP', count: 2, rejectedCount: 0, provider: 'paypal' },
						{ bankAccountId: 7, name: 'Compte W', count: 3, rejectedCount: 0, provider: 'wise' },
						{ bankAccountId: 8, name: 'Compte S', count: 4, rejectedCount: 0, provider: 'stripe' }
					]
				}
			},
			BANK_STATEMENT_AT_YEAR_END: { status: 'attention', count: 0 },
			DRAFT_INVOICES: { status: 'attention', count: 1 },
			DRAFT_SUPPLIER_INVOICES: { status: 'attention', count: 1 },
			IMPORTED_SUPPLIER_INVOICES_TO_COMPLETE: { status: 'attention', count: 2 }
		});

	// MUTATION : retirer un `canAct`, ou le mettre à vrai par défaut.
	it('Consultation (défaut) : aucun des cinq liens, chaque texte et les autres liens présents', () => {
		render(FiscalYearChecks, { loadState: 'ready', checks: checks() });
		for (const id of RESERVES) expect(screen.queryByTestId(id), id).toBeNull();
		const k2 = screen.getByTestId('fiscal-year-checks-status-PENDING_BANK_TRANSACTIONS').textContent;
		for (const t of ['10 transaction(s)', 'UBS : 1', 'Compte PP : 2', 'Compte W : 3', 'Compte S : 4']) {
			expect(k2).toContain(t);
		}
		expect(screen.getByText(/2 document\(s\) à traiter/)).toBeTruthy();
		for (const code of ['BANK_STATEMENT_AT_YEAR_END', 'DRAFT_INVOICES', 'DRAFT_SUPPLIER_INVOICES']) {
			expect(screen.getByTestId(`fiscal-year-checks-link-${code}`)).toBeTruthy();
		}
	});

	it('Comptable et Administrateur : les cinq liens', () => {
		render(FiscalYearChecks, { loadState: 'ready', checks: checks(), canAct: true });
		for (const id of RESERVES) expect(screen.getByTestId(id), id).toBeTruthy();
	});
});
