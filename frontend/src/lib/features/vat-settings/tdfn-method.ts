/**
 * Story 86-3 (AC-14b, C-3-26) — **le** prédicat de méthode « TDFN ou taux forfaitaire » de l'écran :
 * vrai quand l'impôt se calcule au décompte, sur le chiffre d'affaires TVA comprise, sans ligne de
 * TVA. Miroir de `VatMethod::impot_au_decompte` (`kesh-core`, C-3-23). **Seul** test de ces deux
 * méthodes à l'écran d'écriture (`JournalEntryForm.svelte`, `LineAttributesDialog.svelte`) et au
 * sélecteur des codes (`codeOffertALaMethode`) ; 86-4b y ajoute `parTdfn`, qui l'appelle.
 *
 * `null` ou `undefined` (date non assujettie, réglage inconnu) : faux.
 */

import type { VatMethod, VatStatusResponse } from './vat-settings.types';

export function methodeTdfn(method: VatMethod | null | undefined): boolean {
	return method === 'net_tax_rate' || method === 'flat_rate';
}

/**
 * Story 86-4b (AC-1, C-4b-1) — **le** prédicat d'écran des documents « l'année se comptabilise TVA
 * comprise, sans ligne de TVA » : société assujettie à la date, année réglée, méthode TDFN ou taux
 * forfaitaire (`methodeTdfn`) **et** contre-prestation convenue. Miroir de la règle du serveur
 * (86-4a AC-2, `impot_au_decompte` en convenu) : prédicat recopié, comme `registrationAt`
 * (`vat-code-visibility.ts`) ; l'E2E `invoice-tdfn.spec.ts` (sondes négatives) tient les deux
 * d'accord. Reçu (non servi jusqu'à l'Epic 87, C-0-11), effective, non assujetti, année non réglée,
 * statut absent (en vol ou en échec) : faux.
 */
export function parTdfn(status: VatStatusResponse | null | undefined): boolean {
	if (!status?.subject || !status.setting) return false;
	return methodeTdfn(status.setting.method) && status.setting.consideration === 'agreed';
}
