/**
 * Story 87-4 (AC-14, AC-17) — les libellés de l'échéancier de la TVA, traduits par `i18nMsg`
 * (repli français égal à la valeur fr-CH). **`switch` littéraux, sans clé composée** ; une valeur
 * inconnue (bundle périmé) s'affiche brute, avec un `console.warn`.
 *
 * Les statuts de paiement ne sont **pas** ici : l'écran emploie `vatReturnPaymentStatusLabel` et
 * `vatPaymentStatusTone` de l'Epic 104 (mêmes mots que le panneau Paiement du décompte).
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import type { StatusTone } from '$lib/components/ui/status-badge';

/** Le libellé d'un statut d'échéance (sept valeurs). */
export function vatDeadlineStatusLabel(status: string): string {
	switch (status) {
		case 'not_registered':
			return i18nMsg('vat-calendar-status-not-registered', 'Non inscrit');
		case 'filed':
			return i18nMsg('vat-calendar-status-filed', 'Déposé');
		case 'reopened':
			return i18nMsg('vat-calendar-status-reopened', 'Rouvert');
		case 'overdue':
			return i18nMsg('vat-calendar-status-overdue', 'En retard');
		case 'draft':
			return i18nMsg('vat-calendar-status-draft', 'En brouillon');
		case 'to_file':
			return i18nMsg('vat-calendar-status-to-file', 'À déposer');
		case 'upcoming':
			return i18nMsg('vat-calendar-status-upcoming', 'À venir');
		default:
			console.warn('[vatDeadlineStatusLabel] statut inconnu :', status);
			return status;
	}
}

/** Le ton de la pastille d'un statut d'échéance ; `neutral` pour une valeur inconnue. */
export function vatDeadlineStatusTone(status: string): StatusTone {
	switch (status) {
		case 'filed':
			return 'success';
		case 'overdue':
			return 'danger';
		case 'reopened':
		case 'draft':
		case 'to_file':
			return 'warning';
		case 'upcoming':
			return 'info';
		default:
			return 'neutral';
	}
}

/** Le libellé du statut d'un délai de correction (84-5). */
export function vatCorrectionStatusLabel(status: string): string {
	switch (status) {
		case 'open':
			return i18nMsg('vat-calendar-correction-status-open', 'Ouvert');
		case 'finalized':
			return i18nMsg('vat-calendar-correction-status-finalized', 'Finalisé');
		case 'deadline_passed':
			return i18nMsg('vat-calendar-correction-status-deadline-passed', 'Délai passé');
		default:
			console.warn('[vatCorrectionStatusLabel] statut inconnu :', status);
			return status;
	}
}

/** Le libellé de la base du chiffre d'affaires approché. */
export function vatTurnoverBasisLabel(basis: string): string {
	switch (basis) {
		case 'vat_codes':
			return i18nMsg('vat-calendar-turnover-basis-vat-codes', 'd’après les ventes codées');
		case 'revenue_accounts':
			return i18nMsg('vat-calendar-turnover-basis-revenue-accounts', 'd’après les comptes de produits');
		default:
			console.warn('[vatTurnoverBasisLabel] base inconnue :', basis);
			return basis;
	}
}

/** La part d'un acompte, en toutes lettres (un quart, la moitié) ; une autre part, brute. */
export function vatInstalmentShareLabel(share: string): string {
	switch (share) {
		case '0.25':
			return i18nMsg('vat-calendar-instalment-share-quarter', 'un quart de l’impôt attendu');
		case '0.50':
		case '0.5':
			return i18nMsg('vat-calendar-instalment-share-half', 'la moitié de l’impôt attendu');
		default:
			console.warn('[vatInstalmentShareLabel] part inconnue :', share);
			return share;
	}
}

/** Le libellé du statut d'un acompte légal (`expected`) ; les autres sont ceux du paiement. */
export function vatInstalmentExpectedLabel(): string {
	return i18nMsg('vat-calendar-instalment-status-expected', 'Attendu');
}
