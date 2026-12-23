//! Entités `SupplierInvoice` et `SupplierInvoiceLine` (Story 12.2 — #191).
//!
//! Une facture fournisseur (créancier) est ENREGISTRÉE (écriture d'achat
//! D charge / D impôt préalable 1171 / C créanciers 2000, single-step) puis
//! RÉGLÉE via un choix binaire (virement→compte bancaire source / compte
//! interne→compte libre du plan comptable). Entité DÉDIÉE, distincte des
//! factures de vente (`invoices`).
//!
//! `total_amount` est le TTC (Σ HT + Σ TVA) = la ligne C 2000 de l'écriture
//! d'achat → le règlement débite exactement ce montant et solde 2000 à 0.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Facture fournisseur persistée (entête).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInvoice {
    pub id: i64,
    pub company_id: i64,
    pub contact_id: i64,
    /// Numéro de la facture chez le fournisseur (texte libre, optionnel).
    pub supplier_invoice_number: Option<String>,
    /// Numéro interne attribué par Kesh à la validation (Story 33-1a, #926), pour
    /// classer et retrouver le papier : `None` pour un brouillon jamais validé,
    /// conservé par une facture repassée en brouillon. Unique par société.
    pub internal_number: Option<String>,
    /// 'draft' (brouillon, sans écriture — Story v017-4a) | 'open' (validée,
    /// à payer ; l'écran dit « Validée ») | 'paid' (réglée) | 'cancelled'
    /// (annulée).
    pub status: String,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    /// TTC (Σ HT + Σ TVA), montant dû au créancier.
    pub total_amount: Decimal,
    // Coordonnées de paiement (données de la facture, orthogonales au mode).
    pub creditor_iban: Option<String>,
    pub creditor_qr_iban: Option<String>,
    pub payment_reference: Option<String>,
    pub expected_payment_amount: Option<Decimal>,
    /// Projet analytique (Epic 19, Story 19-3) — document-level.
    pub project_id: Option<i64>,
    /// Écriture d'achat : `None` pour un brouillon, posée à la validation,
    /// retirée à la dévalidation (Story v017-4a, #849). La contrainte
    /// `chk_supplier_invoices_entry_iff_not_draft` tient « présente si et
    /// seulement si la facture n'est pas un brouillon » : un lecteur qui la
    /// trouve absente sur une facture validée rend `DbError::Invariant`.
    pub purchase_journal_entry_id: Option<i64>,
    // Règlement (renseigné au paiement uniquement).
    pub settlement_type: Option<String>,
    pub settlement_bank_account_id: Option<i64>,
    pub settlement_account_id: Option<i64>,
    pub settlement_journal_entry_id: Option<i64>,
    /// La ligne de **dette** qui porte ce règlement dans une écriture qui en
    /// règle plusieurs (règlement groupé, Story 43-1a/43-1b, #823) ; `None` pour
    /// un règlement unitaire. Jamais renseignée sans
    /// `settlement_journal_entry_id` (`chk_supplier_invoices_settlement_line`) :
    /// tout geste qui vide l'une vide l'autre ([`crate::repositories::supplier_invoices::CLEAR_SETTLEMENT_SQL`]).
    pub settlement_journal_entry_line_id: Option<i64>,
    pub paid_at: Option<NaiveDateTime>,
    /// Convention de saisie des prix de la pièce (Story 85-2) : `true` = taxe
    /// comprise. Modifiable sur le brouillon (85-7a) ; `false` par défaut.
    #[serde(default)]
    pub prices_include_vat: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Ligne de facture fournisseur persistée.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInvoiceLine {
    pub id: i64,
    pub supplier_invoice_id: i64,
    pub position: i32,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// HT de la ligne (= quantity × unit_price).
    pub line_total: Decimal,
    /// Compte de charge (6xxx) de la ligne.
    pub expense_account_id: i64,
    /// Code TVA de la ligne (Story 85-2) ; `None` sur les lignes d'avant.
    pub vat_code_id: Option<i64>,
    /// TVA facturée saisie, positive (Story 85-2) ; `None` = non saisie.
    pub vat_amount: Option<Decimal>,
    /// Base déclarée d'une ligne de TVA seule (TVA d'importation, Story 85-2,
    /// C-2-4) ; `None` sur toute autre ligne.
    pub declared_base_amount: Option<Decimal>,
    pub created_at: NaiveDateTime,
}

/// Données de création d'une facture fournisseur (chemin A : saisie manuelle).
/// Le caller fournit les lignes (≠ avoir qui snapshot la facture d'origine).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSupplierInvoice {
    pub company_id: i64,
    pub contact_id: i64,
    pub supplier_invoice_number: Option<String>,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub creditor_iban: Option<String>,
    pub creditor_qr_iban: Option<String>,
    pub payment_reference: Option<String>,
    pub expected_payment_amount: Option<Decimal>,
    /// Projet analytique (Epic 19, Story 19-3) — document-level, propagé sur les lignes
    /// de l'écriture d'achat. `None` = pas de projet.
    pub project_id: Option<i64>,
    /// Convention de saisie des prix (Story 85-2) : écrite par l'`INSERT` et
    /// par l'`UPDATE` du brouillon (C-2-6) ; `false` tant que 85-7a ne
    /// l'expose pas.
    #[serde(default)]
    pub prices_include_vat: bool,
    pub lines: Vec<NewSupplierInvoiceLine>,
}

/// Ligne fournie à la création. `line_total` = `quantity × unit_price` (HT),
/// calculé côté repository.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSupplierInvoiceLine {
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    pub expense_account_id: i64,
    /// Code TVA (Story 85-2), `None` par défaut. Aucune règle au dépôt (85-7a).
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// TVA facturée saisie (Story 85-2), `None` par défaut.
    #[serde(default)]
    pub vat_amount: Option<Decimal>,
    /// Base déclarée d'une ligne de TVA seule (Story 85-2), `None` par défaut.
    #[serde(default)]
    pub declared_base_amount: Option<Decimal>,
}

/// Choix binaire de règlement (action « Payer »). PAS de table de modes.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum SettlementChoice {
    /// Virement : contrepartie = `bank_account.journal_account_id` du compte source.
    BankTransfer { bank_account_id: i64 },
    /// Compte interne : contrepartie = compte libre du plan comptable.
    InternalAccount { account_id: i64 },
}
