//! Repositories : fonctions libres par entité pour les opérations CRUD.
//!
//! Un fichier par entité. Pattern : `create`, `find_by_id`, `update`, `list`
//! comme API standard. Les méthodes spécifiques (`find_by_username`,
//! `list_by_company`, `close`) s'ajoutent là où c'est nécessaire.

pub mod account_balances;
pub mod accounts;
pub mod api_keys;
pub mod audit_log;
pub mod backup_schedule;
pub mod bank_accounts;
pub mod bank_imports;
pub mod bank_profiles;
pub mod bank_transactions;
pub mod buildings;
pub mod closing_checks;
pub mod companies;
pub mod company_dunning_settings;
pub mod company_invoice_settings;
pub mod contact_persons;
pub mod contacts;
pub mod credit_note_number_sequences;
pub mod credit_notes;
pub mod customer_accounts;
pub mod diminutions_tva;
pub mod dunning_eligibility;
pub mod dunning_levels;
pub mod duplicate_policy;
pub mod email_templates;
pub mod exchange_rates;
pub mod fiscal_years;
pub mod fx_revaluation;
pub mod grouped_settlements;
pub mod imported_supplier_invoices;
pub mod installation_settings;
pub mod invoice_number_sequences;
pub mod invoice_reminders;
pub mod invoice_settlements;
pub mod invoice_settlements_write;
pub mod invoices;
pub mod journal_entries;
pub mod journal_entry_conversions;
pub mod journal_entry_documents;
pub(crate) mod journal_entry_fx;
pub mod journal_entry_number_sequences;
pub mod lease_invoices;
pub mod leases;
pub mod letterings;
pub mod line_attributes;
pub mod mcp_keys;
pub mod mcp_prompts;
pub mod mcp_sends;
pub mod mcp_server_settings;
pub mod onboarding;
pub mod opening_complement;
pub mod password_reset_tokens;
pub mod payment_batches;
pub mod products;
pub mod project_reassignment;
pub mod projects;
pub mod provider_review;
pub mod reconciliation;
pub mod reconciliation_cancel;
pub mod reconciliation_group_candidates;
pub mod reconciliation_link;
pub mod reconciliation_rules;
pub mod refresh_tokens;
mod revocation_cle;
pub mod sale_documents_vat;
pub mod settlement_cancellation;
pub mod solde_tva;
pub mod supplier_documents_vat;
pub mod supplier_invoices;
pub mod users;
pub mod vat_activities;
pub mod vat_codes;
pub mod vat_concordance;
pub mod vat_form;
pub mod vat_instalments;
pub mod vat_liabilities;
pub mod vat_lines;
pub mod vat_mode_transitions;
pub mod vat_net_rates;
pub mod vat_rates;
pub mod vat_received;
pub mod vat_recoding;
pub mod vat_return_documents;
pub mod vat_returns;
pub mod vat_settings;
pub mod vat_transfert;

/// Limite haute pour les appels `list()` : évite les OOM par `fetch_all`
/// sur de gros résultats. S'applique à toutes les entités.
pub const MAX_LIST_LIMIT: i64 = 1000;
