//! Calcul de la TVA d'une ligne (FR55), et ventilation d'un solde.
//!
//! La TVA d'une ligne est arrondie au centime en arrondi commercial (demi vers
//! le haut, [`line_vat_amount`]). Le **pied** d'une facture ou d'un avoir client
//! (net, TVA par taux, brut, arrondi, total) n'est plus calculé ici : il est
//! défini une seule fois par [`super::pied`] (Story 85-3), selon la règle figée
//! sur la pièce — **par ligne pour `per_line`** (les pièces d'avant l'Epic 85 :
//! TVA arrondie ligne par ligne puis sommée, l'ancien interdit DC7), **par taux
//! pour `per_rate`** (les pièces neuves, décision du 2026-12-06 : la TVA d'un
//! taux est arrondie une fois, au centime).
//!
//! Toute l'arithmétique est en [`rust_decimal::Decimal`] — jamais de `f64`.

use super::pied::TauxPied;
use crate::types::Money;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Un taux court pour le texte, sans zéro final, au séparateur décimal de la
/// langue : `8.10` → `"8,1"` pour une locale française (`fr-CH`, `fr`), `"8.1"`
/// en allemand, en italien et en anglais ; `100.00` → `"100"`, `0.00` → `"0"`.
/// Le « % » est l'affaire de l'appelant. Décision du mainteneur pour la release
/// des Epics 81 à 83 : la virgule en français, le point ailleurs. Le pendant
/// frontend est `formatSwissRate` (`frontend/src/lib/shared/utils/amount-format.ts`) ;
/// les deux lisent la même table de cas, `kesh-core/tests/fixtures/taux-courts.json`.
pub fn taux_court(rate: Decimal, locale: &str) -> String {
    let texte = rate.normalize().to_string();
    if locale.to_ascii_lowercase().starts_with("fr") {
        texte.replace('.', ",")
    } else {
        texte
    }
}

/// Calcule le montant de TVA d'une ligne à partir de sa base HT et de son
/// taux, arrondi au centime en **arrondi commercial** (`MidpointAwayFromZero`,
/// demi vers le haut) via [`Money::round_to_centimes`].
///
/// # Unité du taux
///
/// `rate_percent` est exprimé en **pourcent** (ex. `8.1` pour 8.1 %, comme la
/// colonne `invoice_lines.vat_rate DECIMAL(5,2)` qui stocke `8.10`), **pas** en
/// décimal (`0.081`). La division par 100 en dépend.
///
/// # Une ligne, ou un taux
///
/// Cette fonction arrondit **un** montant. Le pied d'une pièce `per_line`
/// l'applique ligne par ligne puis somme ; celui d'une pièce `per_rate`
/// l'applique une fois à la base de chaque taux ([`super::pied`]).
///
/// # Exemples
///
/// ```
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::vat::line_vat_amount;
///
/// assert_eq!(line_vat_amount(dec!(100), dec!(8.1)), dec!(8.10));
/// ```
pub fn line_vat_amount(base_ht: Decimal, rate_percent: Decimal) -> Decimal {
    Money::new(base_ht * rate_percent / dec!(100))
        .round_to_centimes()
        .amount()
}

/// La TVA **contenue** dans un montant TVA comprise (Story 82-1a, AC-1) :
/// `gross × rate / (100 + rate)`, arrondie au centime par le même arrondi que
/// [`line_vat_amount`] ([`Money::round_to_centimes`], demi loin de zéro) — un
/// seul arrondi, jamais un second.
///
/// `rate_percent` est en **pourcent** (`8.1` pour 8,1 %), comme pour
/// [`line_vat_amount`]. Réemployée par l'assistant de TVA de la saisie
/// (`vat_assistant`) et par le codage des documents (story TVA-8.3, choix
/// C-82-1-6).
///
/// # Écart au contrôle base × taux (Story 82-5a, AC-1)
///
/// Avec `base = gross − tva` (la base absorbe l'arrondi, `base + tva = gross`
/// exactement), l'attendu du contrôle de 81-4b, `line_vat_amount(base, rate)`,
/// est à **au plus un centime** de `tva` pour tout taux `≤ 100` : soit
/// `x = gross·t/(100+t)` et `tva = x + e`, `|e| ≤ 0,005` ; alors
/// `base·t/100 − tva = −e·(1 + t/100)`, au plus `0,01` en valeur absolue ;
/// l'arrondi de `base·t/100` en est à au plus `0,005`, et les deux valeurs étant
/// sur la grille du centime, l'écart est d'au plus `0,01` — sous la tolérance de
/// l'avertissement `VAT_AMOUNT_DEVIATION` pour un groupe qui porte une ligne de
/// TVA. La scission d'une part déductible (`scinder_tva`) le conserve. ⚠️ Un
/// groupe **sans** ligne de TVA (part déductible nulle, ou `tva` nulle) dont
/// l'attendu n'est pas nul peut avertir d'un centime (C-82-5-28).
///
/// ⚠️ **L'appelant borne l'entrée** (choix C-82-1a-5) : la multiplication de
/// `Decimal` panique au dépassement ; la route de l'assistant plafonne le montant
/// à `MAX_LINE_TOTAL` (10¹²) avant tout calcul.
///
/// # Exemples
///
/// ```
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::vat::vat_from_gross;
///
/// assert_eq!(vat_from_gross(dec!(108.10), dec!(8.1)), dec!(8.10));
/// assert_eq!(vat_from_gross(dec!(100), dec!(8.1)), dec!(7.49));
/// ```
pub fn vat_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal {
    Money::new(gross * rate_percent / (dec!(100) + rate_percent))
        .round_to_centimes()
        .amount()
}

/// Le TTC de lignes à **TVA arrondie par ligne** : Σ de
/// `line_total + line_vat_amount(line_total, vat_rate)`.
///
/// ⛔ **Réservé aux factures fournisseur** (`purchase.rs`, C-3-5, C-3-7) : leur
/// règle est par ligne. Ce n'est **pas** le total d'une facture ou d'un avoir
/// client — celui-là est le pied ([`super::pied::pied`], Story 85-3), seule
/// définition du montant dû des documents de vente, selon la règle de la pièce.
pub fn total_ttc_par_ligne<I>(lines: I) -> Decimal
where
    I: IntoIterator<Item = (Decimal, Decimal)>,
{
    lines
        .into_iter()
        .fold(Decimal::ZERO, |acc, (line_total, vat_rate)| {
            acc + line_total + line_vat_amount(line_total, vat_rate)
        })
}

/// La part de TVA corrigée d'un **solde** (Story 25-4-d2a, #384), pour un taux
/// ou, depuis la Story 85-5, pour un code de la vente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatRateShare {
    /// Taux en **pourcent** (ex. `dec!(8.10)`).
    pub rate_percent: Decimal,
    /// Part de la base HT soldée, au centime. Informative pour une part non
    /// codée (Story 25-4-d2c) ; base déclarée de la ligne de TVA d'une part
    /// codée (Story 85-5, AC-6).
    pub base_ht: Decimal,
    /// TVA corrigée de la part, au centime.
    pub vat_amount: Decimal,
    /// Le code TVA de la vente dont la part hérite (Story 85-5, AC-5) ; `None`
    /// pour une part ventilée par taux (facture ou écriture de vente non codée,
    /// soldes d'avant la Story 85-5).
    pub vat_code_id: Option<i64>,
}

/// Une entrée de la ventilation d'un solde (Story 85-5, AC-5) : un taux du pied
/// de la facture, ou un code d'un taux, avec sa base et sa TVA selon la règle de
/// la pièce. Construite par [`entrees_par_taux`] ou [`entrees_par_code`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeVentilation {
    /// Le code, `None` pour une entrée par taux.
    pub code_id: Option<i64>,
    /// Taux en pourcent.
    pub taux: Decimal,
    /// Base hors taxe de l'entrée.
    pub net: Decimal,
    /// TVA de l'entrée, au centime.
    pub tva: Decimal,
}

/// Les entrées **par taux** d'un pied (facture ou écriture de vente non codée) :
/// une par taux, dans l'ordre du pied (taux décroissants), `code_id = None`.
pub fn entrees_par_taux(par_taux: &[TauxPied]) -> Vec<EntreeVentilation> {
    par_taux
        .iter()
        .map(|t| EntreeVentilation {
            code_id: None,
            taux: t.taux,
            net: t.net,
            tva: t.tva,
        })
        .collect()
}

/// Les entrées **par code** d'un pied (facture et écriture de vente codées,
/// Story 85-5) : les `par_code` de chaque taux, **réunis par code** (un code
/// porté par deux comptes de produit forme une seule entrée), taux décroissants
/// puis codes croissants, `None` en dernier.
pub fn entrees_par_code(par_taux: &[TauxPied]) -> Vec<EntreeVentilation> {
    use super::pied::CleCode;
    use std::collections::BTreeMap;
    let mut sortie = Vec::new();
    for t in par_taux {
        let mut par_code: BTreeMap<CleCode, (Decimal, Decimal)> = BTreeMap::new();
        for c in &t.par_code {
            let e = par_code.entry(CleCode(c.code_id)).or_default();
            e.0 += c.net;
            e.1 += c.tva;
        }
        sortie.extend(
            par_code
                .into_iter()
                .map(|(code, (net, tva))| EntreeVentilation {
                    code_id: code.0,
                    taux: t.taux,
                    net,
                    tva,
                }),
        );
    }
    sortie
}

/// La part d'un montant `x` de l'entrée au prorata du solde, au centime :
/// `amount × x / total_ttc`, arrondie demi loin de zéro
/// ([`Money::round_to_centimes`]).
///
/// **La** formule du prorata au centime : le solde
/// ([`write_off_vat_shares`], [`une_base_non_nulle`]) et, depuis la Story 87-2a
/// (AC-5, C-2a-6), le transfert d'un règlement en contre-prestations reçues
/// ([`super::vat_transfert::calculer_transfert`]) l'appellent ; aucune seconde
/// fonction n'est écrite. [`parts_sans_tva`] n'y passe **pas** (répartition au
/// plus fort reste, revue de code P2 M-1 de la Story 85-5).
///
/// ⛔ Précondition **`total_ttc ≠ 0`**, à la charge de l'appelant (la division
/// par zéro panique) : chaque appelant garde `total_ttc > 0` avant l'appel.
pub fn au_prorata(x: Decimal, total_ttc: Decimal, amount: Decimal) -> Decimal {
    Money::new(amount * x / total_ttc)
        .round_to_centimes()
        .amount()
}

/// `true` si une entrée au moins a une **base** non nulle au prorata (arrondie au
/// centime) — la portée de la décision de codage d'un solde (Story 85-5, AC-1) :
/// taxée ou sans TVA, ces dernières n'étant pas dans la sortie de
/// [`write_off_vat_shares`]. `total_ttc <= 0` ou `amount <= 0` → `false`.
pub fn une_base_non_nulle(
    entrees: &[EntreeVentilation],
    total_ttc: Decimal,
    amount: Decimal,
) -> bool {
    total_ttc > Decimal::ZERO
        && amount > Decimal::ZERO
        && entrees
            .iter()
            .any(|e| !au_prorata(e.net, total_ttc, amount).is_zero())
}

/// Les parts **sans TVA** d'un solde, par code (Story 85-5, AC-7 ; revue de
/// code P1, H1) : `(code, base au prorata)` des entrées à code posé et taux nul
/// (le taux du code à la date de la vente, porté par la ligne : un code sans
/// catégorie de taux, ou à taux nul), base non nulle. Jugé sur le code et son
/// taux, non sur le montant : une part taxée dont la TVA s'arrondit à zéro n'en
/// est pas. Les bases d'un même code sont réunies, codes croissants. Seule
/// fonction des parts sans TVA (revue de code P3, L3 : `codes_sans_tva`, morte
/// en production, est retirée ; les codes de `untaxed_part` en sont tirés).
///
/// La base est celle que le solde porte en **ligne de base codée au débit**,
/// pour que le formulaire réduise le chiffre de la vente.
///
/// Revue de code P2 (M-1) : les bases ne s'arrondissent **pas** une à une — deux
/// bases de 50.005 donneraient 50.01 + 50.01 = 100.02 pour un solde de 100.01,
/// plus que le débit de la nature. Leur total, la part sans TVA du solde au
/// centime, se **répartit au plus fort reste** entre les codes par la fonction
/// de répartition du pied ([`super::pied::repartir_au_plus_fort_reste`], Story
/// 85-3 : une seule règle de répartition au centime pour toute la TVA des
/// documents) ; la somme des bases égale donc le total arrondi.
pub fn parts_sans_tva(
    entrees: &[EntreeVentilation],
    total_ttc: Decimal,
    amount: Decimal,
) -> Vec<(i64, Decimal)> {
    use std::collections::BTreeMap;
    if total_ttc <= Decimal::ZERO || amount <= Decimal::ZERO {
        return Vec::new();
    }
    // Les parts exactes par code (non arrondies).
    let mut exactes: BTreeMap<i64, Decimal> = BTreeMap::new();
    for e in entrees.iter().filter(|e| e.taux.is_zero()) {
        if let Some(code) = e.code_id {
            *exactes.entry(code).or_insert(Decimal::ZERO) += amount * e.net / total_ttc;
        }
    }
    let exactes: Vec<(i64, Decimal)> = exactes.into_iter().collect();
    let total = Money::new(exactes.iter().map(|(_, b)| *b).sum::<Decimal>())
        .round_to_centimes()
        .amount();
    // Sous le contrat (total au centime, à moins d'un centime de la somme
    // exacte), la répartition ne refuse pas ; par défense, l'arrondi part par
    // part reste le repli.
    let reparties =
        super::pied::repartir_au_plus_fort_reste(total, &exactes).unwrap_or_else(|_| {
            exactes
                .iter()
                .map(|(c, b)| (*c, Money::new(*b).round_to_centimes().amount()))
                .collect()
        });
    reparties
        .into_iter()
        .filter(|(_, b)| !b.is_zero())
        .collect()
}

/// Ventile, au prorata du pied de la facture, la TVA que corrige le **solde**
/// d'un montant `amount` (escompte accordé, perte sur débiteur — Story 25-4-d2a)
/// — **la** fonction de ventilation, par taux ou par code selon ses entrées
/// (Story 85-5, AC-5 : il n'y en a pas de seconde).
///
/// Une diminution de contre-prestation (LTVA art. 41) corrige la TVA dans la
/// proportion où elle réduit le prix : pour chaque entrée (un taux du pied, ou un
/// code d'un taux — [`entrees_par_taux`], [`entrees_par_code`] —, selon la règle
/// de la pièce, Story 85-3), `vat_amount = amount × TVA de l'entrée / total_ttc`
/// et `base_ht = amount × base de l'entrée / total_ttc`, chacun arrondi au
/// centime ([`Money::round_to_centimes`]). `total_ttc` est le total **figé** du
/// pied (`Pied.total`, arrondi à 5 centimes compris : cette part, sans TVA, n'en
/// porte pas). La formule vaut aussi pour un reste après règlement partiel : le
/// reste suit la composition du total. Ordre : celui des entrées.
///
/// Les parts dont la TVA arrondie est nulle sont **omises** (une entrée sans
/// TVA, ou une part taxée minuscule) : elles restent visibles à l'appelant dans
/// les entrées ([`parts_sans_tva`]). Le reliquat de centimes n'est réparti nulle
/// part : l'appelant impute `amount − Σ vat_amount` au compte de la nature, ce
/// qui garde l'écriture équilibrée. Chaque part porte le code de son entrée.
///
/// `total_ttc <= 0` ou `amount <= 0` → aucune part.
pub fn write_off_vat_shares(
    entrees: &[EntreeVentilation],
    total_ttc: Decimal,
    amount: Decimal,
) -> Vec<VatRateShare> {
    if total_ttc <= Decimal::ZERO || amount <= Decimal::ZERO {
        return Vec::new();
    }
    entrees
        .iter()
        .filter_map(|e| {
            let vat_amount = au_prorata(e.tva, total_ttc, amount);
            if vat_amount.is_zero() {
                return None;
            }
            Some(VatRateShare {
                rate_percent: e.taux,
                base_ht: au_prorata(e.net, total_ttc, amount),
                vat_amount,
                vat_code_id: e.code_id,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting::VatRounding;
    use crate::accounting::pied::{ArrondiPied, LignePied, Pied, pied};

    /// Le pied `per_line` de paires (montant, taux), arrondi figé donné.
    fn pied_par_ligne(lines: &[(Decimal, Decimal)], arrondi: Decimal) -> Pied {
        let lignes: Vec<LignePied> = lines.iter().map(|(m, t)| LignePied::net(*m, *t)).collect();
        pied(&lignes, VatRounding::PerLine, ArrondiPied::Fige(arrondi)).expect("pied")
    }

    /// La table commune des taux courts, lue aussi par le frontend
    /// (`amount-format.test.ts`) : les deux formats ne divergent pas.
    #[test]
    fn taux_court_suit_la_table_commune() {
        use std::str::FromStr;
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/taux-courts.json"))
                .expect("table des taux courts lisible");
        let cas = table["cas"].as_array().expect("cas");
        assert!(cas.len() >= 10, "table lue à vide");
        for c in cas {
            let taux = rust_decimal::Decimal::from_str(c["taux"].as_str().unwrap()).unwrap();
            let locale = c["locale"].as_str().unwrap();
            assert_eq!(
                super::taux_court(taux, locale),
                c["attendu"].as_str().unwrap(),
                "{c}"
            );
        }
    }

    // Story 82-1a (AC-1) — la TVA contenue dans un montant TVA comprise.

    #[test]
    fn vat_from_gross_exemples_de_la_fiche() {
        // 108.10 à 8,1 % : exactement 8.10.
        assert_eq!(vat_from_gross(dec!(108.10), dec!(8.1)), dec!(8.10));
        // 100 à 8,1 % : 7.4930… → 7.49.
        assert_eq!(vat_from_gross(dec!(100), dec!(8.1)), dec!(7.49));
        // 0 % : aucune TVA.
        assert_eq!(vat_from_gross(dec!(100), dec!(0)), dec!(0.00));
        // Un TTC à 7,7 % (2023) : 107.70 → 7.70.
        assert_eq!(vat_from_gross(dec!(107.70), dec!(7.7)), dec!(7.70));
    }

    #[test]
    fn vat_from_gross_demi_centime_loin_de_zero() {
        // Cas construit : à 100 %, la TVA contenue est la moitié ; 0.01 / 2 =
        // 0.005, arrondi demi loin de zéro (le même que `line_vat_amount`).
        assert_eq!(vat_from_gross(dec!(0.01), dec!(100)), dec!(0.01));
        assert_eq!(vat_from_gross(dec!(0.03), dec!(100)), dec!(0.02));
    }

    #[test]
    fn vat_from_gross_rend_des_centimes() {
        for (ttc, taux) in [
            (dec!(108.15), dec!(8.1)),
            (dec!(53.99), dec!(2.6)),
            (dec!(1.00), dec!(3.8)),
        ] {
            let tva = vat_from_gross(ttc, taux);
            assert_eq!(tva, tva.round_dp(2), "{ttc} à {taux}");
            assert!(tva < ttc, "{ttc} à {taux}");
        }
    }

    #[test]
    fn standard_rate() {
        // 1000.00 HT à 8.1 % = 81.00
        assert_eq!(line_vat_amount(dec!(1000), dec!(8.1)), dec!(81.00));
    }

    #[test]
    fn unit_is_percent_not_decimal() {
        // Le taux est en pourcent : 100 × 8.1 / 100 = 8.10 (et NON 0.081 × 100).
        assert_eq!(line_vat_amount(dec!(100), dec!(8.1)), dec!(8.10));
    }

    #[test]
    fn commercial_rounding_half_up() {
        // 12345.5 × 1.0 / 100 = 123.455 → 123.46 (demi vers le haut).
        assert_eq!(line_vat_amount(dec!(12345.5), dec!(1.0)), dec!(123.46));
    }

    #[test]
    fn zero_base() {
        assert_eq!(line_vat_amount(dec!(0), dec!(8.1)), dec!(0.00));
    }

    #[test]
    fn zero_rate_exempt() {
        // Taux 0 % (exonéré) → TVA nulle, quelle que soit la base.
        assert_eq!(line_vat_amount(dec!(1000), dec!(0)), dec!(0.00));
    }

    #[test]
    fn negative_base_credit_note() {
        // Avoir / contre-passation : base négative, arrondi symétrique.
        assert_eq!(line_vat_amount(dec!(-100), dec!(8.1)), dec!(-8.10));
        assert_eq!(line_vat_amount(dec!(-12345.5), dec!(1.0)), dec!(-123.46));
    }

    // --- total_ttc_par_ligne (factures fournisseur ; ex-invoice_total_ttc, #246) ---

    #[test]
    fn ttc_single_line() {
        // 100.00 @ 8.1 % → 108.10.
        assert_eq!(
            total_ttc_par_ligne([(dec!(100.00), dec!(8.1))]),
            dec!(108.10)
        );
    }

    #[test]
    fn ttc_rounds_per_line_not_on_aggregate() {
        // Deux lignes 0.05 @ 8.1 % : TVA par ligne = round(0.00405) = 0.00,
        // TTC = 0.10 (la règle par ligne des factures fournisseur).
        assert_eq!(
            total_ttc_par_ligne([(dec!(0.05), dec!(8.1)), (dec!(0.05), dec!(8.1))]),
            dec!(0.10)
        );
    }

    #[test]
    fn ttc_par_ligne_egal_au_pied_per_line() {
        // Le pied d'une pièce `per_line` et le TTC par ligne coïncident (même règle).
        let lines = [
            (dec!(100.00), dec!(8.1)),
            (dec!(12345.5), dec!(1.0)), // arrondi half-away 123.455 → 123.46
            (dec!(50.00), dec!(2.6)),
            (dec!(10.00), dec!(0)),
        ];
        assert_eq!(
            total_ttc_par_ligne(lines),
            pied_par_ligne(&lines, Decimal::ZERO).total
        );
    }

    #[test]
    fn ttc_zero_rate_equals_ht() {
        assert_eq!(
            total_ttc_par_ligne([(dec!(1234.56), dec!(0))]),
            dec!(1234.56)
        );
    }

    #[test]
    fn ttc_negative_base_symmetric() {
        // Propriété générique : robustesse sur base négative (arrondi symétrique).
        assert_eq!(
            total_ttc_par_ligne([(dec!(-100.00), dec!(8.1))]),
            dec!(-108.10)
        );
    }

    #[test]
    fn ttc_empty_is_zero() {
        assert_eq!(total_ttc_par_ligne([]), Decimal::ZERO);
    }

    // --- Story 25-4-d2a : le prorata de TVA d'un solde (sur le pied, Story 85-3) ---

    #[test]
    fn write_off_vat_shares_single_rate() {
        // 1000.00 HT à 8.1 % → TTC 1081.00 ; un escompte de 21.62 (2 %) corrige 1.62.
        let p = pied_par_ligne(&[(dec!(1000.00), dec!(8.10))], Decimal::ZERO);
        let shares =
            write_off_vat_shares(&entrees_par_taux(&p.par_taux), dec!(1081.00), dec!(21.62));
        assert_eq!(
            shares,
            vec![VatRateShare {
                rate_percent: dec!(8.10),
                base_ht: dec!(20.00),
                vat_amount: dec!(1.62),
                vat_code_id: None,
            }]
        );
    }

    // --- Story 85-5 : la ventilation par code, une seule fonction (AC-5, AC-7) ---

    /// Un pied `per_rate` de lignes (montant, taux, code).
    fn pied_code(lignes: &[(Decimal, Decimal, Option<i64>)]) -> Pied {
        let l: Vec<LignePied> = lignes
            .iter()
            .map(|(m, t, c)| LignePied {
                code_id: *c,
                ..LignePied::net(*m, *t)
            })
            .collect();
        pied(&l, VatRounding::PerRate, ArrondiPied::Fige(Decimal::ZERO)).expect("pied")
    }

    #[test]
    fn entrees_par_code_reunit_un_code_et_garde_les_codes_d_un_taux() {
        // Deux codes au même taux (7, 9), une exportation (5) à 0 %.
        let p = pied_code(&[
            (dec!(100), dec!(8.1), Some(9)),
            (dec!(50), dec!(8.1), Some(7)),
            (dec!(200), dec!(0), Some(5)),
        ]);
        let e = entrees_par_code(&p.par_taux);
        let vues: Vec<_> = e.iter().map(|x| (x.code_id, x.taux, x.net)).collect();
        assert_eq!(
            vues,
            vec![
                (Some(7), dec!(8.10), dec!(50)),
                (Some(9), dec!(8.10), dec!(100)),
                (Some(5), dec!(0.00), dec!(200)),
            ]
        );
        // La TVA des codes d'un taux égale celle du taux (répartition du pied).
        let tva: Decimal = e.iter().map(|x| x.tva).sum();
        assert_eq!(tva, p.par_taux[0].tva);
    }

    #[test]
    fn ventilation_par_code_porte_le_code_et_omet_les_parts_sans_tva() {
        let p = pied_code(&[
            (dec!(100), dec!(8.1), Some(9)),
            (dec!(200), dec!(0), Some(5)),
        ]);
        let entrees = entrees_par_code(&p.par_taux);
        let parts = write_off_vat_shares(&entrees, p.total, p.total);
        assert_eq!(
            parts,
            vec![VatRateShare {
                rate_percent: dec!(8.10),
                base_ht: dec!(100.00),
                vat_amount: dec!(8.10),
                vat_code_id: Some(9),
            }]
        );
        // L'exportation reste visible dans les entrées.
        assert_eq!(codes_sans_tva(&entrees, p.total, p.total), vec![5]);
    }

    /// Les codes des parts sans TVA (ce que nomme `untaxed_part`).
    fn codes_sans_tva(e: &[EntreeVentilation], total: Decimal, montant: Decimal) -> Vec<i64> {
        parts_sans_tva(e, total, montant)
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    }

    #[test]
    fn une_base_non_nulle_mixte() {
        let p = pied_code(&[
            (dec!(100), dec!(8.1), Some(9)),
            (dec!(200), dec!(0), Some(5)),
        ]);
        let entrees = entrees_par_code(&p.par_taux);
        assert!(une_base_non_nulle(&entrees, p.total, p.total));
    }

    /// Revue de code P1 (H1) — la base de la part sans TVA, au prorata : une vente
    /// d'exportation de 1000, escompte de 20 → base 20.00 ; mêlée à une vente
    /// taxée, la base suit le total TTC.
    #[test]
    fn la_base_des_parts_sans_tva() {
        let p = pied_code(&[(dec!(1000), dec!(0), Some(5))]);
        let e = entrees_par_code(&p.par_taux);
        assert_eq!(
            parts_sans_tva(&e, p.total, dec!(20)),
            vec![(5, dec!(20.00))]
        );
        let p = pied_code(&[
            (dec!(100), dec!(8.1), Some(9)),
            (dec!(100), dec!(0), Some(5)),
        ]);
        let e = entrees_par_code(&p.par_taux);
        // 20.81 × 100 / 208.10 = 10.00.
        assert_eq!(
            parts_sans_tva(&e, p.total, dec!(20.81)),
            vec![(5, dec!(10.00))]
        );
        assert!(parts_sans_tva(&e, p.total, dec!(0)).is_empty());
    }

    /// Revue de code P2 (M-1) — deux exportations de 150.00 sur deux codes, solde de
    /// 100.01 : chaque base exacte vaut 50.005 ; arrondies une à une, elles
    /// feraient 100.02. Au plus fort reste (égalité départagée par le code
    /// croissant), 50.01 + 50.00 = 100.01, le total au centime.
    #[test]
    fn les_bases_sans_tva_se_repartissent_au_plus_fort_reste() {
        let p = pied_code(&[(dec!(150), dec!(0), Some(5)), (dec!(150), dec!(0), Some(6))]);
        let e = entrees_par_code(&p.par_taux);
        let parts = parts_sans_tva(&e, p.total, dec!(100.01));
        assert_eq!(parts, vec![(5, dec!(50.01)), (6, dec!(50.00))]);
        let somme: Decimal = parts.iter().map(|(_, b)| *b).sum();
        assert_eq!(somme, dec!(100.01));
    }

    #[test]
    fn une_part_taxee_minuscule_n_est_pas_sans_tva() {
        // 1000 à 8,1 % : un escompte de 0.05 → base 0.05, TVA 0.00.
        let p = pied_code(&[(dec!(1000), dec!(8.1), Some(9))]);
        let e = entrees_par_code(&p.par_taux);
        assert!(write_off_vat_shares(&e, p.total, dec!(0.05)).is_empty());
        assert!(codes_sans_tva(&e, p.total, dec!(0.05)).is_empty());
        assert!(une_base_non_nulle(&e, p.total, dec!(0.05)));
        // Même escompte sur une exportation : sans TVA.
        let p = pied_code(&[(dec!(1000), dec!(0), Some(5))]);
        let e = entrees_par_code(&p.par_taux);
        assert_eq!(codes_sans_tva(&e, p.total, dec!(0.05)), vec![5]);
        // Une base qui s'arrondit à zéro : hors portée.
        assert!(!une_base_non_nulle(&e, p.total, dec!(0.004)));
        assert!(codes_sans_tva(&e, p.total, dec!(0.004)).is_empty());
    }

    #[test]
    fn la_ventilation_par_taux_reste_celle_d_avant() {
        // Entrées par taux : mêmes parts qu'avant la Story 85-5, sans code.
        let p = pied_code(&[
            (dec!(100), dec!(8.1), Some(9)),
            (dec!(100), dec!(2.6), Some(4)),
            (dec!(30), dec!(0), None),
        ]);
        let parts = write_off_vat_shares(&entrees_par_taux(&p.par_taux), p.total, p.total);
        assert_eq!(parts.len(), 2);
        assert!(parts.iter().all(|s| s.vat_code_id.is_none()));
        // Une entrée par taux sans code n'est jamais « sans TVA » (AC-7 : jugé
        // sur un code).
        assert!(codes_sans_tva(&entrees_par_taux(&p.par_taux), p.total, p.total).is_empty());
    }

    #[test]
    fn write_off_vat_shares_whole_ttc_returns_the_invoiced_vat() {
        // Solder tout le TTC corrige exactement la TVA facturée, taux par taux.
        let p = pied_par_ligne(
            &[
                (dec!(100.00), dec!(8.10)),
                (dec!(50.00), dec!(2.60)),
                (dec!(30.00), dec!(0)),
            ],
            Decimal::ZERO,
        );
        let shares = write_off_vat_shares(&entrees_par_taux(&p.par_taux), p.total, p.total);
        assert_eq!(shares.len(), 2, "le taux à 0 % ne porte aucune part");
        for (share, rate) in shares.iter().zip(p.taux_positifs()) {
            assert_eq!(share.rate_percent, rate.taux);
            assert_eq!(share.vat_amount, rate.tva);
            assert_eq!(share.base_ht, rate.net);
        }
    }

    #[test]
    fn write_off_vat_shares_several_rates_on_a_partial_remainder() {
        // TTC 100×1.081 + 100×1.026 = 210.70 ; reste 21.07 (10 %) → 0.81 et 0.26.
        let p = pied_par_ligne(
            &[(dec!(100.00), dec!(8.10)), (dec!(100.00), dec!(2.60))],
            Decimal::ZERO,
        );
        let shares =
            write_off_vat_shares(&entrees_par_taux(&p.par_taux), dec!(210.70), dec!(21.07));
        let vats: Vec<_> = shares
            .iter()
            .map(|s| (s.rate_percent, s.vat_amount))
            .collect();
        assert_eq!(
            vats,
            vec![(dec!(8.10), dec!(0.81)), (dec!(2.60), dec!(0.26))]
        );
    }

    #[test]
    fn write_off_vat_shares_rounding_part_carries_no_vat() {
        // 10.00 HT à 8.1 % → 10.81, arrondi figé −0.01 → total 10.80 : solder ce
        // total corrige la TVA des lignes (0.81), l'arrondi n'en portant aucune.
        let p = pied_par_ligne(&[(dec!(10.00), dec!(8.10))], dec!(-0.01));
        assert_eq!(p.total, dec!(10.80));
        let shares = write_off_vat_shares(&entrees_par_taux(&p.par_taux), p.total, p.total);
        assert_eq!(shares[0].vat_amount, dec!(0.81));
    }

    #[test]
    fn write_off_vat_shares_follows_the_rule_of_the_piece() {
        // Une pièce `per_rate` : la part de TVA d'un solde total est la TVA du
        // taux du pied (0.81), non la somme par ligne (0.80).
        let lignes = [
            LignePied::net(dec!(4.9950), dec!(8.10)),
            LignePied::net(dec!(4.9950), dec!(8.10)),
        ];
        let p = pied(
            &lignes,
            VatRounding::PerRate,
            ArrondiPied::Fige(Decimal::ZERO),
        )
        .unwrap();
        let shares = write_off_vat_shares(&entrees_par_taux(&p.par_taux), p.total, p.total);
        assert_eq!(shares[0].vat_amount, dec!(0.81));
    }

    #[test]
    fn write_off_vat_shares_four_decimal_amount_and_tiny_amounts() {
        let p = pied_par_ligne(&[(dec!(1000.00), dec!(8.10))], Decimal::ZERO);
        // Montant à quatre décimales : la TVA reste au centime.
        let shares =
            write_off_vat_shares(&entrees_par_taux(&p.par_taux), dec!(1081.00), dec!(10.0050));
        assert_eq!(shares[0].vat_amount, dec!(0.75));
        // Un montant minuscule : part de TVA nulle → omise.
        assert!(
            write_off_vat_shares(&entrees_par_taux(&p.par_taux), dec!(1081.00), dec!(0.0040))
                .is_empty()
        );
        // Montant ou TTC non positif : aucune part.
        assert!(
            write_off_vat_shares(&entrees_par_taux(&p.par_taux), dec!(1081.00), dec!(0)).is_empty()
        );
        assert!(write_off_vat_shares(&entrees_par_taux(&p.par_taux), dec!(0), dec!(10)).is_empty());
    }

    /// Story 87-2a (AC-5) — `au_prorata` promu `pub` : arrondi au centime demi
    /// loin de zéro ; la part du tout (`amount = total`) est la valeur entière ;
    /// la part d'un montant nul est nulle. Le total nul n'est pas testé : c'est
    /// une précondition de l'appelant (doc-comment).
    #[test]
    fn au_prorata_arrondit_demi_loin_de_zero() {
        // 0.02 × 0.30 / 0.40 = 0.015 → 0.02.
        assert_eq!(au_prorata(dec!(0.02), dec!(0.40), dec!(0.30)), dec!(0.02));
        // 0.74 × 3.33 / 10 = 0.24642 → 0.25 ; 0.49 × 3.33 / 6.67 = 0.2446… → 0.24.
        assert_eq!(au_prorata(dec!(0.74), dec!(10), dec!(3.33)), dec!(0.25));
        assert_eq!(au_prorata(dec!(0.49), dec!(6.67), dec!(3.33)), dec!(0.24));
        // Une valeur négative : demi loin de zéro aussi (−0.015 → −0.02).
        assert_eq!(au_prorata(dec!(-0.02), dec!(0.40), dec!(0.30)), dec!(-0.02));
        // Le tout : la valeur ; le rien : zéro.
        assert_eq!(
            au_prorata(dec!(8.10), dec!(108.10), dec!(108.10)),
            dec!(8.10)
        );
        assert_eq!(au_prorata(dec!(8.10), dec!(108.10), dec!(0)), dec!(0));
    }
}
