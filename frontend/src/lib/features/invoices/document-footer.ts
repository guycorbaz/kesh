/**
 * Story 85-4b (AC-7, C-4b-1) — **le miroir frontal du pied** d'un document, pur, en `big.js` :
 * ce que montre le pied **pendant la saisie**, sans appel au serveur à chaque frappe. À la
 * relecture d'une pièce enregistrée, le pied suit `footer` (le serveur), jamais ce miroir : aucun
 * troisième calcul.
 *
 * Miroir de `kesh_core::accounting::pied::pied` (85-3), tenu par la **même table de vecteurs**
 * (`crates/kesh-core/tests/fixtures/pied-vecteurs.json`, lue par `document-footer.test.ts`) :
 *
 * - les lignes de montant nul ne créent aucune entrée ; le montant d'une ligne vient de
 *   `computeLineTotal`, **jamais recalculé ici** ;
 * - par taux (normalisé à deux décimales : `8.1` et `8.10` ne font qu'un) : `per_line` somme les
 *   TVA arrondies au centime ligne par ligne, `per_rate` arrondit une fois la TVA du net du taux
 *   (« demi loin de zéro », `Big.roundHalfUp`) ;
 * - brut = net + TVA ; arrondi aux 5 centimes du brut (calculé si le réglage est actif, ou
 *   **figé** : celui de la pièce émise) ; total = brut + arrondi ;
 * - une ligne `gross` (TTC) rend le **refus déclaré**, sans calcul : la branche TTC est portée
 *   par la story 8.3 de l'Epic 88, que ce miroir ne duplique pas.
 *
 * Il rend la structure que le serveur sert (`DocumentFooterData`), les taux positifs seuls en
 * `vatByRate`, taux décroissants : le composant `DocumentFooter` ne lit que celle-là.
 */

import Big from 'big.js';
import type { TypeDePrix } from '$lib/features/products/price-type';
import type { DocumentFooterData, FooterVatRate, VatRounding } from './invoices.types';

/**
 * La règle d'une pièce **neuve** : miroir de `VatRounding::POUR_UNE_PIECE_NEUVE` (`kesh-core`,
 * `accounting/pied.rs`, 85-3 AC-9). Un brouillon relu prend la règle de sa réponse.
 */
export const REGLE_D_ARRONDI_PIECE_NEUVE: VatRounding = 'per_rate';

/** Une ligne chiffrée du pied : son montant (`computeLineTotal`), son taux, son type de prix. */
export type LigneDuPied = { montant: string; taux: string; typePrix: TypeDePrix };

/** L'arrondi aux 5 centimes : calculé (réglage de la société) ou figé (pièce émise). */
export type ArrondiDuPied = { calcule: boolean } | { fige: string };

/** Le refus d'une ligne TTC, tant que la story 8.3 de l'Epic 88 n'est pas livrée. */
export type RefusDuPied = 'TYPE_NON_SERVI';

export type ResultatDuPied = { ok: true; pied: DocumentFooterData } | { ok: false; refus: RefusDuPied };

/** `Big.roundHalfUp` : l'équidistant **loin de zéro**, la stratégie du serveur. */
const DEMI_LOIN_DE_ZERO = 1;
/** `Big.roundHalfEven` : la normalisation des taux (`round_dp` de `rust_decimal`). */
const DEMI_PAIR = 2;

/** La TVA d'un montant à un taux, au centime (`line_vat_amount` de `kesh-core`). */
function tvaAuCentime(montant: Big, taux: Big): Big {
	return montant.times(taux).div(100).round(2, DEMI_LOIN_DE_ZERO);
}

/** L'arrondi aux 5 centimes du brut : `arrondi(brut) − brut` (`Money::round_to_5_centimes`). */
function arrondiCinqCentimes(brut: Big): Big {
	return brut.times(20).round(0, DEMI_LOIN_DE_ZERO).div(20).minus(brut);
}

/** Le pied des lignes d'un document (voir l'en-tête du module). */
export function piedDesLignes(
	lignes: readonly LigneDuPied[],
	regle: VatRounding,
	arrondi: ArrondiDuPied,
): ResultatDuPied {
	const chiffrees = lignes.filter((l) => !new Big(l.montant).eq(0));
	if (chiffrees.some((l) => l.typePrix === 'gross')) return { ok: false, refus: 'TYPE_NON_SERVI' };

	type Groupe = { taux: Big; net: Big; tvaParLigne: Big };
	const groupes = new Map<string, Groupe>();
	for (const l of chiffrees) {
		const taux = new Big(l.taux);
		const cle = taux.round(2, DEMI_PAIR).toFixed(2);
		const montant = new Big(l.montant);
		const g = groupes.get(cle) ?? { taux: new Big(cle), net: new Big(0), tvaParLigne: new Big(0) };
		g.net = g.net.plus(montant);
		g.tvaParLigne = g.tvaParLigne.plus(tvaAuCentime(montant, taux));
		groupes.set(cle, g);
	}

	const parTaux = [...groupes.values()]
		.map((g) => {
			const tva = regle === 'per_line' ? g.tvaParLigne : tvaAuCentime(g.net, g.taux);
			return { taux: g.taux, net: g.net, tva, brut: g.net.plus(tva) };
		})
		.sort((a, b) => b.taux.cmp(a.taux));

	const net = parTaux.reduce((s, t) => s.plus(t.net), new Big(0));
	const brut = parTaux.reduce((s, t) => s.plus(t.brut), new Big(0));
	const ecart =
		'fige' in arrondi ? new Big(arrondi.fige) : arrondi.calcule ? arrondiCinqCentimes(brut) : new Big(0);

	const vatByRate: FooterVatRate[] = parTaux
		.filter((t) => t.taux.gt(0))
		.map((t) => ({ rate: t.taux.toFixed(2), net: t.net.toFixed(4), vat: t.tva.toFixed(2), gross: t.brut.toFixed(4) }));

	return {
		ok: true,
		pied: {
			net: net.toFixed(4),
			vatByRate,
			gross: brut.toFixed(4),
			// Le brut peut porter des fractions de centime (montants de ligne à 4 décimales) :
			// l'écart garde ses quatre décimales, comme au serveur ; l'affichage l'arrondit.
			rounding: ecart.toFixed(4),
			total: brut.plus(ecart).toFixed(4),
		},
	};
}
