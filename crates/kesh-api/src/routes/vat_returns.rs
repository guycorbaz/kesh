//! Routes `/api/v1/vat-returns` — les décomptes de TVA déposés (Story 84-3a,
//! Epic 84, TVA-4 de la conception, § 6.1).
//!
//! - `GET /vat-returns?year=` : les décomptes de l'année et le statut de dépôt
//!   de chaque période ; `GET /vat-returns/{id}` : le décompte ;
//!   `GET /vat-returns/{id}/lines` : les lignes de son instantané ;
//!   `GET /vat-returns/{id}/xml` : le XML eCH-0217 **de l'instantané**, tracé
//!   `report.exported`. Tous rôles, clés d'API comprises.
//! - `POST /vat-returns` : fige le décompte d'une période terminée dans un
//!   brouillon ; `POST /vat-returns/{id}/file` : « J'ai déposé ce décompte » ;
//!   `DELETE /vat-returns/{id}` : supprime un **brouillon** (un dépôt ne se
//!   supprime jamais, art. 70 LTVA). Comptable et Administrateur, clés
//!   `read-write` du même rang.
//!
//! - `POST /vat-returns/{id}/reopen` (84-4a) : rouvre la dernière version
//!   déposée d'une période, avec un motif ; Administrateur seul, fermée aux
//!   clés d'API (`admin_routes`). `POST /vat-returns/{id}/corrections`
//!   (84-4a) : le brouillon rectificatif d'une version rouverte ; Comptable et
//!   Administrateur, comme `POST /vat-returns`. Toutes deux enveloppées dans
//!   `retry_app_on_deadlock` (`vat_returns::reopen`,
//!   `vat_returns::create_correction`) ; leur transaction prend d'abord
//!   `lock_for_update_in_tx` (rangs 1, 2 et 4).
//!
//! Les lectures passent par `services::depots_tva` ; les trois écritures se
//! font ici, en une transaction chacune, par le dépôt `kesh-db` de 84-1, avec
//! leur audit (acteur par `for_actor`, clé d'API comprise) dans la même
//! transaction (C-3a-12). La société est celle de `current_user`, jamais un
//! paramètre ; un décompte d'une autre société rend `404 VAT_RETURN_NOT_FOUND`.
//!
//! **Ordre des verrous** (C-0-8, C-0-13) : pris par les fonctions de 84-1 et
//! du service ; le dépôt ne lit rien dans sa transaction avant
//! `lock_for_filing_in_tx` (rangs 1 à 5), qui ouvre ainsi la vue de lecture du
//! recalcul **après** ses verrous. Il est enveloppé dans
//! `retry_app_on_deadlock` (opération `vat_returns::file`), et ce rejeu est un
//! **moyen**, non une défense : un écrivain du journal tient l'exercice puis prend
//! le verrou partagé de la clé étrangère sur `companies`, quand le dépôt tient la
//! sentinelle de société puis attend l'exercice — un cycle réel (1213), dont la
//! victime est rejouée. Les deux côtés sont prouvés par
//! `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot` et
//! `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` (`vat_returns_e2e.rs`,
//! Story 84-7).
//!
//! Story 84-7 : au dépôt d'une concordance, les brouillons rectificatifs des
//! versions regelées sont signalés (notice `CORRECTION_DRAFT_ORPHANED`, audit
//! `orphaned_correction_drafts`) ; le dépôt d'un tel brouillon est refusé avant
//! le recalcul, `VAT_RETURN_NOT_CORRECTABLE` avec `details.annualReturnId`.

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::vat_returns::{RefusDecompte, VatReturnKind};
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{audit_log, vat_returns};
use serde::Deserialize;
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::errors::{AppError, t};
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;
use crate::routes::api_keys::ensure_not_pat;
use crate::routes::vat_periods::reponse_du_xml_avec;
use crate::routes::vat_settings::annee_du_chemin;
use crate::services::acces::ContexteAcces;
use crate::services::concordance_annuelle::{
    brouillons_orphelins_in_tx, creer_concordance_in_tx, ecarts_de_la_concordance_in_tx,
    lecture_de_la_concordance, notices_du_depot_in_tx,
};
use crate::services::decompte_ecriture::{self, Choix};
use crate::services::depots_tva::{
    self, EXIGENCE_DEPOSER, Ecarts, Notice, codes_des_notices, concordance_deposee_in_tx,
    controler_periode_finie, controler_periode_libre_in_tx, creer_brouillon_in_tx, delta_du_depot,
    delta_totals_pour_audit, ecarts_du_brouillon_in_tx, erreur_du_depot, instant_de_reouverture,
    montant_calcule, notices_d_etat, notices_de_reouverture, refus_de_reouverture,
    refus_du_brouillon_orphelin_in_tx, xml_de_l_instantane,
};
use crate::services::paiement_tva;
use crate::services::parametres::annee_unique;
use crate::services::rapports::tracer_les_lignes_non_comptees;
use crate::services::vat_xml::traduire_par_l_installation;

use super::tx::{begin, commit};

// ---------------------------------------------------------------------------
// Corps des requêtes
// ---------------------------------------------------------------------------

/// Corps de `POST /vat-returns` (AC-2).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVatReturnBody {
    pub year: i32,
    pub period: u32,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default, rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: Option<bool>,
}

impl_validation_extractor!(
    CreateVatReturnExtractor,
    CreateVatReturnBody,
    "year, period, kind?, roundPayableTo5ct?"
);

/// Corps de `POST /vat-returns/{id}/file` (AC-9).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileVatReturnBody {
    pub version: i32,
    #[serde(default)]
    pub acknowledge_stale: Option<bool>,
    /// Story 84-5 (AC-12.2, C-5-7) : l'accusé d'irréversibilité, exigé au dépôt
    /// d'une concordance annuelle seulement.
    #[serde(default)]
    pub acknowledge_irreversible: Option<bool>,
    /// Story 86-9 : la confirmation des lignes que Kesh ne compte pas, exigée
    /// seulement si le décompte en porte (`409 VAT_RETURN_LINES_NOT_COUNTED`).
    #[serde(default)]
    pub acknowledge_lines_not_counted: Option<bool>,
}

impl_validation_extractor!(
    FileVatReturnExtractor,
    FileVatReturnBody,
    "version, acknowledgeStale?, acknowledgeIrreversible?, acknowledgeLinesNotCounted?"
);

/// Corps de `DELETE /vat-returns/{id}` (AC-13).
#[derive(Debug, Deserialize)]
pub struct DeleteVatReturnBody {
    pub version: i32,
}

impl_validation_extractor!(DeleteVatReturnExtractor, DeleteVatReturnBody, "version");

/// Corps de `POST /vat-returns/{id}/reopen` (84-4a AC-1, C-4a-1).
#[derive(Debug, Deserialize)]
pub struct ReopenVatReturnBody {
    pub version: i32,
    pub motif: String,
}

impl_validation_extractor!(
    ReopenVatReturnExtractor,
    ReopenVatReturnBody,
    "version, motif"
);

/// Corps de `POST /vat-returns/{id}/corrections` (84-4a AC-8).
#[derive(Debug, Deserialize)]
pub struct CreateCorrectionBody {
    pub version: i32,
}

impl_validation_extractor!(CreateCorrectionExtractor, CreateCorrectionBody, "version");

/// Borne du motif de réouverture, en scalaires Unicode (celle de la
/// réouverture d'exercice, `REOPEN_MOTIF_MAX`).
const MOTIF_MAX: usize = 500;

/// Le motif de réouverture (84-4a AC-2) : trimé, non vide, au plus
/// [`MOTIF_MAX`] scalaires Unicode.
fn motif_de_reouverture(brut: &str) -> Result<String, AppError> {
    let motif = brut.trim().to_string();
    if motif.is_empty() {
        return Err(AppError::Validation(t(
            "error-vat-return-reopen-motif-empty",
            "Le motif de la réouverture est obligatoire.",
        )));
    }
    if motif.chars().count() > MOTIF_MAX {
        return Err(AppError::Validation(t(
            "error-vat-return-reopen-motif-too-long",
            "Le motif de la réouverture est trop long (500 caractères au plus).",
        )));
    }
    Ok(motif)
}

/// La période d'une requête `?period=` (84-4a AC-16) : un entier de 0 à 12.
fn periode_du_filtre(brut: &str) -> Result<u32, AppError> {
    match brut.parse::<u32>() {
        Ok(p) if p <= 12 => Ok(p),
        _ => Err(AppError::Validation(format!(
            "period : « {brut} » n'est pas une période de 0 à 12"
        ))),
    }
}

/// Le genre demandé à la création (C-3a-5) : `initial`, ou `annual` (la
/// concordance annuelle, Story 84-5) ; `correction` se crée par
/// `POST /vat-returns/{id}/corrections` (84-4a).
fn genre_de_la_creation(kind: Option<&str>) -> Result<VatReturnKind, AppError> {
    match kind {
        None => Ok(VatReturnKind::Initial),
        Some(k) => match k.parse::<VatReturnKind>() {
            Ok(VatReturnKind::Initial) => Ok(VatReturnKind::Initial),
            Ok(VatReturnKind::Correction) => Err(AppError::Validation(
                "kind : un décompte rectificatif se crée par POST /api/v1/vat-returns/{id}/corrections"
                    .to_string(),
            )),
            Ok(VatReturnKind::Annual) => Ok(VatReturnKind::Annual),
            Err(_) => Err(AppError::Validation(format!(
                "kind : « {k} » n'est pas un genre de décompte (initial, annual)"
            ))),
        },
    }
}

/// La période du corps (C-3a-21 b) : de 1 à 12 pour un décompte initial ; `0`
/// et seulement `0` pour une concordance annuelle (Story 84-5, AC-11.1), et
/// `0` exige `kind = annual`.
fn periode_du_corps(period: u32, kind: VatReturnKind) -> Result<u32, AppError> {
    match (kind, period) {
        (VatReturnKind::Annual, 0) => Ok(0),
        (VatReturnKind::Annual, p) => Err(AppError::Validation(format!(
            "period : une concordance annuelle (kind: \"annual\") porte la période 0, non {p}"
        ))),
        (_, 0) => Err(AppError::Validation(
            "period : la période 0 est celle de la concordance annuelle (kind: \"annual\")"
                .to_string(),
        )),
        (_, p) if (1..=12).contains(&p) => Ok(p),
        (_, p) => Err(AppError::Validation(format!(
            "period : {p} n'est pas une période de 1 à 12"
        ))),
    }
}

// ---------------------------------------------------------------------------
// Lectures
// ---------------------------------------------------------------------------

/// `GET /api/v1/vat-returns?year=&period=` (AC-7 ; `period` facultatif,
/// 84-4a AC-16) : `year` obligatoire (C-3a-14).
pub async fn list_vat_returns(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(paires): Query<Vec<(String, String)>>,
) -> Result<Json<depots_tva::DepotsDeLAnnee>, AppError> {
    // Story 87-4 (C-4-9) : le jugement de `year`, une seule fois.
    let year = annee_unique(&paires)?;
    let mut periodes = paires.iter().filter(|(n, _)| n == "period");
    let period = match (periodes.next(), periodes.next()) {
        (None, _) => None,
        (Some((_, v)), None) => Some(periode_du_filtre(v)?),
        (Some(_), Some(_)) => {
            return Err(AppError::Validation(
                "period : le paramètre ne peut être donné qu'une fois".to_string(),
            ));
        }
    };
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::depots_de_l_annee(&acces, &state.lecture(), year, period).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}` (AC-5).
pub async fn get_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<depots_tva::DetailDuDepot>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::detail_du_depot(&acces, &state.lecture(), id).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}/lines` (AC-6).
pub async fn get_vat_return_lines(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<kesh_core::accounting::vat_returns::LigneInstantanee>>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        depots_tva::lignes_du_depot(&acces, &state.lecture(), id).await?,
    ))
}

/// `GET /api/v1/vat-returns/{id}/xml` (AC-8) : le XML de l'instantané, même
/// réponse que 83-5b, l'en-tête `Kesh-Vat-Xml-Report` augmenté de
/// `vatReturnId`, `status` et `matchesFiledSha256`.
pub async fn export_vat_return_xml(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    let depot = depots_tva::xml_du_depot(&acces, &state.lecture(), &state.trace(), id).await?;
    let en_tete = depot.valeur_de_l_en_tete();
    reponse_du_xml_avec(&state.i18n, depot.fichier, en_tete)
}

// ---------------------------------------------------------------------------
// Écritures
// ---------------------------------------------------------------------------

/// L'audit d'un geste sur un décompte, dans la transaction (AC-15) ; l'entrée
/// est construite au site d'appel, l'action en littéral (garde
/// `tests/audit_label_registry.rs`).
async fn auditer(
    tx: &mut Transaction<'_, MySql>,
    entree: NewAuditLogEntry,
) -> Result<(), AppError> {
    audit_log::insert_in_tx(tx, entree).await?;
    Ok(())
}

/// Les clés communes des `details` d'audit d'un décompte.
fn details_communs(v: &VatReturnRecord) -> serde_json::Value {
    serde_json::json!({
        "year": v.year,
        "period": v.period,
        "kind": v.kind,
        "revision": v.revision,
    })
}

/// Les `details` de `vat_return.created` (AC-15 ; 84-4a les complète pour un
/// rectificatif).
async fn details_de_creation(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    v: &VatReturnRecord,
) -> Result<serde_json::Value, AppError> {
    let i = v.instantane()?;
    let lignes = vat_returns::list_lines_on(tx, company_id, v.id).await?;
    let mut details = details_communs(v);
    details["period_start"] = serde_json::json!(v.period_start.to_string());
    details["period_end"] = serde_json::json!(v.period_end.to_string());
    details["method"] = serde_json::json!(v.method);
    details["periodicity"] = serde_json::json!(v.periodicity);
    details["consideration"] = serde_json::json!(v.consideration);
    details["rounding_5ct"] = serde_json::json!(v.rounding_5ct);
    details["computed_amount_due"] = serde_json::json!(montant_calcule(&i).to_string());
    details["lines"] = serde_json::json!(lignes.len());
    Ok(details)
}

/// Le détail d'un décompte, augmenté de ses `notices` (84-4a AC-4, AC-8).
fn avec_notices(
    detail: depots_tva::DetailDuDepot,
    notices: &[Notice],
) -> Result<serde_json::Value, AppError> {
    let mut v = serde_json::to_value(detail)
        .map_err(|e| AppError::Internal(format!("détail du décompte : {e}")))?;
    v["notices"] =
        serde_json::to_value(notices).map_err(|e| AppError::Internal(format!("notices : {e}")))?;
    Ok(v)
}

/// `POST /api/v1/vat-returns` (AC-2) : le brouillon d'une période terminée,
/// figé par `creer_brouillon_in_tx` ; `201`, le décompte, `Location`.
pub async fn create_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    CreateVatReturnExtractor(body): CreateVatReturnExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    let kind = genre_de_la_creation(body.kind.as_deref())?;
    let period = periode_du_corps(body.period, kind)?;
    // L'année, bornée comme celle de `GET /?year=` (revue P1, L5).
    let year = annee_du_chemin(&body.year.to_string())?;
    if kind == VatReturnKind::Annual {
        return creer_concordance(
            &state,
            &current_user,
            &acces,
            year,
            body.round_payable_to_5ct,
        )
        .await;
    }
    let mut tx = begin(&state).await?;
    let v = creer_brouillon_in_tx(
        &mut tx,
        &acces,
        &*state.horloge,
        year,
        period,
        kind,
        None,
        body.round_payable_to_5ct,
    )
    .await?;
    let details = details_de_creation(&mut tx, current_user.company_id, &v).await?;
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_return.created",
            "vat_return",
            v.id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    // Le détail bâti depuis l'enregistrement lu dans la transaction (revue P1, L8).
    let detail = depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &v).await?;
    let location = HeaderValue::from_str(&format!("/api/v1/vat-returns/{}", v.id))
        .map_err(|e| AppError::Internal(format!("en-tête Location : {e}")))?;
    let mut reponse = (StatusCode::CREATED, Json(detail)).into_response();
    reponse.headers_mut().insert(header::LOCATION, location);
    Ok(reponse)
}

/// Les `basis` de l'instantané d'une concordance, en snake_case (audit).
fn basis_pour_audit(
    i: &kesh_core::accounting::vat_returns::InstantaneDecompte,
) -> serde_json::Value {
    serde_json::json!(
        i.annual
            .iter()
            .flat_map(|a| a.basis.iter())
            .map(|b| serde_json::json!({
                "period": b.period,
                "return_id": b.return_id,
                "revision": b.revision,
                "status": b.status,
            }))
            .collect::<Vec<_>>()
    )
}

/// `POST /api/v1/vat-returns` avec `kind = annual` (Story 84-5, AC-11) : le
/// brouillon de la concordance annuelle, figé par `creer_concordance_in_tx`,
/// dans une transaction ; audit `vat_return.created` ; `201`, le décompte et
/// ses `notices`, `Location`.
async fn creer_concordance(
    state: &AppState,
    current_user: &CurrentUser,
    acces: &ContexteAcces,
    year: i32,
    arrondi: Option<bool>,
) -> Result<Response, AppError> {
    let mut tx = begin(state).await?;
    let (v, _, notices) =
        creer_concordance_in_tx(&mut tx, acces, &*state.horloge, year, arrondi).await?;
    let i = v.instantane()?;
    let mut details = details_de_creation(&mut tx, current_user.company_id, &v).await?;
    details["basis"] = basis_pour_audit(&i);
    details["notices"] = codes_des_notices(&notices);
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_return.created",
            "vat_return",
            v.id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    let detail = depots_tva::detail_de_l_enregistrement(acces, &state.lecture(), &v).await?;
    let location = HeaderValue::from_str(&format!("/api/v1/vat-returns/{}", v.id))
        .map_err(|e| AppError::Internal(format!("en-tête Location : {e}")))?;
    let mut reponse = (StatusCode::CREATED, Json(avec_notices(detail, &notices)?)).into_response();
    reponse.headers_mut().insert(header::LOCATION, location);
    Ok(reponse)
}

/// `GET /api/v1/vat-returns/annual-reconciliation?year=` (Story 84-5, AC-10) :
/// la comparaison de l'année (dernière version déposée de chaque période contre
/// le grand livre de l'année), tous rôles, clés `read` comprises ; `year`
/// obligatoire (`400`) ; lecture sans trace.
pub async fn get_annual_reconciliation(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(paires): Query<Vec<(String, String)>>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Story 87-4 (C-4-9) : le jugement de `year`, une seule fois.
    let year = annee_unique(&paires)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        lecture_de_la_concordance(&acces, &state.lecture(), year).await?,
    ))
}

/// Ce que le dépôt rend de sa transaction.
struct Depose {
    stale_acknowledged: bool,
    books_locked_through: Option<NaiveDate>,
    /// L'enregistrement déposé, lu dans la transaction (revue P1, L8).
    deposee: VatReturnRecord,
    /// Les notices d'état d'un rectificatif déposé (84-4a AC-14) ; vide pour
    /// un initial.
    notices: Vec<Notice>,
}

/// La transaction du dépôt (AC-9), rejouée sur interblocage (cycle réel avec les
/// écrivains du journal, doc-comment du module).
async fn deposer(
    state: &AppState,
    user: &CurrentUser,
    acces: &ContexteAcces,
    id: i64,
    body: &FileVatReturnBody,
) -> Result<Depose, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    // Étape 2 : les rangs 1 à 5, **première instruction** (aucune lecture
    // ordinaire avant : la vue du recalcul s'ouvre après les verrous).
    let v = vat_returns::lock_for_filing_in_tx(&mut tx, company_id, id, body.version)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    // Story 84-7 (AC-10) : un rectificatif dont la version remplacée a été
    // regelée par la concordance se refuse ici, avant le recalcul (C-7-3).
    if let Some(refus) = refus_du_brouillon_orphelin_in_tx(&mut tx, company_id, &v).await? {
        return Err(refus);
    }
    // Étape 3 : une autre version déposée de la période (défense).
    controler_periode_libre_in_tx(&mut tx, acces, &v).await?;
    let i = v.instantane()?;
    // Étape 4 : période finie (défense).
    controler_periode_finie(&i, state.horloge.aujourd_hui())?;
    // Étape 5 : recalcul et comparaison, `match` exhaustif sur le genre.
    let kind = v.kind()?;
    let mut calcul = None;
    let ecarts: Ecarts = match kind {
        VatReturnKind::Initial | VatReturnKind::Correction => {
            ecarts_du_brouillon_in_tx(&mut tx, acces, &*state.horloge, &v, &i).await?
        }
        // Story 84-5 (AC-12) : l'accusé d'irréversibilité, après les refus de
        // statut et de version (`lock_for_filing_in_tx`), avant le recalcul ;
        // puis le recalcul de la concordance sur la transaction.
        VatReturnKind::Annual => {
            if body.acknowledge_irreversible != Some(true) {
                return Err(AppError::VatAnnualIrreversible {
                    year: i32::from(v.year),
                });
            }
            let (e, c) =
                ecarts_de_la_concordance_in_tx(&mut tx, acces, &*state.horloge, &v, &i).await?;
            calcul = c;
            e
        }
    };
    let perime = !ecarts.est_vide();
    // C-0-20 : un réglage de l'année changé ou disparu refuse le dépôt, accusé ou
    // non ; seul un grand livre changé se dépose avec l'accusé.
    if perime && (!ecarts.acknowledgeable() || body.acknowledge_stale != Some(true)) {
        return Err(AppError::VatReturnStale(Box::new(ecarts)));
    }
    // Étape 5 bis (Story 86-9) : les lignes que Kesh ne compte pas, sans geste qui
    // les fasse compter, se confirment ; lues à l'instantané, qui les garde.
    let non_comptees = i.lignes_a_confirmer();
    if !non_comptees.is_empty() && body.acknowledge_lines_not_counted != Some(true) {
        return Err(AppError::VatReturnLinesNotCounted {
            lines: non_comptees.into_iter().cloned().collect(),
        });
    }
    // Étape 6 : le XML de l'instantané et son empreinte.
    let produit = xml_de_l_instantane(Some(id), kind, &i, &traduire_par_l_installation)?;
    let xml_sha256 = crate::exports::metadata::sha256_hex(produit.xml.as_bytes());
    // Étape 7 : le dépôt, à l'instant de l'horloge lu après les verrous (C-0-18).
    let filed_at = state.horloge.maintenant().naive_utc();
    let deposee = vat_returns::mark_filed_in_tx(
        &mut tx,
        company_id,
        id,
        user.user_id,
        filed_at,
        Some(&xml_sha256),
    )
    .await
    .map_err(|e| match e {
        DbError::VatReturnRefused(RefusDecompte::NonCorrigeable {
            status,
            kind,
            revision,
        }) => AppError::VatReturnNotCorrectable {
            reason: "not_reopened",
            status: status.map(|s| s.as_str()),
            kind: kind.map(|k| k.as_str()),
            revision,
            annual: None,
        },
        autre => erreur_du_depot(autre, id),
    })?;
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;
    let mut details = details_communs(&deposee);
    details["period_start"] = serde_json::json!(deposee.period_start.to_string());
    details["period_end"] = serde_json::json!(deposee.period_end.to_string());
    details["xml_sha256"] = serde_json::json!(xml_sha256);
    details["computed_amount_due"] = serde_json::json!(montant_calcule(&i).to_string());
    details["xml_payable_tax"] = serde_json::json!(produit.payable_tax.to_string());
    details["stale_acknowledged"] = serde_json::json!(perime);
    details["stale"] = if perime {
        ecarts.pour_audit()
    } else {
        serde_json::Value::Null
    };
    // Story 86-9 : la confirmation et ce qu'elle couvre, seulement s'il y en a.
    tracer_les_lignes_non_comptees(&mut details, non_comptees);
    // 84-4a (AC-14) : un rectificatif ajoute `supersedes_id`, ses notices
    // d'état et les six totaux du delta (snake_case).
    let mut notices = Vec::new();
    if let (VatReturnKind::Correction, Some(sid)) = (kind, deposee.supersedes_id) {
        notices = notices_d_etat(&mut tx, acces, &*state.horloge, &deposee).await?;
        let remplacee = vat_returns::list_by_year_on(&mut tx, company_id, i32::from(deposee.year))
            .await?
            .into_iter()
            .find(|r| r.id == sid);
        details["supersedes_id"] = serde_json::json!(sid);
        details["notices"] = codes_des_notices(&notices);
        details["delta_totals"] = match delta_du_depot(&deposee, remplacee.as_ref())? {
            Some(d) => delta_totals_pour_audit(&d.delta),
            None => serde_json::Value::Null,
        };
    }
    // Story 84-5 (AC-12.5, C-0-16, C-0-17) : une concordance regèle, dans la
    // même transaction, les versions de l'année encore rouvertes ; l'audit les
    // liste, la réponse porte les notices de la concordance.
    if kind == VatReturnKind::Annual {
        let regelees =
            vat_returns::mark_reopened_refiled_in_tx(&mut tx, company_id, i32::from(v.year), id)
                .await
                .map_err(|e| erreur_du_depot(e, id))?;
        // Story 84-7 (AC-8, AC-9) : les brouillons rectificatifs des versions
        // regelées, devenus sans objet — signalés, jamais supprimés (C-7-4).
        let orphelins =
            brouillons_orphelins_in_tx(&mut tx, company_id, i32::from(v.year), &regelees).await?;
        notices = notices_du_depot_in_tx(
            &mut tx,
            acces,
            calcul.as_ref(),
            &i,
            &regelees,
            &orphelins,
            state.horloge.aujourd_hui(),
        )
        .await?;
        details["orphaned_correction_drafts"] = serde_json::json!(
            orphelins
                .iter()
                .map(|o| serde_json::json!({
                    "return_id": o.id,
                    "period": o.period,
                    "supersedes_id": o.supersedes_id,
                }))
                .collect::<Vec<_>>()
        );
        details["irreversible_acknowledged"] = serde_json::json!(true);
        details["basis"] = basis_pour_audit(&i);
        details["notices"] = codes_des_notices(&notices);
        details["basis_changed"] = serde_json::json!(ecarts.basis_changed.unwrap_or(false));
        details["refiled_return_ids"] = serde_json::json!(
            regelees
                .iter()
                .map(|r| serde_json::json!({
                    "return_id": r.id,
                    "period": r.period,
                    "revision": r.revision,
                    "reopened_at": r.reopened_at,
                    "reopen_reason": r.reopen_reason,
                }))
                .collect::<Vec<_>>()
        );
    }
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.filed",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Depose {
        stale_acknowledged: perime,
        books_locked_through,
        deposee,
        notices,
    })
}

/// Le verrou de période proposé, jamais posé (AC-11) : la fin de la période si
/// la borne actuelle est nulle ou antérieure **et** si cette fin précède le
/// jour de Zurich (condition de `lock_books`, `BOOKS_LOCK_BOUND_NOT_PAST`).
pub(crate) fn verrou_propose(
    actuel: Option<NaiveDate>,
    fin: NaiveDate,
    aujourd_hui: NaiveDate,
) -> Option<NaiveDate> {
    (actuel.is_none_or(|b| b < fin) && fin < aujourd_hui).then_some(fin)
}

/// `POST /api/v1/vat-returns/{id}/file` (AC-9) : « J'ai déposé ce décompte ».
pub async fn file_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    FileVatReturnExtractor(body): FileVatReturnExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    // L'identifiant inconnu se juge avant la transaction, sur le pool.
    if vat_returns::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .is_none()
    {
        return Err(AppError::VatReturnNotFound { vat_return_id: id });
    }
    let depose = retry_app_on_deadlock("vat_returns::file", || {
        deposer(&state, &current_user, &acces, id, &body)
    })
    .await?;
    let propose = verrou_propose(
        depose.books_locked_through,
        depose.deposee.period_end,
        state.horloge.aujourd_hui(),
    );
    let detail =
        depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &depose.deposee).await?;
    Ok(Json(serde_json::json!({
        "vatReturn": detail,
        "staleAcknowledged": depose.stale_acknowledged,
        "booksLock": {
            "current": depose.books_locked_through,
            "proposedThrough": propose,
            "canAdvance": propose.is_some(),
        },
        "notices": depose.notices,
    })))
}

/// `DELETE /api/v1/vat-returns/{id}` (AC-13) : un brouillon seulement,
/// physiquement ; `204`.
pub async fn delete_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    DeleteVatReturnExtractor(body): DeleteVatReturnExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    // Rangs 1, 2 et 4 (84-1, par `lock_for_update_in_tx`) ; le brouillon rendu,
    // lu sous verrou, sert à l'audit (revue P1, L6).
    let v = vat_returns::delete_draft_in_tx(&mut tx, company_id, id, body.version)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    let mut details = details_communs(&v);
    details["computed_amount_due"] =
        serde_json::json!(montant_calcule(&v.instantane()?).to_string());
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_return.draft_deleted",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .body(Body::empty())
        .map_err(|e| AppError::Internal(format!("response build: {e}")))
}

// ---------------------------------------------------------------------------
// Story 84-4a — la réouverture et le rectificatif
// ---------------------------------------------------------------------------

/// Ce que rend la transaction d'un geste de 84-4a.
struct Geste {
    /// L'enregistrement écrit, lu dans la transaction : la réponse en est bâtie
    /// (`detail_de_l_enregistrement`, patron de 84-3a, revue P1 L8).
    enregistrement: VatReturnRecord,
    notices: Vec<Notice>,
}

/// La transaction de la réouverture (AC-4), rejouée sur interblocage : verrous
/// (rangs 1, 2, 4) d'abord, puis l'état, la version, l'instant lu **après** les
/// verrous (C-4a-16), les notices, l'écriture et l'audit.
async fn rouvrir(
    state: &AppState,
    user: &CurrentUser,
    acces: &ContexteAcces,
    id: i64,
    version: i32,
    motif: &str,
) -> Result<Geste, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let v = vat_returns::lock_for_update_in_tx(&mut tx, company_id, id)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    // Les versions de la période, verrouillées ci-dessus (rang 4) : le refus
    // `superseded` nomme la dernière version déposée.
    let versions: Vec<VatReturnRecord> =
        vat_returns::list_by_year_on(&mut tx, company_id, i32::from(v.year))
            .await?
            .into_iter()
            .filter(|w| w.period == v.period)
            .collect();
    if let Some(refus) = refus_de_reouverture(&v, &versions)? {
        return Err(refus);
    }
    if v.version != version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let concordance = concordance_deposee_in_tx(&mut tx, company_id, i32::from(v.year)).await?;
    let reopened_at = instant_de_reouverture(
        state.horloge.maintenant().naive_utc(),
        concordance.and_then(|c| c.filed_at),
    );
    let notices = notices_de_reouverture(&mut tx, acces, &*state.horloge, &v).await?;
    let rouverte = vat_returns::mark_reopened_in_tx(
        &mut tx,
        company_id,
        id,
        version,
        user.user_id,
        reopened_at,
        motif,
    )
    .await
    .map_err(|e| match e {
        // Défense (jugé ci-dessus sous les mêmes verrous) : le corps de l'AC-3.
        DbError::VatReturnRefused(RefusDecompte::NonRouvrable { .. }) => {
            match refus_de_reouverture(&v, &versions) {
                Ok(Some(refus)) => refus,
                Ok(None) => AppError::VatReturnNotReopenable {
                    reason: "already_reopened",
                    year: v.year,
                    period: v.period,
                    revision: v.revision,
                    derniere_revision: None,
                },
                Err(e) => e,
            }
        }
        autre => erreur_du_depot(autre, id),
    })?;
    let mut details = details_communs(&rouverte);
    details["motif"] = serde_json::json!(motif);
    details["notices"] = codes_des_notices(&notices);
    details["replaced_reopened_at"] = serde_json::json!(v.reopened_at);
    details["replaced_reopen_reason"] = serde_json::json!(v.reopen_reason);
    // Story 84-5 (AC-15.1) : ce que la concordance déposée a déclaré pour la
    // période, tel que la notice le porte (snake_case à l'audit).
    if let Some(n) = notices
        .iter()
        .find(|n| n.code == depots_tva::NOTICE_ANNUAL_RECONCILIATION_FILED)
    {
        details["declared_delta"] = n.params["declaredDelta"].clone();
    }
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.reopened",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Geste {
        enregistrement: rouverte,
        notices,
    })
}

/// `POST /api/v1/vat-returns/{id}/reopen` (84-4a AC-1 à AC-6) : Administrateur
/// seul (`admin_routes`), fermée aux clés d'API ; `404` avant le motif.
pub async fn reopen_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    ReopenVatReturnExtractor(body): ReopenVatReturnExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    ensure_not_pat(&current_user)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    if vat_returns::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .is_none()
    {
        return Err(AppError::VatReturnNotFound { vat_return_id: id });
    }
    let motif = motif_de_reouverture(&body.motif)?;
    let geste = retry_app_on_deadlock("vat_returns::reopen", || {
        rouvrir(&state, &current_user, &acces, id, body.version, &motif)
    })
    .await?;
    let detail =
        depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &geste.enregistrement)
            .await?;
    Ok(Json(avec_notices(detail, &geste.notices)?))
}

/// La transaction de la création d'un rectificatif (AC-8), rejouée sur
/// interblocage : verrous (rangs 1, 2, 4), version **rouverte** (seul émetteur
/// du corps `not_reopened`), verrou optimiste, puis `creer_brouillon_in_tx` de
/// 84-3a (ses refus, dans son ordre), à l'arrondi de la version rouverte.
async fn corriger(
    state: &AppState,
    user: &CurrentUser,
    acces: &ContexteAcces,
    id: i64,
    version: i32,
) -> Result<Geste, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let v = vat_returns::lock_for_update_in_tx(&mut tx, company_id, id)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    let status = v.status()?;
    if status != kesh_core::accounting::vat_returns::VatReturnStatus::Reopened {
        return Err(AppError::VatReturnNotCorrectable {
            reason: "not_reopened",
            status: Some(status.as_str()),
            kind: Some(v.kind()?.as_str()),
            revision: Some(v.revision),
            annual: None,
        });
    }
    if v.version != version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let period = u32::try_from(v.period)
        .map_err(|_| AppError::Internal(format!("vat_returns {id} : période {}", v.period)))?;
    let arrondi = v.instantane()?.round_payable_to_5ct;
    let brouillon = creer_brouillon_in_tx(
        &mut tx,
        acces,
        &*state.horloge,
        i32::from(v.year),
        period,
        VatReturnKind::Correction,
        Some(id),
        Some(arrondi),
    )
    .await?;
    let notices = notices_d_etat(&mut tx, acces, &*state.horloge, &brouillon).await?;
    let mut details = details_de_creation(&mut tx, company_id, &brouillon).await?;
    details["supersedes_id"] = serde_json::json!(id);
    details["notices"] = codes_des_notices(&notices);
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.created",
            "vat_return",
            brouillon.id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Geste {
        enregistrement: brouillon,
        notices,
    })
}

/// `POST /api/v1/vat-returns/{id}/corrections` (84-4a AC-8) : le brouillon
/// rectificatif d'une version rouverte ; `201`, le décompte (avec `delta`) et
/// ses `notices`, `Location`.
pub async fn create_vat_return_correction(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    CreateCorrectionExtractor(body): CreateCorrectionExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    if vat_returns::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .is_none()
    {
        return Err(AppError::VatReturnNotFound { vat_return_id: id });
    }
    let geste = retry_app_on_deadlock("vat_returns::create_correction", || {
        corriger(&state, &current_user, &acces, id, body.version)
    })
    .await?;
    let detail =
        depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &geste.enregistrement)
            .await?;
    let location =
        HeaderValue::from_str(&format!("/api/v1/vat-returns/{}", geste.enregistrement.id))
            .map_err(|e| AppError::Internal(format!("en-tête Location : {e}")))?;
    let mut reponse = (
        StatusCode::CREATED,
        Json(avec_notices(detail, &geste.notices)?),
    )
        .into_response();
    reponse.headers_mut().insert(header::LOCATION, location);
    Ok(reponse)
}

// ---------------------------------------------------------------------------
// Story tva4b-1 — l'écriture de décompte (comptabiliser, annuler)
// ---------------------------------------------------------------------------

/// Paramètres de `GET /vat-returns/{id}/settlement` (AC-11) : prévisualiser un
/// choix de date ou de compte d'arrondi.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementQuery {
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date: Option<NaiveDate>,
    #[serde(default)]
    pub rounding_account_id: Option<i64>,
}

/// Corps de `POST /vat-returns/{id}/settlement` (AC-12).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettleVatReturnBody {
    pub version: i32,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date: Option<NaiveDate>,
    #[serde(default)]
    pub rounding_account_id: Option<i64>,
    /// L'empreinte de la proposition vue (facultative, C-1-9).
    #[serde(default)]
    pub fingerprint: Option<String>,
}

impl_validation_extractor!(
    SettleVatReturnExtractor,
    SettleVatReturnBody,
    "version, date? (AAAA-MM-JJ), roundingAccountId?, fingerprint?"
);

/// Corps de `DELETE /vat-returns/{id}/settlement` (AC-13), sans motif (C-1-11).
#[derive(Debug, Deserialize)]
pub struct CancelSettlementBody {
    pub version: i32,
}

impl_validation_extractor!(CancelSettlementExtractor, CancelSettlementBody, "version");

/// `GET /api/v1/vat-returns/{id}/settlement` (AC-11) : la proposition, ou
/// l'écriture passée ; tous rôles, clés d'API comprises ; aucune trace.
pub async fn get_vat_return_settlement(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    query: Result<Query<SettlementQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<decompte_ecriture::VueComptabilisation>, AppError> {
    // Le refus de forme d'abord, avant toute lecture (C-1-17).
    let q = crate::routes::vat::requete(query)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let choix = Choix {
        date: q.date,
        rounding_account_id: q.rounding_account_id,
    };
    Ok(Json(
        decompte_ecriture::vue_du_decompte(&acces, &state.lecture(), id, choix).await?,
    ))
}

/// Ce que rend la transaction de la comptabilisation.
struct Comptabilisation {
    v: VatReturnRecord,
    entry: (i64, i64, NaiveDate),
    warnings: Vec<decompte_ecriture::Constat>,
}

/// La transaction de la comptabilisation (AC-12, AC-14) : verrous d'abord,
/// puis les refus dans l'ordre, la proposition recalculée **avec la date
/// d'avant les verrous**, l'écriture, `settlement_entry_id`, l'audit.
async fn comptabiliser(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    body: &SettleVatReturnBody,
    date_avant: Option<NaiveDate>,
) -> Result<Comptabilisation, AppError> {
    use decompte_ecriture::{DateRefusee, RefusComptabilisation as R, controle_de_date};
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let (v, versions) = vat_returns::lock_for_settlement_in_tx(&mut tx, company_id, id, date_avant)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    if v.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    if let Some(entry_id) = v.settlement_entry_id {
        return Err(R::AlreadySettled { entry_id }.into());
    }
    decompte_ecriture::controler_l_etat(&v)?;
    let choix = Choix {
        date: body.date,
        rounding_account_id: body.rounding_account_id,
    };
    let calcul = decompte_ecriture::proposition_in(
        &mut tx,
        company_id,
        &v,
        &versions,
        choix,
        vat_returns::Lecture::Verrouillante,
    )
    .await?;
    // Les empêchements de compte, dans leur ordre (AC-12).
    if let Some(e) = calcul.empechements.iter().find(|e| {
        matches!(
            e,
            R::AccountMissing | R::RoundingAccountInvalid { .. } | R::RoundingAccountMissing
        )
    }) {
        return Err(e.clone().into());
    }
    let date_refusee =
        controle_de_date(body.date, date_avant, calcul.date_proposee.map(|p| p.date));
    if date_refusee == Some(DateRefusee::Indisponible) {
        return Err(R::DateUnavailable.into());
    }
    if calcul.empechements.contains(&R::NothingToPost) {
        return Err(R::NothingToPost.into());
    }
    let empreinte_changee = body
        .fingerprint
        .as_deref()
        .is_some_and(|f| f != calcul.vue.fingerprint);
    if date_refusee == Some(DateRefusee::Changee) || empreinte_changee {
        let proposal = serde_json::to_value(&calcul.vue)
            .map_err(|e| AppError::Internal(format!("proposition : {e}")))?;
        return Err(R::ProposalChanged {
            proposal: Box::new(proposal),
        }
        .into());
    }
    let (Some(date), Some(s)) = (calcul.vue.date, calcul.compte_de_decompte) else {
        return Err(AppError::Internal(
            "proposition sans date ou sans compte de décompte".into(),
        ));
    };

    // L'écriture (journal OD, sans code TVA, sans projet, en CHF) : les refus
    // de la création restent ceux du socle (gels, exercice, verrou).
    let fy =
        kesh_db::repositories::fiscal_years::find_covering_date_in_tx(&mut tx, company_id, date)
            .await?
            .ok_or_else(|| AppError::NoFiscalYear {
                date: date.to_string(),
            })?;
    let lines = kesh_core::accounting::vat_settlement::lignes_d_ecriture(
        &calcul.table,
        calcul.compte_d_arrondi,
        s,
    )
    .into_iter()
    .map(|l| kesh_db::entities::NewJournalEntryLine {
        account_id: l.account_id,
        debit: l.debit,
        credit: l.credit,
        project_id: None,
        foreign: None,
        vat: None,
    })
    .collect();
    let cree = kesh_db::repositories::journal_entries::create_in_tx(
        &mut tx,
        fy.id,
        kesh_db::entities::audit_log::Acteur::from(user),
        kesh_db::entities::NewJournalEntry {
            company_id,
            entry_date: date,
            journal: kesh_db::entities::journal_entry::Journal::OD,
            description: calcul.vue.label.clone(),
            project_id: None,
            lines,
        },
        false,
    )
    .await?;
    let entry_id = cree.entry.id;
    let marque = vat_returns::mark_settled_in_tx(&mut tx, company_id, id, entry_id)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;

    let codes: Vec<&str> = calcul.vue.warnings.iter().map(|w| w.code).collect();
    let mut details = details_communs(&marque);
    details["entry_id"] = serde_json::json!(entry_id);
    details["entry_number"] = serde_json::json!(cree.entry.entry_number);
    details["entry_date"] = serde_json::json!(date.to_string());
    details["default_date"] = serde_json::json!(calcul.vue.default_date.map(|d| d.to_string()));
    details["date_moved"] = serde_json::json!(calcul.vue.date_moved.as_ref().map(|m| m.reason));
    details["basis"] = serde_json::json!(calcul.vue.basis);
    details["previous_entry_ids"] = serde_json::json!(
        calcul
            .precedentes
            .iter()
            .map(|p| p.entry_id)
            .collect::<Vec<_>>()
    );
    details["settlement_amount"] = serde_json::json!(kesh_core::types::format_two_decimals(
        calcul.vue.settlement_amount
    ));
    details["rounding_amount"] =
        serde_json::json!(kesh_core::types::format_two_decimals(calcul.arrondi));
    // Revue de code P1 (L4) : le compte d'arrondi n'est tracé que s'il y a un
    // arrondi — sans écart, le compte proposé par défaut n'a servi à rien.
    details["rounding_account_id"] = serde_json::json!(
        calcul
            .compte_d_arrondi
            .filter(|_| !calcul.arrondi.is_zero())
    );
    details["warnings"] = serde_json::json!(codes);
    details["fingerprint_checked"] = serde_json::json!(body.fingerprint.is_some());
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.settled",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Comptabilisation {
        v: marque,
        entry: (entry_id, cree.entry.entry_number, date),
        warnings: calcul.vue.warnings,
    })
}

/// `POST /api/v1/vat-returns/{id}/settlement` (AC-12) : comptabilise le
/// décompte déposé ; Comptable et Administrateur, clés `read-write` du même
/// rang. Enveloppé dans `retry_app_on_deadlock` (`vat_returns::settle`).
pub async fn settle_vat_return(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    SettleVatReturnExtractor(body): SettleVatReturnExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = current_user.company_id;
    // L'identifiant inconnu se juge avant la transaction, sur le pool ; la date
    // de l'écriture aussi (AC-14 : aucune lecture consistante avant les verrous).
    let v0 = vat_returns::find_by_id(&state.pool, company_id, id)
        .await?
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })?;
    let date_avant = match body.date {
        Some(d) => Some(d),
        None => {
            decompte_ecriture::date_avant_les_verrous(
                &state.lecture(),
                company_id,
                &v0,
                Choix {
                    date: None,
                    rounding_account_id: body.rounding_account_id,
                },
            )
            .await?
        }
    };
    let fait = retry_app_on_deadlock("vat_returns::settle", || {
        comptabiliser(&state, &current_user, id, &body, date_avant)
    })
    .await?;
    let detail = depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &fait.v).await?;
    let (eid, number, date) = fait.entry;
    Ok(Json(serde_json::json!({
        "vatReturn": detail,
        "entry": { "id": eid, "number": number, "date": date },
        "warnings": fait.warnings,
    })))
}

/// Ce que rend la transaction de l'annulation.
struct Annulation {
    v: VatReturnRecord,
    reversal: (i64, i64, NaiveDate),
}

/// La transaction de l'annulation (AC-13, AC-14).
async fn decomptabiliser(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    version: i32,
    lu: (Option<i64>, Option<NaiveDate>),
) -> Result<Annulation, AppError> {
    use decompte_ecriture::RefusComptabilisation as R;
    let company_id = user.company_id;
    let (entree_lue, date_lue) = lu;
    let mut tx = begin(state).await?;
    let (v, versions) = vat_returns::lock_for_settlement_in_tx(&mut tx, company_id, id, date_lue)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    // La date lue avant les verrous vaut encore : même version, même écriture.
    if v.version != version || v.settlement_entry_id != entree_lue {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let Some(entry_id) = v.settlement_entry_id else {
        return Err(R::NotSettled.into());
    };
    if let Some(refus) = decompte_ecriture::blocage_d_annulation(&v, &versions) {
        return Err(refus.into());
    }
    let inverse = kesh_db::repositories::journal_entries::reverse_owned_in_tx(
        &mut tx,
        company_id,
        entry_id,
        kesh_db::entities::audit_log::Acteur::from(user),
        kesh_db::repositories::journal_entries::ReversalAuthority::VatReturn { vat_return_id: id },
        kesh_db::repositories::journal_entries::CancellationDating::OriginDate,
    )
    .await?;
    use chrono::SubsecRound;
    let maintenant = state.horloge.maintenant().naive_utc().trunc_subsecs(3);
    vat_returns::insert_settlement_cancellation_in_tx(
        &mut tx,
        &vat_returns::NewSettlementCancellation {
            company_id,
            vat_return_id: id,
            journal_entry_id: entry_id,
            reversal_entry_id: inverse.entry.id,
            cancelled_at: maintenant,
            cancelled_by: user.user_id,
        },
    )
    .await?;
    let decomptabilise = vat_returns::clear_settlement_in_tx(&mut tx, company_id, id, entry_id)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    let mut details = details_communs(&decomptabilise);
    details["entry_id"] = serde_json::json!(entry_id);
    details["reversal_entry_id"] = serde_json::json!(inverse.entry.id);
    details["reversal_date"] = serde_json::json!(inverse.entry.entry_date.to_string());
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.settlement_cancelled",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Annulation {
        v: decomptabilise,
        reversal: (
            inverse.entry.id,
            inverse.entry.entry_number,
            inverse.entry.entry_date,
        ),
    })
}

/// `DELETE /api/v1/vat-returns/{id}/settlement` (AC-13) : annule la
/// comptabilisation par contre-passation datée de l'écriture ; mêmes rôles que
/// le `POST`. Enveloppé dans `retry_app_on_deadlock`
/// (`vat_returns::cancel_settlement`).
pub async fn cancel_vat_return_settlement(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    CancelSettlementExtractor(body): CancelSettlementExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    let company_id = current_user.company_id;
    let v0 = vat_returns::find_by_id(&state.pool, company_id, id)
        .await?
        .ok_or(AppError::VatReturnNotFound { vat_return_id: id })?;
    let date_lue =
        decompte_ecriture::date_de_l_ecriture_avant_les_verrous(&state.lecture(), company_id, &v0)
            .await?;
    let fait = retry_app_on_deadlock("vat_returns::cancel_settlement", || {
        decomptabiliser(
            &state,
            &current_user,
            id,
            body.version,
            (v0.settlement_entry_id, date_lue),
        )
    })
    .await?;
    let detail = depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &fait.v).await?;
    let (rid, number, date) = fait.reversal;
    Ok(Json(serde_json::json!({
        "vatReturn": detail,
        "reversalEntry": { "id": rid, "number": number, "date": date },
    })))
}

// ---------------------------------------------------------------------------
// Story tva4b-3 — la référence RF et le montant à payer
// ---------------------------------------------------------------------------

/// Corps de `PUT /vat-returns/{id}/payment` (AC-4) : `amountDue` en chaîne
/// décimale signée (positif dû, négatif remboursé) ; `rfReference` facultative
/// (`null`, vide ou blanche : aucune, C-3-11).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetPaymentBody {
    pub version: i32,
    #[serde(default)]
    pub rf_reference: Option<String>,
    pub amount_due: String,
}

impl_validation_extractor!(SetPaymentExtractor, SetPaymentBody, "version, amountDue");

/// Ce que rend la transaction de la confirmation.
struct PaiementPose {
    v: VatReturnRecord,
    notices: Vec<Notice>,
}

/// La transaction de la confirmation (AC-5 (4) à AC-10), rejouée sur
/// interblocage : verrous (rangs 1, 2 et 4) d'abord, puis, sur la ligne
/// verrouillée, brouillon, paiement rapproché, version ; la version remplacée
/// (déjà verrouillée, même période) pour la comparaison ; l'écriture et son
/// audit — sauf aux valeurs identiques (aucune écriture, aucune trace, C-3-5).
async fn poser_paiement(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    version: i32,
    rf: Option<&kesh_core::types::CreditorReference>,
    montant: rust_decimal::Decimal,
) -> Result<PaiementPose, AppError> {
    use kesh_core::accounting::vat_payment::{montant_en_texte, notices_du_montant};
    use kesh_core::accounting::vat_returns::VatReturnStatus;
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let v = vat_returns::lock_for_update_in_tx(&mut tx, company_id, id)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    if v.status()? == VatReturnStatus::Draft {
        return Err(AppError::VatReturnNotFiled {
            vat_return_id: id,
            status: VatReturnStatus::Draft.as_str(),
            route: crate::errors::RouteNonDepose::Paiement,
        });
    }
    if let Some(p) = v.payment_entry_id {
        return Err(AppError::VatReturnPaid {
            payment_entry_id: p,
        });
    }
    if v.version != version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    // La version remplacée, de la même période, déjà verrouillée (rang 4) : lue
    // sur la connexion de la transaction (patron de `rouvrir`).
    let remplacee = match v.supersedes_id {
        Some(sid) => vat_returns::list_by_year_on(&mut tx, company_id, i32::from(v.year))
            .await?
            .into_iter()
            .find(|w| w.id == sid),
        None => None,
    };
    // Story 87-5a (AC-10) : le total des acomptes payés de l'année, lu après les
    // verrous et **sans verrou** (règle (i) du rang 4 bis : ce geste tient des
    // versions `vat_returns`, il ne verrouille aucun acompte).
    let acomptes_payes = kesh_db::repositories::vat_instalments::paid_total_by_year_on(
        &mut tx,
        company_id,
        i32::from(v.year),
    )
    .await?;
    let comparaison = paiement_tva::comparaison_de(&v, remplacee.as_ref(), acomptes_payes)?;
    let rf_texte = rf.map(|r| r.as_str());
    let avis = notices_du_montant(montant, rf_texte, &comparaison);
    let notices = paiement_tva::notices(&avis);
    if v.rf_reference.as_deref() == rf_texte && v.amount_due == Some(montant) {
        // Valeurs identiques : rien n'est écrit ni tracé (C-3-5).
        return Ok(PaiementPose { v, notices });
    }
    let pose = vat_returns::set_payment_in_tx(&mut tx, company_id, id, version, rf_texte, montant)
        .await
        .map_err(|e| erreur_du_depot(e, id))?;
    let texte = |m: Option<rust_decimal::Decimal>| m.map(montant_en_texte);
    let mut details = details_communs(&pose);
    details["previous"] = serde_json::json!({
        "rf_reference": v.rf_reference,
        "amount_due": texte(v.amount_due),
    });
    details["new"] = serde_json::json!({
        "rf_reference": rf_texte,
        "amount_due": montant_en_texte(montant),
    });
    details["computed_amount_due"] =
        serde_json::json!(montant_en_texte(comparaison.computed_amount_due));
    details["comparison_basis"] = serde_json::json!(comparaison.basis.as_str());
    details["period_total"] = serde_json::json!(texte(comparaison.period_total));
    // Story 87-5a (AC-10) : les acomptes payés déduits, quand ils le sont.
    if let Some(payes) = comparaison.instalments_paid {
        details["instalments_paid"] = serde_json::json!(montant_en_texte(payes));
    }
    details["notices"] = codes_des_notices(&notices);
    auditer(
        &mut tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_return.payment_set",
            "vat_return",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(PaiementPose { v: pose, notices })
}

/// `PUT /api/v1/vat-returns/{id}/payment` (AC-4 à AC-12) : la référence RF et
/// le montant confirmés d'un décompte déposé ; Comptable et Administrateur, clé
/// `read-write` du même rang. Refus dans l'ordre : rôle, `404` (lecture sans
/// verrou), corps, puis sous verrou brouillon, payé, version. Enveloppé dans
/// `retry_app_on_deadlock` (`vat_returns::set_payment`). Rend le détail et
/// ses `notices` (calculées sur les valeurs écrites). Aucune écriture au
/// journal, aucun gel touché (C-3-9).
pub async fn set_vat_return_payment(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    SetPaymentExtractor(body): SetPaymentExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_DEPOSER)?;
    if vat_returns::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .is_none()
    {
        return Err(AppError::VatReturnNotFound { vat_return_id: id });
    }
    let montant = paiement_tva::montant_du_corps(&body.amount_due)?;
    let rf = paiement_tva::reference_du_corps(body.rf_reference.as_deref())?;
    let fait = retry_app_on_deadlock("vat_returns::set_payment", || {
        poser_paiement(
            &state,
            &current_user,
            id,
            body.version,
            rf.as_ref(),
            montant,
        )
    })
    .await?;
    let detail = depots_tva::detail_de_l_enregistrement(&acces, &state.lecture(), &fait.v).await?;
    Ok(Json(avec_notices(detail, &fait.notices)?))
}

/// `GET /api/v1/vat-returns/{id}/payment/proposal` (AC-13 à AC-17) : la
/// proposition lue du PDF du portail ; Comptable et Administrateur, clés
/// `read` comprises ; aucune écriture, aucune trace.
pub async fn get_vat_return_payment_proposal(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<paiement_tva::PropositionDuPaiement>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        paiement_tva::proposition_du_paiement(
            &acces,
            &state.lecture(),
            id,
            std::path::PathBuf::from(&state.config.documents_dir),
            std::sync::Arc::new(paiement_tva::lire_par_pdfium),
        )
        .await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    #[test]
    fn le_verrou_propose() {
        let fin = d(2025, 3, 31);
        let jour = d(2025, 4, 10);
        assert_eq!(verrou_propose(None, fin, jour), Some(fin));
        assert_eq!(verrou_propose(Some(d(2024, 12, 31)), fin, jour), Some(fin));
        assert_eq!(verrou_propose(Some(fin), fin, jour), None, "déjà à la fin");
        assert_eq!(verrou_propose(Some(d(2025, 6, 30)), fin, jour), None);
        assert_eq!(verrou_propose(None, fin, fin), None, "fin non passée");
    }

    #[test]
    fn le_genre_et_la_periode_du_corps() {
        assert_eq!(genre_de_la_creation(None).unwrap(), VatReturnKind::Initial);
        assert_eq!(
            genre_de_la_creation(Some("initial")).unwrap(),
            VatReturnKind::Initial
        );
        // Story 84-5 : `annual` se crée par cette route.
        assert_eq!(
            genre_de_la_creation(Some("annual")).unwrap(),
            VatReturnKind::Annual
        );
        for k in ["correction", "x"] {
            let e = genre_de_la_creation(Some(k)).unwrap_err();
            assert!(
                matches!(&e, AppError::Validation(m) if m.starts_with("kind")),
                "{k}"
            );
        }
        use VatReturnKind::{Annual, Initial};
        assert!(periode_du_corps(1, Initial).is_ok() && periode_du_corps(12, Initial).is_ok());
        assert_eq!(periode_du_corps(0, Annual).unwrap(), 0);
        for (p, k) in [(0, Initial), (13, Initial), (1, Annual), (4, Annual)] {
            assert!(
                matches!(periode_du_corps(p, k), Err(AppError::Validation(m)) if m.starts_with("period")),
                "{p} {k:?}"
            );
        }
    }
}
