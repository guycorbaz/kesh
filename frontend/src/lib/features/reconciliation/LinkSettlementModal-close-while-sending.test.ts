// Story 119-4 § 8 (#1412) — *Rattacher à une écriture existante* ne se ferme pas pendant l'envoi : ni Échap, ni clic à côté, ni croix.
// L'envoi terminé en erreur, elle se ferme de nouveau. Données inventées.

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { ReconciliationProposal } from './reconciliation.types';
import { GESTES_DE_FERMETURE } from './close-gestures.test-helper';

const linkEntry = vi.hoisted(() => vi.fn());
vi.mock('./reconciliation.api', () => ({
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
	getEntryCandidates: async () => ({ candidates: [ECRITURE] }),
	linkEntry,
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: async () => [] }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

import LinkSettlementModal from './LinkSettlementModal.svelte';

const PROPOSITION: ReconciliationProposal = {
	bankTransactionId: 42,
	transaction: {
		bookingDate: '2026-05-15',
		valueDate: '2026-05-15',
		amount: '-150.00',
		currency: 'CHF',
		counterpartyName: 'Atelier Vermeil',
		details: '',
	},
	candidates: [],
	notice: null,
	alreadyBooked: null,
};

const ECRITURE = {
	journalEntryId: 5,
	entryNumber: 1005,
	fiscalYearId: 3,
	entryDate: '2026-05-14',
	journal: 'Banque',
	description: 'Écriture d’essai',
	amount: '-150.00',
	daysApart: 1,
	cancelBlockedBy: null,
	cancelBlockedLabel: null,
	unlinkOnly: false,
};

const croix = () => document.querySelector('[data-slot="dialog-close"], [data-dialog-close]');

describe('LinkSettlementModal — fermeture pendant l’envoi (#1412)', () => {
	it.each(GESTES_DE_FERMETURE)('envoi retenu : %s et la croix sans effet ; envoi en erreur : la fenêtre se ferme de nouveau', async (_nom, geste) => {
		let refuser: (e: unknown) => void = () => {};
		linkEntry.mockReset();
		linkEntry.mockImplementation(() => new Promise((_, rej) => (refuser = rej)));
		const onOpenChange = vi.fn();
		const onSuccess = vi.fn();
		const r = render(LinkSettlementModal, {
			open: true,
			onOpenChange,
			proposal: PROPOSITION,
			onSuccess,
		});
		const fenetre = await r.findByTestId('link-settlement-modal');
		expect(croix()).not.toBeNull();
		await fireEvent.click(await r.findByTestId('entry-candidate-radio'));
		await fireEvent.click(r.getByTestId('link-submit'));
		await waitFor(() => expect(linkEntry).toHaveBeenCalledTimes(1));

		await waitFor(() => expect(croix()).toBeNull());
		await geste(fenetre);
		expect(onOpenChange).not.toHaveBeenCalled();

		refuser({ code: 'INTERNAL', status: 500, message: 'panne d’essai' });
		await waitFor(() => expect(fenetre.textContent).toContain('panne d’essai'));
		await waitFor(() => expect(croix()).not.toBeNull());
		await geste(fenetre);
		await waitFor(() => expect(onOpenChange).toHaveBeenCalledWith(false));
		expect(onSuccess).not.toHaveBeenCalled();
	});
});
