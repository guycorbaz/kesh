/**
 * Story 40-7d (AC-3) — règles de la page Stripe, hors composant pour être
 * testées seules : clé d'une proposition, corps de l'acceptation, ordre
 * d'envoi.
 */
import { selectedInDateOrder } from '$lib/features/provider/provider-review';
import { bodyVatCodeId } from '$lib/features/provider/vat-proposal';
import type { StripeAcceptProposal, StripeProposal } from './stripe.types';

/** La transaction qui identifie une proposition. */
export function stripeProposalTransactionId(p: StripeProposal): number {
	return p.bankTransactionId;
}

/** Clé stable d'une proposition (cases à cocher). */
export function stripeProposalKey(p: StripeProposal): string {
	return `${p.type}-${p.bankTransactionId}`;
}

/**
 * Le corps d'acceptation d'une proposition : ses seuls champs (le versement avec son compte de
 * versement). Story 82-5b (AC-2) : un `fee` porte toujours `vatCodeId`, tiré de son `vat` et
 * du choix de `vatChoices` (clé absente = aucun choix) ; Stripe n'a ni `rule` ni `card_group`.
 */
export function stripeAcceptBody(
	p: StripeProposal,
	vatChoices: ReadonlyMap<string, number | null> = new Map(),
): StripeAcceptProposal {
	switch (p.type) {
		case 'link_entry':
			return { type: 'link_entry', bankTransactionId: p.bankTransactionId, journalEntryId: p.journalEntryId };
		case 'fee':
			return {
				type: 'fee',
				bankTransactionId: p.bankTransactionId,
				feeAccountId: p.feeAccountId,
				vatCodeId: bodyVatCodeId(p, stripeProposalKey(p), vatChoices),
			};
		case 'payout':
			return {
				type: 'payout',
				bankTransactionId: p.bankTransactionId,
				payoutBankAccountId: p.payoutBankAccountId,
			};
	}
}

/** Les corps à envoyer pour la sélection, dans l'ordre des dates (puis de la transaction). */
export function stripeSelectedBodies(
	proposals: readonly StripeProposal[],
	selected: ReadonlySet<string>,
	vatChoices: ReadonlyMap<string, number | null> = new Map(),
): StripeAcceptProposal[] {
	return selectedInDateOrder(proposals, selected, stripeProposalKey, stripeProposalTransactionId).map((p) =>
		stripeAcceptBody(p, vatChoices),
	);
}
