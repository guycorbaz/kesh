// Story tva4b-5 (AC-8 à AC-14) — le panneau de paiement d'un décompte déposé : lecture (montant
// calculé, référence RF groupée, montant confirmé, statut, échéance servie), formulaire en place
// (sens, montant positif, référence facultative), corps du PUT signé, proposition du PDF (valeur
// absolue, sens par `direction`, ambigu, rien trouvé), refus sous les champs, payé en lecture seule.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	read: vi.fn(),
	setPayment: vi.fn(),
	proposal: vi.fn(),
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
	messages: {} as Record<string, string>,
}));

vi.mock('./vat-return-settlement.api', () => ({
	getVatSettlement: vi.fn(),
	settleVatReturn: vi.fn(),
	cancelVatSettlement: vi.fn(),
	getVatPaymentProposal: m.proposal,
	setVatReturnPayment: m.setPayment,
	readVatReturnPayment: m.read,
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: m.notifySuccess,
	notifyError: m.notifyError,
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
}));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec(m.messages)(k, f, a),
		i18nLocale: () => 'fr-CH',
	};
});

import VatReturnPaymentPanel from './VatReturnPaymentPanel.svelte';
import { depose, differee, erreur, propositionDePaiement } from './vat-returns.test-helper';
import type { VatReturnDetail } from './vat-returns.types';

const onStale = vi.fn();

/** Un décompte déposé, ouvert, sans référence ni montant confirmé ; échéance servie. */
function ouvert(p: Partial<VatReturnDetail> = {}): VatReturnDetail {
	return depose({
		version: 9,
		paymentStatus: 'open',
		paymentDueDate: '2025-08-29',
		interestFrom: null,
		paymentEntryId: null,
		settlementEntryId: null,
		// Déposé, effectif, non comptabilisé : le serveur dit le geste ouvert (revue de code P2, M1).
		settlementPending: true,
		...p,
	});
}

function rendre(p: { canWrite?: boolean; readOnly?: boolean; returnId?: number } = {}) {
	return render(VatReturnPaymentPanel, {
		returnId: p.returnId ?? 8,
		canWrite: p.canWrite ?? true,
		readOnly: p.readOnly ?? false,
		onStale,
	});
}

const espaces = (t: string | null | undefined) => (t ?? '').replace(/\s+/g, ' ');
const panneau = () => screen.getByTestId('vat-return-payment');
const enregistrer = () => screen.getByTestId('vat-return-payment-save') as HTMLButtonElement;

async function ouvrirLeFormulaire() {
	await fireEvent.click(await screen.findByTestId('vat-return-payment-edit'));
	await screen.findByTestId('vat-return-payment-form');
}

async function saisir(testId: string, value: string) {
	await fireEvent.input(screen.getByTestId(testId), { target: { value } });
}

async function sens(v: 'payment' | 'refund') {
	await fireEvent.click(screen.getByTestId(`vat-return-payment-direction-${v}`));
}

beforeEach(() => {
	for (const f of [m.read, m.setPayment, m.proposal, m.notifySuccess, m.notifyError, onStale]) f.mockReset();
	m.messages = {};
	m.read.mockResolvedValue(ouvert());
});

describe('AC-8 — lecture', () => {
	it('lit le détail ; montant calculé, référence et montant non saisis, statut, échéance', async () => {
		rendre();
		await screen.findByTestId('vat-return-payment-status');
		expect(m.read).toHaveBeenCalledWith(8);
		const t = espaces(panneau().textContent);
		expect(t).toContain('338.89 à payer à l’AFC');
		expect(screen.getByTestId('vat-return-payment-rf-value').textContent).toContain('non saisie');
		expect(screen.getByTestId('vat-return-payment-amount-value').textContent).toContain('non saisi');
		expect(screen.getByTestId('vat-return-payment-due').textContent).toContain('29.08.2025');
	});

	it('référence groupée par quatre, valeur entière en data-value ; montant confirmé', async () => {
		m.read.mockResolvedValue(ouvert({ rfReference: 'RF18539007547034', amountDue: '338.85' }));
		rendre();
		const rf = await screen.findByTestId('vat-return-payment-rf-value');
		expect(rf.textContent).toContain('RF18 5390 0754 7034');
		expect(rf.getAttribute('data-value')).toBe('RF18539007547034');
		expect(espaces(screen.getByTestId('vat-return-payment-amount-value').textContent)).toContain('338.85 à payer à l’AFC');
	});

	it('rectificatif : le montant calculé est étiqueté « total de la période »', async () => {
		m.read.mockResolvedValue(ouvert({ kind: 'correction', revision: 2 }));
		rendre();
		const c = await screen.findByTestId('vat-return-payment-computed');
		expect(espaces(c.textContent)).toContain('total de la période : le montant du rectificatif est l’écart avec la version remplacée');
	});

	it('paymentDueDate nul : initial (montant nul), concordance (Q-5-1), concordance nothing_due, rectificatif nothing_due', async () => {
		const NUL = 'Aucune échéance : le montant à payer ou à recevoir est nul.';
		const AFC = 'L’AFC fixe l’échéance du solde de la concordance dans sa facture.';
		const cas: [Partial<VatReturnDetail>, string, string][] = [
			[{ kind: 'initial', paymentStatus: 'nothing_due', paymentDueDate: null }, NUL, AFC],
			[{ kind: 'annual', period: 0, paymentStatus: 'open', paymentDueDate: null }, AFC, NUL],
			[{ kind: 'annual', period: 0, paymentStatus: 'nothing_due', paymentDueDate: null }, NUL, AFC],
			[{ kind: 'correction', paymentStatus: 'nothing_due', paymentDueDate: null, computedAmountDue: '500.00' }, NUL, AFC],
		];
		for (const [p, oui, non] of cas) {
			m.read.mockResolvedValue(ouvert(p));
			const r = rendre();
			const due = await screen.findByTestId('vat-return-payment-due');
			expect(due.textContent).toContain(oui);
			expect(due.textContent).not.toContain(non);
			r.unmount();
		}
	});

	it('payé : le lien vers l’écriture de paiement', async () => {
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'paid', paymentEntryId: 610, amountDue: '338.85' }));
		rendre();
		const lien = await screen.findByTestId('vat-return-payment-entry');
		expect(lien.getAttribute('href')).toBe('/journal-entries/610');
	});

	it('une réponse tardive d’un returnId précédent est ignorée', async () => {
		const vieille = differee<VatReturnDetail>();
		m.read.mockReturnValueOnce(vieille.promise).mockResolvedValueOnce(ouvert({ rfReference: 'RF18539007547034' }));
		const r = rendre({ returnId: 7 });
		await r.rerender({ returnId: 8, canWrite: true, readOnly: false, onStale });
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-rf-value').textContent).toContain('RF18'));
		vieille.resolve(ouvert({ rfReference: null }));
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('vat-return-payment-rf-value').textContent).toContain('RF18');
	});
});

describe('AC-9 — saisir la référence et le montant', () => {
	it('paiement : corps exact, référence rognée, toast, notices par leur message, onStale', async () => {
		m.setPayment.mockResolvedValue({
			...ouvert({ version: 10, rfReference: 'RF18539007547034', amountDue: '338.85' }),
			notices: [{ code: 'VAT_AMOUNT_DUE_DIFFERS', params: {}, message: 'Écart de 0.04.' }],
		});
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-rf', '  RF18 5390 0754 7034 ');
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() =>
			expect(m.setPayment).toHaveBeenCalledWith(8, { version: 9, rfReference: 'RF18 5390 0754 7034', amountDue: '338.85' }),
		);
		await waitFor(() => expect(screen.queryByTestId('vat-return-payment-form')).toBeNull());
		expect(m.notifySuccess).toHaveBeenCalledWith('Référence et montant enregistrés.');
		expect(screen.getByTestId('vat-return-payment-notices').textContent).toContain('Écart de 0.04.');
		expect(onStale).toHaveBeenCalled();
	});

	it('revue P2 (issue 15) : le montant prérempli est montré à deux décimales, le montant envoyé ne change pas', async () => {
		m.read.mockResolvedValue(ouvert({ rfReference: null, amountDue: '-338.8500' }));
		m.setPayment.mockResolvedValue({ ...ouvert({ version: 10 }), notices: [] });
		rendre();
		await ouvrirLeFormulaire();
		expect((screen.getByTestId('vat-return-payment-amount') as HTMLInputElement).value).toBe('338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(m.setPayment).toHaveBeenCalledWith(8, { version: 9, rfReference: null, amountDue: '-338.85' }));
	});

	it('remboursement « 1’250.50 » à recevoir → "-1250.50" ; référence vide → null', async () => {
		m.setPayment.mockResolvedValue({ ...ouvert({ version: 10 }), notices: [] });
		rendre();
		await ouvrirLeFormulaire();
		await sens('refund');
		await saisir('vat-return-payment-amount', "1'250.50");
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(m.setPayment).toHaveBeenCalledWith(8, { version: 9, rfReference: null, amountDue: '-1250.50' }));
	});

	it('garde-fous : montant vide, ambigu ou illisible bloque ; la référence vide ne bloque pas', async () => {
		rendre();
		await ouvrirLeFormulaire();
		expect(enregistrer().disabled).toBe(true);
		await saisir('vat-return-payment-amount', '1.234');
		expect(enregistrer().disabled).toBe(true);
		expect(screen.getByTestId('vat-return-payment-amount-problem')).toBeTruthy();
		await saisir('vat-return-payment-amount', 'abc');
		expect(enregistrer().disabled).toBe(true);
		await saisir('vat-return-payment-amount', '338.85');
		expect(enregistrer().disabled).toBe(false);
	});

	it('aucun écart calculé à la frappe : un montant lisible ne change aucun texte du panneau (C-5-7, mutation 10)', async () => {
		rendre();
		await ouvrirLeFormulaire();
		const avant = espaces(panneau().textContent);
		await saisir('vat-return-payment-amount', '338.85');
		expect(enregistrer().disabled).toBe(false);
		expect(espaces(panneau().textContent)).toBe(avant);
	});

	it('rectificatif sans montant confirmé : aucun sens prérempli, Enregistrer inactif tant qu’il n’est pas choisi', async () => {
		m.read.mockResolvedValue(ouvert({ kind: 'correction', revision: 2 }));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '20.00');
		expect(enregistrer().disabled).toBe(true);
		await sens('payment');
		expect(enregistrer().disabled).toBe(false);
	});

	it('sens par défaut : le signe du montant confirmé (remboursement)', async () => {
		m.read.mockResolvedValue(ouvert({ amountDue: '-40.00' }));
		rendre();
		await fireEvent.click(await screen.findByTestId('vat-return-payment-edit'));
		expect((screen.getByTestId('vat-return-payment-direction-refund') as HTMLInputElement).checked).toBe(true);
		expect((screen.getByTestId('vat-return-payment-amount') as HTMLInputElement).value).toBe('40.00');
	});

	it('Annuler referme sans rien écrire', async () => {
		rendre();
		await ouvrirLeFormulaire();
		await fireEvent.click(screen.getByTestId('vat-return-payment-cancel'));
		expect(screen.queryByTestId('vat-return-payment-form')).toBeNull();
		expect(m.setPayment).not.toHaveBeenCalled();
	});
});

describe('AC-10 — statut et échéance', () => {
	const statut = () => screen.getByTestId('vat-return-payment-status');

	it('open, overdue (moratoire), nothing_due ; data-status', async () => {
		for (const [s, libelle] of [
			['open', 'Ouvert'],
			['nothing_due', 'Rien à payer'],
		]) {
			m.read.mockResolvedValue(ouvert({ paymentStatus: s, paymentDueDate: s === 'open' ? '2025-08-29' : null }));
			const r = rendre();
			await screen.findByTestId('vat-return-payment-status');
			expect(statut().textContent).toContain(libelle);
			expect(statut().getAttribute('data-status')).toBe(s);
			expect(screen.queryByTestId('vat-return-payment-interest')).toBeNull();
			r.unmount();
		}
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'overdue', interestFrom: '2025-08-30' }));
		rendre();
		const i = await screen.findByTestId('vat-return-payment-interest');
		expect(statut().textContent).toContain('En retard');
		expect(espaces(i.textContent)).toContain(
			'L’échéance du 29.08.2025 est passée : un intérêt moratoire court depuis le 30.08.2025 (art. 87 LTVA) ; Kesh ne le calcule pas, l’AFC le facture.',
		);
	});

	it('paid : « Payé », ou « Reçu » pour un remboursement', async () => {
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'paid', paymentEntryId: 610, amountDue: '338.85' }));
		const r = rendre();
		await screen.findByTestId('vat-return-payment-status');
		expect(statut().textContent).toContain('Payé');
		r.unmount();
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'paid', paymentEntryId: 610, amountDue: '-38.85' }));
		rendre();
		await screen.findByTestId('vat-return-payment-status');
		expect(statut().textContent).toContain('Reçu');
	});

	it('remboursement en retard : intérêt rémunératoire (art. 88 al. 4)', async () => {
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'overdue', amountDue: '-50.00', interestFrom: '2025-08-30' }));
		rendre();
		const i = await screen.findByTestId('vat-return-payment-interest');
		expect(espaces(i.textContent)).toContain('Remboursement attendu depuis le 29.08.2025');
		expect(espaces(i.textContent)).toContain('art. 88 al. 4 LTVA');
	});

	it('rectificatif sans montant confirmé en retard : phrase neutre', async () => {
		m.read.mockResolvedValue(ouvert({ kind: 'correction', revision: 2, paymentStatus: 'overdue', interestFrom: '2025-08-30' }));
		rendre();
		const i = await screen.findByTestId('vat-return-payment-interest');
		expect(espaces(i.textContent)).toContain('un intérêt court depuis le 30.08.2025 (moratoire sur un supplément');
		expect(espaces(i.textContent)).not.toContain('un intérêt moratoire court');
	});

	it('échéance servie, jamais recalculée (périodicité annuelle : fin février)', async () => {
		m.read.mockResolvedValue(ouvert({ periodicity: 'yearly', periodStart: '2025-01-01', periodEnd: '2025-12-31', paymentDueDate: '2026-02-28' }));
		rendre();
		expect((await screen.findByTestId('vat-return-payment-due')).textContent).toContain('28.02.2026');
	});

	it('valeur inconnue : brute', async () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'mystere' }));
		rendre();
		expect((await screen.findByTestId('vat-return-payment-status')).textContent).toContain('mystere');
		warn.mockRestore();
	});
});

describe('AC-11 — proposer depuis le PDF du portail', () => {
	it('trouvé : remplit les deux champs, marque « proposé », n’enregistre rien', async () => {
		m.proposal.mockResolvedValue(
			propositionDePaiement({
				rfReference: { status: 'proposed', value: 'RF18539007547034', formatted: 'RF18 5390 0754 7034', source: 'text', documentId: 1, candidates: [] },
				amountDue: { status: 'proposed', value: '338.85', direction: 'payment', source: 'qr_bill', documentId: 1, matchesComputed: false, candidates: [] },
			}),
		);
		rendre();
		await ouvrirLeFormulaire();
		await fireEvent.click(screen.getByTestId('vat-return-payment-propose'));
		await screen.findByTestId('vat-return-payment-proposed');
		expect((screen.getByTestId('vat-return-payment-rf') as HTMLInputElement).value).toBe('RF18539007547034');
		expect((screen.getByTestId('vat-return-payment-amount') as HTMLInputElement).value).toBe('338.85');
		expect(m.setPayment).not.toHaveBeenCalled();
	});

	it('remboursement proposé : valeur absolue, sens par direction, corps "-1250.00"', async () => {
		m.proposal.mockResolvedValue(
			propositionDePaiement({
				amountDue: { status: 'proposed', value: '-1250.00', direction: 'refund', source: 'text', documentId: 1, matchesComputed: true, candidates: [] },
			}),
		);
		m.setPayment.mockResolvedValue({ ...ouvert({ version: 10 }), notices: [] });
		rendre();
		await ouvrirLeFormulaire();
		await fireEvent.click(screen.getByTestId('vat-return-payment-propose'));
		await screen.findByTestId('vat-return-payment-proposed');
		expect((screen.getByTestId('vat-return-payment-amount') as HTMLInputElement).value).toBe('1250.00');
		expect((screen.getByTestId('vat-return-payment-direction-refund') as HTMLInputElement).checked).toBe(true);
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(m.setPayment).toHaveBeenCalledWith(8, { version: 9, rfReference: null, amountDue: '-1250.00' }));
	});

	it('ambigu : candidats listés, rien rempli', async () => {
		m.proposal.mockResolvedValue(
			propositionDePaiement({
				amountDue: {
					status: 'ambiguous',
					value: null,
					direction: 'payment',
					source: null,
					documentId: null,
					matchesComputed: false,
					candidates: [
						{ value: '2450.00', source: 'text', documentId: 1 },
						{ value: '450.00', source: 'text', documentId: 1 },
					],
				},
			}),
		);
		rendre();
		await ouvrirLeFormulaire();
		await fireEvent.click(screen.getByTestId('vat-return-payment-propose'));
		const amb = await screen.findByTestId('vat-return-payment-ambiguous');
		expect(espaces(amb.textContent)).toContain('2’450.00');
		expect(espaces(amb.textContent)).toContain('Plusieurs valeurs trouvées');
		expect((screen.getByTestId('vat-return-payment-amount') as HTMLInputElement).value).toBe('');
		expect(screen.queryByTestId('vat-return-payment-proposed')).toBeNull();
	});

	it('404 à la proposition : formulaire fermé, onStale, rien enregistré', async () => {
		m.proposal.mockRejectedValue(erreur(404, 'VAT_RETURN_NOT_FOUND'));
		rendre();
		await ouvrirLeFormulaire();
		await fireEvent.click(screen.getByTestId('vat-return-payment-propose'));
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(screen.queryByTestId('vat-return-payment-form')).toBeNull();
		expect(screen.queryByTestId('vat-return-payment-form-error')).toBeNull();
		expect(m.setPayment).not.toHaveBeenCalled();
	});

	it('VAT_RETURN_NOT_FILED à la proposition : message, formulaire fermé, relecture, onStale', async () => {
		m.proposal.mockRejectedValue(erreur(409, 'VAT_RETURN_NOT_FILED', {}, 'Rouvert entre-temps.'));
		rendre();
		await ouvrirLeFormulaire();
		await fireEvent.click(screen.getByTestId('vat-return-payment-propose'));
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-message').textContent).toContain('Rouvert entre-temps.'));
		expect(screen.queryByTestId('vat-return-payment-form')).toBeNull();
		await waitFor(() => expect(m.read.mock.calls.length).toBeGreaterThan(1));
		expect(onStale).toHaveBeenCalled();
		expect(m.setPayment).not.toHaveBeenCalled();
	});

	it('aucun PDF : la notice par son message servi, champs inchangés', async () => {
		m.proposal.mockResolvedValue(
			propositionDePaiement({ notices: [{ code: 'VAT_PAYMENT_NO_PORTAL_PDF', params: {}, message: 'Aucun PDF du portail.' }] }),
		);
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '10.00');
		await fireEvent.click(screen.getByTestId('vat-return-payment-propose'));
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-proposal-notices').textContent).toContain('Aucun PDF du portail.'));
		expect((screen.getByTestId('vat-return-payment-amount') as HTMLInputElement).value).toBe('10.00');
	});
});

describe('AC-12 — refus du paiement', () => {
	it('RF invalide : message sous le champ, aria-invalid, focus, formulaire ouvert', async () => {
		m.setPayment.mockRejectedValue(erreur(400, 'VAT_RF_REFERENCE_INVALID', { reason: 'checksum' }, 'Référence RF invalide.'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-rf', 'RF19539007547034');
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-rf-error').textContent).toContain('Référence RF invalide.'));
		const champ = screen.getByTestId('vat-return-payment-rf');
		expect(champ.getAttribute('aria-invalid')).toBe('true');
		expect(document.activeElement).toBe(champ);
		expect(screen.getByTestId('vat-return-payment-form')).toBeTruthy();
	});

	it('VALIDATION_ERROR : message sous le montant', async () => {
		m.setPayment.mockRejectedValue(erreur(400, 'VALIDATION_ERROR', {}, 'amountDue refusé.'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-amount-error').textContent).toContain('amountDue refusé.'));
	});

	it('VAT_RETURN_PAID : formulaire fermé, message, relecture', async () => {
		m.setPayment.mockRejectedValue(erreur(409, 'VAT_RETURN_PAID', {}, 'Déjà payé.'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'paid', paymentEntryId: 610 }));
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(screen.queryByTestId('vat-return-payment-form')).toBeNull());
		expect(screen.getByTestId('vat-return-payment-message').textContent).toContain('Déjà payé.');
		await screen.findByTestId('vat-return-payment-entry');
	});

	it('VAT_RETURN_NOT_FILED : message, relecture, onStale', async () => {
		m.setPayment.mockRejectedValue(erreur(409, 'VAT_RETURN_NOT_FILED', {}, 'Brouillon.'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(screen.getByTestId('vat-return-payment-message').textContent).toContain('Brouillon.');
	});

	it('conflit de version : la phrase du conflit, formulaire fermé, relecture', async () => {
		m.setPayment.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-message').textContent).toContain('Le décompte a changé'));
		expect(screen.queryByTestId('vat-return-payment-form')).toBeNull();
		expect(m.read.mock.calls.length).toBeGreaterThan(1);
	});

	it('issue inconnue : phrase, relecture, aucun rejeu', async () => {
		m.setPayment.mockRejectedValue(erreur(0, 'TIMEOUT'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-message').textContent).toContain('La réponse n’est pas parvenue'));
		expect(m.setPayment).toHaveBeenCalledTimes(1);
	});

	it('5xx (panne au COMMIT) : issue inconnue, formulaire fermé, relecture, aucun rejeu', async () => {
		m.setPayment.mockRejectedValue(erreur(503, 'SERVICE_UNAVAILABLE', {}, 'Indisponible.'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(screen.getByTestId('vat-return-payment-message').textContent).toContain('La réponse n’est pas parvenue'));
		expect(screen.queryByTestId('vat-return-payment-form')).toBeNull();
		await waitFor(() => expect(m.read.mock.calls.length).toBeGreaterThan(1));
		expect(onStale).toHaveBeenCalled();
		expect(m.setPayment).toHaveBeenCalledTimes(1);
	});

	it('404 : onStale', async () => {
		m.setPayment.mockRejectedValue(erreur(404, 'VAT_RETURN_NOT_FOUND'));
		rendre();
		await ouvrirLeFormulaire();
		await saisir('vat-return-payment-amount', '338.85');
		await fireEvent.click(enregistrer());
		await waitFor(() => expect(onStale).toHaveBeenCalled());
	});
});

describe('AC-13 — payé : lecture seule', () => {
	it('ni formulaire ni Modifier ; la phrase du rapprochement', async () => {
		m.read.mockResolvedValue(ouvert({ paymentStatus: 'paid', paymentEntryId: 610, rfReference: 'RF18539007547034', amountDue: '338.85' }));
		rendre();
		const p = await screen.findByTestId('vat-return-payment-paid-note');
		expect(p.textContent).toContain('Pour changer la référence ou le montant, annulez d’abord le rapprochement du paiement.');
		expect(screen.queryByTestId('vat-return-payment-edit')).toBeNull();
	});
});

describe('AC-14 — RBAC', () => {
	it('Comptable : Saisir… ; Modifier… quand ils existent ; Lecteur et readOnly : aucun bouton', async () => {
		let r = rendre();
		expect((await screen.findByTestId('vat-return-payment-edit')).textContent).toContain('Saisir la référence et le montant');
		r.unmount();
		m.read.mockResolvedValue(ouvert({ amountDue: '338.85' }));
		r = rendre();
		expect((await screen.findByTestId('vat-return-payment-edit')).textContent).toContain('Modifier la référence et le montant');
		r.unmount();
		r = rendre({ canWrite: false });
		await screen.findByTestId('vat-return-payment-status');
		expect(panneau().querySelectorAll('button').length).toBe(0);
		r.unmount();
		rendre({ readOnly: true });
		await screen.findByTestId('vat-return-payment-status');
		expect(panneau().querySelectorAll('button').length).toBe(0);
	});

	it('formulaire ouvert : exactement trois boutons (Proposer, Enregistrer, Annuler, aucun autre)', async () => {
		rendre();
		await ouvrirLeFormulaire();
		const ids = [...panneau().querySelectorAll('button')].map((b) => b.getAttribute('data-testid'));
		expect(ids.sort()).toEqual(['vat-return-payment-cancel', 'vat-return-payment-propose', 'vat-return-payment-save'].sort());
	});
});

// Story tva4b-6 (revue de code P1, Q-0-5) — un décompte déposé non comptabilisé reste proposé au
// paiement (aucun refus) : le panneau l'avertit et renvoie à *Comptabiliser* ; rien sans montant
// confirmé non nul, ni une fois comptabilisé ou payé, ni pour un serveur qui ne sert pas le champ.
describe('Q-0-5 — décompte non comptabilisé', () => {
	it('montant confirmé, non comptabilisé : l’avertissement et le lien vers Comptabiliser', async () => {
		m.read.mockResolvedValue(ouvert({ amountDue: '338.85' }));
		rendre();
		const avis = await screen.findByTestId('vat-return-payment-not-settled');
		expect(avis.textContent).toContain('Ce décompte n’est pas encore comptabilisé');
		const a = screen.getByTestId('vat-return-payment-settle-link');
		expect(a.getAttribute('href')).toBe('#vat-return-settlement-title-8');
		expect(a.textContent?.trim()).toBe('Comptabiliser');
	});

	// Revue de code P2 (L1) — la Consultation (et la lecture seule) lit l'avertissement, sans le lien
	// vers un geste qu'elle ne peut pas faire (NA4).
	it('Consultation et lecture seule : l’avertissement sans le lien', async () => {
		m.read.mockResolvedValue(ouvert({ amountDue: '338.85' }));
		for (const p of [{ canWrite: false }, { readOnly: true }]) {
			const r = rendre(p);
			const avis = await screen.findByTestId('vat-return-payment-not-settled');
			expect(avis.textContent).toContain('Ce décompte n’est pas encore comptabilisé');
			expect(screen.queryByTestId('vat-return-payment-settle-link')).toBeNull();
			r.unmount();
		}
	});

	// Revue de code P2 (M1) — rien quand le serveur dit le geste fermé (`settlementPending: false`) :
	// version rouverte, remplacée, de méthode non servie (TDFN, forfait), ou déjà comptabilisée ; la
	// condition ne relit ni le statut ni la méthode (mutation : relire `settlementEntryId`).
	it('aucun avertissement : sans montant, montant nul, comptabilisé, payé, rouvert, remplacé, méthode non servie, champ absent', async () => {
		const cas: Partial<VatReturnDetail>[] = [
			{},
			{ amountDue: '0.00', paymentStatus: 'nothing_due' },
			{ amountDue: '338.85', settlementEntryId: 501, settlementPending: false },
			{ amountDue: '338.85', paymentStatus: 'paid', paymentEntryId: 610 },
			{ amountDue: '338.85', status: 'reopened', settlementPending: false },
			{ amountDue: '338.85', status: 'superseded', settlementPending: false },
			{ amountDue: '338.85', method: 'net_tax_rate', settlementPending: false },
			{ amountDue: '338.85', method: 'flat_rate', settlementPending: false },
			{ amountDue: '338.85', settlementPending: undefined },
		];
		for (const p of cas) {
			m.read.mockResolvedValue(ouvert(p));
			const r = rendre();
			await screen.findByTestId('vat-return-payment-status');
			expect(screen.queryByTestId('vat-return-payment-not-settled')).toBeNull();
			r.unmount();
		}
	});
});
