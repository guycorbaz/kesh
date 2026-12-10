//! Entités `VatRegistration` et `VatYear` : les réglages TVA d'une société
//! (Story tva1-3).
//!
//! Une **inscription** date l'assujettissement au jour (`registered_to` est le
//! dernier jour assujetti, inclus ; `None` = en cours) ; une **année** règle une
//! année civile. Les règles vivent dans
//! `kesh_core::accounting::vat_settings` ; [`VatRegistration::inscription`] et
//! [`VatYear::reglage`] en donnent la vue.
//!
//! `method`, `periodicity` et `consideration` sont lus en `String` pour qu'une
//! valeur inconnue ne casse jamais le décodage ; [`VatYear::reglage`] rend
//! `None` si l'une d'elles est inconnue (la base n'admet que les listes closes).

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};

/// Inscription au registre des assujettis, scopée `company_id`. **Pas de
/// `Serialize`** : l'API projette sans `companyId`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct VatRegistration {
    pub id: i64,
    pub company_id: i64,
    pub registered_from: NaiveDate,
    pub registered_to: Option<NaiveDate>,
    /// Forme normalisée : `CHE` + 9 chiffres pour `CH`, `[A-Z0-9]{2,20}` sinon.
    pub vat_number: String,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    /// Juridiction de l'inscription (`CH` = registre suisse ; Story 81-1c).
    pub jurisdiction: String,
    /// Régime (`domestic`, `oss_union`, `oss_non_union`, `ioss`,
    /// `foreign_domestic` — `VatScheme` ; Story 81-1c).
    pub scheme: String,
}

impl VatRegistration {
    /// La vue des règles.
    pub fn inscription(&self) -> Inscription {
        Inscription {
            id: Some(self.id),
            du: self.registered_from,
            au: self.registered_to,
        }
    }
}

/// Champs d'une inscription, écrits par `create` et `update`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatRegistrationFields {
    pub registered_from: NaiveDate,
    pub registered_to: Option<NaiveDate>,
    /// Forme normalisée (`CheNumber::as_str`).
    pub vat_number: String,
}

/// Réglage du décompte **suisse** d'une année civile, scopé `company_id`
/// (Story 81-1c : une inscription étrangère n'a pas de ligne ici).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct VatYear {
    pub id: i64,
    pub company_id: i64,
    pub year: i16,
    pub method: String,
    pub periodicity: String,
    pub consideration: String,
    pub received_authorized_on: Option<NaiveDate>,
    pub afc_reference: Option<String>,
    pub prices_include_vat: bool,
    pub round_payable_to_5ct: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl VatYear {
    /// La vue des règles, ou `None` si une énumération est inconnue.
    pub fn reglage(&self) -> Option<ReglageAnnee> {
        Some(ReglageAnnee {
            year: i32::from(self.year),
            method: self.method.parse::<VatMethod>().ok()?,
            periodicity: self.periodicity.parse::<VatPeriodicity>().ok()?,
            consideration: self.consideration.parse::<VatConsideration>().ok()?,
            received_authorized_on: self.received_authorized_on,
            afc_reference: self.afc_reference.clone(),
            prices_include_vat: self.prices_include_vat,
            round_payable_to_5ct: self.round_payable_to_5ct,
        })
    }
}
