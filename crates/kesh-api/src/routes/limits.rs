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
/// sur l'agrégation `total_amount = Σ line_total` sur N lignes (N ≤ MAX_LINES).
/// 10¹² × 200 lignes ≈ 2·10¹⁴, reste sous le max DECIMAL(19,4) (~10¹⁵).
pub static MAX_LINE_TOTAL: LazyLock<Decimal> = LazyLock::new(|| {
    Decimal::from_str("1000000000000").expect("MAX_LINE_TOTAL literal must parse")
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
}
