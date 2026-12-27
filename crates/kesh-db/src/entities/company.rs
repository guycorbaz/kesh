//! Entité `Company` : données de l'entreprise/organisation utilisant Kesh.

use crate::entities::address::StructuredAddress;
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::{Decode, Encode, MySql, Type, encode::IsNull, error::BoxDynError, mysql::MySqlTypeInfo};

/// Type d'organisation.
///
/// ASCII-only par design : `"Independant"` sans accent pour éviter les
/// problèmes de collation MariaDB. Ne PAS "corriger" en `"Indépendant"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum OrgType {
    /// Indépendant (travailleur indépendant, freelance)
    Independant,
    /// Association à but non lucratif
    Association,
    /// Petite et moyenne entreprise (SA, Sàrl, etc.)
    Pme,
}

impl OrgType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Independant => "Independant",
            Self::Association => "Association",
            Self::Pme => "Pme",
        }
    }
}

impl std::str::FromStr for OrgType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Independant" => Ok(Self::Independant),
            "Association" => Ok(Self::Association),
            "Pme" => Ok(Self::Pme),
            other => Err(format!("OrgType inconnu : {other}")),
        }
    }
}

impl Type<MySql> for OrgType {
    fn type_info() -> MySqlTypeInfo {
        <String as Type<MySql>>::type_info()
    }
    fn compatible(ty: &MySqlTypeInfo) -> bool {
        <String as Type<MySql>>::compatible(ty) || <str as Type<MySql>>::compatible(ty)
    }
}

impl<'q> Encode<'q, MySql> for OrgType {
    fn encode_by_ref(
        &self,
        buf: &mut <MySql as sqlx::Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> {
        <&str as Encode<MySql>>::encode_by_ref(&self.as_str(), buf)
    }
}

impl<'r> Decode<'r, MySql> for OrgType {
    fn decode(value: <MySql as sqlx::Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let s = <String as Decode<MySql>>::decode(value)?;
        s.parse().map_err(Into::into)
    }
}

/// Langue supportée par Kesh (interface et libellés comptables).
///
/// Stocké en DB en majuscules : `"FR"/"DE"/"IT"/"EN"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Language {
    /// Français
    Fr,
    /// Allemand (Deutsch)
    De,
    /// Italien
    It,
    /// Anglais
    En,
}

impl Language {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Fr => "FR",
            Self::De => "DE",
            Self::It => "IT",
            Self::En => "EN",
        }
    }
}

impl std::str::FromStr for Language {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "FR" => Ok(Self::Fr),
            "DE" => Ok(Self::De),
            "IT" => Ok(Self::It),
            "EN" => Ok(Self::En),
            other => Err(format!("Language inconnue : {other}")),
        }
    }
}

impl Type<MySql> for Language {
    fn type_info() -> MySqlTypeInfo {
        <String as Type<MySql>>::type_info()
    }
    fn compatible(ty: &MySqlTypeInfo) -> bool {
        <String as Type<MySql>>::compatible(ty) || <str as Type<MySql>>::compatible(ty)
    }
}

impl<'q> Encode<'q, MySql> for Language {
    fn encode_by_ref(
        &self,
        buf: &mut <MySql as sqlx::Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> {
        <&str as Encode<MySql>>::encode_by_ref(&self.as_str(), buf)
    }
}

impl<'r> Decode<'r, MySql> for Language {
    fn decode(value: <MySql as sqlx::Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let s = <String as Decode<MySql>>::decode(value)?;
        s.parse().map_err(Into::into)
    }
}

/// Entreprise/organisation persistée en base.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Company {
    pub id: i64,
    pub name: String,
    /// Prénom / nom (#213) — renseignés uniquement pour une personne physique
    /// (`OrgType::Independant`). `name` reste l'affichage canonique recomposé.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    /// Chaîne d'affichage libre **dérivée** des champs structurés (#213).
    /// Conservée pour l'UI et l'historique ; ne pas utiliser pour le QR/pain.001.
    pub address: String,
    /// Adresse structurée (source de vérité QR-bill type S / pain.001, #213).
    pub address_street: String,
    pub address_building: String,
    pub address_postal_code: String,
    pub address_city: String,
    pub address_country: String,
    /// Numéro IDE suisse (CHExxxxxxxxx, normalisé sans séparateurs).
    /// Optionnel — certaines organisations n'ont pas d'IDE.
    ///
    /// TODO(story future) : migrer vers `Option<kesh_core::types::CheNumber>`
    /// pour rendre l'état invalide impossible à représenter. Pour le MVP,
    /// la validation est assurée par (1) la regex CHECK en DB et (2) la
    /// validation `CheNumber` côté `kesh-api` avant l'appel au repository.
    pub ide_number: Option<String>,
    pub org_type: OrgType,
    /// Langue des libellés comptables (noms de comptes, etc.).
    pub accounting_language: Language,
    /// Langue des documents : celle de la facture, de son PDF et de son e-mail
    /// d'envoi, de ses rappels et des conditions de paiement, quand le contact
    /// n'a pas la sienne. Ce n'est **pas** la langue de l'interface, qui est
    /// celle de l'installation (`KESH_LANG`).
    pub instance_language: Language,
    /// E-mail de contact de la société (Story 20-3b1). Sert de `Reply-To`
    /// aux e-mails métier (envoi de factures). `None` = Reply-To omis.
    pub email: Option<String>,
    /// Téléphone de contact (Story 16-3a, #151) — rendu sur le PDF de facture
    /// sous l'adresse. `None` = ligne omise, aucun blanc laissé.
    pub phone: Option<String>,
    /// Site web (Story 16-3a, #151) — même rendu conditionnel que `phone`.
    pub website: Option<String>,
    /// `true` si la company est un placeholder créé automatiquement par le
    /// bootstrap (DB vide) pour permettre la création de l'admin du `.env`
    /// (cf. fix catch-22 onboarding, Story v011-2) — ou remis à l'état
    /// provisoire par la remise à zéro (Story 15-7b2) : **en place**
    /// (`companies::reset_to_stub_in_tx`), ou inséré sur une base sans société
    /// (`companies::insert_stub`). Repassé à `false` quand
    /// l'utilisateur renseigne ses vraies coordonnées (`set_coordinates`) ou
    /// choisit le path demo (`seed_demo`). Le frontend l'utilise pour un
    /// nudge de renommage non-bloquant.
    pub is_stub: bool,
    /// Borne **inclusive** du verrou de période (Story 24-4c, #380).
    /// `None` = aucun verrou. Aucune écriture ne peut être créée avec une
    /// `entry_date <= ` cette date, quel que soit le chemin de création.
    pub books_locked_through: Option<NaiveDate>,
    /// Mode multi-devises (Story 37-1) : `false` par défaut ; une fois activé,
    /// il ne repasse jamais à `false` (seule la remise à zéro de la société le
    /// remet à `false`, en vidant comptes, exercices et écritures).
    pub multi_currency_enabled: bool,
    /// Compte des gains de change de la société (Story 37-1) — défaut des
    /// comptes en devise qui n'ont pas leurs comptes propres. Pointeur logique
    /// vers `accounts.id`, **sans clé étrangère** : l'intégrité est tenue par
    /// le dépôt et revalidée à l'usage.
    pub fx_gain_account_id: Option<i64>,
    /// Compte des pertes de change de la société (Story 37-1), même régime
    /// que [`Self::fx_gain_account_id`].
    pub fx_loss_account_id: Option<i64>,
    /// Compte de conversion entre devises (Story 37-1) : compte de bilan en
    /// CHF, réglage de la société seul. Sans clé étrangère.
    pub fx_transit_account_id: Option<i64>,
    /// Réglage « Gérer des loyers et des baux » (Story 80-6, #223) : `false` par
    /// défaut. Il montre ou cache le groupe « Loyers et baux » du menu, et rien
    /// d'autre : ni page, ni route, ni donnée n'en dépend.
    pub manages_leases: bool,
    /// Version pour optimistic locking (incrémentée à chaque update).
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl Company {
    /// Reconstruit l'adresse structurée depuis les colonnes plates (#213).
    pub fn structured_address(&self) -> StructuredAddress {
        StructuredAddress {
            street: self.address_street.clone(),
            building: self.address_building.clone(),
            postal_code: self.address_postal_code.clone(),
            city: self.address_city.clone(),
            country: self.address_country.clone(),
        }
    }
}

/// Données de création d'une company. Pas d'id, version ni timestamps :
/// gérés par la base. Le champ `address` (colonne dérivée) est recomposé par le
/// repository depuis `address_structured` (#213).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCompany {
    pub name: String,
    /// Prénom / nom (#213) — renseignés uniquement pour une personne physique
    /// (`OrgType::Independant`). `name` reste l'affichage canonique recomposé.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address_structured: StructuredAddress,
    pub ide_number: Option<String>,
    pub org_type: OrgType,
    pub accounting_language: Language,
    pub instance_language: Language,
}

/// Données de mise à jour d'une company.
///
/// Sémantique de **remplacement complet** : tous les champs modifiables sont
/// requis. Pas de patch partiel dans cette story — si un besoin émerge, une
/// story future introduira un struct `CompanyPatch` séparé.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyUpdate {
    pub name: String,
    /// Prénom / nom (#213) — renseignés uniquement pour une personne physique
    /// (`OrgType::Independant`). `name` reste l'affichage canonique recomposé.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub address_structured: StructuredAddress,
    pub ide_number: Option<String>,
    pub org_type: OrgType,
    pub accounting_language: Language,
    pub instance_language: Language,
    /// E-mail de contact de la société (Story 20-3b1, Reply-To des e-mails
    /// métier). Remplacement complet comme les autres champs.
    #[serde(default)]
    pub email: Option<String>,
    /// Téléphone et site web de contact (Story 16-3a, #151), rendus sur le PDF.
    /// Remplacement complet comme les autres champs.
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
}

/// Le réglage multi-devises d'une société (Story 37-1, AC-3) : écrit par
/// `companies::update_currency_settings`, fonction **dédiée** — jamais par
/// [`CompanyUpdate`], remplacement complet que chaque route e-mail,
/// coordonnées, adresse et l'assistant devraient sinon recopier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrencySettingsUpdate {
    /// Mode multi-devises — irréversible une fois activé.
    pub multi_currency_enabled: bool,
    /// Compte des gains de change (`Expense`/`Revenue`).
    pub fx_gain_account_id: Option<i64>,
    /// Compte des pertes de change (`Expense`/`Revenue`, le même que les gains
    /// est admis).
    pub fx_loss_account_id: Option<i64>,
    /// Compte de conversion entre devises (`Asset`/`Liability`).
    pub fx_transit_account_id: Option<i64>,
}

impl CurrencySettingsUpdate {
    /// Le réglage actuel d'une société.
    pub fn of(company: &Company) -> Self {
        Self {
            multi_currency_enabled: company.multi_currency_enabled,
            fx_gain_account_id: company.fx_gain_account_id,
            fx_loss_account_id: company.fx_loss_account_id,
            fx_transit_account_id: company.fx_transit_account_id,
        }
    }

    /// Les trois comptes, dans l'ordre où leurs refus sont jugés (gains,
    /// pertes, conversion).
    pub fn accounts(&self) -> [(crate::errors::FxAccountField, Option<i64>); 3] {
        use crate::errors::FxAccountField;
        [
            (FxAccountField::Gain, self.fx_gain_account_id),
            (FxAccountField::Loss, self.fx_loss_account_id),
            (FxAccountField::Transit, self.fx_transit_account_id),
        ]
    }

    /// Contrôle de **forme** du corps, avant toute transaction (AC-3, premier
    /// rang des refus) : le mode actif exige les trois comptes (`missing`, le
    /// premier vide) ; le mode inactif n'en admet aucun (`unexpected`, le
    /// premier posé).
    pub fn validate_shape(&self) -> Result<(), crate::errors::DbError> {
        use crate::errors::{DbError, FxAccountReason};
        let offending = self.accounts().into_iter().find(|(_, id)| {
            if self.multi_currency_enabled {
                id.is_none()
            } else {
                id.is_some()
            }
        });
        match offending {
            None => Ok(()),
            Some((field, _)) => Err(DbError::FxAccountInvalid {
                field,
                reason: if self.multi_currency_enabled {
                    FxAccountReason::Missing
                } else {
                    FxAccountReason::Unexpected
                },
                holder_account_id: None,
            }),
        }
    }
}
