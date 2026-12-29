//! Le PDF réuni des loyers d'un mois (Story 80-5b, #223) : le sommaire, puis le fichier.
//!
//! `GET /api/v1/leases/invoices/pdf/contents?month=` dit quelles factures s'impriment et
//! lesquelles manquent, avec leur cause ; `GET /api/v1/leases/invoices/pdf?month=` réunit
//! les premières en un fichier, préparé pour l'impression des deux côtés avec
//! `&doubleSided=true` (Story 80-7). Un corps `application/pdf` ne porte pas la liste des
//! absentes : le client lit le sommaire d'abord. Les deux passent par [`documents_du_mois`].
//!
//! Le lot **assemble les documents émis**, il ne les rend pas une seconde fois : chaque PDF
//! vient d'[`issued_invoice_pdf`], qui le fige au premier appel, comme un téléchargement
//! ordinaire. ⚠️ Les deux `GET` (et leurs `HEAD`) écrivent donc : fichier, colonnes, audit
//! `invoice.pdf_frozen`, quel que soit le rôle. Le fichier réuni, lui, n'est ni gardé ni figé.
//!
//! Une facture n'est qu'au mois où sa période **commence** : une facture trimestrielle
//! imprimée trois fois pourrait être payée trois fois.

use std::collections::HashMap;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::Response;
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::exchange_rates::first_of_month;
use kesh_db::entities::PdfOrigin;
use kesh_db::errors::{DbError, map_db_error};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::errors::{AppError, LeaseError, corps_d_erreur};
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::invoice_pdf_service::{map_qrbill_error, reponse_pdf};
use crate::routes::issued_invoice_pdf::{self, PdfContext, Usage};
use crate::routes::lease_invoices::{MonthQuery, baux_et_loyers, mois_demande, mois_json};
use crate::routes::vat::requete;

/// Le nombre de factures à rendre pour un mois, au plus : les documents **rendus par Kesh**,
/// réunis, tiennent en mémoire. Le poids des originaux joints (10 Mio chacun) n'est pas borné :
/// angle mort de la fiche 80-7.
const DOCUMENTS_MAX: usize = 500;

/// Le code d'un rendu en échec, seule erreur du serveur qui n'écarte que sa facture.
const RENDU_EN_ECHEC: &str = "PDF_GENERATION_FAILED";

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// Paramètres de `GET /leases/invoices/pdf`. Deux champs propres : une reprise de
/// [`MonthQuery`] par `flatten` ne lirait plus un booléen dans une requête.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthPdfQuery {
    /// Le mois à imprimer, `AAAA-MM`.
    pub month: String,
    /// Recto verso : chaque facture sur ses feuilles, section de paiement au dos blanc.
    #[serde(default)]
    pub double_sided: bool,
}

/// Le sommaire du PDF d'un mois ; chaque liste par identifiant de facture croissant.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthPdfContents {
    /// Le mois lu, `AAAA-MM`.
    pub month: String,
    /// Aucune facture ne manque hors des ordres permanents.
    pub complete: bool,
    /// Les factures du fichier, dans l'ordre de ses pages.
    pub printable: Vec<PrintableInvoice>,
    /// Les factures validées du mois qui n'y sont pas.
    pub absent: Vec<AbsentInvoice>,
}

/// Une facture du fichier.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintableInvoice {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
}

/// Une facture validée du mois, absente du fichier.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AbsentInvoice {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub lease_id: i64,
    pub reason: AbsenceReason,
    /// Le code qu'aurait la route de la facture seule ; `null` pour un ordre permanent.
    pub error_code: Option<String>,
    /// Son message, traduit.
    pub message: Option<String>,
}

/// Pourquoi une facture n'est pas au fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AbsenceReason {
    /// Le locataire paie par ordre permanent : pas de bulletin, et rien ne manque.
    StandingOrder,
    /// Son PDF ne peut pas être servi : elle **manque**.
    NotPrintable,
}

// ---------------------------------------------------------------------------
// Les documents du mois
// ---------------------------------------------------------------------------

/// Une facture de loyer validée dont la période commence le mois demandé.
struct LoyerDuMois {
    invoice_id: i64,
    invoice_number: Option<String>,
    lease_id: i64,
    ordre_permanent: bool,
    /// Son PDF est l'original d'un autre outil, joint après coup : Kesh ne l'a pas écrit.
    original_joint: bool,
}

/// Les loyers validés dont la période commence le `mois`, par identifiant de facture. C'est
/// la **facture** qui dit sa période : le bail a pu changer de périodicité depuis.
async fn loyers_valides(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    mois: NaiveDate,
) -> Result<Vec<LoyerDuMois>, AppError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let (baux, factures) = baux_et_loyers(&mut tx, company_id, mois).await?;
    let _ = tx.rollback().await;
    let ordres: HashMap<i64, bool> = baux
        .iter()
        .map(|b| (b.lease.id, b.lease.standing_order))
        .collect();
    let mut loyers = factures
        .into_iter()
        .filter(|f| {
            f.status == "validated"
                && f.lease_period_start
                    .is_some_and(|debut| first_of_month(debut) == mois)
        })
        .map(|f| {
            // La lecture part des baux : l'erreur ne se produit pas, mais une facture
            // omise en silence serait pire qu'elle.
            let (lease_id, ordre_permanent) = f
                .lease_id
                .and_then(|id| ordres.get(&id).map(|ordre| (id, *ordre)))
                .ok_or_else(|| {
                    AppError::Internal(format!("bail de la facture {} introuvable", f.id))
                })?;
            Ok(LoyerDuMois {
                invoice_id: f.id,
                invoice_number: f.invoice_number,
                lease_id,
                ordre_permanent,
                original_joint: f.pdf_origin == PdfOrigin::External,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    loyers.sort_by_key(|l| l.invoice_id);
    Ok(loyers)
}

/// Refuse plus de [`DOCUMENTS_MAX`] documents, avant tout rendu.
fn controler_le_nombre(a_rendre: usize) -> Result<(), AppError> {
    if a_rendre > DOCUMENTS_MAX {
        return Err(AppError::Lease(LeaseError::BatchPdfTooLarge));
    }
    Ok(())
}

/// Le `(code, message)` d'une facture dont le PDF est refusé, ou l'erreur **globale**.
///
/// Est propre à la facture toute erreur du client, et l'échec de son rendu. Toute autre
/// erreur du serveur (base injoignable, dossier des documents illisible) vaudrait pour les
/// suivantes aussi : la dire « cette facture manque » masquerait la panne.
async fn cause_propre(invoice_id: i64, erreur: AppError) -> Result<(String, String), AppError> {
    if matches!(
        erreur,
        AppError::Database(DbError::ConnectionUnavailable(_))
    ) {
        return Err(erreur);
    }
    let corps = corps_d_erreur(erreur).await;
    if corps.status.is_client_error() || corps.code == RENDU_EN_ECHEC {
        return Ok((corps.code, corps.message));
    }
    Err(AppError::Internal(format!(
        "PDF des loyers, facture {invoice_id} : {}",
        corps.code
    )))
}

/// Les documents du `mois`, un à la fois : chacun est figé s'il ne l'est pas, puis donné à
/// `garder`, dans l'ordre de `printable`. **Seul chemin** du sommaire et du fichier.
async fn documents_du_mois(
    ctx: &PdfContext<'_>,
    mois: NaiveDate,
    mut garder: impl FnMut(Vec<u8>) + Send,
) -> Result<MonthPdfContents, AppError> {
    let loyers = loyers_valides(ctx.pool, ctx.company.id, mois).await?;
    controler_le_nombre(loyers.iter().filter(|l| !l.ordre_permanent).count())?;
    let mut contenu = MonthPdfContents {
        month: mois_json(mois),
        complete: true,
        printable: Vec::new(),
        absent: Vec::new(),
    };
    for loyer in loyers {
        let (reason, cause) = if loyer.ordre_permanent {
            (AbsenceReason::StandingOrder, None)
        } else {
            match pdf_du_loyer(ctx, &loyer).await {
                Ok(octets) => {
                    garder(octets);
                    contenu.printable.push(PrintableInvoice {
                        invoice_id: loyer.invoice_id,
                        invoice_number: loyer.invoice_number,
                    });
                    continue;
                }
                Err(erreur) => {
                    let cause = cause_propre(loyer.invoice_id, erreur).await?;
                    contenu.complete = false;
                    (AbsenceReason::NotPrintable, Some(cause))
                }
            }
        };
        let (error_code, message) = cause.unzip();
        contenu.absent.push(AbsentInvoice {
            invoice_id: loyer.invoice_id,
            invoice_number: loyer.invoice_number,
            lease_id: loyer.lease_id,
            reason,
            error_code,
            message,
        });
    }
    Ok(contenu)
}

/// Le PDF émis d'un loyer. Celui d'un autre outil est d'abord contrôlé : illisible, sans
/// format de page ou chiffré, il n'écarte que sa facture, au lieu de faire échouer le fichier
/// entier.
async fn pdf_du_loyer(ctx: &PdfContext<'_>, loyer: &LoyerDuMois) -> Result<Vec<u8>, AppError> {
    let octets =
        issued_invoice_pdf::get_or_freeze_for_batch(ctx, loyer.invoice_id, Usage::Download)
            .await?
            .bytes;
    if !loyer.original_joint {
        return Ok(octets);
    }
    tokio::task::spawn_blocking(move || kesh_qrbill::verifier_assemblable(&octets).map(|()| octets))
        .await
        .map_err(|e| AppError::PdfGenerationFailed(format!("contrôle de l'original : {e}")))?
        .map_err(map_qrbill_error)
}

/// Le fichier des `documents`, assemblé hors du fil asynchrone. Un échec n'est plus propre à
/// une facture : `500 PDF_GENERATION_FAILED`, sans fichier.
async fn reunir(documents: Vec<Vec<u8>>, recto_verso: bool) -> Result<Vec<u8>, AppError> {
    tokio::task::spawn_blocking(move || kesh_qrbill::assembler(&documents, recto_verso))
        .await
        .map_err(|e| AppError::PdfGenerationFailed(format!("assemblage : {e}")))?
        .map_err(map_qrbill_error)
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `GET /api/v1/leases/invoices/pdf/contents?month=` — ce que porte le PDF du mois, et ce
/// qui y manque. Fige les PDF qui ne le sont pas encore.
pub async fn get_month_pdf_contents(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<MonthQuery>, QueryRejection>,
) -> Result<Json<MonthPdfContents>, AppError> {
    let mois = mois_demande(&requete(query)?.month, state.horloge.aujourd_hui())?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let ctx = PdfContext::new(&state, &company, &current_user);
    // Chaque document se libère aussitôt rendu.
    Ok(Json(documents_du_mois(&ctx, mois, drop).await?))
}

/// `GET /api/v1/leases/invoices/pdf?month=&doubleSided=` — les factures imprimables du mois
/// en un seul PDF. Son nom dit s'il est incomplet, jugé au moment où il se fait.
pub async fn get_month_pdf(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<MonthPdfQuery>, QueryRejection>,
) -> Result<Response, AppError> {
    let MonthPdfQuery {
        month,
        double_sided,
    } = requete(query)?;
    let mois = mois_demande(&month, state.horloge.aujourd_hui())?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let ctx = PdfContext::new(&state, &company, &current_user);
    let mut documents = Vec::new();
    let contenu = documents_du_mois(&ctx, mois, |octets| documents.push(octets)).await?;
    if documents.is_empty() {
        return Err(AppError::Lease(LeaseError::BatchPdfEmpty));
    }
    tracing::info!(
        company_id = company.id,
        user_id = current_user.user_id,
        month = %contenu.month,
        documents = documents.len(),
        complete = contenu.complete,
        "PDF des loyers du mois"
    );
    let suffixe = if contenu.complete { "" } else { "-incomplet" };
    let nom = format!("loyers-{}{suffixe}.pdf", contenu.month);
    Ok(reponse_pdf(reunir(documents, double_sided).await?, &nom))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::MotifPdfDisparu;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    /// La borne : 500 passent, 501 non.
    #[test]
    fn borne_des_documents() {
        assert!(controler_le_nombre(500).is_ok());
        assert!(matches!(
            controler_le_nombre(501),
            Err(AppError::Lease(LeaseError::BatchPdfTooLarge))
        ));
    }

    /// M9 — un rendu en échec, erreur `500`, n'écarte que sa facture ; de même les refus.
    #[tokio::test]
    async fn generation_en_echec_ecarte_la_facture() {
        for (erreur, code) in [
            (
                AppError::PdfGenerationFailed("détail interne".into()),
                "PDF_GENERATION_FAILED",
            ),
            (AppError::InvoicePdfIntegrity, "INVOICE_PDF_INTEGRITY"),
            (
                AppError::InvoicePdfGone {
                    sha256: "ab".into(),
                    motif: MotifPdfDisparu::Refigeable,
                },
                "INVOICE_PDF_GONE",
            ),
            (AppError::InvoiceNotValidated, "INVOICE_NOT_VALIDATED"),
            (AppError::InvoiceCancelled, "INVOICE_CANCELLED"),
            (AppError::InvoiceChanged, "INVOICE_CHANGED"),
            (
                AppError::InvoiceNotPdfReady("adresse".into()),
                "INVOICE_NOT_PDF_READY",
            ),
        ] {
            let (lu, message) = cause_propre(1, erreur).await.unwrap();
            assert_eq!(lu, code);
            assert!(
                !message.is_empty() && !message.contains("interne"),
                "{message}"
            );
        }
    }

    /// Une panne du serveur n'est la cause d'aucune facture : tout le lot s'arrête.
    #[tokio::test]
    async fn panne_de_lecture_reste_globale() {
        assert!(matches!(
            cause_propre(
                1,
                AppError::Database(DbError::ConnectionUnavailable("x".into()))
            )
            .await,
            Err(AppError::Database(DbError::ConnectionUnavailable(_)))
        ));
        for erreur in [
            AppError::Internal("lecture du PDF figé".into()),
            AppError::Database(DbError::Sqlx(sqlx::Error::RowNotFound)),
            AppError::Database(DbError::Invariant("x".into())),
        ] {
            assert!(matches!(
                cause_propre(1, erreur).await,
                Err(AppError::Internal(_))
            ));
        }
    }

    /// Un document illisible à l'assemblage : `500`, aucun fichier.
    #[tokio::test]
    async fn assemblage_en_echec_rend_500() {
        let erreur = reunir(vec![b"pas un PDF".to_vec(); 2], false)
            .await
            .unwrap_err();
        let corps = corps_d_erreur(erreur).await;
        assert_eq!(
            (corps.status.as_u16(), corps.code.as_str()),
            (500, "PDF_GENERATION_FAILED")
        );
    }

    #[test]
    fn sommaire_en_json() {
        let contenu = MonthPdfContents {
            month: mois_json(d(2027, 2, 1)),
            complete: false,
            printable: vec![],
            absent: vec![AbsentInvoice {
                invoice_id: 58,
                invoice_number: Some("F-1".into()),
                lease_id: 3,
                reason: AbsenceReason::NotPrintable,
                error_code: Some("X".into()),
                message: Some("m".into()),
            }],
        };
        assert_eq!(
            serde_json::to_value(contenu).unwrap(),
            serde_json::json!({
                "month": "2027-02", "complete": false, "printable": [],
                "absent": [{
                    "invoiceId": 58, "invoiceNumber": "F-1", "leaseId": 3,
                    "reason": "notPrintable", "errorCode": "X", "message": "m",
                }],
            })
        );
    }
}
