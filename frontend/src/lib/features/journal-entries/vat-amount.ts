/**
 * Le montant de TVA d'une ligne, sans autre dépendance que la lecture des montants.
 *
 * Module à part (Story 81-5a, revue de code P1, L-3) : `vat-lines.ts` le lisait dans
 * l'ancien module de l'assistant d'achat, qui importait `fx-lines.ts`, qui importe
 * `vat-lines.ts` — un cycle d'import à l'exécution. Story 82-1b (AC-4) : ce module ayant
 * disparu avec le calcul frontal de l'assistant, ses appelants (`vat-lines.ts`, facture
 * fournisseur) l'importent ici ; il ne déménage pas dans `vat-lines.ts`, pour la même raison.
 *
 * **Parité backend (DC-c2)** : réplique EXACTEMENT
 * `kesh_core::accounting::line_vat_amount(base_ht, rate_percent)` —
 * `round(base × taux ÷ 100, 2)` avec arrondi **half-up away-from-zero**.
 */

import Big from 'big.js';
import { parseAmount } from './balance';

/**
 * Montant de TVA pour une base HT et un taux en pourcent, arrondi au centime
 * (half-up away-from-zero), en parité exacte avec le backend `line_vat_amount`.
 *
 * @param ht base HT (string, virgule ou point acceptés)
 * @param ratePercent taux en pourcent (string, ex. `"8.10"`)
 * @returns montant TVA à 2 décimales (string, ex. `"81.00"`)
 */
export function lineVatAmount(ht: string, ratePercent: string): string {
	// `parseAmount` normalise virgule → point avant `new Big(...)` (DRY, H1).
	const base = parseAmount(ht);
	const rate = parseAmount(ratePercent);
	return base.times(rate).div(100).round(2, Big.roundHalfUp).toFixed(2);
}

/**
 * Story 85-7b (AC-10) — la TVA **contenue** dans un montant TVA comprise, en parité exacte avec
 * le backend `vat_from_gross` (`kesh-core`, `accounting/vat.rs`) : `brut × taux ÷ (100 + taux)`,
 * arrondie au centime demi loin de zéro, un seul arrondi.
 *
 * @param gross montant TVA comprise (string, virgule ou point acceptés)
 * @param ratePercent taux en pourcent (string, ex. `"8.1"`)
 * @returns montant TVA à 2 décimales (string, ex. `"8.10"`)
 */
export function vatFromGross(gross: string, ratePercent: string): string {
	const brut = parseAmount(gross);
	const rate = parseAmount(ratePercent);
	return brut.times(rate).div(rate.plus(100)).round(2, Big.roundHalfUp).toFixed(2);
}
