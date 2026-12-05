//! Fiche de bail — la part **pure** (Story 80-1a, #223).
//!
//! Une fiche de bail lie un locataire (un contact) et un objet loué ; elle porte
//! le loyer avec son **historique daté**, le compte du loyer, le taux de TVA et,
//! pour information seulement, les autres éléments du bail (préavis, termes de
//! résiliation, taux de référence, IPC, garantie, remarque, échéance notée).
//!
//! Ce module rassemble ce qui se décide **sans base** :
//!
//! - [`validate`] : les règles de la fiche, une variante de [`LeaseRuleError`]
//!   par règle (la route traduit chacune en son code `LEASE_*`) ;
//! - [`rent_at`] : le loyer en vigueur à une date — la ligne la plus récente dont
//!   la date est antérieure ou égale à cette date ; aucun avant l'entrée ;
//! - [`lease_state`] : l'état affiché (à venir, en cours, terminé), calculé et
//!   jamais stocké ; « archivé » prime et se décide chez l'appelant.
//!
//! Kesh ne calcule rien d'autre : ni adaptation du loyer, ni délai de
//! résiliation, ni écriture pour la garantie.

use chrono::NaiveDate;
use rust_decimal::Decimal;

/// Longueur maximale (en caractères) du libellé de l'objet loué.
pub const MAX_OBJECT_LABEL_LEN: usize = 255;
/// Longueur maximale de l'adresse de l'objet.
pub const MAX_OBJECT_ADDRESS_LEN: usize = 500;
/// Longueur maximale de l'échéance notée (`dueTerms`).
pub const MAX_DUE_TERMS_LEN: usize = 255;
/// Longueur maximale des termes de résiliation.
pub const MAX_TERMINATION_TERMS_LEN: usize = 255;
/// Longueur maximale de l'IPC à la signature.
pub const MAX_CPI_LEN: usize = 64;
/// Longueur maximale du nom de la banque de la garantie.
pub const MAX_DEPOSIT_BANK_LEN: usize = 255;
/// Longueur maximale de la remarque.
pub const MAX_REMARK_LEN: usize = 2000;
/// Nombre maximal de lignes de l'historique du loyer.
pub const MAX_RENTS: usize = 120;
/// Préavis maximal, en mois.
pub const MAX_NOTICE_MONTHS: i32 = 24;
/// Nombre maximal de décimales d'un montant (loyer, garantie) et du taux de
/// référence : celui des colonnes `DECIMAL(19,2)` et `DECIMAL(4,2)`.
pub const MAX_SCALE: u32 = 2;

/// Plafond d'un montant (loyer, garantie) : 1 000 000 000, comme les prix.
pub fn max_amount() -> Decimal {
    Decimal::from(1_000_000_000_i64)
}

/// Plafond du taux de référence : 20 (%).
pub fn max_reference_rate() -> Decimal {
    Decimal::from(20)
}

/// Une ligne de l'historique du loyer : « dès le `valid_from` : loyer
/// `rent_amount` ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RentEntry {
    /// Date dès laquelle le loyer vaut.
    pub valid_from: NaiveDate,
    /// Montant du loyer (CHF, deux décimales au plus).
    pub rent_amount: Decimal,
}

/// Les champs d'une fiche de bail, tels que reçus — sans contact ni compte
/// résolus (la route et le dépôt les contrôlent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseDraft {
    /// Libellé de l'objet loué (obligatoire, non blanc).
    pub object_label: String,
    /// Adresse de l'objet.
    pub object_address: Option<String>,
    /// Date d'entrée.
    pub start_date: NaiveDate,
    /// Durée fixe (`true`) ou indéterminée (`false`).
    pub fixed_term: bool,
    /// Date de fin : facultative pour une durée indéterminée, obligatoire pour
    /// une durée fixe.
    pub end_date: Option<NaiveDate>,
    /// Échéance notée, texte libre (information seulement).
    pub due_terms: Option<String>,
    /// Préavis, en mois (0 à 24).
    pub notice_months: Option<i32>,
    /// Termes de résiliation, texte libre.
    pub termination_terms: Option<String>,
    /// Taux de référence à la signature (0 à 20, deux décimales).
    pub reference_rate: Option<Decimal>,
    /// IPC à la signature, texte libre.
    pub cpi_at_signature: Option<String>,
    /// Garantie détenue.
    pub deposit_held: bool,
    /// Montant de la garantie.
    pub deposit_amount: Option<Decimal>,
    /// Banque de la garantie.
    pub deposit_bank: Option<String>,
    /// Date de la garantie.
    pub deposit_date: Option<NaiveDate>,
    /// Remarque libre.
    pub remark: Option<String>,
    /// L'historique du loyer, dans l'ordre envoyé.
    pub rents: Vec<RentEntry>,
}

/// Pourquoi une fiche de bail est refusée — une variante par règle. Les refus
/// d'une ligne de l'historique portent sa position **dans la liste envoyée**
/// (`rent_index`, 0-based) et sa date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseRuleError {
    /// Un champ hors de ses bornes : longueur, préavis, taux de référence,
    /// montant de la garantie. `field` est le nom JSON du champ.
    FieldInvalid {
        /// Nom JSON du champ (`objectLabel`, `noticeMonths`…).
        field: &'static str,
    },
    /// La date de fin précède la date d'entrée.
    EndBeforeStart,
    /// Une durée fixe sans date de fin.
    FixedTermWithoutEnd,
    /// L'historique du loyer est vide.
    RentsEmpty,
    /// L'historique compte plus de [`MAX_RENTS`] lignes.
    RentsTooMany,
    /// La ligne la plus ancienne n'est pas datée de l'entrée, ou une ligne est
    /// datée avant l'entrée.
    FirstRentNotAtStart {
        /// Position de la ligne fautive dans la liste envoyée.
        rent_index: usize,
        /// Sa date.
        valid_from: NaiveDate,
    },
    /// Deux lignes portent la même date.
    RentDateDuplicate {
        /// Position de la seconde ligne à cette date.
        rent_index: usize,
        /// La date répétée.
        valid_from: NaiveDate,
    },
    /// Une ligne est datée après la fin du bail.
    RentAfterEnd {
        /// Position de la ligne fautive.
        rent_index: usize,
        /// Sa date.
        valid_from: NaiveDate,
    },
    /// Un loyer nul ou négatif, au-delà de 1 000 000 000, ou à plus de deux
    /// décimales.
    AmountInvalid {
        /// Position de la ligne fautive.
        rent_index: usize,
        /// Sa date.
        valid_from: NaiveDate,
    },
    /// Garantie décochée avec un montant, une banque ou une date.
    DepositInconsistent,
}

impl LeaseRuleError {
    /// Le code d'erreur de l'API (`LEASE_*`).
    pub fn code(&self) -> &'static str {
        match self {
            Self::FieldInvalid { .. } => "LEASE_FIELD_INVALID",
            Self::EndBeforeStart => "LEASE_END_BEFORE_START",
            Self::FixedTermWithoutEnd => "LEASE_FIXED_TERM_WITHOUT_END",
            Self::RentsEmpty => "LEASE_RENTS_EMPTY",
            Self::RentsTooMany => "LEASE_RENTS_TOO_MANY",
            Self::FirstRentNotAtStart { .. } => "LEASE_FIRST_RENT_NOT_AT_START",
            Self::RentDateDuplicate { .. } => "LEASE_RENT_DATE_DUPLICATE",
            Self::RentAfterEnd { .. } => "LEASE_RENT_AFTER_END",
            Self::AmountInvalid { .. } => "LEASE_AMOUNT_INVALID",
            Self::DepositInconsistent => "LEASE_DEPOSIT_INCONSISTENT",
        }
    }
}

/// L'état affiché d'une fiche (calculé, jamais stocké).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseState {
    /// Aujourd'hui précède l'entrée.
    Upcoming,
    /// Entre l'entrée et la fin, bornes comprises (ou sans fin).
    Current,
    /// La fin précède aujourd'hui.
    Ended,
    /// La fiche est archivée — prime sur les trois autres ; décidé par
    /// l'appelant, qui connaît `active`.
    Archived,
}

impl LeaseState {
    /// La valeur de l'API (`upcoming`, `current`, `ended`, `archived`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upcoming => "upcoming",
            Self::Current => "current",
            Self::Ended => "ended",
            Self::Archived => "archived",
        }
    }
}

/// Juge une fiche de bail ; rend le premier refus rencontré.
pub fn validate(draft: &LeaseDraft) -> Result<(), LeaseRuleError> {
    let _ = draft;
    todo!("Story 80-1a, T2")
}

/// Le loyer en vigueur à `date` : la ligne la plus récente dont la date est
/// antérieure ou égale à `date` ; `None` avant la première ligne. L'ordre des
/// lignes est indifférent.
pub fn rent_at(rents: &[RentEntry], date: NaiveDate) -> Option<RentEntry> {
    let _ = (rents, date);
    todo!("Story 80-1a, T2")
}

/// L'état d'une fiche active au jour `today` : « à venir » avant l'entrée,
/// « terminé » après la fin, « en cours » sinon (le jour de la fin compris).
pub fn lease_state(start: NaiveDate, end: Option<NaiveDate>, today: NaiveDate) -> LeaseState {
    let _ = (start, end, today);
    todo!("Story 80-1a, T2")
}

#[cfg(test)]
mod tests;
