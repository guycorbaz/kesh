pub mod accounts;
pub mod admin;
pub mod api_keys;
pub mod audit_log;
pub mod auth;
pub mod backup_schedule;
pub mod bank_accounts;
pub(crate) mod bank_import_fingerprint;
pub mod bank_imports;
pub mod bank_profiles;
pub mod bank_statements_manual;
pub mod buildings;
pub mod client_number_issues;
pub mod companies;
pub mod company_dunning_settings;
pub mod company_invoice_settings;
pub mod contact_persons;
pub mod contacts;
pub mod contrepartie_tva;
pub mod credit_notes;
pub mod dunning_levels;
pub mod dunning_reminders;
pub mod email_templates;
pub mod email_test;
pub mod exchange_rates;
pub mod exports;
pub mod fiscal_years;
pub mod fx_revaluation;
pub mod health;
pub mod i18n;
pub mod imported_supplier_invoices;
pub mod invoice_email;
mod invoice_external;
pub mod invoice_original_pdf;
pub mod invoice_pdf;
pub mod invoice_pdf_service;
pub mod invoices;
pub mod issued_invoice_pdf;
pub mod journal_entries;
pub mod journal_entry_documents;
pub mod lease_invoices;
pub mod lease_invoices_pdf;
pub mod leases;
pub mod letterings;
pub mod limits;
pub mod mcp;
pub mod mcp_envois;
pub mod mcp_keys;
pub mod mcp_prompts;
pub mod mcp_server_settings;
pub mod onboarding;
pub mod opening_balances;
pub mod payment_batches;
pub mod paypal;
pub mod paypal_downloads;
pub mod paypal_imports;
pub mod products;
pub mod profile;
pub mod projects;
pub mod provider_accept;
pub mod provider_imports;
pub mod reconciliation;
pub mod reconciliation_group;
pub mod reconciliation_rules;
pub mod reconciliation_vat;
pub mod reports;
pub mod session_settings;
pub mod setup;
pub mod stripe;
pub mod stripe_downloads;
pub mod stripe_imports;
pub mod supplier_invoices;
pub mod test_endpoints;
pub(crate) mod tx;
pub mod users;
pub mod vat;
pub mod vat_activities;
pub mod vat_calendar;
pub mod vat_codes;
pub mod vat_instalments;
pub mod vat_mode_transitions;
pub mod vat_periods;
pub mod vat_recoding;
pub mod vat_return_documents;
pub mod vat_returns;
pub mod vat_settings;
pub mod wise;
pub mod wise_imports;

use serde::Serialize;

/// Envelope standard pour toutes les réponses de liste paginée.
///
/// Format JSON :
/// ```json
/// { "items": [...], "total": 123, "offset": 50, "limit": 50 }
/// ```
///
/// Story 3.4 — réutilisable par toutes les routes list-like futures
/// (contacts, factures, imports). Extraction dans un module partagé
/// dédié si le pattern se répète — YAGNI pour v0.1.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListResponse<T: Serialize> {
    pub items: Vec<T>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}
