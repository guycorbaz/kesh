//! Entités de la fiche de bail (Stories 80-1a et 80-4b, #223) : `Lease` (une
//! fiche = un locataire et un objet d'un immeuble) et `LeaseAmount` (une ligne de
//! l'historique daté du loyer et du régime de ses charges) ; depuis la Story 116-3,
//! `LeaseParty` (une personne du bail, hors du destinataire des factures).
//!
//! - montants en `DECIMAL(19,2)` → `rust_decimal::Decimal`, sérialisés en
//!   chaînes (feature `serde-str`) ;
//! - `reference_rate` en `DECIMAL(4,2)` ;
//! - `vat_code_id` : le code TVA du loyer, facultatif (Story 80-1c) ;
//! - `notice_months` en `SMALLINT`.
//!
//! Et, depuis la Story 80-5a, le genre d'une facture de bail ([`LeaseKind`]) et la
//! nature de ses lignes ([`LeaseLineNature`]).

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::leases::{CalendrierDuBail, ChargesRegime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::encode::IsNull;
use sqlx::error::BoxDynError;
use sqlx::mysql::{MySql, MySqlTypeInfo};
use sqlx::{Decode, Encode, Type};

use super::mcp_prompt::enum_texte;

enum_texte! {
    /// Le genre d'une facture liée à un bail (`invoices.lease_kind`, Story 80-5a).
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    LeaseKind {
        /// Une facture de loyer, pour une période de un, trois, six ou douze mois.
        Rent => "rent",
        /// Une facture de décompte de charges ; aucune n'est écrite pour l'instant.
        Statement => "statement",
    }
}

enum_texte! {
    /// La nature d'une ligne d'une facture liée à un bail
    /// (`invoice_lines.lease_nature`, Story 80-5a). Seule [`LeaseLineNature::Rent`]
    /// s'écrit pour l'instant.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    LeaseLineNature {
        /// Le loyer d'un mois.
        Rent => "rent",
        /// L'acompte de charges d'un mois.
        Advance => "advance",
        /// Le forfait de charges d'un mois.
        Flat => "flat",
        /// Les charges d'un décompte.
        StatementCharges => "statement_charges",
        /// Le solde d'un décompte.
        StatementBalance => "statement_balance",
        /// La consommation d'un décompte.
        StatementConsumption => "statement_consumption",
    }
}

enum_texte! {
    /// Le rôle d'une personne du bail (`lease_parties.role`, Story 116-3).
    #[derive(PartialOrd, Ord, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    LeasePartyRole {
        /// Un cotitulaire. Le destinataire des factures n'est pas une personne de
        /// cette liste : c'est `leases.contact_id`.
        Tenant => "tenant",
        /// Le conjoint ou le partenaire.
        Spouse => "spouse",
        /// Le garant.
        Guarantor => "guarantor",
        /// Un occupant.
        Occupant => "occupant",
    }
}

/// Une personne du bail persistée (Story 116-3) : une note, que ni les factures, ni
/// les rappels, ni le rapprochement ne lisent.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct LeaseParty {
    pub id: i64,
    pub lease_id: i64,
    pub contact_id: i64,
    pub role: LeasePartyRole,
}

/// Une personne lue avec sa fiche : son nom et l'état de son contact.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct LeasePartyRead {
    pub contact_id: i64,
    pub role: LeasePartyRole,
    pub contact_name: String,
    /// `false` : le contact est archivé.
    pub contact_active: bool,
}

/// Une personne à écrire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NewLeaseParty {
    pub contact_id: i64,
    pub role: LeasePartyRole,
}

/// Une fiche de bail persistée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Lease {
    pub id: i64,
    pub company_id: i64,
    /// Le locataire ; il ne se change pas (Story 80-4b).
    pub contact_id: i64,
    /// L'objet loué (`building_units`) ; il ne se change pas.
    pub unit_id: i64,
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
    /// Durée d'une période facturée, en mois : 1, 3, 6 ou 12.
    pub billing_months: i8,
    /// Un mois où une période commence (1 à 12) ; sans effet pour un bail mensuel.
    pub billing_anchor_month: i8,
    /// Le locataire paie par ordre permanent.
    pub standing_order: bool,
    /// Le compte du loyer, seul compte de la fiche (F5).
    pub rent_account_id: i64,
    /// Le code TVA du loyer (Story 80-1c) : facultatif, clé vers `vat_codes`.
    pub vat_code_id: Option<i64>,
    /// Logement de la famille (Story 116-3) ; aide-mémoire, sans effet.
    pub family_home: bool,
    /// Solidarité entre locataires (Story 116-3), `None` : non renseigné ;
    /// aide-mémoire, sans effet.
    pub joint_liability: Option<bool>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl Lease {
    /// Ce qui fixe les périodes facturées du bail (Story 80-5a).
    pub fn calendrier(&self) -> CalendrierDuBail {
        CalendrierDuBail {
            debut: self.start_date,
            fin: self.end_date,
            billing_months: self.billing_months,
            anchor: self.billing_anchor_month,
        }
    }
}

/// Une ligne de montants persistée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LeaseAmount {
    pub id: i64,
    pub lease_id: i64,
    pub valid_from: NaiveDate,
    pub rent_amount: Decimal,
    /// `included`, `flat`, `advance` ou `statement` ([`ChargesRegime`]).
    pub charges_regime: String,
    /// Présent si et seulement si le régime est `flat` ou `advance`.
    pub charges_amount: Option<Decimal>,
    pub created_at: NaiveDateTime,
}

/// Une ligne de montants à écrire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewLeaseAmount {
    pub valid_from: NaiveDate,
    pub rent_amount: Decimal,
    pub charges_regime: ChargesRegime,
    pub charges_amount: Option<Decimal>,
}

/// Les champs d'une fiche que la création et la modification écrivent (tout
/// sauf la société, le locataire et l'objet, immuables). Valeurs déjà normalisées et jugées par
/// l'appelant (`kesh_core::leases::validate`). Le `PUT` remplace tout, l'
/// historique compris (F4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseFields {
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
    pub billing_months: i8,
    pub billing_anchor_month: i8,
    pub standing_order: bool,
    pub rent_account_id: i64,
    /// Le code TVA du loyer ; `None` : la fiche n'en porte pas (au `PUT`, il
    /// s'efface).
    pub vat_code_id: Option<i64>,
    pub family_home: bool,
    /// `None` : non renseigné.
    pub joint_liability: Option<bool>,
    pub amounts: Vec<NewLeaseAmount>,
    /// Les personnes du bail, déjà contrôlées par l'appelant (contacts de la
    /// société, sans doublon, sans le destinataire).
    pub parties: Vec<NewLeaseParty>,
}

/// Une fiche à créer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewLease {
    pub company_id: i64,
    pub contact_id: i64,
    pub unit_id: i64,
    pub fields: LeaseFields,
}

/// Une fiche lue avec ses lignes (triées par date croissante), le nom de son
/// locataire, son objet et l'immeuble de celui-ci, le code court de son code TVA (`None` sans code) et le code par
/// défaut de son compte du loyer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseWithAmounts {
    pub lease: Lease,
    pub contact_name: String,
    pub unit_label: String,
    pub building_id: i64,
    pub building_name: String,
    pub building_address: Option<String>,
    /// Le code court (`vat_codes.code`) du code TVA porté, lu par la jointure
    /// de lecture, pour l'audit.
    pub vat_code: Option<String>,
    /// Le code TVA par défaut du compte du loyer (`accounts.default_vat_code_id`),
    /// lu avec la fiche pour l'avertissement `vatCodeIssue` d'un bail sans code
    /// (Story 80-1c) ; `None` si le compte n'en porte pas.
    pub rent_account_default_vat_code_id: Option<i64>,
    pub amounts: Vec<LeaseAmount>,
    /// Les personnes du bail, dans l'ordre de leur saisie (Story 116-3) ; lues avec
    /// **une** fiche. `None` : non lues — les lectures de plusieurs fiches (liste,
    /// loyers du mois) n'en ont pas l'usage.
    pub parties: Option<Vec<LeasePartyRead>>,
}
