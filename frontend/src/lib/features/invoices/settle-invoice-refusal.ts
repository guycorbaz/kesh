/**
 * Les contrôles d'un règlement avant son envoi — Story 116-4a (#2277, D3), sortis du composant sans changer
 * ni l'ordre des refus, ni les textes : un refus à la fois, et le champ sous lequel il s'affiche.
 *
 * Ils préviennent ; le serveur reste l'autorité.
 */
import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import type { readJournalAmount } from '$lib/features/journal-entries/balance';
import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';

export type SettlementField = 'date' | 'amount' | 'bank' | 'account';
export type SettlementRefusal = { field: SettlementField; message: string };

export type SettlementDraft = {
	settledOn: string;
	/** Le premier jour admis (YYYY-MM-DD). */
	earliestDay: string;
	/** Story 116-1 (AC-10) — le premier jour d'un loyer réglé d'avance ; `null` : une facture ordinaire. */
	settlementAllowedFrom: string | null;
	/** La lecture du montant saisi, rogné. */
	reading: ReturnType<typeof readJournalAmount>;
	/**
	 * Le plus grand montant admis, `null` s'il n'est pas connu : le reste dû AU CENTIME, celui que le champ
	 * pré-remplit (le comparer au brut, 10.0050, refusait le 10.01 proposé), plus les frais de rappel non
	 * encaissés (Story 67-1b, AC 1, D9). Avec deux décimales au plus, « saisie > reste arrondi » est
	 * exactement la règle à double borne du serveur (`classify_payment`).
	 */
	maxAmount: Big | null;
	settlementType: 'bank_transfer' | 'internal_account';
	bankAccountId: number | null;
	accountId: number | null;
};

/** Nombre de décimales significatives d'un montant ; `Infinity` si illisible. */
function centimesDigits(raw: string): number {
	try {
		const canon = new Big(raw.trim()).toFixed();
		const dot = canon.indexOf('.');
		return dot < 0 ? 0 : canon.length - dot - 1;
	} catch {
		return Number.POSITIVE_INFINITY;
	}
}

/** Le premier refus, dans l'ordre date, montant, compte ; `null` : le règlement peut partir. */
export function settlementRefusal(d: SettlementDraft): SettlementRefusal | null {
	if (!d.settledOn) {
		return {
			field: 'date',
			message: i18nMsg('invoice-error-settled-on-required', 'Date de règlement obligatoire'),
		};
	}
	// Pas de borne haute : `settledOn` est une date de valeur, qui peut être
	// future (ordre programmé, décalage week-end ou jour férié).
	if (d.settledOn < d.earliestDay) {
		return {
			field: 'date',
			message: d.settlementAllowedFrom
				? i18nMsg(
						'invoice-error-settled-on-before-rent-advance',
						'La date de règlement ne peut être antérieure au { $date }.',
						{ date: formatSwissDate(d.settlementAllowedFrom) },
					)
				: i18nMsg(
						'invoice-error-settled-on-before-invoice-date',
						'La date de règlement ne peut être antérieure à la date de facture',
					),
		};
	}
	// Story 36-18a (#1174, D8) — le montant se lit comme celui d'une écriture : « 1.250 » est
	// ambigu (dix francs, ou dix mille ?), « 1'250 » et « 1,25 » sont lus ; « 1e-3 » et cinq
	// décimales sont illisibles.
	const r = d.reading;
	if (r.kind === 'ambiguous' || r.kind === 'unreadable') {
		return { field: 'amount', message: amountEntryMessage(r.kind, 2) };
	}
	if (r.kind !== 'clear' || r.value.lte(0)) {
		return {
			field: 'amount',
			message: i18nMsg('invoice-error-amount-positive', 'Le montant doit être supérieur à zéro'),
		};
	}
	// Story 25-4-c3-b (#476) : un règlement se fait au centime. Les décimales
	// se comptent sur la forme CANONIQUE de big.js — jamais sur la saisie :
	// « 10.0100 » en a quatre écrites pour une valeur au centime.
	if (centimesDigits(r.payload) > 2) {
		return {
			field: 'amount',
			message: i18nMsg(
				'invoice-error-amount-scale',
				'Le montant ne peut avoir plus de deux décimales',
			),
		};
	}
	if (d.maxAmount !== null && r.value.gt(d.maxAmount)) {
		return {
			field: 'amount',
			message: i18nMsg(
				'invoice-error-amount-over-due',
				'Le montant dépasse ce qui reste dû sur cette facture',
			),
		};
	}
	if (d.settlementType === 'bank_transfer' && d.bankAccountId === null) {
		return {
			field: 'bank',
			message: i18nMsg('invoice-error-bank-account-required', 'Choisissez un compte bancaire'),
		};
	}
	if (d.settlementType === 'internal_account' && d.accountId === null) {
		return {
			field: 'account',
			message: i18nMsg('invoice-error-account-required', 'Choisissez un compte'),
		};
	}
	return null;
}
