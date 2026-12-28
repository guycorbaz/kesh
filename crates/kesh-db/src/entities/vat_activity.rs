//! Entités `VatActivity` et `VatNetRate` : les activités TVA d'une société et le
//! taux net que l'AFC applique à chacune pour une année (Story 86-1a, Epic 86 —
//! TDFN et taux forfaitaires).
//!
//! Une activité porte le numéro de l'élément `activityID` d'eCH-0217 (cinq
//! chiffres, ou `T` + quatre chiffres) ; un code TVA d'activité la désigne
//! (`vat_codes.activity_id`). Règles : `kesh_core::accounting::vat_activities`.
//!
//! `method` d'un taux est lu en `String` (et non en énumération) pour qu'une
//! valeur inconnue ne casse jamais le décodage ; [`VatNetRate::method`] la
//! convertit. Comme `VatCode`, **aucune dérivation `Serialize`** : l'exposition
//! REST passe par les projections des routes (Story 86-1b), qui ne rendent
//! jamais `companyId`.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_codes::VatMethod;
use rust_decimal::Decimal;

/// Activité TVA persistée, scopée `company_id`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatActivity {
    pub id: i64,
    pub company_id: i64,
    /// `activityID` : cinq chiffres, ou `T` + quatre chiffres (contrôlé à
    /// l'octet par la base).
    pub activity_number: String,
    pub label: String,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Taux net d'une activité pour une année civile.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatNetRate {
    pub id: i64,
    pub company_id: i64,
    pub activity_id: i64,
    /// Année civile (comme `vat_years.year`).
    pub year: i16,
    /// `net_tax_rate` ou `flat_rate` (la base n'admet que ces deux valeurs).
    pub method: String,
    /// Taux en pour-cent, deux décimales (`DECIMAL(5,2)`).
    pub rate: Decimal,
    /// Taux propre de l'activité (C-0-8).
    pub own_rate: bool,
    pub granted_on: Option<NaiveDate>,
    pub afc_reference: Option<String>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl VatNetRate {
    /// La méthode, si elle est connue.
    pub fn method(&self) -> Option<VatMethod> {
        self.method.parse().ok()
    }
}

/// Champs d'une activité à créer ou à remplacer, validés par l'appelant
/// (`valider_activite`, unicité du numéro).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatActivityFields {
    pub activity_number: String,
    pub label: String,
    pub active: bool,
}

/// Champs d'un taux net à écrire pour une activité et une année, validés par
/// l'appelant (`valider_taux_net`).
#[derive(Debug, Clone, PartialEq)]
pub struct VatNetRateFields {
    pub method: VatMethod,
    pub rate: Decimal,
    pub own_rate: bool,
    pub granted_on: Option<NaiveDate>,
    pub afc_reference: Option<String>,
}
