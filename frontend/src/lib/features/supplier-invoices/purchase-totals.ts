/**
 * Story 85-7b (AC-10, C-7b-3) — **le miroir** de `purchase_invoice_totals` et des parts d'une ligne
 * (`montants_de_ligne`, `parts_de_ligne`, `kesh-core/src/accounting/purchase.rs`, 85-7a AC-2) :
 * le total vivant du formulaire de facture fournisseur, et sa comparaison au montant du QR.
 *
 * Pur, en `big.js`. La parité est tenue par la **table de vecteurs commune**
 * (`crates/kesh-core/tests/fixtures/achat-vecteurs.json`, que Rust lit aussi), par
 * `purchase-totals.test.ts`. Ce module ne recalcule pas l'« année servie » (C-7b-8) : il donne les
 * parts d'une écriture **codée** ; une ligne sans code (`deductiblePct` nul) se lit comme
 * l'écriture d'avant — sa TVA déductible en entier si elle est ordinaire.
 *
 * - **TVA facturée** : `vatAmount` absent (`null`) = l'attendue — net × taux en HT
 *   (`lineVatAmount`), extraite du brut en TTC (`vatFromGross`) ; **`"0"` est une TVA nulle**,
 *   jamais l'absence (C-7a-19).
 * - **Trois formes** : *ordinaire* ; *d'acquisition* (TVA 0, brut = montant facturé, impôt sur les
 *   acquisitions = `lineVatAmount(net, taux du code)`) ; *de TVA seule* (le montant est la TVA).
 * - **La TVA se somme par ligne**, jamais regroupée par taux (C-3-5, C-7a-7).
 */

import Big from 'big.js';
import { lineVatAmount, vatFromGross } from '$lib/features/journal-entries/vat-amount';
import { scinderTva } from '$lib/features/journal-entries/vat-lines';

/** La forme d'une ligne (85-7a AC-2), au vocabulaire de la table de vecteurs. */
export type FormeAchat = 'ordinary' | 'acquisition' | 'vat_only';

/** Une ligne telle que le miroir la lit (le schéma d'entrée des vecteurs de 85-7a AC-15). */
export interface LigneMiroir {
	form: FormeAchat;
	/** Le montant saisi : net en HT, brut en TTC, la TVA pour une ligne de TVA seule. */
	lineTotal: string;
	/** Le taux de la TVA facturée (0 pour une acquisition et une TVA seule). */
	vatRate: string;
	/** La TVA facturée saisie ; `null` ou absente : l'attendue. */
	vatAmount?: string | null;
	/** Le taux du code à la date (impôt sur les acquisitions) ; `null` sans code ou sans taux. */
	codeRate?: string | null;
	/** La part déductible du code ; `null` : ligne sans code. */
	deductiblePct?: string | null;
}

/** Les montants d'une ligne (chaînes décimales à deux décimales). */
export interface MontantsAchat {
	net: string;
	vat: string;
	gross: string;
	deductibleVat: string;
	nonDeductibleVat: string;
	acquisitionTax: string;
}

/** Les totaux : par ligne et leurs sommes. */
export interface TotauxAchat extends MontantsAchat {
	lignes: MontantsAchat[];
}

const ZERO: MontantsAchat = {
	net: '0.00',
	vat: '0.00',
	gross: '0.00',
	deductibleVat: '0.00',
	nonDeductibleVat: '0.00',
	acquisitionTax: '0.00',
};

const f2 = (b: Big) => b.toFixed(2);
/**
 * Un montant de ligne **à sa pleine précision** (jamais arrondi ici) : une ligne qui n'est pas au
 * centime (refusée à l'envoi, `lineNotInCentimes`) se lit `99.9999` au total vivant, non `100.00`.
 */
const exact = (b: Big) => b.toFixed();

/** Le net, la TVA, le brut et les parts d'**une** ligne (miroir de `montants_de_ligne` et `parts_de_ligne`). */
export function montantsDeLigneAchat(pricesIncludeVat: boolean, l: LigneMiroir): MontantsAchat {
	const montant = new Big(l.lineTotal);
	const pct = l.deductiblePct ?? null;
	if (l.form === 'vat_only') {
		const [deductible, nonDeductible] = pct === null ? ['0.00', '0.00'] : scinderTva(exact(montant), pct);
		return { net: '0.00', vat: exact(montant), gross: exact(montant), deductibleVat: deductible, nonDeductibleVat: nonDeductible, acquisitionTax: '0.00' };
	}
	if (l.form === 'acquisition') {
		if (pct === null || l.codeRate === null || l.codeRate === undefined) {
			return { ...ZERO, net: exact(montant), gross: exact(montant) };
		}
		const impot = lineVatAmount(exact(montant), l.codeRate);
		const [deductible, nonDeductible] = scinderTva(impot, pct);
		return { net: exact(montant), vat: '0.00', gross: exact(montant), deductibleVat: deductible, nonDeductibleVat: nonDeductible, acquisitionTax: impot };
	}
	const saisie = l.vatAmount ?? null;
	const tva =
		saisie !== null
			? new Big(saisie)
			: new Big(pricesIncludeVat ? vatFromGross(l.lineTotal, l.vatRate) : lineVatAmount(l.lineTotal, l.vatRate));
	const net = pricesIncludeVat ? montant.minus(tva) : montant;
	const brut = pricesIncludeVat ? montant : montant.plus(tva);
	const [deductible, nonDeductible] = pct === null ? [f2(tva), '0.00'] : scinderTva(f2(tva), pct);
	return { net: exact(net), vat: f2(tva), gross: exact(brut), deductibleVat: deductible, nonDeductibleVat: nonDeductible, acquisitionTax: '0.00' };
}

/**
 * Les totaux d'une facture fournisseur (miroir de `purchase_invoice_totals`) : par ligne et Σ.
 * Une ligne `null` (saisie qui ne se lit pas encore) compte zéro, à son rang.
 */
export function totauxAchat(pricesIncludeVat: boolean, lignes: readonly (LigneMiroir | null)[]): TotauxAchat {
	const parLigne = lignes.map((l) => (l === null ? ZERO : montantsDeLigneAchat(pricesIncludeVat, l)));
	const somme = (champ: keyof MontantsAchat) => exact(parLigne.reduce((acc, m) => acc.plus(new Big(m[champ])), new Big(0)));
	return {
		lignes: parLigne,
		net: somme('net'),
		vat: somme('vat'),
		gross: somme('gross'),
		deductibleVat: somme('deductibleVat'),
		nonDeductibleVat: somme('nonDeductibleVat'),
		acquisitionTax: somme('acquisitionTax'),
	};
}
