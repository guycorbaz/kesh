//! La référence RF et le montant à payer d'un décompte de TVA déposé — Story
//! tva4b-3 (Epic TVA-4b, conception § 6.2 et § 6.3).
//!
//! - **La confirmation** (`PUT /api/v1/vat-returns/{id}/payment`) s'écrit dans
//!   la route (`routes/vat_returns.rs`, transaction, audit, commit) ; ce module
//!   lui donne la lecture du corps ([`montant_du_corps`],
//!   [`reference_du_corps`]), la comparaison ([`comparaison_de`]) et les
//!   avertissements traduits ([`notices`]).
//! - **La proposition** (`GET …/payment/proposal`,
//!   [`proposition_du_paiement`]) lit les pièces `portal_pdf` du décompte et
//!   propose la référence et le montant ; elle **n'écrit rien** (principe 6 :
//!   la confirmer est un `PUT`). Une pièce absente, altérée ou illisible ne la
//!   fait jamais échouer (C-3-8).
//! - **L'échéance et le statut** du paiement ([`echeance_et_statut`]) : calculés
//!   à la lecture du détail (`depots_tva::detail_de`), jamais stockés.
//!
//! Règles R1 à R3 (`services/mod.rs`) : `(&ContexteAcces, &Lecture, …)`, première
//! instruction `acces.exiger(EXIGENCE_DEPOSER)?` (Comptable et Administrateur,
//! comme la route ; jamais au MCP).

use std::path::PathBuf;
use std::sync::Arc;

use chrono::NaiveDate;
use kesh_core::accounting::vat_form::PeriodeCalendaire;
use kesh_core::accounting::vat_payment::{
    self, Avis, Comparaison, LecturePiece, MotifMontantDu, NOTICE_AMOUNT_DUE_DIFFERS,
    NOTICE_AMOUNT_DUE_EQUALS_PERIOD_TOTAL, NOTICE_PAYMENT_DOCUMENT_UNREADABLE,
    NOTICE_PAYMENT_NO_PORTAL_PDF, NOTICE_RF_REFERENCE_MISSING, QrLue, StatutDuPaiement,
    montant_en_texte,
};
use kesh_core::accounting::vat_returns::{VatReturnKind, VatReturnStatus};
use kesh_core::types::CreditorReference;
use kesh_db::entities::vat_return::{VatReturnDocumentRecord, VatReturnRecord};
use kesh_db::errors::DbError;
use kesh_db::repositories::{vat_return_documents, vat_returns};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::document_storage::{self, ReadDocumentError};
use crate::errors::{AppError, t};
use crate::services::acces::ContexteAcces;
use crate::services::depots_tva::{EXIGENCE_DEPOSER, GenreDePiece, Notice, notice};
use crate::services::poignees::Lecture;

/// Les pièces `portal_pdf` lues au plus, les plus récentes (C-3-7).
pub const PROPOSITION_PIECES_MAX: usize = 5;
/// Les pages lues au plus par pièce (C-3-7).
pub const PROPOSITION_PAGES_MAX: usize = 5;

// ---------------------------------------------------------------------------
// Le corps du `PUT` (AC-5 (3))
// ---------------------------------------------------------------------------

/// `amountDue` du corps, par la grammaire de `vat_payment::lire_montant_du` ;
/// un refus est un `400 VALIDATION_ERROR` qui nomme le champ.
pub fn montant_du_corps(texte: &str) -> Result<Decimal, AppError> {
    vat_payment::lire_montant_du(texte).map_err(|m| {
        AppError::Validation(match m {
            MotifMontantDu::Invalide => t(
                "error-vat-amount-due-invalid",
                "amountDue : un montant décimal est attendu, avec le point comme séparateur (par exemple 81.00 ou -80.00).",
            ),
            MotifMontantDu::Echelle => t(
                "error-vat-amount-due-scale",
                "amountDue : deux décimales au plus.",
            ),
            MotifMontantDu::TropGrand => t(
                "error-vat-amount-due-too-large",
                "amountDue : le montant dépasse quinze chiffres avant la virgule.",
            ),
        })
    })
}

/// `rfReference` du corps : vide ou blanche → `None` (C-3-11) ; sinon contrôlée
/// (ISO 11649) et normalisée, ou `400 VAT_RF_REFERENCE_INVALID`.
pub fn reference_du_corps(brut: Option<&str>) -> Result<Option<CreditorReference>, AppError> {
    match brut {
        None => Ok(None),
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => CreditorReference::parse(s)
            .map(Some)
            .map_err(|r| AppError::VatRfReferenceInvalid { reason: r.as_str() }),
    }
}

// ---------------------------------------------------------------------------
// La comparaison et les avertissements (AC-9)
// ---------------------------------------------------------------------------

fn invariant(v: &VatReturnRecord, e: String) -> AppError {
    AppError::Database(DbError::Invariant(format!("vat_returns {} : {e}", v.id)))
}

/// Le montant de comparaison d'une version, la version qu'elle remplace déjà
/// lue (`None` hors rectificatif) — `vat_payment::montant_de_comparaison`, sans
/// acomptes (Epic 87). Un rectificatif dont la version remplacée manque (un
/// invariant rompu) n'a rien à comparer : `409 VAT_RETURN_SUPERSEDED_MISSING`,
/// non un `500` (revue de code P2, L9).
pub fn comparaison_de(
    v: &VatReturnRecord,
    remplacee: Option<&VatReturnRecord>,
) -> Result<Comparaison, AppError> {
    if remplacee.is_none() && v.kind()? == VatReturnKind::Correction {
        return Err(AppError::VatReturnSupersededMissing {
            vat_return_id: v.id,
        });
    }
    let i = v.instantane()?;
    let r = remplacee.map(|r| r.instantane()).transpose()?;
    vat_payment::montant_de_comparaison(v.kind()?, &i, r.as_ref(), None)
        .map_err(|e| invariant(v, e))
}

/// La raison d'une pièce illisible, dite à l'utilisateur (message par défaut,
/// en français ; les locales la choisissent par `$reason`) — jamais le code
/// brut (revue de code P1, L4). `pdf_unreadable` et toute raison inconnue :
/// le PDF illisible.
pub fn raison_lisible(raison: &str) -> &'static str {
    match raison {
        "gone" => "le fichier est introuvable dans le dossier des documents",
        "altered" => "le fichier a changé depuis qu’il a été joint",
        "io" => "le dossier des documents n’a pas pu être lu",
        _ => "le PDF n’a pas pu être décodé",
    }
}

/// Les avertissements traduits (forme `Notice` de 84-4a).
pub fn notices(avis: &[Avis]) -> Vec<Notice> {
    avis.iter()
        .map(|(code, params)| {
            let texte = |k: &str| params[k].as_str().map(str::to_string).unwrap_or_else(|| params[k].to_string());
            let args: Vec<(&str, String)> = ["amountDue", "computedAmountDue", "difference", "periodTotal", "documentId", "reason"]
                .into_iter()
                .filter(|k| !params[*k].is_null())
                .map(|k| (k, texte(k)))
                .collect();
            let defaut = match *code {
                NOTICE_AMOUNT_DUE_DIFFERS => format!(
                    "Le montant saisi ({}) diffère de {} du montant calculé par Kesh ({}) : vérifiez-le dans le PDF du portail ; Kesh l’enregistre tel quel.",
                    texte("amountDue"),
                    texte("difference"),
                    texte("computedAmountDue")
                ),
                NOTICE_AMOUNT_DUE_EQUALS_PERIOD_TOTAL => format!(
                    "Le montant saisi ({}) est le total de la période : si la version précédente est payée, seule la différence ({}) reste due.",
                    texte("amountDue"),
                    texte("computedAmountDue")
                ),
                NOTICE_RF_REFERENCE_MISSING => format!(
                    "Montant à payer ({}) sans référence RF : le rapprochement ne pourra proposer ce paiement que par son montant.",
                    texte("amountDue")
                ),
                NOTICE_PAYMENT_NO_PORTAL_PDF => "Aucun PDF du portail n’est joint à ce décompte : Kesh ne peut rien proposer. Saisissez la référence RF et le montant depuis la partie paiement du PDF du portail, ou joignez-le au dépôt.".to_string(),
                NOTICE_PAYMENT_DOCUMENT_UNREADABLE => format!(
                    "La pièce {} n’a pas pu être lue ({}) : Kesh n’en propose rien.",
                    texte("documentId"),
                    raison_lisible(&texte("reason"))
                ),
                autre => autre.to_string(),
            };
            notice(code, params.clone(), &args, &defaut)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// L'échéance et le statut (AC-21 à AC-23)
// ---------------------------------------------------------------------------

/// L'échéance, le statut et le premier jour de retard d'un décompte, au jour
/// `aujourd_hui` ; trois `None` pour un brouillon. Le montant qui fixe
/// l'échéance est le montant confirmé s'il est posé, sinon le montant calculé
/// (C-3-16).
pub fn echeance_et_statut(
    v: &VatReturnRecord,
    comparaison: &Comparaison,
    aujourd_hui: NaiveDate,
) -> Result<Option<(Option<NaiveDate>, StatutDuPaiement)>, AppError> {
    if v.status()? == VatReturnStatus::Draft {
        return Ok(None);
    }
    let montant = v.amount_due.unwrap_or(comparaison.computed_amount_due);
    let periode = PeriodeCalendaire {
        numero: u32::try_from(v.period)
            .map_err(|_| invariant(v, format!("période {}", v.period)))?,
        du: v.period_start,
        au: v.period_end,
    };
    let filed_at = v
        .filed_at
        .ok_or_else(|| invariant(v, "déposé sans filed_at".to_string()))?;
    let depose_le = kesh_core::horloge::jour_suisse(filed_at.and_utc());
    let echeance = vat_payment::echeance_du_paiement(
        v.kind()?,
        &periode,
        v.periodicity()?,
        montant,
        depose_le,
    );
    let statut = vat_payment::statut_du_paiement(
        v.payment_entry_id.is_some(),
        montant,
        echeance,
        aujourd_hui,
    );
    Ok(Some((echeance, statut)))
}

// ---------------------------------------------------------------------------
// La proposition (AC-13 à AC-17)
// ---------------------------------------------------------------------------

/// Ce que donne la lecture d'un PDF : son texte et sa QR-facture, ou rien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LectureDuPdf {
    Lue {
        qr: Option<QrLue>,
        pages: Vec<String>,
    },
    Illisible,
}

/// Le lecteur d'un PDF : pdfium en production ([`lire_par_pdfium`]), un lecteur
/// injecté dans les tests. Appelé dans `spawn_blocking`.
pub type Lecteur = Arc<dyn Fn(&[u8]) -> LectureDuPdf + Send + Sync>;

/// Le lecteur de production : le texte des pages (`extract_text_from_pdf_bytes`),
/// **puis** la QR-facture (`decode_spc_from_pdf_bytes`) — le verrou de pdfium
/// pris l'un après l'autre. Une erreur du texte rend la pièce illisible ; une
/// erreur de la QR-facture laisse le texte seul décider. Un montant d'une autre
/// devise que le franc est écarté.
pub fn lire_par_pdfium(octets: &[u8]) -> LectureDuPdf {
    use crate::qr_decode::{DecodeConfig, decode_spc_from_pdf_bytes, extract_text_from_pdf_bytes};
    let Ok(pages) = extract_text_from_pdf_bytes(octets, PROPOSITION_PAGES_MAX) else {
        return LectureDuPdf::Illisible;
    };
    let config = DecodeConfig {
        max_pages: PROPOSITION_PAGES_MAX,
        ..DecodeConfig::default()
    };
    let qr = match decode_spc_from_pdf_bytes(octets, config) {
        Ok(Some(s)) => Some(QrLue {
            reference_scor: match s.reference {
                kesh_qrbill::ScannedReference::Scor(r) => Some(r),
                _ => None,
            },
            amount: if s.currency == "CHF" { s.amount } else { None },
        }),
        _ => None,
    };
    LectureDuPdf::Lue { qr, pages }
}

/// Une pièce lue : `Ok(lecture)` ou la raison de son illisibilité.
fn lire_une_piece(
    documents_dir: &std::path::Path,
    piece: &VatReturnDocumentRecord,
    lire: &Lecteur,
) -> Result<LecturePiece, &'static str> {
    let octets = match document_storage::read_document(documents_dir, &piece.storage_path) {
        Ok(o) => o,
        Err(ReadDocumentError::NotFound) => return Err("gone"),
        Err(ReadDocumentError::InvalidPath | ReadDocumentError::Io(_)) => return Err("io"),
    };
    match document_storage::sha256_of(octets.as_slice()) {
        Ok((empreinte, _)) if empreinte == piece.sha256 => {}
        Ok(_) => return Err("altered"),
        Err(_) => return Err("io"),
    }
    match lire(&octets) {
        LectureDuPdf::Lue { qr, pages } => Ok(LecturePiece {
            document_id: piece.id,
            qr,
            pages,
        }),
        LectureDuPdf::Illisible => Err("pdf_unreadable"),
    }
}

/// `{ status, value, source, documentId, candidates }` d'une valeur proposée.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidatRendu {
    pub value: String,
    pub source: &'static str,
    pub document_id: i64,
}

/// La référence proposée, telle que l'API la rend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceRendue {
    pub status: &'static str,
    pub value: Option<String>,
    pub formatted: Option<String>,
    pub source: Option<&'static str>,
    pub document_id: Option<i64>,
    pub candidates: Vec<CandidatRendu>,
}

/// Le montant proposé, tel que l'API le rend (montants en chaînes).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MontantRendu {
    pub status: &'static str,
    pub value: Option<String>,
    pub direction: &'static str,
    pub source: Option<&'static str>,
    pub document_id: Option<i64>,
    pub matches_computed: bool,
    pub candidates: Vec<CandidatRendu>,
}

/// Une pièce lue ou non.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceLue {
    pub document_id: i64,
    pub original_filename: String,
    pub read: bool,
    pub reason: Option<&'static str>,
}

/// `{ rfReference, amountDue }` confirmés.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaiementCourant {
    pub rf_reference: Option<String>,
    pub amount_due: Option<String>,
}

/// La comparaison rendue.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparaisonRendue {
    pub basis: &'static str,
    pub computed_amount_due: String,
    pub period_total: Option<String>,
}

/// `GET /api/v1/vat-returns/{id}/payment/proposal` (AC-17).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PropositionDuPaiement {
    pub vat_return_id: i64,
    pub version: i32,
    pub current: PaiementCourant,
    pub comparison: ComparaisonRendue,
    pub rf_reference: ReferenceRendue,
    pub amount_due: MontantRendu,
    pub documents: Vec<PieceLue>,
    pub notices: Vec<Notice>,
}

/// La comparaison d'un décompte lu sur la `Lecture` (la version remplacée lue de
/// même).
async fn comparaison_lue(
    lecture: &Lecture,
    company_id: i64,
    v: &VatReturnRecord,
) -> Result<Comparaison, AppError> {
    let remplacee = match v.supersedes_id {
        Some(sid) => vat_returns::find_by_id(lecture.pool(), company_id, sid).await?,
        None => None,
    };
    comparaison_de(v, remplacee.as_ref())
}

/// La proposition de la référence RF et du montant d'un décompte déposé, lue
/// des pièces `portal_pdf` (les cinq plus récentes) : chacune lue, vérifiée et
/// décodée dans **un** `spawn_blocking` ; aucune écriture, aucune trace ; jamais
/// `500` pour une pièce illisible. Brouillon : `409 VAT_RETURN_NOT_FILED` ;
/// inconnu ou d'une autre société : `404 VAT_RETURN_NOT_FOUND`.
pub async fn proposition_du_paiement(
    acces: &ContexteAcces,
    lecture: &Lecture,
    id: i64,
    documents_dir: PathBuf,
    lire: Lecteur,
) -> Result<PropositionDuPaiement, AppError> {
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = acces.company_id();
    let v = vat_returns::find_by_id(lecture.pool(), company_id, id)
        .await?
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })?;
    if v.status()? == VatReturnStatus::Draft {
        return Err(AppError::VatReturnNotFiled {
            vat_return_id: id,
            status: VatReturnStatus::Draft.as_str(),
            route: crate::errors::RouteNonDepose::Paiement,
        });
    }
    let comparaison = comparaison_lue(lecture, company_id, &v).await?;
    let mut pieces: Vec<VatReturnDocumentRecord> =
        vat_return_documents::list_by_return(lecture.pool(), company_id, id)
            .await?
            .into_iter()
            .filter(|p| GenreDePiece::depuis(&p.kind) == Some(GenreDePiece::PdfDuPortail))
            .collect();
    // Les plus récentes d'abord (`uploaded_at`, puis `id` décroissants).
    pieces.sort_by_key(|p| std::cmp::Reverse((p.uploaded_at, p.id)));
    pieces.truncate(PROPOSITION_PIECES_MAX);

    let mut lectures = Vec::new();
    let mut illisibles: Vec<(i64, &'static str)> = Vec::new();
    let mut documents = Vec::new();
    for piece in pieces {
        let dir = documents_dir.clone();
        let lire = lire.clone();
        let p = piece.clone();
        let resultat = tokio::task::spawn_blocking(move || lire_une_piece(&dir, &p, &lire))
            .await
            .unwrap_or(Err("pdf_unreadable"));
        let (read, reason) = match resultat {
            Ok(l) => {
                lectures.push(l);
                (true, None)
            }
            Err(r) => {
                illisibles.push((piece.id, r));
                (false, Some(r))
            }
        };
        documents.push(PieceLue {
            document_id: piece.id,
            original_filename: piece.original_filename,
            read,
            reason,
        });
    }

    let p = vat_payment::proposer(&lectures, &illisibles, &comparaison);
    let rendu = |c: &vat_payment::Candidat<String>| CandidatRendu {
        value: c.value.clone(),
        source: c.source.as_str(),
        document_id: c.document_id,
    };
    let reference = ReferenceRendue {
        status: p.reference.status.as_str(),
        value: p.reference.value.as_ref().map(|r| r.as_str().to_string()),
        formatted: p.reference.value.as_ref().map(|r| r.formatted()),
        source: p.reference.source.map(|s| s.as_str()),
        document_id: p.reference.document_id,
        candidates: p
            .reference
            .candidates
            .iter()
            .map(|c| {
                rendu(&vat_payment::Candidat {
                    value: c.value.as_str().to_string(),
                    source: c.source,
                    document_id: c.document_id,
                })
            })
            .collect(),
    };
    let montant = MontantRendu {
        status: p.montant.status.as_str(),
        value: p.montant.value.map(montant_en_texte),
        direction: p.montant.direction.as_str(),
        source: p.montant.source.map(|s| s.as_str()),
        document_id: p.montant.document_id,
        matches_computed: p.montant.matches_computed,
        candidates: p
            .montant
            .candidates
            .iter()
            .map(|c| {
                rendu(&vat_payment::Candidat {
                    value: montant_en_texte(c.value),
                    source: c.source,
                    document_id: c.document_id,
                })
            })
            .collect(),
    };
    Ok(PropositionDuPaiement {
        vat_return_id: v.id,
        version: v.version,
        current: PaiementCourant {
            rf_reference: v.rf_reference.clone(),
            amount_due: v.amount_due.map(montant_en_texte),
        },
        comparison: ComparaisonRendue {
            basis: comparaison.basis.as_str(),
            computed_amount_due: montant_en_texte(comparaison.computed_amount_due),
            period_total: comparaison.period_total.map(montant_en_texte),
        },
        rf_reference: reference,
        amount_due: montant,
        documents,
        notices: notices(&p.avis),
    })
}
