/**
 * Story tva4b-6 (AC-1, AC-2, AC-4, AC-5, AC-6 ; C-0-16, C-6-14) — la référence et les phrases d'une
 * **cible de paiement de TVA** (`vatLiability.target`, tva4b-4), au rapprochement.
 *
 * ⛔ **Un seul `switch` sur `target.kind`** (`vatLiabilityPhrases`) choisit la référence et toutes
 * les phrases de la cible — ligne proposée, écart, bilan, refus communs, confirmation et toast
 * d'annulation : variante « décompte » pour `vat_return`, variante **neutre** pour toute autre
 * valeur, qui ne nomme jamais un décompte. L'Epic 87 (87-5b AC-6) y **ajoute** le cas
 * `vat_instalment` (l'acompte), sans recréer le module : l'article et l'accord changent avec la
 * cible dans les quatre langues, d'où une phrase par cible plutôt qu'un gabarit unique.
 *
 * Aucun calcul de montant : le sens de l'écart se lit au signe de la chaîne, la valeur sans signe
 * par `unsignedAmountString`.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import {
	unsignedAmountString,
	vatReturnRefLabel,
	type VatReturnRef,
} from '$lib/features/vat-returns/vat-returns-labels';
import { isNonZeroDelta } from '$lib/features/vat-returns/vat-returns-correction';

/**
 * Le type structurel minimal d'une cible : ce que portent la candidate, la vue d'annulation et la
 * réponse d'annulation (`vatReturn` y est `null` pour une cible qui n'est pas un décompte).
 */
export interface VatLiabilityRefSource {
	target: { kind: string; id: number };
	vatReturn?: VatReturnRef | null;
}

/** Un écart de montant non nul, dit dans son sens (`over` : la transaction dépasse). */
export interface VatLiabilityGap {
	over: boolean;
	/** La valeur sans signe, chaîne du serveur. */
	gap: string;
}

/**
 * L'écart d'une candidate (`amountGap` : `|transaction| − |amountDue|`) : `null` sans écart — la
 * valeur `null`, une chaîne vide ou une chaîne de zéros (défensif). Test de chaîne, non calcul.
 */
export function vatLiabilityGapOf(amountGap: string | null | undefined): VatLiabilityGap | null {
	const brut = (amountGap ?? '').trim();
	if (brut === '' || !isNonZeroDelta(brut)) return null;
	return { over: !brut.startsWith('-'), gap: unsignedAmountString(brut) };
}

/** Le sens d'un paiement de TVA : seul `refund` est un remboursement. */
function isRefund(direction: string): boolean {
	return direction === 'refund';
}

/**
 * Les phrases d'une cible. `proposal` reçoit la référence à insérer (le libellé, ou un marqueur
 * que l'écran remplace par un lien) ; les autres phrases la calculent elles-mêmes.
 * `cancelConfirm` et `cancelDone` rendent `null` pour une cible inconnue : la phrase générique
 * existante s'applique alors.
 */
export interface VatLiabilityPhrases {
	/** Vrai pour une cible connue dont la référence est un lien vers le décompte. */
	linksToVatReturn: boolean;
	proposal(direction: string, cible: string): string;
	gap(g: VatLiabilityGap, amountDue: string): string;
	accepted(direction: string): string;
	/** La phrase de l'écart laissé au bilan ; `gap` est la valeur sans signe, mise en forme. */
	acceptedGap(gap: string): string;
	noLongerMatches(): string;
	cancelConfirm(direction: string, date: string, fiscalYear: string): string | null;
	cancelDone(direction: string): string | null;
}

/**
 * La référence d'une cible (C-0-16) : pour un décompte, `vatReturnRefLabel(vatReturn)`, à défaut
 * « n° { $id } » ; pour un `kind` inconnu, « la dette de TVA » — jamais le `kind` brut.
 */
export function vatLiabilityTargetLabel(v: VatLiabilityRefSource): string {
	switch (v.target.kind) {
		case 'vat_return':
			return v.vatReturn
				? vatReturnRefLabel(v.vatReturn)
				: i18nMsg('reconciliation-vat-liability-target-number', 'n° { $id }', { id: v.target.id });
		default:
			return i18nMsg('reconciliation-vat-liability-target-unknown', 'la dette de TVA');
	}
}

/**
 * Les phrases d'une cible, choisies par le `switch` unique sur `target.kind` (C-6-14). `v` vaut
 * `null` quand un refus ne porte pas sa cible : la variante neutre s'applique.
 */
export function vatLiabilityPhrases(v: VatLiabilityRefSource | null): VatLiabilityPhrases {
	switch (v?.target.kind) {
		case 'vat_return': {
			const cible = vatLiabilityTargetLabel(v);
			return {
				linksToVatReturn: true,
				proposal: (direction, ref) =>
					isRefund(direction)
						? i18nMsg('reconciliation-vat-liability-row-refund', 'Remboursement du décompte TVA { $cible }', { cible: ref })
						: i18nMsg('reconciliation-vat-liability-row-payment', 'Paiement du décompte TVA { $cible }', { cible: ref }),
				gap: (g, amountDue) =>
					g.over
						? i18nMsg(
								'reconciliation-vat-liability-gap-over',
								'Le montant de la transaction dépasse de { $gap } le montant confirmé du décompte ({ $amountDue }) : si vous acceptez, l’écart reste au compte de décompte.',
								{ gap: g.gap, amountDue },
							)
						: i18nMsg(
								'reconciliation-vat-liability-gap-under',
								'Le montant de la transaction est inférieur de { $gap } au montant confirmé du décompte ({ $amountDue }) : si vous acceptez, l’écart reste au compte de décompte.',
								{ gap: g.gap, amountDue },
							),
				accepted: (direction) =>
					isRefund(direction)
						? i18nMsg('reconciliation-vat-liability-accepted-refund', 'Décompte TVA { $cible } : remboursement rapproché.', { cible })
						: i18nMsg('reconciliation-vat-liability-accepted-payment', 'Décompte TVA { $cible } : paiement rapproché.', { cible }),
				acceptedGap: (gap) =>
					i18nMsg('reconciliation-vat-liability-accepted-gap', 'Écart de { $gap } laissé au compte de décompte.', { gap }),
				noLongerMatches: () =>
					i18nMsg(
						'reconciliation-failed-vat-liability-no-longer-matches',
						'La proposition de paiement du décompte TVA { $cible } ne correspond plus : sa référence RF ou son montant confirmé ont changé, ou le décompte a déjà été rapproché. Rechargez la liste.',
						{ cible },
					),
				cancelConfirm: (direction, date, fiscalYear) =>
					isRefund(direction)
						? i18nMsg(
								'reconciliation-cancel-confirm-vat-liability-refund',
								"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le remboursement du décompte TVA { $cible } sera retiré et le décompte redeviendra en attente de remboursement ; la transaction redeviendra à rapprocher.",
								{ date, fiscalYear, cible },
							)
						: i18nMsg(
								'reconciliation-cancel-confirm-vat-liability-payment',
								"Une écriture inverse datée du { $date } (date de l'écriture du rapprochement) sera passée dans « { $fiscalYear } », le paiement du décompte TVA { $cible } sera retiré et le décompte redeviendra à payer ; la transaction redeviendra à rapprocher.",
								{ date, fiscalYear, cible },
							),
				cancelDone: (direction) =>
					isRefund(direction)
						? i18nMsg(
								'reconciliation-cancel-done-vat-liability-refund',
								'Rapprochement annulé : le décompte TVA { $cible } est de nouveau en attente de remboursement.',
								{ cible },
							)
						: i18nMsg(
								'reconciliation-cancel-done-vat-liability-payment',
								'Rapprochement annulé : le décompte TVA { $cible } est de nouveau à payer.',
								{ cible },
							),
			};
		}
		default: {
			// Une cible que cet écran ne connaît pas (serveur plus récent, acompte de l'Epic 87 avant
			// sa fusion) : des phrases neutres, qui ne nomment jamais un décompte (C-6-12, C-6-14).
			const kind = v?.target.kind ?? '';
			const id = v?.target.id ?? '';
			return {
				linksToVatReturn: false,
				proposal: (direction) =>
					isRefund(direction)
						? i18nMsg(
								'reconciliation-vat-liability-unknown-target-refund',
								'Remboursement de TVA proposé (cible « { $kind } » n° { $id })',
								{ kind, id },
							)
						: i18nMsg(
								'reconciliation-vat-liability-unknown-target',
								'Paiement de TVA proposé (cible « { $kind } » n° { $id })',
								{ kind, id },
							),
				gap: (g, amountDue) =>
					g.over
						? i18nMsg(
								'reconciliation-vat-liability-gap-over-neutral',
								'Le montant de la transaction dépasse de { $gap } le montant confirmé ({ $amountDue }) : si vous acceptez, l’écart reste au compte de la dette de TVA.',
								{ gap: g.gap, amountDue },
							)
						: i18nMsg(
								'reconciliation-vat-liability-gap-under-neutral',
								'Le montant de la transaction est inférieur de { $gap } au montant confirmé ({ $amountDue }) : si vous acceptez, l’écart reste au compte de la dette de TVA.',
								{ gap: g.gap, amountDue },
							),
				accepted: (direction) =>
					isRefund(direction)
						? i18nMsg(
								'reconciliation-vat-liability-accepted-refund-neutral',
								'Remboursement de TVA rapproché (cible « { $kind } » n° { $id }).',
								{ kind, id },
							)
						: i18nMsg(
								'reconciliation-vat-liability-accepted-payment-neutral',
								'Paiement de TVA rapproché (cible « { $kind } » n° { $id }).',
								{ kind, id },
							),
				acceptedGap: (gap) =>
					i18nMsg(
						'reconciliation-vat-liability-accepted-gap-neutral',
						'Écart de { $gap } laissé au compte de la dette de TVA.',
						{ gap },
					),
				noLongerMatches: () =>
					i18nMsg(
						'reconciliation-failed-vat-liability-no-longer-matches-neutral',
						'La proposition de paiement de la dette de TVA ne correspond plus : sa référence RF ou son montant confirmé ont changé, ou elle a déjà été rapprochée. Rechargez la liste.',
					),
				cancelConfirm: () => null,
				cancelDone: () => null,
			};
		}
	}
}
