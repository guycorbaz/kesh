//! Service d'import du répertoire **inbox** de factures fournisseurs (Story 12-5c, #194).
//!
//! Sur déclenchement manuel (`POST /api/v1/inbox-import`), lit `KESH_INBOX_DIR`,
//! décode le Swiss QR de chaque fichier (12-5b), archive le justificatif
//! (`KESH_DOCUMENTS_DIR`, 12-5b) et crée une facture importée en **staging**
//! (`to_complete`). Le fichier traité avec succès est supprimé de l'inbox, une
//! fois le dossier des documents synchronisé ([`ranger_apres_import`]) ; en
//! échec il est déplacé dans `<inbox>/failed/`.
//!
//! ## Documents sans QR (Story 30-2a, #685)
//! Tout PDF ou image valide entre dans la liste « Documents à traiter », **avec
//! ou sans** QR-code. Le rapport dit, par fichier accepté, `qr` : `present`
//! (données QR stockées), `none` (aucun QR trouvé) ou `unreadable` (QR trouvé
//! mais inexploitable — code d'origine en `qrError` : `INVALID_SPC_PAYLOAD`,
//! `INVALID_IBAN`, `PDF_RENDER_ERROR`, `FIELD_TOO_LONG`,
//! `QR_AMOUNT_OUT_OF_RANGE`). Un document `none` ou `unreadable` entre sans
//! aucune donnée QR (l'IBAN et la référence de la facture se saisissent à la
//! main à sa création, Story 30-2b).
//! Restent des échecs `failed[]` : type
//! hors liste blanche ou octets incohérents, image non décodable, taille, lien
//! symbolique, doublon, erreur de lecture.
//!
//! ## Pattern batch (CLAUDE.md, §FailedProposal)
//! Retourne `{ accepted, failed, skipped, truncatedAt, warnings }` avec **HTTP
//! 200** : aucune erreur per-fichier n'escalade en `AppError` global. Les seules
//! `AppError` globales sont les exceptions amont : `401/403` (RBAC), `409`
//! ([`AppError::InboxImportAlreadyRunning`]), `500` (catastrophe DB/IO).
//!
//! ## Un rapport qui nomme chaque fichier (Story 34-9, #969, #974)
//! - Toute entrée `failed[]` porte `details.movedTo`, le nom sous lequel le
//!   fichier a été rangé dans `failed/` ([`move_to_failed`]), **fusionné** aux
//!   autres champs de `details` (`FILE_TOO_LARGE` garde `byteSize`, `maxBytes`).
//! - Un fichier impossible à **lire ou à enregistrer**, ou le doublon d'un document dont
//!   la copie archivée manque ou est altérée, porte aussi `keepFile: true`
//!   (Story 120-7c) : l'écran dit de garder le fichier déposé.
//! - Un `DUPLICATE` nomme le document déjà importé ([`duplicate_details`]) :
//!   `existingDocumentId`, `existingStatus`, `supplierInvoiceId`. Aux deux sites
//!   de **course** (réactivation manquée, `UNIQUE` à l'`INSERT`), le document est
//!   **relu** par son empreinte après le `rollback` : l'état lu avant la course
//!   serait périmé.
//! - Un fichier non traité sort en `skipped[]` (`{ fileName, reason }`,
//!   [`SkipReason`]) ; la limite de fichiers atteinte, en `truncatedAt`.
//!   `warnings[]` garde ses messages en français pour les clients d'API
//!   existants (déprécié) ; l'écran ne l'affiche plus. L'agrégation est une
//!   fonction pure, [`push_outcome`] et [`mark_truncated`].
//!
//! ## Verrou de run (F6, Option A)
//! `GET_LOCK` MariaDB sur une **connexion dédiée** (`pool.acquire()`) tenue
//! pendant tout le run, relâchée par `RELEASE_LOCK` sur la même connexion. Pas
//! d'impact sur `AppState` ni sur les ~33 call-sites de tests (vs Option B
//! `AtomicBool`). La clé de verrou est **namespacée par base de données**
//! (`kesh_inbox_import:{db}`) : en prod (une seule base = un seul inbox physique)
//! la sérialisation est totale ; en test (`#[sqlx::test]` → base isolée) deux
//! tests parallèles n'interfèrent pas.
//!
//! ## Limitation L8 — inbox non partitionné par tenant (Issue #199)
//! `KESH_INBOX_DIR` est un répertoire **global unique** par instance. Chaque
//! fichier est stagé sous le `company_id` du Comptable qui déclenche l'import
//! (puis supprimé de l'inbox au succès). Sur une instance **multi-tenant**, le
//! premier Comptable à importer réclamerait tous les fichiers présents pour sa
//! company. **Sans impact** pour le déploiement cible mono-PME-par-NAS (choix
//! design assumé, umbrella F-NEW-3). Partitionnement par company = follow-up
//! v0.4-milestone (Issue #199) si un déploiement multi-tenant réel apparaît.

use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use crate::config::Config;
use crate::document_storage::{self, RestoreOutcome, mime_for_ext};
use crate::errors::AppError;
use crate::qr_decode::{self, DecodeConfig, DecodeError};
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::imported_supplier_invoice::{
    ImportedSupplierInvoice, NewImportedSupplierInvoice, QrColumns, check_scanned_fits_columns,
};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{audit_log, imported_supplier_invoices};
use kesh_qrbill::ScannedQrBill;

// --- Catalogue des `error_code` per-fichier (constantes canoniques) ----------
//
// Story 30-2a : `NO_QR_CODE_FOUND` n'existe plus (un document sans QR est
// accepté) ; `INVALID_SPC_PAYLOAD`, `INVALID_IBAN`, `PDF_RENDER_ERROR` et
// `FIELD_TOO_LONG` ne sortent plus en `failed[]` mais en `qrError` d'un
// document accepté — sauf `INVALID_SPC_PAYLOAD` et `FIELD_TOO_LONG`, gardés
// comme codes des deux filets de l'`INSERT`.

const ERR_UNSUPPORTED_FILE_TYPE: &str = "UNSUPPORTED_FILE_TYPE";
const ERR_FILE_TOO_LARGE: &str = "FILE_TOO_LARGE";
const ERR_SYMLINK_REJECTED: &str = "SYMLINK_REJECTED";
const ERR_DUPLICATE: &str = "DUPLICATE";
const ERR_INVALID_SPC_PAYLOAD: &str = "INVALID_SPC_PAYLOAD";
const ERR_INVALID_IBAN: &str = "INVALID_IBAN";
const ERR_PDF_RENDER_ERROR: &str = "PDF_RENDER_ERROR";
const ERR_FILE_READ_ERROR: &str = "FILE_READ_ERROR";
const ERR_FIELD_TOO_LONG: &str = "FIELD_TOO_LONG";

/// Extensions acceptées (liste blanche, AC3 step 4).
const ALLOWED_EXT: [&str; 4] = ["pdf", "png", "jpg", "jpeg"];

/// Délai inter-lecture du check de stabilité (AC3 step 3). Court : un fichier en
/// cours d'écriture (copie inbox) verra sa taille/mtime bouger sur cet intervalle.
const STABILITY_DELAY: std::time::Duration = std::time::Duration::from_millis(25);

// --- Rapport batch -----------------------------------------------------------

/// Rapport d'un run d'import (`{ accepted, failed, skipped, truncatedAt,
/// warnings }`, HTTP 200).
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxImportReport {
    pub accepted: Vec<AcceptedFile>,
    pub failed: Vec<FailedFile>,
    /// Story 34-9 (#974) — fichiers ni importés ni déplacés, avec leur motif.
    pub skipped: Vec<SkippedFile>,
    /// Story 34-9 (#974) — la limite de fichiers par import, quand elle a été
    /// atteinte (`null` sinon) : les fichiers au-delà restent dans le dossier.
    pub truncated_at: Option<usize>,
    /// Messages lisibles, en français, des fichiers non traités et de la
    /// troncature. ⚠️ **Déprécié** (Story 34-9, #974) au profit de `skipped` et
    /// `truncatedAt` : gardé, inchangé, pour les clients d'API existants.
    pub warnings: Vec<String>,
}

/// Story 34-9 (#974) — un fichier non traité : laissé ou disparu, jamais
/// déplacé dans `failed/`.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedFile {
    pub file_name: String,
    pub reason: SkipReason,
}

/// Story 34-9 (#974) — pourquoi un fichier n'a pas été traité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum SkipReason {
    /// En cours d'écriture (taille ou date changée pendant le délai de
    /// stabilité) : laissé en place, repris au passage suivant.
    #[serde(rename = "UNSTABLE")]
    Unstable,
    /// Disparu pendant le traitement (course avec un outil qui le déplace).
    #[serde(rename = "VANISHED")]
    Vanished,
}

/// Fichier importé avec succès (staging créé ou `discarded` réactivée).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedFile {
    pub imported_supplier_invoice_id: i64,
    pub file_name: String,
    /// Story 30-2a — ce que le document apporte de son QR.
    pub qr: QrStatus,
    /// Code du QR inexploitable, seulement quand `qr` vaut `unreadable`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_error: Option<&'static str>,
    /// Story 120-7c — le nom sous lequel le fichier déposé est **gardé** dans
    /// `failed/`, seulement quand le dossier des documents n'a pas pu être
    /// synchronisé ([`ranger_apres_import`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved_to: Option<String>,
}

/// Story 30-2a (AC1, AC2) — état du QR d'un document accepté, au rapport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum QrStatus {
    /// QR lu et stocké : la ligne porte ses données.
    #[serde(rename = "present")]
    Present,
    /// Aucun QR trouvé : la ligne n'a aucune donnée QR.
    #[serde(rename = "none")]
    Absent,
    /// QR trouvé mais inexploitable : la ligne n'a aucune donnée QR, et le
    /// rapport porte le code d'origine (`qrError`).
    #[serde(rename = "unreadable")]
    Unreadable,
}

/// Échec per-fichier (identifiant business = `file_name`, jamais d'index positionnel).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedFile {
    pub file_name: String,
    pub error_code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// Issue du traitement d'un fichier. Le disposal inbox (suppression succès /
/// déplacement `failed/`) est fait **dans** `process_one_file` ; ce type ne porte
/// que la ligne de rapport à agréger.
enum FileOutcome {
    Accepted {
        id: i64,
        qr: QrStatus,
        qr_error: Option<&'static str>,
        moved_to: Option<String>,
    },
    Failed {
        error_code: &'static str,
        details: Option<serde_json::Value>,
    },
    /// Fichier non traité : instable (laissé en place, retenté au prochain run)
    /// ou disparu. Le message de `warnings[]` se compose à l'agrégation
    /// ([`push_outcome`]), un par fichier.
    Skipped(SkipReason),
}

/// Story 34-9 (AC-3, P3-9-1) — range l'issue d'un fichier dans le rapport.
/// Fonction pure, appelée par la boucle de [`process_inbox`] et testée seule :
/// un fichier non traité va à `skipped[]` **et** à `warnings[]` (message en
/// français, gardé pour les clients d'API).
fn push_outcome(report: &mut InboxImportReport, file_name: String, outcome: FileOutcome) {
    match outcome {
        FileOutcome::Accepted {
            id,
            qr,
            qr_error,
            moved_to,
        } => report.accepted.push(AcceptedFile {
            imported_supplier_invoice_id: id,
            file_name,
            qr,
            qr_error,
            moved_to,
        }),
        FileOutcome::Failed {
            error_code,
            details,
        } => report.failed.push(FailedFile {
            file_name,
            error_code,
            details,
        }),
        FileOutcome::Skipped(reason) => {
            report.warnings.push(match reason {
                SkipReason::Unstable => format!(
                    "Fichier « {file_name} » en cours d'écriture — ignoré ce tour, relancez l'import."
                ),
                SkipReason::Vanished => format!(
                    "Fichier « {file_name} » disparu pendant le traitement (race) — ignoré ce tour."
                ),
            });
            report.skipped.push(SkippedFile { file_name, reason });
        }
    }
}

/// Story 34-9 (#974) — la limite de fichiers par import est atteinte : un SEUL
/// message de troncature (borné), pas un par fichier excédentaire, et
/// `truncatedAt`.
fn mark_truncated(report: &mut InboxImportReport, limit: usize) {
    report.truncated_at = Some(limit);
    report.warnings.push(format!(
        "Limite de {limit} fichiers par import atteinte — relancez l'import pour traiter le reste."
    ));
}

/// Story 34-9 (AC-1) — le `details` d'un doublon : le document déjà importé,
/// son état, et sa facture (`null` s'il n'en a pas). Une seule définition pour
/// les trois sites du doublon. `None` (document introuvable à la relecture) ne
/// laisse que `movedTo`.
fn duplicate_details(existing: Option<&ImportedSupplierInvoice>) -> Option<serde_json::Value> {
    existing.map(|e| {
        serde_json::json!({
            "existingDocumentId": e.id,
            "existingStatus": e.status,
            "supplierInvoiceId": e.supplier_invoice_id,
        })
    })
}

/// Story 120-7c — [`duplicate_details`], plus `keepFile` quand la copie archivée
/// du document manque ou est altérée : le fichier déposé est alors peut-être la
/// seule copie saine, l'écran dit de le garder. Rien n'est réparé d'office : seul
/// un document retiré de la liste l'est, à sa réactivation.
fn details_du_doublon(
    documents_root: &Path,
    existing: Option<&ImportedSupplierInvoice>,
) -> Option<serde_json::Value> {
    let mut details = duplicate_details(existing)?;
    let intacte = existing.is_some_and(|e| {
        document_storage::document_is_intact(documents_root, &e.storage_path, &e.file_hash)
    });
    if !intacte {
        tracing::warn!(
            "inbox import: doublon d'un document dont le fichier archivé manque ou est altéré"
        );
        details["keepFile"] = serde_json::Value::Bool(true);
    }
    Some(details)
}

/// Story 34-9 (AC-1, C-e342-10) — relit le document d'un doublon par son
/// empreinte, **hors transaction**, après le `rollback` d'une course : l'état lu
/// avant la course serait périmé. Une erreur de relecture n'abat pas l'import
/// (le fichier n'est pas encore rangé) : elle est journalisée, et la ligne du
/// rapport dit « déjà importé » sans lien.
async fn reread_duplicate(
    pool: &MySqlPool,
    company_id: i64,
    file_hash: &str,
) -> Option<ImportedSupplierInvoice> {
    match imported_supplier_invoices::find_by_company_hash(pool, company_id, file_hash).await {
        Ok(found) => found,
        Err(e) => {
            tracing::warn!("inbox import: relecture du doublon impossible: {e}");
            None
        }
    }
}

// --- Entrée publique : run avec verrou ---------------------------------------

/// Exécute un run d'import complet sous verrou de run (F6). Renvoie le rapport
/// batch (HTTP 200) ou une `AppError` globale (409 si déjà en cours, 500 catastrophe).
pub async fn run_inbox_import(
    pool: &MySqlPool,
    config: &Config,
    company_id: i64,
    // Story 25-1b — l'acteur descend jusqu'à l'insertion : la chaîne ne
    // transportait que `company_id`, et une pièce entrait dans le système sans
    // que rien ne dise par qui.
    user_id: i64,
    actor_api_key_id: Option<i64>,
) -> Result<InboxImportReport, AppError> {
    // (1) Connexion dédiée tenue pendant tout le run (GET_LOCK est lié à la
    //     connexion qui l'acquiert — JAMAIS via pool.execute() qui recyclerait
    //     la connexion et fuiterait le verrou).
    let mut lock_conn = pool.acquire().await.map_err(|e| {
        AppError::Internal(format!("inbox import: acquisition connexion verrou: {e}"))
    })?;
    // Story v017-5 (#854, AC-6-bis) — la connexion du verrou est FERMÉE à sa
    // restitution, jamais rendue au pool. Quand le client (ou un proxy) abandonne
    // la requête, hyper abandonne ce futur à son prochain `await` : le
    // `RELEASE_LOCK` du point (2) n'est jamais exécuté. Avant la 0.17.4, une
    // connexion rendue au pool gardait alors le verrou dans sa session —
    // jusqu'à dix minutes d'inactivité (`idle_timeout` par défaut de `sqlx`), ou
    // jusqu'à trente minutes après sa création si elle resservait
    // (`max_lifetime`) ; l'import suivant répondait 409, ou 200 en reprenant la
    // même session (verrou ré-entrant) sans la libérer. Depuis la 0.17.4
    // (#842), le pool de production rend tout verrou au retour d'une connexion
    // (`kesh_db::pool::avec_remise_a_zero_de_session`) ; la fermeture reste, en
    // défense en profondeur : la connexion du verrou n'est jamais réutilisée,
    // quel que soit le pool qu'on lui passe (un pool de test, sans crochet).
    // Fermée, la session s'achève et MariaDB rend le verrou. Coût : une
    // connexion neuve par import.
    lock_conn.close_on_drop();

    let db_name: Option<String> = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&mut *lock_conn)
        .await
        .map_err(|e| AppError::Internal(format!("inbox import: SELECT DATABASE(): {e}")))?;
    let lock_key = format!("kesh_inbox_import:{}", db_name.unwrap_or_default());

    // GET_LOCK(key, 0) : 1 = acquis, 0 = déjà tenu (timeout immédiat), NULL = erreur.
    let acquired: Option<i64> = sqlx::query_scalar("SELECT GET_LOCK(?, 0)")
        .bind(&lock_key)
        .fetch_one(&mut *lock_conn)
        .await
        .map_err(|e| AppError::Internal(format!("inbox import: GET_LOCK: {e}")))?;
    match acquired {
        Some(1) => {}                                               // verrou acquis
        Some(_) => return Err(AppError::InboxImportAlreadyRunning), // 0 = déjà tenu
        None => {
            // NULL = erreur interne MariaDB sur le verrou (jamais « déjà en cours »).
            return Err(AppError::Internal(
                "inbox import: GET_LOCK a retourné NULL (erreur verrou MariaDB)".into(),
            ));
        }
    }

    // (2) Traitement : on capture le résultat puis on relâche TOUJOURS le verrou
    //     (succès comme erreur) sur la même connexion avant de la rendre au pool.
    let result = process_inbox(pool, config, company_id, user_id, actor_api_key_id).await;

    let _ = sqlx::query("SELECT RELEASE_LOCK(?)")
        .bind(&lock_key)
        .execute(&mut *lock_conn)
        .await;
    drop(lock_conn);

    result
}

// --- Boucle de traitement ----------------------------------------------------

/// `create_dir_all` puis `canonicalize` (la racine peut être un symlink NAS
/// `/data`→`/volume1` — l'anti-traversal compare des chemins canonicalisés, AC1).
pub(crate) fn ensure_canonical_dir(dir: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    std::fs::canonicalize(dir)
}

async fn process_inbox(
    pool: &MySqlPool,
    config: &Config,
    company_id: i64,
    user_id: i64,
    actor_api_key_id: Option<i64>,
) -> Result<InboxImportReport, AppError> {
    let inbox_root = ensure_canonical_dir(&config.inbox_dir)
        .map_err(|e| AppError::Internal(format!("inbox import: racine inbox: {e}")))?;
    let documents_root = ensure_canonical_dir(&config.documents_dir)
        .map_err(|e| AppError::Internal(format!("inbox import: racine documents: {e}")))?;

    // `failed/` créé une fois avant la boucle (plus robuste qu'à la volée).
    let failed_dir = inbox_root.join("failed");
    let failed_dir = ensure_canonical_dir(failed_dir.to_string_lossy().as_ref())
        .map_err(|e| AppError::Internal(format!("inbox import: dossier failed/: {e}")))?;

    let entries = std::fs::read_dir(&inbox_root)
        .map_err(|e| AppError::Internal(format!("inbox import: lecture inbox: {e}")))?;

    let mut report = InboxImportReport::default();
    let mut processed = 0usize;
    let mut truncated = false;

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue, // entrée disparue en race → ignorée silencieusement
        };
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        // Story 120-7a (#2284) — le nom brut reste celui des chemins (lecture,
        // `failed/`, extension) ; le nom nettoyé va à tout ce qui s'enregistre
        // ou se rend. Le repli ne sert qu'à un nom sans rien de lisible, dont
        // l'« extension » ne l'est pas non plus : toujours `bin`.
        let nom = document_storage::nom_de_la_piece(Some(&file_name), "bin");

        // (0) Filtrage type d'entrée : ni fichier régulier ni symlink → ignoré
        //     silencieusement (répertoire dont `failed/`, socket, FIFO, device).
        let sym_meta = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => continue, // disparue en race
        };
        let ft = sym_meta.file_type();
        if !ft.is_file() && !ft.is_symlink() {
            continue;
        }

        // Cap MAX_FILES_PER_RUN : ne compte que les candidats (post-filtrage type).
        if processed >= config.inbox_max_files_per_run {
            truncated = true;
            break;
        }
        processed += 1;

        let outcome = process_one_file(
            pool,
            config,
            &inbox_root,
            &documents_root,
            &failed_dir,
            company_id,
            user_id,
            actor_api_key_id,
            &path,
            &file_name,
            &nom,
            &sym_meta,
        )
        .await?;
        push_outcome(&mut report, nom, outcome);
    }

    if truncated {
        mark_truncated(&mut report, config.inbox_max_files_per_run);
    }

    Ok(report)
}

/// Traite un fichier inbox de bout en bout et **dispose** du fichier (suppression
/// au succès / déplacement `failed/` à l'échec). Ne renvoie `Err(AppError)` que
/// pour une **catastrophe** (DB non-classifiable, IO de disposal) — tout le reste
/// est encapsulé en `FileOutcome::Failed` (HTTP 200).
///
/// `file_name` est le nom réel, pour les chemins et l'extension ; `nom`, le même
/// nettoyé, pour ce qui s'enregistre (Story 120-7a, #2284).
#[allow(clippy::too_many_arguments)]
async fn process_one_file(
    pool: &MySqlPool,
    config: &Config,
    inbox_root: &Path,
    documents_root: &Path,
    failed_dir: &Path,
    company_id: i64,
    user_id: i64,
    actor_api_key_id: Option<i64>,
    path: &Path,
    file_name: &str,
    nom: &str,
    sym_meta: &std::fs::Metadata,
) -> Result<FileOutcome, AppError> {
    // (1) Symlink rejeté (jamais suivi/ouvert).
    if sym_meta.file_type().is_symlink() {
        return dispose_failed(
            path,
            failed_dir,
            file_name,
            &random_suffix(),
            ERR_SYMLINK_REJECTED,
            None,
        );
    }

    // (2) Taille via stat (PAS de lecture du contenu) — anti-DoS mémoire.
    if sym_meta.len() > config.inbox_max_file_bytes {
        return dispose_failed(
            path,
            failed_dir,
            file_name,
            &random_suffix(),
            ERR_FILE_TOO_LARGE,
            Some(
                serde_json::json!({ "byteSize": sym_meta.len(), "maxBytes": config.inbox_max_file_bytes }),
            ),
        );
    }

    // (3) Stabilité : taille + mtime identiques sur 2 lectures espacées.
    let len1 = sym_meta.len();
    let mtime1 = sym_meta.modified().ok();
    tokio::time::sleep(STABILITY_DELAY).await;
    let meta2 = match std::fs::metadata(path) {
        Ok(m) => m,
        // `dispose_failed` distingue ENOENT (disparu → skip) d'une autre erreur IO
        // (présent mais illisible → failed FILE_READ_ERROR).
        Err(_) => {
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &random_suffix(),
                ERR_FILE_READ_ERROR,
                None,
            );
        }
    };
    if meta2.len() != len1 || meta2.modified().ok() != mtime1 {
        // Instable : laissé en place, retenté au prochain run (ni accepted ni failed).
        return Ok(FileOutcome::Skipped(SkipReason::Unstable));
    }

    // (4-bis) Anti-TOCTOU symlink : re-vérifier juste avant lecture (le check (1)
    //         et l'ouverture sont séparés). Atténuation sans dépendance `libc`
    //         (O_NOFOLLOW) — risque modéré documenté (inbox semi-contrôlée admin, L6).
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => {
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &random_suffix(),
                ERR_SYMLINK_REJECTED,
                None,
            );
        }
        Ok(_) => {}
        Err(_) => {
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &random_suffix(),
                ERR_FILE_READ_ERROR,
                None,
            );
        }
    }

    // Anti-traversal : le chemin résolu doit rester sous la racine inbox
    // canonicalisée (AC1/AC4). Un fichier dans `failed/` (sous-dossier) est exclu
    // du traitement — il a déjà échoué. Refus défensif si hors racine.
    match std::fs::canonicalize(path) {
        Ok(canon) if !canon.starts_with(inbox_root) || canon.starts_with(failed_dir) => {
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &random_suffix(),
                ERR_FILE_READ_ERROR,
                None,
            );
        }
        Ok(_) => {}
        Err(_) => {
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &random_suffix(),
                ERR_FILE_READ_ERROR,
                None,
            );
        }
    }

    // Lecture du contenu (taille déjà bornée).
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(_) => {
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &random_suffix(),
                ERR_FILE_READ_ERROR,
                None,
            );
        }
    };

    // (4) Type : extension ∈ liste blanche ET magic bytes cohérents.
    let ext = ext_of(file_name);
    let ext_ok = ext
        .as_deref()
        .map(|e| ALLOWED_EXT.contains(&e))
        .unwrap_or(false);
    let ext = ext.unwrap_or_default();
    if !ext_ok || !magic_matches(&ext, &bytes) {
        return dispose_failed(
            path,
            failed_dir,
            file_name,
            &random_suffix(),
            ERR_UNSUPPORTED_FILE_TYPE,
            None,
        );
    }

    // (5) Hash SHA-256 (avant décodage) → court-circuit doublon (AC6).
    let file_hash = sha256_hex(&bytes);
    let disambig = file_hash[..8].to_string();

    match imported_supplier_invoices::find_by_company_hash(pool, company_id, &file_hash).await? {
        Some(existing) if existing.status == "discarded" => {
            // Réactivation `discarded` → `to_complete` (F5). Le justificatif a
            // déjà été archivé (`storage_path` de la row).
            //
            // Story 120-7c (#2283) — le fichier déposé est effacé en fin de
            // branche : la copie archivée est d'abord contrôlée, et rétablie si
            // elle manque ou est altérée. Sans quoi la seule copie saine
            // disparaîtrait. Les octets sont les bons par construction : c'est
            // leur empreinte qui a trouvé la ligne. `restore_document`, non
            // `store_document`, qui nommerait le fichier d'après l'extension
            // reçue (`.jpeg` redéposé en `.jpg`).
            let en_panne = match document_storage::restore_document(
                documents_root,
                &existing.storage_path,
                &bytes[..],
                bytes.len() as u64,
                &file_hash,
            ) {
                Ok(outcome) => {
                    if outcome != RestoreOutcome::AlreadyIntact {
                        tracing::warn!(
                            document_id = existing.id,
                            ?outcome,
                            "inbox import: fichier archivé absent ou altéré, rétabli depuis le \
                             fichier redéposé"
                        );
                    }
                    // Même « intacte », la copie a pu être rétablie par un passage
                    // dont la synchronisation avait échoué.
                    synchronisation_en_panne(document_storage::sync_documents_dir(documents_root))
                }
                Err(e) => {
                    // Rien n'est réactivé et l'original est gardé dans `failed/`.
                    tracing::error!(
                        document_id = existing.id,
                        "inbox import: fichier archivé absent ou altéré, impossible à rétablir \
                         (le fichier redéposé est gardé dans failed/) : {e}"
                    );
                    return dispose_failed(
                        path,
                        failed_dir,
                        file_name,
                        &disambig,
                        ERR_FILE_READ_ERROR,
                        None,
                    );
                }
            };
            // Story 25-1b (AC 3) — la réactivation est un TROISIÈME chemin
            // d'entrée : elle rend `Accepted` sans rien créer. Sans sa trace, la
            // piste garderait `discarded` pour dernière trace d'une pièce
            // redevenue `to_complete` — elle dirait le contraire de la base.
            //
            // Story v017-5 (#854, AC-8, C-v017-5-8) — une ligne SANS données QR
            // est RELUE (même décodeur que l'import) AVANT la transaction : le
            // rendu ne tient aucune connexion. Une ligne qui porte déjà un QR est
            // réactivée sans décodage ; ses colonnes ne sont jamais réécrites.
            let relu = !existing.has_qr();
            let lecture = if relu {
                match lire_qr(&ext, &bytes, config) {
                    // Une pièce déjà archivée ne se refuse jamais à la relecture
                    // (`ImageDecode`, impossible à octets égaux sauf changement de
                    // la crate `image`) : réactivée sans QR, rapport `none`.
                    Err(DecodeError::ImageDecode(_)) => LectureQr::Aucune,
                    autre => LectureQr::classer(autre),
                }
            } else {
                LectureQr::DejaStockee
            };
            let (qr, qr_error) = lecture.rapport();
            let mut tx = pool
                .begin()
                .await
                .map_err(|e| AppError::Database(map_db_error(e)))?;
            let reactivated = match &lecture {
                LectureQr::Exploitable(scanned) => {
                    imported_supplier_invoices::reactivate_to_complete_with_qr(
                        &mut tx,
                        company_id,
                        existing.id,
                        &QrColumns::from_scanned(scanned),
                    )
                    .await?
                }
                _ => {
                    imported_supplier_invoices::reactivate_to_complete(
                        &mut tx,
                        company_id,
                        existing.id,
                    )
                    .await?
                }
            };
            if reactivated {
                audit_log::insert_in_tx(
                    &mut tx,
                    NewAuditLogEntry::for_actor(
                        user_id,
                        actor_api_key_id,
                        "imported_supplier_invoice.reactivated",
                        "imported_supplier_invoice",
                        existing.id,
                        Some(serde_json::json!({
                            "original_filename": nom,
                            "file_hash": file_hash,
                            "qr": qr,
                            "qr_reread": relu,
                        })),
                    ),
                )
                .await?;
                tx.commit()
                    .await
                    .map_err(|e| AppError::Database(map_db_error(e)))?;
                let moved_to =
                    ranger_apres_import(path, failed_dir, file_name, &file_hash, en_panne);
                // Story v017-5 — le rapport dit le résultat de la relecture ;
                // une ligne qui portait déjà un QR, `present`.
                return Ok(FileOutcome::Accepted {
                    id: existing.id,
                    qr,
                    qr_error,
                    moved_to,
                });
            }
            // Rien réactivé : la transaction n'a rien à valider.
            let _ = tx.rollback().await;
            // Race : la row n'est plus `discarded`, ou porte désormais un QR
            // (garde de `reactivate_to_complete_with_qr`) → traité comme doublon.
            // Story 34-9 (AC-1, F9-6) — l'état lu avant la course (`discarded`)
            // est périmé : le document est relu, hors transaction.
            let relu = reread_duplicate(pool, company_id, &file_hash).await;
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &disambig,
                ERR_DUPLICATE,
                details_du_doublon(documents_root, relu.as_ref()),
            );
        }
        Some(existing) => {
            // Row `to_complete` / `completed` existante → doublon, qui la nomme
            // (Story 34-9, AC-1 : la ligne vient d'être lue).
            return dispose_failed(
                path,
                failed_dir,
                file_name,
                &disambig,
                ERR_DUPLICATE,
                details_du_doublon(documents_root, Some(&existing)),
            );
        }
        None => {}
    }

    // (6) Décodage (12-5b) : PDF vs image.
    let decode_result = lire_qr(&ext, &bytes, config);
    // (6-bis) Story 30-2a (AC1, AC2) — un document sans QR, ou dont le QR est
    // inexploitable, ENTRE sans ses données QR. Le contrôle pur des colonnes
    // (`check_scanned_fits_columns`) tranche AVANT l'archivage : un QR lisible
    // mais qui ne tient pas dans le staging (longueur, montant) ne refuse plus
    // le document. Seule une image non décodable reste un refus (C-30-2-4) — le
    // plus souvent corrompue ; angle mort assumé : la crate `image` refuse aussi
    // quelques images qu'un navigateur afficherait (plus de
    // `MAX_IMAGE_DIMENSION` pixels de côté, variantes JPEG peu courantes).
    if matches!(decode_result, Err(DecodeError::ImageDecode(_))) {
        return dispose_failed(
            path,
            failed_dir,
            file_name,
            &disambig,
            ERR_UNSUPPORTED_FILE_TYPE,
            None,
        );
    }
    let lecture = LectureQr::classer(decode_result);
    let (qr, qr_error) = lecture.rapport();
    let scanned = match lecture {
        LectureQr::Exploitable(s) => Some(*s),
        _ => None,
    };

    // (7) Archivage du justificatif (12-5b) — nom = `{sha256hex}.{ext}`.
    let mime = mime_for_ext(&ext);
    // Story 120-7c — le résultat de la synchronisation décide, à la fin, du sort
    // du fichier déposé.
    let (doc, synchronisation) =
        match document_storage::store_document_synchronise(documents_root, &bytes, &ext, nom, mime)
        {
            Ok(resultat) => resultat,
            Err(e) => {
                tracing::error!(
                    "inbox import: document impossible à enregistrer (le fichier déposé est gardé \
                 dans failed/) : {e}"
                );
                return dispose_failed(
                    path,
                    failed_dir,
                    file_name,
                    &disambig,
                    ERR_FILE_READ_ERROR,
                    None,
                );
            }
        };
    let en_panne = synchronisation_en_panne(synchronisation);

    // (8) Staging : INSERT imported_supplier_invoices (status='to_complete'),
    //     avec ou sans données QR (les sept colonnes « tout ou rien »).
    let new = match &scanned {
        Some(s) => NewImportedSupplierInvoice::from_scanned(company_id, s, doc),
        None => NewImportedSupplierInvoice::without_qr(company_id, doc),
    };

    // ⚠️ Story 25-1b — la transaction est ouverte ICI, autour de la SEULE étape
    // d'insertion, et non en tête de la fonction : le pool est à 5 connexions,
    // `run_inbox_import` en tient déjà une pour son GET_LOCK, et la tenir
    // pendant le délai de stabilité, le rendu PDF et l'archivage disque
    // donnerait une connexion *idle-in-transaction* par fichier — jusqu'à 200
    // par run.
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(map_db_error(e)))?;
    let inserted = match imported_supplier_invoices::create_in_tx(&mut tx, &new).await {
        Ok(row) => row,
        Err(e) => {
            // ⚠️ Rollback AVANT `dispose_failed` : la transaction ne doit pas
            // rester ouverte pendant les manipulations de fichiers.
            let _ = tx.rollback().await;
            return match e {
                DbError::UniqueConstraintViolation(_) => {
                    // Race sur UNIQUE (company_id, file_hash) : le justificatif
                    // archivé est partagé (content-addressed) avec la row
                    // gagnante → NE PAS le supprimer.
                    // Story 34-9 (AC-1, C-e342-10) — la ligne gagnante n'a pas
                    // été lue : relue par l'empreinte, après le `rollback`.
                    let relu = reread_duplicate(pool, company_id, &file_hash).await;
                    dispose_failed(
                        path,
                        failed_dir,
                        file_name,
                        &disambig,
                        ERR_DUPLICATE,
                        details_du_doublon(documents_root, relu.as_ref()),
                    )
                }
                DbError::DataLengthOrRange(_) => {
                    // FILET (Story 30-2a) : le contrôle pur des colonnes, fait
                    // avant l'archivage, rend cette branche inatteignable tant
                    // qu'il est juste — elle reste pour qu'un défaut du contrôle
                    // donne un échec par-fichier propre (D2), non un 500 global.
                    // ⛔ Le fichier archivé n'est PAS supprimé : nommé
                    // par son contenu, il peut être partagé — justificatif d'une
                    // autre société, ou PDF de facture figé (Story 25-6-b) au même
                    // octet près. Un orphelin est inoffensif ; une suppression à
                    // tort ferait répondre 410 à une pièce émise.
                    dispose_failed(
                        path,
                        failed_dir,
                        file_name,
                        &disambig,
                        ERR_FIELD_TOO_LONG,
                        None,
                    )
                }
                DbError::CheckConstraintViolation(_) => {
                    // FILET (Story 30-2a, défense en profondeur) : aucune
                    // contrainte CHECK n'est atteignable depuis `from_scanned`
                    // ou `without_qr` (type d'adresse normalisé, type de
                    // référence borné par le parseur, taille > 0 par les octets
                    // magiques, « tout ou rien » par construction). Sans cette
                    // branche, une violation sortirait de TOUT l'import en
                    // `400 CHECK_CONSTRAINT_VIOLATION`. Même traitement que le
                    // filet précédent : fichier archivé conservé.
                    dispose_failed(
                        path,
                        failed_dir,
                        file_name,
                        &disambig,
                        ERR_INVALID_SPC_PAYLOAD,
                        None,
                    )
                }
                // Toute autre DbError = catastrophe (pool mort, etc.) → 500 global.
                other => Err(AppError::Database(other)),
            };
        }
    };

    // La trace partage la transaction de l'INSERT : une pièce dont la trace n'a
    // pas pu s'écrire n'entre pas dans le système.
    //
    // ⚠️ **Conséquence assumée, relevée en passe 1 de revue de code** : si cet
    // audit échoue, la transaction est annulée et la pièce n'entre pas — mais le
    // justificatif déjà archivé par l'étape (7) reste sur disque, orphelin.
    // Trois raisons de ne PAS le supprimer ici :
    //
    // 1. l'orphelin est **récupérable** : le stockage est adressé par contenu,
    //    donc un ré-import du même fichier réécrit le même chemin et reprend la
    //    main — contrairement à une donnée perdue ;
    // 2. supprimer un fichier adressé par contenu est précisément ce que la
    //    branche `UniqueConstraintViolation` évite, le justificatif pouvant être
    //    **partagé** avec une autre ligne ;
    // 3. ce n'est pas une régression : le chemin « toute autre `DbError` »
    //    laissait déjà cet orphelin avant cette story. Elle ajoute une source
    //    d'échec, pas un comportement.
    //
    // `audit_log` ne porte aucune contrainte d'unicité : la probabilité réelle
    // est celle d'une panne de base, où l'orphelin est le moindre souci.
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user_id,
            actor_api_key_id,
            "imported_supplier_invoice.created",
            "imported_supplier_invoice",
            inserted.id,
            // Story 30-2a (AC1) — même forme de détails avec ou sans QR : les
            // clés du QR sont présentes, à `null` pour un document sans QR.
            Some(serde_json::json!({
                "original_filename": inserted.original_filename,
                "qr_present": inserted.has_qr(),
                "creditor_name": inserted.creditor_name,
                "amount": inserted.amount,
                "currency": inserted.currency,
                "reference_type": inserted.reference_type,
                // Jamais l'IBAN lui-même : seulement sa présence.
                "iban_present": inserted.creditor_iban.is_some(),
                "is_qr_iban": inserted.is_qr_iban,
            })),
        ),
    )
    .await?;
    tx.commit()
        .await
        .map_err(|e| AppError::Database(map_db_error(e)))?;

    let moved_to = ranger_apres_import(path, failed_dir, file_name, &file_hash, en_panne);
    Ok(FileOutcome::Accepted {
        id: inserted.id,
        qr,
        qr_error,
        moved_to,
    })
}

// --- Helpers -----------------------------------------------------------------

fn ext_of(name: &str) -> Option<String> {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
}

/// Magic bytes cohérents avec l'extension déclarée (AC3 step 4) : la règle
/// partagée `document_storage::detect_signature` (Story 84-6a, AC-12 a) — les
/// seules signatures : l'import n'admet pas de XML, il ne le lit pas.
fn magic_matches(ext: &str, bytes: &[u8]) -> bool {
    use crate::document_storage::{ContentKind, detect_signature};
    matches!(
        (ext, detect_signature(bytes)),
        ("pdf", ContentKind::Pdf) | ("png", ContentKind::Png) | ("jpg" | "jpeg", ContentKind::Jpeg)
    )
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// Mappe une [`DecodeError`] (12-5b) vers un `error_code` du catalogue (AC2).
/// `ImageDecode` → `UNSUPPORTED_FILE_TYPE` : le magic-bytes a déjà filtré les
/// non-images ; à ce stade, format reconnu mais corrompu/non décodable (PAS
/// `FILE_READ_ERROR`, réservé aux I/O — le contenu a déjà été lu).
///
/// Story 30-2a : `ImageDecode` est un refus (`failed[]`, traité avant l'appel) ;
/// les trois autres codes sont le `qrError` d'un document accepté sans QR.
fn map_decode_error(e: &DecodeError) -> &'static str {
    match e {
        DecodeError::ImageDecode(_) => ERR_UNSUPPORTED_FILE_TYPE,
        DecodeError::PdfRender(_) => ERR_PDF_RENDER_ERROR,
        DecodeError::InvalidSpcPayload(_) => ERR_INVALID_SPC_PAYLOAD,
        DecodeError::InvalidIban(_) => ERR_INVALID_IBAN,
    }
}

/// Décode le QR d'un fichier déposé, PDF ou image — la seule lecture, partagée
/// par l'import et la relecture à la réactivation (Story v017-5, #854, AC-8).
fn lire_qr(ext: &str, bytes: &[u8], config: &Config) -> Result<Option<ScannedQrBill>, DecodeError> {
    if ext == "pdf" {
        qr_decode::decode_spc_from_pdf_bytes(
            bytes,
            DecodeConfig {
                max_pages: config.inbox_max_pdf_pages,
                ..DecodeConfig::default()
            },
        )
    } else {
        qr_decode::decode_spc_from_image_bytes(bytes)
    }
}

/// Ce qu'une lecture apporte à la ligne de staging (Story 30-2a ; Story v017-5
/// pour la réactivation).
enum LectureQr {
    /// QR-facture lue et tenant dans les colonnes : ses données s'écrivent.
    Exploitable(Box<ScannedQrBill>),
    /// QR-facture trouvée mais inexploitable : le code du rapport (`qrError`).
    Inexploitable(&'static str),
    /// Aucune QR-facture détectée.
    Aucune,
    /// Réactivation d'une ligne qui porte déjà un QR : rien n'est relu.
    DejaStockee,
}

impl LectureQr {
    /// Classe le résultat d'un décodage. `ImageDecode` est traité par l'appelant
    /// avant (refus à l'import, `Aucune` à la réactivation) ; s'il arrive ici, il
    /// est rangé comme inexploitable, avec son code.
    fn classer(r: Result<Option<ScannedQrBill>, DecodeError>) -> Self {
        match r {
            Ok(Some(s)) => match check_scanned_fits_columns(&s) {
                Ok(()) => Self::Exploitable(Box::new(s)),
                Err(mismatch) => Self::Inexploitable(mismatch.code()),
            },
            Ok(None) => Self::Aucune,
            Err(e) => Self::Inexploitable(map_decode_error(&e)),
        }
    }

    /// L'état du QR au rapport, et son code quand il est inexploitable.
    fn rapport(&self) -> (QrStatus, Option<&'static str>) {
        match self {
            Self::Exploitable(_) | Self::DejaStockee => (QrStatus::Present, None),
            Self::Inexploitable(code) => (QrStatus::Unreadable, Some(code)),
            Self::Aucune => (QrStatus::Absent, None),
        }
    }
}

/// Suffixe d'anti-collision pour les fichiers `failed/` sans hash de contenu
/// disponible (symlink, oversized, read-error). 8 hex d'un UUID v4.
fn random_suffix() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..8].to_string()
}

/// Dispose d'un fichier en échec : tente le déplacement vers `failed/` puis
/// renvoie l'issue de rapport correspondante.
///
/// **Race fichier disparu (BH1)** : si le fichier s'est volatilisé entre sa
/// détection (`read_dir`) et ici (un outil d'upload qui supprime la source après
/// copie), `move_to_failed` renvoie `Ok(None)` (ENOENT) → l'issue est
/// `Skipped(Vanished)` (comme la race `read_dir`), PAS un `failed[]` ni un 500
/// qui abattrait tout le run. Une autre erreur IO du `rename` reste une
/// catastrophe → 500.
///
/// Story 34-9 (AC-2, C-e342-11) — le nom rangé dans `failed/` est **fusionné**
/// au `details` reçu sous `movedTo` ([`with_moved_to`]).
///
/// Story 120-7c — `FILE_READ_ERROR` porte toujours `keepFile` ([`a_garder`]).
fn dispose_failed(
    path: &Path,
    failed_dir: &Path,
    file_name: &str,
    disambig: &str,
    error_code: &'static str,
    details: Option<serde_json::Value>,
) -> Result<FileOutcome, AppError> {
    let details = if error_code == ERR_FILE_READ_ERROR {
        Some(a_garder())
    } else {
        details
    };
    match move_to_failed(path, failed_dir, file_name, disambig)? {
        Some(moved_to) => Ok(FileOutcome::Failed {
            error_code,
            details: Some(with_moved_to(details, moved_to)),
        }),
        None => Ok(FileOutcome::Skipped(SkipReason::Vanished)),
    }
}

/// Story 34-9 (AC-2, F9-2) — ajoute `movedTo` à un `details` d'échec sans rien
/// en retirer (`FILE_TOO_LARGE` garde `byteSize` et `maxBytes`). Un `details`
/// qui ne serait pas un objet est gardé sous `detail`, jamais perdu ; un
/// `Some(null)` vaut `None` (revue de code P1, E-3 : aucun site ne le passe
/// aujourd'hui, mais `{"detail": null}` ne dirait rien).
fn with_moved_to(details: Option<serde_json::Value>, moved_to: String) -> serde_json::Value {
    let mut map = match details {
        Some(serde_json::Value::Object(map)) => map,
        None | Some(serde_json::Value::Null) => serde_json::Map::new(),
        Some(autre) => {
            let mut map = serde_json::Map::new();
            map.insert("detail".into(), autre);
            map
        }
    };
    map.insert("movedTo".into(), serde_json::Value::String(moved_to));
    serde_json::Value::Object(map)
}

/// Déplace un fichier vers `failed/` sous `{stem}_{disambig}.{ext}`.
///
/// `{stem}` est extrait via `Path::file_stem()` (filename seul, jamais de
/// composant de chemin — un nom malveillant `../../x.pdf` ne s'échappe pas).
/// Le suffixe `{disambig}` (hash8 du contenu ou UUID8) évite qu'un 2ᵉ fichier
/// homonyme écrase le 1ᵉʳ (`rename` POSIX écrase atomiquement une cible homonyme).
///
/// Retour : `Ok(Some(nom))` = déplacé, sous ce nom (sans chemin, Story 34-9) ;
/// `Ok(None)` = source disparue (ENOENT, race) ; `Err` = autre erreur IO
/// (catastrophe → 500).
fn move_to_failed(
    path: &Path,
    failed_dir: &Path,
    file_name: &str,
    disambig: &str,
) -> Result<Option<String>, AppError> {
    let p = Path::new(file_name);
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty() && !s.contains('/') && !s.contains(".."))
        .unwrap_or("file");
    let target_name = match p.extension().and_then(|e| e.to_str()) {
        Some(ext) => format!("{stem}_{disambig}.{}", ext.to_ascii_lowercase()),
        None => format!("{stem}_{disambig}"),
    };
    let target = failed_dir.join(&target_name);
    match std::fs::rename(path, &target) {
        Ok(()) => Ok(Some(target_name)),
        // Source disparue entre détection et déplacement → race bénigne (skip).
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        // Autre échec de disposal = IO catastrophe (le fichier resterait dans
        // l'inbox et serait re-traité en boucle) → 500.
        Err(e) => Err(AppError::Internal(format!(
            "inbox import: déplacement vers failed/: {e}"
        ))),
    }
}

/// Story 120-7c — le `details` d'un échec de lecture ou d'enregistrement : rien
/// ne met en cause le fichier déposé, qui peut être la seule copie. L'écran dit alors de le garder,
/// au lieu de le supprimer à la main.
fn a_garder() -> serde_json::Value {
    serde_json::json!({ "keepFile": true })
}

/// Story 120-7c — la synchronisation du dossier des documents est-elle **en
/// panne** ? Journalise dès qu'elle est connue, quoi qu'il advienne ensuite du
/// fichier déposé ou de l'insertion. Un système de fichiers qui ne sait pas
/// synchroniser un dossier n'est pas en panne.
fn synchronisation_en_panne(synchronisation: std::io::Result<()>) -> bool {
    match synchronisation {
        Ok(()) => false,
        Err(e) if document_storage::synchronisation_non_prise_en_charge(&e) => {
            // Une fois par processus : ce montage répondra de même à chaque fichier.
            static DIT: std::sync::Once = std::sync::Once::new();
            DIT.call_once(|| {
                tracing::warn!(
                    "inbox import: le système de fichiers du dossier des documents ne sait pas \
                     synchroniser un dossier ; les fichiers importés sont effacés normalement : {e}"
                );
            });
            false
        }
        Err(e) => {
            tracing::error!(
                "inbox import: le dossier des documents n'a pas pu être synchronisé, le fichier \
                 déposé ne sera pas effacé : {e}"
            );
            true
        }
    }
}

/// Story 120-7c (#2283) — sort du fichier déposé une fois son document
/// enregistré en base. Le seul endroit qui efface un fichier importé.
///
/// - Un **autre** fichier porte désormais ce nom (empreinte différente, lien,
///   ou lecture impossible) : laissé en place, le passage suivant le traitera.
/// - Pas de panne ([`synchronisation_en_panne`]) : le fichier est effacé, la copie
///   archivée fait foi.
/// - Synchronisation en panne : la copie archivée peut se perdre à une coupure ;
///   le fichier est gardé dans `failed/`, sous le nom rendu.
///
/// Ne rend jamais d'erreur : le document est déjà validé en base. Reste, entre
/// le contrôle et l'effacement, un intervalle sans garantie.
fn ranger_apres_import(
    path: &Path,
    failed_dir: &Path,
    file_name: &str,
    file_hash: &str,
    en_panne: bool,
) -> Option<String> {
    match empreinte_du_fichier(path) {
        Ok(Some(empreinte)) if empreinte == file_hash => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        autre => {
            let erreur = autre.err();
            tracing::warn!(
                "inbox import: le fichier déposé a changé pendant l'import, laissé en place \
                 pour le passage suivant (erreur de lecture : {erreur:?})"
            );
            return None;
        }
    }
    if !en_panne {
        remove_inbox_file(path);
        return None;
    }
    match move_to_failed(path, failed_dir, file_name, &file_hash[..8]) {
        Ok(nom) => nom,
        Err(e) => {
            tracing::error!("inbox import: le fichier déposé reste dans le dossier : {e}");
            None
        }
    }
}

/// Empreinte de ce qui porte ce nom, sans suivre de lien ; `None` si ce n'est
/// pas un fichier ordinaire.
fn empreinte_du_fichier(path: &Path) -> std::io::Result<Option<String>> {
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Ok(None);
    }
    let (empreinte, _) = document_storage::sha256_of(std::fs::File::open(path)?)?;
    Ok(Some(empreinte))
}

/// Supprime un fichier inbox traité avec succès (tolère `ENOENT`, idempotent).
fn remove_inbox_file(path: &Path) {
    if let Err(e) = std::fs::remove_file(path)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!("inbox import: suppression du fichier traité échouée: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Story 34-9 (AC-3, P3-9-1, tue M9) — un fichier non traité va à
    /// `skipped[]` avec son motif, ET à `warnings[]` (message gardé pour les
    /// clients d'API), sans rien ajouter aux deux autres listes. Ce test se monte
    /// toujours, même là où l'instabilité réelle ne se reproduit pas.
    #[test]
    fn push_outcome_routes_skipped_files_to_skipped_and_warnings() {
        let mut report = InboxImportReport::default();
        push_outcome(
            &mut report,
            "en-cours.pdf".into(),
            FileOutcome::Skipped(SkipReason::Unstable),
        );
        push_outcome(
            &mut report,
            "parti.png".into(),
            FileOutcome::Skipped(SkipReason::Vanished),
        );
        assert_eq!(
            report.skipped,
            vec![
                SkippedFile {
                    file_name: "en-cours.pdf".into(),
                    reason: SkipReason::Unstable
                },
                SkippedFile {
                    file_name: "parti.png".into(),
                    reason: SkipReason::Vanished
                },
            ]
        );
        assert_eq!(report.warnings.len(), 2);
        assert!(report.warnings[0].contains("« en-cours.pdf » en cours d'écriture"));
        assert!(report.warnings[1].contains("« parti.png » disparu"));
        assert!(report.accepted.is_empty() && report.failed.is_empty());
        assert_eq!(report.truncated_at, None);
        let v = serde_json::to_value(&report).unwrap();
        assert_eq!(
            v["skipped"],
            json!([
                { "fileName": "en-cours.pdf", "reason": "UNSTABLE" },
                { "fileName": "parti.png", "reason": "VANISHED" },
            ])
        );
        assert!(v["truncatedAt"].is_null() && v.get("truncatedAt").is_some());
    }

    /// Story 34-9 — les deux autres issues gardent leur place, `details` compris.
    #[test]
    fn push_outcome_keeps_accepted_and_failed() {
        let mut report = InboxImportReport::default();
        push_outcome(
            &mut report,
            "a.png".into(),
            FileOutcome::Accepted {
                id: 3,
                qr: QrStatus::Absent,
                qr_error: None,
                moved_to: None,
            },
        );
        push_outcome(
            &mut report,
            "b.png".into(),
            FileOutcome::Failed {
                error_code: ERR_DUPLICATE,
                details: Some(json!({ "movedTo": "b_12345678.png" })),
            },
        );
        assert_eq!(report.accepted.len(), 1);
        assert_eq!(report.accepted[0].imported_supplier_invoice_id, 3);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(
            report.failed[0].details,
            Some(json!({ "movedTo": "b_12345678.png" }))
        );
        assert!(report.skipped.is_empty() && report.warnings.is_empty());
    }

    /// Story 34-9 (#974) — la troncature pose `truncatedAt` et UN message.
    #[test]
    fn mark_truncated_sets_the_limit_and_one_warning() {
        let mut report = InboxImportReport::default();
        mark_truncated(&mut report, 200);
        assert_eq!(report.truncated_at, Some(200));
        assert_eq!(report.warnings.len(), 1);
        assert!(report.warnings[0].contains("Limite de 200 fichiers"));
    }

    /// Story 34-9 (AC-2, F9-2, tue M6) — `movedTo` s'ajoute sans rien retirer.
    #[test]
    fn with_moved_to_merges_into_existing_details() {
        assert_eq!(
            with_moved_to(
                Some(json!({ "byteSize": 30, "maxBytes": 10 })),
                "gros_0f0f0f0f.png".into()
            ),
            json!({ "byteSize": 30, "maxBytes": 10, "movedTo": "gros_0f0f0f0f.png" })
        );
        assert_eq!(
            with_moved_to(None, "x_1.png".into()),
            json!({ "movedTo": "x_1.png" })
        );
        assert_eq!(
            with_moved_to(Some(json!("brut")), "x_1.png".into()),
            json!({ "detail": "brut", "movedTo": "x_1.png" })
        );
        // Revue de code P1, E-3 — `Some(null)` vaut `None`.
        assert_eq!(
            with_moved_to(Some(serde_json::Value::Null), "x_1.png".into()),
            json!({ "movedTo": "x_1.png" })
        );
    }

    /// Un document importé de fixture, état et facture au choix.
    fn document(status: &str, supplier_invoice_id: Option<i64>) -> ImportedSupplierInvoice {
        let t = chrono::NaiveDate::from_ymd_opt(2026, 11, 10)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        ImportedSupplierInvoice {
            id: 7,
            company_id: 1,
            status: status.into(),
            supplier_invoice_id,
            file_hash: "h".into(),
            storage_path: "h.png".into(),
            original_filename: "a.png".into(),
            mime_type: "image/png".into(),
            byte_size: 10,
            creditor_iban: None,
            is_qr_iban: None,
            creditor_address_type: None,
            creditor_name: None,
            creditor_line1: None,
            creditor_line2: None,
            creditor_postal_code: None,
            creditor_town: None,
            creditor_country: None,
            reference_type: None,
            reference_value: None,
            amount: None,
            currency: None,
            unstructured_message: None,
            billing_information: None,
            version: 1,
            created_at: t,
            updated_at: t,
            link_origin: None,
        }
    }

    /// Story 34-9 (AC-1) — le `details` d'un doublon nomme le document, son état
    /// et sa facture (`null` sans facture) ; rien quand le document n'a pas pu
    /// être relu. Revue de code P1, A-1 = B-5 : la branche `Some` est exercée.
    #[test]
    fn duplicate_details_names_the_document_or_nothing() {
        assert_eq!(duplicate_details(None), None);
        assert_eq!(
            duplicate_details(Some(&document("to_complete", None))),
            Some(json!({
                "existingDocumentId": 7,
                "existingStatus": "to_complete",
                "supplierInvoiceId": null,
            }))
        );
        assert_eq!(
            duplicate_details(Some(&document("completed", Some(42)))),
            Some(json!({
                "existingDocumentId": 7,
                "existingStatus": "completed",
                "supplierInvoiceId": 42,
            }))
        );
    }

    /// Story 120-7c — sort du fichier déposé selon la synchronisation du dossier
    /// des documents : réussie, ou **impossible par nature** sur ce montage
    /// (EINVAL, ENOTSUP, ENOSYS) : effacé ; en panne (EIO, ENOSPC, EACCES) :
    /// gardé dans `failed/`, sous le nom rendu.
    #[test]
    fn ranger_apres_import_keeps_the_file_only_on_a_real_sync_failure() {
        use std::io::Error;
        let octets = b"facture";
        let hash = sha256_hex(octets);
        for (synchronisation, garde) in [
            (Ok(()), false),
            (Err(Error::from_raw_os_error(22)), false),
            (Err(Error::from_raw_os_error(95)), false),
            (Err(Error::from_raw_os_error(38)), false),
            (Err(Error::from_raw_os_error(5)), true),
            (Err(Error::from_raw_os_error(28)), true),
            (Err(Error::from_raw_os_error(13)), true),
        ] {
            let cas = format!("{synchronisation:?}");
            let dossier = tempfile::tempdir().unwrap();
            let failed = dossier.path().join("failed");
            std::fs::create_dir(&failed).unwrap();
            let depose = dossier.path().join("a.pdf");
            std::fs::write(&depose, octets).unwrap();

            let nom = ranger_apres_import(
                &depose,
                &failed,
                "a.pdf",
                &hash,
                synchronisation_en_panne(synchronisation),
            );

            assert!(!depose.exists(), "{cas} : le fichier quitte le dossier");
            let attendu = garde.then(|| format!("a_{}.pdf", &hash[..8]));
            assert_eq!(nom, attendu, "{cas}");
            assert_eq!(
                std::fs::read_dir(&failed).unwrap().count(),
                usize::from(garde),
                "{cas}"
            );
        }
    }
}
