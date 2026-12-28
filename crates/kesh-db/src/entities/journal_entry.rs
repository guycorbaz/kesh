//! Entité `JournalEntry` : écriture comptable en partie double.
//!
//! Une écriture comporte un en-tête (`JournalEntry`) et un ensemble de
//! lignes (`JournalEntryLine`), toujours manipulés ensemble dans une
//! transaction unique pour garantir l'atomicité.
//!
//! # Enum `Journal` — deux versions miroirs
//!
//! Cet enum est défini **deux fois** dans le workspace :
//!
//! - `kesh_core::accounting::Journal` — version pure, sans dépendance
//!   SQLx (logique métier et validation).
//! - `kesh_db::entities::journal_entry::Journal` (ici) — version avec
//!   implémentations `sqlx::Type`/`Encode`/`Decode` pour la persistance.
//!
//! Les conversions bidirectionnelles `From<kesh_core::accounting::Journal>`
//! et inverse sont définies dans ce module. Cette duplication volontaire
//! respecte l'orphan rule Rust et la règle ARCH-1 (kesh-core zéro I/O).
//! Pattern identique à `OrgType` et `AccountType`.

use chrono::{NaiveDate, NaiveDateTime};
pub use kesh_core::accounting::fx::{ForeignAmount, RateProvenance};
pub use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{Decode, Encode, MySql, Type, encode::IsNull, error::BoxDynError, mysql::MySqlTypeInfo};

/// Journal comptable — version persistée en base.
///
/// Cet enum est le miroir de [`kesh_core::accounting::Journal`] avec
/// l'ajout des traits SQLx. Toute modification (ajout/suppression de
/// variant) doit être synchronisée avec kesh-core ET la contrainte DB
/// `CHECK BINARY journal IN (...)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Journal {
    /// Achats (facturation fournisseurs).
    Achats,
    /// Ventes (facturation clients).
    Ventes,
    /// Banque (mouvements bancaires).
    Banque,
    /// Caisse (espèces).
    Caisse,
    /// Opérations diverses (écritures de régularisation, clôture, etc.).
    OD,
}

impl Journal {
    /// Retourne la représentation textuelle stockée en base (PascalCase).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Achats => "Achats",
            Self::Ventes => "Ventes",
            Self::Banque => "Banque",
            Self::Caisse => "Caisse",
            Self::OD => "OD",
        }
    }
}

impl std::str::FromStr for Journal {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Achats" => Ok(Self::Achats),
            "Ventes" => Ok(Self::Ventes),
            "Banque" => Ok(Self::Banque),
            "Caisse" => Ok(Self::Caisse),
            "OD" => Ok(Self::OD),
            other => Err(format!("Journal inconnu : {other}")),
        }
    }
}

impl Type<MySql> for Journal {
    fn type_info() -> MySqlTypeInfo {
        <String as Type<MySql>>::type_info()
    }
    fn compatible(ty: &MySqlTypeInfo) -> bool {
        <String as Type<MySql>>::compatible(ty) || <str as Type<MySql>>::compatible(ty)
    }
}

impl<'q> Encode<'q, MySql> for Journal {
    fn encode_by_ref(
        &self,
        buf: &mut <MySql as sqlx::Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> {
        <&str as Encode<MySql>>::encode_by_ref(&self.as_str(), buf)
    }
}

impl<'r> Decode<'r, MySql> for Journal {
    fn decode(value: <MySql as sqlx::Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let s = <String as Decode<MySql>>::decode(value)?;
        s.parse().map_err(Into::into)
    }
}

/// Conversion `kesh_core::Journal` → `kesh_db::Journal`.
impl From<kesh_core::accounting::Journal> for Journal {
    fn from(j: kesh_core::accounting::Journal) -> Self {
        match j {
            kesh_core::accounting::Journal::Achats => Self::Achats,
            kesh_core::accounting::Journal::Ventes => Self::Ventes,
            kesh_core::accounting::Journal::Banque => Self::Banque,
            kesh_core::accounting::Journal::Caisse => Self::Caisse,
            kesh_core::accounting::Journal::OD => Self::OD,
        }
    }
}

/// Conversion `kesh_db::Journal` → `kesh_core::Journal`.
impl From<Journal> for kesh_core::accounting::Journal {
    fn from(j: Journal) -> Self {
        match j {
            Journal::Achats => Self::Achats,
            Journal::Ventes => Self::Ventes,
            Journal::Banque => Self::Banque,
            Journal::Caisse => Self::Caisse,
            Journal::OD => Self::OD,
        }
    }
}

/// En-tête d'écriture comptable persistée.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub id: i64,
    pub company_id: i64,
    pub fiscal_year_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub journal: Journal,
    pub description: String,
    pub version: i32,
    /// Écriture que celle-ci contre-passe (Story 24-4a, #380). `None` = écriture
    /// ordinaire.
    ///
    /// ⚠️ Le renvoi INVERSE — « quelle écriture me contre-passe ? » — n'a pas de
    /// colonne : il se dérive de l'`UNIQUE` par un `WHERE reverses_entry_id = ?`.
    /// Une seconde colonne serait un second état à tenir cohérent avec le premier.
    pub reverses_entry_id: Option<i64>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Ligne d'écriture comptable persistée.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryLine {
    pub id: i64,
    pub entry_id: i64,
    pub account_id: i64,
    pub line_order: i32,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Projet analytique de la ligne (Epic 19). `None` = ligne non taguée.
    pub project_id: Option<i64>,
    /// Clé du groupe de lettrage (Story 15-1a-i, #518) — le plus petit `id` de
    /// ligne du groupe ; `None` = ligne **ouverte** (non lettrée).
    ///
    /// ⛔ Écrite dans `letterings::create_group_inner` et effacée dans
    /// `letterings::dissolve_group_inner`, atteints par les deux primitives
    /// (`create_group_in_tx`, `dissolve_group_in_tx`) et par la synchronisation
    /// des pièces (Stories 15-1a2-i et 15-1a2-ii, clientes et fournisseurs)
    /// **seules** (R3) — hors les exceptions nommées au module `letterings`
    /// (rattrapage par migration et son rejeu à l'import, restauration).
    pub lettering_key: Option<i64>,
    /// Origine du groupe : `document`, `reversal` ou `manual` ; `None` si et
    /// seulement si `lettering_key` est `None` (contrainte `chk_jel_lettering_pair`).
    pub lettering_origin: Option<String>,
    /// Montant en devise (Story 37-3a, AC-1) ; `None` pour une ligne CHF. Les
    /// trois colonnes en devise sont `NULL` ensemble (`chk_jel_fx_all_or_none`).
    pub amount_currency: Option<Decimal>,
    /// Cours par unité de devise (10 décimales en base) ; `None` pour une
    /// ligne CHF.
    pub exchange_rate: Option<Decimal>,
    /// Provenance du cours (`afc`, `manual`, `revaluation`) ; `None` pour une
    /// ligne CHF.
    pub rate_source: Option<String>,
    /// Code TVA de la ligne (Story tva1-4a, AC-3) ; les quatre colonnes de TVA
    /// sont `NULL` ensemble pour une ligne sans TVA (`chk_jel_vat_all_or_none`).
    pub vat_code_id: Option<i64>,
    /// Rôle TVA (`base`, `tax`, `base_deferred`, `tax_deferred`), lu en chaîne
    /// pour qu'une valeur inconnue ne casse jamais le décodage ; cf. [`Self::vat`].
    pub vat_role: Option<String>,
    /// Groupe qui lie une ligne de TVA à sa base (1-999).
    pub vat_group: Option<i16>,
    /// Base déclarée (CHF, positive) d'une ligne de TVA sans base dans l'écriture.
    pub vat_base_amount: Option<Decimal>,
    /// Story 86-3b (AC-2) — activité d'une ligne d'exportation (TDFN, taux
    /// forfaitaire) ; `None` = non ventilée (`chk_jel_vat_activity_on_base` :
    /// posée seulement sur une ligne `base` codée).
    pub vat_activity_id: Option<i64>,
    /// Devise **du compte** (`accounts.currency`, lue par jointure — la ligne ne
    /// stocke aucune devise, CR-4) ; `None` = devise principale. Dans une
    /// transaction d'écriture, elle est reprise de la lecture verrouillante des
    /// comptes qui a servi aux contrôles (AC-4).
    pub account_currency: Option<String>,
}

/// Vue « devise » d'une ligne persistée (Story 37-3a, AC-2) : ce que rendent
/// l'API (`foreign`), l'audit et le MCP. La devise est celle du compte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineForeign {
    /// Devise du compte (ISO 4217).
    pub currency: String,
    /// Montant en devise.
    pub amount: Decimal,
    /// Cours par unité.
    pub rate: Decimal,
    /// Provenance du cours.
    pub source: RateProvenance,
}

impl JournalEntryLine {
    /// La partie en devise de la ligne, `None` pour une ligne CHF — et aussi
    /// quand `amount_currency` est posé sur un compte **sans** devise (état
    /// que le dépôt refuse, atteignable seulement par SQL brut ou sauvegarde
    /// retouchée : la ligne se lit alors comme une ligne CHF, limite de l'AC-1).
    pub fn foreign(&self) -> Option<LineForeign> {
        let currency = self.account_currency.clone()?;
        let amount = self.amount_currency?;
        let rate = self.exchange_rate?;
        let source = self.rate_source.as_deref()?.parse().ok()?;
        Some(LineForeign {
            currency,
            amount,
            rate,
            source,
        })
    }

    /// Les attributs TVA de la ligne (Story tva1-4a, AC-3), `None` pour une
    /// ligne sans TVA — et aussi pour un rôle illisible (état que la contrainte
    /// `chk_jel_vat_role` exclut). ⚠️ Les comparaisons d'égalité (no-op d'un
    /// `PUT`) lisent les **colonnes**, non cette vue, pour qu'un rôle illisible
    /// ne se confonde pas avec « sans TVA ».
    pub fn vat(&self) -> Option<LineVat> {
        Some(LineVat {
            code_id: self.vat_code_id?,
            role: self.vat_role.as_deref()?.parse().ok()?,
            group: self.vat_group?,
            base_amount: self.vat_base_amount,
            activity_id: self.vat_activity_id,
        })
    }
}

/// En-tête + lignes, retourné par le repository pour les lectures.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryWithLines {
    pub entry: JournalEntry,
    pub lines: Vec<JournalEntryLine>,
    /// Avertissements de TVA calculés à l'enregistrement (Story tva1-4b, AC-5,
    /// C-4b-v1-1) : vides hors contrôle (lectures, écriture sans TVA,
    /// contre-passation, flux automatiques). `#[serde(skip)]` : le JSON d'une
    /// écriture est celui de la route, jamais cette structure (C-4b-p2-3).
    #[serde(skip)]
    pub vat_warnings: Vec<kesh_core::accounting::vat_lines::AvertissementTva>,
}

/// Données de création d'une écriture (lignes incluses).
///
/// Le `fiscal_year_id` et le `entry_number` sont calculés par le
/// repository — le caller ne les fournit pas.
#[derive(Debug, Clone)]
pub struct NewJournalEntry {
    pub company_id: i64,
    pub entry_date: NaiveDate,
    pub journal: Journal,
    pub description: String,
    /// Projet analytique (Epic 19, Story 19-3) : stampé sur **toutes** les lignes de
    /// l'écriture à l'insertion (propagation document-level depuis facture fournisseur /
    /// vente / banque). `None` = pas de projet. Le tag par-ligne (écritures manuelles,
    /// 19-2) sera porté séparément par `NewJournalEntryLine`.
    pub project_id: Option<i64>,
    pub lines: Vec<NewJournalEntryLine>,
}

/// Données de création d'une ligne d'écriture.
#[derive(Debug, Clone)]
pub struct NewJournalEntryLine {
    pub account_id: i64,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Projet analytique par-ligne (Epic 19, Story 19-2 — écritures manuelles).
    /// Prime sur `NewJournalEntry::project_id` (fallback document-level 19-3)
    /// à l'insertion : `line.project_id.or(new.project_id)`.
    pub project_id: Option<i64>,
    /// Partie en devise (Story 37-3a, AC-2) ; `None` pour une ligne CHF —
    /// la seule forme qu'emploient les chemins automatiques. **Sans
    /// `Default`** : chaque site de construction dit ce qu'il pose.
    pub foreign: Option<ForeignAmount>,
    /// Attributs TVA (Story tva1-4a, AC-3) ; `None` pour une ligne sans TVA —
    /// la forme qu'emploient tous les chemins automatiques avant TVA-5 et
    /// TVA-7. **Sans `Default`**, comme `foreign`.
    pub vat: Option<LineVat>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_conversion_roundtrip() {
        for core_variant in [
            kesh_core::accounting::Journal::Achats,
            kesh_core::accounting::Journal::Ventes,
            kesh_core::accounting::Journal::Banque,
            kesh_core::accounting::Journal::Caisse,
            kesh_core::accounting::Journal::OD,
        ] {
            let db_variant: Journal = core_variant.into();
            let back: kesh_core::accounting::Journal = db_variant.into();
            assert_eq!(core_variant, back);
        }
    }

    #[test]
    fn journal_as_str_is_consistent_between_enums() {
        // Garde-fou anti-dérive : si un variant est ajouté d'un côté
        // sans l'autre, les tests de roundtrip casseront, mais cette
        // assertion vérifie aussi que les représentations string sont
        // identiques (critique pour CHECK BINARY DB).
        assert_eq!(
            Journal::Achats.as_str(),
            kesh_core::accounting::Journal::Achats.as_str()
        );
        assert_eq!(
            Journal::Ventes.as_str(),
            kesh_core::accounting::Journal::Ventes.as_str()
        );
        assert_eq!(
            Journal::Banque.as_str(),
            kesh_core::accounting::Journal::Banque.as_str()
        );
        assert_eq!(
            Journal::Caisse.as_str(),
            kesh_core::accounting::Journal::Caisse.as_str()
        );
        assert_eq!(
            Journal::OD.as_str(),
            kesh_core::accounting::Journal::OD.as_str()
        );
    }

    #[test]
    fn journal_from_str_accepts_all_variants() {
        use std::str::FromStr;
        assert_eq!(Journal::from_str("Achats").unwrap(), Journal::Achats);
        assert_eq!(Journal::from_str("Ventes").unwrap(), Journal::Ventes);
        assert_eq!(Journal::from_str("Banque").unwrap(), Journal::Banque);
        assert_eq!(Journal::from_str("Caisse").unwrap(), Journal::Caisse);
        assert_eq!(Journal::from_str("OD").unwrap(), Journal::OD);
    }

    #[test]
    fn journal_from_str_rejects_unknown() {
        use std::str::FromStr;
        assert!(Journal::from_str("Inconnu").is_err());
    }
}
