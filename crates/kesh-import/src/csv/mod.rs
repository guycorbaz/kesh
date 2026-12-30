//! Parseur CSV bancaire multi-encodage avec profils par banque (Story 8-2).
//!
//! Pipeline :
//! 1. [`encoding::detect_encoding`] — BOM check (priorité 1) → UTF-8 strict
//!    (priorité 2) → chardetng heuristique (priorité 3 sur 1024 bytes max).
//! 2. [`parser::parse_csv`] — décodage + skip header + iter rows mappées via
//!    [`profile::CsvProfile.column_mapping`] → `Vec<ImportedTransaction>`.
//! 3. Stricte rejet partiel (FR51 v0.1) : toute erreur ligne agrège dans
//!    [`crate::CsvError::PartialFailure`] cap 100 (Pass 2 H'1).
//!
//! Aides des exports lus par noms de colonnes (Story 38-11a, PayPal ; reprises
//! par Wise et Stripe) : [`by_name`] (en-tête par noms, boucle de lecture),
//! `line_errors` (collecte des erreurs de ligne) et [`amount`] (montants à
//! forme fermée).
//!
//! Pas de dépendance sur `kesh-core` ou `kesh-db` (crate publiable, cf.
//! décision architecture #7).

pub mod amount;
pub mod by_name;
pub mod encoding;
pub(crate) mod fees;
pub(crate) mod line_errors;
pub mod parser;
pub mod profile;
pub(crate) mod state;
pub(crate) mod unread;

pub use amount::{parse_api_amount, parse_dot_decimal_amount};
pub(crate) use by_name::read_records;
pub use by_name::{ColumnsByName, HeaderByNameError};
pub use encoding::{DetectedEncoding, detect_encoding};
pub use parser::{
    DEFAULT_CSV_CURRENCY, MAX_REPORTED_CURRENCIES, ParseCsvOutcome, empty_valid_sentinel_date,
    parse_csv, parse_csv_collect,
};
pub use profile::{ColumnMapping, CsvProfile, DebitSign, MAX_HEADER_ROW_COUNT};
pub use state::{MAX_SET_ASIDE_ROWS, SetAsideRow, SetAsideRows};
