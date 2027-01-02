//! Entité `ProductPrice` : une entrée de l'historique daté des prix d'un
//! article (Story 70-1a, #1832, F1 à F4).
//!
//! Le prix d'un article à une date se lit **toujours** dans cet historique, par
//! [`kesh_core::products::price_at`] ; `products.unit_price` n'en est que le
//! miroir (le prix de l'entrée la plus récemment datée), tenu par le dépôt.
//!
//! La table n'a pas de `company_id` : toute lecture se scope par jointure sur
//! `products`.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::products::DatedPrice;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Une entrée de l'historique des prix d'un article.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProductPrice {
    pub id: i64,
    pub product_id: i64,
    /// Premier jour où le prix s'applique (inclus).
    pub valid_from: NaiveDate,
    pub unit_price: Decimal,
    pub created_at: NaiveDateTime,
}

impl ProductPrice {
    /// La forme que lit la règle du prix en vigueur.
    #[must_use]
    pub fn dated(&self) -> DatedPrice {
        DatedPrice {
            valid_from: self.valid_from,
            unit_price: self.unit_price,
        }
    }
}
