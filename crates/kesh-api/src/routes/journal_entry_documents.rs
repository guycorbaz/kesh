//! Les **pièces jointes à une écriture** (Story 41-4a, Epic 41, refs #235).
//!
//! - `POST /journal-entries/{id}/documents` (multipart `file`) : joint un
//!   fichier **de tout type** à une écriture. `201`, ou `200` et `duplicate:
//!   true` si l'écriture porte déjà ce contenu ;
//! - `GET /journal-entry-documents` : les pièces **à rattacher**, dont
//!   l'écriture a disparu ;
//! - `GET /journal-entry-documents/{docId}` : les octets, attachée ou non ;
//! - `POST /journal-entry-documents/{docId}/attach` : rattache une pièce à
//!   rattacher à une écriture ;
//! - `DELETE /journal-entry-documents/{docId}` : efface la **ligne**. Le fichier
//!   reste sur le disque ; il sort de la sauvegarde suivante si rien d'autre ne
//!   le référence.
//!
//! Lectures : tout rôle, clé `read`. Écritures : Comptable, Administrateur, clé
//! `read-write`.
//!
//! **Le contenu décide** du nom de stockage et du type rendu, jamais le nom ni le
//! `Content-Type` du client : PDF, PNG et JPEG reconnus à leurs octets
//! ([`detect_signature`]), tout le reste rangé en `.bin` et servi
//! `application/octet-stream`, HTML, SVG et XML compris.
//!
//! **Les gels** se jugent par le moteur seul (`kesh_core::accounting::freezes`) :
//! joindre et rattacher demandent [`Gesture::AttachDocument`] à l'écriture cible,
//! effacer [`Gesture::DeleteDocument`] à celle de la pièce. Une pièce à rattacher
//! n'a plus d'écriture : elle s'efface toujours, son ancienne date ne compte pas.
//!
//! **Ordre des verrous** : l'écriture, son exercice et les postérieurs (lecture
//! verrouillante propre, [`depot::lock_entry_in_tx`]), ses lignes, les faits des
//! gels, la pièce **en dernier**. Rien ne se lit dans la
//! transaction avant le verrou de l'écriture : une lecture ordinaire y figerait
//! une image prise avant l'attente. La borne du verrou de période se lit sans
//! verrou, après celui de l'écriture, comme à la suppression d'une écriture : une
//! borne posée pendant le geste même peut ne pas être vue.
//!
//! **Fichier** : écrit une fois, hors du rejeu d'interblocage, après une lecture
//! préalable de l'écriture. Un refus tardif (gel, borne de 50) laisse un fichier
//! sans ligne, comme pour les pièces d'un décompte de TVA.
//!
//! La forme, le nom et les gels servent aussi au PDF d'origine d'une facture
//! ([`super::invoice_original_pdf`], Story 115-1) : ses refus portent les mêmes
//! codes, et leurs messages valent pour les deux usages.

use axum::Extension;
use axum::Json;
use axum::extract::multipart::{Multipart, MultipartError, MultipartRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::freezes::{EtatEcriture, Gel, Gesture, gels_from_facts, writer_refusal};
use kesh_core::text::is_hidden_in_line;
use kesh_db::entities::DocumentMeta;
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::journal_entry_document::JournalEntryDocument;
use kesh_db::errors::DbError;
use kesh_db::repositories::journal_entries::Lecture;
use kesh_db::repositories::journal_entry_documents::{self as depot, NewJournalEntryDocument};
use kesh_db::repositories::project_reassignment::{
    entry_gel_facts_in_tx, lock_entries_and_lines_in_tx,
};
use kesh_db::repositories::{audit_log, journal_entries, letterings};
use serde::{Deserialize, Serialize};
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::document_storage::{self, ReadDocumentError, detect_signature, mime_for_ext};
use crate::errors::{AppError, MotifGelPiece, MotifPieceInvalide};
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;
use crate::routes::journal_entries::FreezeCauseResponse;
use crate::routes::provider_imports::{FILENAME_MAX_BYTES, truncate_bytes};

use super::tx::{begin, commit};

/// Taille maximale d'une pièce, en octets.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// L'enveloppe multipart admise au-delà de la pièce par la couche
/// `DefaultBodyLimit` de la route.
pub(crate) const ENVELOPE_BYTES: usize = 64 * 1024;

/// Le nombre de pièces qu'une écriture peut porter.
pub const MAX_PER_ENTRY: i64 = 50;

/// Au-delà, ce qui suit le dernier point d'un nom n'est pas une extension.
const EXTENSION_MAX_BYTES: usize = 16;

/// Les tours d'un effacement dont la pièce change d'écriture entre la lecture et
/// les verrous.
const TOURS_D_EFFACEMENT: usize = 3;

// ---------------------------------------------------------------------------
// Forme de la requête
// ---------------------------------------------------------------------------

/// Le fichier reçu : son nom annoncé et ses octets.
pub(crate) struct Fichier {
    pub(crate) nom: Option<String>,
    pub(crate) octets: axum::body::Bytes,
}

fn trop_grande() -> AppError {
    AppError::JournalEntryDocumentTooLarge {
        max_bytes: MAX_BYTES,
    }
}

/// Une erreur du flux multipart : le dépassement de la couche
/// `DefaultBodyLimit` rend `413`, le reste un `400` sans champ en cause.
fn map_multipart_err(e: MultipartError) -> AppError {
    let bas = e.to_string().to_ascii_lowercase();
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE
        || bas.contains("too large")
        || bas.contains("body limit")
    {
        return trop_grande();
    }
    AppError::JournalEntryDocumentInvalid(MotifPieceInvalide::Illisible)
}

/// Lit le formulaire : un champ `file`, une fois, non vide, d'au plus
/// [`MAX_BYTES`] ; aucun autre champ.
pub(crate) async fn lire_le_formulaire(
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Fichier, AppError> {
    let invalide = |m| Err(AppError::JournalEntryDocumentInvalid(m));
    let Ok(mut multipart) = multipart else {
        return invalide(MotifPieceInvalide::Illisible);
    };
    let mut fichier: Option<Fichier> = None;
    while let Some(field) = multipart.next_field().await.map_err(map_multipart_err)? {
        if field.name() != Some("file") {
            let champ = field.name().map(|n| truncate_bytes(n, FILENAME_MAX_BYTES));
            return invalide(MotifPieceInvalide::ChampInconnu(champ));
        }
        if fichier.is_some() {
            return invalide(MotifPieceInvalide::Repete);
        }
        let nom = field.file_name().map(str::to_string);
        let octets = field.bytes().await.map_err(map_multipart_err)?;
        fichier = Some(Fichier { nom, octets });
    }
    let Some(fichier) = fichier else {
        return invalide(MotifPieceInvalide::Absent);
    };
    if fichier.octets.is_empty() {
        return invalide(MotifPieceInvalide::Vide);
    }
    if fichier.octets.len() > MAX_BYTES {
        return Err(trop_grande());
    }
    Ok(fichier)
}

/// Le nom affiché : caractères de contrôle, invisibles et de sens d'écriture
/// retirés ([`is_hidden_in_line`]), `/` et `\` remplacés par `_`, rogné, au plus
/// [`FILENAME_MAX_BYTES`] octets **en gardant l'extension**, coupé entre deux
/// caractères ; vide ou fait de points et de séparateurs, `piece.<ext>` ; réduit à une extension,
/// `piece` la précède. Jamais un chemin : il ne sert qu'à
/// l'affichage et au téléchargement.
pub(crate) fn nom_de_la_piece(brut: Option<&str>, ext: &str) -> String {
    let propre: String = brut
        .unwrap_or("")
        .chars()
        .filter(|c| !is_hidden_in_line(*c))
        .collect();
    let propre = propre.trim();
    // Avant le remplacement : un nom de séparateurs seuls ne dit rien.
    let vide = propre.chars().all(|c| matches!(c, '.' | '/' | '\\'));
    let propre = propre.replace(['/', '\\'], "_");
    let propre = if vide {
        format!("piece.{ext}")
    } else if propre.rfind('.') == Some(0) {
        format!("piece{propre}")
    } else {
        propre
    };
    if propre.len() <= FILENAME_MAX_BYTES {
        return propre;
    }
    match propre.rfind('.') {
        Some(i) if propre.len() - i - 1 <= EXTENSION_MAX_BYTES => {
            let (base, extension) = propre.split_at(i);
            truncate_bytes(base, FILENAME_MAX_BYTES - extension.len()) + extension
        }
        _ => truncate_bytes(&propre, FILENAME_MAX_BYTES),
    }
}

/// Le corps d'`attach`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttachBody {
    pub journal_entry_id: i64,
}

crate::extractors::impl_validation_extractor!(AttachExtractor, AttachBody, "journalEntryId");

// ---------------------------------------------------------------------------
// Forme de la réponse
// ---------------------------------------------------------------------------

/// L'écriture disparue d'une pièce à rattacher, telle qu'elle était.
#[derive(Debug, Serialize)]
pub struct FormerEntryResponse {
    pub number: i64,
    pub date: NaiveDate,
    pub description: String,
}

/// Une pièce, sans son chemin de stockage.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentResponse {
    pub id: i64,
    /// `null` pour une pièce à rattacher.
    pub journal_entry_id: Option<i64>,
    pub file_name: String,
    pub size_bytes: i64,
    /// Le type rendu à la lecture, tiré du contenu.
    pub content_type: &'static str,
    pub sha256: String,
    pub uploaded_at: NaiveDateTime,
    /// `null` pour une pièce attachée.
    pub former_entry: Option<FormerEntryResponse>,
}

/// Le contexte de l'écriture disparue, s'il y en a un.
fn ancienne_ecriture(p: &JournalEntryDocument) -> Option<FormerEntryResponse> {
    match (
        p.former_entry_number,
        p.former_entry_date,
        &p.former_entry_description,
    ) {
        (Some(number), Some(date), Some(description)) => Some(FormerEntryResponse {
            number,
            date,
            description: description.clone(),
        }),
        _ => None,
    }
}

/// Le type servi : celui de l'extension de stockage, que le contenu a fixée.
fn type_servi(p: &JournalEntryDocument) -> &'static str {
    mime_for_ext(p.storage_path.rsplit('.').next().unwrap_or(""))
}

impl From<&JournalEntryDocument> for DocumentResponse {
    fn from(p: &JournalEntryDocument) -> Self {
        Self {
            id: p.id,
            journal_entry_id: p.journal_entry_id,
            file_name: p.original_filename.clone(),
            size_bytes: p.size_bytes,
            content_type: type_servi(p),
            sha256: p.sha256.clone(),
            uploaded_at: p.uploaded_at,
            former_entry: ancienne_ecriture(p),
        }
    }
}

/// La réponse de joindre et de rattacher.
#[derive(Debug, Serialize)]
pub struct AttachedResponse {
    pub document: DocumentResponse,
    /// `true` : l'écriture portait déjà ce contenu, `document` est la pièce
    /// qu'elle garde.
    pub duplicate: bool,
}

/// Ce qu'une transaction de joindre ou de rattacher a fait.
pub(crate) struct Attachee {
    pub(crate) piece: JournalEntryDocument,
    doublon: bool,
}

impl From<&Attachee> for AttachedResponse {
    fn from(a: &Attachee) -> Self {
        Self {
            document: (&a.piece).into(),
            duplicate: a.doublon,
        }
    }
}

// ---------------------------------------------------------------------------
// Les gels
// ---------------------------------------------------------------------------

/// Les gels d'une écriture **déjà verrouillée** par
/// [`depot::lock_entry_in_tx`], lus sous leurs verrous : ses lignes, puis
/// comptes et décomptes (les exercices sont déjà tenus).
pub(crate) async fn gels_de_l_ecriture(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
) -> Result<Vec<Gel>, AppError> {
    let (entries, lines) = lock_entries_and_lines_in_tx(tx, company_id, &[entry_id]).await?;
    let borne = letterings::books_locked_through(tx, company_id).await?;
    let faits = entry_gel_facts_in_tx(tx, company_id, &entries, &lines, borne).await?;
    let [f] = faits.as_slice() else {
        return Err(AppError::Internal(format!(
            "pièce jointe : faits de gel absents pour l'écriture {entry_id}"
        )));
    };
    Ok(gels_from_facts(
        &f.facts,
        EtatEcriture {
            date: f.entry_date,
            account_ids: &f.account_ids,
            coded: f.coded,
        },
    ))
}

/// Refuse le geste si un gel l'interdit : `409 JOURNAL_ENTRY_DOCUMENT_FROZEN`,
/// la cause étant celle qu'annonce `editPermission`.
pub(crate) fn exiger_le_geste(gels: &[Gel], geste: Gesture) -> Result<(), AppError> {
    let Some(i) = writer_refusal(gels, geste) else {
        return Ok(());
    };
    let gel = &gels[i];
    let motif = match (geste, gel) {
        (
            Gesture::AttachDocument,
            Gel::AccountFrozenFull {
                account_number,
                through,
                ..
            },
        ) => MotifGelPiece::JoindreCompteGele {
            compte: account_number.clone(),
            jusqu_au: *through,
        },
        (Gesture::DeleteDocument, Gel::FiscalYearClosed { fiscal_year_name }) => {
            MotifGelPiece::EffacerExerciceClos {
                exercice: fiscal_year_name.clone().unwrap_or_default(),
            }
        }
        (
            Gesture::DeleteDocument,
            Gel::LaterFiscalYearClosed {
                fiscal_year_name, ..
            },
        ) => MotifGelPiece::EffacerExercicePosterieurClos {
            exercice: fiscal_year_name.clone(),
        },
        (Gesture::DeleteDocument, Gel::PeriodLocked { through }) => {
            MotifGelPiece::EffacerPeriodeVerrouillee { jusqu_au: *through }
        }
        (
            Gesture::DeleteDocument,
            Gel::AccountFrozenFull {
                account_number,
                through,
                ..
            },
        ) => MotifGelPiece::EffacerCompteGele {
            compte: account_number.clone(),
            jusqu_au: *through,
        },
        // Un refus que la matrice des gels ne prévoit pas : un défaut du code.
        (_, gel) => {
            return Err(AppError::Internal(format!(
                "pièce jointe : refus sans message pour le gel {}",
                gel.code()
            )));
        }
    };
    Err(AppError::JournalEntryDocumentFrozen {
        motif,
        cause: serde_json::json!(FreezeCauseResponse::from(gel)),
    })
}

/// Refuse une pièce de plus que [`MAX_PER_ENTRY`]. Exact sous le verrou de
/// l'écriture.
async fn exiger_une_place(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
) -> Result<(), AppError> {
    if depot::count_by_entry_in_tx(tx, company_id, entry_id).await? >= MAX_PER_ENTRY {
        return Err(AppError::JournalEntryDocumentLimit {
            limit: MAX_PER_ENTRY,
        });
    }
    Ok(())
}

/// La pièce en cause d'une violation d'unicité, relue par une lecture
/// **verrouillante** : l'image de la transaction ne la montrerait pas.
async fn doublon_apres_1062(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
    sha256: &str,
) -> Result<JournalEntryDocument, AppError> {
    depot::find_same_in_tx(tx, company_id, entry_id, sha256, Lecture::Verrouillante)
        .await?
        .ok_or_else(|| {
            AppError::Internal(format!(
                "pièce {sha256} de l'écriture {entry_id} introuvable après une violation d'unicité"
            ))
        })
}

// ---------------------------------------------------------------------------
// L'audit
// ---------------------------------------------------------------------------

/// Le détail d'audit d'une pièce : nom, taille, empreinte, écriture, et
/// l'ancienne écriture quand la pièce en a une.
fn detail_d_audit(p: &JournalEntryDocument, entry_id: Option<i64>) -> serde_json::Value {
    let mut d = serde_json::json!({
        "original_filename": p.original_filename,
        "size_bytes": p.size_bytes,
        "sha256": p.sha256,
        "journal_entry_id": entry_id,
    });
    if let Some(ancienne) = ancienne_ecriture(p) {
        d["former_entry"] = serde_json::json!(ancienne);
    }
    d
}

/// L'effacement d'une pièce et sa trace.
async fn effacer_la_ligne(
    tx: &mut Transaction<'_, MySql>,
    user: &CurrentUser,
    piece: &JournalEntryDocument,
    details: serde_json::Value,
) -> Result<(), AppError> {
    if !depot::delete_in_tx(tx, user.company_id, piece.id).await? {
        return Err(AppError::Internal(format!(
            "pièce {} disparue sous son verrou",
            piece.id
        )));
    }
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "journal_entry.document_deleted",
            "journal_entry_document",
            piece.id,
            Some(details),
        ),
    )
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Joindre
// ---------------------------------------------------------------------------

/// Écrit les octets reçus au dossier des documents, hors du fil asynchrone :
/// `store_document` attend le disque (`fsync`).
pub(crate) async fn ecrire_le_fichier(
    state: &AppState,
    octets: axum::body::Bytes,
    ext: &'static str,
    nom: String,
) -> Result<DocumentMeta, AppError> {
    let dossier = std::path::PathBuf::from(state.config.documents_dir.as_str());
    tokio::task::spawn_blocking(move || {
        document_storage::store_document(&dossier, &octets, ext, &nom, mime_for_ext(ext))
    })
    .await
    .map_err(|e| AppError::Internal(format!("écriture de la pièce : {e}")))?
    .map_err(|e| AppError::Internal(format!("écriture de la pièce : {e}")))
}

/// Ajoute la pièce `meta` à l'écriture et trace l'ajout ; l'écriture qui porte
/// déjà ce contenu garde sa pièce, sans trace. L'appelant tient le verrou de
/// l'écriture ([`depot::lock_entry_in_tx`]), a jugé les gels et valide la
/// transaction. Sert aussi à garder le PDF d'une facture qu'un original remplace
/// ([`super::invoice_original_pdf`]).
pub(crate) async fn ajouter_sous_verrou(
    tx: &mut Transaction<'_, MySql>,
    state: &AppState,
    user: &CurrentUser,
    entry_id: i64,
    meta: &DocumentMeta,
) -> Result<Attachee, AppError> {
    let company_id = user.company_id;
    if let Some(piece) =
        depot::find_same_in_tx(tx, company_id, entry_id, &meta.sha256, Lecture::Conseil).await?
    {
        return Ok(Attachee {
            piece,
            doublon: true,
        });
    }
    exiger_une_place(tx, company_id, entry_id).await?;
    let nouvelle = NewJournalEntryDocument {
        company_id,
        journal_entry_id: entry_id,
        storage_path: &meta.storage_path,
        original_filename: &meta.original_filename,
        size_bytes: meta.byte_size,
        sha256: &meta.sha256,
        uploaded_at: state.horloge.maintenant().naive_utc(),
        uploaded_by: user.user_id,
    };
    let piece = match depot::insert_in_tx(tx, &nouvelle).await {
        Ok(p) => p,
        // Défense : sous le verrou de l'écriture, la recherche ci-dessus suffit.
        Err(DbError::UniqueConstraintViolation(_)) => {
            return Ok(Attachee {
                piece: doublon_apres_1062(tx, company_id, entry_id, &meta.sha256).await?,
                doublon: true,
            });
        }
        Err(autre) => return Err(autre.into()),
    };
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "journal_entry.document_added",
            "journal_entry_document",
            piece.id,
            Some(detail_d_audit(&piece, Some(entry_id))),
        ),
    )
    .await?;
    Ok(Attachee {
        piece,
        doublon: false,
    })
}

/// Une tentative de joindre (rejouée sur interblocage).
async fn joindre(
    state: &AppState,
    user: &CurrentUser,
    entry_id: i64,
    meta: &DocumentMeta,
) -> Result<Attachee, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    if !depot::lock_entry_in_tx(&mut tx, company_id, entry_id).await? {
        return Err(DbError::NotFound.into());
    }
    let gels = gels_de_l_ecriture(&mut tx, company_id, entry_id).await?;
    exiger_le_geste(&gels, Gesture::AttachDocument)?;
    let jointe = ajouter_sous_verrou(&mut tx, state, user, entry_id, meta).await?;
    commit(tx).await?;
    Ok(jointe)
}

/// `POST /api/v1/journal-entries/{id}/documents`.
pub async fn post_document(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Response, AppError> {
    // (1) La forme et la taille : aucune entrée-sortie.
    let fichier = lire_le_formulaire(multipart).await?;
    let ext = detect_signature(&fichier.octets).ext().unwrap_or("bin");
    let nom = nom_de_la_piece(fichier.nom.as_deref(), ext);
    // (2) Lecture préalable : une écriture inconnue n'écrit aucun fichier.
    if journal_entries::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .is_none()
    {
        return Err(DbError::NotFound.into());
    }
    // (3) Le fichier, nommé par son contenu (idempotent ; répare un fichier
    // absent ou altéré).
    let meta = ecrire_le_fichier(&state, fichier.octets, ext, nom).await?;
    // (4) La transaction.
    let jointe = retry_app_on_deadlock("journal_entry_documents::add", || {
        joindre(&state, &current_user, id, &meta)
    })
    .await?;
    let statut = if jointe.doublon {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    Ok((statut, Json(AttachedResponse::from(&jointe))).into_response())
}

// ---------------------------------------------------------------------------
// Lire
// ---------------------------------------------------------------------------

/// `GET /api/v1/journal-entry-documents` : les pièces à rattacher, par `id`.
pub async fn list_unattached(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<Vec<DocumentResponse>>, AppError> {
    let pieces = depot::list_unattached(&state.pool, current_user.company_id).await?;
    Ok(Json(pieces.iter().map(DocumentResponse::from).collect()))
}

/// La pièce de la société, sans verrou, ou `404`.
async fn piece_connue(
    state: &AppState,
    company_id: i64,
    document_id: i64,
) -> Result<JournalEntryDocument, AppError> {
    depot::find_by_id(&state.pool, company_id, document_id)
        .await?
        .ok_or(AppError::JournalEntryDocumentNotFound { document_id })
}

/// `GET /api/v1/journal-entry-documents/{docId}` : les octets joints. Fichier
/// absent ou d'une autre empreinte : `410`.
pub async fn get_document(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(document_id): Path<i64>,
) -> Result<Response, AppError> {
    let piece = piece_connue(&state, current_user.company_id, document_id).await?;
    let documents_dir = std::path::Path::new(state.config.documents_dir.as_str());
    let octets = match document_storage::read_document(documents_dir, &piece.storage_path) {
        Ok(o) => o,
        Err(ReadDocumentError::NotFound) => {
            return Err(AppError::JournalEntryDocumentGone { document_id });
        }
        Err(ReadDocumentError::InvalidPath) => {
            return Err(AppError::Internal(format!(
                "pièce jointe : chemin de stockage invalide ({document_id})"
            )));
        }
        Err(ReadDocumentError::Io(e)) => {
            return Err(AppError::Internal(format!("lecture de la pièce : {e}")));
        }
    };
    let (empreinte, _) = document_storage::sha256_of(&octets[..])
        .map_err(|e| AppError::Internal(format!("empreinte de la pièce : {e}")))?;
    if empreinte != piece.sha256 {
        return Err(AppError::JournalEntryDocumentGone { document_id });
    }
    Ok(document_storage::document_response(
        octets,
        type_servi(&piece),
        &piece.original_filename,
    ))
}

// ---------------------------------------------------------------------------
// Rattacher
// ---------------------------------------------------------------------------

/// Une tentative de rattacher (rejouée sur interblocage).
async fn rattacher(
    state: &AppState,
    user: &CurrentUser,
    document_id: i64,
    entry_id: i64,
) -> Result<Attachee, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    if !depot::lock_entry_in_tx(&mut tx, company_id, entry_id).await? {
        return Err(DbError::NotFound.into());
    }
    let gels = gels_de_l_ecriture(&mut tx, company_id, entry_id).await?;
    let source = depot::find_in_tx(&mut tx, company_id, document_id, Lecture::Verrouillante)
        .await?
        .ok_or(AppError::JournalEntryDocumentNotFound { document_id })?;
    // La règle « encore à rattacher » tient à cette lecture verrouillée.
    if let Some(journal_entry_id) = source.journal_entry_id {
        return Err(AppError::JournalEntryDocumentAlreadyAttached {
            document_id,
            journal_entry_id,
        });
    }
    exiger_le_geste(&gels, Gesture::AttachDocument)?;
    let deja = depot::find_same_in_tx(
        &mut tx,
        company_id,
        entry_id,
        &source.sha256,
        Lecture::Conseil,
    )
    .await?;
    let deja = match deja {
        Some(p) => Some(p),
        None => {
            exiger_une_place(&mut tx, company_id, entry_id).await?;
            match depot::attach_in_tx(&mut tx, company_id, document_id, entry_id).await {
                Ok(piece) => {
                    audit_log::insert_in_tx(
                        &mut tx,
                        NewAuditLogEntry::for_actor(
                            user.user_id,
                            user.api_key_id,
                            "journal_entry.document_attached",
                            "journal_entry_document",
                            document_id,
                            Some(detail_d_audit(&source, Some(entry_id))),
                        ),
                    )
                    .await?;
                    commit(tx).await?;
                    return Ok(Attachee {
                        piece,
                        doublon: false,
                    });
                }
                // Défense, comme à `joindre`.
                Err(DbError::UniqueConstraintViolation(_)) => None,
                Err(autre) => return Err(autre.into()),
            }
        }
    };
    // L'écriture porte déjà ce contenu : la pièce à rattacher disparaît.
    let gardee = match deja {
        Some(p) => p,
        None => doublon_apres_1062(&mut tx, company_id, entry_id, &source.sha256).await?,
    };
    let mut details = detail_d_audit(&source, Some(entry_id));
    details["kept_document_id"] = serde_json::json!(gardee.id);
    effacer_la_ligne(&mut tx, user, &source, details).await?;
    commit(tx).await?;
    Ok(Attachee {
        piece: gardee,
        doublon: true,
    })
}

/// `POST /api/v1/journal-entry-documents/{docId}/attach`.
pub async fn attach_document(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(document_id): Path<i64>,
    AttachExtractor(body): AttachExtractor,
) -> Result<Json<AttachedResponse>, AppError> {
    let rattachee = retry_app_on_deadlock("journal_entry_documents::attach", || {
        rattacher(&state, &current_user, document_id, body.journal_entry_id)
    })
    .await?;
    Ok(Json(AttachedResponse::from(&rattachee)))
}

// ---------------------------------------------------------------------------
// Effacer
// ---------------------------------------------------------------------------

/// L'issue d'un tour d'effacement.
enum Tour {
    Effacee,
    /// La pièce n'est plus celle qui a été lue (son écriture a disparu, ou elle
    /// en a changé) : rien n'est écrit, on relit.
    Recommencer,
}

/// Une tentative d'effacer la pièce `lue` (rejouée sur interblocage).
/// L'écriture d'abord, la pièce ensuite : l'écriture à verrouiller est celle de
/// la lecture d'avant, que la relecture verrouillée confirme.
async fn effacer(
    state: &AppState,
    user: &CurrentUser,
    lue: &JournalEntryDocument,
) -> Result<Tour, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let mut gels = Vec::new();
    if let Some(entry_id) = lue.journal_entry_id {
        if !depot::lock_entry_in_tx(&mut tx, company_id, entry_id).await? {
            return Ok(Tour::Recommencer);
        }
        gels = gels_de_l_ecriture(&mut tx, company_id, entry_id).await?;
    }
    let piece = depot::find_in_tx(&mut tx, company_id, lue.id, Lecture::Verrouillante)
        .await?
        .ok_or(AppError::JournalEntryDocumentNotFound {
            document_id: lue.id,
        })?;
    if piece.journal_entry_id != lue.journal_entry_id {
        return Ok(Tour::Recommencer);
    }
    exiger_le_geste(&gels, Gesture::DeleteDocument)?;
    let details = detail_d_audit(&piece, piece.journal_entry_id);
    effacer_la_ligne(&mut tx, user, &piece, details).await?;
    commit(tx).await?;
    Ok(Tour::Effacee)
}

/// `DELETE /api/v1/journal-entry-documents/{docId}` : la ligne disparaît, le
/// fichier reste. Après [`TOURS_D_EFFACEMENT`] tours sur une pièce qui change
/// sans cesse d'écriture : `409 OPTIMISTIC_LOCK_CONFLICT`.
pub async fn delete_document(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(document_id): Path<i64>,
) -> Result<StatusCode, AppError> {
    for _ in 0..TOURS_D_EFFACEMENT {
        let lue = piece_connue(&state, current_user.company_id, document_id).await?;
        let tour = retry_app_on_deadlock("journal_entry_documents::delete", || {
            effacer(&state, &current_user, &lue)
        })
        .await?;
        if matches!(tour, Tour::Effacee) {
            return Ok(StatusCode::NO_CONTENT);
        }
    }
    Err(DbError::OptimisticLockConflict.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC3 — le nom : contrôles retirés, 255 octets au plus, extension gardée,
    /// coupé entre deux caractères, repli. Tue M4 (`truncate_bytes` sur le nom
    /// entier).
    #[test]
    fn le_nom_garde_son_extension_et_ne_depasse_pas_255_octets() {
        assert_eq!(nom_de_la_piece(Some("re\u{7}çu\n.pdf"), "pdf"), "reçu.pdf");
        assert_eq!(nom_de_la_piece(Some("  reçu.pdf  "), "pdf"), "reçu.pdf");
        assert_eq!(nom_de_la_piece(None, "bin"), "piece.bin");
        for vide in [
            "",
            "   ",
            "\t\t",
            "\u{1}\u{2}",
            " \u{a0}\t",
            "\u{200B}",
            ".",
            " .. ",
        ] {
            assert_eq!(nom_de_la_piece(Some(vide), "png"), "piece.png", "{vide:?}");
        }

        // Rien que l'extension.
        assert_eq!(nom_de_la_piece(Some("\u{200B}.pdf"), "pdf"), "piece.pdf");
        assert_eq!(nom_de_la_piece(Some("  .pdf"), "bin"), "piece.pdf");

        // Sens d'écriture et invisibles : le nom affiché dit la vraie extension.
        assert_eq!(
            nom_de_la_piece(Some("facture\u{202E}fdp\u{2066}.\u{200B}exe"), "bin"),
            "facturefdp.exe"
        );

        // Séparateurs de chemin : le nom n'en porte aucun, où qu'ils soient.
        for (brut, attendu) in [
            ("../dossier/reçu.pdf", ".._dossier_reçu.pdf"),
            (r"C:\scans\reçu.pdf", "C:_scans_reçu.pdf"),
            ("reçu.pdf/", "reçu.pdf_"),
            ("/", "piece.pdf"),
            (r"\\", "piece.pdf"),
            ("../", "piece.pdf"),
        ] {
            assert_eq!(nom_de_la_piece(Some(brut), "pdf"), attendu, "{brut:?}");
        }

        // 300 octets accentués : 148 « é » (296 octets) et « .pdf ».
        let long = format!("{}.pdf", "é".repeat(148));
        assert_eq!(long.len(), 300);
        let coupe = nom_de_la_piece(Some(&long), "pdf");
        // 251 octets restent au nom : 125 « é », coupés entre deux caractères.
        assert_eq!(coupe, format!("{}.pdf", "é".repeat(125)));

        // Ce qui suit le point dépasse 16 octets : pas une extension.
        let sans = format!("a.{}", "b".repeat(300));
        let coupe = nom_de_la_piece(Some(&sans), "bin");
        assert_eq!(coupe, format!("a.{}", "b".repeat(253)));
        assert_eq!(coupe.len(), FILENAME_MAX_BYTES);

        // Les deux côtés de la borne de 16 octets.
        let seize = format!("{}.{}", "n".repeat(300), "x".repeat(16));
        assert!(nom_de_la_piece(Some(&seize), "bin").ends_with(&format!(".{}", "x".repeat(16))));
        let dix_sept = format!("{}.{}", "n".repeat(300), "x".repeat(17));
        assert_eq!(nom_de_la_piece(Some(&dix_sept), "bin"), "n".repeat(255));

        // À la borne, le nom reste entier.
        let juste = format!("{}.pdf", "n".repeat(251));
        assert_eq!(nom_de_la_piece(Some(&juste), "pdf"), juste);
    }

    /// Les bornes sont celles que la documentation annonce.
    #[test]
    fn les_bornes_sont_celles_de_la_documentation() {
        assert_eq!((MAX_BYTES, MAX_PER_ENTRY), (10_485_760, 50));
    }
}
