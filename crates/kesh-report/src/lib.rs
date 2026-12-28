//! kesh-report — Générateurs de rapports comptables.
//!
//! Cette crate fournit les 4 rapports comptables réglementaires :
//! - [`balance_sheet`] — Bilan (actifs / passifs / capitaux propres)
//! - [`income_statement`] — Compte de résultat (produits / charges)
//! - [`trial_balance`] — Balance des comptes (soldes débit/crédit)
//! - [`journal_report`] — Journaux (Achats, Ventes, Banque, Caisse, OD)
//!
//! Story 55-3a — [`documents`], les justificatifs d'une écriture (`hasDocuments`
//! du journal et du grand livre, liste de `GET /journal-entries/{id}/documents`).
//!
//! Tous les rapports retournent des structures `Serialize` en camelCase pour
//! consommation directe par les routes HTTP de `kesh-api`.
//!
//! Story 9-2a — Sérialiseurs export PDF & CSV :
//! - [`pdf`] — 4 fonctions `render_*_pdf` (printpdf 0.7, Helvetica builtin).
//! - [`csv`] — 4 fonctions `render_*_csv` (csv 1.3, BOM UTF-8, `;` delimiter, CRLF).
//!
//! Story 46-3 — le bilan et le compte de résultat **par groupes**
//! (`render_grouped_*`), et [`texte_pdf`], l'extracteur de texte PDF des tests.
//! Story 46-6b — la balance des comptes par groupes, par les mêmes lignes
//! ([`render_grouped_trial_balance_pdf`](pdf::render_grouped_trial_balance_pdf),
//! [`render_grouped_trial_balance_csv`](csv::render_grouped_trial_balance_csv)).

pub mod account_summary;
pub mod aged_receivables;
pub mod balance_sheet;
pub mod csv;
pub mod documents;
pub mod errors;
#[cfg(test)]
mod essai_groupes;
pub mod general_ledger;
pub mod groupes;
pub mod homepage_summary;
pub mod income_statement;
pub mod journal_report;
pub mod opening;
pub mod pdf;
pub mod period;
pub mod plan_comptable;
pub mod presentation;
pub mod project_report;
pub mod texte_pdf;
pub mod trial_balance;
#[cfg(test)]
mod vat_form_fixture;

pub use account_summary::{AccountSummary, generate as generate_account_summary};
pub use aged_receivables::{
    AgedBucket, AgedReceivables, AgedReceivablesRow, generate as generate_aged_receivables,
    generate_for_contact as generate_aged_receivables_for_contact,
};
pub use balance_sheet::{
    AccountBalance, BalanceSheet, MirrorSource, generate as generate_balance_sheet,
};
pub use csv::{render_aged_receivables_csv, render_general_ledger_csv, render_plan_comptable_csv};
pub use documents::{EntryDocument, EntryDocumentKind, PdfStatus};
pub use errors::ReportError;
pub use general_ledger::{
    GeneralLedger, LedgerLine, LedgerOptions, LedgerPeriod, LedgerSection, MAX_LEDGER_LIMIT,
    generate as generate_general_ledger,
};
pub use groupes::{
    ArbreComptes, AvecGroupes, Grouping, LigneBalanceGroupee, LigneRapport, NiveauDetail,
    OptionsGroupes, PositionSousTotal, SectionsBilan, SectionsResultat,
};
pub use homepage_summary::{
    FiscalYearChoice, HomepageSummary, generate as generate_homepage_summary,
    generate_for as generate_homepage_summary_for,
};
pub use income_statement::{IncomeStatement, generate as generate_income_statement};
pub use journal_report::{
    JournalEntryLineRow, JournalEntryRow, JournalReport, JournalSection,
    generate as generate_journal_report,
};
pub use pdf::render_general_ledger_pdf;
pub use pdf::{PlanPdfLabels, render_plan_comptable_pdf};
pub use period::ReportPeriod;
pub use plan_comptable::{LignePlan, ordonner_plan};
pub use trial_balance::{TrialBalance, TrialBalanceRow, generate as generate_trial_balance};

// Story 9-2a — re-exports PDF & CSV
pub use csv::{
    render_balance_sheet_csv, render_income_statement_csv, render_journal_report_csv,
    render_trial_balance_csv,
};
pub use pdf::{
    PdfContext, SectionLabels, render_balance_sheet_pdf, render_income_statement_pdf,
    render_journal_report_pdf, render_trial_balance_pdf,
};

// Story 46-3 — exports du bilan et du compte de résultat par groupes ;
// Story 46-6b — de la balance.
pub use csv::{
    render_grouped_balance_sheet_csv, render_grouped_income_statement_csv,
    render_grouped_trial_balance_csv,
};
pub use pdf::{
    render_grouped_balance_sheet_pdf, render_grouped_income_statement_pdf,
    render_grouped_trial_balance_pdf,
};

// Story 19-6a — rapports analytiques par projet
pub use csv::render_project_expenses_csv;
pub use pdf::{ProjectExpensesPdfLabels, render_project_expenses_pdf};
pub use project_report::{
    ExpenseAccountRow, ProjectEntryRef, ProjectExpenseSection, ProjectExpensesReport, ProjectInfo,
    ProjectPeriodMode, ProjectReportScope, generate_project_expenses, resolve_scope,
};

// Story 19-6b — rapport Rendement par projet
pub use csv::render_project_return_csv;
pub use pdf::{ProjectReturnPdfLabels, render_project_return_pdf};
pub use project_report::{
    ProjectReturnReport, ProjectReturnSection, ProjectReturnTotals, generate_project_return,
};

// Story 83-2a — le formulaire de décompte de la TVA : PDF (au format du
// formulaire de l'AFC, dans la langue de la comptabilité) et CSV (les lignes
// comptées, chiffre par chiffre) ; la ligne unique d'un chiffre d'acquisition.
pub use csv::render_vat_form_csv;
pub use pdf::{
    CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE, LigneFusionnee, VatFormPdfEntete,
    VatFormPdfLabels, acquisition_fusionnee, est_cp1252, format_swiss_amount,
    ligne_fusionnee_en_decimal, lignes_non_comptees, render_vat_form_pdf,
};
