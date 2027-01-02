//! kesh-import — Parseurs bancaires CAMT.053 et CSV (publiable, zéro dépendance interne).
//!
//! Ce crate est volontairement autonome : il ne dépend d'aucun autre crate du
//! workspace Kesh (`kesh-core`, `kesh-db`, etc.) et ne référence pas leurs
//! types. Les conversions vers les types domaine de `kesh-core` sont
//! implémentées **côté `kesh-core`** via `From`/`Into` (cf. décision
//! architecture #7).
//!
//! Cette indépendance permet :
//!
//! - Publication indépendante sur crates.io (vérification :
//!   `cargo publish --dry-run -p kesh-import`).
//! - Réutilisation par d'autres projets Rust ayant besoin de parser des
//!   fichiers CAMT.053 ou CSV bancaires.
//! - Découplage de l'évolution du domaine Kesh par rapport au format de
//!   relevé bancaire (versions ISO 20022 multiples, profils CSV par banque).
//!
//! # Modules
//!
//! - [`types`] : types autonomes [`ImportedStatement`] / [`ImportedTransaction`]
//!   représentant un relevé importé.
//! - [`error`] : enum [`CamtError`] / [`CsvError`] / [`ImportError`] pour les
//!   défaillances des parseurs.
//! - [`camt053`] : parseur CAMT.053 v04 / v08 (Story 8-1a).
//! - [`csv`] : parseur CSV multi-encodage / multi-profils (Story 8-2).
//! - [`wise`] : lecteur du CSV « relevé » de Wise (un solde, une devise).
//! - [`paypal`] : lecteur du CSV PayPal « Balance affecting transactions »,
//!   par noms de colonnes (Story 38-11a).
//! - [`paypal_api`] : lecture d'une page de l'API PayPal « Transaction Search »
//!   et conversion vers le modèle du CSV (Story 38-12a).

pub mod camt053;
pub mod csv;
pub mod error;
pub mod paypal;
pub mod paypal_api;
pub mod stripe;
pub mod types;
pub mod wise;

/// Première année qu'un relevé peut porter : celle qu'une colonne de date de la
/// base sait tenir (Story 33-4). Ce crate n'a aucune dépendance interne, si bien
/// que la plage de `kesh_core::dates` y est recopiée ; `kesh-api` teste l'égalité.
pub const ANNEE_MIN: i32 = 1000;

/// Dernière année qu'un relevé peut porter (cf. [`ANNEE_MIN`]).
pub const ANNEE_MAX: i32 = 9999;

/// Une date de relevé dans la plage de la base.
pub(crate) fn annee_recevable(date: chrono::NaiveDate) -> bool {
    (ANNEE_MIN..=ANNEE_MAX).contains(&chrono::Datelike::year(&date))
}

pub use camt053::parse as parse_camt053;
pub use csv::{
    ColumnMapping, ColumnsByName, CsvProfile, DEFAULT_CSV_CURRENCY, DebitSign, DetectedEncoding,
    HeaderByNameError, MAX_HEADER_ROW_COUNT, MAX_REPORTED_CURRENCIES, MAX_SET_ASIDE_ROWS,
    ParseCsvOutcome, SetAsideRow, SetAsideRows, empty_valid_sentinel_date, parse_api_amount,
    parse_csv, parse_csv_collect, parse_dot_decimal_amount,
};
pub use error::{
    CamtError, CsvError, CsvLineError, CsvLineErrorCode, ImportError,
    MAX_CSV_LINE_ERROR_VALUE_CHARS, MAX_CSV_LINE_ERRORS,
};
pub use paypal::{
    BalanceImpact, DateOrder, PaypalCsv, PaypalCsvError, PaypalLineError, PaypalLineErrorCode,
    PaypalRow, parse_paypal_csv,
};
pub use stripe::{
    StripeCsvError, StripeLineError, StripeLineErrorCode, StripePayoutCsv, StripePayoutRow,
    parse_stripe_payout_csv,
};
pub use types::{ImportedStatement, ImportedTransaction, SourceFormat, UnreadColumn};
pub use wise::{
    WiseCsv, WiseCsvError, WiseDirection, WiseLineError, WiseLineErrorCode, WiseRow, parse_wise_csv,
};
