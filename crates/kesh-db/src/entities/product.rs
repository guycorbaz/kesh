//! Entité `Product` : élément du catalogue produits/services (Story 4.2).
//!
//! FR29 : stockage du catalogue utilisé pour pré-remplir les lignes de
//! factures (FR30, câblé Story 5.1).
//!
//! - Le prix d'un article à une date se lit dans son **historique daté**
//!   (`product_prices`, Story 70-1a, F1, F2) ; la colonne `unit_price` n'en est
//!   que le **miroir** (dernier prix daté), d'où le nom du champ,
//!   [`Product::unit_price_mirror`].
//! - `vat_rate` en `DECIMAL(5,2)` : pourcentage direct (ex: `8.10` pour 8.1 %).

use chrono::NaiveDateTime;
use kesh_core::accounting::PriceType;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Produit persisté en base.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: i64,
    pub company_id: i64,
    pub name: String,
    pub description: Option<String>,
    /// **Miroir** de l'historique daté (Story 70-1a, F1) : le prix de l'entrée
    /// la plus récemment datée, **éventuellement futur**, tenu par le dépôt.
    ///
    /// ⛔ **Ne fixe jamais un prix** : le prix à une date se lit par
    /// `kesh_core::products::price_at` sur l'historique. Ce champ ne sert qu'à
    /// la colonne `unit_price` de l'export CSV. Renommé (la colonne s'appelle
    /// toujours `unit_price`) pour que le compilateur désigne chaque lecteur.
    #[sqlx(rename = "unit_price")]
    pub unit_price_mirror: Decimal,
    pub vat_rate: Decimal,
    /// Le code du type de l'article (Story 70-1a, F7). Passe **tel quel** à la
    /// lecture, même inconnu de `kesh_core::products::ProductType` (écrit par
    /// une version plus récente).
    pub product_type: String,
    /// Compte de produit de l'article (Story 16-2a, #144).
    ///
    /// `NULL` signifie « cet article n'impose rien » : la ligne de facture
    /// montée depuis lui reste à `NULL` et suit le compte de produit par
    /// défaut de la société, résolu à la validation.
    pub default_revenue_account_id: Option<i64>,
    /// Code TVA proposé à la saisie d'une ligne depuis cet article (Story 85-2,
    /// colonne ; la proposition vient avec 85-4a). `None` = aucun.
    pub vat_code_id: Option<i64>,
    /// Type du prix de l'article, hors taxe ou taxe comprise (Story 85-2).
    #[sqlx(try_from = "String")]
    #[serde(default)]
    pub price_type: PriceType,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Données de création d'un produit. Valeurs déjà trimées et validées par le caller.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProduct {
    pub company_id: i64,
    pub name: String,
    pub description: Option<String>,
    /// Le premier prix : il devient la première entrée de l'historique, datée
    /// du jour de la création (Story 70-1a, F4).
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// Code de type déjà validé (`ProductType::code`).
    pub product_type: String,
    /// Compte de produit de l'article, `None` = suivre le défaut société.
    pub default_revenue_account_id: Option<i64>,
    /// Code TVA proposé (Story 85-2), `None` = aucun.
    pub vat_code_id: Option<i64>,
    /// Type du prix (Story 85-2), `net` par défaut.
    pub price_type: PriceType,
}

/// Données de modification d'un produit.
///
/// **Note** : `version` n'est pas dans cette struct — elle est passée
/// comme paramètre séparé à `products::update(...)` (pattern identique à
/// `contacts::update`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductUpdate {
    pub name: String,
    pub description: Option<String>,
    /// Le prix **à partir d'aujourd'hui** (Story 70-1a, F5, DP5) : s'il diffère
    /// du prix en vigueur ce jour, le dépôt écrit l'entrée du jour.
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// Code de type déjà validé ; `None` = **inchangé** (Story 70-1a : un client
    /// v1 qui ne connaît pas le champ n'efface rien).
    pub product_type: Option<String>,
    /// Compte de produit de l'article, `None` = suivre le défaut société.
    ///
    /// ⚠️ Le `PUT` est **full-replace** (décision D5) : ce champ est toujours
    /// écrit, jamais préservé. Un client qui l'omet efface le compte.
    pub default_revenue_account_id: Option<i64>,
    /// Code TVA proposé (Story 85-2) — remplacement complet : la route passe
    /// la valeur lue tant qu'elle ne l'expose pas (85-4a).
    pub vat_code_id: Option<i64>,
    /// Type du prix (Story 85-2) — même règle que `vat_code_id`.
    pub price_type: PriceType,
}
