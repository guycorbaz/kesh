// Story 87-3b (AC-2 à AC-7) — le panneau de la transition convenu ↔ reçu. Les lettres (a) à (q)
// sont celles des tests prescrits de la fiche ; chaque test nomme la mutation qu'il attrape.
//
// ⛔ `isApiError` n'est pas mocké : une erreur simulée porte `code` ET `status`.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { aReprendre, piece, ligne, posted, proposal, signalee, vue } from './vat-mode-transition.test-helper';
import type { VatModeTransition } from './vat-mode-transition.types';

const m = vi.hoisted(() => ({
	getVatModeTransition: vi.fn(),
	postVatModeTransition: vi.fn(),
	listVatCodes: vi.fn(),
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
}));
vi.mock('./vat-mode-transition.api', () => ({
	getVatModeTransition: m.getVatModeTransition,
	postVatModeTransition: m.postVatModeTransition,
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: m.listVatCodes }));
vi.mock('$lib/shared/utils/notify', () => ({ notifySuccess: m.notifySuccess, notifyError: m.notifyError }));
vi.mock('$lib/features/reports/link-period', () => ({
	resolveLinkPeriod: vi.fn(async () => ({ from: '2027-01-01', to: '2027-12-31' })),
}));
const auth = vi.hoisted(() => ({
	authState: { currentUser: { role: 'Admin' } as { role: string } | null },
}));
vi.mock('$lib/app/stores/auth.svelte', () => auth);

import VatModeTransitionPanel from './VatModeTransitionPanel.svelte';

function differee<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

const refus = (code: string, status = 409, details: unknown = {}) => ({
	code,
	status,
	message: `message serveur ${code}`,
	details,
});

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
	m.listVatCodes.mockResolvedValue([{ id: 7, code: 'TVA-N' }]);
	auth.authState.currentUser = { role: 'Admin' };
});

async function rendre(v: VatModeTransition, context: 'settings' | 'return' = 'settings', year = 2027) {
	m.getVatModeTransition.mockResolvedValue(v);
	const r = render(VatModeTransitionPanel, { props: { year, context } });
	await waitFor(() => expect(screen.queryByTestId('vat-mode-transition-loading')).toBeNull());
	return r;
}

async function confirmer() {
	await fireEvent.click(screen.getByTestId('vat-mode-transition-confirm'));
	await fireEvent.click(await screen.findByTestId('vat-mode-transition-dialog-confirm'));
}

describe('VatModeTransitionPanel — l’aperçu', () => {
	it('(a) tableau par pièce et ses lignes ; pied = totaux servis, non recalculés (mutation 7) ; bouton offert', async () => {
		await rendre(
			vue({
				proposal: proposal({
					pieces: [piece({ lines: [ligne({ debit: '8.10' }), ligne({ debit: '0.00', credit: '8.10', accountNumber: '2205', accountId: 31 })] })],
					totals: { taxDue: '-99.99', inputTax: '-1.00' },
				}),
			}),
		);
		expect(screen.getAllByTestId('vat-mode-transition-piece')).toHaveLength(1);
		expect(screen.getAllByTestId('vat-mode-transition-line')).toHaveLength(2);
		expect(screen.getByTestId('vat-mode-transition-total-tax-due').textContent).toContain('-99.99');
		expect(screen.getByTestId('vat-mode-transition-total-input-tax').textContent).toContain('-1.00');
		expect(screen.getByTestId('vat-mode-transition-confirm').hasAttribute('disabled')).toBe(false);
		expect(screen.getByTestId('vat-mode-transition-piece-link').getAttribute('href')).toBe('/invoices/11');
	});

	it('(b) proposition sans pièce → phrase « aucune créance », pas de bouton (C-3b-3)', async () => {
		await rendre(vue({ proposal: proposal({ pieces: [] }) }));
		expect(screen.getByTestId('vat-mode-transition-empty')).toBeTruthy();
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
	});

	it('(k) 1 500 pièces, toutes rendues (aucune pagination)', { timeout: 60000 }, async () => {
		// Lignes vides : le décompte porte sur les pièces ; les lignes sont éprouvées en (a).
		const pieces = Array.from({ length: 1500 }, (_, i) => piece({ id: i + 1, label: `F-${i + 1}`, lines: [] }));
		m.getVatModeTransition.mockResolvedValue(vue({ proposal: proposal({ pieces }) }));
		render(VatModeTransitionPanel, { props: { year: 2027, context: 'settings' } });
		await screen.findByTestId('vat-mode-transition-table', {}, { timeout: 30000 });
		expect(screen.getAllByTestId('vat-mode-transition-piece')).toHaveLength(1500);
	});

	it('(l) un libellé `<b>x</b>` se rend littéralement', async () => {
		await rendre(vue({ proposal: proposal({ pieces: [piece({ label: '<b>x</b>' })] }) }));
		expect(screen.getByTestId('vat-mode-transition-piece-link').textContent).toBe('<b>x</b>');
		expect(document.querySelector('[data-testid="vat-mode-transition-panel"] b')).toBeNull();
	});

	it('(o) pièces non corrigées : liste, motif `not_coded` avec le lien de recodage', async () => {
		await rendre(
			vue({
				proposal: proposal({
					ignored: [
						{ kind: 'supplierInvoice', id: 4, label: 'FF-1', reason: 'not_coded' },
						{ kind: 'invoice', id: 5, label: 'F-5', reason: 'mystere' },
					],
				}),
			}),
		);
		const items = screen.getAllByTestId('vat-mode-transition-ignored-item');
		expect(items).toHaveLength(2);
		expect(items[0].textContent).toContain('non codée');
		expect(screen.getByTestId('vat-mode-transition-recoding-link').getAttribute('href')).toBe('/journal-entries/vat-recoding');
		expect(items[1].textContent).toContain('mystere');
	});

	it('(p) code de ligne résolu par la liste des codes ; code inconnu → identifiant brut', async () => {
		await rendre(
			vue({ proposal: proposal({ pieces: [piece({ lines: [ligne(), ligne({ vat: { codeId: 99, role: 'tax', group: 1, baseAmount: null } })] })] }) }),
		);
		await waitFor(() => expect(screen.getAllByTestId('vat-mode-transition-line-code')[0].textContent).toBe('TVA-N'));
		expect(m.listVatCodes).toHaveBeenCalledWith('2027-01-01');
		expect(screen.getAllByTestId('vat-mode-transition-line-code')[1].textContent).toBe('99');
	});

	it('(q) ligne à compte nul → aucun lien, « compte à désigner » ; totaux négatifs tels quels (mutation 13)', async () => {
		for (const blocker of ['deferred_account_missing', 'vat_payable_account_missing']) {
			const r = await rendre(
				vue({
					blockers: [blocker],
					proposal: proposal({
						pieces: [piece({ lines: [ligne({ accountId: null, accountNumber: null })] })],
						totals: { taxDue: '-8.10', inputTax: '-2.50' },
					}),
				}),
			);
			const cell = screen.getByTestId('vat-mode-transition-line-account');
			expect(cell.querySelector('a')).toBeNull();
			expect(cell.textContent).toContain('compte à désigner');
			expect(cell.textContent).not.toContain('null');
			expect(screen.getByTestId('vat-mode-transition-total-tax-due').textContent).toContain('-8.10');
			expect(screen.getByTestId('vat-mode-transition-total-input-tax').textContent).toContain('-2.50');
			r.unmount();
		}
	});
});

describe('VatModeTransitionPanel — les états', () => {
	it('(c) `posted` → liste des écritures (deux liens), phrase d’annulation avec la limite A-7, aucun bouton (mutation 1)', async () => {
		await rendre(vue({ posted: posted(), proposal: null }));
		const entries = screen.getAllByTestId('vat-mode-transition-entry');
		expect(entries).toHaveLength(2);
		expect(screen.getByTestId('vat-mode-transition-entry-501').getAttribute('href')).toBe('/journal-entries/501');
		// Le numéro de l'écriture et celui de la pièce (revue P1, M-1) ; une pièce sans numéro servi le dit,
		// jamais un identifiant interne donné pour un numéro.
		const texte = (i: number) => entries[i].textContent?.replace(/\s+/g, ' ').trim();
		expect(texte(0)).toBe('Écriture n° 1 — Facture client F-2026-014');
		expect(texte(1)).toBe('Écriture n° 2 — Facture fournisseur sans numéro');
		expect(texte(1)).not.toContain('21');
		expect(entries[1].querySelector('a[href="/supplier-invoices/21"]')).toBeTruthy();
		expect(screen.getByTestId('vat-mode-transition-cancel-help').textContent).toContain('avant tout règlement');
		expect(screen.getByTestId('vat-mode-transition-posted').textContent).toContain('du convenu au reçu');
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
	});

	it('(c2) `posted` + `reason` (sens nul) → signal, phrase « passée » sans sens ni « null » (mutation 11)', async () => {
		await rendre(vue({ direction: null, reason: 'same_consideration', posted: posted(), proposal: null }));
		const bloc = screen.getByTestId('vat-mode-transition-posted');
		expect(screen.getByTestId('vat-mode-transition-posted-mismatch')).toBeTruthy();
		expect(bloc.textContent).toContain('changement de mode de 2027');
		expect(bloc.textContent).not.toContain('null');
		expect(bloc.textContent).not.toContain('same_consideration');
	});

	it('(d) `not_applicable` → une phrase par motif aux réglages ; rien au décompte, sauf `method_not_served`', async () => {
		for (const [reason, fragment] of [
			['year_not_set', 'L’année 2027 n’est pas réglée'],
			['previous_year_not_set', 'L’année 2026 n’est pas réglée'],
			['same_consideration', 'Le mode ne change pas'],
			['method_not_served', 'n’est pas encore proposée'],
		] as const) {
			const r = await rendre(vue({ direction: null, reason, proposal: null }));
			expect(screen.getByTestId('vat-mode-transition-not-applicable').textContent).toContain(fragment);
			r.unmount();
		}
		let r = await rendre(vue({ direction: null, reason: 'same_consideration', proposal: null }), 'return');
		expect(screen.getByTestId('vat-mode-transition-panel').hidden).toBe(true);
		expect(screen.queryByTestId('vat-mode-transition-not-applicable')).toBeNull();
		r.unmount();
		r = await rendre(vue({ direction: null, reason: 'method_not_served', proposal: null }), 'return');
		expect(screen.getByTestId('vat-mode-transition-panel').hidden).toBe(false);
		expect(screen.getByTestId('vat-mode-transition-not-applicable')).toBeTruthy();
		r.unmount();
	});

	it('(e) deux lectures en vol : la première résolue après la seconde est ignorée', async () => {
		const a = differee<VatModeTransition>();
		const b = differee<VatModeTransition>();
		m.getVatModeTransition.mockReturnValueOnce(a.promise).mockReturnValueOnce(b.promise);
		const r = render(VatModeTransitionPanel, { props: { year: 2027, context: 'settings' } });
		await r.rerender({ year: 2028, context: 'settings' });
		b.resolve(vue({ year: 2028, posted: posted(), proposal: null }));
		await screen.findByTestId('vat-mode-transition-posted');
		a.resolve(vue({ year: 2027 }));
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('vat-mode-transition-posted')).toBeTruthy();
		expect(screen.queryByTestId('vat-mode-transition-proposed')).toBeNull();
	});

	it('(m) lecture en erreur : message, *Réessayer* relit', async () => {
		m.getVatModeTransition.mockRejectedValueOnce(refus('INTERNAL_ERROR', 500));
		render(VatModeTransitionPanel, { props: { year: 2027, context: 'settings' } });
		const err = await screen.findByTestId('vat-mode-transition-error');
		expect(err.getAttribute('role')).toBe('alert');
		m.getVatModeTransition.mockResolvedValueOnce(vue());
		await fireEvent.click(screen.getByTestId('vat-mode-transition-retry'));
		await screen.findByTestId('vat-mode-transition-proposed');
		expect(m.getVatModeTransition).toHaveBeenCalledTimes(2);
	});

	it('vue contraire au contrat (ni posted, ni reason, ni proposal) → erreur, sans planter', async () => {
		await rendre(vue({ proposal: null }));
		expect(screen.getByTestId('vat-mode-transition-error')).toBeTruthy();
	});
});

describe('VatModeTransitionPanel — les blocages (AC-4)', () => {
	it('(n) `year_not_started` → phrase avec la date, bouton désactivé (mutation 10)', async () => {
		await rendre(vue({ blockers: ['year_not_started'] }));
		expect(screen.getByTestId('vat-mode-transition-blocker-year_not_started').textContent).toContain('01.01.2027');
		// Revue P1 (L-6) : la date une seule fois.
		expect(screen.getByTestId('vat-mode-transition-blocker-year_not_started').textContent?.match(/2027/g)).toHaveLength(1);
		// Revue P1 (L-3) : un avis d'attention de la charte.
		expect(screen.getByTestId('vat-mode-transition-blocker-year_not_started').dataset.tone).toBe('attention');
		expect(screen.getByTestId('vat-mode-transition-confirm').hasAttribute('disabled')).toBe(true);
	});

	it('(n) chaque blocage connu a sa phrase ; un inconnu, un texte générique avec son code ; bouton désactivé', async () => {
		const connus = [
			'vat_payable_account_missing',
			'vat_recoverable_account_missing',
			'deferred_account_missing',
			'deferred_account_ambiguous',
			'fiscal_year_unavailable',
			'period_filed',
			'not_registered_at_date',
		];
		await rendre(vue({ blockers: [...connus, 'nouveau_blocage'] }));
		const textes = new Set<string>();
		for (const b of connus) {
			const t = screen.getByTestId(`vat-mode-transition-blocker-${b}`).textContent ?? '';
			expect(t).not.toContain(b);
			textes.add(t);
		}
		expect(textes.size).toBe(connus.length);
		expect(screen.getByTestId('vat-mode-transition-blocker-nouveau_blocage').textContent).toContain('(nouveau_blocage)');
		expect(screen.getByTestId('vat-mode-transition-confirm').hasAttribute('disabled')).toBe(true);
	});

	it('les liens d’administration ne sont rendus qu’à l’Administrateur ; le lien du décompte à tous', async () => {
		let r = await rendre(vue({ blockers: ['vat_payable_account_missing', 'period_filed'] }));
		const liens = screen.getAllByTestId('vat-mode-transition-blocker-link').map((a) => a.getAttribute('href'));
		expect(liens).toEqual(['/settings/invoicing', '/vat?year=2027&period=1']);
		r.unmount();
		auth.authState.currentUser = { role: 'Comptable' };
		r = await rendre(vue({ blockers: ['vat_payable_account_missing', 'period_filed'] }));
		expect(screen.getAllByTestId('vat-mode-transition-blocker-link').map((a) => a.getAttribute('href'))).toEqual([
			'/vat?year=2027&period=1',
		]);
		// Revue P1 (L-9) : sans l'écran d'administration, la phrase dit de s'adresser à un administrateur.
		expect(screen.getByTestId('vat-mode-transition-blocker-vat_payable_account_missing').textContent).toContain(
			'Demandez-le à un administrateur',
		);
		expect(screen.getByTestId('vat-mode-transition-blocker-period_filed').textContent).not.toContain('administrateur');
		r.unmount();
	});
});

describe('VatModeTransitionPanel — la confirmation (AC-6)', () => {
	it('(f) dialogue, `POST` avec l’empreinte de l’aperçu, bouton inactif pendant l’appel, `posted` tiré du 201 (mutation 4)', async () => {
		await rendre(vue({ proposal: proposal({ fingerprint: 'emp-1', ignored: [{ kind: 'invoice', id: 9, label: 'F-9', reason: 'not_coded' }] }) }));
		await fireEvent.click(screen.getByTestId('vat-mode-transition-confirm'));
		const dialog = await screen.findByTestId('vat-mode-transition-dialog');
		expect(within(dialog).getByTestId('vat-mode-transition-dialog-pieces').textContent).toContain('1 pièce corrigée');
		expect(within(dialog).getByTestId('vat-mode-transition-dialog-ignored').textContent).toContain('1 pièce non corrigée');
		expect(within(dialog).getByTestId('vat-mode-transition-dialog-totals').textContent).toContain('-8.10');
		const d = differee<VatModeTransition>();
		m.postVatModeTransition.mockReturnValueOnce(d.promise);
		const bouton = screen.getByTestId('vat-mode-transition-dialog-confirm');
		await fireEvent.click(bouton);
		await waitFor(() => expect(bouton.hasAttribute('disabled')).toBe(true));
		await fireEvent.click(bouton);
		expect(m.postVatModeTransition).toHaveBeenCalledTimes(1);
		expect(m.postVatModeTransition).toHaveBeenCalledWith(2027, { proposalFingerprint: 'emp-1' });
		d.resolve(vue({ posted: posted(), proposal: null }));
		await screen.findByTestId('vat-mode-transition-posted');
		expect(m.getVatModeTransition).toHaveBeenCalledTimes(1);
		expect(m.notifySuccess).toHaveBeenCalledTimes(1);
	});

	it('(c3) réponse `200` sans `posted` → état remplacé, aucune notification de succès', async () => {
		await rendre(vue());
		m.postVatModeTransition.mockResolvedValueOnce(vue({ proposal: proposal({ pieces: [] }) }));
		await confirmer();
		await screen.findByTestId('vat-mode-transition-empty');
		expect(m.notifySuccess).not.toHaveBeenCalled();
	});

	it('(j) rôle Consultation → aperçu lisible, bouton absent, phrase d’explication', async () => {
		auth.authState.currentUser = { role: 'Consultation' };
		await rendre(vue());
		expect(screen.getByTestId('vat-mode-transition-table')).toBeTruthy();
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
		expect(screen.getByTestId('vat-mode-transition-read-only').textContent).toContain('Comptable ou un Administrateur');
	});
});

describe('VatModeTransitionPanel — les refus et le rejeu (AC-7)', () => {
	it('(g) 409 ALREADY_POSTED → texte, relecture, état `posted` sans bouton (mutation 5)', async () => {
		await rendre(vue());
		m.postVatModeTransition.mockRejectedValueOnce(refus('VAT_TRANSITION_ALREADY_POSTED'));
		m.getVatModeTransition.mockResolvedValueOnce(vue({ posted: posted(), proposal: null }));
		await confirmer();
		await screen.findByTestId('vat-mode-transition-posted');
		expect(screen.getByTestId('vat-mode-transition-refusal').textContent).toContain('vient d’être passée');
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
	});

	it('(g2) 409 PROPOSAL_CHANGED → phrase, relecture, nouvelle empreinte au clic suivant', async () => {
		await rendre(vue({ proposal: proposal({ fingerprint: 'v1' }) }));
		m.postVatModeTransition.mockRejectedValueOnce(refus('VAT_TRANSITION_PROPOSAL_CHANGED'));
		m.getVatModeTransition.mockResolvedValueOnce(vue({ proposal: proposal({ fingerprint: 'v2' }) }));
		await confirmer();
		await waitFor(() => expect(screen.getByTestId('vat-mode-transition-refusal').textContent).toContain('ont changé'));
		await screen.findByTestId('vat-mode-transition-confirm');
		m.postVatModeTransition.mockResolvedValueOnce(vue({ posted: posted(), proposal: null }));
		await confirmer();
		expect(m.postVatModeTransition).toHaveBeenLastCalledWith(2027, { proposalFingerprint: 'v2' });
	});

	it('(g3) 409 NOT_YET_DUE → phrase avec la date', async () => {
		await rendre(vue());
		m.postVatModeTransition.mockRejectedValueOnce(refus('VAT_TRANSITION_NOT_YET_DUE', 409, { year: 2027, entryDate: '2027-01-01' }));
		m.getVatModeTransition.mockResolvedValueOnce(vue({ blockers: ['year_not_started'] }));
		await confirmer();
		await waitFor(() => expect(screen.getByTestId('vat-mode-transition-refusal').textContent).toContain('01.01.2027'));
	});

	it('(h) VAT_PERIOD_FILED → message du serveur, relecture qui rend `period_filed` et son lien', async () => {
		await rendre(vue());
		m.postVatModeTransition.mockRejectedValueOnce(refus('VAT_PERIOD_FILED'));
		m.getVatModeTransition.mockResolvedValueOnce(vue({ blockers: ['period_filed'] }));
		await confirmer();
		await screen.findByTestId('vat-mode-transition-blocker-period_filed');
		expect(screen.getByTestId('vat-mode-transition-refusal').textContent).toContain('message serveur VAT_PERIOD_FILED');
		expect(screen.getByTestId('vat-mode-transition-blocker-link').getAttribute('href')).toBe('/vat?year=2027&period=1');
	});

	it('NOT_APPLICABLE (`not_registered_at_date`), FISCAL_YEAR_INVALID, DESIGNATED_ACCOUNT_WRONG_TYPE : message du serveur ; lien de facturation à l’Administrateur', async () => {
		for (const [code, status, details] of [
			['VAT_TRANSITION_NOT_APPLICABLE', 400, { reason: 'not_registered_at_date' }],
			['FISCAL_YEAR_INVALID', 400, {}],
			['DESIGNATED_ACCOUNT_WRONG_TYPE', 400, { rejected: [{ accountId: 3, accountNumber: '2200' }] }],
			['UN_REFUS_INCONNU', 409, {}],
		] as const) {
			const r = await rendre(vue());
			m.postVatModeTransition.mockRejectedValueOnce(refus(code, status, details));
			m.getVatModeTransition.mockResolvedValueOnce(vue());
			await confirmer();
			const n = await screen.findByTestId('vat-mode-transition-refusal');
			expect(n.textContent).toContain(`message serveur ${code}`);
			expect(!!screen.queryByTestId('vat-mode-transition-refusal-link')).toBe(code === 'DESIGNATED_ACCOUNT_WRONG_TYPE');
			r.unmount();
		}
	});

	it('le refus reste affiché jusqu’à sa fermeture (charte ME2)', async () => {
		await rendre(vue());
		m.postVatModeTransition.mockRejectedValueOnce(refus('VAT_PERIOD_FILED'));
		m.getVatModeTransition.mockResolvedValueOnce(vue());
		await confirmer();
		await screen.findByTestId('vat-mode-transition-refusal');
		await new Promise((res) => setTimeout(res, 20));
		expect(screen.getByTestId('vat-mode-transition-refusal')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('vat-mode-transition-refusal-close'));
		expect(screen.queryByTestId('vat-mode-transition-refusal')).toBeNull();
	});

	it('(i) échec réseau → relecture avant tout second `POST`, aucun renvoi automatique (mutation 6)', async () => {
		await rendre(vue());
		const relecture = differee<VatModeTransition>();
		m.postVatModeTransition.mockRejectedValueOnce(new TypeError('Failed to fetch'));
		m.getVatModeTransition.mockReturnValueOnce(relecture.promise);
		await confirmer();
		await screen.findByTestId('vat-mode-transition-loading');
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
		relecture.resolve(vue({ posted: posted(), proposal: null }));
		await screen.findByTestId('vat-mode-transition-posted');
		expect(screen.getByTestId('vat-mode-transition-refusal').textContent).toContain('n’est pas parvenue');
		expect(m.postVatModeTransition).toHaveBeenCalledTimes(1);
	});
});

// Story 87-6a2 (AC-3) — la pièce que Kesh ne re-diffère pas (87-6a1, AC-10) : signalée avant la
// confirmation (`ignored[]`) et après (`posted.redeferrals[]`), sans écriture à passer.
describe('VatModeTransitionPanel — les pièces à faire vérifier (87-6a2, AC-3)', () => {
	const TEXTE = 'Kesh ne re-diffère pas la TVA de cette facture';
	const SIGNAL = 'Des factures sont à faire vérifier';

	function lignes(): string[] {
		return screen.getAllByTestId('vat-mode-transition-to-reverse-item').map((li) => li.textContent?.trim() ?? '');
	}

	it('un code : libellé du motif, base et TVA du code et du côté, puis le texte ; signal en tête (mutation M-3a)', async () => {
		await rendre(vue({ proposal: proposal({ ignored: [signalee()] }) }));
		const item = screen.getByTestId('vat-mode-transition-ignored-item');
		expect(item.dataset.reason).toBe('redeferral_required');
		expect(item.textContent).toContain('passée au convenu par une transition');
		await waitFor(() => expect(lignes()).toEqual(['TVA-N, vente : base 100.00, TVA 8.10']));
		expect(within(item).getByTestId('vat-mode-transition-redeferral-notice').textContent).toContain(TEXTE);
		expect(screen.getByTestId('vat-mode-transition-redeferral-signal').textContent).toContain(SIGNAL);
		expect(m.listVatCodes).toHaveBeenCalledWith('2027-01-01');
	});

	it('deux codes, un code sans impôt, une acquisition à deux côtés : une ligne par (code, côté), montants servis', async () => {
		m.listVatCodes.mockResolvedValue([
			{ id: 7, code: 'TVA-N' },
			{ id: 8, code: 'TVA-R' },
			{ id: 9, code: 'EXO' },
			{ id: 10, code: 'ACQ' },
		]);
		await rendre(
			vue({
				proposal: proposal({
					ignored: [
						signalee({
							toReverse: [
								aReprendre(),
								aReprendre({ vatCodeId: 8, base: '50.00', tax: '1.30' }),
								aReprendre({ vatCodeId: 9, vatAccountId: null, base: '20.00', tax: '0.00' }),
							],
						}),
						signalee({
							kind: 'supplierInvoice',
							id: 32,
							label: 'FF-2025-032',
							// L'ordre du serveur : par (code, côté), la vente avant l'achat (`vat_transfert.rs`).
							toReverse: [
								aReprendre({ side: 'sale', vatCodeId: 10, base: '0.00', tax: '16.20' }),
								aReprendre({ side: 'purchase', vatCodeId: 10, base: '200.00', tax: '16.20' }),
							],
						}),
					],
				}),
			}),
		);
		await waitFor(() =>
			expect(lignes()).toEqual([
				'TVA-N, vente : base 100.00, TVA 8.10',
				'TVA-R, vente : base 50.00, TVA 1.30',
				'EXO, vente : base 20.00, TVA 0.00',
				'ACQ, vente : base 0.00, TVA 16.20',
				'ACQ, achat : base 200.00, TVA 16.20',
			]),
		);
		expect(screen.getAllByTestId('vat-mode-transition-redeferral-notice')).toHaveLength(2);
		expect(screen.getAllByTestId('vat-mode-transition-redeferral-signal')).toHaveLength(1);
	});

	it('année aux seules pièces signalées : le signal, rien à confirmer (aucun bouton), aucun dialogue', async () => {
		await rendre(vue({ proposal: proposal({ pieces: [], ignored: [signalee()], totals: { taxDue: '0.00', inputTax: '0.00' } }) }));
		expect(screen.getByTestId('vat-mode-transition-redeferral-signal').textContent).toContain(SIGNAL);
		expect(screen.getByTestId('vat-mode-transition-empty')).toBeTruthy();
		expect(screen.queryByTestId('vat-mode-transition-confirm')).toBeNull();
		expect(screen.queryByText(/n’est pas passée : les comptes différés/)).toBeNull();
	});

	it('les autres pièces se confirment comme avant ; une autre pièce ignorée n’allume pas le signal', async () => {
		await rendre(vue({ proposal: proposal({ ignored: [{ kind: 'invoice', id: 5, label: 'F-5', reason: 'already_deferred' }] }) }));
		expect(screen.queryByTestId('vat-mode-transition-redeferral-signal')).toBeNull();
		expect(screen.queryByTestId('vat-mode-transition-to-reverse')).toBeNull();
		expect(screen.getByTestId('vat-mode-transition-confirm').hasAttribute('disabled')).toBe(false);
	});

	it('après la confirmation : `posted.redeferrals[]` affichées, signal et texte (mutation M-3b)', async () => {
		await rendre(
			vue({
				posted: posted({
					redeferrals: [
						{ kind: 'invoice', id: 31, label: 'F-2025-031', reason: 'redeferral_required', toReverse: [aReprendre({ tax: '4.05', base: '50.00' })] },
					],
				}),
				proposal: null,
			}),
		);
		const bloc = screen.getByTestId('vat-mode-transition-redeferrals');
		expect(within(bloc).getByTestId('vat-mode-transition-redeferral-signal').textContent).toContain(SIGNAL);
		expect(within(bloc).getByTestId('vat-mode-transition-redeferral-item').textContent).toContain('F-2025-031');
		await waitFor(() => expect(lignes()).toEqual(['TVA-N, vente : base 50.00, TVA 4.05']));
		expect(within(bloc).getByTestId('vat-mode-transition-redeferral-notice').textContent).toContain(TEXTE);
	});

	it('après la confirmation sans pièce signalée (`[]`, ou champ absent d’un serveur antérieur) : rien', async () => {
		for (const p of [posted({ redeferrals: [] }), posted()]) {
			const r = await rendre(vue({ posted: p, proposal: null }));
			expect(screen.queryByTestId('vat-mode-transition-redeferrals')).toBeNull();
			r.unmount();
		}
	});

	it('`toReverse` vide : le texte seul, sans liste', async () => {
		await rendre(vue({ proposal: proposal({ ignored: [signalee({ toReverse: [] })] }) }));
		expect(screen.queryByTestId('vat-mode-transition-to-reverse')).toBeNull();
		expect(screen.getByTestId('vat-mode-transition-redeferral-notice').textContent).toContain(TEXTE);
	});
});
