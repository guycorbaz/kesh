/**
 * Story 87-3b (AC-1 à AC-4) — les libellés de la transition convenu ↔ reçu : sens, motifs
 * `reason`, genres de pièce, motifs d'une pièce ignorée, rôles de ligne, blocages.
 *
 * Une valeur inconnue de l'écran (serveur plus récent) rend un **texte générique** qui porte le
 * code entre parenthèses, pour le support (charte ME6/VO3 : jamais le seul code brut).
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { formatReportAmount } from '$lib/features/reports/reports.api';
import type { VatModeTransition, VatTransitionIgnored } from './vat-mode-transition.types';

/** Le texte générique d'une valeur inconnue, code en détail. */
export function inconnu(code: string): string {
	return i18nMsg('vat-mode-transition-unknown', 'Valeur non reconnue par cet écran ({ $code })', { code });
}

/** Le sens, en minuscules, pour une phrase (« du convenu au reçu »). */
export function directionLabel(direction: string): string {
	switch (direction) {
		case 'agreed_to_received':
			return i18nMsg('vat-mode-transition-direction-agreed-to-received', 'du convenu au reçu');
		case 'received_to_agreed':
			return i18nMsg('vat-mode-transition-direction-received-to-agreed', 'du reçu au convenu');
		default:
			return inconnu(direction);
	}
}

/** La phrase d'aide propre à un sens (AC-3) ; rien pour un sens inconnu. */
export function directionHelp(direction: string): string | null {
	switch (direction) {
		case 'agreed_to_received':
			return i18nMsg(
				'vat-mode-transition-help-agreed-to-received',
				'La TVA des créances ouvertes au 31 décembre, déjà déclarée, est retirée de la TVA due et portée au compte de TVA différée ; l’impôt préalable des dettes ouvertes, déjà déduit, est repris de même. Elle sera déclarée au paiement.',
			);
		case 'received_to_agreed':
			return i18nMsg(
				'vat-mode-transition-help-received-to-agreed',
				'La TVA encore différée des créances ouvertes est imposée, et l’impôt préalable différé des dettes ouvertes est déduit, au 1er janvier : les paiements suivants ne transféreront plus rien.',
			);
		default:
			return null;
	}
}

/** La phrase d'un motif `reason` (AC-2), pour l'année `year`. */
export function reasonLabel(reason: string, year: number): string {
	switch (reason) {
		case 'year_not_set':
			return i18nMsg('vat-mode-transition-reason-year-not-set', 'L’année { $year } n’est pas réglée.', {
				year: String(year),
			});
		case 'previous_year_not_set':
			return i18nMsg(
				'vat-mode-transition-reason-previous-year-not-set',
				'L’année { $previous } n’est pas réglée : Kesh ne sait pas si le mode change.',
				{ previous: String(year - 1) },
			);
		case 'same_consideration':
			return i18nMsg(
				'vat-mode-transition-reason-same-consideration',
				'Le mode ne change pas : aucune transition à passer pour { $year }.',
				{ year: String(year) },
			);
		case 'method_not_served':
			return i18nMsg(
				'vat-mode-transition-reason-method-not-served',
				'La transition d’une année en méthode des taux de la dette fiscale nette ou des taux forfaitaires, ou d’un changement de méthode (art. 79, 81 et 107 OTVA), n’est pas encore proposée par Kesh.',
			);
		default:
			return inconnu(reason);
	}
}

/** Le genre d'une pièce. */
export function pieceKindLabel(kind: string): string {
	switch (kind) {
		case 'invoice':
			return i18nMsg('vat-mode-transition-kind-invoice', 'Facture client');
		case 'supplierInvoice':
			return i18nMsg('vat-mode-transition-kind-supplier-invoice', 'Facture fournisseur');
		default:
			return inconnu(kind);
	}
}

/** L'adresse de la fiche d'une pièce ; `null` pour un genre inconnu. */
export function pieceHref(kind: string, id: number): string | null {
	switch (kind) {
		case 'invoice':
			return `/invoices/${id}`;
		case 'supplierInvoice':
			return `/supplier-invoices/${id}`;
		default:
			return null;
	}
}

/** La TVA à faire vérifier d'une pièce non corrigée, sans les montants nuls : « TVA due 81.00 ». */
function montantsAVerifier(ignoree: VatTransitionIgnored): string {
	const utile = (v: string | null | undefined): v is string => v != null && Number(v) !== 0;
	const parts: string[] = [];
	if (utile(ignoree.taxDue)) {
		parts.push(i18nMsg('vat-mode-transition-ignored-amount-tax-due', 'TVA due { $amount }', { amount: formatReportAmount(ignoree.taxDue) }));
	}
	if (utile(ignoree.inputTax)) {
		parts.push(i18nMsg('vat-mode-transition-ignored-amount-input-tax', 'impôt préalable { $amount }', { amount: formatReportAmount(ignoree.inputTax) }));
	}
	return parts.join(', ');
}

/** Au plus tant de pièces nommées dans une phrase. */
const PIECES_NOMMEES = 10;

/** Les libellés de pièces pour une phrase, bornés : « F-1, F-2 (+3) ». */
function nomsDesPieces(pieces: readonly { label: string }[]): string {
	const noms = pieces.slice(0, PIECES_NOMMEES).map((p) => p.label).join(', ');
	const reste = pieces.length - PIECES_NOMMEES;
	return reste > 0 ? `${noms} (+${reste})` : noms;
}

/** Le motif d'une pièce non corrigée (AC-3). */
export function ignoredReasonLabel(ignoree: VatTransitionIgnored): string {
	const { reason } = ignoree;
	switch (reason) {
		case 'not_coded':
			return i18nMsg('vat-mode-transition-ignored-not-coded', 'non codée : recodez-la d’abord');
		case 'not_coded_received':
			return i18nMsg(
				'vat-mode-transition-ignored-not-coded-received',
				'sans code TVA, dans une année en contre-prestations reçues : ni cette transition ni le recodage ne la corrigent. À corriger par une écriture (manuel d’administration, « Les factures déjà écrites sans code TVA »)',
			);
		case 'already_deferred':
			return i18nMsg('vat-mode-transition-ignored-already-deferred', 'porte déjà de la TVA différée');
		case 'inconsistent_remaining':
			return i18nMsg(
				'vat-mode-transition-ignored-inconsistent-remaining',
				'reste différé incohérent : voyez la concordance',
			);
		case 'settled_outside_method':
			return i18nMsg(
				'vat-mode-transition-ignored-settled-outside-method',
				'réglée, soldée ou annulée depuis, pendant une période au taux de la dette fiscale nette, au taux forfaitaire ou sans inscription à la TVA : cette transition ne la corrige pas, et aucune TVA n’est à corriger pour elle',
			);
		case 'written_off_outside_method':
			return i18nMsg(
				'vat-mode-transition-ignored-written-off-outside-method',
				'soldée sans encaissement (escompte, perte) ou annulée par un avoir depuis, pendant une période au taux de la dette fiscale nette, au taux forfaitaire ou sans inscription à la TVA : la TVA déclarée à sa facturation l’est en trop — { $amounts }. Faites vérifier ce point : elle est à corriger par une écriture à la première période de l’année de cette transition',
				{ amounts: montantsAVerifier(ignoree) },
			);
		case 'settled_outside_method_undeclared':
			return i18nMsg(
				'vat-mode-transition-ignored-settled-outside-method-undeclared',
				'encaissée ou payée depuis, pendant une période au taux de la dette fiscale nette, au taux forfaitaire ou sans inscription à la TVA : une part de sa TVA n’est dans aucun décompte — { $amounts }. Faites vérifier ce point : la TVA due est à déclarer, l’impôt préalable à déduire, par une écriture à la première période de l’année de cette transition',
				{ amounts: montantsAVerifier(ignoree) },
			);
		default:
			return inconnu(reason);
	}
}

/** Le rôle TVA d'une ligne. */
export function lineRoleLabel(role: string): string {
	switch (role) {
		case 'base':
			return i18nMsg('vat-mode-transition-role-base', 'Base');
		case 'tax':
			return i18nMsg('vat-mode-transition-role-tax', 'TVA');
		case 'base_deferred':
			return i18nMsg('vat-mode-transition-role-base-deferred', 'Base différée');
		case 'tax_deferred':
			return i18nMsg('vat-mode-transition-role-tax-deferred', 'TVA différée');
		default:
			return inconnu(role);
	}
}

/** La phrase d'un blocage (AC-4), lue dans la vue qui le porte. */
export function blockerLabel(blocker: string, vue: VatModeTransition): string {
	const { year, entryDate } = vue;
	const y = String(year);
	const blockingYear = String(vue.blockingYear ?? '');
	const pieces = nomsDesPieces(vue.blockingPieces);
	switch (blocker) {
		case 'year_not_started':
			return i18nMsg(
				'vat-mode-transition-blocker-year-not-started',
				'La transition se confirme à partir du { $date } ; l’aperçu est déjà lisible.',
				{ date: formatSwissDate(entryDate) },
			);
		case 'vat_payable_account_missing':
			return i18nMsg(
				'vat-mode-transition-blocker-vat-payable-account-missing',
				'Le compte de TVA due n’est pas désigné.',
			);
		case 'vat_recoverable_account_missing':
			return i18nMsg(
				'vat-mode-transition-blocker-vat-recoverable-account-missing',
				'Le compte d’impôt préalable n’est pas désigné.',
			);
		case 'deferred_account_missing':
			return i18nMsg(
				'vat-mode-transition-blocker-deferred-account-missing',
				'Un compte de TVA différée manque : son rôle différé se donne à un seul compte du plan comptable.',
			);
		case 'deferred_account_ambiguous':
			return i18nMsg(
				'vat-mode-transition-blocker-deferred-account-ambiguous',
				'Plusieurs comptes portent le même rôle de TVA différée : gardez-en un seul par rôle au plan comptable.',
			);
		case 'fiscal_year_unavailable':
			return i18nMsg(
				'vat-mode-transition-blocker-fiscal-year-unavailable',
				'Aucun exercice ouvert ne couvre le 1er janvier { $year } : créez-le, ou vérifiez s’il est clôturé.',
				{ year: y },
			);
		case 'period_filed':
			return i18nMsg(
				'vat-mode-transition-blocker-period-filed',
				'La période qui contient le 1er janvier { $year } est déposée : rouvrez-la d’abord.',
				{ year: y },
			);
		case 'regularization_period_filed':
			return i18nMsg(
				'vat-mode-transition-blocker-regularization-period-filed',
				'Une opération à régulariser tombe dans une période déposée ({ $periods }) : un administrateur la rouvre d’abord.',
				{ periods: vue.filedPeriods.map((p) => `${formatSwissDate(p.from)} – ${formatSwissDate(p.to)}`).join(', ') },
			);
		case 'regularization_fiscal_year_unavailable':
			return i18nMsg(
				'vat-mode-transition-blocker-regularization-fiscal-year',
				'Aucun exercice ouvert ne couvre la date d’une régularisation ({ $dates }) : créez-le, ou vérifiez s’il est clôturé.',
				{ dates: vue.missingFiscalYearDates.map((d) => formatSwissDate(d)).join(', ') },
			);
		case 'earlier_transition_pending':
			return i18nMsg(
				'vat-mode-transition-blocker-earlier-pending',
				'La transition de { $blockingYear } n’est pas passée, et elle concerne aussi : { $pieces }. Confirmez-la d’abord, celle de { $year } en dépend.',
				{ year: y, blockingYear, pieces },
			);
		case 'later_transition_posted':
			return i18nMsg(
				'vat-mode-transition-blocker-later-posted',
				'La transition de { $blockingYear } est déjà passée, et elle dépend de celle de { $year } pour : { $pieces }. Contre-passez d’abord ses écritures, passez celle de { $year }, puis confirmez de nouveau celle de { $blockingYear }.',
				{ year: y, blockingYear, pieces },
			);
		case 'not_registered_at_date':
			return i18nMsg(
				'vat-mode-transition-blocker-not-registered-at-date',
				'La société n’est pas assujettie au 1er janvier { $year }.',
				{ year: y },
			);
		default:
			return i18nMsg(
				'vat-mode-transition-blocker-unknown',
				'Un blocage que cet écran ne connaît pas empêche la confirmation ({ $code }).',
				{ code: blocker },
			);
	}
}

/** Les liens d'administration d'un blocage (AC-4), rendus à l'Administrateur seulement. */
export function blockerAdminLinks(blocker: string): { href: string; label: string }[] {
	switch (blocker) {
		case 'vat_payable_account_missing':
		case 'vat_recoverable_account_missing':
			return [{ href: '/settings/invoicing', label: i18nMsg('vat-mode-transition-link-invoicing', 'Facturation') }];
		case 'deferred_account_missing':
		case 'deferred_account_ambiguous':
			return [
				{ href: '/accounts', label: i18nMsg('vat-mode-transition-link-accounts', 'Plan comptable') },
				{ href: '/settings/vat', label: i18nMsg('vat-mode-transition-link-vat-settings', 'Paramètres TVA') },
			];
		case 'fiscal_year_unavailable':
		case 'regularization_fiscal_year_unavailable':
			return [{ href: '/settings/fiscal-years', label: i18nMsg('vat-mode-transition-link-fiscal-years', 'Exercices') }];
		default:
			return [];
	}
}
