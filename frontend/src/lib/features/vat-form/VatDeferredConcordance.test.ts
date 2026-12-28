// Story 87-3b (AC-9 à AC-11) — le bloc « Comptes différés » de la concordance, et le signal d'une
// transition proposée non passée. Les lettres (a) à (i) sont celles des tests prescrits.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { concordance } from './vat-concordance.test-helper';
import { differee } from './vat-form.test-helper';
import type { DeferredConcordance, VatConcordance } from './vat-concordance.types';
import { piece, posted, proposal, vue } from '$lib/features/vat-mode-transition/vat-mode-transition.test-helper';
import type { VatModeTransition } from '$lib/features/vat-mode-transition/vat-mode-transition.types';

const m = vi.hoisted(() => ({
	getVatConcordance: vi.fn(),
	getVatModeTransition: vi.fn(),
	resolveLinkPeriod: vi.fn(),
}));
vi.mock('./vat-concordance.api', () => ({ getVatConcordance: m.getVatConcordance }));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/vat-mode-transition/vat-mode-transition.api', () => ({
	getVatModeTransition: m.getVatModeTransition,
	postVatModeTransition: vi.fn(),
}));
const auth = vi.hoisted(() => ({ authState: { currentUser: { role: 'Comptable' } as { role: string } | null } }));
vi.mock('$lib/app/stores/auth.svelte', () => auth);

import VatConcordanceSection from './VatConcordanceSection.svelte';
import VatDeferredConcordance from './VatDeferredConcordance.svelte';

function bloc(p: Partial<DeferredConcordance> = {}): DeferredConcordance {
	return {
		asOf: '2027-03-31',
		status: 'discrepancies',
		accounts: [
			{ accountId: 41, number: '2210', name: 'TVA différée', balance: '-50.00', openPieces: '-40.00', difference: '-7.00' },
			{ accountId: 42, number: '1175', name: 'Impôt préalable différé', balance: '0.00', openPieces: '0.00', difference: '0.00' },
		],
		discrepancies: [
			{ kind: 'unattributed_line', accountId: 41, amount: '-4.00', entryId: 900, lineId: 901, entryNumber: 7, fiscalYearName: 'Exercice 2027' },
			{
				kind: 'closed_piece_remaining',
				accountId: 41,
				amount: '-3.00',
				pieces: [{ kind: 'invoice', id: 12, label: 'F-2026-012' }, { kind: 'supplierInvoice', id: 13 }],
			},
		],
		...p,
	};
}

const pasDeTransition: VatModeTransition = vue({ direction: null, reason: 'same_consideration', proposal: null });

beforeEach(() => {
	m.getVatConcordance.mockReset();
	m.getVatModeTransition.mockReset();
	m.getVatModeTransition.mockResolvedValue(pasDeTransition);
});

function rendreBloc(d: DeferredConcordance, period = 2) {
	return render(VatDeferredConcordance, {
		deferredAccounts: d,
		year: 2027,
		period,
		from: '2027-04-01',
		to: '2027-06-30',
	});
}

describe('VatDeferredConcordance — dans la section', () => {
	it('(a) réponse sans `deferredAccounts` (serveur antérieur, année en reçu) → rien, sans planter (mutation 9)', async () => {
		m.getVatConcordance.mockResolvedValue(concordance());
		render(VatConcordanceSection, { year: 2027, period: 2 });
		await screen.findByTestId('vat-concordance-status');
		expect(screen.queryByTestId('vat-concordance-deferred')).toBeNull();
		expect(m.getVatModeTransition).not.toHaveBeenCalled();
	});

	it('ordre des blocs : résumé, statut, comptes lus, avis désignés, comptes différés, écarts, écritures de décompte écartées, aide', async () => {
		const base = concordance();
		const data: VatConcordance = {
			...base,
			designatedAccountMismatches: [{ side: 'taxDue', designatedAccountId: 30, roleAccountId: 22 }],
			settlementEntries: [
				{
					entryId: 77,
					entryNumber: 7,
					entryDate: '2027-04-10',
					state: 'live',
					settledVatReturn: { year: 2027, period: 1, periodicity: 'quarterly', kind: 'initial', vatReturnId: 3 },
					effectTaxDue: '0.00',
					effectInputTax: '0.00',
				},
			],
			deferredAccounts: bloc(),
		};
		m.getVatConcordance.mockResolvedValue(data);
		render(VatConcordanceSection, { year: 2027, period: 2 });
		await screen.findByTestId('vat-concordance-deferred');
		const ordre = [
			'vat-concordance-summary',
			'vat-concordance-status',
			'vat-concordance-accounts',
			'vat-concordance-designated',
			'vat-concordance-deferred',
			'vat-concordance-table',
			'vat-concordance-settlement-entries',
			'vat-concordance-uncoded-help',
		].map((t) => screen.getByTestId(t));
		for (let i = 1; i < ordre.length; i++) {
			expect(ordre[i - 1].compareDocumentPosition(ordre[i]) & Node.DOCUMENT_POSITION_FOLLOWING, `${i}`).toBeTruthy();
		}
	});

	it('(h) une réponse tardive d’une autre période est ignorée (héritée de la section)', async () => {
		const premiere = differee<VatConcordance>();
		const seconde = differee<VatConcordance>();
		m.getVatConcordance.mockReturnValueOnce(premiere.promise).mockReturnValueOnce(seconde.promise);
		const r = render(VatConcordanceSection, { year: 2027, period: 2 });
		await r.rerender({ year: 2027, period: 3 });
		seconde.resolve(concordance({ deferredAccounts: bloc({ status: 'balanced', discrepancies: [] }) }));
		await screen.findByTestId('vat-concordance-deferred');
		premiere.resolve(concordance({ deferredAccounts: bloc() }));
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('vat-concordance-deferred').dataset.status).toBe('balanced');
	});
});

describe('VatDeferredConcordance — le bloc', () => {
	it('(b) `balanced` → phrase, date, aucun tableau d’écarts', async () => {
		rendreBloc(bloc({ status: 'balanced', discrepancies: [] }));
		expect(screen.getByTestId('vat-concordance-deferred-status').textContent).toContain('s’explique par les pièces ouvertes');
		expect(screen.getByTestId('vat-concordance-deferred-as-of').textContent).toContain('31.03.2027');
		expect(screen.queryByTestId('vat-concordance-deferred-discrepancies')).toBeNull();
	});

	it('(c) écarts : différence = celle de la réponse (non `balance − openPieces`), pied = somme des `amount` (mutation 8)', async () => {
		rendreBloc(bloc());
		// balance − openPieces vaudrait -10.00 : la réponse dit -7.00.
		expect(screen.getByTestId('vat-concordance-deferred-difference-41').textContent).toContain('-7.00');
		expect(screen.getByTestId('vat-concordance-deferred-difference-41').textContent).not.toContain('-10.00');
		expect(screen.getByTestId('vat-concordance-deferred-sum-41').textContent).toContain('-7.00');
		expect(screen.getAllByTestId('vat-concordance-deferred-discrepancy')).toHaveLength(2);
		expect(screen.getByTestId('vat-concordance-deferred-entry-0').getAttribute('href')).toBe('/journal-entries/900?lineId=901');
		expect(screen.getByTestId('vat-concordance-deferred-status').textContent).toContain('Écarts à examiner');
		const pieces = screen.getAllByTestId('vat-concordance-deferred-discrepancy')[1];
		expect(pieces.querySelector('a[href="/invoices/12"]')).toBeTruthy();
		// Les numéros servis (revue P1, M-1) : l'écriture et son exercice, la pièce ; sans numéro, le genre,
		// jamais un identifiant interne.
		expect(screen.getByTestId('vat-concordance-deferred-entry-0').textContent).toBe('n° 7 (Exercice 2027)');
		expect(pieces.textContent?.replace(/\s+/g, ' ')).toContain('Facture client F-2026-012, Facture fournisseur');
		expect(screen.getByTestId('vat-concordance-deferred-discrepancies').textContent).not.toContain('#');
	});

	it('(e-bis) `remaining_after_transition` → son libellé (87-6a1, revue P1, M-3)', async () => {
		rendreBloc(bloc({ discrepancies: [{ kind: 'remaining_after_transition', accountId: 41, amount: '-7.00' }] }));
		expect(screen.getByTestId('vat-concordance-deferred-kind').textContent).toBe(
			'TVA restée au compte différé dans une année en contre-prestations convenues, que le décompte ne compte qu’au règlement de la pièce',
		);
	});

	it('(e) genre inconnu → code brut', async () => {
		rendreBloc(bloc({ discrepancies: [{ kind: 'nouveau_genre', accountId: 41, amount: '-1.00' }] }));
		expect(screen.getByTestId('vat-concordance-deferred-kind').textContent).toBe('nouveau_genre');
	});

	it('(f) 1 500 écarts, tous rendus', { timeout: 60000 }, async () => {
		const discrepancies = Array.from({ length: 1500 }, () => ({ kind: 'unattributed_line', accountId: 41, amount: '-0.01' }));
		rendreBloc(bloc({ discrepancies }));
		expect(screen.getAllByTestId('vat-concordance-deferred-discrepancy')).toHaveLength(1500);
		expect(screen.getByTestId('vat-concordance-deferred-sum-41').textContent).toContain('-15.00');
	});

	it('(g) texte rendu comme texte, jamais en HTML', async () => {
		rendreBloc(bloc({ accounts: [{ accountId: 41, number: '2210', name: '<b>x</b>', balance: '0.00', openPieces: '0.00', difference: '0.00' }] }));
		expect(screen.getByTestId('vat-concordance-deferred').querySelector('b')).toBeNull();
		expect(screen.getByTestId('vat-concordance-deferred').textContent).toContain('<b>x</b>');
	});

	it('(i) le lien de compte porte les bornes reçues en props, telles quelles', async () => {
		rendreBloc(bloc());
		const lien = await screen.findByTestId('vat-concordance-deferred-account-41');
		expect(lien.getAttribute('href')).toContain('2027-04-01');
		expect(lien.getAttribute('href')).toContain('2027-06-30');
	});
});

describe('VatDeferredConcordance — le signal de la transition (AC-10)', () => {
	it('(d) bloc équilibré + transition proposée → phrase et lien sans fragment (mutation 12)', async () => {
		m.getVatModeTransition.mockResolvedValue(vue());
		rendreBloc(bloc({ status: 'balanced', discrepancies: [] }));
		const lien = await screen.findByTestId('vat-concordance-deferred-transition-link');
		expect(m.getVatModeTransition).toHaveBeenCalledWith(2027);
		expect(lien.getAttribute('href')).toBe('/vat?year=2027&period=1');
		expect(lien.getAttribute('href')).not.toContain('#');
	});

	it('(d) avec écarts aussi ; à la période 1, le clic fait défiler le panneau', async () => {
		m.getVatModeTransition.mockResolvedValue(vue());
		const panneau = document.createElement('section');
		panneau.id = 'vat-mode-transition';
		const defile = vi.fn();
		panneau.scrollIntoView = defile;
		document.body.appendChild(panneau);
		rendreBloc(bloc(), 1);
		await fireEvent.click(await screen.findByTestId('vat-concordance-deferred-transition-link'));
		expect(defile).toHaveBeenCalled();
		panneau.remove();
	});

	it('Story 87-6a2, 87-7b1 — année aux seules pièces ignorées → aucun signal à la concordance', async () => {
		const ignoree = { kind: 'invoice', id: 5, label: 'F-5', reason: 'already_deferred' };
		// Revue de code P1 (L-6) : la sonde positive d'abord — la même année avec une pièce à confirmer en
		// plus affiche le signal ; l'absence qui suit ne peut donc pas venir d'une lecture qui n'a pas abouti.
		m.getVatModeTransition.mockResolvedValueOnce(
			vue({ proposal: proposal({ pieces: [piece()], ignored: [ignoree] }) }),
		);
		const temoin = rendreBloc(bloc({ status: 'balanced', discrepancies: [] }));
		expect(await screen.findByTestId('vat-concordance-deferred-transition')).toBeTruthy();
		temoin.unmount();
		m.getVatModeTransition.mockClear();

		let lue = false;
		m.getVatModeTransition.mockImplementationOnce(() => {
			lue = true;
			return Promise.resolve(vue({ proposal: proposal({ pieces: [], ignored: [ignoree], totals: { taxDue: '0.00', inputTax: '0.00' } }) }));
		});
		rendreBloc(bloc({ status: 'balanced', discrepancies: [] }));
		await waitFor(() => expect(lue).toBe(true));
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('vat-concordance-deferred-accounts')).toBeTruthy();
		expect(screen.queryByTestId('vat-concordance-deferred-transition')).toBeNull();
		expect(screen.queryByText(/n’est pas passée : les comptes différés/)).toBeNull();
	});

	it('(d) `posted`, `not_applicable`, proposée sans pièce, lecture en erreur → rien ; le bloc reste intact', async () => {
		for (const lecture of [
			() => Promise.resolve(vue({ posted: posted(), proposal: null })),
			() => Promise.resolve(pasDeTransition),
			() => Promise.resolve(vue({ proposal: { fingerprint: 'f', pieces: [], ignored: [], totals: { taxDue: '0.00', inputTax: '0.00' } } })),
			() => Promise.reject({ status: 500, code: 'INTERNAL', message: 'x' }),
		]) {
			m.getVatModeTransition.mockImplementationOnce(lecture);
			const v = rendreBloc(bloc());
			await waitFor(() => expect(m.getVatModeTransition).toHaveBeenCalled());
			await new Promise((res) => setTimeout(res, 0));
			expect(screen.queryByTestId('vat-concordance-deferred-transition')).toBeNull();
			expect(screen.getByTestId('vat-concordance-deferred-accounts')).toBeTruthy();
			v.unmount();
			m.getVatModeTransition.mockClear();
		}
	});
});
