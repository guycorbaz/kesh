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
//!   à la lecture, jamais stockés ; composés pour une version par
//!   [`paiement_de_la_version`] (Story 87-4), qu'appellent le détail
//!   (`depots_tva::detail_de`) et l'échéancier (`echeancier_tva`).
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
    StatutPaiement, montant_en_texte,
};
use kesh_core::accounting::vat_returns::{VatReturnKind, VatReturnStatus};
use kesh_core::accounting::vat_settings::VatPeriodicity;
use kesh_core::types::CreditorReference;
use kesh_db::entities::vat_return::{VatReturnDocumentRecord, VatReturnRecord};
use kesh_db::errors::DbError;
use kesh_db::repositories::{vat_instalments, vat_return_documents, vat_returns};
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

/// La version **initiale retenue** d'une année annuelle (Story 87-5a, AC-10,
/// C-5a-14) : `kind = initial`, `revision = 1`, `period = 1`, `periodicity =
/// yearly` lue à **son** enregistrement, hors brouillon, quel que soit son
/// statut (`filed`, `reopened`, `superseded`) — la seule version sur laquelle
/// les acomptes payés s'imputent. **Seul** prédicat de cette règle.
pub fn est_l_initiale_retenue(v: &VatReturnRecord) -> Result<bool, AppError> {
    Ok(v.kind()? == VatReturnKind::Initial
        && v.revision == 1
        && v.period == 1
        && v.periodicity()? == VatPeriodicity::Yearly
        && v.status()? != VatReturnStatus::Draft)
}

/// Le montant de comparaison d'une version, la version qu'elle remplace déjà
/// lue (`None` hors rectificatif) — `vat_payment::montant_de_comparaison`.
/// `acomptes_payes_de_l_annee` (Story 87-5a, AC-10, C-5a-20) : le total des
/// montants **payés** (écritures de paiement, C-0-26) des acomptes payés de
/// l'année de `v`, lu une fois par
/// requête par l'appelant (`vat_instalments::paid_total_by_year`, sans
/// verrou) ; passé en `Some` à la **seule** version initiale retenue
/// ([`est_l_initiale_retenue`]), `None` à toute autre (un rectificatif garde
/// son delta, une concordance le sien). Un rectificatif dont la version
/// remplacée manque (un invariant rompu) n'a rien à comparer : `409
/// VAT_RETURN_SUPERSEDED_MISSING`, non un `500` (revue de code P2, L9).
pub fn comparaison_de(
    v: &VatReturnRecord,
    remplacee: Option<&VatReturnRecord>,
    acomptes_payes_de_l_annee: Decimal,
) -> Result<Comparaison, AppError> {
    if remplacee.is_none() && v.kind()? == VatReturnKind::Correction {
        return Err(AppError::VatReturnSupersededMissing {
            vat_return_id: v.id,
        });
    }
    let i = v.instantane()?;
    let r = remplacee.map(|r| r.instantane()).transpose()?;
    let acomptes = est_l_initiale_retenue(v)?.then_some(acomptes_payes_de_l_annee);
    vat_payment::montant_de_comparaison(v.kind()?, &i, r.as_ref(), acomptes)
        .map_err(|e| invariant(v, e))
}

/// Le `computedAmountDue` servi par la liste et le détail d'un décompte (Story
/// 87-5a, AC-10, C-5a-21) : pour la version initiale retenue, le reste à payer
/// (`computed_amount_due` de [`comparaison_de`]) ; pour **toute autre**
/// version, `depots_tva::montant_calcule` de son instantané — un rectificatif
/// garde le **total** de sa période, non le delta de la comparaison.
pub fn montant_calcule_servi(
    v: &VatReturnRecord,
    remplacee: Option<&VatReturnRecord>,
    acomptes_payes_de_l_annee: Decimal,
) -> Result<Decimal, AppError> {
    if est_l_initiale_retenue(v)? {
        Ok(comparaison_de(v, remplacee, acomptes_payes_de_l_annee)?.computed_amount_due)
    } else {
        Ok(crate::services::depots_tva::montant_calcule(
            &v.instantane()?,
        ))
    }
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
    let montant = montant_utilise(v, comparaison);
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

/// Le montant **utilisé** pour l'échéance et le statut d'une version : le
/// montant confirmé (`amount_due`) s'il est posé, sinon le montant de
/// comparaison calculé (C-3-16). Seule écriture de cette règle (Story 87-4,
/// AC-4) : [`echeance_et_statut`] et [`paiement_de_la_version`] l'appellent.
pub fn montant_utilise(v: &VatReturnRecord, comparaison: &Comparaison) -> Decimal {
    v.amount_due.unwrap_or(comparaison.computed_amount_due)
}

/// Le paiement d'une version, tel que le détail (`GET /vat-returns/{id}`) et
/// l'échéancier (`GET /vat-calendar`) le servent (Story 87-4, AC-4, C-4-22).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaiementDeLaVersion {
    /// Le montant de comparaison ; `None` pour un rectificatif dont la version
    /// remplacée manque (rien à comparer).
    pub comparaison: Option<Comparaison>,
    /// Le montant utilisé ([`montant_utilise`]) ; `None` s'il est inconnu.
    pub montant: Option<Decimal>,
    pub echeance: Option<NaiveDate>,
    pub statut: StatutPaiement,
    pub interest_from: Option<NaiveDate>,
}

/// Le paiement d'une version au jour `aujourd_hui`, **seule composition** des
/// règles de `vat_payment` pour une version (C-0-12) : un brouillon → `None` ;
/// un rectificatif dont la version remplacée manque (un invariant rompu) →
/// `paid` si son paiement est rapproché (un fait connu, sans échéance ni
/// intérêt), `None` sinon ; sinon [`comparaison_de`] puis
/// [`echeance_et_statut`]. `remplacee` : la version que `v` remplace, déjà lue ;
/// `acomptes_payes_de_l_annee` : passé tel quel à [`comparaison_de`] (Story
/// 87-5a) — pour la version initiale retenue, tant que le montant n'est pas
/// confirmé, l'échéance et le statut se jugent sur le reste à payer.
pub fn paiement_de_la_version(
    v: &VatReturnRecord,
    remplacee: Option<&VatReturnRecord>,
    acomptes_payes_de_l_annee: Decimal,
    aujourd_hui: NaiveDate,
) -> Result<Option<PaiementDeLaVersion>, AppError> {
    if v.status()? == VatReturnStatus::Draft {
        return Ok(None);
    }
    if v.kind()? == VatReturnKind::Correction && remplacee.is_none() {
        return Ok(v.payment_entry_id.is_some().then_some(PaiementDeLaVersion {
            comparaison: None,
            montant: None,
            echeance: None,
            statut: StatutPaiement::Paid,
            interest_from: None,
        }));
    }
    let comparaison = comparaison_de(v, remplacee, acomptes_payes_de_l_annee)?;
    let Some((echeance, statut)) = echeance_et_statut(v, &comparaison, aujourd_hui)? else {
        return Ok(None);
    };
    Ok(Some(PaiementDeLaVersion {
        montant: Some(montant_utilise(v, &comparaison)),
        comparaison: Some(comparaison),
        echeance,
        statut: statut.status,
        interest_from: statut.interest_from,
    }))
}

/// La forme rendue d'une comparaison (montants en chaînes au centime) : seule
/// conversion, partagée par la proposition et l'échéancier (Story 87-4, AC-4).
pub fn comparaison_rendue(c: &Comparaison) -> ComparaisonRendue {
    ComparaisonRendue {
        basis: c.basis.as_str(),
        computed_amount_due: montant_en_texte(c.computed_amount_due),
        period_total: c.period_total.map(montant_en_texte),
    }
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
    let payes =
        vat_instalments::paid_total_by_year(lecture.pool(), company_id, i32::from(v.year)).await?;
    comparaison_de(v, remplacee.as_ref(), payes)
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
            original_filename: crate::document_storage::nom_de_la_piece_enregistree(
                &piece.original_filename,
                &piece.mime_type,
            ),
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
        comparison: comparaison_rendue(&comparaison),
        rf_reference: reference,
        amount_due: montant,
        documents,
        notices: notices(&p.avis),
    })
}

#[cfg(test)]
mod tests {
    //! Story 87-4 (T-3, AC-4) — `paiement_de_la_version` sur des enregistrements
    //! construits, sans base. Fixtures fictives ; dates recomptées à la main.

    use std::collections::HashMap;

    use chrono::{NaiveDate, NaiveDateTime};
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_form::{EntreeFormulaire, calculer_formulaire};
    use kesh_core::accounting::vat_payment::BaseDeComparaison;
    use kesh_core::accounting::vat_returns::{EnteteFige, instantane_du_formulaire};
    use kesh_core::accounting::vat_settings::{
        Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
    };
    use rust_decimal_macros::dec;

    use super::*;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    fn a(y: i32, m: u32, j: u32) -> NaiveDateTime {
        d(y, m, j).and_hms_opt(10, 0, 0).unwrap()
    }

    /// L'instantané vide du T3 2026, son total posé à `payable`.
    fn figures(payable: Decimal) -> String {
        let e = EntreeFormulaire {
            reglage: ReglageAnnee {
                year: 2026,
                method: VatMethod::Effective,
                periodicity: VatPeriodicity::Quarterly,
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
            periode: PeriodeCalendaire {
                numero: 3,
                du: d(2026, 7, 1),
                au: d(2026, 9, 30),
            },
            inscriptions: vec![Inscription {
                id: None,
                du: d(2010, 1, 1),
                au: None,
            }],
            lignes: Vec::new(),
            codes: HashMap::new(),
            taux: HashMap::new(),
            historique_des_taux: Vec::new(),
            aujourd_hui: d(2027, 1, 1),
            activites: HashMap::new(),
            taux_nets: HashMap::new(),
        };
        let entete = EnteteFige {
            uid: "CHE-109.322.551".into(),
            organisation_name: "Société de fixture SA".into(),
            generation_time: 1_765_000_000,
            product_version: "0.0.0-test".into(),
            text280: None,
        };
        let mut i = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
            .unwrap()
            .0;
        i.totals.payable = payable;
        i.totals.payable_rounded = payable;
        i.vers_json()
    }

    /// Une version du T3 2026.
    fn version(id: i64, kind: &str, status: &str, payable: Decimal) -> VatReturnRecord {
        VatReturnRecord {
            id,
            company_id: 1,
            year: 2026,
            period: 3,
            period_start: d(2026, 7, 1),
            period_end: d(2026, 9, 30),
            kind: kind.into(),
            revision: 1,
            status: status.into(),
            method: "effective".into(),
            periodicity: "quarterly".into(),
            consideration: "agreed".into(),
            figures_json: figures(payable),
            rounding_5ct: false,
            xml_sha256: None,
            rf_reference: None,
            amount_due: None,
            filed_at: (status != "draft").then(|| a(2026, 10, 15)),
            filed_by: None,
            supersedes_id: None,
            settlement_entry_id: None,
            payment_entry_id: None,
            reopened_at: None,
            reopened_by: None,
            reopen_reason: None,
            version: 1,
            created_at: a(2026, 10, 1),
            created_by: 1,
            updated_at: a(2026, 10, 1),
        }
    }

    /// Story 87-5a (AC-10) : T-3 de 87-4 passe `Decimal::ZERO` (aucun acompte
    /// payé) — montant, échéance et statut inchangés.
    fn lire(v: &VatReturnRecord, r: Option<&VatReturnRecord>, j: NaiveDate) -> PaiementDeLaVersion {
        paiement_de_la_version(v, r, Decimal::ZERO, j)
            .unwrap()
            .expect("un paiement")
    }

    #[test]
    fn t3_brouillon_rien() {
        let v = version(1, "initial", "draft", dec!(400));
        assert_eq!(
            paiement_de_la_version(&v, None, Decimal::ZERO, d(2027, 1, 1)).unwrap(),
            None
        );
    }

    #[test]
    fn t3_montant_confirme_puis_calcule() {
        let mut v = version(1, "initial", "filed", dec!(400));
        v.amount_due = Some(dec!(500));
        let p = lire(&v, None, d(2026, 11, 1));
        assert_eq!(p.montant, Some(dec!(500)));
        assert_eq!(p.echeance, Some(d(2026, 11, 29)));
        assert_eq!(p.statut, StatutPaiement::Open);
        let c = p.comparaison.unwrap();
        assert_eq!(montant_utilise(&v, &c), dec!(500));
        // Sans confirmation : le statut se juge sur le calculé ; en retard le 1.12.
        v.amount_due = None;
        let p = lire(&v, None, d(2026, 12, 1));
        assert_eq!(p.montant, Some(dec!(400)));
        assert_eq!(p.statut, StatutPaiement::Overdue);
        assert_eq!(p.interest_from, Some(d(2026, 11, 30)));
    }

    #[test]
    fn t3_montant_nul_rien_a_payer() {
        let v = version(1, "initial", "filed", dec!(0));
        let p = lire(&v, None, d(2027, 3, 1));
        assert_eq!(p.statut, StatutPaiement::NothingDue);
        assert_eq!(p.echeance, None);
        assert_eq!(p.interest_from, None);
    }

    #[test]
    fn t3_paye_avant_et_apres_l_echeance() {
        let mut v = version(1, "initial", "filed", dec!(400));
        v.payment_entry_id = Some(77);
        for j in [d(2026, 11, 1), d(2027, 3, 1)] {
            let p = lire(&v, None, j);
            assert_eq!(p.statut, StatutPaiement::Paid);
            assert_eq!(p.interest_from, None);
        }
    }

    /// Remboursement déposé le 15.10.2026 : échéance au 60e jour (14.12.2026),
    /// intérêt rémunératoire dès le 61e (15.12.2026) — M-9.
    #[test]
    fn t3_remboursement_depuis_le_depot() {
        let v = version(1, "initial", "filed", dec!(-300));
        let p = lire(&v, None, d(2026, 12, 16));
        assert_eq!(p.echeance, Some(d(2026, 12, 14)));
        assert_eq!(p.statut, StatutPaiement::Overdue);
        assert_eq!(p.interest_from, Some(d(2026, 12, 15)));
        assert_eq!(p.montant, Some(dec!(-300)));
        assert_eq!(lire(&v, None, d(2026, 12, 14)).statut, StatutPaiement::Open);
    }

    /// M-17 — un rectificatif au delta nul, total positif, non confirmé,
    /// échéance passée : rien à payer (le delta, non le total).
    #[test]
    fn t3_rectificatif_delta_nul() {
        let initiale = version(1, "initial", "superseded", dec!(400));
        let mut r = version(2, "correction", "filed", dec!(400));
        r.supersedes_id = Some(1);
        r.revision = 2;
        let p = lire(&r, Some(&initiale), d(2027, 1, 10));
        assert_eq!(p.statut, StatutPaiement::NothingDue);
        let c = p.comparaison.unwrap();
        assert_eq!(c.basis, BaseDeComparaison::Delta);
        assert_eq!(c.computed_amount_due, dec!(0));
        assert_eq!(c.period_total, Some(dec!(400)));
        let rendue = comparaison_rendue(&c);
        assert_eq!(rendue.basis, "delta");
        assert_eq!(rendue.computed_amount_due, "0.00");
        assert_eq!(rendue.period_total.as_deref(), Some("400.00"));
    }

    #[test]
    fn t3_rectificatif_sans_version_remplacee() {
        let mut r = version(2, "correction", "filed", dec!(400));
        r.supersedes_id = Some(1);
        assert_eq!(
            paiement_de_la_version(&r, None, Decimal::ZERO, d(2027, 1, 10)).unwrap(),
            None
        );
        r.payment_entry_id = Some(9);
        let p = lire(&r, None, d(2027, 1, 10));
        assert_eq!(p.statut, StatutPaiement::Paid);
        assert_eq!(p.comparaison, None);
        assert_eq!(p.montant, None);
        assert_eq!(p.echeance, None);
    }

    // -----------------------------------------------------------------------
    // T-8 (Story 87-5a) — la version qui reçoit les acomptes payés (AC-10)
    // -----------------------------------------------------------------------

    /// L'initiale annuelle 2026, période 1, déposée.
    fn annuelle(id: i64, kind: &str, status: &str, payable: Decimal) -> VatReturnRecord {
        let mut v = version(id, kind, status, payable);
        v.period = 1;
        v.period_start = d(2026, 1, 1);
        v.period_end = d(2026, 12, 31);
        v.periodicity = "yearly".into();
        v.filed_at = (status != "draft").then(|| a(2027, 2, 15));
        v
    }

    #[test]
    fn t8_est_l_initiale_retenue() {
        for s in ["filed", "reopened", "superseded"] {
            assert!(
                est_l_initiale_retenue(&annuelle(1, "initial", s, dec!(12000))).unwrap(),
                "{s}"
            );
        }
        assert!(!est_l_initiale_retenue(&annuelle(1, "initial", "draft", dec!(1))).unwrap());
        // Trimestrielle, rectificatif, concordance, révision 2 : non.
        assert!(!est_l_initiale_retenue(&version(1, "initial", "filed", dec!(1))).unwrap());
        let mut r = annuelle(2, "correction", "filed", dec!(1));
        r.revision = 2;
        assert!(!est_l_initiale_retenue(&r).unwrap());
        let mut c = annuelle(3, "annual", "filed", dec!(1));
        c.period = 0;
        assert!(!est_l_initiale_retenue(&c).unwrap());
        let mut r2 = annuelle(4, "initial", "filed", dec!(1));
        r2.revision = 2;
        assert!(!est_l_initiale_retenue(&r2).unwrap());
    }

    #[test]
    fn t8_comparaison_de_la_version_retenue() {
        let v = annuelle(1, "initial", "filed", dec!(12000));
        let c = comparaison_de(&v, None, dec!(6000)).unwrap();
        assert_eq!(c.computed_amount_due, dec!(6000));
        assert_eq!(c.instalments_paid, Some(dec!(6000)));
        // Aucun acompte payé : Some(0), reste = impôt.
        let c = comparaison_de(&v, None, Decimal::ZERO).unwrap();
        assert_eq!(c.instalments_paid, Some(Decimal::ZERO));
        assert_eq!(c.computed_amount_due, dec!(12000));
        // Trop-versé : négatif.
        let v = annuelle(1, "initial", "filed", dec!(4000));
        assert_eq!(
            comparaison_de(&v, None, dec!(4500))
                .unwrap()
                .computed_amount_due,
            dec!(-500)
        );
    }

    #[test]
    fn t8_les_autres_versions_ne_recoivent_rien() {
        // M-5 : un rectificatif garde son delta, sans acompte.
        let initiale = annuelle(1, "initial", "superseded", dec!(12000));
        let mut r = annuelle(2, "correction", "filed", dec!(13000));
        r.supersedes_id = Some(1);
        r.revision = 2;
        let c = comparaison_de(&r, Some(&initiale), dec!(6000)).unwrap();
        assert_eq!(c.computed_amount_due, dec!(1000));
        assert_eq!(c.instalments_paid, None);
        // Trimestrielle : inchangée.
        let t = version(3, "initial", "filed", dec!(400));
        let c = comparaison_de(&t, None, dec!(6000)).unwrap();
        assert_eq!(c.computed_amount_due, dec!(400));
        assert_eq!(c.instalments_paid, None);
        // M-12 : `montant_calcule_servi` du rectificatif = le total de la
        // période, non le delta ; de l'initiale retenue = le reste.
        assert_eq!(
            montant_calcule_servi(&r, Some(&initiale), dec!(6000)).unwrap(),
            dec!(13000)
        );
        assert_eq!(
            montant_calcule_servi(&initiale, None, dec!(6000)).unwrap(),
            dec!(6000)
        );
        assert_eq!(
            montant_calcule_servi(&t, None, dec!(6000)).unwrap(),
            dec!(400)
        );
    }

    #[test]
    fn t8_statut_sur_le_reste_tant_que_non_confirme() {
        // Échéance du décompte annuel 2026 : fin février 2027 (60 jours).
        let v = annuelle(1, "initial", "filed", dec!(12000));
        let p = paiement_de_la_version(&v, None, dec!(12000), d(2027, 6, 1))
            .unwrap()
            .unwrap();
        assert_eq!(p.statut, StatutPaiement::NothingDue);
        assert_eq!(p.echeance, None);
        let p = paiement_de_la_version(&v, None, dec!(6000), d(2027, 6, 1))
            .unwrap()
            .unwrap();
        assert_eq!(p.statut, StatutPaiement::Overdue);
        assert_eq!(p.montant, Some(dec!(6000)));
        // Confirmé : le montant confirmé l'emporte.
        let mut v = v;
        v.amount_due = Some(dec!(12000));
        let p = paiement_de_la_version(&v, None, dec!(12000), d(2027, 6, 1))
            .unwrap()
            .unwrap();
        assert_eq!(p.montant, Some(dec!(12000)));
        assert_eq!(p.statut, StatutPaiement::Overdue);
    }
}
