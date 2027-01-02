//! kesh-reconciliation — Réconciliation bancaire (Story 8-4 + 8-5a-base).
//!
//! Modules :
//!
//! - [`matching`] : helper pure `propose_matches` calculant des
//!   propositions d'appariement transaction bancaire ↔ facture avec
//!   un score de confiance pondéré (montant 0.50 + référence 0.40 +
//!   contact 0.10).
//! - [`mutex`] : verrous nommés MariaDB
//!   `GET_LOCK('reconcile:{base}:{company}:{account}', timeout)`, qui mettent
//!   en série les gestes sur un même compte bancaire. Un geste de rapprochement
//!   prend `with_account_lock_past_commit`, qui rend le verrou après le commit ;
//!   `with_account_lock` le rend avant.
//! - [`manual`] : (Story 8-5a-base FR45) helper public
//!   `build_journal_entry_for_counterparty` pure (zéro I/O) qui
//!   construit une `NewJournalEntry` à 2 lignes équilibrées sign-aware
//!   pour le flow `POST /api/v1/reconciliation/manual`. Signature
//!   stable contractée pour 8-5a-bis (split) et 8-5b (rules engine).
//! - [`split`] : (Story 8-5a-bis FR48) helpers publics
//!   `build_split_journal_entry` (N+1 lignes équilibrées) et
//!   `validate_split_balance` (Decimal exact `==`) pour le flow
//!   `POST /api/v1/reconciliation/split`.
//! - [`errors`] : enum [`ReconciliationError`] commun aux modules.
//! - [`provider_review`] : (Story 38-11c2) revue **commune** d'un compte de
//!   prestataire de paiement (`build_review`, paramétrage `ProviderSpec`),
//!   servie à PayPal, Wise et Stripe.
//! - [`paypal`] : (Story 38-11c2) le paramétrage PayPal (classement,
//!   identifiants `TXN`, libellés).
//! - [`conversion`] : (Story 38-11c2) le plan pur d'une conversion de
//!   prestataire (une écriture si un côté est en CHF, deux sinon).
//! - [`wise`] : (Story 39-11c) le paramétrage Wise (classement, paiement par
//!   carte converti groupé, écarts propres).
//! - [`stripe`] : (Story 40-7c) le paramétrage Stripe (classement,
//!   identifiants `ch_`/`py_`/`po_`, libellés) et la revue de ses versements.
//! - [`vat_liability`] : (Story tva4b-4) la note pure des propositions de
//!   paiement d'une dette de TVA (`propose_vat_liabilities` : référence RF 0,60
//!   par `CreditorReference::trouver_dans`, montant 0,40, sens certain).

pub mod conversion;
pub mod errors;
pub mod manual;
pub mod matching;
pub mod mutex;
pub mod paypal;
pub mod provider_review;
pub mod rules;
pub mod split;
pub mod stripe;
pub mod vat_liability;
pub mod wise;

pub use errors::ReconciliationError;
pub use manual::build_journal_entry_for_counterparty;
pub use matching::{
    KnownContact, MatchProposal, MatchScore, MatchableDocument, PreparedName, RentPayer,
    carries_kesh_qrr, propose_matches, reference_lue, rent_payer,
};
pub use mutex::{with_account_lock, with_account_lock_past_commit, with_account_locks};
pub use rules::{first_matching_rule, rule_matches};
pub use split::{SplitDetail, SplitImbalance, build_split_journal_entry, validate_split_balance};
pub use vat_liability::{VatLiabilityProposal, propose_vat_liabilities};
