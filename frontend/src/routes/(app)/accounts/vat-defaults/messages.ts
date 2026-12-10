/**
 * Story 82-3a (AC-7) — les textes de la page « Codes TVA par défaut » qui dépendent d'un code :
 * raison d'une proposition sans code, source, refus d'un élément du lot. Une clé littérale par
 * cas, pour que les gardes i18n voient chaque clé (aucun gabarit de clé).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { FailedVatDefault, VatDefaultProposal } from '$lib/features/accounts/accounts.types';

/** Pourquoi Kesh ne propose aucun code. */
export function reasonText(reason: VatDefaultProposal['reason']): string {
	switch (reason) {
		case 'BALANCE_SHEET':
			return i18nMsg('accounts-vat-defaults-reason-balance-sheet', 'compte de bilan');
		case 'PLAN':
			return i18nMsg('accounts-vat-defaults-reason-plan', "sans TVA d'après le plan comptable");
		case 'NO_MATCHING_CODE':
			return i18nMsg(
				'accounts-vat-defaults-reason-no-matching-code',
				'aucun code actif de la méthode effective ne correspond — installez le jeu suisse, réactivez le code ou choisissez-en un dans la liste',
			);
		default:
			return '';
	}
}

/** D'où vient la proposition. */
export function sourceText(source: VatDefaultProposal['source']): string {
	return source === 'plan'
		? i18nMsg('accounts-vat-defaults-source-plan', "d'après le plan comptable")
		: i18nMsg('accounts-vat-defaults-source-type', "d'après le type du compte");
}

/** Le motif traduit d'un élément refusé ; un code inconnu → un texte générique, le code brut en détail. */
export function refusalText(f: FailedVatDefault): string {
	switch (f.errorCode) {
		case 'OPTIMISTIC_LOCK_CONFLICT':
			return i18nMsg(
				'accounts-vat-defaults-refusal-version',
				"le compte a changé depuis l'affichage, rechargez",
			);
		case 'VAT_DEFAULT_ALREADY_SET':
			return i18nMsg(
				'accounts-vat-defaults-refusal-already-set',
				'le compte porte déjà un code TVA par défaut ; changez-le depuis le plan comptable',
			);
		case 'VALIDATION_ERROR':
			return f.details?.reason === 'inactive'
				? i18nMsg('accounts-vat-defaults-refusal-inactive', 'code inactif')
				: i18nMsg('accounts-vat-defaults-refusal-unknown', 'code inconnu');
		case 'VAT_DEFAULT_ON_VAT_ACCOUNT':
			return i18nMsg(
				'accounts-vat-defaults-refusal-vat-account',
				'un compte de TVA ne porte pas de code TVA par défaut',
			);
		case 'ILLEGAL_STATE_TRANSITION':
			return i18nMsg('accounts-vat-defaults-refusal-archived', 'le compte a été archivé');
		case 'NOT_FOUND':
			return i18nMsg('accounts-vat-defaults-refusal-not-found', "le compte n'existe plus");
		default:
			return i18nMsg('accounts-vat-defaults-refusal-other', 'refusé ({ $code })', { code: f.errorCode });
	}
}
