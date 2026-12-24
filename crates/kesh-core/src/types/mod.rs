//! Types métier forts avec validation intégrée.
//!
//! Chaque type garantit l'intégrité des données dès la construction.
//! Aucune instance invalide ne peut exister en mémoire.

mod che_number;
mod creditor_reference;
mod iban;
pub(crate) mod mod97;
mod money;
mod qr_iban;

pub use che_number::CheNumber;
pub use creditor_reference::{CreditorReference, RefusReferenceRf};
pub use iban::Iban;
pub use money::{Money, format_two_decimals, round_for_display};
pub use qr_iban::QrIban;
