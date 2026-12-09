// Story 37-5 (AC-9) — l'avis du contrôle K9 dans « Préparer la clôture » : en
// attention, l'aperçu de la réévaluation est montré avant tout clic (Comptable,
// Administrateur) ; Consultation n'a que la liste ; K9 `ok` : ni avis, ni aperçu,
// ni requête d'aperçu, ni bouton — la ligne reste, « Rien à signaler ».

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';

// Story 56-4 (AC-3) : `catalogue.sansCompte` simule une traduction du motif « delta » qui aurait perdu
// `{ $account }` (la coupe sur le marqueur rend alors `null`).
const catalogue = vi.hoisted(() => ({ sansCompte: false }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		const texte =
			catalogue.sansCompte && key === 'fiscal-years-checks-k9-delta'
				? 'Écart de { $delta } à réévaluer.'
				: fallback;
		return args ? texte.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : texte;
	},
	i18nLocale: () => 'fr-CH'
}));

const previewMock = vi.fn();
const postMock = vi.fn();
vi.mock('./fiscal-years.api', () => ({
	previewRevaluation: (...a: unknown[]) => previewMock(...a),
	postRevaluation: (...a: unknown[]) => postMock(...a)
}));
vi.mock('$lib/features/exchange-rates/exchange-rates.api', () => ({
	fetchRates: vi.fn()
}));

import FiscalYearChecks from './FiscalYearChecks.svelte';
import { closingChecks } from './closing-checks.test-fixtures';
import { preview } from './revaluation.test-fixtures';

function k9Attention() {
	return closingChecks({
		FOREIGN_ACCOUNTS_NOT_REVALUED: {
			status: 'attention',
			count: 3,
			details: {
				accounts: [
					{ accountId: 10, number: '1020', name: 'PayPal USD', currency: 'USD', delta: '31.93', reason: 'NOT_REVALUED' },
					{ accountId: 12, number: '1040', name: 'Banque GBP', currency: 'GBP', delta: null, reason: 'RATE_UNAVAILABLE' },
					{ accountId: 13, number: '1050', name: 'Banque CAD', currency: 'CAD', delta: '2.00', reason: 'NOT_POSTABLE' }
				]
			}
		}
	});
}

beforeEach(() => {
	previewMock.mockReset();
	postMock.mockReset();
	catalogue.sansCompte = false;
});

describe('FiscalYearChecks — K9', () => {
	it('en attention : la liste, et l’aperçu montré avant tout clic (Comptable)', async () => {
		previewMock.mockResolvedValue(preview());
		render(FiscalYearChecks, { loadState: 'ready', checks: k9Attention(), canRevalue: true });
		const statut = screen.getByTestId('fiscal-year-checks-status-FOREIGN_ACCOUNTS_NOT_REVALUED');
		expect(statut.textContent).toMatch(/3 compte\(s\) en devise non réévalué\(s\)/);
		expect(statut.textContent).toMatch(/1020 PayPal USD : écart de/);
		expect(statut.textContent).toMatch(/pas de cours de clôture GBP/);
		expect(statut.textContent).toMatch(/1050 Banque CAD : compte non imputable portant un solde en devise — rendez-le imputable/);
		expect(await screen.findByTestId('revaluation-panel')).toBeTruthy();
		expect(previewMock).toHaveBeenCalledWith(1, {});
		expect(screen.getByTestId('revaluation-submit').textContent).toMatch(/Réévaluer/);
	});

	// Story 94-10 (#1953, AC-4) — l'écart de K9 au-dessus de mille : apostrophe, jamais l'espace fine.
	it('l’écart à réévaluer de plus de mille s’écrit avec l’apostrophe des milliers', () => {
		previewMock.mockResolvedValue(preview());
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: closingChecks({
				FOREIGN_ACCOUNTS_NOT_REVALUED: {
					status: 'attention',
					count: 1,
					details: {
						accounts: [
							{ accountId: 10, number: '1020', name: 'PayPal USD', currency: 'USD', delta: '1031.93', reason: 'NOT_REVALUED' }
						]
					}
				}
			}),
			canRevalue: false
		});
		const texte = screen.getByTestId('fiscal-year-checks-status-FOREIGN_ACCOUNTS_NOT_REVALUED').textContent ?? '';
		expect(texte).toContain('écart de 1\u2019031.93\u00a0CHF à réévaluer');
		expect(texte).not.toContain(String.fromCharCode(0x202f));
	});

	it('« Réévaluer » passe les écritures montrées, puis demande la relecture des contrôles', async () => {
		previewMock.mockResolvedValue(preview());
		postMock.mockResolvedValue({ entryIds: [7] });
		const onChecksChanged = vi.fn();
		render(FiscalYearChecks, {
			loadState: 'ready',
			checks: k9Attention(),
			canRevalue: true,
			onChecksChanged
		});
		await fireEvent.click(await screen.findByTestId('revaluation-submit'));
		await waitFor(() => expect(onChecksChanged).toHaveBeenCalled());
		expect(postMock).toHaveBeenCalledWith(1, { accountIds: [10], rates: { USD: '0.9119300000' } });
	});

	it('Consultation : la liste, sans aperçu ni bouton', () => {
		render(FiscalYearChecks, { loadState: 'ready', checks: k9Attention(), canRevalue: false });
		expect(screen.getByTestId('fiscal-year-checks-k9-accounts')).toBeTruthy();
		expect(screen.queryByTestId('fiscal-year-checks-k9-preview')).toBeNull();
		expect(previewMock).not.toHaveBeenCalled();
	});

	it('K9 ok : ni avis, ni aperçu, ni requête ; la ligne dit « Rien à signaler »', () => {
		render(FiscalYearChecks, { loadState: 'ready', checks: closingChecks(), canRevalue: true });
		expect(
			screen.getByTestId('fiscal-year-checks-status-FOREIGN_ACCOUNTS_NOT_REVALUED').textContent
		).toMatch(/Rien à signaler/);
		expect(screen.queryByTestId('fiscal-year-checks-k9-preview')).toBeNull();
		expect(screen.queryByTestId('revaluation-submit')).toBeNull();
		expect(previewMock).not.toHaveBeenCalled();
	});
});

describe('FiscalYearChecks — K9, le compte ouvre son grand livre (Story 56-4, AC-3)', () => {
	const GRAND_LIVRE = (id: number) =>
		`/reports?tab=general-ledger&accountId=${id}&from=2026-01-01&to=2026-12-31`;

	it('chaque compte est un lien vers son grand livre de l’exercice contrôlé, le texte inchangé (mutation : pas de lien)', () => {
		render(FiscalYearChecks, { loadState: 'ready', checks: k9Attention(), canRevalue: false });
		for (const [id, libelle] of [
			[10, '1020 PayPal USD'],
			[12, '1040 Banque GBP'],
			[13, '1050 Banque CAD']
		] as const) {
			const a = screen.getByTestId(`fiscal-year-checks-k9-link-${id}`);
			expect(a.tagName).toBe('A');
			expect(a.getAttribute('href')).toBe(GRAND_LIVRE(id));
			expect(a.textContent).toBe(libelle);
			expect(a.getAttribute('title')).toBe('Voir le détail dans le grand livre');
		}
		// La phrase autour du lien est celle du message, ponctuation de la locale comprise.
		const items = screen.getByTestId('fiscal-year-checks-k9-accounts').querySelectorAll('li');
		expect(items[0].textContent).toMatch(/^1020 PayPal USD : écart de .* à réévaluer\.$/);
		expect(items[1].textContent).toBe(
			'1040 Banque GBP : pas de cours de clôture GBP — récupérez-le ou saisissez-le à l’écran Cours de change.'
		);
	});

	it('le quatrième motif, écart hors des limites de calcul : lien et texte', () => {
		const checks = closingChecks({
			FOREIGN_ACCOUNTS_NOT_REVALUED: {
				status: 'attention',
				count: 1,
				details: {
					accounts: [
						{ accountId: 14, number: '1060', name: 'Banque JPY', currency: 'JPY', delta: null, reason: 'NOT_REVALUED' }
					]
				}
			}
		});
		render(FiscalYearChecks, { loadState: 'ready', checks, canRevalue: false });
		const li = screen.getByTestId('fiscal-year-checks-k9-accounts').querySelector('li')!;
		expect(li.textContent).toBe('1060 Banque JPY : écart hors des limites de calcul.');
		expect(screen.getByTestId('fiscal-year-checks-k9-link-14').getAttribute('href')).toBe(GRAND_LIVRE(14));
	});

	it('une traduction sans `{ $account }` : le message rendu en texte, sans lien (repli de la coupe)', () => {
		catalogue.sansCompte = true;
		render(FiscalYearChecks, { loadState: 'ready', checks: k9Attention(), canRevalue: false });
		expect(screen.queryByTestId('fiscal-year-checks-k9-link-10')).toBeNull();
		const li = screen.getByTestId('fiscal-year-checks-k9-accounts').querySelector('li')!;
		expect(li.textContent).toMatch(/^Écart de .* à réévaluer\.$/);
		// Les autres motifs gardent leur lien.
		expect(screen.getByTestId('fiscal-year-checks-k9-link-12')).toBeTruthy();
	});
});
