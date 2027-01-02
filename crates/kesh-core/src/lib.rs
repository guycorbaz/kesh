//! kesh-core — Logique métier pure, zéro I/O.
//!
//! Ce crate contient les types domaine, les validations métier et les règles
//! comptables. Il n'a aucune dépendance sur la base de données, le réseau
//! ou le filesystem.

pub mod accounting;
pub mod bank_imports;
pub mod buildings;
pub mod card_number;
pub mod chart_of_accounts;
pub mod csv;
pub mod currency;
pub mod dates;
pub mod email_template_engine;
pub mod errors;
pub mod exchange_rates;
pub mod horloge;
pub mod invoice_format;
pub mod leases;
pub mod lettering;
pub mod listing;
pub mod payment_text;
pub mod products;
pub mod serde_option;
pub mod text;
pub mod types;
