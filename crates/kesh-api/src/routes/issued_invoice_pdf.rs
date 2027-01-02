//! Story 25-6-b (#387) — le PDF **émis** d'une facture : figé au premier rendu
//! après validation, puis relu à l'identique.
//!
//! Ce module est le **seul** chemin vers le PDF d'une facture, pour le
//! téléchargement comme pour l'envoi par e-mail. Il encadre
//! [`invoice_pdf_service::render_document`], qui reste la fonction de rendu
//! (préconditions et codes d'erreur inchangés) :
//!
//! - facture **figée** → relit le fichier sous `KESH_DOCUMENTS_DIR`, vérifie
//!   son SHA-256 contre `pdf_sha256`, rend ces octets — y compris pour une
//!   facture annulée par un avoir après le gel ;
//! - facture `validated` **non figée** → rend dans la langue du **client**,
//!   écrit le fichier, puis pose les quatre colonnes et l'audit
//!   `invoice.pdf_frozen` dans une transaction (`invoices::freeze_pdf`) ; en
//!   lecture seule ([`Usage::Read`]), refuse sans rien écrire.
//!
//! ⛔ Un PDF figé introuvable n'est **jamais** régénéré en silence : ce serait
//! fabriquer une pièce qui n'a pas été émise. Il répond 410, et seul le
//! refigeage explicite d'un administrateur ([`refreeze`]) produit un nouveau
//! document, tracé avec les deux empreintes.
//!
//! ⛔ Une facture **émise hors de Kesh** (`pdf_origin = 'external'`, Story 115-1)
//! n'est **jamais** rendue ici : son PDF est celui que le client a reçu
//! ([`super::invoice_original_pdf`]). Présent, il se sert comme un PDF figé ;
//! absent, Kesh refuse ([`AppError::InvoiceOriginalPdfMissing`]). La garde est
//! dans ce module et non dans `render_document`, qui sert aussi aux rappels.
//!
//! Les rendus ne sont pas reproductibles (date de création et `/ID` aléatoire
//! du PDF) : deux rendus concurrents produisent deux fichiers distincts. Celui
//! dont la pose échoue reste orphelin sur le disque — inoffensif, jamais servi.

use std::path::{Path, PathBuf};

use kesh_db::entities::{Company, Invoice, Language, PdfOrigin};
use kesh_db::errors::DbError;
use kesh_db::repositories::{contacts, invoices};
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::document_storage::{self, ReadDocumentError};
use crate::errors::{AppError, MotifPdfDisparu};
use crate::middleware::auth::CurrentUser;
use crate::routes::invoice_email::resolve_language;
use crate::routes::invoice_pdf_service::{self, PdfDocument};

/// Ce dont le service a besoin, et **qui** agit — l'audit du gel nomme
/// l'acteur, quel que soit son rôle (arbitrage 8 : une pièce sortie de Kesh
/// est figée, qui que ce soit qui l'ait fait sortir).
pub struct PdfContext<'a> {
    pub pool: &'a sqlx::MySqlPool,
    pub i18n: &'a kesh_i18n::I18nBundle,
    pub documents_dir: &'a Path,
    /// Société **déjà autorisée** pour l'acteur (`get_company_for`) : le
    /// service ne re-vérifie pas ce droit, il scope chaque lecture par elle.
    pub company: &'a Company,
    pub user_id: i64,
    pub actor_api_key_id: Option<i64>,
}

impl<'a> PdfContext<'a> {
    /// Le contexte d'une requête : `current_user` agit dans `company`, déjà autorisée.
    pub(crate) fn new(
        state: &'a AppState,
        company: &'a Company,
        current_user: &CurrentUser,
    ) -> Self {
        Self {
            pool: &state.pool,
            i18n: &state.i18n,
            documents_dir: Path::new(state.config.documents_dir.as_str()),
            company,
            user_id: current_user.user_id,
            actor_api_key_id: current_user.api_key_id,
        }
    }
}

/// Le PDF émis d'une facture.
#[derive(Debug)]
pub struct IssuedPdf {
    pub bytes: Vec<u8>,
    /// Nom de fichier assaini, sans extension (cf. `RenderedInvoicePdf`).
    pub filename_base: String,
    /// Qui a écrit **ces octets-là** : lue sur la même ligne que leur chemin et leur empreinte.
    /// Une origine lue à part pourrait dater d'avant un remplacement.
    pub origin: PdfOrigin,
}

/// Issue d'une tentative de pose ([`pose`]).
#[derive(Debug)]
pub enum PoseOutcome {
    /// La pose a eu lieu : ces octets sont désormais le document émis.
    Posed(IssuedPdf),
    /// Un rendu concurrent a figé avant nous : c'est **son** document qui est
    /// servi, jamais le nôtre.
    Adopted(IssuedPdf),
    /// La facture a changé de version pendant le rendu : à rendre de nouveau.
    Changed,
}

/// Ce que l'appelant fait du PDF — il décide de ce qu'une facture **annulée**
/// figée peut encore donner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Usage {
    /// Téléchargement : le PDF figé d'une facture annulée reste servi
    /// (arbitrage 5) — c'est la pièce émise.
    Download,
    /// Lecture seule (`?freeze=false`, Story 115-2a) : un PDF déjà figé se sert
    /// comme au téléchargement, sinon c'est un refus. Rien ne s'écrit.
    Read,
    /// Envoi au client : seule une facture **validée** s'envoie. La garde est
    /// tenue ici, sur la facture que le service relit, et non par l'appelant
    /// seul (revue P2, R2-4 : une annulation entre les deux lectures passait).
    Send,
}

/// Le PDF émis de la facture `invoice_id` — le figeant s'il ne l'est pas, sauf
/// pour [`Usage::Read`], qui n'écrit rien.
///
/// # Errors
/// - les erreurs de rendu inchangées (`InvoiceNotValidated` pour un brouillon
///   ou une facture annulée **jamais** figée, préconditions du PDF, …) ;
/// - [`AppError::InvoicePdfGone`] (410) si le fichier figé manque ;
/// - `Internal` (500) si son empreinte ne correspond plus, ou si le fichier
///   ne peut pas être écrit — jamais un rendu non figé présenté comme émis ;
/// - [`AppError::InvoiceChanged`] (409) si la facture change deux fois de
///   suite pendant le rendu ; [`AppError::InvoiceCancelled`] si un avoir
///   l'annule pendant le rendu ;
/// - [`AppError::InvoiceOriginalPdfMissing`] (409) pour une facture émise hors
///   de Kesh, validée, sans PDF ;
/// - [`AppError::InvoicePdfNotFrozen`] (409) pour [`Usage::Read`], si une
///   facture validée n'est pas figée.
pub async fn get_or_freeze(
    ctx: &PdfContext<'_>,
    invoice_id: i64,
    usage: Usage,
) -> Result<IssuedPdf, AppError> {
    get_or_freeze_for_batch(ctx, invoice_id, usage)
        .await
        .map_err(|e| match e {
            AppError::InvoicePdfIntegrity => AppError::Internal(format!(
                "facture {invoice_id} : le PDF figé ne correspond plus à son empreinte"
            )),
            e => e,
        })
}

/// [`get_or_freeze`] pour un lot (Story 80-5b), où un PDF figé **altéré** n'écarte que sa
/// facture : il y sort en [`AppError::InvoicePdfIntegrity`], distinct d'une panne de lecture,
/// qui arrête le lot.
///
/// # Errors
/// Celles de [`get_or_freeze`], à cette différence près.
pub(crate) async fn get_or_freeze_for_batch(
    ctx: &PdfContext<'_>,
    invoice_id: i64,
    usage: Usage,
) -> Result<IssuedPdf, AppError> {
    let invoice = load(ctx, invoice_id).await?;
    if usage == Usage::Send && invoice.status != "validated" {
        return Err(AppError::InvoiceNotValidated);
    }
    if is_frozen(&invoice) {
        return serve_frozen(ctx, &invoice).await;
    }
    if invoice.status != "validated" {
        return Err(AppError::InvoiceNotValidated);
    }
    exiger_rendue_par_kesh(&invoice)?;
    if usage == Usage::Read {
        return Err(AppError::InvoicePdfNotFrozen);
    }

    with_one_retry(|| render_and_pose(ctx, invoice_id, usage)).await
}

/// Une seule nouvelle tentative : une pause des rappels, un règlement ou un
/// avoir concurrents dans la seconde du rendu la déclenchent ; une course qui
/// se répète répond 409 `INVOICE_CHANGED` plutôt que de boucler.
async fn with_one_retry<F, Fut>(mut attempt: F) -> Result<IssuedPdf, AppError>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<PoseOutcome, AppError>>,
{
    for _ in 0..2 {
        match attempt().await? {
            PoseOutcome::Posed(pdf) | PoseOutcome::Adopted(pdf) => return Ok(pdf),
            PoseOutcome::Changed => continue,
        }
    }
    Err(AppError::InvoiceChanged)
}

/// Un rendu dans la langue du client, puis sa pose.
///
/// La facture est **relue à chaque tentative** (revue P2, F-L1) : la langue
/// se déduit de son client, qui a pu changer entre deux tentatives. Et si
/// `render_document` a lu une autre version que celle dont la langue est
/// tirée, la tentative est rejouée — un client changé dans l'intervalle
/// donnerait sinon ses données dans la langue de l'ancien.
///
/// Une facture figée **entre deux tentatives** (par un rendu concurrent) est
/// adoptée telle quelle, sous la garde de l'usage (revue P3).
async fn render_and_pose(
    ctx: &PdfContext<'_>,
    invoice_id: i64,
    usage: Usage,
) -> Result<PoseOutcome, AppError> {
    let invoice = load(ctx, invoice_id).await?;
    if is_frozen(&invoice) {
        return adopt(ctx, &invoice, usage).await;
    }
    // La facture est relue : son origine a pu changer depuis `get_or_freeze`.
    exiger_rendue_par_kesh(&invoice)?;
    let language = client_language(ctx.pool, ctx.company, &invoice).await?;
    let rendered = invoice_pdf_service::render_document(
        ctx.pool,
        ctx.i18n,
        kesh_i18n::Locale::from(language.as_str()),
        ctx.company,
        invoice_id,
        PdfDocument::Invoice,
    )
    .await?;
    if rendered.invoice_version != invoice.version {
        return Ok(PoseOutcome::Changed);
    }
    pose(
        ctx,
        invoice_id,
        rendered.invoice_version,
        IssuedPdf {
            bytes: rendered.bytes,
            filename_base: rendered.filename_base,
            origin: PdfOrigin::Kesh,
        },
        language,
        usage,
    )
    .await
}

/// Écrit `rendered` sous `KESH_DOCUMENTS_DIR` et le pose comme document émis
/// de la facture, **si** elle est toujours `validated`, non figée, et à la
/// version `rendered_version` lue au rendu.
///
/// Exposé pour les tests, qui y intercalent une dévalidation ou un gel
/// concurrent de façon déterministe ; le seul appelant applicatif est
/// [`get_or_freeze`].
#[doc(hidden)]
pub async fn pose(
    ctx: &PdfContext<'_>,
    invoice_id: i64,
    rendered_version: i32,
    rendered: IssuedPdf,
    language: Language,
    usage: Usage,
) -> Result<PoseOutcome, AppError> {
    let (frozen, rendered) = store(ctx.documents_dir, rendered, language).await?;
    let applied = invoices::freeze_pdf(
        ctx.pool,
        ctx.company.id,
        invoice_id,
        rendered_version,
        &frozen,
        ctx.user_id,
        ctx.actor_api_key_id,
    )
    .await?;
    if applied {
        tracing::info!(
            company_id = ctx.company.id,
            invoice_id,
            pdf_sha256 = %frozen.sha256,
            language = %frozen.language,
            "PDF de facture figé"
        );
        return Ok(PoseOutcome::Posed(rendered));
    }

    // Zéro ligne : relire pour savoir laquelle des trois gardes a refusé.
    let after = load(ctx, invoice_id).await?;
    if is_frozen(&after) {
        return adopt(ctx, &after, usage).await;
    }
    match after.status.as_str() {
        "validated" => Ok(PoseOutcome::Changed),
        "cancelled" => Err(AppError::InvoiceCancelled),
        _ => Err(AppError::InvoiceNotValidated),
    }
}

/// Refige le PDF d'une facture dont le fichier a disparu — geste
/// d'administrateur (arbitrage 7). Rend un **nouveau** document (langue
/// actuelle du client, données du moment) : ce n'est pas l'original, et
/// l'audit `invoice.pdf_refrozen` garde les deux empreintes.
///
/// # Errors
/// - [`AppError::InvoicePdfNotFrozen`] : rien à refiger, le prochain rendu figera ;
/// - [`AppError::InvoicePdfPresent`] : le fichier existe, on ne le remplace pas ;
/// - [`AppError::InvoicePdfIntegrity`] : le fichier existe mais est altéré ;
/// - [`AppError::InvoiceOriginalPdfMissing`] : un PDF d'origine perdu ou
///   détaché se rejoint, il ne se refait pas (Story 115-1) ;
/// - [`AppError::InvoiceCancelled`] : une facture annulée ne se rend plus ;
/// - les erreurs de rendu inchangées.
pub async fn refreeze(ctx: &PdfContext<'_>, invoice_id: i64) -> Result<IssuedPdf, AppError> {
    let invoice = load(ctx, invoice_id).await?;
    let (Some(storage_path), Some(old_sha256)) = (
        invoice.pdf_storage_path.as_deref(),
        invoice.pdf_sha256.clone(),
    ) else {
        exiger_rendue_par_kesh(&invoice)?;
        return Err(AppError::InvoicePdfNotFrozen);
    };
    match read_checked(ctx.documents_dir, storage_path, &old_sha256).await? {
        FrozenFile::Intact(_) => return Err(AppError::InvoicePdfPresent),
        FrozenFile::Altered => return Err(AppError::InvoicePdfIntegrity),
        FrozenFile::Missing => {}
    }
    exiger_rendue_par_kesh(&invoice)?;
    if invoice.status == "cancelled" {
        return Err(AppError::InvoiceCancelled);
    }

    let language = client_language(ctx.pool, ctx.company, &invoice).await?;
    let rendered = invoice_pdf_service::render_document(
        ctx.pool,
        ctx.i18n,
        kesh_i18n::Locale::from(language.as_str()),
        ctx.company,
        invoice_id,
        PdfDocument::Invoice,
    )
    .await?;
    let (frozen, rendered) = store(
        ctx.documents_dir,
        IssuedPdf {
            bytes: rendered.bytes,
            filename_base: rendered.filename_base,
            origin: PdfOrigin::Kesh,
        },
        language,
    )
    .await?;
    let applied = invoices::refreeze_pdf(
        ctx.pool,
        ctx.company.id,
        invoice_id,
        &old_sha256,
        &frozen,
        ctx.user_id,
        ctx.actor_api_key_id,
    )
    .await?;
    if applied {
        tracing::warn!(
            company_id = ctx.company.id,
            invoice_id,
            old_pdf_sha256 = %old_sha256,
            pdf_sha256 = %frozen.sha256,
            "PDF de facture refigé — nouveau document, l'original est perdu"
        );
        return Ok(rendered);
    }

    // Refusé : un avoir ou une dévalidation intercalés, ou un refigeage
    // concurrent qui a gagné. Le statut d'abord : une dévalidation met
    // l'empreinte à NULL, qui différerait aussi de l'ancienne (revue P3).
    let after = load(ctx, invoice_id).await?;
    match after.status.as_str() {
        "cancelled" => Err(AppError::InvoiceCancelled),
        "validated" if after.pdf_sha256.as_deref() != Some(old_sha256.as_str()) => {
            Err(AppError::InvoicePdfPresent)
        }
        "validated" => Err(AppError::InvoiceChanged),
        _ => Err(AppError::InvoiceNotValidated),
    }
}

/// Sert le document figé par un autre — sauf à un envoi, si la facture n'est
/// plus validée : la garde `Usage::Send` vaut aussi pour une facture relue en
/// cours de route (revue P3, un avoir intercalé après un gel concurrent).
async fn adopt(
    ctx: &PdfContext<'_>,
    invoice: &Invoice,
    usage: Usage,
) -> Result<PoseOutcome, AppError> {
    if usage == Usage::Send && invoice.status != "validated" {
        return Err(AppError::InvoiceNotValidated);
    }
    Ok(PoseOutcome::Adopted(serve_frozen(ctx, invoice).await?))
}

/// `true` si la facture porte un PDF figé (les quatre colonnes vont ensemble,
/// CHECK `chk_invoices_frozen_pdf`).
pub(crate) fn is_frozen(invoice: &Invoice) -> bool {
    invoice.pdf_storage_path.is_some()
}

/// Refuse de rendre le PDF d'une facture émise hors de Kesh (Story 115-1).
fn exiger_rendue_par_kesh(invoice: &Invoice) -> Result<(), AppError> {
    match invoice.pdf_origin {
        PdfOrigin::Kesh => Ok(()),
        PdfOrigin::External => Err(AppError::InvoiceOriginalPdfMissing),
    }
}

async fn load(ctx: &PdfContext<'_>, invoice_id: i64) -> Result<Invoice, AppError> {
    invoices::find_by_id(ctx.pool, ctx.company.id, invoice_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))
}

/// La langue du client, sinon la langue des documents (`instance_language`) —
/// la règle de l'e-mail (arbitrage 2). Un contact introuvable laisse
/// `render_document` produire son erreur habituelle : on rend alors dans la
/// langue des documents. Ni l'une ni l'autre n'est la langue de l'installation
/// (`KESH_LANG`).
pub(crate) async fn client_language(
    pool: &sqlx::MySqlPool,
    company: &Company,
    invoice: &Invoice,
) -> Result<Language, AppError> {
    Ok(
        match contacts::find_by_id(pool, invoice.contact_id).await? {
            Some(contact) => resolve_language(&contact, company),
            None => company.instance_language,
        },
    )
}

/// Sert le document figé, après en avoir vérifié l'empreinte ; altéré,
/// [`AppError::InvoicePdfIntegrity`], que [`get_or_freeze`] rend en `Internal`.
async fn serve_frozen(ctx: &PdfContext<'_>, invoice: &Invoice) -> Result<IssuedPdf, AppError> {
    let (Some(storage_path), Some(sha256)) = (
        invoice.pdf_storage_path.as_deref(),
        invoice.pdf_sha256.as_deref(),
    ) else {
        return Err(AppError::Internal(format!(
            "facture {} : PDF figé incomplet",
            invoice.id
        )));
    };
    match read_checked(ctx.documents_dir, storage_path, sha256).await? {
        FrozenFile::Intact(bytes) => Ok(IssuedPdf {
            bytes,
            filename_base: invoice_pdf_service::sanitize_filename(
                invoice.invoice_number.as_deref().unwrap_or("facture"),
            ),
            origin: invoice.pdf_origin,
        }),
        FrozenFile::Missing => Err(AppError::InvoicePdfGone {
            sha256: sha256.to_string(),
            motif: match (invoice.pdf_origin, invoice.status.as_str()) {
                // Un original se restaure ou se rejoint, annulée ou non.
                (PdfOrigin::External, _) => MotifPdfDisparu::Original,
                (PdfOrigin::Kesh, "validated") => MotifPdfDisparu::Refigeable,
                // Une facture annulée ne se refige pas (`refreeze`).
                (PdfOrigin::Kesh, _) => MotifPdfDisparu::Annulee,
            },
        }),
        FrozenFile::Altered => {
            tracing::error!(
                company_id = ctx.company.id,
                invoice_id = invoice.id,
                storage_path,
                expected_sha256 = sha256,
                "PDF de facture figé ALTÉRÉ — empreinte différente, document non servi"
            );
            Err(AppError::InvoicePdfIntegrity)
        }
    }
}

/// État du fichier d'un PDF figé.
pub(crate) enum FrozenFile {
    Intact(Vec<u8>),
    Missing,
    Altered,
}

/// Lit le fichier figé et compare son SHA-256 à `expected_sha256`.
pub(crate) async fn read_checked(
    documents_dir: &Path,
    storage_path: &str,
    expected_sha256: &str,
) -> Result<FrozenFile, AppError> {
    let dir: PathBuf = documents_dir.to_path_buf();
    let path = storage_path.to_string();
    let read = tokio::task::spawn_blocking(move || document_storage::read_document(&dir, &path))
        .await
        .map_err(|e| AppError::Internal(format!("lecture du PDF figé : {e}")))?;
    let bytes = match read {
        Ok(bytes) => bytes,
        Err(ReadDocumentError::NotFound) => return Ok(FrozenFile::Missing),
        Err(e @ (ReadDocumentError::InvalidPath | ReadDocumentError::Io(_))) => {
            return Err(AppError::Internal(format!(
                "lecture du PDF figé {storage_path} : {e}"
            )));
        }
    };
    let actual = format!("{:x}", Sha256::digest(&bytes));
    if actual == expected_sha256 {
        Ok(FrozenFile::Intact(bytes))
    } else {
        Ok(FrozenFile::Altered)
    }
}

/// Écrit le rendu sous `KESH_DOCUMENTS_DIR` (`store_document` est synchrone et
/// fait `fsync` : hors du runtime). Un échec d'écriture est un 500 — rien
/// n'est servi.
async fn store(
    documents_dir: &Path,
    rendered: IssuedPdf,
    language: Language,
) -> Result<(invoices::FrozenPdf, IssuedPdf), AppError> {
    let dir = documents_dir.to_path_buf();
    let (meta, rendered) = tokio::task::spawn_blocking(move || {
        let original = format!("facture-{}.pdf", rendered.filename_base);
        document_storage::store_document(&dir, &rendered.bytes, "pdf", &original, "application/pdf")
            .map(|meta| (meta, rendered))
    })
    .await
    .map_err(|e| AppError::Internal(format!("écriture du PDF figé : {e}")))?
    .map_err(|e| {
        tracing::error!(error = %e, "écriture du PDF figé impossible (KESH_DOCUMENTS_DIR)");
        AppError::Internal(format!("écriture du PDF figé : {e}"))
    })?;
    Ok((
        invoices::FrozenPdf {
            storage_path: meta.storage_path,
            sha256: meta.sha256,
            language: language.as_str().to_string(),
        },
        rendered,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pdf(tag: u8) -> IssuedPdf {
        IssuedPdf {
            bytes: vec![tag],
            filename_base: "F-1".into(),
            origin: PdfOrigin::Kesh,
        }
    }

    /// Une course qui se répète → 409, après exactement deux tentatives
    /// (mutation : boucle sans borne, ou sans nouvelle tentative).
    #[tokio::test]
    async fn une_course_qui_se_repete_repond_invoice_changed() {
        let mut calls = 0;
        let res = with_one_retry(|| {
            calls += 1;
            async { Ok(PoseOutcome::Changed) }
        })
        .await;
        assert!(matches!(res, Err(AppError::InvoiceChanged)), "{res:?}");
        assert_eq!(calls, 2);
    }

    /// Une seule course → la nouvelle tentative pose (mutation : aucune
    /// nouvelle tentative, 409 dès la première).
    #[tokio::test]
    async fn une_course_unique_est_rattrapee_par_la_nouvelle_tentative() {
        let mut calls = 0;
        let res = with_one_retry(|| {
            calls += 1;
            let n = calls;
            async move {
                Ok(if n == 1 {
                    PoseOutcome::Changed
                } else {
                    PoseOutcome::Posed(pdf(2))
                })
            }
        })
        .await
        .expect("posé à la seconde tentative");
        assert_eq!(res.bytes, vec![2]);
        assert_eq!(calls, 2);
    }

    /// Le document d'un rendu concurrent est servi tel quel, sans nouvelle
    /// tentative.
    #[tokio::test]
    async fn le_document_adopte_est_servi_sans_nouvelle_tentative() {
        let mut calls = 0;
        let res = with_one_retry(|| {
            calls += 1;
            async { Ok(PoseOutcome::Adopted(pdf(7))) }
        })
        .await
        .expect("adopté");
        assert_eq!(res.bytes, vec![7]);
        assert_eq!(calls, 1);
    }
}
