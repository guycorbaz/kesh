/**
 * La liste des règlements et son bouton d'annulation — Story 25-3-a-1 (#414).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import InvoiceSettlements from './InvoiceSettlements.svelte';
import type { InvoiceSettlementResponse } from './invoices.types';

function s(partial: Partial<InvoiceSettlementResponse> & { id: number }): InvoiceSettlementResponse {
	return {
		journalEntryId: 100 + partial.id,
		amount: '40.00',
		settledOn: '2026-03-05',
		settlementType: 'internal_account',
		writeOffNature: null,
		feeAmount: '0.00',
		cancellable: true,
		cancelBlockedBy: null,
		cancelBlockedLabel: null,
		cancelBlockedDocumentId: null,
		...partial,
	};
}

afterEach(() => cleanup());

describe('InvoiceSettlements', () => {
	it('rien à afficher sans règlement (mutation : titre vide affiché)', () => {
		const { queryByTestId } = render(InvoiceSettlements, {
			settlements: [],
			canManage: true,
			onCancel: vi.fn(),
		});
		expect(queryByTestId('invoice-settlements')).toBeNull();
	});

	it('une ligne par règlement, avec le lien vers son écriture', () => {
		const { getAllByTestId, container } = render(InvoiceSettlements, {
			settlements: [s({ id: 1 }), s({ id: 2, settlementType: 'bank_transfer' })],
			canManage: true,
			onCancel: vi.fn(),
		});
		expect(getAllByTestId('invoice-settlement-row')).toHaveLength(2);
		expect(container.querySelector('a[href="/journal-entries/101"]')).not.toBeNull();
		expect(container.textContent).toContain('Virement bancaire');
	});

	it('annulable + droit d’écriture ⇒ le bouton, qui remonte le règlement (mutation : mauvais règlement)', async () => {
		const onCancel = vi.fn();
		const cible = s({ id: 7 });
		const { getByTestId } = render(InvoiceSettlements, {
			settlements: [cible],
			canManage: true,
			onCancel,
		});
		await fireEvent.click(getByTestId('invoice-settlement-cancel'));
		expect(onCancel).toHaveBeenCalledWith(cible);
	});

	it('sans droit d’écriture ⇒ pas de bouton (mutation : `canManage` ignoré)', () => {
		const { queryByTestId } = render(InvoiceSettlements, {
			settlements: [s({ id: 1 })],
			canManage: false,
			onCancel: vi.fn(),
		});
		expect(queryByTestId('invoice-settlement-cancel')).toBeNull();
	});

	it('non annulable ⇒ le MOTIF à la place du bouton, pour chaque code (mutation : bouton affiché qui échouerait)', () => {
		const cas: [InvoiceSettlementResponse['cancelBlockedBy'], string][] = [
			['INVOICE_CREDITED', 'reste ouvert au compte débiteurs'],
			['FISCAL_YEAR_CLOSED', "en commençant par le plus récent"],
			// Story 15-1a2-0 — extrait PROPRE au texte neuf (celui de l'exercice
			// clos porte déjà « en commençant par le plus récent »).
			['LETTERING_ALL_LINES_IN_CLOSED_PERIODS', 'toutes les lignes de ce lettrage'],
			['MATCHED_BANK_TRANSACTION', 'annulez d\'abord le rapprochement'],
			['ACCOUNT_ARCHIVED', '(1000)'],
			['FISCAL_YEAR_INVALID', 'Aucun exercice ouvert'],
		];
		for (const [code, extrait] of cas) {
			const { queryByTestId, getByTestId } = render(InvoiceSettlements, {
				settlements: [
					s({ id: 1, cancellable: false, cancelBlockedBy: code, cancelBlockedLabel: '1000' }),
				],
				canManage: true,
				onCancel: vi.fn(),
			});
			expect(queryByTestId('invoice-settlement-cancel')).toBeNull();
			expect(getByTestId('invoice-settlement-cancel-blocked').textContent).toContain(extrait);
			cleanup();
		}
	});

	// Story 63-1 (#1752, AC-13) — l'annulation est datée du règlement : sous la borne du
	// verrou, le motif remplace le bouton, borne en date suisse (mutation : bouton affiché
	// qui échouerait au clic en `400 PERIOD_LOCKED`, ou borne ignorée).
	it('période verrouillée ⇒ le motif et la borne à la place du bouton', () => {
		const { queryByTestId, getByTestId } = render(InvoiceSettlements, {
			settlements: [
				s({
					id: 1,
					cancellable: false,
					cancelBlockedBy: 'PERIOD_LOCKED',
					cancelBlockedLabel: '2026-03-31',
				}),
			],
			canManage: true,
			onCancel: vi.fn(),
		});
		expect(queryByTestId('invoice-settlement-cancel')).toBeNull();
		const motif = getByTestId('invoice-settlement-cancel-blocked').textContent ?? '';
		expect(motif).toContain('Cette écriture est dans une période verrouillée');
		expect(motif).toContain("verrouillée jusqu'au 31.03.2026 inclus.");
	});

	it('rapproché ⇒ bouton « Annuler le rapprochement » qui remonte la TRANSACTION nommée (Story 25-3-b ; mutation : identifiant du règlement remonté)', async () => {
		const onCancelReconciliation = vi.fn();
		const { getByTestId } = render(InvoiceSettlements, {
			settlements: [
				s({
					id: 1,
					cancellable: false,
					cancelBlockedBy: 'MATCHED_BANK_TRANSACTION',
					cancelBlockedDocumentId: 77,
				}),
			],
			canManage: true,
			onCancel: vi.fn(),
			onCancelReconciliation,
		});
		await fireEvent.click(getByTestId('invoice-settlement-cancel-reconciliation'));
		expect(onCancelReconciliation).toHaveBeenCalledWith(77);
	});

	it('le bouton du rapprochement : seulement pour ce motif, et avec le droit d’écriture (mutation : autre motif, ou `canManage` ignoré)', () => {
		const autre = render(InvoiceSettlements, {
			settlements: [
				s({ id: 1, cancellable: false, cancelBlockedBy: 'FISCAL_YEAR_CLOSED' }),
			],
			canManage: true,
			onCancel: vi.fn(),
			onCancelReconciliation: vi.fn(),
		});
		expect(autre.queryByTestId('invoice-settlement-cancel-reconciliation')).toBeNull();
		cleanup();
		const lecture = render(InvoiceSettlements, {
			settlements: [
				s({
					id: 1,
					cancellable: false,
					cancelBlockedBy: 'MATCHED_BANK_TRANSACTION',
					cancelBlockedDocumentId: 77,
				}),
			],
			canManage: false,
			onCancel: vi.fn(),
			onCancelReconciliation: vi.fn(),
		});
		expect(lecture.queryByTestId('invoice-settlement-cancel-reconciliation')).toBeNull();
	});

	// Story 25-4-d2b (#490) — un solde se nomme par sa nature et s'annule comme tel.
	it('un solde affiche sa nature et « Annuler le solde » (mutation : libellé binaire)', () => {
		const { getByTestId } = render(InvoiceSettlements, {
			props: {
				settlements: [s({ id: 9, settlementType: 'write_off', writeOffNature: 'discount' })],
				canManage: true,
				onCancel: vi.fn(),
			},
		});
		expect(getByTestId('invoice-settlement-mode').textContent).toContain('Solde — Escompte accordé');
		expect(getByTestId('invoice-settlement-cancel').textContent).toContain('Annuler le solde');
	});
});

// Story v0171 (#879) — la date d'un règlement en forme suisse. Mutation M5 : retirer
// `formatSwissDate` du site `settledOn` rougit ce test.
describe('InvoiceSettlements — date (v0171)', () => {
	it('`2026-03-05` s’affiche `05.03.2026`', () => {
		const { getByTestId } = render(InvoiceSettlements, {
			settlements: [s({ id: 1 })],
			canManage: true,
			onCancel: vi.fn(),
		});
		const date = getByTestId('invoice-settlement-date');
		expect(date.textContent?.trim()).toBe('05.03.2026');
		expect(getByTestId('invoice-settlement-row').textContent).not.toContain('2026-03-05');
	});
});
