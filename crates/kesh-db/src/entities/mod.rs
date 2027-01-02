//! Entités de données persistées.
//!
//! Chaque entité correspond à une table MariaDB. Les structs de création
//! (`New*`) et de mise à jour (`*Update`) ne contiennent que les champs
//! modifiables par le client — l'id, la version et les timestamps sont
//! gérés par la base.

pub mod account;
pub mod address;
pub mod api_key;
pub mod audit_log;
pub mod bank_account;
pub mod bank_import;
pub mod bank_profile;
pub mod bank_transaction;
pub mod building;
pub mod company;
pub mod company_dunning_settings;
pub mod company_invoice_settings;
pub mod contact;
pub mod contact_person;
pub mod credit_note;
pub mod dunning_level;
pub mod email_template;
pub mod email_template_defaults;
pub mod fiscal_year;
pub mod imported_supplier_invoice;
pub mod invoice;
pub mod invoice_number_sequence;
pub mod invoice_reminder;
pub mod invoice_settlement;
pub mod journal_entry;
pub mod journal_entry_document;
pub mod lease;
pub mod line_type;
pub mod mcp_key;
pub mod mcp_prompt;
pub mod mcp_prompt_standards;
pub mod mcp_send;
pub mod mcp_server_settings;
pub mod onboarding;
pub mod password_reset_token;
pub mod payment_batch;
pub mod product;
pub mod product_price;
pub mod project;
pub mod reconciliation_rule;
pub mod refresh_token;
pub mod supplier_invoice;
pub mod user;
pub mod vat_activity;
pub mod vat_code;
pub mod vat_instalment;
pub mod vat_rate;
pub mod vat_return;
pub mod vat_settings;

pub use account::{
    Account, AccountRole, AccountType, AccountUpdate, CurrencyChange, DefaultVatCodeChange,
    FreezeTarget, FxAccounts, FxAccountsOrigin, MirrorChange, MirrorLink, NewAccount,
    OwnFxAccounts, OwnFxAccountsChange, ParentChange,
};
pub use api_key::{ApiKey, ApiKeyScope, NewApiKey};
pub use audit_log::{AUDIT_ENTITY_ID_NONE, Acteur, ActorType, AuditLogEntry, NewAuditLogEntry};
pub use bank_account::{
    BankAccount, BankAccountKind, BankAccountProvider, NewBankAccount, PaypalSettings,
};
pub use bank_import::{BankImport, BankImportSourceFormat, NewBankImport};
pub use bank_profile::{BankProfile, NewBankProfile};
pub use bank_transaction::{BankTransaction, BankTransactionStatus, NewBankTransaction};
pub use company::{Company, CompanyUpdate, CurrencySettingsUpdate, Language, NewCompany, OrgType};
pub use company_dunning_settings::{CompanyDunningSettings, CompanyDunningSettingsUpdate};
pub use company_invoice_settings::{CompanyInvoiceSettings, CompanyInvoiceSettingsUpdate};
pub use contact::{Contact, ContactType, ContactUpdate, NewContact};
pub use credit_note::{CreditNote, CreditNoteLine, CreditNoteListItem, NewCreditNote};
pub use dunning_level::{DunningLevel, NewDunningLevel, UpdateDunningLevel};
pub use email_template::{EffectiveEmailTemplate, EmailTemplate, EmailTemplateType};
pub use email_template_defaults::default_template;
pub use fiscal_year::{FiscalYear, FiscalYearStatus, NewFiscalYear, RateKind};
pub use imported_supplier_invoice::{
    DocumentMeta, ImportedSupplierInvoice, NewImportedSupplierInvoice, QrColumns,
};
pub use invoice::{Invoice, InvoiceLine, InvoiceUpdate, NewInvoice, NewInvoiceLine, PdfOrigin};
pub use invoice_number_sequence::InvoiceNumberSequence;
pub use invoice_reminder::{InvoiceReminder, NewInvoiceReminder, ReminderChannel};
pub use invoice_settlement::{
    InvoiceSettlement, NewInvoiceSettlement, SettlementKind,
    WriteOffNature as SettlementWriteOffNature,
};
pub use journal_entry::{
    ForeignAmount, Journal, JournalEntry, JournalEntryLine, JournalEntryWithLines, LineForeign,
    LineVat, NewJournalEntry, NewJournalEntryLine, RateProvenance, VatLineRole,
};
pub use lease::{LeaseKind, LeaseLineNature};
pub use line_type::LineType;
pub use mcp_key::{
    McpKey, McpScope, McpScopeError, McpScopes, NewMcpKey, SendValidation, StoredMcpScopes,
};
pub use mcp_send::{
    Decision, EnvoiDecide, EnvoiDetail, EnvoiPourCle, EnvoiResume, ErreurDecision, ErreurDepot,
    EtatEnvoi, NouvelEnvoi,
};
pub use mcp_server_settings::{McpServerSettings, McpServerSettingsUpdate};
pub use onboarding::{OnboardingState, UiMode};
pub use password_reset_token::PasswordResetToken;
pub use payment_batch::{NewPaymentBatch, PaymentBatch, PaymentBatchItem};
pub use product::{NewProduct, Product, ProductUpdate};
pub use project::{NewProject, Project, UpdateProject};
pub use reconciliation_rule::{
    NewReconciliationRule, ReconciliationMatchType, ReconciliationRule, UpdateReconciliationRule,
};
pub use refresh_token::{NewRefreshToken, RefreshToken};
pub use supplier_invoice::{
    NewSupplierInvoice, NewSupplierInvoiceLine, SettlementChoice, SupplierInvoice,
    SupplierInvoiceLine,
};
pub use user::{NewUser, Role, User, UserUpdate};
pub use vat_activity::{VatActivity, VatActivityFields, VatNetRate, VatNetRateFields};
pub use vat_code::{VatCode, VatCodeEquivalence, VatCodeFields};
pub use vat_rate::{NewVatRate, UpdateVatRate, VatRate, vat_category};
pub use vat_settings::{VatRegistration, VatRegistrationFields, VatYear};
