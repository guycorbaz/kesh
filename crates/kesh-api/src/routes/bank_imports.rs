//! Routes Story 8-1b — Import bancaire CAMT.053.
//!
//! - `POST /api/v1/bank-imports/preview` (Comptable+) — parse + validate,
//!   pas de persistance, retourne preview avec warnings.
//! - `POST /api/v1/bank-imports` (Comptable+) — parse + validate +
//!   persist atomique (entête + transactions + audit log dans une seule
//!   `Transaction`).
//! - `GET /api/v1/bank-imports` (tout rôle authentifié) — liste paginée
//!   multi-tenant (KF-002).
//! - `GET /api/v1/bank-imports/{id}` (tout rôle) — détail import +
//!   transactions filles.
//! - `DELETE /api/v1/bank-imports/{id}` (Comptable+, Story 27-1, #632) —
//!   supprime un import **et toutes ses transactions** tant qu'aucune n'est
//!   rapprochée (`409 BANK_IMPORT_HAS_RECONCILED_TRANSACTIONS` sinon), trace
//!   `bank_import.deleted` dans la même transaction, rejouée sur
//!   interblocage. Refusée à **toute** clé d'API
//!   (`403 API_KEY_OPERATION_FORBIDDEN`) : réservée à l'interface web.
//!
//! **Multi-tenant scoping** : tous les handlers utilisent
//! `current_user.company_id` du JWT. Le `bankAccountId` du formulaire
//! est validé via `bank_accounts::find_by_id_for_company` avant tout
//! traitement (Pass 1 H5 / T6.3 — anti-IDOR).
//!
//! **Multipart** : `axum::extract::Multipart` (feature `multipart`).
//! Le `DefaultBodyLimit` est appliqué au sub-router au moment du mount
//! dans `lib.rs::build_router` (T6.10).

use axum::extract::{Multipart, Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use kesh_core::bank_imports::{
    self as core_bank_imports, BankImportDraft, BankTransactionDraft, DuplicateKey, DuplicateLine,
    DuplicateLines, GroupLabel, LegacyLine, LineTexts, PreviousReading, SourceFormatTag,
    UncertainLegacyLine, dedup_key_from_draft, dedup_key_scalar, detect_already_imported_lines,
};
use kesh_db::entities::{
    BankImport, BankImportSourceFormat, NewAuditLogEntry, NewBankImport, NewBankTransaction,
};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{audit_log, bank_accounts, bank_imports, bank_transactions};
use kesh_import::camt053::Groupe;
use kesh_import::{
    CamtError, CsvError, CsvLineError, ImportedStatement, ParseCsvOutcome, parse_camt053,
    parse_csv_collect,
};
use kesh_reconciliation::{ReconciliationError, with_account_lock};

use crate::AppState;
use crate::document_storage::nettoyer_le_nom;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::routes::bank_statements_manual::MANUAL_STATEMENT_LOCK_TIMEOUT_SECS;

/// Traduit l'erreur de `bank_imports::create_with_transactions` aux **deux**
/// appels de la route (CAMT et CSV) — Story 28-4a (#642, AC6-bis, T-a47).
///
/// `DbError::NotFound` → `AppError::BankAccountNotFound` (`404
/// BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`, celui du pré-vol R7) : au dépôt, il ne
/// naît que de la garde `ensure_open_unarchived_in_tx` sur un compte absent,
/// d'une autre société ou archivé, ou de sa revérification verrouillante
/// `recheck_open_unarchived_locked_in_tx` sur un compte archivé entre-temps
/// (Story 29-4a, #651 ; la relecture d'entête, autre source, est
/// inatteignable). Toute autre
/// erreur suit `From` — donc `DbError::BankAccountClosed` → `409
/// BANK_ACCOUNT_CLOSED`. Sans cet appariement, un archivé deviendrait le `404
/// NOT_FOUND` générique.
/// Story 38-11b (AC-3) — refuse le compte d'un prestataire (PayPal) aux
/// chemins d'un relevé bancaire générique — aperçu et création d'un import
/// CAMT ou CSV, aperçu et création d'un relevé saisi à la main : `409
/// BANK_ACCOUNT_IS_PROVIDER`. Son relevé passe par sa route ; jugé sur la
/// ligne que le pré-vol lit déjà (pool), après « archivé » et « clos ».
/// Story 74-1 (#1468, D3, D7) : aussi au pré-vol de `GET
/// /reconciliation/proposals`, `POST /reconciliation/manual` et `POST
/// /reconciliation/split` (`routes/reconciliation.rs`).
pub(crate) fn refuse_provider_account(
    account: &kesh_db::entities::BankAccount,
) -> Result<(), AppError> {
    if account.provider_settings.is_provider() {
        return Err(AppError::Database(DbError::BankAccountIsProvider {
            bank_account_id: account.id,
        }));
    }
    Ok(())
}

pub(crate) fn import_create_error(e: DbError) -> AppError {
    match e {
        DbError::NotFound => AppError::BankAccountNotFound,
        e => e.into(),
    }
}

/// Appelle `bank_imports::create_with_transactions` aux **deux** appels de la
/// route (CAMT et CSV) et, sur erreur, **annule explicitement** la transaction
/// avant de rendre [`import_create_error`] — Story 29-4a, revue de code P1
/// (E-3 = B-6, #651). Le refus de la revérification verrouillante arrive
/// **après** l'`INSERT` d'entête : la transaction tient une ligne écrite, le
/// partagé du compte, ceux de `users` et de `companies` ; un abandon implicite
/// ne les rendrait qu'au retour de la connexion au pool — autant d'attente en
/// plus pour un demandeur d'exclusif en file (clôture, réouverture, `PATCH`,
/// route de gestion). Rend la transaction et l'entête sur succès.
/// #1476 — puis relit le compte sous le verrou que l'`INSERT` d'entête tient
/// déjà : devenu compte de prestataire depuis le pré-vol, il rend `409
/// BANK_ACCOUNT_IS_PROVIDER`, tout est défait. Ici et non au dépôt, que les
/// imports des prestataires appellent aussi.
/// Story v016-2a (#816) : `pub(crate)`, appelée aussi par la saisie d'un relevé
/// (`routes/bank_statements_manual.rs`) — même garde, même annulation.
pub(crate) async fn create_import_or_roll_back<'c>(
    mut tx: sqlx::Transaction<'c, sqlx::MySql>,
    new_import: NewBankImport,
    new_txs: Vec<NewBankTransaction>,
) -> Result<(sqlx::Transaction<'c, sqlx::MySql>, BankImport), AppError> {
    let (company_id, bank_account_id) = (new_import.company_id, new_import.bank_account_id);
    let created = async {
        let (header, _txs) =
            bank_imports::create_with_transactions(&mut tx, new_import, new_txs).await?;
        bank_accounts::recheck_not_provider_locked_in_tx(&mut tx, company_id, bank_account_id)
            .await?;
        Ok::<_, DbError>(header)
    }
    .await;
    match created {
        Ok(header) => Ok((tx, header)),
        Err(e) => {
            let _ = tx.rollback().await;
            Err(import_create_error(e))
        }
    }
}

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BankImportPreviewResponse {
    /// Hash SHA-256 hex du fichier uploadé (passé tel quel au confirm).
    pub file_hash: String,
    /// Filename original (pour ré-affichage UX, pas pour persistance).
    pub filename: String,
    pub source_format: String,
    /// Statement sélectionné (matché par IBAN du `bankAccountId`).
    pub selected_statement: PreviewStatement,
    /// Statements ignorés (autres IBAN dans le fichier multi-stmt).
    /// AC #3b — F1 validate Pass 1. Conservé top-level pour
    /// backward-compat 8-1b (test `post_preview_returns_ignored_statements_for_multi_stmt_file`).
    pub ignored_statements: Vec<IgnoredStatement>,
    /// Story 8-3 — warnings non-bloquants structurés. Cf. spec
    /// §preview-warnings-shape : forme JSON stable, champs `null` ou
    /// vides (`[]`) quand absent.
    pub warnings: PreviewWarnings,
    pub transactions: Vec<PreviewTransaction>,
    /// Story 8-3 KF #70 — métadonnées de résolution de profil CSV
    /// (None pour CAMT). Permet à la UI de pré-sélectionner le profil
    /// auto-matché et de basculer vers une sélection explicite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub csv_profile_match: Option<CsvProfileMatch>,
    /// Story 27-3 (#626) — empreinte des entrées de cet aperçu (64 hex), à
    /// renvoyer à la création en champ `previewFingerprint` : la création la
    /// recalcule et refuse (`409 BANK_IMPORT_PREVIEW_STALE`) si le profil, le
    /// compte ou le fichier a changé. Cf. `bank_import_fingerprint`.
    pub preview_fingerprint: String,
}

/// Warnings non-bloquants exposés par `POST /preview` (Story 8-3
/// §preview-warnings-shape). Tous les champs sont optionnels
/// (`Option<...>`) ou vides (`Vec` vide) quand l'analyse ne détecte
/// rien.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PreviewWarnings {
    /// CR-010 #62 / 8-1b — opening + Σ ≠ closing.
    pub balance_mismatch: Option<BalanceMismatchPayload>,
    /// 8-1b — devise ≠ CHF (rejet bloquant final, info en preview).
    pub unsupported_currency: Option<UnsupportedCurrencyPayload>,
    /// 8-2 — encoding détecté ≠ encoding profil (overridable
    /// `confirmEncodingMismatch`).
    pub encoding_mismatch: Option<EncodingMismatchPayload>,
    /// Story 8-3 — fichier déjà importé par le passé (`(company_id,
    /// file_hash)` matching). Overridable via `confirmDuplicateFile`.
    pub duplicate_file: Option<DuplicateFilePayload>,
    /// Story 8-3 — transactions chevauchant un import précédent
    /// (clé composite `(date, amount, ref_normalized, account)`).
    pub duplicate_lines: Vec<DuplicateLineWarning>,
    /// Story 33-2 (#915, C-e332-4) — lignes qui ressemblent à une ligne existante du
    /// même jour et du même montant, sans qu'on puisse dire si c'est la même
    /// ([`UncertainLegacyLine`] dit les cas). **Informatif** : elles s'importent.
    pub uncertain_legacy_lines: Vec<UncertainLineWarning>,
    /// Story 8-3 — lignes CSV invalides (parse partial mode).
    /// Overridable via `confirmPartialImport`.
    pub invalid_lines: Option<InvalidLinesPayload>,
    /// #2372 — opérations annulées, refusées ou en attente, que l'import
    /// écarte ; omis s'il n'y en a pas. Informatif : aucun choix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_aside_rows: Option<SetAsideRowsPayload>,
    /// Warnings informationnels CSV (`bank_csv_multiple_profile_matches`,
    /// `bank_csv_profile_auto_matched`, etc.) — non-bloquants, mappés
    /// vers i18n côté frontend.
    ///
    /// **L-5 (Pass 2 review)** — couplage backend ↔ frontend i18n :
    /// chaque code remonté ici (snake_case Rust) doit avoir une clé
    /// i18n correspondante en kebab-case avec le préfixe
    /// `bank-import-info-{kebab(code)}` dans les 4 locales. Ex.
    /// `bank_csv_profile_auto_matched` → `bank-import-info-bank-csv-profile-auto-matched`.
    /// Le frontend (`BankImportUpload.svelte`) effectue la conversion
    /// snake→kebab via `info.replace(/_/g, '-')`. Tout nouveau code
    /// ajouté ici **DOIT** être propagé aux 4 fichiers
    /// `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub informational: Vec<String>,
    /// #2371 — colonnes du CSV qui ressemblent à des frais, portent au moins un
    /// montant non nul et que le profil ne lit pas. Avertit, ne bloque pas ;
    /// omis s'il n'y en a pas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unread_fee_columns: Vec<kesh_import::UnreadColumn>,
    /// #2371 — tous les frais non nuls du CSV sont négatifs, et il y en a au moins
    /// deux : ils entreraient sur le compte. Avertit, ne bloque pas ; omis sinon.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub all_fees_negative: bool,
    /// #2372 — colonnes du CSV qui ressemblent à un état, disent au moins une
    /// opération annulée, refusée ou en attente et que le profil ne lit pas.
    /// Avertit, ne bloque pas ; omis s'il n'y en a pas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unread_state_columns: Vec<kesh_import::UnreadColumn>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceMismatchPayload {
    pub opening: String,
    pub closing: String,
    pub sum: String,
    pub diff: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsupportedCurrencyPayload {
    pub currency: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodingMismatchPayload {
    pub profile: String,
    pub detected: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateFilePayload {
    pub existing_import_id: i64,
    pub existing_filename: String,
    /// L5 (Pass 1 review) — sérialisé en RFC3339 UTC (`...Z`) plutôt
    /// que `NaiveDateTime` sans timezone, pour matcher la spec
    /// §preview-warnings-shape qui montre `"2026-04-12T10:30:00Z"`.
    /// La DB stocke des timestamps naïfs en convention UTC ; la
    /// conversion `naive_utc.and_utc()` est sémantiquement sûre.
    pub existing_imported_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateLineWarning {
    pub new_index: usize,
    pub existing_transaction_id: i64,
    /// L'import où se trouve la ligne existante.
    pub existing_import_id: i64,
    pub key: String,
    /// L'opération est en base avec un autre montant ou un autre découpage, lue par
    /// une version antérieure ; omis pour un doublon ordinaire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_reading: Option<PreviousReading>,
}

/// Une [`UncertainLegacyLine`], et l'import où se trouve la ligne existante.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UncertainLineWarning {
    pub new_index: usize,
    pub existing_transaction_id: i64,
    pub existing_import_id: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvalidLinesPayload {
    pub lines: Vec<crate::errors::CsvLineErrorPayload>,
    pub total_errors: usize,
    pub truncated: bool,
}

/// #2372 — cent lignes au plus ; `total` compte toutes les opérations. Un groupe d'un
/// CAMT.053 compte pour une, même s'il a plusieurs lignes dans `rows`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetAsideRowsPayload {
    pub rows: Vec<SetAsideRowPayload>,
    pub total: usize,
    pub truncated: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetAsideRowPayload {
    pub line: usize,
    pub state: String,
    /// Texte du fichier.
    pub date: Option<String>,
    /// La même date, si elle se lit au format du profil.
    pub booking_date: Option<chrono::NaiveDate>,
    pub amount: Option<Decimal>,
    pub details: String,
    /// L'import qui semble avoir déjà enregistré cette opération (même date, même
    /// montant, même référence, non rejetée au rapprochement) ; omis sinon. Kesh avertit : il ne retire rien.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_import_id: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CsvProfileMatch {
    pub profile_id: i64,
    pub profile_name: String,
    /// `true` si le profil a été matché via le filename pattern
    /// (auto-match), `false` si l'utilisateur a explicitement passé
    /// `bankProfileId` dans le multipart.
    pub auto_matched: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewStatement {
    pub statement_id: Option<String>,
    /// IBAN du relevé (CAMT) ou du compte choisi (CSV). Story 34-11a1 (#972) —
    /// `null` pour l'aperçu CSV d'un compte sans IBAN ; toujours présent en CAMT.
    pub account_iban: Option<String>,
    pub currency: String,
    pub period_from: chrono::NaiveDate,
    pub period_to: chrono::NaiveDate,
    pub opening_balance: Option<Decimal>,
    pub closing_balance: Option<Decimal>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredStatement {
    pub statement_id: Option<String>,
    pub account_iban: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewTransaction {
    pub booking_date: chrono::NaiveDate,
    pub value_date: Option<chrono::NaiveDate>,
    pub amount: Decimal,
    pub currency: String,
    pub reference: Option<String>,
    pub details: String,
    pub counterparty_iban: Option<String>,
    pub counterparty_name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BankImportResponse {
    pub id: i64,
    pub bank_account_id: i64,
    pub filename: String,
    pub file_hash: String,
    pub source_format: String,
    pub statement_id: Option<String>,
    pub period_from: chrono::NaiveDate,
    pub period_to: chrono::NaiveDate,
    pub opening_balance: Option<Decimal>,
    pub closing_balance: Option<Decimal>,
    pub transaction_count: i32,
    pub imported_at: chrono::NaiveDateTime,
    /// #2372 — opérations écartées pour leur état. Dans la réponse à la création
    /// d'un import qui en écarte, omis partout ailleurs : non enregistré,
    /// sauf à la trace d'audit (`rows_set_aside`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_aside_count: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BankImportDetailResponse {
    #[serde(flatten)]
    pub import: BankImportResponse,
    pub transactions: Vec<TransactionResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionResponse {
    pub id: i64,
    pub booking_date: chrono::NaiveDate,
    pub value_date: Option<chrono::NaiveDate>,
    pub amount: Decimal,
    pub currency: String,
    pub reference: Option<String>,
    pub details: String,
    pub end_to_end_id: Option<String>,
    pub transaction_id: Option<String>,
    pub counterparty_iban: Option<String>,
    pub counterparty_name: Option<String>,
    pub status: String,
    /// L'écriture liée par le rapprochement, `None` si la transaction n'est
    /// pas rapprochée (Story 25-3-b) — une lecture de colonne, sans calcul :
    /// ce qui empêche d'annuler se lit au clic, pour UNE transaction
    /// (`GET /reconciliation/transactions/{id}`).
    pub matched_entry_id: Option<i64>,
    /// La date du rejet de la proposition (`auto_match_rejected_at`), `None`
    /// si la transaction n'est pas rejetée (Story 28-5a, #526) — sérialisée
    /// `autoMatchRejectedAt`, ISO 8601 UTC. `.and_utc()` comme `reject_batch`
    /// et l'audit de `…/unreject`, qui en porte la même chaîne.
    pub auto_match_rejected_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<kesh_db::entities::bank_transaction::BankTransaction> for TransactionResponse {
    fn from(t: kesh_db::entities::bank_transaction::BankTransaction) -> Self {
        Self {
            id: t.id,
            booking_date: t.booking_date,
            value_date: t.value_date,
            amount: t.amount,
            currency: t.currency,
            reference: t.reference,
            details: t.details,
            end_to_end_id: t.end_to_end_id,
            transaction_id: t.transaction_id,
            counterparty_iban: t.counterparty_iban,
            counterparty_name: t.counterparty_name,
            status: t.status.as_str().to_string(),
            matched_entry_id: t.matched_entry_id,
            auto_match_rejected_at: t.auto_match_rejected_at.map(|d| d.and_utc()),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListBankImportsQuery {
    #[serde(default)]
    pub bank_account_id: Option<i64>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

// ---------------------------------------------------------------------------
// Multipart parsing helper
// ---------------------------------------------------------------------------

struct MultipartFields {
    /// Bytes du fichier uploadé. Conservé en `Bytes` (zero-copy depuis
    /// axum) au lieu de `Vec<u8>` (review code Pass 1 H1) pour éviter
    /// le doublement RSS sur upload (10 MiB → 20 MiB).
    file_bytes: axum::body::Bytes,
    filename: String,
    content_type: Option<String>,
    bank_account_id: i64,
    confirm_balance_mismatch: bool,
    /// Story 8-2 — bankProfileId explicite (CSV uniquement).
    bank_profile_id: Option<i64>,
    /// Story 8-2 — Pass 1 H5 + Pass 2 H'3 confirmation explicite.
    /// Wired dans `create_csv` (Pass 1 review G2 H7) : si `parse_csv`
    /// retourne `EncodingMismatch` ET ce flag est `true`, on retry avec
    /// l'encoding détecté + audit log spécial.
    confirm_encoding_mismatch: bool,
    /// Story 8-3 — autorise l'INSERT d'un nouvel import malgré un
    /// fichier déjà importé (`(company_id, file_hash)` matching).
    confirm_duplicate_file: bool,
    /// Story 8-3 — comportement face aux lignes doublons :
    /// `Skip` (default) ignore les doublons, `Import` les persiste.
    confirm_duplicate_lines: ConfirmDuplicateLines,
    /// Story 8-3 — autorise la persistance des lignes valides d'un
    /// CSV partiellement défaillant (warnings.invalidLines retourné).
    confirm_partial_import: bool,
    /// Story 27-3 (#626) — empreinte de l'aperçu vu par le client (facultative,
    /// validée à la forme par `parse_fingerprint_field`). Ignorée par l'aperçu,
    /// comparée par la création.
    preview_fingerprint: Option<String>,
}

/// Story 8-3 — comportement face aux doublons ligne-par-ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfirmDuplicateLines {
    /// Default (sans flag ou `confirmDuplicateLines=skip`) — les
    /// transactions doublons ne sont pas persistées.
    #[default]
    Skip,
    /// `confirmDuplicateLines=import` — toutes les transactions sont
    /// persistées, doublons inclus (audit log discriminant).
    Import,
}

/// **M-2 (Pass 2 review)** — Parser strict pour les flags `confirm*`
/// multipart. Surfacing immédiate des bugs clients :
///
/// - `"true"` / `"1"` → `true`
/// - `"false"` / `"0"` / `""` → `false` (chaîne vide = absence de
///   valeur côté HTML form, comportement attendu)
/// - tout autre → `Err(Validation(...))`
///
/// Le pattern précédent `matches!(..., "true" | "1")` traitait
/// silencieusement `"yes"`, `"on"`, `"foo"` comme `false`, ce qui
/// pouvait masquer des bugs côté client (typo dans la sérialisation
/// du booléen) ou des tentatives de bypass défensives.
fn parse_strict_bool_multipart(field_name: &str, text: &str) -> Result<bool, AppError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" | "" => Ok(false),
        other => Err(AppError::Validation(format!(
            "{field_name} doit être 'true'/'1' ou 'false'/'0' (reçu '{other}')"
        ))),
    }
}

async fn parse_multipart(mut multipart: Multipart) -> Result<MultipartFields, AppError> {
    let mut file_bytes: Option<axum::body::Bytes> = None;
    let mut filename: Option<String> = None;
    let mut content_type: Option<String> = None;
    let mut bank_account_id: Option<i64> = None;
    let mut confirm_balance_mismatch = false;
    let mut bank_profile_id: Option<i64> = None;
    let mut confirm_encoding_mismatch = false;
    let mut confirm_duplicate_file = false;
    // M2 (Pass 1 review) — _seen guard parity with confirmDuplicateLines:
    // reject duplicate confirm-flag fields in multipart so an attacker
    // cannot flip `true` → `false` by appending a second occurrence.
    let mut confirm_duplicate_file_seen = false;
    let mut confirm_duplicate_lines = ConfirmDuplicateLines::Skip;
    let mut confirm_duplicate_lines_seen = false;
    let mut confirm_partial_import = false;
    // M3 (Pass 1 review) — same as M2 for confirmPartialImport.
    let mut confirm_partial_import_seen = false;
    // L9 (Pass 1 review) — same _seen guard for confirmBalanceMismatch
    // and confirmEncodingMismatch (parity with the rest of the family).
    let mut confirm_balance_mismatch_seen = false;
    let mut confirm_encoding_mismatch_seen = false;
    let mut preview_fingerprint: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(map_multipart_err)? {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "file" => {
                if file_bytes.is_some() {
                    // Review code Pass 1 (multipart hardening) : refuser
                    // les champs dupliqués sur les champs sécurité-sensibles
                    // pour éviter les attaques par duplication.
                    return Err(AppError::Validation(
                        "Champ 'file' dupliqué dans le multipart".into(),
                    ));
                }
                // Story 120-7a (#2284) — sans rien de lisible, le repli plus bas.
                filename = field.file_name().and_then(nettoyer_le_nom);
                content_type = field.content_type().map(|s| s.to_string());
                file_bytes = Some(field.bytes().await.map_err(map_multipart_err)?);
            }
            "bankAccountId" => {
                if bank_account_id.is_some() {
                    return Err(AppError::Validation(
                        "Champ 'bankAccountId' dupliqué dans le multipart".into(),
                    ));
                }
                let text = field.text().await.map_err(map_multipart_err)?;
                let id: i64 = text.trim().parse().map_err(|_| {
                    AppError::Validation(format!("bankAccountId invalide : '{text}'"))
                })?;
                if id <= 0 {
                    // Defense-in-depth (review code Pass 1) : rejeter
                    // 0/négatif au boundary plutôt que de laisser
                    // find_by_id_for_company faire la requête DB inutile.
                    return Err(AppError::Validation(
                        "bankAccountId doit être strictement positif".into(),
                    ));
                }
                bank_account_id = Some(id);
            }
            "confirmBalanceMismatch" => {
                if confirm_balance_mismatch_seen {
                    return Err(AppError::Validation(
                        "Champ 'confirmBalanceMismatch' dupliqué dans le multipart".into(),
                    ));
                }
                confirm_balance_mismatch_seen = true;
                let text = field.text().await.map_err(map_multipart_err)?;
                // M-2 (Pass 2) — strict parser : valeurs invalides → 400.
                confirm_balance_mismatch =
                    parse_strict_bool_multipart("confirmBalanceMismatch", &text)?;
            }
            "bankProfileId" => {
                // Story 8-2 — Pass 2 M'8 duplicate guard.
                if bank_profile_id.is_some() {
                    return Err(AppError::Validation(
                        "Champ 'bankProfileId' dupliqué dans le multipart".into(),
                    ));
                }
                let text = field.text().await.map_err(map_multipart_err)?;
                let id: i64 = text.trim().parse().map_err(|_| {
                    AppError::Validation(format!("bankProfileId invalide : '{text}'"))
                })?;
                if id <= 0 {
                    return Err(AppError::Validation(
                        "bankProfileId doit être strictement positif".into(),
                    ));
                }
                bank_profile_id = Some(id);
            }
            "confirmEncodingMismatch" => {
                if confirm_encoding_mismatch_seen {
                    return Err(AppError::Validation(
                        "Champ 'confirmEncodingMismatch' dupliqué dans le multipart".into(),
                    ));
                }
                confirm_encoding_mismatch_seen = true;
                let text = field.text().await.map_err(map_multipart_err)?;
                confirm_encoding_mismatch =
                    parse_strict_bool_multipart("confirmEncodingMismatch", &text)?;
            }
            "confirmDuplicateFile" => {
                if confirm_duplicate_file_seen {
                    return Err(AppError::Validation(
                        "Champ 'confirmDuplicateFile' dupliqué dans le multipart".into(),
                    ));
                }
                confirm_duplicate_file_seen = true;
                let text = field.text().await.map_err(map_multipart_err)?;
                confirm_duplicate_file =
                    parse_strict_bool_multipart("confirmDuplicateFile", &text)?;
            }
            "confirmDuplicateLines" => {
                if confirm_duplicate_lines_seen {
                    return Err(AppError::Validation(
                        "Champ 'confirmDuplicateLines' dupliqué dans le multipart".into(),
                    ));
                }
                confirm_duplicate_lines_seen = true;
                let text = field.text().await.map_err(map_multipart_err)?;
                confirm_duplicate_lines = match text.trim().to_ascii_lowercase().as_str() {
                    "skip" => ConfirmDuplicateLines::Skip,
                    "import" => ConfirmDuplicateLines::Import,
                    other => {
                        return Err(AppError::Validation(format!(
                            "confirmDuplicateLines invalide : '{other}' (attendu 'skip' ou 'import')"
                        )));
                    }
                };
            }
            "confirmPartialImport" => {
                if confirm_partial_import_seen {
                    return Err(AppError::Validation(
                        "Champ 'confirmPartialImport' dupliqué dans le multipart".into(),
                    ));
                }
                confirm_partial_import_seen = true;
                let text = field.text().await.map_err(map_multipart_err)?;
                confirm_partial_import =
                    parse_strict_bool_multipart("confirmPartialImport", &text)?;
            }
            "previewFingerprint" => {
                // Story 27-3 (#626) — garde de doublon, parité avec la famille.
                if preview_fingerprint.is_some() {
                    return Err(AppError::Validation(
                        "Champ 'previewFingerprint' dupliqué dans le multipart".into(),
                    ));
                }
                let text = field.text().await.map_err(map_multipart_err)?;
                preview_fingerprint =
                    Some(crate::routes::bank_import_fingerprint::parse_fingerprint_field(&text)?);
            }
            _ => {
                // Review code Pass 1 M2 : propager l'erreur sur les
                // champs inconnus aussi — sinon un PAYLOAD_TOO_LARGE
                // déclenché en lisant un champ inconnu serait
                // silencieusement masqué et le caller verrait un
                // confusing "champ 'file' manquant".
                field.bytes().await.map_err(map_multipart_err)?;
            }
        }
    }

    let file_bytes = file_bytes
        .ok_or_else(|| AppError::Validation("Champ 'file' manquant dans le multipart".into()))?;
    let filename = filename.unwrap_or_else(|| "upload.xml".into());
    let bank_account_id = bank_account_id.ok_or_else(|| {
        AppError::Validation("Champ 'bankAccountId' manquant dans le multipart".into())
    })?;

    Ok(MultipartFields {
        file_bytes,
        filename,
        content_type,
        bank_account_id,
        confirm_balance_mismatch,
        bank_profile_id,
        confirm_encoding_mismatch,
        confirm_duplicate_file,
        confirm_duplicate_lines,
        confirm_partial_import,
        preview_fingerprint,
    })
}

// ---------------------------------------------------------------------------
// Story 8-2 — Format detection + CSV pipeline helpers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportFormat {
    Camt053,
    Csv,
}

/// Détecte le format upload (CAMT.053 vs CSV) sur les raw bytes
/// (pas decoded — encoding non encore connu).
///
/// Priorités : extension > MIME > sniff content (cf. spec §csv-detection).
fn detect_import_format(
    filename: &str,
    content_type: Option<&str>,
    raw_first_bytes: &[u8],
) -> Result<ImportFormat, AppError> {
    let lower = filename.to_ascii_lowercase();
    // Priorité 1 — extension
    if lower.ends_with(".xml") {
        return Ok(ImportFormat::Camt053);
    }
    if lower.ends_with(".csv") || lower.ends_with(".txt") {
        return Ok(ImportFormat::Csv);
    }
    // Priorité 2 — MIME
    if let Some(ct) = content_type {
        let ct_lower = ct.to_ascii_lowercase();
        if ct_lower.contains("xml") {
            return Ok(ImportFormat::Camt053);
        }
        if ct_lower.contains("csv") || ct_lower == "text/plain" {
            return Ok(ImportFormat::Csv);
        }
    }
    // Priorité 3 — sniff content sur **raw bytes ASCII-safe**.
    // Pass 1 review G2-BH-4 + G2-EH-9 + G2-AA-3 : un fichier CAMT.053
    // encodé en ISO-8859-1 (cas réel observé) ferait échouer `from_utf8`
    // → `unwrap_or("")` retournerait "" → marqueur XML jamais trouvé.
    // Skip leading whitespace + BOM bytes pour matcher uniquement au
    // début du fichier (un CSV avec `<?xml` dans une cellule au milieu
    // ne déclenche plus le faux positif CAMT).
    let sniff = &raw_first_bytes[..raw_first_bytes.len().min(256)];
    let head_start = sniff
        .iter()
        .position(|&b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0xEF | 0xBB | 0xBF))
        .unwrap_or(sniff.len());
    let head: Vec<u8> = sniff[head_start..]
        .iter()
        .take(50)
        .map(|b| b.to_ascii_lowercase())
        .collect();
    if head.starts_with(b"<?xml") || head.starts_with(b"<document") {
        return Ok(ImportFormat::Camt053);
    }
    // Heuristique CSV : présence de séparateur courant dans la fenêtre.
    if sniff.iter().any(|b| matches!(b, b',' | b';' | b'\t')) {
        return Ok(ImportFormat::Csv);
    }
    Err(AppError::BankImportUnsupportedFormat)
}

/// Convertit une erreur de ligne du parseur en charge utile du fil. Le code
/// sort sous sa graphie canonique `SCREAMING_SNAKE_CASE` (`INVALID_DATE`),
/// celle de serde, par [`kesh_import::CsvLineErrorCode::as_str`] — Story
/// 26-1, AC3-bis (avant : `format!("{:?}").to_uppercase()`, `INVALIDDATE`).
fn csv_line_error_to_payload(e: CsvLineError) -> crate::errors::CsvLineErrorPayload {
    crate::errors::CsvLineErrorPayload {
        line: e.line,
        code: e.code.as_str().to_string(),
        value: e.value,
        message_i18n_key: e.message_i18n_key,
    }
}

/// Contrôle de devise d'un relevé importé, **commun aux chemins CAMT.053 et
/// CSV** (Story 27-2, #624 — le chemin CSV ne l'appelait pas). Rend la
/// devise refusée (`Some`) ou `None` si elle est prise en charge ; toute
/// autre variante de `CoreError` est un bug structurel → `Internal`.
/// L'aperçu en fait un avertissement, l'import un refus `422`.
fn unsupported_currency(stmt: &ImportedStatement) -> Result<Option<String>, AppError> {
    match core_bank_imports::validate_currency_supported_v0_1(stmt) {
        Ok(()) => Ok(None),
        Err(kesh_core::errors::CoreError::BankImportUnsupportedCurrency(currency)) => {
            Ok(Some(currency))
        }
        Err(other) => {
            tracing::warn!("validate_currency unexpected CoreError: {other}");
            Err(AppError::Internal(format!(
                "validate_currency retourne une variante inattendue : {other}"
            )))
        }
    }
}

/// Mappe `CsvError` vers `AppError`.
fn map_csv_error(err: CsvError) -> AppError {
    match err {
        CsvError::EmptyFile { reason } => AppError::BankCsvEmptyFile { reason },
        CsvError::UnsupportedEncoding { detected } => {
            AppError::BankCsvUnsupportedEncoding { detected }
        }
        CsvError::EncodingMismatch { profile, detected } => {
            AppError::BankCsvEncodingMismatch { profile, detected }
        }
        CsvError::DecodingFailed {
            encoding,
            byte_offset,
        } => AppError::BankCsvProfileMisconfigured(format!(
            "Decoding {} failed at byte {}",
            encoding, byte_offset
        )),
        CsvError::MissingHeader => AppError::BankCsvEmptyFile {
            reason: "missing header".into(),
        },
        CsvError::ProfileMisconfigured(reason) => AppError::BankCsvProfileMisconfigured(reason),
        CsvError::PartialFailure {
            errors,
            total_errors,
            truncated,
        } => AppError::BankCsvParsePartialFailure {
            lines: errors.into_iter().map(csv_line_error_to_payload).collect(),
            total_errors,
            truncated,
            reason: None,
        },
        // Story 26-1 (#620, #621) : bras EXPLICITES — le repli `other =>`
        // rendrait un 500 au message masqué.
        CsvError::AmountSignMismatch {
            errors,
            total_errors,
            truncated,
            whole_debit_column,
        } => AppError::BankCsvAmountSignMismatch {
            lines: errors.into_iter().map(csv_line_error_to_payload).collect(),
            total_errors,
            truncated,
            whole_debit_column,
        },
        CsvError::HeaderSkipsData { line } => AppError::BankCsvHeaderSkipsData { line },
        // Story 27-2 (#624) : bras EXPLICITE, même raison.
        CsvError::MixedCurrencies { currencies } => AppError::BankCsvMixedCurrencies { currencies },
        // Pour les variantes non-PartialFailure inline (InvalidDate etc.)
        // — ne devraient pas apparaître au top-level (collectées dans
        // PartialFailure), mais defense-in-depth.
        other => AppError::BankCsvProfileMisconfigured(other.to_string()),
    }
}

/// Résolution du profil CSV (cf. §profile-matching).
///
/// **Pass 1 review G2 H6 — transaction-bound** : signature passe le
/// `pool` séparément (utilisé pour `list_available_profiles` sur le
/// chemin no-match) et un `executor` dédié pour les SELECT critiques
/// (étapes 1 et 2). Le caller `create_csv` passe `&mut **tx` comme
/// executor pour que la résolution + INSERT bank_imports + audit_log
/// vivent dans la même transaction (Pass 2 H'2 + Pass 3 M''4
/// Interprétation A).
///
/// Pass 1 review G2 H8 / G2-AA-6 : `available_profiles` enrichi
/// systématiquement dans tous les chemins d'erreur (vs `Vec::new()`
/// fragile qui dépendait du caller).
///
/// Pass 1 review G2-AA-2 : warning `bank_csv_multiple_profile_matches`
/// retourné via `WarningCollector` mécanisme — multi-match prend le
/// plus récent + push warning (AC #8).
///
/// Returns `(profile, warnings)` — warnings vide si single match
/// ou explicit ID.
///
/// 1. Si `bank_profile_id` explicite → `find_by_id_for_company` (404 si
///    cross-tenant ou inexistant — Pass 1 H8).
/// 2. Sinon → auto-match par `filename_pattern` regex (warning si plusieurs).
/// 3. Sinon → 404 avec `available_profiles` (cap 50, Pass 1 M11).
async fn resolve_csv_profile<'e, E>(
    executor: E,
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_profile_id: Option<i64>,
    filename: &str,
) -> Result<(kesh_db::entities::bank_profile::BankProfile, Vec<String>), AppError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    use kesh_db::repositories::bank_profiles;

    // Branche unique : selon `bank_profile_id`, on appelle UN seul SELECT
    // sur l'executor (pour permettre transaction-bound). Le helper
    // `list_available_profiles` est appelé sur le pool dans le path
    // d'erreur uniquement (pas critique d'être dans la tx).
    if let Some(id) = bank_profile_id {
        match bank_profiles::find_by_id_for_company(executor, company_id, id).await? {
            Some(profile) => return Ok((profile, Vec::new())),
            None => {
                return Err(AppError::BankCsvProfileNotFound {
                    available_profiles: list_available_profiles(pool, company_id).await,
                });
            }
        }
    }

    let matches =
        bank_profiles::find_matching_profiles_for_filename(executor, company_id, filename).await?;
    let count = matches.len();
    match matches.into_iter().next() {
        Some(profile) => {
            let mut warnings = Vec::new();
            if count > 1 {
                // Pass 1 review G2-AA-2 : warning AC #8.
                warnings.push("bank_csv_multiple_profile_matches".to_string());
            }
            Ok((profile, warnings))
        }
        None => Err(AppError::BankCsvProfileNotFound {
            available_profiles: list_available_profiles(pool, company_id).await,
        }),
    }
}

async fn list_available_profiles(
    pool: &sqlx::MySqlPool,
    company_id: i64,
) -> Vec<crate::errors::BankProfileSummary> {
    use kesh_db::repositories::bank_profiles;
    match bank_profiles::list_by_company(pool, company_id, 50, 0).await {
        Ok((profiles, _)) => profiles
            .into_iter()
            .map(|p| crate::errors::BankProfileSummary {
                id: p.id,
                bank_name: p.bank_name,
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn map_multipart_err(e: axum::extract::multipart::MultipartError) -> AppError {
    // axum 0.8 expose `status()` qui retourne `StatusCode::PAYLOAD_TOO_LARGE`
    // pour l'overflow `DefaultBodyLimit`. C'est la signal canonique.
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::BankImportTooLarge;
    }
    let msg = e.to_string();
    if msg.to_ascii_lowercase().contains("too large")
        || msg.to_ascii_lowercase().contains("body limit")
    {
        return AppError::BankImportTooLarge;
    }
    AppError::Validation(format!("Multipart invalide : {msg}"))
}

// ---------------------------------------------------------------------------
// CamtError → AppError mapping (F7 + F6 validate Pass 1)
// ---------------------------------------------------------------------------

fn map_camt_error(err: CamtError) -> AppError {
    match err {
        CamtError::MalformedXml(msg) => AppError::BankImportParseFailed {
            kind: "MALFORMED_XML",
            message: msg,
        },
        CamtError::UnsupportedVersion(uri) => AppError::BankImportParseFailed {
            kind: "UNSUPPORTED_VERSION",
            message: uri,
        },
        CamtError::MissingRequiredField(path) => AppError::BankImportParseFailed {
            kind: "MISSING_FIELD",
            message: path,
        },
        CamtError::InvalidAmount(s) => AppError::BankImportParseFailed {
            kind: "INVALID_AMOUNT",
            message: s,
        },
        CamtError::InvalidDate(s) => AppError::BankImportParseFailed {
            kind: "INVALID_DATE",
            message: s,
        },
        CamtError::TooManyLines(max) => AppError::BankImportTooManyLines { max },
    }
}

fn money_to_string(m: kesh_core::types::Money) -> String {
    format!("{}", m.amount())
}

// ---------------------------------------------------------------------------
// Multi-statement filtering (§multi-stmt)
// ---------------------------------------------------------------------------

/// Normalise un IBAN pour comparaison stricte (espaces retirés, majuscules) :
/// la normalisation unique de `kesh-qrbill` (#1512), réexportée pour
/// `bank_import_fingerprint`.
///
/// Angle mort assumé : la capitalisation est celle d'Unicode, non plus
/// seulement d'ASCII. Un IBAN de relevé CAMT portant un caractère non ASCII
/// que cette capitalisation rend ASCII serait rapproché d'un IBAN ASCII ;
/// aucune banque n'émet un tel IBAN, et l'IBAN du compte est ASCII par
/// construction.
pub(crate) use kesh_qrbill::validation::normalize_iban;

struct StatementSelection {
    selected: ImportedStatement,
    /// Rang du relevé choisi dans le fichier. Story 33-2 : c'est lui qui dit si les
    /// deux lectures parlent du même relevé.
    position: usize,
    ignored: Vec<ImportedStatement>,
}

/// L'IBAN par lequel un relevé CAMT.053 se choisit, ou le refus nommé
/// `422 BANK_IMPORT_CAMT_NEEDS_IBAN` pour un compte sans IBAN — Story 34-11a1
/// (#972, C-e341-18). Fondé sur `iban IS NULL`, jamais sur le type du compte.
///
/// ⚠️ Appelée **après** la détection du format (un CSV sur le même compte est
/// accepté ; la détection flaire déjà les octets) et **avant** le hash,
/// l'empreinte et l'analyse du fichier : l'aperçu ([`preview`]) et la création
/// ([`create`]) la placent juste après l'aiguillage CSV — dans la création, avant
/// le contrôle de l'empreinte (test `compte_sans_iban_le_refus_camt_precede_l_empreinte`).
fn camt_target_iban(bank_account: &kesh_db::entities::BankAccount) -> Result<&str, AppError> {
    bank_account
        .iban
        .as_deref()
        .ok_or(AppError::BankImportCamtNeedsIban {
            bank_account_id: bank_account.id,
        })
}

/// Filtre `Vec<ImportedStatement>` par IBAN du `bank_account` sélectionné
/// (§multi-stmt + AC #3b/3c).
fn select_statement_by_iban(
    statements: Vec<ImportedStatement>,
    target_iban: &str,
) -> Result<StatementSelection, AppError> {
    let target = normalize_iban(target_iban);
    let mut selected: Option<(usize, ImportedStatement)> = None;
    let mut ignored: Vec<ImportedStatement> = Vec::new();
    for (position, stmt) in statements.into_iter().enumerate() {
        if normalize_iban(&stmt.account_iban) == target {
            if selected.is_none() {
                selected = Some((position, stmt));
            } else {
                // Plus d'un statement avec le même IBAN — fusionner ou
                // garder le premier ? Pour v0.1 on garde le premier et
                // ignore les suivants (rare en pratique : un même IBAN
                // multiple statements = sub-périodes consécutives).
                ignored.push(stmt);
            }
        } else {
            ignored.push(stmt);
        }
    }
    match selected {
        Some((position, stmt)) => Ok(StatementSelection {
            selected: stmt,
            position,
            ignored,
        }),
        None => Err(AppError::BankImportNoMatchingStatement {
            found_ibans: ignored.into_iter().map(|s| s.account_iban).collect(),
        }),
    }
}

fn version_to_source_format(stmt: &ImportedStatement) -> Result<BankImportSourceFormat, AppError> {
    match &stmt.source_format {
        kesh_import::SourceFormat::Camt053 { version } if version == "001.04" => {
            Ok(BankImportSourceFormat::Camt053V04)
        }
        kesh_import::SourceFormat::Camt053 { version } if version == "001.08" => {
            Ok(BankImportSourceFormat::Camt053V08)
        }
        kesh_import::SourceFormat::Camt053 { version } => Err(AppError::BankImportParseFailed {
            kind: "UNSUPPORTED_VERSION",
            message: version.clone(),
        }),
        // Story 8-2 T5.0.c — CSV désormais accepté.
        kesh_import::SourceFormat::Csv { .. } => Ok(BankImportSourceFormat::Csv),
    }
}

fn source_format_tag_for_kesh_core(fmt: BankImportSourceFormat) -> SourceFormatTag {
    match fmt {
        BankImportSourceFormat::Camt053V04 => SourceFormatTag::Camt053V04,
        BankImportSourceFormat::Camt053V08 => SourceFormatTag::Camt053V08,
        BankImportSourceFormat::Csv => SourceFormatTag::Csv,
        BankImportSourceFormat::Manual => SourceFormatTag::Manual,
    }
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `POST /api/v1/bank-imports/preview` — parse + validate sans persistance.
///
/// Renvoie le statement matché, les statements ignorés (multi-stmt) et la
/// liste des warnings non-bloquants. Aucune mutation DB. RBAC Comptable+
/// (mounting via `comptable_routes` dans `lib.rs`).
pub async fn preview(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    multipart: Multipart,
) -> Result<Json<BankImportPreviewResponse>, AppError> {
    let fields = parse_multipart(multipart).await?;

    // Validation IDOR du bank_account_id (Pass 1 H5).
    let bank_account = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        fields.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;

    // Story v014-1 (FINDING-4 Pass 3 Opus) — guard archived anti-énumération
    // sur les mutations post-archivage. Empêche d'importer des transactions
    // sur un compte archivé (AC#8 invariant rendu non-récupérable v0.1, L1).
    if bank_account.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, R6) — compte clos : refus précoce, sur la ligne que
    // ce pré-vol lit déjà (pool, autocommit, aucun verrou).
    if bank_account.is_closed() {
        return Err(AppError::BankAccountClosed {
            bank_account_id: bank_account.id,
        });
    }
    // Story 38-11b (AC-3) — le compte d'un prestataire n'importe que par sa
    // route (`POST /api/v1/paypal-imports`).
    refuse_provider_account(&bank_account)?;

    // Story 8-2 — détection format upload.
    let format = detect_import_format(
        &fields.filename,
        fields.content_type.as_deref(),
        &fields.file_bytes,
    )?;
    if format == ImportFormat::Csv {
        return preview_csv(&state, current_user.company_id, &bank_account, &fields).await;
    }
    // Story 34-11a1 (#972) — CAMT sur un compte sans IBAN : refus nommé, après
    // la détection du format (le CSV vient de partir) et avant le hash et l'analyse.
    let target_iban = camt_target_iban(&bank_account)?;

    // Hash + parse CAMT.053.
    let file_hash = compute_sha256_hex(&fields.file_bytes);
    // Story 27-3 (#626) — empreinte des entrées de l'aperçu (aucun profil en CAMT).
    let preview_fingerprint = crate::routes::bank_import_fingerprint::preview_fingerprint(
        current_user.company_id,
        &bank_account,
        &file_hash,
        crate::routes::bank_import_fingerprint::FingerprintFormat::Camt053,
        None,
    );
    let stmts = parse_camt053(&fields.file_bytes).map_err(map_camt_error)?;
    let selection = select_statement_by_iban(stmts, target_iban)?;
    let mut stmt = selection.selected;

    // Warnings non-bloquants — structurés (Story 8-3).
    let mut warnings = PreviewWarnings::default();

    // CR-010 #62 / 8-1b — balance_mismatch.
    match core_bank_imports::validate_balance(&stmt) {
        Ok(()) => {}
        Err(kesh_core::errors::CoreError::BankImportBalanceMismatch {
            opening,
            closing,
            sum,
            diff,
        }) => {
            warnings.balance_mismatch = Some(BalanceMismatchPayload {
                opening: money_to_string(opening),
                closing: money_to_string(closing),
                sum: money_to_string(sum),
                diff: money_to_string(diff),
            });
        }
        Err(other) => {
            tracing::warn!("validate_balance unexpected CoreError: {other}");
            return Err(AppError::Internal(format!(
                "validate_balance retourne une variante inattendue : {other}"
            )));
        }
    }
    if let Some(currency) = unsupported_currency(&stmt)? {
        warnings.unsupported_currency = Some(UnsupportedCurrencyPayload { currency });
    }
    warnings.set_aside_rows = set_aside_payload(
        &state.pool,
        current_user.company_id,
        fields.bank_account_id,
        &stmt,
    )
    .await?;

    // Story 8-3 — détection fichier déjà importé (FR43 partie 1).
    let existing_file =
        bank_imports::find_by_company_and_hash(&state.pool, current_user.company_id, &file_hash)
            .await?;
    if let Some(existing) = &existing_file {
        warnings.duplicate_file = Some(duplicate_file_payload(existing));
    }

    // Story 8-3 — détection ligne-par-ligne (FR43 partie 2).
    // L8 (Pass 1 review) — garde `is_empty()` parité avec preview_csv :
    // si le statement n'a pas de transactions, ne lance pas la requête
    // SQL inutile sur `bank_transactions`.
    if !stmt.transactions.is_empty() {
        // #819 — la clé qu'une ligne déjà importée porte en base, recalculée
        // par la lecture de la 0.17.3 (hors du verrou du compte : l'aperçu
        // n'en prend pas). Story 33-2 (#922, C-e332-21) : si la relecture échoue,
        // l'aperçu suit l'ordre de la création, « déjà importé » d'abord.
        let mut readings = match relire_comme_avant(
            &fields.file_bytes,
            target_iban,
            selection.position,
            &stmt.transactions,
            fields.bank_account_id,
        ) {
            Ok(readings) => readings,
            Err(failure) => {
                return Err(match existing_file {
                    Some(existing) => AppError::BankImportDuplicateFile {
                        existing_import_id: existing.id,
                        existing_filename: existing.filename,
                    },
                    None => failure.into(),
                });
            }
        };
        let account = (current_user.company_id, fields.bank_account_id);
        accept_labels_of_imported_file(&state.pool, account, &file_hash, &mut readings).await?;
        let detected = compute_duplicate_lines_warnings(
            &state.pool,
            current_user.company_id,
            fields.bank_account_id,
            stmt.period_from,
            stmt.period_to,
            &stmt.transactions,
            &readings,
        )
        .await?;
        warnings.duplicate_lines = detected.duplicates;
        warnings.uncertain_legacy_lines = detected.uncertain;
    }

    let source_format = version_to_source_format(&stmt)?;

    let preview_txs: Vec<PreviewTransaction> = std::mem::take(&mut stmt.transactions)
        .into_iter()
        .map(|tx| PreviewTransaction {
            booking_date: tx.booking_date,
            value_date: tx.value_date,
            amount: tx.amount,
            currency: tx.currency,
            reference: tx.reference,
            details: tx.details,
            counterparty_iban: tx.counterparty_iban,
            counterparty_name: tx.counterparty_name,
        })
        .collect();

    let ignored: Vec<IgnoredStatement> = selection
        .ignored
        .into_iter()
        .map(|s| IgnoredStatement {
            statement_id: s.statement_id,
            account_iban: s.account_iban,
        })
        .collect();

    Ok(Json(BankImportPreviewResponse {
        file_hash,
        filename: fields.filename,
        source_format: source_format.as_str().to_string(),
        selected_statement: PreviewStatement {
            statement_id: stmt.statement_id.clone(),
            account_iban: Some(stmt.account_iban.clone()),
            currency: stmt.currency.clone(),
            period_from: stmt.period_from,
            period_to: stmt.period_to,
            opening_balance: stmt.opening_balance,
            closing_balance: stmt.closing_balance,
        },
        ignored_statements: ignored,
        warnings,
        transactions: preview_txs,
        csv_profile_match: None,
        preview_fingerprint,
    }))
}

/// `POST /api/v1/bank-imports` — persistance atomique + audit log.
///
/// Sans `confirmBalanceMismatch=true` : balance mismatch → 422.
/// Avec : audit log `bank_import.created_with_balance_mismatch` (CR-010).
pub async fn create(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    multipart: Multipart,
) -> Result<(StatusCode, Json<BankImportResponse>), AppError> {
    let fields = parse_multipart(multipart).await?;

    let bank_account = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        fields.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;

    // Story v014-1 (FINDING-4 Pass 3 Opus) — guard archived anti-énumération.
    if bank_account.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, R7) — compte clos : refus précoce (pool, autocommit),
    // qui épargne l'analyse du fichier ; la garde du dépôt
    // (`create_with_transactions`, W22) rend le même `409`.
    if bank_account.is_closed() {
        return Err(AppError::BankAccountClosed {
            bank_account_id: bank_account.id,
        });
    }
    // Story 38-11b (AC-3) — même refus qu'à l'aperçu.
    refuse_provider_account(&bank_account)?;

    // Story 8-2 — détection format upload + dispatch CSV.
    let format = detect_import_format(
        &fields.filename,
        fields.content_type.as_deref(),
        &fields.file_bytes,
    )?;
    if format == ImportFormat::Csv {
        return create_csv(&state, &current_user, &bank_account, &fields).await;
    }
    // Story 34-11a1 (#972) — CAMT sur un compte sans IBAN : refus nommé, avant
    // le hash, l'empreinte, le verrou et l'analyse du fichier (rien n'est écrit).
    camt_target_iban(&bank_account)?;

    let file_hash = compute_sha256_hex(&fields.file_bytes);

    // Story 27-3 (#626) — empreinte d'aperçu : comparée AVANT la transaction
    // (aucun profil en jeu). Précède donc le 422 BANK_IMPORT_DUPLICATE_FILE,
    // détecté dans la transaction — asymétrie assumée avec le CSV (C-27-3-24).
    crate::routes::bank_import_fingerprint::check_preview_fingerprint(
        fields.preview_fingerprint.as_deref(),
        &crate::routes::bank_import_fingerprint::preview_fingerprint(
            current_user.company_id,
            &bank_account,
            &file_hash,
            crate::routes::bank_import_fingerprint::FingerprintFormat::Camt053,
            None,
        ),
    )?;

    // v0172-correctifs (#840) — la suite (contrôle « fichier déjà importé »,
    // analyse, fenêtre de doublons, `INSERT`, trace, commit) passe sous le
    // verrou nommé du compte, comme la saisie manuelle : deux envois
    // simultanés du même fichier ne se voient plus l'un l'autre absents.
    let (pool, user, form, account) = (&state.pool, &current_user, &fields, &bank_account);
    let mut set_aside = 0;
    let count = &mut set_aside;
    let (status, Json(mut created)) = create_under_account_lock(
        &state.pool,
        current_user.company_id,
        bank_account.id,
        "import CAMT",
        async move || create_camt_under_lock(pool, user, form, account, file_hash, count).await,
    )
    .await?;
    // Le compte rendu dit combien d'écritures n'étaient pas comptabilisées.
    created.set_aside_count = (set_aside > 0).then_some(set_aside);
    Ok((status, Json(created)))
}

/// L'import CAMT proprement dit, **sous le verrou du compte** (#840) : sa
/// propre transaction, conclue (commit ou annulation) avant que
/// [`create_under_account_lock`] rende le verrou. L'ordre des refus est celui
/// d'avant la 0.17.2 ; seule l'empreinte d'aperçu est vérifiée avant le
/// verrou, par [`create`].
async fn create_camt_under_lock(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    fields: &MultipartFields,
    bank_account: &kesh_db::entities::BankAccount,
    file_hash: String,
    set_aside: &mut usize,
) -> Result<BankImport, AppError> {
    // Story 8-3 — ouvre la transaction AVANT le check applicatif
    // duplicate file pour que le check + INSERT vivent dans la même tx
    // (le UNIQUE a été retiré par migration, donc le check est notre
    // seule barrière). La course « L11 race acceptée » (deux lecteurs sous
    // REPEATABLE READ) est fermée depuis la 0.17.2 par le verrou du compte,
    // pris par l'appelant (#840).
    //
    // M1 (Pass 1 review) — `find_by_company_and_hash` ET
    // `find_in_dedup_window` sont exécutés via `&mut *tx`
    // (« le check applicatif est dans la transaction »).
    //
    // M-4 (Pass 2 review) — sur tout return Err(...) avant `tx.commit()`,
    // sqlx::Transaction::drop déclenche un ROLLBACK asynchrone
    // (cf. sqlx-mysql::Transaction::drop_inner) ; la connexion est
    // rendue au pool une fois le rollback terminé. Aucun leak en
    // pratique, mais l'utilisateur doit savoir que la fenêtre entre
    // `Err(...)` et la fin du rollback async occupe une connexion.
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;

    let mut modifiers: Vec<&'static str> = Vec::new();
    let mut details_extra = serde_json::Map::new();

    if let Some(existing) =
        bank_imports::find_by_company_and_hash(&mut *tx, current_user.company_id, &file_hash)
            .await?
    {
        if !fields.confirm_duplicate_file {
            return Err(AppError::BankImportDuplicateFile {
                existing_import_id: existing.id,
                existing_filename: existing.filename,
            });
        }
        modifiers.push("duplicate_file");
    }

    // Story 34-11a1 (#972) — refusé déjà par `create` ; relu ici sans `unwrap`.
    let target_iban = camt_target_iban(bank_account)?;
    let stmts = parse_camt053(&fields.file_bytes).map_err(map_camt_error)?;
    let selection = select_statement_by_iban(stmts, target_iban)?;
    let stmt = selection.selected;

    // Validation devise (always blocking — pas de bypass v0.1).
    if let Some(c) = unsupported_currency(&stmt)? {
        return Err(AppError::BankImportUnsupportedCurrency(c));
    }

    // Validation balance (bloquante sauf confirm explicite).
    match core_bank_imports::validate_balance(&stmt) {
        Ok(()) => {}
        Err(kesh_core::errors::CoreError::BankImportBalanceMismatch {
            opening,
            closing,
            sum,
            diff,
        }) => {
            if !fields.confirm_balance_mismatch {
                return Err(AppError::BankImportBalanceMismatch {
                    opening: money_to_string(opening),
                    closing: money_to_string(closing),
                    sum: money_to_string(sum),
                    diff: money_to_string(diff),
                });
            }
            modifiers.push("balance_mismatch");
        }
        Err(other) => return Err(AppError::Database(other.into_db_error_or_internal())),
    };

    *set_aside = stmt.set_aside.total;
    if *set_aside > 0 {
        details_extra.insert("rows_set_aside".into(), serde_json::json!(*set_aside));
    }

    let source_format = version_to_source_format(&stmt)?;
    let imported_at = chrono::Utc::now().naive_utc();

    // kesh-core conversion (FK injection F8 architecture).
    let (draft, tx_drafts): (BankImportDraft, Vec<BankTransactionDraft>) =
        core_bank_imports::from_imported(
            &stmt,
            fields.bank_account_id,
            current_user.company_id,
            file_hash.clone(),
            fields.filename.clone(),
            imported_at,
            current_user.user_id,
        )
        .map_err(|e| AppError::Database(e.into_db_error_or_internal()))?;

    // Story 8-3 — détection ligne-par-ligne (FR43 partie 2). On charge
    // la fenêtre dans la transaction ouverte (M1, Pass 1 review) et on
    // filtre les drafts selon `confirm_duplicate_lines`.
    let (from, to) = dedup_window(draft.period_from, draft.period_to, &stmt.transactions);
    let existing = bank_transactions::find_in_dedup_window(
        &mut *tx,
        current_user.company_id,
        fields.bank_account_id,
        from,
        to,
    )
    .await?;
    // #819 — alias de la lecture de la 0.17.3, sous le verrou du compte (là où
    // le fichier est lu) : une ligne déjà importée reste reconnue. Story 33-2
    // (#922) : relecture impossible = refus, avant toute écriture, sans
    // confirmation possible ; la transaction s'annule en sortant.
    let mut readings = relire_comme_avant(
        &fields.file_bytes,
        target_iban,
        selection.position,
        &stmt.transactions,
        fields.bank_account_id,
    )?;
    let account = (current_user.company_id, fields.bank_account_id);
    accept_labels_of_imported_file(&mut *tx, account, &file_hash, &mut readings).await?;
    let DetectedLines {
        duplicates: duplicate_lines,
        uncertain,
    } = detect_duplicate_lines_for_imported(
        &stmt.transactions,
        fields.bank_account_id,
        &existing,
        &readings,
    );
    note_uncertain_lines(&uncertain, &mut details_extra);

    // M5 (Pass 1 review) — invariant d'alignement positionnel :
    // `tx_drafts` (sortie `from_imported`) et `stmt.transactions`
    // (entrée `detect_duplicate_lines_for_imported`) doivent indexer
    // les mêmes transactions dans le même ordre, sinon
    // `apply_duplicate_lines_filter` skipperait les mauvaises rangées.
    debug_assert_eq!(
        tx_drafts.len(),
        stmt.transactions.len(),
        "M5 alignement: tx_drafts.len() doit == stmt.transactions.len()"
    );

    let (final_drafts, final_count) =
        apply_duplicate_lines_filter(tx_drafts, &duplicate_lines, fields.confirm_duplicate_lines);
    if !duplicate_lines.is_empty() {
        match fields.confirm_duplicate_lines {
            ConfirmDuplicateLines::Skip => {
                modifiers.push("duplicate_lines_skipped");
                details_extra.insert(
                    "duplicate_lines_skipped".into(),
                    serde_json::json!(duplicate_lines.len()),
                );
            }
            ConfirmDuplicateLines::Import => {
                modifiers.push("duplicate_lines_imported");
                details_extra.insert(
                    "duplicate_lines_imported".into(),
                    serde_json::json!(duplicate_lines.len()),
                );
            }
        }
    }

    // Conversion vers les Inserts kesh-db.
    let new_import = NewBankImport {
        company_id: draft.company_id,
        bank_account_id: draft.bank_account_id,
        filename: draft.filename,
        file_hash: draft.file_hash,
        source_format,
        statement_id: draft.statement_id,
        period_from: draft.period_from,
        period_to: draft.period_to,
        opening_balance: draft.opening_balance.map(|m| m.amount()),
        closing_balance: draft.closing_balance.map(|m| m.amount()),
        transaction_count: final_count,
        imported_by_user_id: draft.imported_by_user_id,
    };
    let new_txs: Vec<NewBankTransaction> = final_drafts
        .into_iter()
        .map(|t| NewBankTransaction {
            company_id: current_user.company_id,
            bank_account_id: fields.bank_account_id,
            booking_date: t.booking_date,
            value_date: t.value_date,
            amount: t.amount.amount(),
            currency: t.currency,
            reference: t.reference,
            details: t.details,
            end_to_end_id: t.end_to_end_id,
            transaction_id: t.transaction_id,
            counterparty_iban: t.counterparty_iban,
            counterparty_name: t.counterparty_name,
            counterparty_email: None,
            provider_type: None,
        })
        .collect();

    let (mut tx, header) = create_import_or_roll_back(tx, new_import, new_txs).await?;

    insert_canonical_audit_log(
        &mut tx,
        ImportAuditAction::Created,
        current_user.user_id,
        current_user.api_key_id,
        header.id,
        &header.filename,
        header.transaction_count,
        source_format_tag_for_kesh_core(source_format).as_db_str(),
        modifiers,
        details_extra,
        None, // CAMT path : pas de profile_id
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;

    Ok(header)
}

/// v0172-correctifs (#840) — exécute `create`, la création d'un relevé dans sa
/// **propre** transaction, sous le verrou nommé du compte bancaire
/// (`with_account_lock`, `GET_LOCK('reconcile:<base>:<société>:<compte>')`,
/// celui des gestes de rapprochement), pris sur une connexion **dédiée** et
/// rendu seulement **après** que `create` a conclu (commit ou annulation).
///
/// Les trois chemins d'écriture d'un relevé — import CAMT, import CSV et saisie
/// manuelle (`bank_statements_manual::create`, v016-2a) — passent par ici : sur
/// un même compte, ils se sérialisent, et leurs contrôles « relevé identique »
/// et « doublons de lignes » lisent une base où le relevé concurrent est soit
/// commité, soit absent pour de bon. Un verrou tenu plus de
/// [`MANUAL_STATEMENT_LOCK_TIMEOUT_SECS`] secondes rend `409
/// RECONCILIATION_ACCOUNT_LOCKED`, sans écriture. Deux connexions du pool par
/// appel (le verrou, puis la transaction de `create`) : limite déclarée
/// (v0172-correctifs, Dev Notes).
///
/// `context` nomme le chemin dans les traces d'erreur.
pub(crate) async fn create_under_account_lock<F>(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_id: i64,
    context: &'static str,
    create: F,
) -> Result<(StatusCode, Json<BankImportResponse>), AppError>
where
    F: AsyncFnOnce() -> Result<BankImport, AppError>,
{
    let mut lock_tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let mut outcome: Option<Result<BankImport, AppError>> = None;
    let slot = &mut outcome;
    let locked = with_account_lock(
        &mut lock_tx,
        company_id,
        bank_account_id,
        MANUAL_STATEMENT_LOCK_TIMEOUT_SECS,
        async move |_held| {
            *slot = Some(create().await);
            Ok(())
        },
    )
    .await;
    drop(lock_tx);

    match (outcome, locked) {
        (Some(created), Ok(())) => {
            let header = created?;
            Ok((StatusCode::CREATED, Json(import_to_response(header))))
        }
        // La création a conclu (commitée ou annulée) ; seul le `RELEASE_LOCK`
        // a échoué. Le verrou est rendu au retour de la connexion au pool
        // (`kesh_db::pool::avec_remise_a_zero_de_session`, #842). Annoncer un
        // échec d'une création commitée serait faux : on rend son issue.
        (Some(created), Err(e)) => {
            tracing::error!(error = ?e, bank_account_id, context, "relevé : libération du verrou du compte en échec");
            let header = created?;
            Ok((StatusCode::CREATED, Json(import_to_response(header))))
        }
        (
            None,
            Err(ReconciliationError::AccountLocked {
                bank_account_id,
                timeout_secs,
            }),
        ) => Err(AppError::ReconciliationAccountLocked {
            bank_account_id,
            timeout_secs,
        }),
        (None, Err(ReconciliationError::Database(e))) => Err(AppError::Database(DbError::Sqlx(e))),
        (None, other) => {
            tracing::error!(?other, context, "relevé : verrou du compte non acquis");
            Err(AppError::Internal(
                "verrou du compte bancaire non acquis".to_string(),
            ))
        }
    }
}

/// `GET /api/v1/bank-imports` — liste paginée multi-tenant (KF-002).
///
/// Review code Pass 1 H5 : `total` retourné via `count_by_company_id`
/// (au lieu de `0` hardcodé) pour respecter le contrat
/// `ListResponse<T>.total` honnête vis-à-vis du client TypeScript.
///
/// **Review code Pass 2 L5 — race count/items** : les deux requêtes
/// (`count_by_company_id` puis `find_by_company_id`) ne partagent pas
/// de transaction. Un INSERT concurrent entre les deux peut faire
/// diverger légèrement `total` et `items.len()`. Pour v0.1 c'est
/// acceptable (le frontend recharge périodiquement et l'écart est
/// borné à 1 par tx concurrente). Si Story 8-3 ajoute une UI
/// pagination strictement consistante, wrapper les deux queries dans
/// une `Transaction` `READ COMMITTED`.
pub async fn list(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(query): Query<ListBankImportsQuery>,
) -> Result<Json<ListResponse<BankImportResponse>>, AppError> {
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);

    let total = bank_imports::count_by_company_id(
        &state.pool,
        current_user.company_id,
        query.bank_account_id,
    )
    .await?;

    let imports = bank_imports::find_by_company_id(
        &state.pool,
        current_user.company_id,
        query.bank_account_id,
        limit,
        offset,
    )
    .await?;

    Ok(Json(ListResponse {
        items: imports.into_iter().map(import_to_response).collect(),
        total,
        offset,
        limit,
    }))
}

/// `GET /api/v1/bank-imports/{id}` — détail import + transactions filles.
pub async fn detail(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<BankImportDetailResponse>, AppError> {
    let import = bank_imports::find_by_id_for_company(&state.pool, current_user.company_id, id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    let txs =
        bank_transactions::list_by_import(&state.pool, current_user.company_id, import.id).await?;

    let import_resp = import_to_response(import);

    let tx_resps: Vec<TransactionResponse> = txs.into_iter().map(Into::into).collect();

    Ok(Json(BankImportDetailResponse {
        import: import_resp,
        transactions: tx_resps,
    }))
}

/// `DELETE /api/v1/bank-imports/{id}` — Story 27-1 (#632) : supprime un
/// import bancaire et toutes ses transactions, à condition qu'**aucune** ne
/// soit rapprochée (définition : `bank_imports::is_reconciled`). Rend
/// `204 No Content`.
///
/// Ordre des refus, chacun **sans aucune écriture** (ni suppression ni
/// trace) : rôle et portée de clé (middlewares, `403`) ; clé d'API
/// `read-write` (`403 API_KEY_OPERATION_FORBIDDEN`, ci-dessous) ; import
/// inconnu ou d'une autre société (`404 NOT_FOUND`, comme le détail — un
/// `id <= 0` aussi) ; transaction rapprochée
/// (`409 BANK_IMPORT_HAS_RECONCILED_TRANSACTIONS`).
///
/// ⚠️ **Rejouée sur interblocage** par [`crate::retry::retry_app_on_deadlock`]
/// (patron `imported_supplier_invoices::complete_import`) : un lot
/// d'acceptation verrouille ses transactions dans l'ordre des propositions,
/// la suppression par identifiant croissant — un cycle est possible, InnoDB en
/// tue un, et la victime se rejoue. La transaction vit dans [`delete_once`].
pub async fn delete(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    // Décision du Project Lead du 2026-10-12 (C-27-1-16) : aucune clé d'API ne
    // supprime un import. Une clé `read` est arrêtée avant, par le middleware.
    if current_user.api_key_id.is_some() {
        return Err(AppError::ApiKeyOperationForbidden);
    }
    crate::retry::retry_app_on_deadlock("bank_imports::delete", || {
        delete_once(&state.pool, &current_user, id)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Une tentative de la suppression : ouvre la transaction, appelle
/// `bank_imports::delete_unreconciled_in_tx`, écrit la trace
/// `bank_import.deleted` **dans la même transaction**, conclut. Sur refus,
/// `rollback` explicite **avant** de rendre l'erreur : la transaction tient
/// alors l'entête et toutes les lignes sous `FOR UPDATE`, qu'un abandon
/// implicite ne rendrait qu'au retour de la connexion au pool.
async fn delete_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    id: i64,
) -> Result<(), AppError> {
    if id <= 0 {
        return Err(AppError::Database(DbError::NotFound));
    }
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(map_db_error(e)))?;

    let result = async {
        let deleted =
            match bank_imports::delete_unreconciled_in_tx(&mut tx, current_user.company_id, id)
                .await?
            {
                bank_imports::DeleteBankImportOutcome::Deleted(d) => d,
                bank_imports::DeleteBankImportOutcome::NotFound => {
                    return Err(AppError::Database(DbError::NotFound));
                }
                bank_imports::DeleteBankImportOutcome::HasReconciled {
                    reconciled_count,
                    transaction_count,
                } => {
                    return Err(AppError::BankImportHasReconciledTransactions {
                        reconciled_count,
                        transaction_count,
                    });
                }
            };
        let import = &deleted.import;
        let details = serde_json::json!({
            "filename": import.filename,
            "file_hash": import.file_hash,
            "source_format": import.source_format.as_str(),
            "bank_account_id": import.bank_account_id,
            "period_from": import.period_from.format("%Y-%m-%d").to_string(),
            "period_to": import.period_to.format("%Y-%m-%d").to_string(),
            "transaction_count": deleted.transaction_count,
            "rejected_count": deleted.rejected_count,
        });
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                current_user.user_id,
                current_user.api_key_id,
                "bank_import.deleted",
                "bank_imports",
                import.id,
                Some(details),
            ),
        )
        .await?;
        Ok(())
    }
    .await;

    match result {
        Ok(()) => tx
            .commit()
            .await
            .map_err(|e| AppError::Database(map_db_error(e))),
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub(crate) fn compute_sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    crate::util::hex_encode(&hash)
}

/// Story 8-3 — sérialise un `BankImport` existant en payload preview.
pub(crate) fn duplicate_file_payload(existing: &BankImport) -> DuplicateFilePayload {
    DuplicateFilePayload {
        existing_import_id: existing.id,
        existing_filename: existing.filename.clone(),
        // L5 — naive→UTC en convention DB (timestamps stockés en UTC).
        existing_imported_at: existing.imported_at.and_utc(),
    }
}

/// La fenêtre où chercher les doublons : la période du relevé, élargie aux lignes
/// comptabilisées hors d'elle. Une banque peut dater une ligne d'un jour que la
/// période annoncée ne couvre pas ; déjà importée, elle entrait une seconde fois.
fn dedup_window(
    period_from: chrono::NaiveDate,
    period_to: chrono::NaiveDate,
    lines: &[kesh_import::ImportedTransaction],
) -> (chrono::NaiveDate, chrono::NaiveDate) {
    lines
        .iter()
        .map(|t| t.booking_date)
        .fold((period_from, period_to), |(from, to), d| {
            (from.min(d), to.max(d))
        })
}

/// Story 8-3 — calcule les warnings `duplicateLines` en chargeant la
/// fenêtre `[period_from, period_to]` et en comparant via
/// [`detect_already_imported_lines`]. Rend les doublons et les lignes
/// incertaines, listes vides si rien n'est détecté.
///
/// Variante préview (utilise `&MySqlPool`). Pour `create`, voir la
/// version transaction-bound dans le handler. `readings` : celles
/// de [`relire_comme_avant`] en CAMT.053, vides en CSV.
async fn compute_duplicate_lines_warnings(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_id: i64,
    period_from: chrono::NaiveDate,
    period_to: chrono::NaiveDate,
    new_txs: &[kesh_import::ImportedTransaction],
    readings: &OldReadings,
) -> Result<DetectedLines, AppError> {
    let (from, to) = dedup_window(period_from, period_to, new_txs);
    let existing =
        bank_transactions::find_in_dedup_window(pool, company_id, bank_account_id, from, to)
            .await?;
    Ok(detect_duplicate_lines_for_imported(
        new_txs,
        bank_account_id,
        &existing,
        readings,
    ))
}

/// Story 8-3 — filtre les drafts selon `confirmDuplicateLines` :
/// `Skip` retire les drafts dont `new_index ∈ duplicate_lines`,
/// `Import` les conserve tous.
///
/// Retourne `(filtered_drafts, count i32)` — le compteur respecte le
/// contrat `transaction_count: INT NOT NULL` côté DB.
///
/// **M-3 (Pass 2 review)** : invariant des indices doublons —
/// `duplicate_lines[*].new_index < drafts.len()` ; un OOB indique un
/// bug logique amont (`detect_duplicate_lines` qui retournerait un
/// index hors-borne) qu'il faut surfacer en debug.
///
/// **M-1 (Pass 2 review)** : le cast `usize → i32` panique en cas
/// d'overflow plutôt que de saturer silencieusement. Pour une PME
/// suisse, `filtered.len() > i32::MAX = 2_147_483_647` est irréaliste ;
/// si jamais ça arrivait, un panic explicite vaut mieux qu'un audit
/// log incohérent avec la DB (logiciel comptable, pas de saturation
/// muette acceptable).
fn apply_duplicate_lines_filter(
    drafts: Vec<BankTransactionDraft>,
    duplicate_lines: &[DuplicateLineWarning],
    mode: ConfirmDuplicateLines,
) -> (Vec<BankTransactionDraft>, i32) {
    let filtered: Vec<BankTransactionDraft> = match mode {
        ConfirmDuplicateLines::Import => drafts,
        ConfirmDuplicateLines::Skip if duplicate_lines.is_empty() => drafts,
        ConfirmDuplicateLines::Skip => {
            let len = drafts.len();
            let dup_set: std::collections::HashSet<usize> = duplicate_lines
                .iter()
                .map(|d| {
                    debug_assert!(
                        d.new_index < len,
                        "M-3: duplicate_lines.new_index {} OOB for drafts.len() {}",
                        d.new_index,
                        len
                    );
                    d.new_index
                })
                .collect();
            drafts
                .into_iter()
                .enumerate()
                .filter_map(|(i, d)| if dup_set.contains(&i) { None } else { Some(d) })
                .collect()
        }
    };
    // M-1 (Pass 2) revisited by F2 (Pass 3) — `expect(...)` panic en
    // axum async ne produit pas un 500 structuré (tokio task panic
    // log au shutdown sans corrélation requête). On préfère ici la
    // saturation explicite + tracing::error! pour un audit trail
    // cohérent ; le seuil 2B+ transactions reste invariant logique
    // mais ne fait pas tomber la requête sur un cas pathologique
    // upstream (ex. boucle de dedup malformée).
    let count = i32::try_from(filtered.len()).unwrap_or_else(|_| {
        tracing::error!(
            len = filtered.len(),
            "transaction_count > i32::MAX (saturation à i32::MAX) — investiguer un possible bug amont"
        );
        i32::MAX
    });
    (filtered, count)
}

/// Story 33-2 (#915, C-e332-4) — les lignes incertaines s'importent ; la trace les
/// compte.
fn note_uncertain_lines(
    uncertain: &[UncertainLineWarning],
    details_extra: &mut serde_json::Map<String, serde_json::Value>,
) {
    if !uncertain.is_empty() {
        details_extra.insert(
            "uncertain_legacy_lines_imported".into(),
            serde_json::json!(uncertain.len()),
        );
    }
}

/// Story 8-3 §audit-log-actions — insère une **action canonique unique**
/// `bank_import.created` avec `details_json.modifiers: [..]` triés
/// alphabétiquement pour discriminer les variantes (balance_mismatch,
/// duplicate_file, partial, encoding_mismatch, etc.).
///
/// Une seule entrée audit par import, quel que soit le nombre de
/// modifiers actifs. Cf. spec §audit-log-actions.
///
/// Story v016-2a (#816) : l'action est un paramètre ([`ImportAuditAction`]) —
/// `bank_import.created` pour un fichier, `bank_import.entered_manually` pour un
/// relevé saisi à la main (C-v016-2-10). Le site devient indirect ; ses deux
/// codes sont déclarés à `SITES_INDIRECTS` (`tests/audit_label_registry.rs`).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_canonical_audit_log(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    action: ImportAuditAction,
    user_id: i64,
    actor_api_key_id: Option<i64>,
    import_id: i64,
    filename: &str,
    transaction_count: i32,
    source_format_db_str: &str,
    mut modifiers: Vec<&'static str>,
    details_extra: serde_json::Map<String, serde_json::Value>,
    csv_profile: Option<&kesh_db::entities::BankProfile>,
) -> Result<(), AppError> {
    // L-6 (Pass 2 review) — INVARIANT spec §audit-log-actions :
    // `details_json.modifiers` doit être trié alphabétiquement et
    // dédupliqué AVANT insertion. Le sort+dedup ici est défensif
    // (les caller sites poussent dans l'ordre logique du handler) ;
    // un consommateur d'audit a posteriori (vue SQL, BI) compte sur
    // un ordre stable. Ne pas retirer.
    modifiers.sort();
    modifiers.dedup();
    let mut details = serde_json::json!({
        "filename": filename,
        "transaction_count": transaction_count,
        "source_format": source_format_db_str,
        "modifiers": modifiers,
    });
    let details_obj = details
        .as_object_mut()
        .expect("details_json est toujours un object");
    for (k, v) in details_extra {
        details_obj.insert(k, v);
    }
    if let Some(p) = csv_profile {
        details_obj.insert("bank_profile_id".into(), serde_json::json!(p.id));
        details_obj.insert(
            "bank_profile_name".into(),
            serde_json::json!(p.bank_name.clone()),
        );
    }

    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user_id,
            actor_api_key_id,
            action.code(),
            "bank_imports",
            import_id,
            Some(details),
        ),
    )
    .await?;
    Ok(())
}

/// Action canonique de la trace de création d'un relevé (Story v016-2a, #816,
/// C-v016-2-10) : un fichier importé ou un relevé saisi à la main. Les deux
/// littéraux vivent dans ce `match`, que l'inventaire des sites indirects de
/// `tests/audit_label_registry.rs` lit dans ce fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImportAuditAction {
    /// `POST /api/v1/bank-imports` — fichier CAMT.053 ou CSV.
    Created,
    /// `POST /api/v1/bank-imports/manual` — relevé saisi à la main.
    EnteredManually,
}

impl ImportAuditAction {
    /// Code d'action écrit dans `audit_log.action`.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Created => "bank_import.created",
            Self::EnteredManually => "bank_import.entered_manually",
        }
    }
}

/// Story v016-2a (#816) — les clés de doublon des transactions **existantes**
/// de la fenêtre, `(id, DuplicateKey)`, telles que les compare
/// [`detect_duplicate_lines`](kesh_core::bank_imports::detect_duplicate_lines). Sert
/// la saisie d'un relevé (`routes/bank_statements_manual.rs`) ; l'import d'un fichier
/// passe par [`existing_keys_with_texts`] (Story 33-2).
pub(crate) fn existing_dedup_keys(
    existing: &[kesh_db::entities::BankTransaction],
) -> Vec<(i64, DuplicateKey)> {
    existing
        .iter()
        .map(|t| (t.id, existing_dedup_key(t)))
        .collect()
}

/// La clé de doublon d'une transaction existante.
fn existing_dedup_key(t: &kesh_db::entities::BankTransaction) -> DuplicateKey {
    dedup_key_scalar(
        t.booking_date,
        t.amount,
        t.reference.as_deref(),
        t.end_to_end_id.as_deref(),
        t.transaction_id.as_deref(),
        t.bank_account_id,
    )
}

/// Story 33-2 — les transactions existantes avec leurs textes, tels que les compare
/// [`detect_already_imported_lines`].
fn existing_keys_with_texts(
    existing: &[kesh_db::entities::BankTransaction],
) -> Vec<(i64, DuplicateKey, LineTexts)> {
    existing
        .iter()
        .map(|t| {
            (
                t.id,
                existing_dedup_key(t),
                LineTexts {
                    value_date: t.value_date,
                    reference: t.reference.clone(),
                    end_to_end_id: t.end_to_end_id.clone(),
                    transaction_id: t.transaction_id.clone(),
                    counterparty_iban: t.counterparty_iban.clone(),
                    counterparty_name: t.counterparty_name.clone(),
                    details: t.details.clone(),
                },
            )
        })
        .collect()
}

/// Résultat de la détection, sous sa forme sérialisable.
struct DetectedLines {
    duplicates: Vec<DuplicateLineWarning>,
    uncertain: Vec<UncertainLineWarning>,
}

/// Story 8-3 — wrapper qui mappe `&[ImportedTransaction]` → drafts +
/// `&[BankTransaction]` → `(id, DuplicateKey, LineTexts)` puis appelle
/// [`detect_already_imported_lines`]. Retourne les warnings sérialisables.
/// `readings` : celles de [`relire_comme_avant`] en CAMT.053, vides en CSV.
fn detect_duplicate_lines_for_imported(
    new_txs: &[kesh_import::ImportedTransaction],
    bank_account_id: i64,
    existing: &[kesh_db::entities::BankTransaction],
    readings: &OldReadings,
) -> DetectedLines {
    let drafts: Vec<BankTransactionDraft> =
        new_txs.iter().map(BankTransactionDraft::from).collect();
    let existing_rows = existing_keys_with_texts(existing);
    let DuplicateLines {
        duplicates,
        uncertain,
    } = detect_already_imported_lines(
        &drafts,
        bank_account_id,
        &existing_rows,
        &readings.aliases,
        &readings.former,
        &readings.groups,
    );
    let imports: std::collections::HashMap<i64, i64> =
        existing.iter().map(|t| (t.id, t.import_id)).collect();
    DetectedLines {
        duplicates: duplicates
            .into_iter()
            .map(|d: DuplicateLine| DuplicateLineWarning {
                new_index: d.new_index,
                existing_transaction_id: d.existing_transaction_id,
                existing_import_id: imports[&d.existing_transaction_id],
                key: d.key,
                previous_reading: d.previous,
            })
            .collect(),
        uncertain: uncertain
            .into_iter()
            .map(|u: UncertainLegacyLine| UncertainLineWarning {
                new_index: u.new_index,
                existing_transaction_id: u.existing_transaction_id,
                existing_import_id: imports[&u.existing_transaction_id],
            })
            .collect(),
    }
}

/// Story 33-2 (#922) — ce qui empêche de relire un relevé CAMT.053 comme la 0.17.3.
/// Aucune de ces causes ne s'efface par une confirmation (C-e332-1, C-e332-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LegacyRereadFailure {
    /// La lecture héritée rend une erreur (champ obligatoire en CDATA ou coupé).
    Reading,
    /// Aucun relevé de la lecture héritée ne porte l'IBAN du compte.
    Selection,
    /// Les deux lectures n'ont pas le même nombre de lignes : elles ont choisi deux
    /// relevés différents d'un fichier qui en porte plusieurs du même compte.
    LineCount,
    /// Même nombre de lignes, mais les deux lectures ne parlent pas des mêmes lignes :
    /// elles ont choisi deux relevés différents (quelles qu'en soient les lignes), ou,
    /// dans le même relevé, une paire diffère par sa date de comptabilisation ou son
    /// montant.
    Misaligned,
}

impl From<LegacyRereadFailure> for AppError {
    fn from(failure: LegacyRereadFailure) -> Self {
        let cause = match failure {
            LegacyRereadFailure::Reading => "reading",
            LegacyRereadFailure::Selection => "selection",
            LegacyRereadFailure::LineCount => "line_count",
            LegacyRereadFailure::Misaligned => "misaligned",
        };
        AppError::BankImportLegacyRereadFailed { cause }
    }
}

/// #819 (0.17.4) — les **alias** d'un relevé CAMT.053 : pour chaque ligne dont la clé
/// a changé, ce que la lecture de la 0.17.3 en donnait (sa clé et ses textes).
///
/// La 0.17.3 ne lisait d'un identifiant à entité (`REF &amp; Co`) que son
/// dernier morceau (« Co ») ; la clé enregistrée en base pour une ligne qu'elle a
/// importée en dérive. Sans alias, un autre fichier qui reprend cette ligne ne la
/// reconnaîtrait plus et l'importerait deux fois. Le fichier est relu par
/// `parse_legacy_0173`, et le relevé qu'elle choisit par IBAN doit être celui de la
/// lecture corrigée, au rang `statement_position` du fichier. Une ligne dont les deux
/// clés sont égales (le cas ordinaire) n'a pas d'alias.
///
/// **Si la relecture échoue, le relevé est refusé** (Story 33-2, #922) : Kesh ne peut
/// plus vérifier qu'il ne reprend pas une ligne déjà importée, et l'importer sans
/// alias pourrait la doubler sans signal. La fonction le dit par
/// [`LegacyRereadFailure`]. Un relevé sans ligne n'a rien à vérifier : `Ok`, sans le
/// relire (C-e332-5).
fn legacy_0173_aliases(
    file_bytes: &[u8],
    target_iban: &str,
    statement_position: usize,
    new_txs: &[kesh_import::ImportedTransaction],
    bank_account_id: i64,
) -> Result<Vec<Option<LegacyLine>>, LegacyRereadFailure> {
    if new_txs.is_empty() {
        return Ok(Vec::new());
    }
    let stmts = kesh_import::camt053::parse_legacy_0173(file_bytes)
        .map_err(|_| LegacyRereadFailure::Reading)?;
    let selection =
        select_statement_by_iban(stmts, target_iban).map_err(|_| LegacyRereadFailure::Selection)?;
    let legacy = &selection.selected.transactions;
    if legacy.len() != new_txs.len() {
        return Err(LegacyRereadFailure::LineCount);
    }
    // Revue P1 (E-1) — deux relevés du même compte peuvent porter les mêmes dates et
    // les mêmes montants : seul le rang dit que c'est le même relevé.
    if selection.position != statement_position {
        return Err(LegacyRereadFailure::Misaligned);
    }
    legacy
        .iter()
        .zip(new_txs)
        .map(|(old, new)| {
            let line = LegacyLine::from_draft(&BankTransactionDraft::from(old), bank_account_id);
            let new_key = dedup_key_from_draft(&BankTransactionDraft::from(new), bank_account_id);
            let old_key = line.key();
            // Les montants du fichier : celui de l'ancienne clé est arrondi comme en base.
            if old.booking_date != new.booking_date || old.amount != new.amount {
                return Err(LegacyRereadFailure::Misaligned);
            }
            Ok((*old_key != new_key).then_some(line))
        })
        .collect()
}

/// Ce que les versions antérieures enregistraient d'un relevé CAMT.053, ligne à ligne ;
/// vide en CSV. Cf. [`core_bank_imports::detect_already_imported_lines`].
#[derive(Default)]
struct OldReadings {
    /// La référence lue par la 0.17.3 ([`legacy_0173_aliases`]).
    aliases: Vec<Option<LegacyLine>>,
    /// Les montants et le découpage de la 0.33.0 ([`former_0330_lines`]).
    former: Vec<Vec<Vec<LegacyLine>>>,
    /// Les lignes qui sont un groupe réduit à son total.
    groups: Vec<Option<GroupLabel>>,
}

/// Par ligne du relevé, ses lectures de la 0.33.0, et si elle est un groupe.
type FormerLines = (Vec<Vec<Vec<LegacyLine>>>, Vec<Option<GroupLabel>>);

/// Les lignes que la 0.33.0 enregistrait de chaque ligne du relevé au rang
/// `statement_position`, et celles qui sont un groupe. Le fichier vient d'être lu : une erreur ici n'arrive pas, et
/// elle empêcherait de vérifier les doublons, d'où le même refus.
fn former_0330_lines(
    file_bytes: &[u8],
    statement_position: usize,
    bank_account_id: i64,
) -> Result<FormerLines, LegacyRereadFailure> {
    let mut statements = kesh_import::camt053::lignes_de_la_0330(file_bytes)
        .map_err(|_| LegacyRereadFailure::Reading)?;
    if statement_position >= statements.len() {
        return Err(LegacyRereadFailure::Selection);
    }
    let line = |t: &kesh_import::ImportedTransaction| {
        LegacyLine::from_draft(&BankTransactionDraft::from(t), bank_account_id)
    };
    let reading = |r: Vec<kesh_import::ImportedTransaction>| r.iter().map(line).collect::<Vec<_>>();
    Ok(statements
        .swap_remove(statement_position)
        .into_iter()
        .map(|line| {
            let group = match line.groupe {
                Groupe::Non => None,
                Groupe::Entier => Some(GroupLabel::Whole),
                Groupe::Coupe => Some(GroupLabel::Cut),
            };
            (line.lectures.into_iter().map(reading).collect(), group)
        })
        .unzip())
}

/// Le même fichier donne les mêmes libellés : s'il est déjà importé sur ce compte
/// (`(company_id, bank_account_id)`), les textes d'un groupe suffisent, même coupés. Sa clé
/// seule, non : l'import qui portait la ligne a pu être supprimé.
async fn accept_labels_of_imported_file<'e, E>(
    executor: E,
    (company_id, bank_account_id): (i64, i64),
    file_hash: &str,
    readings: &mut OldReadings,
) -> Result<(), AppError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    if bank_imports::is_file_imported_on_account(executor, company_id, bank_account_id, file_hash)
        .await?
    {
        for group in readings.groups.iter_mut().flatten() {
            *group = GroupLabel::Whole;
        }
    }
    Ok(())
}

/// [`legacy_0173_aliases`] et [`former_0330_lines`] : deux relectures de tout le fichier.
fn relire_comme_avant(
    file_bytes: &[u8],
    target_iban: &str,
    statement_position: usize,
    new_txs: &[kesh_import::ImportedTransaction],
    bank_account_id: i64,
) -> Result<OldReadings, LegacyRereadFailure> {
    let aliases = legacy_0173_aliases(
        file_bytes,
        target_iban,
        statement_position,
        new_txs,
        bank_account_id,
    )?;
    let (former, groups) = if new_txs.is_empty() {
        Default::default()
    } else {
        former_0330_lines(file_bytes, statement_position, bank_account_id)?
    };
    Ok(OldReadings {
        aliases,
        former,
        groups,
    })
}

pub(crate) fn import_to_response(import: kesh_db::entities::BankImport) -> BankImportResponse {
    BankImportResponse {
        id: import.id,
        bank_account_id: import.bank_account_id,
        filename: import.filename,
        file_hash: import.file_hash,
        source_format: import.source_format.as_str().to_string(),
        statement_id: import.statement_id,
        period_from: import.period_from,
        period_to: import.period_to,
        opening_balance: import.opening_balance,
        closing_balance: import.closing_balance,
        transaction_count: import.transaction_count,
        imported_at: import.imported_at,
        set_aside_count: None,
    }
}

// Helper local pour convertir certains CoreError vers DbError. Les
// variantes BankImport* portent une sémantique propre exposée déjà via
// AppError::BankImport* directement ; ce fallback Internal couvre les
// cas inattendus (ex. autres CoreError remontés par kesh-core).
trait CoreErrorIntoDbError {
    fn into_db_error_or_internal(self) -> DbError;
}
impl CoreErrorIntoDbError for kesh_core::errors::CoreError {
    fn into_db_error_or_internal(self) -> DbError {
        DbError::Invariant(format!(
            "CoreError inattendue dans bank_imports route : {self}"
        ))
    }
}

// ---------------------------------------------------------------------------
// Story 8-2 — CSV preview + create handlers
// ---------------------------------------------------------------------------

/// Construit un `kesh_import::CsvProfile` depuis l'entité DB.
fn db_profile_to_csv_profile(
    profile: &kesh_db::entities::bank_profile::BankProfile,
) -> Result<kesh_import::CsvProfile, AppError> {
    let column_mapping = profile.parse_column_mapping().map_err(AppError::Database)?;
    Ok(kesh_import::CsvProfile {
        bank_name: profile.bank_name.clone(),
        filename_pattern: profile.filename_pattern.clone(),
        column_mapping,
        date_format: profile.date_format.clone(),
        decimal_separator: profile.decimal_separator_char(),
        field_separator: profile.field_separator_char(),
        encoding: profile.encoding.clone(),
        header_row_count: profile.header_row_count,
        // Story 26-1 (#620) : c'est ICI que le réglage du formulaire atteint
        // l'import. Valeur hors domaine → 500 `Invariant`, jamais un repli.
        debit_sign: profile.debit_sign_enum().map_err(AppError::Database)?,
    })
}

/// Les opérations écartées, et pour chacune l'import qui l'a déjà enregistrée
/// (#2372) : un relevé importé avant que le profil lise l'état a gardé ses
/// opérations annulées, et rien d'autre ne le dirait.
///
/// La recherche est celle des doublons (date, montant, référence, compte). Une
/// opération **retenue** du fichier peut porter la même clé — un paiement refusé
/// puis réussi, sans référence — : elle prend d'abord sa transaction, et seules
/// celles qui restent sont rendues. De plusieurs transactions de même clé, la plus
/// ancienne (le plus petit `id`) sert d'abord, comme pour les doublons : d'ordinaire,
/// l'opération retenue et l'opération écartée ne mènent pas à la même. Lecture seule.
async fn set_aside_payload(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_id: i64,
    stmt: &kesh_import::ImportedStatement,
) -> Result<Option<SetAsideRowsPayload>, AppError> {
    let aside = &stmt.set_aside;
    if aside.is_empty() {
        return Ok(None);
    }
    let dates = || aside.rows.iter().filter_map(|r| r.booking_date);
    let existing = match (dates().min(), dates().max()) {
        (Some(from), Some(to)) => {
            bank_transactions::find_in_dedup_window(pool, company_id, bank_account_id, from, to)
                .await?
        }
        _ => Vec::new(),
    };
    let mut imports: std::collections::HashMap<DuplicateKey, std::collections::VecDeque<i64>> =
        std::collections::HashMap::new();
    // Rejetée au rapprochement : l'utilisateur l'a déjà mise de côté.
    for t in existing
        .iter()
        .filter(|t| t.auto_match_rejected_at.is_none())
    {
        let key = core_bank_imports::dedup_key_scalar(
            t.booking_date,
            t.amount,
            t.reference.as_deref(),
            t.end_to_end_id.as_deref(),
            t.transaction_id.as_deref(),
            bank_account_id,
        );
        imports.entry(key).or_default().push_back(t.import_id);
    }
    for t in &stmt.transactions {
        let key = core_bank_imports::dedup_key_scalar(
            t.booking_date,
            t.amount,
            t.reference.as_deref(),
            t.end_to_end_id.as_deref(),
            t.transaction_id.as_deref(),
            bank_account_id,
        );
        if let Some(ids) = imports.get_mut(&key) {
            ids.pop_front();
        }
    }
    let rows = aside
        .rows
        .iter()
        .map(|r| {
            let existing_import_id = r.booking_date.zip(r.amount).and_then(|(date, amount)| {
                let key = core_bank_imports::dedup_key_scalar(
                    date,
                    amount,
                    r.reference.as_deref(),
                    None,
                    None,
                    bank_account_id,
                );
                imports.get_mut(&key)?.pop_front()
            });
            SetAsideRowPayload {
                line: r.line,
                state: r.state.clone(),
                date: r.date.clone(),
                booking_date: r.booking_date,
                amount: r.amount,
                details: r.details.clone(),
                existing_import_id,
            }
        })
        .collect();
    Ok(Some(SetAsideRowsPayload {
        rows,
        total: aside.total,
        truncated: aside.truncated,
    }))
}

async fn preview_csv(
    state: &AppState,
    company_id: i64,
    bank_account: &kesh_db::entities::BankAccount,
    fields: &MultipartFields,
) -> Result<Json<BankImportPreviewResponse>, AppError> {
    // Preview ne persiste pas — on utilise le pool directement (pas
    // besoin de transaction-bound). Pass 1 review G2 H6 : la race
    // condition n'est critique que pour create_csv.
    let (profile, informational) = resolve_csv_profile(
        &state.pool,
        &state.pool,
        company_id,
        fields.bank_profile_id,
        &fields.filename,
    )
    .await?;

    let csv_profile = db_profile_to_csv_profile(&profile)?;

    // Story 8-3 — `parse_csv_collect` retourne `ParseCsvOutcome` qui
    // discrimine `AllValid` / `PartialFailure` / `HardFailure`. Sur
    // EncodingMismatch (HardFailure), 8-2 Pass 3 BH3-1 préserve le
    // comportement preview = 200 OK + warning + retry sans encoding
    // forcé.
    let mut warnings = PreviewWarnings {
        informational,
        ..Default::default()
    };

    let outcome = parse_csv_collect(&fields.file_bytes, &csv_profile);
    let (stmt, invalid_lines_payload) = match outcome {
        ParseCsvOutcome::AllValid(s) => (s, None),
        ParseCsvOutcome::PartialFailure {
            valid,
            errors,
            total_errors,
            truncated,
        } => {
            let payload = InvalidLinesPayload {
                lines: errors.into_iter().map(csv_line_error_to_payload).collect(),
                total_errors,
                truncated,
            };
            (valid, Some(payload))
        }
        ParseCsvOutcome::HardFailure(kesh_import::CsvError::EncodingMismatch {
            profile: p,
            detected,
        }) => {
            // Pass 3 review BH3-1 — retry avec auto-détection.
            warnings.encoding_mismatch = Some(EncodingMismatchPayload {
                profile: p,
                detected,
            });
            let mut forced = csv_profile.clone();
            forced.encoding = None;
            match parse_csv_collect(&fields.file_bytes, &forced) {
                ParseCsvOutcome::AllValid(s) => (s, None),
                ParseCsvOutcome::PartialFailure {
                    valid,
                    errors,
                    total_errors,
                    truncated,
                } => {
                    let payload = InvalidLinesPayload {
                        lines: errors.into_iter().map(csv_line_error_to_payload).collect(),
                        total_errors,
                        truncated,
                    };
                    (valid, Some(payload))
                }
                ParseCsvOutcome::HardFailure(e) => return Err(map_csv_error(e)),
            }
        }
        ParseCsvOutcome::HardFailure(e) => return Err(map_csv_error(e)),
    };
    warnings.set_aside_rows =
        set_aside_payload(&state.pool, company_id, fields.bank_account_id, &stmt).await?;
    warnings.invalid_lines = invalid_lines_payload;
    warnings.unread_fee_columns = stmt.unread_fee_columns.clone();
    warnings.all_fees_negative = stmt.all_fees_negative;
    warnings.unread_state_columns = stmt.unread_state_columns.clone();

    // Story 27-2 (#624) : le contrôle de devise joue enfin sur le chemin
    // CSV, sur le relevé obtenu (après le second essai `EncodingMismatch`).
    // L'écran grise *Confirmer* sur cet avertissement.
    if let Some(currency) = unsupported_currency(&stmt)? {
        warnings.unsupported_currency = Some(UnsupportedCurrencyPayload { currency });
    }
    // Sans colonne Devise au profil, la devise est SUPPOSÉE
    // (`DEFAULT_CSV_CURRENCY`) : l'aperçu le dit, chaque fois (C-27-2-4).
    if csv_profile.column_mapping.currency.is_none() {
        warnings
            .informational
            .push("bank_csv_currency_assumed".to_string());
    }

    let auto_matched = fields.bank_profile_id.is_none();
    let csv_profile_match = Some(CsvProfileMatch {
        profile_id: profile.id,
        profile_name: profile.bank_name.clone(),
        auto_matched,
    });
    if auto_matched {
        warnings
            .informational
            .push("bank_csv_profile_auto_matched".to_string());
    }

    let file_hash = compute_sha256_hex(&fields.file_bytes);
    // Story 27-3 (#626) — empreinte des entrées de l'aperçu, profil RÉSOLU compris.
    let preview_fingerprint = crate::routes::bank_import_fingerprint::preview_fingerprint(
        company_id,
        bank_account,
        &file_hash,
        crate::routes::bank_import_fingerprint::FingerprintFormat::Csv,
        Some(&profile),
    );

    // Story 8-3 — détection fichier déjà importé (FR43 partie 1).
    if let Some(existing) =
        bank_imports::find_by_company_and_hash(&state.pool, company_id, &file_hash).await?
    {
        warnings.duplicate_file = Some(duplicate_file_payload(&existing));
    }

    // Story 8-3 — détection ligne-par-ligne (FR43 partie 2). Skip si
    // pas de transactions valides (cas all-invalid CSV).
    if !stmt.transactions.is_empty() {
        let detected = compute_duplicate_lines_warnings(
            &state.pool,
            company_id,
            fields.bank_account_id,
            stmt.period_from,
            stmt.period_to,
            &stmt.transactions,
            // CSV : aucune lecture ancienne (#819 ne touche que le CAMT).
            &OldReadings::default(),
        )
        .await?;
        warnings.duplicate_lines = detected.duplicates;
        warnings.uncertain_legacy_lines = detected.uncertain;
    }

    let preview_txs: Vec<PreviewTransaction> = stmt
        .transactions
        .iter()
        .map(|t| PreviewTransaction {
            booking_date: t.booking_date,
            value_date: t.value_date,
            amount: t.amount,
            currency: t.currency.clone(),
            reference: t.reference.clone(),
            details: t.details.clone(),
            counterparty_iban: t.counterparty_iban.clone(),
            counterparty_name: t.counterparty_name.clone(),
        })
        .collect();

    Ok(Json(BankImportPreviewResponse {
        file_hash,
        filename: fields.filename.clone(),
        source_format: "CSV".to_string(),
        selected_statement: PreviewStatement {
            statement_id: None,
            account_iban: bank_account.iban.clone(),
            currency: stmt.currency,
            period_from: stmt.period_from,
            period_to: stmt.period_to,
            opening_balance: None,
            closing_balance: None,
        },
        ignored_statements: Vec::new(),
        warnings,
        transactions: preview_txs,
        csv_profile_match,
        preview_fingerprint,
    }))
}

/// L'import CSV : toute la création (contrôle « fichier déjà importé »,
/// profil, empreinte d'aperçu, analyse, fenêtre de doublons, `INSERT`, trace)
/// sous le verrou nommé du compte (#840, comme [`create`]).
async fn create_csv(
    state: &AppState,
    current_user: &CurrentUser,
    bank_account: &kesh_db::entities::BankAccount,
    fields: &MultipartFields,
) -> Result<(StatusCode, Json<BankImportResponse>), AppError> {
    let pool = &state.pool;
    let mut set_aside = 0;
    let count = &mut set_aside;
    let (status, Json(mut created)) = create_under_account_lock(
        &state.pool,
        current_user.company_id,
        bank_account.id,
        "import CSV",
        async move || create_csv_under_lock(pool, current_user, bank_account, fields, count).await,
    )
    .await?;
    // Le compte rendu dit combien d'opérations ont été écartées (#2372).
    created.set_aside_count = (set_aside > 0).then_some(set_aside);
    Ok((status, Json(created)))
}

/// L'import CSV proprement dit, **sous le verrou du compte** (#840) : sa
/// propre transaction, conclue avant que le verrou soit rendu. L'ordre des
/// refus est celui d'avant la 0.17.2. `set_aside` reçoit le nombre
/// d'opérations écartées pour leur état (#2372).
async fn create_csv_under_lock(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    bank_account: &kesh_db::entities::BankAccount,
    fields: &MultipartFields,
    set_aside: &mut usize,
) -> Result<BankImport, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;

    let file_hash = compute_sha256_hex(&fields.file_bytes);
    let mut modifiers: Vec<&'static str> = Vec::new();
    let mut details_extra = serde_json::Map::new();

    // Story 8-3 — duplicate file check applicatif (FR43 partie 1)
    // AVANT le parse CSV (fail-fast applicatif §error-precedence-order
    // ordre 6, plus précoce que le parse).
    //
    // M1 (Pass 1 review) — passe `&mut *tx` plutôt que `&state.pool`
    // pour aligner le code sur le modèle « check applicatif dans la tx »
    // (spec L11 + T6.2 step 5).
    if let Some(existing) =
        bank_imports::find_by_company_and_hash(&mut *tx, current_user.company_id, &file_hash)
            .await?
    {
        if !fields.confirm_duplicate_file {
            return Err(AppError::BankImportDuplicateFile {
                existing_import_id: existing.id,
                existing_filename: existing.filename,
            });
        }
        modifiers.push("duplicate_file");
    }

    // Pass 1 review G2 H6 — transaction-bound profile resolution.
    let (profile, _info) = resolve_csv_profile(
        &mut *tx,
        pool,
        current_user.company_id,
        fields.bank_profile_id,
        &fields.filename,
    )
    .await?;

    // Story 27-3 (#626) — empreinte d'aperçu comparée sur le profil lu DANS la
    // transaction, celui-là même qui sert au parse ci-dessous : aucune fenêtre
    // entre la comparaison et l'usage. Les refus qui précèdent (doublon de
    // fichier non confirmé, profil introuvable) restent prioritaires.
    crate::routes::bank_import_fingerprint::check_preview_fingerprint(
        fields.preview_fingerprint.as_deref(),
        &crate::routes::bank_import_fingerprint::preview_fingerprint(
            current_user.company_id,
            bank_account,
            &file_hash,
            crate::routes::bank_import_fingerprint::FingerprintFormat::Csv,
            Some(&profile),
        ),
    )?;

    let csv_profile = db_profile_to_csv_profile(&profile)?;

    // Story 8-3 — `parse_csv_collect` retourne `ParseCsvOutcome`. Le
    // partial commit est autorisé via `confirmPartialImport=true`.
    // EncodingMismatch wiring 8-2 H7 préservé.
    let outcome = parse_csv_collect(&fields.file_bytes, &csv_profile);

    let outcome = match outcome {
        ParseCsvOutcome::HardFailure(kesh_import::CsvError::EncodingMismatch { .. })
            if fields.confirm_encoding_mismatch =>
        {
            modifiers.push("encoding_mismatch");
            let mut forced = csv_profile.clone();
            forced.encoding = None;
            parse_csv_collect(&fields.file_bytes, &forced)
        }
        other => other,
    };

    // Story 27-2 (#624) : contrôle de devise dans CHACUN des deux bras,
    // et dans le bras partiel AVANT `confirm_partial_import` — on ne demande
    // pas de confirmer des lignes pour refuser ensuite le fichier.
    let stmt = match outcome {
        ParseCsvOutcome::AllValid(s) => {
            if let Some(c) = unsupported_currency(&s)? {
                return Err(AppError::BankImportUnsupportedCurrency(c));
            }
            s
        }
        ParseCsvOutcome::PartialFailure {
            valid,
            errors,
            total_errors,
            truncated,
        } => {
            if let Some(c) = unsupported_currency(&valid)? {
                return Err(AppError::BankImportUnsupportedCurrency(c));
            }
            if !fields.confirm_partial_import {
                return Err(AppError::BankCsvParsePartialFailure {
                    lines: errors.into_iter().map(csv_line_error_to_payload).collect(),
                    total_errors,
                    truncated,
                    reason: None,
                });
            }
            // AC #16 — partial commit avec 0 lignes valides → reject 422
            // discriminant `reason = "no_valid_lines_to_commit"`.
            if valid.transactions.is_empty() {
                return Err(AppError::BankCsvParsePartialFailure {
                    lines: errors.into_iter().map(csv_line_error_to_payload).collect(),
                    total_errors,
                    truncated,
                    reason: Some("no_valid_lines_to_commit"),
                });
            }
            modifiers.push("partial");
            details_extra.insert(
                "partial_invalid_lines".into(),
                serde_json::json!(errors.len()),
            );
            details_extra.insert(
                "partial_total_errors".into(),
                serde_json::json!(total_errors),
            );
            details_extra.insert("partial_truncated".into(), serde_json::json!(truncated));
            valid
        }
        ParseCsvOutcome::HardFailure(e) => return Err(map_csv_error(e)),
    };

    // #2372 — opérations écartées pour leur état : comptées, tracées ; s'il ne
    // reste rien, il n'y a pas d'import.
    if stmt.transactions.is_empty() {
        return Err(AppError::BankCsvEmptyFile {
            reason: "all_rows_set_aside".into(),
        });
    }
    *set_aside = stmt.set_aside.total;
    if *set_aside > 0 {
        details_extra.insert("rows_set_aside".into(), serde_json::json!(*set_aside));
    }

    let imported_at = chrono::Utc::now().naive_utc();
    let (draft, tx_drafts): (BankImportDraft, Vec<BankTransactionDraft>) =
        core_bank_imports::from_imported(
            &stmt,
            fields.bank_account_id,
            current_user.company_id,
            file_hash.clone(),
            fields.filename.clone(),
            imported_at,
            current_user.user_id,
        )
        .map_err(|e| AppError::Database(e.into_db_error_or_internal()))?;

    // Story 8-3 — détection ligne-par-ligne (FR43 partie 2). M1 (Pass 1
    // review) — find_in_dedup_window via `&mut *tx` au lieu de
    // `&state.pool` (alignement modèle spec L11).
    //
    // M9 (Pass 1 review) + F5 (Pass 3 review) — defensive guard : si
    // `parse_csv_collect` retourne PartialFailure { valid: empty }, la
    // sentinel `empty_valid_sentinel_date()` (= `NaiveDate::MIN`,
    // jamais une date bancaire réelle) atterrit dans draft.period_from.
    // Le check `valid.transactions.is_empty()` plus haut a déjà rejeté
    // ce cas avec `reason = "no_valid_lines_to_commit"`.
    //
    // L-1 (Pass 2 review) — debug_assert seul ne fire qu'en debug.
    // En release, si l'invariant venait à être cassé par un futur
    // refactor, le runtime guard ci-dessous court-circuite vers
    // `Vec::new()`. La sentinel = `NaiveDate::MIN` est garantie
    // unique (aucune transaction bancaire ne peut avoir cette date)
    // donc le guard ne crée pas de bypass dedup pour des données
    // légitimes.
    let sentinel = kesh_import::empty_valid_sentinel_date();
    debug_assert_ne!(
        draft.period_from, sentinel,
        "M9: période sentinel ne doit pas atteindre find_in_dedup_window"
    );
    let existing = if draft.period_from == sentinel {
        // Garde runtime L-1 — defense-in-depth.
        Vec::new()
    } else {
        bank_transactions::find_in_dedup_window(
            &mut *tx,
            current_user.company_id,
            fields.bank_account_id,
            draft.period_from,
            draft.period_to,
        )
        .await?
    };
    // CSV : aucune lecture ancienne (#819 ne touche que le CAMT).
    let DetectedLines {
        duplicates: duplicate_lines,
        uncertain,
    } = detect_duplicate_lines_for_imported(
        &stmt.transactions,
        fields.bank_account_id,
        &existing,
        &OldReadings::default(),
    );
    note_uncertain_lines(&uncertain, &mut details_extra);

    // M5 (Pass 1 review) — invariant d'alignement positionnel ; cf. CAMT path.
    debug_assert_eq!(
        tx_drafts.len(),
        stmt.transactions.len(),
        "M5 alignement: tx_drafts.len() doit == stmt.transactions.len()"
    );

    let (final_drafts, final_count) =
        apply_duplicate_lines_filter(tx_drafts, &duplicate_lines, fields.confirm_duplicate_lines);
    if !duplicate_lines.is_empty() {
        match fields.confirm_duplicate_lines {
            ConfirmDuplicateLines::Skip => {
                modifiers.push("duplicate_lines_skipped");
                details_extra.insert(
                    "duplicate_lines_skipped".into(),
                    serde_json::json!(duplicate_lines.len()),
                );
            }
            ConfirmDuplicateLines::Import => {
                modifiers.push("duplicate_lines_imported");
                details_extra.insert(
                    "duplicate_lines_imported".into(),
                    serde_json::json!(duplicate_lines.len()),
                );
            }
        }
    }

    let new_import = NewBankImport {
        company_id: draft.company_id,
        bank_account_id: draft.bank_account_id,
        filename: draft.filename,
        file_hash: draft.file_hash,
        source_format: BankImportSourceFormat::Csv,
        statement_id: None,
        period_from: draft.period_from,
        period_to: draft.period_to,
        opening_balance: draft.opening_balance.map(|m| m.amount()),
        closing_balance: draft.closing_balance.map(|m| m.amount()),
        transaction_count: final_count,
        imported_by_user_id: draft.imported_by_user_id,
    };
    let new_txs: Vec<NewBankTransaction> = final_drafts
        .into_iter()
        .map(|d| NewBankTransaction {
            company_id: current_user.company_id,
            bank_account_id: fields.bank_account_id,
            booking_date: d.booking_date,
            value_date: d.value_date,
            amount: d.amount.amount(),
            currency: d.currency,
            reference: d.reference,
            details: d.details,
            end_to_end_id: d.end_to_end_id,
            transaction_id: d.transaction_id,
            counterparty_iban: d.counterparty_iban,
            counterparty_name: d.counterparty_name,
            counterparty_email: None,
            provider_type: None,
        })
        .collect();

    let (mut tx, header) = create_import_or_roll_back(tx, new_import, new_txs).await?;

    insert_canonical_audit_log(
        &mut tx,
        ImportAuditAction::Created,
        current_user.user_id,
        current_user.api_key_id,
        header.id,
        &header.filename,
        header.transaction_count,
        "CSV",
        modifiers,
        details_extra,
        Some(&profile),
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;

    Ok(header)
}

#[cfg(test)]
mod import_create_error_tests {
    use super::*;

    /// T-a47 (Story 28-4a, AC6-bis) — l'auxiliaire des deux appels :
    /// archivé (`NotFound` au dépôt) → `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` ;
    /// clos → `409 BANK_ACCOUNT_CLOSED` (par `From`).
    #[test]
    fn import_create_error_apparie_l_archive_et_laisse_passer_le_clos() {
        assert!(matches!(
            import_create_error(DbError::NotFound),
            AppError::BankAccountNotFound
        ));
        assert!(matches!(
            import_create_error(DbError::BankAccountClosed { bank_account_id: 7 }),
            AppError::Database(DbError::BankAccountClosed { bank_account_id: 7 })
        ));
        assert!(matches!(
            import_create_error(DbError::OptimisticLockConflict),
            AppError::Database(DbError::OptimisticLockConflict)
        ));
    }
}

#[cfg(test)]
mod legacy_alias_tests {
    use super::*;

    const IBAN: &str = "CH4431999123000889012";

    /// Un relevé v04 synthétique : l'IBAN et chaque `Ntry` sont fournis tels
    /// qu'écrits dans le XML (entités, CDATA). Montants et noms inventés.
    fn camt(iban_xml: &str, entries: &[&str]) -> Vec<u8> {
        let ntries: String = entries.concat();
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04">
  <BkToCstmrStmt>
    <Stmt>
      <Id>ALIAS-819</Id>
      <FrToDt><FrDtTm>2026-10-01T00:00:00</FrDtTm><ToDtTm>2026-10-31T23:59:59</ToDtTm></FrToDt>
      <Acct><Id><IBAN>{iban_xml}</IBAN></Id><Ccy>CHF</Ccy></Acct>
      {ntries}
    </Stmt>
  </BkToCstmrStmt>
</Document>
"#
        )
        .into_bytes()
    }

    fn entry(date_xml: &str, ref_xml: &str) -> String {
        format!(
            r#"<Ntry><Amt Ccy="CHF">10.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>{date_xml}</Dt></BookgDt><NtryRef>{ref_xml}</NtryRef></Ntry>"#
        )
    }

    fn aliases_of(bytes: &[u8]) -> Result<Vec<Option<LegacyLine>>, LegacyRereadFailure> {
        let stmts = parse_camt053(bytes).expect("lecture corrigée");
        let selection = select_statement_by_iban(stmts, IBAN).expect("sélection corrigée");
        legacy_0173_aliases(
            bytes,
            IBAN,
            selection.position,
            &selection.selected.transactions,
            17,
        )
    }

    /// Deux `Stmt` du même compte : le premier à IBAN à référence de caractère, que
    /// seule la lecture corrigée lui reconnaît ; le second à IBAN simple.
    fn two_statements(first: &[&str], second: &[&str]) -> Vec<u8> {
        two_statements_with("CH44&#51;1999123000889012", first, second)
    }

    /// Deux `Stmt` : le premier à l'IBAN écrit tel que donné, le second à IBAN simple.
    fn two_statements_with(first_iban: &str, first: &[&str], second: &[&str]) -> Vec<u8> {
        let stmt_of = |iban: &str, entries: &[&str]| {
            let doc = String::from_utf8(camt(iban, entries)).unwrap();
            let from = doc.find("<Stmt>").unwrap();
            let to = doc.find("</Stmt>").unwrap() + "</Stmt>".len();
            doc[from..to].to_string()
        };
        let (a, b) = (stmt_of(first_iban, first), stmt_of(IBAN, second));
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04">
  <BkToCstmrStmt>{a}{b}</BkToCstmrStmt>
</Document>
"#
        )
        .into_bytes()
    }

    /// AC-1.6 — l'alias n'est passé que s'il diffère de la clé neuve : une
    /// ligne à entité en reçoit un (la clé de la 0.17.3, « co »), une ligne
    /// sans entité aucun.
    #[test]
    fn alias_only_for_a_line_whose_key_changes_819() {
        let bytes = camt(
            IBAN,
            &[
                &entry("2026-10-10", "REF &amp; Co"),
                &entry("2026-10-11", "PLAIN-2"),
            ],
        );
        let aliases = aliases_of(&bytes).expect("relecture");
        assert_eq!(aliases.len(), 2);
        let alias = aliases[0].as_ref().expect("alias de la ligne à entité");
        assert_eq!(alias.key().reference_normalized, "co");
        assert_eq!(aliases[1], None, "ligne sans entité : aucun alias");
    }

    /// AC-R1 — la lecture héritée échoue (date en CDATA, lue vide).
    #[test]
    fn refusal_when_the_legacy_reading_fails_922() {
        let bytes = camt(IBAN, &[&entry("<![CDATA[2026-10-10]]>", "REF &amp; Co")]);
        assert!(kesh_import::camt053::parse_legacy_0173(&bytes).is_err());
        assert_eq!(aliases_of(&bytes), Err(LegacyRereadFailure::Reading));
    }

    /// AC-R2 — la sélection héritée échoue (IBAN à référence de caractère, lu tronqué
    /// en 0.17.3).
    #[test]
    fn refusal_when_the_legacy_selection_fails_922() {
        let bytes = camt(
            "CH44&#51;1999123000889012",
            &[&entry("2026-10-10", "REF &amp; Co")],
        );
        assert!(kesh_import::camt053::parse_legacy_0173(&bytes).is_ok());
        assert!(matches!(
            parse_camt053(&bytes),
            Ok(stmts) if stmts[0].account_iban == IBAN
        ));
        assert_eq!(aliases_of(&bytes), Err(LegacyRereadFailure::Selection));
    }

    /// AC-R3 — la branche existe : deux relevés du même IBAN, trois lignes contre deux.
    #[test]
    fn line_count_branch_is_reachable_922() {
        let (a, b, c) = (
            entry("2026-10-10", "A"),
            entry("2026-10-11", "B"),
            entry("2026-10-12", "C"),
        );
        let bytes = two_statements(&[&a, &b, &c], &[&a, &b]);
        assert_eq!(aliases_of(&bytes), Err(LegacyRereadFailure::LineCount));
    }

    /// AC-R4 — dans le **même** relevé : une date de comptabilisation ou un montant que
    /// la lecture héritée lit autrement.
    #[test]
    fn misaligned_within_the_same_statement_922() {
        let a = entry("2026-10-10", "A");
        let cut_date = entry("&#x32;026-10-11", "B");
        assert_eq!(
            aliases_of(&camt(IBAN, &[&a, &cut_date])),
            Err(LegacyRereadFailure::Misaligned)
        );
        let cut_amount = entry("2026-10-11", "B").replace(">10.00<", ">1&#48;.00<");
        assert_eq!(
            aliases_of(&camt(IBAN, &[&a, &cut_amount])),
            Err(LegacyRereadFailure::Misaligned)
        );
    }

    /// AC-R4 (revue P1, E-1) — les deux lectures choisissent deux relevés, de mêmes
    /// dates et de mêmes montants, dans les deux sens : l'IBAN du premier relevé n'est
    /// celui du compte que pour la lecture corrigée, ou que pour la lecture héritée.
    #[test]
    fn misaligned_when_the_readings_choose_other_statements_922() {
        let (a, other) = (
            entry("2026-10-10", "REF &amp; Co"),
            entry("2026-10-10", "AUTRE"),
        );
        let bytes = two_statements(&[&a], &[&other]);
        assert_eq!(aliases_of(&bytes), Err(LegacyRereadFailure::Misaligned));

        let mirror = format!("XX&#51;{IBAN}");
        let bytes = two_statements_with(&mirror, &[&a], &[&other]);
        assert_eq!(aliases_of(&bytes), Err(LegacyRereadFailure::Misaligned));
    }

    /// Revue P1 (E-3) — un identifiant trop long pour sa colonne a un alias, à sa clé
    /// coupée, même sans aucune entité : c'est celle qu'un serveur sans mode strict a
    /// stockée.
    #[test]
    fn identifier_longer_than_its_column_has_a_cut_alias_915() {
        let long = "x".repeat(300);
        let bytes = camt(IBAN, &[&entry("2026-10-10", &long)]);
        let aliases = aliases_of(&bytes).expect("relecture");
        let alias = aliases[0].as_ref().expect("alias de l'identifiant long");
        assert_eq!(alias.key().reference_normalized, "x".repeat(255));
    }

    /// AC-R8 — un relevé sans ligne n'a rien à vérifier, sa relecture échouerait-elle.
    #[test]
    fn no_refusal_without_lines_922() {
        let bytes = camt("CH44&#51;1999123000889012", &[]);
        assert_eq!(aliases_of(&bytes), Ok(vec![]));
    }

    /// AC-N3 — **aucun relevé du dépôt n'est refusé à tort.** Les fixtures de
    /// `kesh-import` et de l'E2E se rangent en deux classes, par exécution : refusés
    /// par la lecture corrigée (rien à relire), acceptés (la relecture doit aboutir).
    /// Les totaux sont en dur : sans eux, un dossier vide passerait.
    #[test]
    fn every_repository_fixture_rereads_922() {
        /// Relevé au développement de la 33-2 (Change Log) : 19 + 4 fixtures, dont 4
        /// que la lecture corrigée refuse.
        const FIXTURES: usize = 23;
        const ACCEPTED: usize = 19;

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut paths: Vec<std::path::PathBuf> = Vec::new();
        for (dir, prefix) in [
            ("crates/kesh-import/tests/fixtures/camt053", ""),
            ("frontend/tests/e2e/fixtures", "camt053_"),
        ] {
            for entry in std::fs::read_dir(root.join(dir)).expect("dossier de fixtures") {
                let path = entry.expect("entrée").path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                if name.starts_with(prefix) && name.ends_with(".xml") {
                    paths.push(path);
                }
            }
        }
        paths.sort();

        let mut accepted = Vec::new();
        let mut refused = Vec::new();
        for path in &paths {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let bytes = std::fs::read(path).expect("lecture de la fixture");
            let Ok(stmts) = parse_camt053(&bytes) else {
                refused.push(name);
                continue;
            };
            // Revue P1 (B6, E-6) — chaque compte du fichier, non le seul premier.
            let ibans: std::collections::BTreeSet<String> =
                stmts.iter().map(|s| s.account_iban.clone()).collect();
            for iban in ibans {
                let selection = select_statement_by_iban(stmts.clone(), &iban)
                    .expect("sélection par l'IBAN d'un de ses relevés");
                let aliases = legacy_0173_aliases(
                    &bytes,
                    &iban,
                    selection.position,
                    &selection.selected.transactions,
                    17,
                );
                assert!(
                    aliases.is_ok(),
                    "{name}, {iban} refusé à tort : {aliases:?}"
                );
            }
            accepted.push(name);
        }

        assert_eq!(
            accepted.len() + refused.len(),
            FIXTURES,
            "{accepted:?} {refused:?}"
        );
        assert_eq!(accepted.len(), ACCEPTED, "refusés : {refused:?}");
        assert_eq!(
            refused,
            [
                "v04_latin1.xml",
                "v04_latin1_hors_texte.xml",
                "v04_truncated.xml",
                "v04_truncated_after_stmt_close.xml",
            ]
        );
        for named in ["v04_multi_stmt.xml", "v04_characterization.xml"] {
            assert!(
                accepted.iter().any(|n| n == named),
                "{named} : {accepted:?}"
            );
        }
    }
}

#[cfg(test)]
mod file_hash_tests {
    use super::*;

    /// Empreinte de `frontend/tests/e2e/fixtures/camt053_v04_minimal.xml`,
    /// relevée par `sha256sum` le 2026-10-30 (Story v017-1).
    const MINIMAL_SHA256: &str = "83b03aedf3b2a1cc7745a59c3f93cd565c2d8d9fc3bb00c88d0c5ebdaa3e6eaa";

    /// AC10 (Story v017-1, #789) — l'empreinte anti-doublon d'un fichier est le
    /// SHA-256 de ses **octets reçus**, en hexadécimal minuscule. Elle ne passe
    /// pas par le parseur : la montée de quick-xml ne peut pas la changer, et
    /// ce test ne peut pas rougir par elle. Il fixe l'invariant contre une
    /// modification future de `compute_sha256_hex` — qui ferait passer pour
    /// neuf un fichier déjà importé dans des livres tenus.
    #[test]
    fn file_hash_is_sha256_of_received_bytes() {
        let bytes =
            include_bytes!("../../../../frontend/tests/e2e/fixtures/camt053_v04_minimal.xml");
        assert_eq!(compute_sha256_hex(bytes), MINIMAL_SHA256);
    }
}
