//! Plafonds et helpers de validation partagés entre routes (Story 5.1).
//!
//! Extrait depuis `products.rs` pour être réutilisé par `invoices.rs`.
//! Ces limites sont anti-DoS / anti-troncature et s'appliquent au niveau
//! handler (pas DB), cohérent avec le pattern déjà établi.

use std::str::FromStr;
use std::sync::LazyLock;

use rust_decimal::Decimal;

/// Plafond `unit_price` : 1 milliard CHF. Anti-overflow (ligne = prix × qty).
pub static MAX_UNIT_PRICE: LazyLock<Decimal> =
    LazyLock::new(|| Decimal::from_str("1000000000").expect("MAX_UNIT_PRICE literal must parse"));

/// Plafond `quantity` : 1 million. Anti-overflow `qty × unit_price`.
pub static MAX_QUANTITY: LazyLock<Decimal> =
    LazyLock::new(|| Decimal::from_str("1000000").expect("MAX_QUANTITY literal must parse"));

/// Plafond `line_total` (= quantity × unit_price) : 10¹². Anti-overflow DECIMAL(19,4)
/// sur l'agrégation `total_amount = Σ line_total`.
///
/// ⚠️ **Facture client seulement** : son nombre de lignes est plafonné
/// (`MAX_LINES` = 200, `routes/invoices.rs`), donc 10¹² × 200 lignes ≈ 2·10¹⁴ reste
/// sous le max DECIMAL(19,4) (~10¹⁵). La facture fournisseur **ne limite pas** son
/// nombre de lignes : sa somme se borne par [`MAX_SUPPLIER_INVOICE_TOTAL`], sur le
/// TTC.
pub static MAX_LINE_TOTAL: LazyLock<Decimal> = LazyLock::new(|| {
    Decimal::from_str("1000000000000").expect("MAX_LINE_TOTAL literal must parse")
});

/// Plafond du **TTC** d'une facture fournisseur : 10¹⁴ (Story 111-1, #825, décision
/// de Guy du 2026-12-21). Garde technique, non limite métier : la colonne
/// `total_amount DECIMAL(19,4)` s'arrête à 10¹⁵ (exclu) et la TVA peut doubler le
/// HT (taux jusqu'à 100 %), donc 10¹⁴ sur le TTC garde un facteur dix sous la
/// colonne pour les agrégats (soldes, `SUM` des rapports), et vaut cent fois le
/// plafond d'une ligne. Aucun plafond du nombre de lignes fournisseur.
pub static MAX_SUPPLIER_INVOICE_TOTAL: LazyLock<Decimal> = LazyLock::new(|| {
    Decimal::from_str("100000000000000").expect("MAX_SUPPLIER_INVOICE_TOTAL literal must parse")
});

/// Scale maximal pour `DECIMAL(19,4)` — évite une troncature silencieuse.
pub const MAX_DECIMAL_SCALE: u32 = 4;

/// Échelle du taux de TVA d'une ligne de facture fournisseur : celle de la colonne
/// `supplier_invoice_lines.vat_rate DECIMAL(5,2)`. Au-delà, la base arrondirait en
/// silence alors que la TVA de ligne est calculée sur le taux reçu (#826).
pub const MAX_VAT_RATE_SCALE: u32 = 2;

/// Retourne `true` si le scale (nombre de décimales) est ≤ `max_scale`.
pub fn scale_within(value: &Decimal, max_scale: u32) -> bool {
    value.scale() <= max_scale
}

/// Plancher de la quantité d'une ligne chiffrée : strictement positive.
/// `index` est le rang **0-based** de la ligne. Un seul texte pour la facture
/// client et la facture fournisseur (Story 111-1, #825).
pub fn check_quantity_positive(
    index: usize,
    quantity: Decimal,
) -> Result<(), crate::errors::AppError> {
    if quantity <= Decimal::ZERO {
        return Err(crate::errors::AppError::Validation(format!(
            "Ligne {} : la quantité doit être strictement positive",
            index + 1
        )));
    }
    Ok(())
}

/// Plancher du prix unitaire d'une ligne chiffrée : positif **ou nul** (un prix
/// nul est accepté ici ; la facture fournisseur le refuse plus loin, au dépôt).
pub fn check_unit_price_non_negative(
    index: usize,
    unit_price: Decimal,
) -> Result<(), crate::errors::AppError> {
    if unit_price < Decimal::ZERO {
        return Err(crate::errors::AppError::Validation(format!(
            "Ligne {} : le prix unitaire doit être positif ou nul",
            index + 1
        )));
    }
    Ok(())
}

/// Plafond de la quantité d'une ligne : [`MAX_QUANTITY`] (inclus).
pub fn check_quantity_max(
    index: usize,
    quantity: Decimal,
) -> Result<(), crate::errors::AppError> {
    if quantity > *MAX_QUANTITY {
        return Err(crate::errors::AppError::Validation(format!(
            "Ligne {} : quantité trop élevée",
            index + 1
        )));
    }
    Ok(())
}

/// Plafond du prix unitaire d'une ligne : [`MAX_UNIT_PRICE`] (inclus).
pub fn check_unit_price_max(
    index: usize,
    unit_price: Decimal,
) -> Result<(), crate::errors::AppError> {
    if unit_price > *MAX_UNIT_PRICE {
        return Err(crate::errors::AppError::Validation(format!(
            "Ligne {} : prix unitaire trop élevé",
            index + 1
        )));
    }
    Ok(())
}

/// Plafond du total d'une ligne (`quantité × prix`) : [`MAX_LINE_TOTAL`] (inclus).
/// Rend le **produit**, que l'appelant peut additionner sans second calcul.
///
/// Le produit se fait par `checked_mul`, **en défense** : appelée après les
/// planchers et les plafonds de quantité et de prix, les opérandes sont positifs
/// et plafonnés, le produit tient dans `Decimal` et le cas `None` est
/// inatteignable ; il rend le même refus plutôt que de paniquer.
pub fn check_line_total_max(
    index: usize,
    quantity: Decimal,
    unit_price: Decimal,
) -> Result<Decimal, crate::errors::AppError> {
    match quantity.checked_mul(unit_price) {
        Some(total) if total <= *MAX_LINE_TOTAL => Ok(total),
        _ => Err(crate::errors::AppError::Validation(format!(
            "Ligne {} : total de ligne trop élevé",
            index + 1
        ))),
    }
}

/// Le refus d'une valeur de ligne à plus de `max` décimales — `field` est le nom
/// du champ, article compris (« la quantité », « le taux de TVA »), `index` le rang
/// **0-based** de la ligne, `max` la borne annoncée dans le message
/// ([`MAX_DECIMAL_SCALE`] pour les montants, [`MAX_VAT_RATE_SCALE`] pour le taux).
pub fn line_scale_error_max(index: usize, field: &str, max: u32) -> crate::errors::AppError {
    crate::errors::AppError::Validation(format!(
        "Ligne {} : {field} doit avoir au plus {max} décimales",
        index + 1
    ))
}

/// Le refus d'une valeur de ligne à plus de [`MAX_DECIMAL_SCALE`] décimales —
/// délègue à [`line_scale_error_max`]. Un seul texte pour la facture client et la
/// facture fournisseur (Story v017-3b, #687).
pub fn line_scale_error(index: usize, field: &str) -> crate::errors::AppError {
    line_scale_error_max(index, field, MAX_DECIMAL_SCALE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn scale_within_accepts_up_to_max() {
        assert!(scale_within(&dec!(1.0), 4));
        assert!(scale_within(&dec!(1.1234), 4));
        assert!(!scale_within(&dec!(1.12345), 4));
    }

    /// Story 76-5 (#826) : le refus du taux de TVA dit « 2 », celui des
    /// montants garde son texte « 4 » ; `8.100` normalisé tient en deux décimales.
    #[test]
    fn line_scale_error_max_names_its_bound() {
        let msg = |e: crate::errors::AppError| match e {
            crate::errors::AppError::Validation(m) => m,
            autre => panic!("Validation attendue : {autre:?}"),
        };
        assert_eq!(
            msg(line_scale_error_max(
                1,
                "le taux de TVA",
                MAX_VAT_RATE_SCALE
            )),
            "Ligne 2 : le taux de TVA doit avoir au plus 2 décimales"
        );
        assert_eq!(
            msg(line_scale_error(1, "la quantité")),
            "Ligne 2 : la quantité doit avoir au plus 4 décimales"
        );
        assert!(scale_within(&dec!(8.100).normalize(), MAX_VAT_RATE_SCALE));
        assert!(!scale_within(&dec!(8.125).normalize(), MAX_VAT_RATE_SCALE));
    }

    #[test]
    fn caps_are_sane() {
        assert_eq!(*MAX_UNIT_PRICE, dec!(1000000000));
        assert_eq!(*MAX_QUANTITY, dec!(1000000));
    }

    fn msg(e: crate::errors::AppError) -> String {
        match e {
            crate::errors::AppError::Validation(m) => m,
            autre => panic!("Validation attendue : {autre:?}"),
        }
    }

    /// Story 111-1 (#825) — une fonction par plancher, messages exacts de la
    /// facture client, rang 1-based (mutations M15, M17).
    #[test]
    fn floors_refuse_and_name_the_line() {
        assert!(check_quantity_positive(0, dec!(0.0001)).is_ok());
        assert_eq!(
            msg(check_quantity_positive(1, dec!(0)).unwrap_err()),
            "Ligne 2 : la quantité doit être strictement positive"
        );
        assert!(check_quantity_positive(0, dec!(-1)).is_err());
        assert!(check_unit_price_non_negative(0, dec!(0)).is_ok());
        assert_eq!(
            msg(check_unit_price_non_negative(2, dec!(-0.01)).unwrap_err()),
            "Ligne 3 : le prix unitaire doit être positif ou nul"
        );
    }

    /// Story 111-1 (#825) — une fonction par plafond : la valeur limite passe,
    /// un centime au-delà est refusé (mutations M1, M4).
    #[test]
    fn caps_refuse_one_step_above_and_accept_the_limit() {
        assert!(check_quantity_max(0, *MAX_QUANTITY).is_ok());
        assert_eq!(
            msg(check_quantity_max(0, dec!(1000000.0001)).unwrap_err()),
            "Ligne 1 : quantité trop élevée"
        );
        assert!(check_unit_price_max(0, *MAX_UNIT_PRICE).is_ok());
        assert_eq!(
            msg(check_unit_price_max(4, dec!(1000000000.0001)).unwrap_err()),
            "Ligne 5 : prix unitaire trop élevé"
        );
        assert_eq!(
            check_line_total_max(0, dec!(1000), dec!(1000000000)).unwrap(),
            dec!(1000000000000)
        );
        assert_eq!(
            msg(check_line_total_max(0, dec!(1000.01), dec!(1000000000)).unwrap_err()),
            "Ligne 1 : total de ligne trop élevé"
        );
    }

    /// Story 111-1 (#825) — même hors des plafonds de quantité et de prix, le
    /// produit ne panique pas : refus, jamais un arrêt.
    #[test]
    fn the_line_total_never_panics() {
        assert!(check_line_total_max(0, Decimal::MAX, Decimal::MAX).is_err());
    }
}
