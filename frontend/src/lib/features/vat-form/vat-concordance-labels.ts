/**
 * Story 83-3b (AC-4, AC-12, C-3b-8) — les libellés des listes fermées de la concordance : genres
 * d'écart, motifs d'une ligne codée non comptée, statuts. Les clés se dérivent de la valeur du
 * serveur **en minuscules, `_` → `-`** : `vat-form-concordance-kind-<valeur>`,
 * `vat-form-concordance-reason-<valeur>`, `vat-form-concordance-status-<valeur>`.
 *
 * ⚠️ **Forme imposée : un test Rust lit ce fichier** (G33 (g),
 * `crates/kesh-api/tests/textes_coherents.rs`) : les trois tables portent **une entrée par
 * ligne**, clé littérale en début de ligne, **aucun commentaire dans le bloc**, et égalent
 * `GenreEcartConcordance::ALL`, `MotifNonCompte::ALL` et `StatutConcordance::ALL` de `kesh-core`.
 * Elles sont exportées aussi pour `i18n-keys.test.ts` (cardinalité des familles à clé composée).
 * Une valeur inconnue s'affiche par son code brut, jamais masquée.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/** Genre d'écart → `[suffixe, repli français]`, dans l'ordre de `GenreEcartConcordance::ALL`. */
export const CONCORDANCE_KIND_LABELS: Record<string, [string, string]> = {
	UNCODED_LINE_ON_VAT_ACCOUNT: ['uncoded-line-on-vat-account', 'TVA sans code sur un compte de TVA'],
	CODED_LINE_NOT_COUNTED: ['coded-line-not-counted', 'Ligne codée sur un compte de TVA, non comptée au formulaire'],
	TAX_LINE_OFF_VAT_ACCOUNT: ['tax-line-off-vat-account', 'TVA comptée au formulaire hors des comptes de TVA'],
	TAX_LINE_ON_OTHER_SIDE: ['tax-line-on-other-side', 'TVA comptée sur le compte de TVA de l’autre côté'],
	TAX_AMOUNT_DEVIATION: ['tax-amount-deviation', 'TVA qui s’écarte de base × taux'],
	SETTLEMENT_ENTRY_OF_OTHER_PERIOD: ['settlement-entry-of-other-period', 'Écriture de décompte d’une autre période'],
};

/** Motif d'une ligne codée non comptée → `[suffixe, repli français]` (`MotifNonCompte::ALL`). */
export const CONCORDANCE_REASON_LABELS: Record<string, [string, string]> = {
	foreign_code: ['foreign-code', 'code d’une autre juridiction'],
	deferred_role: ['deferred-role', 'TVA différée (contre-prestations reçues)'],
	base_role: ['base-role', 'ligne de base sur un compte de TVA'],
	form_warning: ['form-warning', 'ligne nommée par un avertissement bloquant du formulaire'],
};

/** Statut → `[suffixe, repli français]` (`StatutConcordance::ALL`) ; `discrepancies` porte `{ $count }`. */
export const CONCORDANCE_STATUS_LABELS: Record<string, [string, string]> = {
	balanced: ['balanced', 'Les comptes de TVA concordent avec le formulaire.'],
	amount_deviations_only: ['amount-deviations-only', 'Les comptes concordent ; certaines TVA s’écartent de base × taux (à vérifier).'],
	discrepancies: ['discrepancies', '{ $count } écarts à examiner : les lignes ci-dessous expliquent la différence.'],
};

/** Le libellé d'un genre d'écart ; le code brut s'il est inconnu. */
export function concordanceKindLabel(kind: string): string {
	const entry = CONCORDANCE_KIND_LABELS[kind];
	if (!entry) return kind;
	return i18nMsg(`vat-form-concordance-kind-${entry[0]}`, entry[1]);
}

/** Le libellé d'un motif ; le code brut s'il est inconnu. */
export function concordanceReasonLabel(reason: string): string {
	const entry = CONCORDANCE_REASON_LABELS[reason];
	if (!entry) return reason;
	return i18nMsg(`vat-form-concordance-reason-${entry[0]}`, entry[1]);
}

/**
 * La phrase d'un statut ; `count` (le nombre d'**écarts**) ne sert qu'à `discrepancies`, au
 * singulier par sa clé propre (`vat-form-concordance-discrepancies-one`, hors de la famille gardée).
 * Le code brut si le statut est inconnu.
 */
export function concordanceStatusLabel(status: string, count: number): string {
	if (status === 'discrepancies' && count === 1) {
		return i18nMsg(
			'vat-form-concordance-discrepancies-one',
			'1 écart à examiner : la ligne ci-dessous explique la différence.',
		);
	}
	const entry = CONCORDANCE_STATUS_LABELS[status];
	if (!entry) return status;
	return i18nMsg(`vat-form-concordance-status-${entry[0]}`, entry[1], { count });
}
