//! Le **PDF d'origine** d'une facture (Story 115-1, Epic 115, refs #1609).
//!
//! `PUT /api/v1/invoices/{id}/original-pdf` (multipart `file`) joint à une
//! facture le PDF que le client a reçu, quand un autre outil l'a émise. Kesh le
//! garde tel quel : [`super::issued_invoice_pdf`] sert ces octets et ne rend
//! plus jamais le PDF de Kesh pour cette facture. Comptable, Administrateur, clé
//! `read-write`.
//!
//! **Joindre un original, c'est joindre une pièce** : la forme, la taille, le nom
//! et les gels sont ceux de [`super::journal_entry_documents`], jugés sur
//! l'écriture de vente. Seule différence : le fichier doit être un PDF, reconnu à
//! ses octets.
//!
//! **Un brouillon** n'en reçoit un que s'il a été créé comme émis ailleurs (Story
//! 115-3b), et ne le remplace pas ([`exiger_un_statut_qui_recoit`]).
//!
//! **Ordre des contrôles** : facture inconnue, brouillon, gel de
//! [`Gesture::AttachDocument`], même PDF (rien ne s'écrit), envoyée par Kesh,
//! autre PDF déjà présent.
//!
//! **Remplacer** (`?replace=true`) : un autre PDF déjà présent, de Kesh ou
//! d'origine, cède la place, si aucun gel ne refuse [`Gesture::DeleteDocument`].
//! L'ancien PDF devient une pièce de l'écriture de vente ([`conserver_l_ancien`]) :
//! il se retrouve, et suit la sauvegarde. L'audit porte les deux empreintes.
//!
//! **Ordre des verrous** : la facture d'abord, première instruction de la
//! transaction, comme `invoices::unvalidate`, le règlement et l'avoir ; puis ceux
//! d'une pièce jointe ([`depot::lock_entry_in_tx`] et la suite).
//!
//! **Fichier** : écrit une fois, hors du rejeu d'interblocage, après une lecture
//! préalable de la facture. Un refus tardif laisse un fichier sans référence.

use axum::Extension;
use axum::Json;
use axum::extract::multipart::{Multipart, MultipartRejection};
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use kesh_core::accounting::freezes::{Gel, Gesture};
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{DocumentMeta, Invoice};
use kesh_db::errors::DbError;
use kesh_db::repositories::invoices::{self, FrozenPdf};
use kesh_db::repositories::{audit_log, journal_entry_documents as depot};
use kesh_i18n::{FluentArgs, format_date};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::document_storage::{ContentKind, detect_signature, mime_for_ext};
use crate::errors::{AppError, t_args};
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;

use super::issued_invoice_pdf::{FrozenFile, client_language, read_checked};
use super::journal_entry_documents::{
    ajouter_sous_verrou, ecrire_le_fichier, exiger_le_geste, gels_de_l_ecriture,
    lire_le_formulaire, nom_de_la_piece,
};
use super::tx::{begin, commit};
use super::vat::requete;

/// L'extension d'un PDF d'origine.
const EXT: &str = "pdf";

/// La réponse de [`put_original_pdf`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginalPdfResponse {
    pub invoice_id: i64,
    pub sha256: String,
    pub size_bytes: i64,
    /// `true` : la facture portait déjà ce PDF. Rien n'a changé en base ; un
    /// fichier perdu est rétabli.
    pub duplicate: bool,
    /// `true` : un autre PDF a cédé la place.
    pub replaced: bool,
    /// La pièce de l'écriture de vente qui garde l'ancien PDF ; `null` sans
    /// remplacement, ou si son fichier manquait ou était altéré.
    pub replaced_document_id: Option<i64>,
}

/// Les paramètres de [`put_original_pdf`].
#[derive(Debug, Deserialize)]
pub struct OriginalPdfQuery {
    /// Remplacer un autre PDF déjà présent.
    #[serde(default)]
    pub replace: bool,
}

/// Ce que [`joindre`] a fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Issue {
    Doublon,
    Joint,
    /// La pièce qui garde l'ancien PDF, s'il restait de quoi le garder.
    Remplace(Option<i64>),
}

/// Un brouillon de Kesh ne reçoit pas de PDF d'origine. Celui d'une facture créée
/// comme émise ailleurs (Story 115-3b) en reçoit un, sans pouvoir le remplacer :
/// garder l'ancien demande l'écriture de vente ([`conserver_l_ancien`]), qu'un
/// brouillon n'a pas. Le même PDF reste un doublon.
fn exiger_un_statut_qui_recoit(facture: &Invoice, sha256: &str) -> Result<(), AppError> {
    let admis = facture.status != "draft"
        || (facture.external_request_sha256.is_some()
            && facture.pdf_sha256.as_deref().is_none_or(|p| p == sha256));
    if admis {
        Ok(())
    } else {
        Err(AppError::InvoiceNotValidated)
    }
}

/// Les gels de l'écriture de vente, sous ses verrous. Une facture sans écriture
/// n'en a aucun.
async fn gels_de_la_facture(
    tx: &mut Transaction<'_, MySql>,
    facture: &Invoice,
) -> Result<Vec<Gel>, AppError> {
    let Some(entry_id) = facture.journal_entry_id else {
        return Ok(Vec::new());
    };
    if !depot::lock_entry_in_tx(tx, facture.company_id, entry_id).await? {
        return Err(AppError::Internal(format!(
            "facture {} : écriture {entry_id} introuvable",
            facture.id
        )));
    }
    gels_de_l_ecriture(tx, facture.company_id, entry_id).await
}

/// Garde le PDF que l'original remplace : une pièce de l'écriture de vente, sous
/// le verrou que [`gels_de_la_facture`] a pris. Rend l'identifiant de la pièce, ou
/// `None` si le fichier manque ou est altéré : il n'y a plus rien à garder.
async fn conserver_l_ancien(
    tx: &mut Transaction<'_, MySql>,
    state: &AppState,
    user: &CurrentUser,
    facture: &Invoice,
) -> Result<Option<i64>, AppError> {
    let (Some(entry_id), Some(chemin), Some(sha256)) = (
        facture.journal_entry_id,
        facture.pdf_storage_path.as_deref(),
        facture.pdf_sha256.as_deref(),
    ) else {
        return Err(AppError::Internal(format!(
            "facture {} : PDF à remplacer sans écriture ou sans fichier",
            facture.id
        )));
    };
    let dossier = std::path::Path::new(state.config.documents_dir.as_str());
    let FrozenFile::Intact(octets) = read_checked(dossier, chemin, sha256).await? else {
        return Ok(None);
    };
    let numero = facture.invoice_number.as_deref().unwrap_or_default();
    let jour = format_date(&state.horloge.aujourd_hui());
    let mut args = FluentArgs::new();
    args.set("number", numero.to_string());
    args.set("date", jour.clone());
    let nom = t_args(
        "invoice-replaced-pdf-filename",
        &format!("Facture {numero} - PDF remplacé le {jour}.pdf"),
        &args,
    );
    let meta = DocumentMeta {
        storage_path: chemin.to_string(),
        original_filename: nom_de_la_piece(Some(&nom), EXT),
        sha256: sha256.to_string(),
        mime_type: mime_for_ext(EXT).to_string(),
        byte_size: octets.len() as i64,
    };
    let gardee = ajouter_sous_verrou(tx, state, user, entry_id, &meta).await?;
    Ok(Some(gardee.piece.id))
}

/// Une tentative de joindre (rejouée sur interblocage).
async fn joindre(
    state: &AppState,
    user: &CurrentUser,
    invoice_id: i64,
    meta: &DocumentMeta,
    pdf: &FrozenPdf,
    replace: bool,
) -> Result<Issue, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let facture = invoices::find_scoped_for_update_in_tx(&mut tx, company_id, invoice_id)
        .await?
        .ok_or(DbError::NotFound)?;
    exiger_un_statut_qui_recoit(&facture, &pdf.sha256)?;
    let gels = gels_de_la_facture(&mut tx, &facture).await?;
    exiger_le_geste(&gels, Gesture::AttachDocument)?;
    if facture.pdf_sha256.as_deref() == Some(pdf.sha256.as_str()) {
        return Ok(Issue::Doublon);
    }
    // Le client a reçu le PDF de Kesh : c'est lui, le document émis. Vaut aussi
    // sans PDF figé, pour un envoi antérieur au gel des PDF.
    if facture.emailed_at.is_some() {
        return Err(AppError::InvoiceOriginalPdfEmailed);
    }
    let mut details = serde_json::json!({
        "fileName": meta.original_filename,
        "sizeBytes": meta.byte_size,
        "pdfSha256": meta.sha256,
    });
    let mut issue = Issue::Joint;
    if let Some(ancien) = &facture.pdf_sha256 {
        if !replace {
            return Err(AppError::InvoiceOriginalPdfDifferent);
        }
        exiger_le_geste(&gels, Gesture::DeleteDocument)?;
        details["oldPdfSha256"] = ancien.as_str().into();
        details["oldPdfOrigin"] = facture.pdf_origin.as_str().into();
        let gardee = conserver_l_ancien(&mut tx, state, user, &facture).await?;
        details["replacedDocumentId"] = gardee.into();
        issue = Issue::Remplace(gardee);
    }
    invoices::set_original_pdf_in_tx(&mut tx, company_id, invoice_id, pdf).await?;
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "invoice.original_pdf_attached",
            "invoice",
            invoice_id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(issue)
}

/// `PUT /api/v1/invoices/{id}/original-pdf[?replace=true]`.
pub async fn put_original_pdf(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    query: Result<Query<OriginalPdfQuery>, QueryRejection>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Json<OriginalPdfResponse>, AppError> {
    let replace = requete(query)?.replace;
    // (1) La forme, la taille et le type : aucune entrée-sortie.
    let fichier = lire_le_formulaire(multipart).await?;
    if detect_signature(&fichier.octets) != ContentKind::Pdf {
        return Err(AppError::InvoiceOriginalPdfInvalid);
    }
    let nom = nom_de_la_piece(fichier.nom.as_deref(), EXT);
    // (2) Lecture préalable : une facture inconnue ou un brouillon qui ne le
    // reçoit pas n'écrivent aucun fichier.
    let company = get_company_for(&current_user, &state.pool).await?;
    let facture = invoices::find_by_id(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    let sha256 = format!("{:x}", Sha256::digest(&fichier.octets));
    exiger_un_statut_qui_recoit(&facture, &sha256)?;
    // Kesh ne lit pas le PDF : il note la langue du client.
    let langue = client_language(&state.pool, &company, &facture).await?;
    // (3) Le fichier, nommé par son contenu (idempotent ; répare un fichier
    // absent ou altéré).
    let meta = ecrire_le_fichier(&state, fichier.octets, EXT, nom).await?;
    let pdf = FrozenPdf {
        storage_path: meta.storage_path.clone(),
        sha256: meta.sha256.clone(),
        language: langue.as_str().to_string(),
    };
    // (4) La transaction.
    let issue = retry_app_on_deadlock("invoice_original_pdf::attach", || {
        joindre(&state, &current_user, id, &meta, &pdf, replace)
    })
    .await?;
    Ok(Json(OriginalPdfResponse {
        invoice_id: id,
        sha256: meta.sha256,
        size_bytes: meta.byte_size,
        duplicate: issue == Issue::Doublon,
        replaced: matches!(issue, Issue::Remplace(_)),
        replaced_document_id: match issue {
            Issue::Remplace(gardee) => gardee,
            Issue::Doublon | Issue::Joint => None,
        },
    }))
}
