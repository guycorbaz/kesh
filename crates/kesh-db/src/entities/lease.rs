//! Entités de la fiche de bail (Story 80-1a, #223) : `Lease` (une fiche = un
//! locataire et un objet loué) et `LeaseRent` (une ligne de l'historique daté
//! du loyer).
//!
//! - montants en `DECIMAL(19,2)` → `rust_decimal::Decimal`, sérialisés en
//!   chaînes (feature `serde-str`) ;
//! - `reference_rate` en `DECIMAL(4,2)` ;
//! - `vat_code_id` : le code TVA du loyer, facultatif (Story 80-1c) ;
//! - `notice_months` en `SMALLINT`.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Une fiche de bail persistée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Lease {
    pub id: i64,
    pub company_id: i64,
    /// Le locataire : modifiable par le `PUT` (décision de Guy, Q-3).
    pub contact_id: i64,
    pub object_label: String,
    pub object_address: Option<String>,
    pub start_date: NaiveDate,
    pub fixed_term: bool,
    pub end_date: Option<NaiveDate>,
    /// Échéance notée, information seulement (F10).
    pub due_terms: Option<String>,
    pub notice_months: Option<i16>,
    pub termination_terms: Option<String>,
    pub reference_rate: Option<Decimal>,
    pub cpi_at_signature: Option<String>,
    pub last_adjustment_date: Option<NaiveDate>,
    pub deposit_held: bool,
    pub deposit_amount: Option<Decimal>,
    pub deposit_bank: Option<String>,
    pub deposit_date: Option<NaiveDate>,
    pub remark: Option<String>,
    /// Le compte du loyer, seul compte de la fiche (F5).
    pub rent_account_id: i64,
    /// Le code TVA du loyer (Story 80-1c) : facultatif, clé vers `vat_codes`.
    pub vat_code_id: Option<i64>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Une ligne de l'historique du loyer persistée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LeaseRent {
    pub id: i64,
    pub lease_id: i64,
    pub valid_from: NaiveDate,
    pub rent_amount: Decimal,
    pub created_at: NaiveDateTime,
}

/// Une ligne d'historique à écrire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewLeaseRent {
    pub valid_from: NaiveDate,
    pub rent_amount: Decimal,
}

/// Les champs d'une fiche que la création et la modification écrivent (tout
/// sauf la société et le locataire). Valeurs déjà normalisées et jugées par
/// l'appelant (`kesh_core::leases::validate`). Le `PUT` remplace tout, l'
/// historique compris (F4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseFields {
    pub object_label: String,
    pub object_address: Option<String>,
    pub start_date: NaiveDate,
    pub fixed_term: bool,
    pub end_date: Option<NaiveDate>,
    pub due_terms: Option<String>,
    pub notice_months: Option<i16>,
    pub termination_terms: Option<String>,
    pub reference_rate: Option<Decimal>,
    pub cpi_at_signature: Option<String>,
    pub last_adjustment_date: Option<NaiveDate>,
    pub deposit_held: bool,
    pub deposit_amount: Option<Decimal>,
    pub deposit_bank: Option<String>,
    pub deposit_date: Option<NaiveDate>,
    pub remark: Option<String>,
    pub rent_account_id: i64,
    /// Le code TVA du loyer ; `None` : la fiche n'en porte pas (au `PUT`, il
    /// s'efface).
    pub vat_code_id: Option<i64>,
    pub rents: Vec<NewLeaseRent>,
}

/// Une fiche à créer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewLease {
    pub company_id: i64,
    pub contact_id: i64,
    pub fields: LeaseFields,
}

/// Une fiche lue avec ses lignes (triées par date croissante), le nom de son
/// locataire, le code court de son code TVA (`None` sans code) et le code par
/// défaut de son compte du loyer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseWithRents {
    pub lease: Lease,
    pub contact_name: String,
    /// Le code court (`vat_codes.code`) du code TVA porté, lu par la jointure
    /// de lecture, pour l'audit.
    pub vat_code: Option<String>,
    /// Le code TVA par défaut du compte du loyer (`accounts.default_vat_code_id`),
    /// lu avec la fiche pour l'avertissement `vatCodeIssue` d'un bail sans code
    /// (Story 80-1c) ; `None` si le compte n'en porte pas.
    pub rent_account_default_vat_code_id: Option<i64>,
    pub rents: Vec<LeaseRent>,
}
