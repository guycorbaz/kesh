//! Moteur comptable — logique de partie double, immutabilité, balance.
//!
//! Ce module contient la logique métier pure (sans I/O) qui garantit
//! l'intégrité des écritures comptables conformément au Code des
//! obligations suisse (art. 957-964) :
//!
//! - **Partie double** : chaque écriture doit être équilibrée
//!   (`total_debit == total_credit`).
//! - **Immutabilité post-clôture** : vérifiée au niveau persistance
//!   (`kesh-db`), pas ici.
//! - **Intégrité arithmétique** : montants en `rust_decimal`, jamais
//!   de `f64`.
//!
//! L'API principale est [`validate`], qui transforme un
//! [`JournalEntryDraft`] en [`BalancedEntry`] si toutes les règles
//! métier passent.

pub mod balance;
pub mod exercice;
pub mod freezes;
pub mod fx;
pub mod fx_revaluation;
pub mod juridiction;
pub mod mentions_tva;
pub mod piece_externe;
pub mod pied;
#[cfg(any(test, feature = "test-support"))]
pub mod pied_generateur;
pub mod purchase;
pub mod vat;
pub mod vat_activities;
pub mod vat_activity_shares;
pub mod vat_annual;
pub mod vat_assistant;
pub mod vat_calendar;
pub mod vat_chiffres;
pub mod vat_codes;
pub mod vat_concordance;
pub mod vat_defaults;
pub mod vat_documents;
pub mod vat_form;
#[cfg(any(test, feature = "test-support"))]
pub mod vat_form_generateur;
pub mod vat_instalments;
pub mod vat_lines;
pub mod vat_mode_transition;
pub mod vat_payment;
pub mod vat_received;
pub mod vat_recoding;
pub mod vat_returns;
pub mod vat_settings;
pub mod vat_settlement;
pub mod vat_transfert;

pub use balance::{
    BalancedEntry, Journal, JournalEntryDraft, JournalEntryLineDraft, fx_line_error, validate,
};
pub use fx::{
    ForeignAmount, FxLineError, RateFromChfError, RateProvenance, check_foreign_line, fx_chf,
    rate_from_chf,
};
pub use purchase::{LineNotInCentimes, purchase_invoice_totals, purchase_line_total};
pub use vat::{line_vat_amount, vat_from_gross};
pub use vat_assistant::{
    Brouillon, CompteTva, EntreeAssistant, GenreAssistant, LigneProposee, ModeMontant, Part,
    RefusAssistant, SourceTva, proposer_lignes,
};
pub use vat_defaults::{
    CodeCandidat, CompteAProposer, CriteresCode, DefautPropose, MotifAucun, SourceDefaut,
    choisir_code, indication_pour, proposer_defaut,
};
pub use vat_documents::{PriceDisplay, PriceType, UnknownVatDocumentValue, VatRounding};
pub use vat_lines::{LineVat, VatLineRole};
