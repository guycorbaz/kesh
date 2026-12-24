// Story tva4b-5 (C-5-17, revue de code P1, L-7) — le signal partagé « ce décompte a changé » d'un
// panneau à l'autre : un geste réussi dans le panneau de comptabilisation fait relire celui du
// paiement du même décompte, et inversement ; le panneau d'un autre décompte ne relit rien. Sans le
// signal, le prochain envoi de l'autre panneau porterait une `version` périmée (409).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	getSettlement: vi.fn(),
	settle: vi.fn(),
	cancel: vi.fn(),
	read: vi.fn(),
	setPayment: vi.fn(),
	proposal: vi.fn(),
}));

vi.mock('./vat-return-settlement.api', () => ({
	getVatSettlement: m.getSettlement,
	settleVatReturn: m.settle,
	cancelVatSettlement: m.cancel,
	getVatPaymentProposal: m.proposal,
	setVatReturnPayment: m.setPayment,
	readVatReturnPayment: m.read,
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn().mockResolvedValue([]) }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
}));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec({})(k, f, a),
		i18nLocale: () => 'fr-CH',
	};
});

import VatReturnSettlementPanel from './VatReturnSettlementPanel.svelte';
import VatReturnPaymentPanel from './VatReturnPaymentPanel.svelte';
import { depose, vueComptabilisee, vueProposee } from './vat-returns.test-helper';

const onStale = vi.fn();

/** Les appels du mock `f` portant le décompte `id`. */
const appelsPour = (f: ReturnType<typeof vi.fn>, id: number) => f.mock.calls.filter((c) => c[0] === id).length;

function monter() {
	const reglement = render(VatReturnSettlementPanel, { returnId: 8, canWrite: true, onStale });
	const paiement = render(VatReturnPaymentPanel, { returnId: 8, canWrite: true, onStale });
	const autre = render(VatReturnPaymentPanel, { returnId: 9, canWrite: true, onStale });
	return { reglement: within(reglement.container), paiement: within(paiement.container), autre: within(autre.container) };
}

beforeEach(() => {
	for (const f of [m.getSettlement, m.settle, m.cancel, m.read, m.setPayment, m.proposal, onStale]) f.mockReset();
	m.read.mockImplementation((id: number) => Promise.resolve(depose({ id, version: 9, paymentStatus: 'open', paymentDueDate: '2025-08-29' })));
});

describe('C-5-17 — le signal partagé entre les deux panneaux', () => {
	it('annuler la comptabilisation fait relire le panneau du paiement du même décompte, et lui seul', async () => {
		m.getSettlement.mockResolvedValueOnce(vueComptabilisee({}, 6)).mockResolvedValue(vueProposee({}, 7));
		m.cancel.mockResolvedValue({ vatReturn: {}, reversalEntry: { id: 502, number: 43, date: '2025-06-30' } });
		const p = monter();
		await p.paiement.findByTestId('vat-return-payment-status');
		await p.autre.findByTestId('vat-return-payment-status');
		const lu8 = appelsPour(m.read, 8);
		const lu9 = appelsPour(m.read, 9);
		await fireEvent.click(await p.reglement.findByTestId('vat-return-settlement-cancel'));
		// La confirmation est un dialogue rendu hors du conteneur (portail) : cherchée dans le document.
		await fireEvent.click(await screen.findByTestId('vat-return-settlement-cancel-confirm'));
		await waitFor(() => expect(m.cancel).toHaveBeenCalledWith(8, 6));
		await waitFor(() => expect(appelsPour(m.read, 8)).toBeGreaterThan(lu8));
		expect(appelsPour(m.read, 9)).toBe(lu9);
	});

	it('enregistrer la référence et le montant fait relire le panneau de comptabilisation', async () => {
		m.getSettlement.mockResolvedValue(vueProposee({}, 9));
		m.setPayment.mockResolvedValue({ ...depose({ version: 10, paymentStatus: 'open', paymentDueDate: '2025-08-29' }), notices: [] });
		const p = monter();
		await p.reglement.findByTestId('vat-return-settlement-pending');
		const lus = appelsPour(m.getSettlement, 8);
		await fireEvent.click(await p.paiement.findByTestId('vat-return-payment-edit'));
		await fireEvent.input(p.paiement.getByTestId('vat-return-payment-amount'), { target: { value: '338.85' } });
		await fireEvent.click(p.paiement.getByTestId('vat-return-payment-direction-payment'));
		await fireEvent.click(p.paiement.getByTestId('vat-return-payment-save'));
		await waitFor(() => expect(m.setPayment).toHaveBeenCalled());
		await waitFor(() => expect(appelsPour(m.getSettlement, 8)).toBeGreaterThan(lus));
	});
});
