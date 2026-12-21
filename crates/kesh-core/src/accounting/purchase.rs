//! Le montant d'une ligne de facture fournisseur — Story v017-3b (#687).
//!
//! Une ligne de facture fournisseur vaut `quantité × prix unitaire`. Ce produit
//! est écrit tel quel au journal (une ligne de débit de charge **par ligne**,
//! `generate_purchase_journal_lines` de `kesh-db`) et il entre dans le TTC, que
//! le règlement écrit au compte de la banque. Une ligne dont le produit n'est
//! pas **au centime** écrirait donc au grand livre un montant qu'aucun relevé
//! bancaire ne peut porter, et la réconciliation ne proposerait jamais son
//! règlement.
//!
//! ⚠️ **La règle porte sur chaque ligne, non sur le seul total** : deux lignes
//! `1 × 0.005` donnent un TTC au centime (`0.01`), mais chacune écrit au journal
//! une ligne de charge à `0.005`.
//!
//! [`purchase_line_total`] est la **seule définition** de cette règle : la
//! saisie (`create_in_tx`) et la complétion d'une pièce importée l'appellent par
//! la même passe de forme (`purchase_lines_form`, `kesh-db`), et le formulaire
//! de l'écran en porte le miroir (`supplier-invoice-form.ts`).
//!
//! Toute l'arithmétique est en [`rust_decimal::Decimal`] — jamais de `f64` — et
//! **contrôlée** : un produit ou une somme que `Decimal` ne représente pas est
//! une erreur, jamais une panique (Story 111-1, #825).

use rust_decimal::Decimal;

use crate::errors::CoreError;

/// Refus d'une ligne de facture fournisseur par [`purchase_line_total`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LineNotInCentimes {
    /// `quantité × prix` n'est pas au centime.
    ///
    /// `line_total` est le produit **normalisé** (`4.9995`, jamais `4.999500`) :
    /// c'est la valeur que le message montre à l'utilisateur.
    #[error("le montant de la ligne ({line_total}) n'est pas au centime")]
    NotInCentimes {
        /// Le produit `quantité × prix`, normalisé.
        line_total: Decimal,
    },
    /// `quantité × prix` dépasse ce que `Decimal` représente (Story 111-1, #825) :
    /// refusé par `checked_mul`, jamais paniqué. La route le borne bien avant
    /// (plafonds de ligne) ; ce refus protège l'appel direct.
    #[error("le montant de la ligne dépasse la valeur admise")]
    OutOfRange,
}

/// Le montant d'une ligne de facture fournisseur, s'il est au centime.
///
/// Rend `quantity × unit_price` si ce produit, **après `normalize()`**, a au
/// plus deux décimales ; sinon [`LineNotInCentimes::NotInCentimes`], qui porte le
/// produit normalisé. La normalisation compte : `4 × 2.5000` vaut `10.0000`
/// (échelle 4) et **est** au centime. Un produit que `Decimal` ne représente pas
/// rend [`LineNotInCentimes::OutOfRange`] (`checked_mul`), jamais une panique.
///
/// ⚠️ Ne contrôle **ni le signe ni l'échelle des facteurs** : la positivité se
/// juge avant (la route la juge d'abord, puis la passe de forme de `kesh-db`),
/// l'échelle des facteurs à la conversion de la requête (quatre décimales,
/// `MAX_DECIMAL_SCALE`).
///
/// # Exemples
///
/// ```
/// use rust_decimal::Decimal;
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::{LineNotInCentimes, purchase_line_total};
///
/// assert_eq!(purchase_line_total(dec!(2), dec!(0.125)), Ok(dec!(0.25)));
/// assert!(purchase_line_total(dec!(3), dec!(33.3333)).is_err());
/// assert_eq!(
///     purchase_line_total(Decimal::MAX, Decimal::MAX),
///     Err(LineNotInCentimes::OutOfRange)
/// );
/// ```
pub fn purchase_line_total(
    quantity: Decimal,
    unit_price: Decimal,
) -> Result<Decimal, LineNotInCentimes> {
    let line_total = quantity
        .checked_mul(unit_price)
        .ok_or(LineNotInCentimes::OutOfRange)?;
    let normalized = line_total.normalize();
    if normalized.scale() <= 2 {
        Ok(line_total)
    } else {
        Err(LineNotInCentimes::NotInCentimes {
            line_total: normalized,
        })
    }
}

/// Somme par `checked_add` : débordement = [`CoreError::SupplierInvoiceTotalOutOfRange`]
/// (Story 111-1, #825). Helper isolé, appelé en une ligne par chaque total.
fn somme_controlee(mut montants: impl Iterator<Item = Decimal>) -> Result<Decimal, CoreError> {
    montants
        .try_fold(Decimal::ZERO, |acc, m| acc.checked_add(m))
        .ok_or(CoreError::SupplierInvoiceTotalOutOfRange)
}

/// Les totaux d'une facture fournisseur — Story v017-4a (#849, AC-6,
/// C-v017-4-27) : `(total_ht, total_tva, total_ttc)` pour des lignes
/// `(line_total HT, vat_rate en pourcent)`.
///
/// **La seule définition** du total d'une facture fournisseur : le brouillon
/// (`create_draft_in_tx`, `update_draft_in_tx`) en tire `total_amount`, la
/// génération de l'écriture d'achat (`generate_purchase_journal_lines`, `kesh-db`)
/// son crédit aux créanciers, la complétion d'un document son contrôle
/// `AMOUNT_MISMATCH`, et la route son plafond de total (Story 111-1). Un
/// brouillon enregistré porte donc déjà le montant que sa validation écrira.
///
/// La TVA est arrondie **par ligne** ([`super::vat::line_vat_amount`], règle de
/// l'AFC), puis sommée ; le TTC est celui de la facture client, même formule,
/// [`super::vat::invoice_total_ttc`], en variante **contrôlée**
/// ([`super::vat::invoice_total_ttc_checked`]) — aucun second calcul.
///
/// Les trois sommes se font par `checked_add` : un débordement de `Decimal` est
/// [`CoreError::SupplierInvoiceTotalOutOfRange`], jamais une panique. Le produit
/// `HT × taux` de la TVA d'une ligne n'est **pas** contrôlé : l'appelant borne le
/// taux (0 à 100) et le total de ligne avant.
///
/// # Exemples
///
/// ```
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::purchase_invoice_totals;
///
/// let (ht, tva, ttc) =
///     purchase_invoice_totals(&[(dec!(100.05), dec!(8.1)), (dec!(10), dec!(2.6))]).unwrap();
/// assert_eq!((ht, tva, ttc), (dec!(110.05), dec!(8.36), dec!(118.41)));
/// ```
pub fn purchase_invoice_totals(
    lines: &[(Decimal, Decimal)],
) -> Result<(Decimal, Decimal, Decimal), CoreError> {
    use super::vat::{invoice_total_ttc_checked, line_vat_amount};
    let total_ht = somme_controlee(lines.iter().map(|(ht, _)| *ht))?;
    let total_vat = somme_controlee(lines.iter().map(|(ht, rate)| line_vat_amount(*ht, *rate)))?;
    let total_ttc = invoice_total_ttc_checked(lines.iter().copied())
        .ok_or(CoreError::SupplierInvoiceTotalOutOfRange)?;
    Ok((total_ht, total_vat, total_ttc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::CoreError;
    use rust_decimal_macros::dec;

    /// AC-6 (c) — TVA nulle : TTC = HT, TVA zéro.
    #[test]
    fn totals_without_vat() {
        assert_eq!(
            purchase_invoice_totals(&[(dec!(100), dec!(0)), (dec!(0.05), dec!(0))]),
            Ok((dec!(100.05), dec!(0), dec!(100.05)))
        );
    }

    /// AC-6 (c) — plusieurs taux, TVA arrondie par ligne : 100.05 × 8.1 % =
    /// 8.10405 → 8.10 ; 10 × 2.6 % = 0.26 ; 33.33 × 8.1 % = 2.69973 → 2.70.
    #[test]
    fn totals_round_vat_per_line() {
        let (ht, tva, ttc) = purchase_invoice_totals(&[
            (dec!(100.05), dec!(8.1)),
            (dec!(10.00), dec!(2.6)),
            (dec!(33.33), dec!(8.1)),
        ])
        .unwrap();
        assert_eq!(ht, dec!(143.38));
        assert_eq!(tva, dec!(11.06));
        assert_eq!(ttc, dec!(154.44));
        assert_eq!(ttc, ht + tva);
    }

    /// L'arrondi par ligne se distingue de l'arrondi de la base agrégée : deux
    /// lignes de 0.10 à 7.7 % font 0.01 chacune (0.0077 → 0.01), donc 0.02 ;
    /// la base agrégée, 0.20 × 7.7 % = 0.0154 → 0.02 ; trois lignes, 0.03 contre
    /// 0.30 × 7.7 % = 0.0231 → 0.02.
    #[test]
    fn totals_are_not_rounded_on_the_aggregate_base() {
        let (_, tva, _) = purchase_invoice_totals(&[
            (dec!(0.10), dec!(7.7)),
            (dec!(0.10), dec!(7.7)),
            (dec!(0.10), dec!(7.7)),
        ])
        .unwrap();
        assert_eq!(tva, dec!(0.03));
    }

    /// Aucune ligne : tout à zéro (une facture sans ligne est refusée avant).
    #[test]
    fn totals_of_nothing() {
        assert_eq!(
            purchase_invoice_totals(&[]),
            Ok((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO))
        );
    }

    fn refus(q: Decimal, p: Decimal) -> Decimal {
        match purchase_line_total(q, p).expect_err("la ligne doit être refusée") {
            LineNotInCentimes::NotInCentimes { line_total } => line_total,
            autre => panic!("NotInCentimes attendu : {autre:?}"),
        }
    }

    #[test]
    fn une_ligne_au_centime_est_admise() {
        assert_eq!(purchase_line_total(dec!(1), dec!(12.50)), Ok(dec!(12.50)));
    }

    #[test]
    fn un_produit_a_quatre_decimales_est_refuse() {
        assert_eq!(refus(dec!(3), dec!(33.3333)), dec!(99.9999));
    }

    #[test]
    fn un_prix_a_trois_decimales_dont_le_produit_est_au_centime_est_admis() {
        assert_eq!(purchase_line_total(dec!(2), dec!(0.125)), Ok(dec!(0.25)));
    }

    #[test]
    fn une_quantite_decimale_dont_le_produit_n_est_pas_au_centime_est_refusee() {
        assert_eq!(refus(dec!(1.5), dec!(3.333)), dec!(4.9995));
    }

    /// Tue M1 : sans `normalize()`, `10.0000` a l'échelle 4 et serait refusé.
    #[test]
    fn l_echelle_se_juge_apres_normalisation() {
        let total = purchase_line_total(dec!(4), dec!(2.5000)).expect("10.0000 est au centime");
        assert_eq!(total, dec!(10));
    }

    #[test]
    fn de_petits_facteurs_au_centime_sont_admis() {
        assert_eq!(purchase_line_total(dec!(0.1), dec!(0.1)), Ok(dec!(0.01)));
        assert_eq!(purchase_line_total(dec!(0.3), dec!(0.1)), Ok(dec!(0.03)));
    }

    /// Le produit refusé est rendu normalisé : `4.9995`, jamais `4.999500`.
    #[test]
    fn le_produit_refuse_est_normalise() {
        let total = refus(dec!(1.50), dec!(3.3330));
        assert_eq!(total.to_string(), "4.9995");
    }

    /// Story 111-1 (#825, AC3) — un produit non représentable est une erreur, non
    /// une panique (mutation M3).
    #[test]
    fn un_produit_non_representable_est_refuse() {
        assert_eq!(
            purchase_line_total(Decimal::MAX, Decimal::MAX),
            Err(LineNotInCentimes::OutOfRange)
        );
        assert_eq!(
            purchase_line_total(Decimal::MAX, dec!(2)),
            Err(LineNotInCentimes::OutOfRange)
        );
    }

    /// Story 111-1 (AC7, M8) — `Σ HT` déborde alors que chaque ligne tient.
    #[test]
    fn le_total_ht_qui_deborde_est_une_erreur() {
        let cinq = dec!(50000000000000000000000000000);
        assert_eq!(
            purchase_invoice_totals(&[(cinq, dec!(0)), (cinq, dec!(0))]),
            Err(CoreError::SupplierInvoiceTotalOutOfRange)
        );
    }

    /// Story 111-1 (AC7, M8bis) — `Σ TVA` déborde alors que `Σ HT` tient : mille
    /// lignes de HT 10^22 au taux 10^6 (TVA 10^26 chacune, `Σ TVA` 10^29).
    /// Test d'unité seulement : la route borne le taux à 100.
    #[test]
    fn le_total_tva_qui_deborde_est_une_erreur() {
        let ligne = (dec!(10000000000000000000000), dec!(1000000));
        let lignes = vec![ligne; 1000];
        assert_eq!(
            purchase_invoice_totals(&lignes),
            Err(CoreError::SupplierInvoiceTotalOutOfRange)
        );
    }

    /// Story 111-1 (AC7, M16) — HT et TVA tiennent chacun, leur somme déborde :
    /// 7,9·10^28 + 7,9·10^26 > 7,9228·10^28. Test d'unité seulement.
    #[test]
    fn le_ttc_qui_deborde_alors_que_ht_et_tva_tiennent_est_une_erreur() {
        assert_eq!(
            purchase_invoice_totals(&[(dec!(79000000000000000000000000000), dec!(1))]),
            Err(CoreError::SupplierInvoiceTotalOutOfRange)
        );
    }
}
