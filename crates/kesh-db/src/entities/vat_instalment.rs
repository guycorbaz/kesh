//! L'entité d'un acompte de TVA du décompte annuel (Story 87-5a).
//!
//! **Pas de `Serialize`** : les routes projettent leur propre vue. Les
//! écrivains de la table sont inventoriés au doc-comment de
//! [`crate::repositories::vat_instalments`].

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

/// Un acompte facturé par l'administration fiscale, scopé `company_id`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatInstalmentRecord {
    pub id: i64,
    pub company_id: i64,
    /// Année de TVA (civile) que l'acompte concerne.
    pub year: i16,
    /// Numéro de l'acompte dans l'année, de 1 à 3.
    pub sequence: i8,
    pub due_date: NaiveDate,
    /// Toujours positif (`chk_vat_instalments_amount`).
    pub amount: Decimal,
    /// La référence RF normalisée, facultative.
    pub rf_reference: Option<String>,
    /// L'écriture de paiement posée par le rapprochement bancaire
    /// (`vat_liabilities::mark_paid_in_tx`), `None` tant qu'il n'est pas payé.
    pub payment_entry_id: Option<i64>,
    pub note: Option<String>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub created_by: i64,
    pub updated_at: NaiveDateTime,
}

/// Les valeurs d'un acompte à créer.
#[derive(Debug, Clone, PartialEq)]
pub struct NewVatInstalment {
    pub year: i16,
    pub sequence: i8,
    pub due_date: NaiveDate,
    pub amount: Decimal,
    pub rf_reference: Option<String>,
    pub note: Option<String>,
}

/// Les valeurs modifiables d'un acompte (`year` et `sequence` sont immuables,
/// `payment_entry_id` n'est jamais écrit par une modification).
#[derive(Debug, Clone, PartialEq)]
pub struct VatInstalmentChanges {
    pub due_date: NaiveDate,
    pub amount: Decimal,
    pub rf_reference: Option<String>,
    pub note: Option<String>,
}
