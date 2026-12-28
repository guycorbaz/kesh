//! Routes `/api/v1/vat-returns/{id}/documents` — les pièces d'un décompte de
//! TVA déposé (Story 84-6a, Epic 84, TVA-4 de la conception, § 6.2) : le XML
//! envoyé, le PDF rendu par le portail de l'AFC et toute autre pièce reçue.
//!
//! - `POST /vat-returns/{id}/documents` (multipart `kind`, `file`) : joint une
//!   pièce à un décompte `filed`, `reopened` ou `superseded` — jamais à un
//!   brouillon (`409 VAT_RETURN_NOT_FILED`). Comptable et Administrateur, clés
//!   `read-write`. `201`, ou `200` pour une pièce identique déjà jointe
//!   (`duplicate: true`, idempotence d'un envoi rejoué). Tracé
//!   `vat_return.document_added`.
//! - `GET /vat-returns/{id}/documents` : la liste ; `GET
//!   /vat-returns/{id}/documents/{docId}` : les octets. Tous rôles, toutes
//!   clés ; lectures par `services::depots_tva` (C-3a-12).
//! - **Aucune route de suppression** (C-6a-4) : une pièce se conserve dix ans
//!   (vingt pour un immeuble), art. 70 al. 2-3 et 42 al. 6 LTVA ; un `DELETE`
//!   rend `405`.
//!
//! Les pièces de **tout genre de décompte** se joignent par cette route :
//! initial, rectificatif et concordance annuelle (période 0), le verrou de
//! `lock_for_update_in_tx` prenant les versions de la période du décompte.
//!
//! **Type contrôlé par le contenu** (AC-3), jamais par le nom ni par le
//! `Content-Type` du client (`document_storage::detect_content_kind`). Le
//! fichier est écrit sous `{sha256}.{ext}` par `document_storage::store_document`
//! (le nom d'origine ne sert qu'à l'affichage), **avant** la transaction (angle
//! mort écrit, C-6a-8 : un refus tardif laisse un fichier sans ligne,
//! inoffensif).
//!
//! **Ordre des verrous** (C-0-8, C-0-13) : la transaction prend d'abord
//! `vat_returns::lock_for_update_in_tx` (rangs 1, 2 et 4 — la sentinelle de
//! société comprise, nécessaire : l'`INSERT` d'une pièce pose un verrou partagé
//! de clé étrangère sur `companies`, qui pris après la ligne du décompte
//! croiserait le dépôt et la réouverture). Aucun appel séparé à la sentinelle.
//! Enveloppée de `retry_app_on_deadlock` (opération
//! `vat_return_documents::add`), par défense.

use axum::Extension;
use axum::Json;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use kesh_core::accounting::vat_returns::VatReturnStatus;
use kesh_core::horloge::Horloge;
use kesh_db::entities::DocumentMeta;
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::vat_return::{VatReturnDocumentRecord, VatReturnRecord};
use kesh_db::errors::DbError;
use kesh_db::repositories::vat_return_documents::{self, NewVatReturnDocument};
use kesh_db::repositories::{audit_log, vat_returns};
use serde::Serialize;
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::document_storage::{self, ContentKind, ReadDocumentError, detect_content_kind};
use crate::errors::{AppError, t};
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;
use crate::routes::provider_imports::{FILENAME_MAX_BYTES, truncate_bytes};
use crate::services::acces::ContexteAcces;
use crate::services::depots_tva::{
    self, EXIGENCE_DEPOSER, GenreDePiece, PieceDuDepot, concordance_avec_l_instantane,
};

use super::tx::{begin, commit};

/// Taille maximale d'une pièce, en octets (AC-2, C-6a-2) : **la seule**
/// déclaration (la garde Vitest de 84-6b lit cette ligne ; la couche de
/// `lib.rs` l'importe).
pub(crate) const VAT_DOCUMENT_MAX_BYTES: usize = 10 * 1024 * 1024;

/// L'enveloppe multipart admise au-delà de la pièce par la couche
/// `DefaultBodyLimit` de la route (champ `kind`, en-têtes des parties).
pub(crate) const VAT_DOCUMENT_ENVELOPE_BYTES: usize = 64 * 1024;

/// Code de l'avertissement d'un XML envoyé qui n'est pas celui de l'instantané
/// (AC-7).
pub const WARNING_XML_SENT_DIFFERS: &str = "VAT_XML_SENT_DIFFERS";

/// Code de l'avertissement d'une pièce identique déjà jointe sous un autre
/// genre (AC-6).
pub const WARNING_DOCUMENT_ALREADY_ATTACHED: &str = "VAT_DOCUMENT_ALREADY_ATTACHED";

// ---------------------------------------------------------------------------
// Forme de la requête (AC-1, AC-2, AC-3)
// ---------------------------------------------------------------------------

/// Les deux champs du formulaire, lus et bornés.
struct Formulaire {
    kind: GenreDePiece,
    nom: Option<String>,
    octets: axum::body::Bytes,
}

/// Une erreur du flux multipart : le dépassement de la couche
/// `DefaultBodyLimit` rend `413 VAT_DOCUMENT_TOO_LARGE` (motif de
/// `bank_imports::map_multipart_err`), le reste `400 VALIDATION_ERROR`.
fn map_multipart_err(e: axum::extract::multipart::MultipartError) -> AppError {
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::VatDocumentTooLarge {
            max_bytes: VAT_DOCUMENT_MAX_BYTES,
        };
    }
    let msg = e.to_string();
    let bas = msg.to_ascii_lowercase();
    if bas.contains("too large") || bas.contains("body limit") {
        return AppError::VatDocumentTooLarge {
            max_bytes: VAT_DOCUMENT_MAX_BYTES,
        };
    }
    AppError::Validation(format!("Multipart invalide : {msg}"))
}

/// Lit le formulaire (AC-1) : `kind` et `file`, chacun une fois ; un champ
/// inconnu, manquant ou dupliqué, un `kind` hors liste, un fichier vide →
/// `400 VALIDATION_ERROR` qui nomme le champ ; au-delà de
/// [`VAT_DOCUMENT_MAX_BYTES`] → `413 VAT_DOCUMENT_TOO_LARGE` (AC-2).
async fn lire_le_formulaire(mut multipart: Multipart) -> Result<Formulaire, AppError> {
    let mut kind: Option<GenreDePiece> = None;
    let mut fichier: Option<(Option<String>, axum::body::Bytes)> = None;
    while let Some(field) = multipart.next_field().await.map_err(map_multipart_err)? {
        let nom = field.name().unwrap_or("").to_string();
        match nom.as_str() {
            "kind" => {
                if kind.is_some() {
                    return Err(AppError::Validation(
                        "kind : champ donné plus d'une fois".into(),
                    ));
                }
                let texte = field.text().await.map_err(map_multipart_err)?;
                let genre = GenreDePiece::depuis(texte.trim()).ok_or_else(|| {
                    AppError::Validation(format!(
                        "kind : « {} » n'est pas un genre de pièce (xml_sent, portal_pdf, other)",
                        texte.trim()
                    ))
                })?;
                kind = Some(genre);
            }
            "file" => {
                if fichier.is_some() {
                    return Err(AppError::Validation(
                        "file : champ donné plus d'une fois".into(),
                    ));
                }
                let nom_d_origine = field.file_name().map(str::to_string);
                let octets = field.bytes().await.map_err(map_multipart_err)?;
                fichier = Some((nom_d_origine, octets));
            }
            autre => {
                // Revue P1, L6 : un champ sans nom se dit tel.
                let autre = if autre.is_empty() {
                    "(sans nom)"
                } else {
                    autre
                };
                return Err(AppError::Validation(format!(
                    "{autre} : champ inconnu (attendus : kind, file)"
                )));
            }
        }
    }
    let kind = kind.ok_or_else(|| AppError::Validation("kind : champ requis".into()))?;
    let (nom, octets) =
        fichier.ok_or_else(|| AppError::Validation("file : champ requis".into()))?;
    if octets.is_empty() {
        return Err(AppError::Validation("file : le fichier est vide".into()));
    }
    if octets.len() > VAT_DOCUMENT_MAX_BYTES {
        return Err(AppError::VatDocumentTooLarge {
            max_bytes: VAT_DOCUMENT_MAX_BYTES,
        });
    }
    Ok(Formulaire { kind, nom, octets })
}

/// Le type admis pour un genre (AC-3) : le `xml_sent` est un XML bien formé,
/// le `portal_pdf` un PDF, une `other` un PDF, un PNG, un JPEG ou un XML bien
/// formé ; le type enregistré est celui **détecté**. Sinon `400
/// VAT_DOCUMENT_INVALID_TYPE { kind, detected }`.
pub fn type_admis(kind: GenreDePiece, detecte: ContentKind) -> Result<ContentKind, AppError> {
    let admis = match kind {
        GenreDePiece::XmlEnvoye => detecte == ContentKind::Xml,
        GenreDePiece::PdfDuPortail => detecte == ContentKind::Pdf,
        GenreDePiece::Autre => detecte != ContentKind::Unknown,
    };
    if admis {
        Ok(detecte)
    } else {
        Err(AppError::VatDocumentInvalidType {
            kind: kind.as_str(),
            detected: detecte.as_str(),
        })
    }
}

/// Le nom d'origine affiché (AC-5) : caractères de contrôle retirés, rogné,
/// borné à [`FILENAME_MAX_BYTES`] octets ; à défaut, `piece.<ext>`. Jamais un
/// chemin : il ne sert qu'à l'affichage et au téléchargement.
pub fn nom_d_origine(brut: Option<&str>, ext: &str) -> String {
    let propre: String = brut
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let propre = truncate_bytes(propre.trim(), FILENAME_MAX_BYTES);
    if propre.is_empty() {
        format!("piece.{ext}")
    } else {
        propre
    }
}

// ---------------------------------------------------------------------------
// Écriture (AC-4 à AC-8)
// ---------------------------------------------------------------------------

/// Un décompte auquel une pièce se joint (AC-4, C-6a-3) : `filed`, `reopened`
/// ou `superseded` ; un brouillon → `409 VAT_RETURN_NOT_FILED`.
fn exiger_un_depot(v: &VatReturnRecord) -> Result<(), AppError> {
    match v.status()? {
        VatReturnStatus::Draft => Err(AppError::VatReturnNotFiled {
            vat_return_id: v.id,
            status: VatReturnStatus::Draft.as_str(),
            route: crate::errors::RouteNonDepose::Piece,
        }),
        VatReturnStatus::Filed | VatReturnStatus::Reopened | VatReturnStatus::Superseded => Ok(()),
    }
}

/// Ce que la transaction d'une pièce a fait.
#[derive(Debug)]
pub struct PieceEnregistree {
    /// La pièce insérée, ou la pièce identique déjà jointe.
    pub piece: VatReturnDocumentRecord,
    /// `true` si la pièce était déjà jointe (aucune ligne ni trace neuve).
    pub doublon: bool,
    /// L'empreinte du XML de l'instantané, lue sous verrou.
    pub xml_sha256: Option<String>,
}

/// La transaction d'une pièce (AC-4, AC-6, AC-8), **première instruction**
/// `lock_for_update_in_tx` (rangs 1, 2 et 4, sentinelle comprise), puis le
/// statut relu, la pièce identique cherchée, l'insertion à l'instant de
/// l'horloge injectable et l'audit `vat_return.document_added`. Publique pour
/// la sonde de verrou des tests (mutation 8).
pub async fn enregistrer_piece_in_tx(
    tx: &mut Transaction<'_, MySql>,
    user: &CurrentUser,
    horloge: &dyn Horloge,
    id: i64,
    kind: GenreDePiece,
    meta: &DocumentMeta,
) -> Result<PieceEnregistree, AppError> {
    let company_id = user.company_id;
    let v = vat_returns::lock_for_update_in_tx(tx, company_id, id)
        .await
        .map_err(|e| match e {
            DbError::NotFound => AppError::VatReturnNotFound { vat_return_id: id },
            autre => AppError::Database(autre),
        })?;
    exiger_un_depot(&v)?;
    if let Some(existante) =
        vat_return_documents::find_same_in_tx(tx, company_id, id, &meta.sha256).await?
    {
        return Ok(PieceEnregistree {
            piece: existante,
            doublon: true,
            xml_sha256: v.xml_sha256,
        });
    }
    let uploaded_at = horloge.maintenant().naive_utc();
    let nouvelle = NewVatReturnDocument {
        vat_return_id: id,
        company_id,
        kind: kind.as_str(),
        storage_path: &meta.storage_path,
        original_filename: &meta.original_filename,
        mime_type: &meta.mime_type,
        size_bytes: meta.byte_size,
        sha256: &meta.sha256,
        uploaded_at,
        uploaded_by: user.user_id,
    };
    let piece = match vat_return_documents::insert_in_tx(tx, &nouvelle).await {
        Ok(p) => p,
        // Défense : sous le verrou de l'AC-4, la course de deux envois est
        // fermée ; une violation d'unicité est relue et rendue comme doublon,
        // jamais en 500.
        Err(DbError::UniqueConstraintViolation(_)) => {
            let existante = vat_return_documents::find_same_in_tx(tx, company_id, id, &meta.sha256)
                .await?
                .ok_or_else(|| {
                    AppError::Internal(format!(
                        "vat_return_documents : pièce {} du décompte {id} introuvable \
                             après une violation d'unicité",
                        meta.sha256
                    ))
                })?;
            return Ok(PieceEnregistree {
                piece: existante,
                doublon: true,
                xml_sha256: v.xml_sha256,
            });
        }
        Err(autre) => return Err(autre.into()),
    };
    let mut details = serde_json::json!({
        "document_id": piece.id,
        "kind": piece.kind,
        "original_filename": piece.original_filename,
        "sha256": piece.sha256,
        "size_bytes": piece.size_bytes,
        "mime_type": piece.mime_type,
    });
    if let Some(concorde) =
        concordance_avec_l_instantane(&piece.kind, &piece.sha256, v.xml_sha256.as_deref())
    {
        details["matches_snapshot"] = serde_json::json!(concorde);
    }
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.document_added",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    Ok(PieceEnregistree {
        piece,
        doublon: false,
        xml_sha256: v.xml_sha256,
    })
}

/// Un avertissement de la réponse : signalé, jamais refusé (C-6a-12).
#[derive(Debug, Clone, Serialize)]
pub struct Avertissement {
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// La réponse du `POST` (AC-5, arbitrage A6).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceAjoutee {
    pub document: PieceDuDepot,
    pub duplicate: bool,
    pub xml_matches_snapshot: Option<bool>,
    pub warnings: Vec<Avertissement>,
}

/// Les avertissements d'une pièce enregistrée (AC-6, AC-7).
fn avertissements(
    piece: &PieceDuDepot,
    doublon: bool,
    demande: GenreDePiece,
) -> Vec<Avertissement> {
    let mut sortie = Vec::new();
    if doublon && piece.kind != demande.as_str() {
        sortie.push(Avertissement {
            code: WARNING_DOCUMENT_ALREADY_ATTACHED,
            message: t(
                "vat-return-document-warning-already-attached",
                "Cette pièce est déjà jointe au décompte sous un autre genre : la pièce existante est conservée.",
            ),
            details: Some(serde_json::json!({
                "existingKind": piece.kind,
                "requestedKind": demande.as_str(),
            })),
        });
    }
    if piece.xml_matches_snapshot == Some(false) {
        sortie.push(Avertissement {
            code: WARNING_XML_SENT_DIFFERS,
            message: t(
                "vat-return-document-warning-xml-sent-differs",
                "Le XML envoyé n’est pas celui du dépôt enregistré dans Kesh : vérifiez le fichier transmis au portail. La pièce est conservée.",
            ),
            details: None,
        });
    }
    sortie
}

/// Une tentative de la transaction d'une pièce (rejouée sur interblocage).
async fn ajouter(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    kind: GenreDePiece,
    meta: &DocumentMeta,
) -> Result<PieceEnregistree, AppError> {
    let mut tx = begin(state).await?;
    let r = enregistrer_piece_in_tx(&mut tx, user, &*state.horloge, id, kind, meta).await?;
    commit(tx).await?;
    Ok(r)
}

/// `POST /api/v1/vat-returns/{id}/documents` (AC-1 à AC-8).
pub async fn post_document(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    multipart: Multipart,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    // (1) Forme, taille et type : aucune entrée-sortie.
    let formulaire = lire_le_formulaire(multipart).await?;
    let contenu = type_admis(formulaire.kind, detect_content_kind(&formulaire.octets))?;
    let ext = contenu
        .ext()
        .ok_or_else(|| AppError::Internal("type de pièce admis sans extension".to_string()))?;
    let nom = nom_d_origine(formulaire.nom.as_deref(), ext);
    // (2) Lecture préalable sans verrou : un décompte inconnu, d'une autre
    // société, ou un brouillon n'écrit aucun fichier (AC-8).
    let v = vat_returns::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })?;
    exiger_un_depot(&v)?;
    // (3) Le fichier, nommé par son contenu (idempotent).
    let documents_dir = std::path::Path::new(state.config.documents_dir.as_str());
    let meta = document_storage::store_document(
        documents_dir,
        &formulaire.octets,
        ext,
        &nom,
        contenu.mime(),
    )
    .map_err(|e| AppError::Internal(format!("écriture de la pièce : {e}")))?;
    // (4) La transaction : verrous, statut relu, doublon, insertion, audit.
    let kind = formulaire.kind;
    let enregistree = retry_app_on_deadlock("vat_return_documents::add", || {
        ajouter(&state, &current_user, id, kind, &meta)
    })
    .await?;
    let document = depots_tva::piece_de_l_enregistrement(
        &acces,
        &state.lecture(),
        &enregistree.piece,
        enregistree.xml_sha256.as_deref(),
    )
    .await?;
    let warnings = avertissements(&document, enregistree.doublon, formulaire.kind);
    let statut = if enregistree.doublon {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    let corps = PieceAjoutee {
        xml_matches_snapshot: document.xml_matches_snapshot,
        document,
        duplicate: enregistree.doublon,
        warnings,
    };
    Ok((statut, Json(corps)).into_response())
}

// ---------------------------------------------------------------------------
// Lectures (AC-9, AC-10)
// ---------------------------------------------------------------------------

/// `GET /api/v1/vat-returns/{id}/documents` (AC-9) : tableau nu.
pub async fn list_documents(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<PieceDuDepot>>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::pieces_du_depot(&acces, &state.lecture(), id).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}/documents/{docId}` (AC-10) : les octets,
/// `Content-Type` enregistré, `attachment`, `nosniff`. Fichier absent ou
/// d'empreinte différente → `410 VAT_RETURN_DOCUMENT_GONE`, jamais 500.
pub async fn get_document(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, document_id)): Path<(i64, i64)>,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    let piece = depots_tva::piece_a_servir(&acces, &state.lecture(), id, document_id).await?;
    let documents_dir = std::path::Path::new(state.config.documents_dir.as_str());
    let octets = match document_storage::read_document(documents_dir, &piece.storage_path) {
        Ok(o) => o,
        Err(ReadDocumentError::NotFound) => {
            return Err(AppError::VatReturnDocumentGone { document_id });
        }
        Err(ReadDocumentError::InvalidPath) => {
            return Err(AppError::Internal(format!(
                "pièce de décompte : chemin de stockage invalide ({document_id})"
            )));
        }
        Err(ReadDocumentError::Io(e)) => {
            return Err(AppError::Internal(format!("lecture de la pièce : {e}")));
        }
    };
    // C-6a-13 : un fichier altéré n'est plus la pièce conservée.
    let (empreinte, _) = document_storage::sha256_of(&octets[..])
        .map_err(|e| AppError::Internal(format!("empreinte de la pièce : {e}")))?;
    if empreinte != piece.sha256 {
        return Err(AppError::VatReturnDocumentGone { document_id });
    }
    // Story 41-1 (AC3) — type, `attachment` et `nosniff` par la réponse partagée.
    Ok(document_storage::document_response(
        octets,
        &piece.mime_type,
        &piece.original_filename,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-3 — la table des types admis par genre.
    #[test]
    fn type_admis_par_genre() {
        use ContentKind::*;
        use GenreDePiece::*;
        for (genre, detecte, admis) in [
            (XmlEnvoye, Xml, true),
            (XmlEnvoye, Pdf, false),
            (XmlEnvoye, Unknown, false),
            (PdfDuPortail, Pdf, true),
            (PdfDuPortail, Xml, false),
            (PdfDuPortail, Png, false),
            (Autre, Pdf, true),
            (Autre, Png, true),
            (Autre, Jpeg, true),
            (Autre, Xml, true),
            (Autre, Unknown, false),
        ] {
            assert_eq!(
                type_admis(genre, detecte).is_ok(),
                admis,
                "{genre:?} / {detecte:?}"
            );
        }
        match type_admis(PdfDuPortail, Xml) {
            Err(AppError::VatDocumentInvalidType { kind, detected }) => {
                assert_eq!((kind, detected), ("portal_pdf", "xml"));
            }
            autre => panic!("refus typé attendu : {autre:?}"),
        }
    }

    /// AC-5 — le nom d'origine : contrôles retirés, borné à 255 octets, repli.
    #[test]
    fn nom_d_origine_borne_et_propre() {
        assert_eq!(
            nom_d_origine(Some("déc\u{7}ompte.pdf"), "pdf"),
            "décompte.pdf"
        );
        assert_eq!(nom_d_origine(None, "xml"), "piece.xml");
        assert_eq!(nom_d_origine(Some("  \n "), "pdf"), "piece.pdf");
        let long = "é".repeat(200);
        let borne = nom_d_origine(Some(&long), "pdf");
        assert!(borne.len() <= FILENAME_MAX_BYTES);
        assert_eq!(borne.len(), 254, "coupé sur une frontière de caractère");
        // Story 120-10 (#2287) — un nom long garde son extension.
        let long = format!("{}.pdf", "é".repeat(200));
        assert_eq!(
            nom_d_origine(Some(&long), "pdf"),
            format!("{}.pdf", "é".repeat(125))
        );
        // Story 120-10 (#2284) — invisibles et sens d'écriture retirés.
        assert_eq!(
            nom_d_origine(Some("quittance\u{202E}lmx\u{200B}.pdf"), "pdf"),
            "quittancelmx.pdf"
        );
    }

    /// La constante est celle de la fiche (AC-2) : 10 Mio.
    #[test]
    fn la_borne_est_de_dix_mio() {
        assert_eq!(VAT_DOCUMENT_MAX_BYTES, 10_485_760);
    }
}
