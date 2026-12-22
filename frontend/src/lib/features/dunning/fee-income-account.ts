/**
 * Story 67-1b (#401, D2, D32) — le compte de produit des frais de rappel encaissés.
 *
 * Un seul endroit dit quels comptes le serveur accepte (`PUT
 * /api/v1/company/dunning-settings`, refus `DUNNING_FEE_ACCOUNT_INVALID`) et comment
 * l'écran nomme le compte désigné : les réglages des rappels, le dialogue de
 * règlement et la fenêtre du règlement groupé s'en servent.
 */

import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import {
	withoutForeignCurrency,
	type AccountResponse,
} from '$lib/features/accounts/accounts.types';

/**
 * Les comptes qu'on peut désigner : **actifs, imputables, de produit, en CHF**
 * (`currency` absente), et jamais un compte de créance (rôle `Receivable` ; le
 * serveur refuse aussi le compte de créance des réglages de facturation, qui n'est
 * pas un compte de produit). La liste que le serveur accepte, non « imputables en
 * CHF » seulement.
 */
export function eligibleFeeIncomeAccounts(accounts: AccountResponse[]): AccountResponse[] {
	return withoutForeignCurrency(accounts).filter(
		(a) => a.active && a.postable && a.accountType === 'Revenue' && a.role !== 'Receivable',
	);
}

/**
 * Le libellé « numéro nom » d'un compte, repli `#id` quand il n'est pas dans la
 * liste (même patron que `accountLabel` du règlement groupé). Un compte archivé
 * (présent dans la liste complète) porte le marqueur « (archivé) », comme aux réglages de facturation.
 * Le dialogue de règlement ne reçoit que les comptes actifs : un compte de frais archivé
 * y apparaît en `#id`, angle mort assumé (les paiements qui portent des frais sont alors
 * refusés, revue de la fusion de la 112-5b ; suivi par #2203).
 */
export function feeAccountLabel(accounts: AccountResponse[], id: number): string {
	const a = accounts.find((x) => x.id === id);
	if (!a) return `#${id}`;
	const base = `${a.number} ${a.name}`;
	return a.active ? base : `${base} ${i18nMsg('dunning-fee-account-archived', '(archivé)')}`;
}

/**
 * L'écran tient-il le compte pour **non désigné** ? Vrai quand aucun compte n'est
 * désigné (`null`), ou quand le compte désigné n'est plus admissible (devenu
 * inactif, non imputable… : le serveur le tient alors pour non désigné et refuse
 * l'encaissement). `undefined` (réglages non lus) : on ne sait pas, faux — le
 * serveur tranche.
 *
 * `eligible` vaut `null` quand la liste des comptes n'est pas connue : seul le cas
 * `null` est alors jugé.
 */
export function feeAccountMissing(
	feeIncomeAccountId: number | null | undefined,
	eligible: AccountResponse[] | null,
): boolean {
	if (feeIncomeAccountId === undefined) return false;
	if (feeIncomeAccountId === null) return true;
	if (eligible === null) return false;
	return !eligible.some((a) => a.id === feeIncomeAccountId);
}
