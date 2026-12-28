/**
 * Ce que dit le compte rendu des loyers du mois (Story 80-5c, AC-11), patron de
 * `reminder-error-label.ts`.
 *
 * - **Un refus** : la table, pour les codes propres au lot et ceux où une suite aide ; sinon le
 *   message du serveur, déjà traduit, qui porte bornes et comptes ; sinon le code. Jamais une ligne
 *   vide.
 * - **Un avertissement** porte sur une facture **acceptée** : jamais « Refusée ». La table n'en
 *   connaît que deux ; tous les autres passent par `texteDAvertissement`, avec son propre repli.
 *
 * ⚠️ Forme imposée par les gardes i18n : une entrée par ligne, un seul site de gabarit.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { texteDAvertissement, type DocumentWarning } from '$lib/features/invoices/invoice-warnings';
import type { LeaseBatchRefusal } from './leases.types';

export const LEASE_BATCH_LABELS: Record<string, [string, string]> = {
	LEASE_PERIOD_ALREADY_INVOICED: ['period-already-invoiced', 'Cette période a déjà sa facture.'],
	LEASE_PERIOD_OVERLAP: ['period-overlap', 'Une autre facture de ce bail couvre une partie de cette période : facturez le reste à la main.'],
	LEASE_TENANT_ARCHIVED: ['tenant-archived', 'Le locataire est archivé : réactivez son contact, puis relancez.'],
	LEASE_CHARGES_REGIME_NOT_AVAILABLE: ['charges-regime-not-available', 'Le régime des charges de ce bail n’est pas encore facturé par Kesh.'],
	LEASE_VAT_YEAR_NOT_SET: ['vat-year-not-set', 'L’année TVA { $year } n’est pas réglée : réglez-la dans les paramètres TVA, puis relancez.'],
	LEASE_VAT_MULTI_MONTH_UNSUPPORTED: ['vat-multi-month-unsupported', 'Kesh ne prépare pas une facture de plusieurs mois avec un code TVA : faites-la à la main, ou passez le bail au mois.'],
	VAT_CODE_NOT_FOUND: ['vat-code-not-found', 'Le code TVA du bail n’existe plus : choisissez-en un autre.'],
	VAT_CODE_INACTIVE: ['vat-code-inactive', 'Le code TVA est désactivé : choisissez-en un autre sur la fiche de bail.'],
	VAT_CODE_NOT_REGISTERED: ['vat-code-not-registered', 'Ce code impose la TVA, mais la société n’y est pas inscrite à cette date.'],
	VAT_CODE_NOT_VALID_FOR_METHOD: ['vat-code-not-valid-for-method', 'Ce code TVA n’est pas admis par la méthode de décompte de l’année, ou il lui manque une activité.'],
	VAT_RATE_MISSING_AT_DATE: ['vat-rate-missing-at-date', 'Aucun taux de TVA n’est actif à cette date pour ce code.'],
	VAT_CODE_REQUIRED: ['vat-code-required', 'Une ligne n’a pas de code TVA : ouvrez le brouillon et choisissez-en un.'],
	// Le message du serveur (« vous pouvez valider quand même ») vaut pour la fiche, non pour le lot.
	VAT_STATUS_TO_CONFIRM: ['vat-status-to-confirm', 'Le statut TVA de cette facture est à confirmer, et la validation du mois ne le confirme pas : ouvrez la facture et validez-la depuis sa fiche. Ces factures se valident une à une.'],
	INVOICE_NOT_FOUND: ['invoice-not-found', 'Cette facture n’existe plus.'],
	LEASE_INVOICE_NOT_FROM_LEASE: ['invoice-not-from-lease', 'Cette facture n’est pas une facture de loyer : validez-la depuis sa fiche.'],
	LEASE_INVOICE_SET_ASIDE: ['invoice-set-aside', 'Une autre facture du même locataire porte peut-être déjà ce loyer : contrôlez-la, puis validez ce brouillon depuis sa facture s’il est dû.'],
	OPTIMISTIC_LOCK_CONFLICT: ['optimistic-lock-conflict', 'La fiche ou la facture a changé entre-temps : contrôlez-la, puis relancez.'],
	ILLEGAL_STATE_TRANSITION: ['illegal-state-transition', 'Cette facture n’est plus un brouillon, ou son compte analytique est archivé.'],
	// T0 : le message du serveur (« Aucun exercice ouvert ne couvre cette date. ») ne dit pas quoi faire.
	FISCAL_YEAR_INVALID: ['fiscal-year-invalid', 'Aucun exercice ouvert ne couvre la date de la facture : contrôlez vos exercices, puis relancez.'],
	DATABASE_ERROR: ['database-error', 'Erreur technique : relancez.'],
	LEASE_TENANT_ADDRESS_INCOMPLETE: ['tenant-address-incomplete', 'Adresse incomplète : la facture ne pourra pas s’imprimer. Complétez le contact.'],
	LEASE_OTHER_INVOICE_IN_PERIOD: ['other-invoice-in-period', 'Ce loyer est peut-être déjà facturé : une autre facture du même locataire est datée ou payable dans cette période. Contrôlez qu’il n’est pas facturé deux fois.'],
};

/** Les deux avertissements que la table connaît ; un autre code va à `texteDAvertissement`. */
const AVERTISSEMENTS = ['LEASE_TENANT_ADDRESS_INCOMPLETE', 'LEASE_OTHER_INVOICE_IN_PERIOD'];

/** Le libellé d'un code de la table, ou `null`. */
function libelle(code: string, details: Record<string, unknown> | null | undefined): string | null {
	const entree = Object.hasOwn(LEASE_BATCH_LABELS, code) ? LEASE_BATCH_LABELS[code] : undefined;
	if (!entree) return null;
	return i18nMsg(`leases-code-${entree[0]}`, entree[1], { year: String(details?.year ?? '') });
}

/** Pourquoi un loyer a été refusé. */
export function texteDeRefus(r: LeaseBatchRefusal): string {
	// Annulée, la facture occupe toujours sa période : Kesh n'en prépare pas d'autre.
	if (r.errorCode === 'LEASE_PERIOD_ALREADY_INVOICED' && r.details?.status === 'cancelled') {
		return i18nMsg(
			'leases-code-period-invoice-cancelled',
			'La facture de cette période est annulée : refaites-la à la main si le loyer est dû et pas encore refacturé.'
		);
	}
	const connu = libelle(r.errorCode, r.details);
	if (connu !== null) return connu;
	const message = r.message?.trim();
	return message ? message : i18nMsg('leases-code-unknown', 'Refusée ({ $code })', { code: r.errorCode });
}

/** Ce qu'il faut contrôler sur une facture **acceptée**. */
export function texteDAvertissementDuMois(w: DocumentWarning, locale: string): string {
	const connu = AVERTISSEMENTS.includes(w.code) ? libelle(w.code, w.details) : null;
	return connu ?? texteDAvertissement(w, { locale });
}

/** Où l'on corrige : le contact du bail, les paramètres TVA, ou la facture (à défaut, le bail). */
export type LieuDeCorrection = 'contact' | 'vat' | 'invoice';

export function lieuDeCorrection(code: string): LieuDeCorrection {
	switch (code) {
		case 'LEASE_TENANT_ARCHIVED':
		case 'LEASE_TENANT_ADDRESS_INCOMPLETE':
			return 'contact';
		case 'LEASE_VAT_YEAR_NOT_SET':
			return 'vat';
		default:
			return 'invoice';
	}
}
