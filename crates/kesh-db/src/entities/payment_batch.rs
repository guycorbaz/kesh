//! Entités `PaymentBatch` et `PaymentBatchItem` (Story 12.3 — #191).
//!
//! Un lot de paiement regroupe N factures fournisseurs réglées par virement
//! (pain.001). Flux deux temps : `generated` (fichier produit, rien posté) →
//! `confirmed` (écritures de règlement postées) ; `cancelled` avant confirmation.
//! L'appartenance à un lot `generated` verrouille la facture (DC1, non-breaking —
//! pas de statut ajouté à `supplier_invoices`).
//!
//! Story 89-1 (#1873, #1913) — le fichier téléchargé se fige au premier
//! téléchargement ; une ligne **retient** sa facture tant qu'un administrateur
//! ne l'a pas libérée (`released_at`). Le fichier gardé (`pain001_xml`) n'est
//! **pas** dans cette entité : seule la fonction de téléchargement le lit et
//! l'écrit (`repositories::payment_batches::download_pain001`).

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Lot de paiement persisté (entête).
///
/// ⛔ **Sans le fichier gardé** (Story 89-1, M-1) : `pain001_xml` n'est ni un
/// champ de cette entité, ni une colonne de `BATCH_COLS`. Un lot de 500
/// factures pèse environ 0,5 Mo de XML ; les listes, la fiche, la
/// confirmation, l'annulation et l'export de souveraineté ne le chargent pas.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PaymentBatch {
    pub id: i64,
    pub company_id: i64,
    pub bank_account_id: i64,
    /// 'generated' | 'confirmed' | 'cancelled'.
    pub status: String,
    pub requested_execution_date: NaiveDate,
    pub total_amount: Decimal,
    pub msg_id: String,
    pub payment_info_id: String,
    pub confirmed_at: Option<NaiveDateTime>,
    /// Story 89-1 — date du premier téléchargement du fichier, jamais écrasée.
    pub pain001_first_downloaded_at: Option<NaiveDateTime>,
    /// Story 89-1 — vrai pour un lot créé par un binaire qui trace ses
    /// téléchargements et non restauré depuis ; faux = état « inconnu »,
    /// traité comme téléchargé.
    pub pain001_download_tracked: bool,
    /// Story 89-1 — motif d'une annulation par un administrateur
    /// (`payments_rejected` | `debit_on_statement`), `None` sinon.
    pub cancel_declaration: Option<String>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Ligne d'un lot : une facture fournisseur incluse dans le virement.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PaymentBatchItem {
    pub id: i64,
    pub payment_batch_id: i64,
    pub supplier_invoice_id: i64,
    pub position: i32,
    pub end_to_end_id: String,
    pub amount: Decimal,
    /// Story 89-1 — libération de la ligne par un administrateur : la facture
    /// sort du lot (aucune garde ne la voit plus), la confirmation ne la règle
    /// pas.
    pub released_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
}

/// Données de création d'un lot (le repo valide chaque facture, pattern batch).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPaymentBatch {
    pub company_id: i64,
    pub bank_account_id: i64,
    pub requested_execution_date: NaiveDate,
    pub supplier_invoice_ids: Vec<i64>,
}
