//! Routes `/api/v1/vat-settings` — les réglages TVA d'une société (Story
//! tva1-3, Epic TVA-1).
//!
//! - `GET /vat-settings` et `GET /vat-settings/status` (tout rôle, clés d'API
//!   comprises) : inscriptions, années, règles ; statut à une date.
//! - `POST /registrations`, `PUT` et `DELETE /registrations/{id}`,
//!   `PUT` et `DELETE /years/{year}` (Administrateur, montées dans
//!   `admin_routes`, fermées aux clés d'API).
//!
//! Toute mutation suit le même **ordre des contrôles** (AC-6, C-3-25), en
//! simulation (`?dryRun=true`) comme en mutation réelle : les refus de
//! validation (`400 VALIDATION_ERROR`, sans base), l'onboarding, puis sous le
//! verrou de société `404`, `409 OPTIMISTIC_LOCK_CONFLICT`, les refus de droit
//! de `kesh-core` (`VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`,
//! `VAT_FLAT_RATE_NOT_ALLOWED`, `VAT_PERIODICITY_INCOMPATIBLE`), et, pour la
//! seule mutation réelle, le motif exigé (`VAT_SETTINGS_REASON_REQUIRED`). Les
//! contrôles lisent l'état **sous le verrou** ; l'audit s'écrit dans la même
//! transaction. Une simulation ne s'écrit ni ne s'audite : sa transaction est
//! abandonnée.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{
    Avertissement, ContexteAnnee, ContexteInscription, Inscription, OperationAnnee,
    OperationInscription, ReglageAnnee, StatutTva, VatConsideration, VatPeriodicity,
    annees_touchees, controler_annee, controler_inscription, couverture, exige_un_motif,
    periodicites_admises, valider_champs_annee, valider_champs_inscription,
};
use kesh_core::types::CheNumber;
use serde::{Deserialize, Serialize};
use sqlx::{MySql, Transaction};

use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{VatRegistration, VatRegistrationFields, VatYear};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{audit_log, bank_accounts, vat_settings};

use crate::AppState;
use crate::dates_recues::{borner, borner_opt};
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::routes::vat::{assert_onboarding_complete, requete};

use super::tx::{begin, commit};

/// Longueur maximale d'un motif (AC-11).
const REASON_MAX_LEN: usize = 500;

// ---------------------------------------------------------------------------
// Représentations
// ---------------------------------------------------------------------------

/// Une inscription — jamais `companyId`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationResponse {
    pub id: i64,
    pub registered_from: NaiveDate,
    pub registered_to: Option<NaiveDate>,
    /// Forme normalisée (`CHE109322551`) ; le suffixe se met à l'affichage.
    pub vat_number: String,
    /// `CHE-109.322.551`.
    pub vat_number_formatted: String,
    pub version: i32,
}

impl From<&VatRegistration> for RegistrationResponse {
    fn from(r: &VatRegistration) -> Self {
        Self {
            id: r.id,
            registered_from: r.registered_from,
            registered_to: r.registered_to,
            vat_number: r.vat_number.clone(),
            vat_number_formatted: CheNumber::new(&r.vat_number)
                .map(|n| n.formatted())
                .unwrap_or_else(|_| r.vat_number.clone()),
            version: r.version,
        }
    }
}

/// Le réglage d'une année, sans sa couverture.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YearSettingResponse {
    pub year: i32,
    pub method: &'static str,
    pub periodicity: &'static str,
    pub consideration: &'static str,
    pub received_authorized_on: Option<NaiveDate>,
    pub afc_reference: Option<String>,
    pub prices_include_vat: bool,
    #[serde(rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
}

impl From<&ReglageAnnee> for YearSettingResponse {
    fn from(r: &ReglageAnnee) -> Self {
        Self {
            year: r.year,
            method: r.method.as_str(),
            periodicity: r.periodicity.as_str(),
            consideration: r.consideration.as_str(),
            received_authorized_on: r.received_authorized_on,
            afc_reference: r.afc_reference.clone(),
            prices_include_vat: r.prices_include_vat,
            round_payable_to_5ct: r.round_payable_to_5ct,
        }
    }
}

/// Une année réglée, avec sa version et sa couverture par les inscriptions.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YearResponse {
    #[serde(flatten)]
    pub setting: YearSettingResponse,
    pub version: i32,
    /// `full`, `partial` ou `none` (AC-5).
    pub registration: &'static str,
}

/// Les règles que l'écran lit plutôt que de les recopier (C-3-15).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RulesResponse {
    pub periodicities_by_method: BTreeMap<&'static str, Vec<&'static str>>,
    pub flat_rate_allowed: bool,
}

/// `GET /vat-settings`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatSettingsResponse {
    pub registrations: Vec<RegistrationResponse>,
    pub years: Vec<YearResponse>,
    pub rules: RulesResponse,
    /// Story 87-1a (AC-11, C-1a-11) — le compte différé que retiendrait la
    /// validation d'une pièce d'une année en contre-prestations reçues, par rôle,
    /// quel que soit le réglage des années (l'écran décide quand l'afficher).
    pub deferred_accounts: DeferredAccountsResponse,
}

/// Story 87-1a (AC-11) — les comptes différés, un champ par rôle.
#[derive(Debug, Serialize)]
pub struct DeferredAccountsResponse {
    /// Rôle `VatPayableDeferred`.
    pub payable: DeferredAccountResponse,
    /// Rôle `VatRecoverableDeferred`.
    pub recoverable: DeferredAccountResponse,
}

/// Le résultat du choix du compte différé d'un rôle (registre C-0-3), par la
/// règle de la validation (`choisir_compte_differe`) : `ok` (un seul compte),
/// `missing` (aucun), `ambiguous` (plusieurs, tous nommés, triés).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeferredAccountResponse {
    pub status: &'static str,
    pub account_ids: Vec<i64>,
}

impl DeferredAccountResponse {
    /// Le choix, sur les candidats lus par la même requête que la validation.
    fn choisir(role: kesh_core::chart_of_accounts::AccountRole, candidats: &[i64]) -> Self {
        use kesh_core::accounting::vat_received::{RefusCompteDiffere, choisir_compte_differe};
        match choisir_compte_differe(role, candidats) {
            Ok(id) => Self {
                status: "ok",
                account_ids: vec![id],
            },
            Err(RefusCompteDiffere::Manquant { .. }) => Self {
                status: "missing",
                account_ids: Vec::new(),
            },
            Err(RefusCompteDiffere::Ambigu { comptes, .. }) => Self {
                status: "ambiguous",
                account_ids: comptes,
            },
        }
    }
}

/// Lit les candidats des deux rôles différés de la société (sans verrou) et
/// rend leur choix (AC-11).
async fn comptes_differes(
    pool: &sqlx::MySqlPool,
    company_id: i64,
) -> Result<DeferredAccountsResponse, AppError> {
    use kesh_core::chart_of_accounts::AccountRole;
    use kesh_db::repositories::vat_received::deferred_account_candidates;
    let mut conn = pool
        .acquire()
        .await
        .map_err(kesh_db::errors::map_db_error)?;
    let payable =
        deferred_account_candidates(&mut conn, company_id, AccountRole::VatPayableDeferred).await?;
    let recoverable =
        deferred_account_candidates(&mut conn, company_id, AccountRole::VatRecoverableDeferred)
            .await?;
    Ok(DeferredAccountsResponse {
        payable: DeferredAccountResponse::choisir(AccountRole::VatPayableDeferred, &payable),
        recoverable: DeferredAccountResponse::choisir(
            AccountRole::VatRecoverableDeferred,
            &recoverable,
        ),
    })
}

/// `GET /vat-settings/status`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusResponse {
    pub date: NaiveDate,
    /// `true` si la date est assujettie.
    pub subject: bool,
    /// `not_registered` ou `year_not_set` si elle ne l'est pas.
    pub reason: Option<&'static str>,
    pub registration: Option<StatusRegistration>,
    pub setting: Option<YearSettingResponse>,
}

/// L'inscription d'un statut assujetti.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusRegistration {
    pub id: Option<i64>,
    pub registered_from: NaiveDate,
    pub registered_to: Option<NaiveDate>,
}

/// Un avertissement `{ code, nature, params }`.
fn avertissement_json(a: &Avertissement) -> serde_json::Value {
    let mut params = serde_json::Map::new();
    if let Some(y) = a.year {
        params.insert("year".into(), y.into());
    }
    if !a.years.is_empty() {
        params.insert("years".into(), serde_json::json!(a.years));
    }
    serde_json::json!({
        "code": a.code.as_str(),
        "nature": a.nature.as_str(),
        "params": params,
    })
}

fn avertissements_json(v: &[Avertissement]) -> serde_json::Value {
    serde_json::Value::Array(v.iter().map(avertissement_json).collect())
}

// ---------------------------------------------------------------------------
// Corps et paramètres
// ---------------------------------------------------------------------------

/// `?dryRun=` de toute mutation, lu en chaîne (AC-11).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationQuery {
    #[serde(default)]
    pub dry_run: Option<String>,
}

impl MutationQuery {
    fn dry_run(&self) -> Result<bool, AppError> {
        match self.dry_run.as_deref() {
            None | Some("false") => Ok(false),
            Some("true") => Ok(true),
            Some(autre) => Err(champ(
                "dryRun",
                format!("« {autre} » n'est pas un booléen (true ou false)"),
            )),
        }
    }
}

/// `?date=` de `GET /status`, lu en chaîne et analysé à la main (AC-12).
#[derive(Debug, Deserialize)]
pub struct StatusQuery {
    #[serde(default)]
    pub date: Option<String>,
}

/// Les champs d'une inscription.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationFieldsBody {
    pub registered_from: NaiveDate,
    #[serde(default)]
    pub registered_to: Option<NaiveDate>,
    pub vat_number: String,
}

/// Corps de `POST /vat-settings/registrations`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRegistrationBody {
    #[serde(flatten)]
    pub fields: RegistrationFieldsBody,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Corps de `PUT /vat-settings/registrations/{id}`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRegistrationBody {
    #[serde(flatten)]
    pub fields: RegistrationFieldsBody,
    pub version: i32,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Corps d'un `DELETE` (inscription ou année).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteBody {
    pub version: i32,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Corps de `PUT /vat-settings/years/{year}`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VatYearBody {
    /// Méthode, reçue en chaîne (refus qui nomme le champ).
    pub method: String,
    pub periodicity: String,
    pub consideration: String,
    #[serde(default)]
    pub received_authorized_on: Option<NaiveDate>,
    #[serde(default)]
    pub afc_reference: Option<String>,
    #[serde(default)]
    pub prices_include_vat: bool,
    #[serde(default, rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
    /// Omise pour créer l'année, exigée pour la remplacer.
    #[serde(default)]
    pub version: Option<i32>,
    #[serde(default)]
    pub reason: Option<String>,
}

impl_validation_extractor!(
    CreateRegistrationExtractor,
    CreateRegistrationBody,
    "`registeredFrom` (date), `registeredTo` (date), `vatNumber`, `reason`"
);
impl_validation_extractor!(
    UpdateRegistrationExtractor,
    UpdateRegistrationBody,
    "`registeredFrom` (date), `registeredTo` (date), `vatNumber`, `version` i32, `reason`"
);
impl_validation_extractor!(DeleteExtractor, DeleteBody, "`version` i32, `reason`");
impl_validation_extractor!(
    VatYearExtractor,
    VatYearBody,
    "`method`, `periodicity`, `consideration` (chaînes), `receivedAuthorizedOn` (date), \
     `afcReference`, `pricesIncludeVat`, `roundPayableTo5ct`, `version` i32, `reason`"
);

/// Refus `400` qui nomme le champ.
fn champ(nom: &str, message: impl std::fmt::Display) -> AppError {
    AppError::Validation(format!("{nom} : {message}"))
}

/// Le motif, rogné ; blanc = absent ; plus de 500 caractères → refus.
fn motif(reason: Option<&str>) -> Result<Option<String>, AppError> {
    match reason.map(str::trim) {
        None | Some("") => Ok(None),
        Some(r) if r.chars().count() > REASON_MAX_LEN => Err(champ(
            "reason",
            format!("le motif ne peut dépasser {REASON_MAX_LEN} caractères"),
        )),
        Some(r) => Ok(Some(r.to_string())),
    }
}

/// L'année d'un chemin : déplacée dans `services::parametres` (Story 87-4,
/// C-4-25), réexportée ici pour ses appelants.
pub(crate) use crate::services::parametres::annee_du_chemin;

/// Analyse et contrôle de forme d'une inscription, sans base. Les routes du
/// réglage suisse n'écrivent qu'une inscription `CH` (Story 81-1c, AC-5) : le
/// numéro se contrôle donc par `CheNumber`.
fn analyser_inscription(f: &RegistrationFieldsBody) -> Result<VatRegistrationFields, AppError> {
    borner(f.registered_from, "registeredFrom")?;
    borner_opt(f.registered_to, "registeredTo")?;
    let numero = valider_champs_inscription(
        kesh_core::accounting::juridiction::Juridiction::CH,
        f.registered_from,
        f.registered_to,
        &f.vat_number,
    )
    .map_err(|e| champ(e.champ, e.message))?;
    Ok(VatRegistrationFields {
        registered_from: f.registered_from,
        registered_to: f.registered_to,
        vat_number: numero,
    })
}

/// Analyse et contrôle de forme d'une année, sans base.
fn analyser_annee(year: i32, b: &VatYearBody) -> Result<ReglageAnnee, AppError> {
    let method = VatMethod::from_str(&b.method).map_err(|e| champ("method", e))?;
    let periodicity =
        VatPeriodicity::from_str(&b.periodicity).map_err(|e| champ("periodicity", e))?;
    let consideration =
        VatConsideration::from_str(&b.consideration).map_err(|e| champ("consideration", e))?;
    borner_opt(b.received_authorized_on, "receivedAuthorizedOn")?;
    // La référence rognée, contrôlée et rendue par `kesh-core` (un seul rognage).
    let afc_reference = valider_champs_annee(
        consideration,
        b.received_authorized_on,
        b.afc_reference.as_deref(),
    )
    .map_err(|e| champ(e.champ, e.message))?;
    Ok(ReglageAnnee {
        year,
        method,
        periodicity,
        consideration,
        received_authorized_on: b.received_authorized_on,
        afc_reference,
        prices_include_vat: b.prices_include_vat,
        round_payable_to_5ct: b.round_payable_to_5ct,
    })
}

// ---------------------------------------------------------------------------
// État de la société
// ---------------------------------------------------------------------------

/// L'état de la société, lu sous le verrou.
struct Etat {
    inscriptions: Vec<Inscription>,
    annees: Vec<ReglageAnnee>,
    est_association: bool,
}

fn reglages(years: &[VatYear]) -> Result<Vec<ReglageAnnee>, AppError> {
    years
        .iter()
        .map(|y| {
            y.reglage().ok_or_else(|| {
                AppError::Internal(format!("vat_years {} : énumération inconnue", y.id))
            })
        })
        .collect()
}

/// La société est-elle une association (`org_type = 'Association'`) ? Seule
/// une association peut décompter au taux forfaitaire (conception § 1.4) ; lu
/// aussi par la proposition des codes d'activité (Story 86-1b, AC-1, C-1-13).
pub(crate) async fn est_association(
    executor: impl sqlx::Executor<'_, Database = MySql>,
    company_id: i64,
) -> Result<bool, AppError> {
    let org: Option<String> = sqlx::query_scalar("SELECT org_type FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)?;
    Ok(org.as_deref() == Some("Association"))
}

async fn lire_etat(tx: &mut Transaction<'_, MySql>, company_id: i64) -> Result<Etat, AppError> {
    let (registrations, years) = vat_settings::load_for_company_on(tx, company_id).await?;
    Ok(Etat {
        inscriptions: registrations
            .iter()
            .map(VatRegistration::inscription)
            .collect(),
        annees: reglages(&years)?,
        est_association: est_association(&mut **tx, company_id).await?,
    })
}

/// Ce que décide l'issue des contrôles : la simulation rend ses
/// avertissements ; la mutation réelle exige le motif d'une exception.
fn decider(
    warnings: &[Avertissement],
    dry_run: bool,
    reason: &Option<String>,
) -> Result<Option<serde_json::Value>, AppError> {
    let json = avertissements_json(warnings);
    if dry_run {
        return Ok(Some(serde_json::json!({ "warnings": json })));
    }
    if exige_un_motif(warnings) && reason.is_none() {
        return Err(AppError::VatSettingsReasonRequired { warnings: json });
    }
    Ok(None)
}

/// Détails d'une entrée d'audit `vat_settings.changed`.
fn details(
    operation: &str,
    before: Option<serde_json::Value>,
    after: Option<serde_json::Value>,
    warnings: &[Avertissement],
    reason: &Option<String>,
) -> serde_json::Value {
    serde_json::json!({
        "operation": operation,
        "before": before,
        "after": after,
        "warnings": avertissements_json(warnings),
        "reason": reason,
    })
}

/// Audit d'une mutation d'inscription (littéraux à la position d'argument :
/// site direct pour `audit_label_registry`).
async fn auditer_inscription(
    tx: &mut Transaction<'_, MySql>,
    user: &CurrentUser,
    id: i64,
    details: serde_json::Value,
) -> Result<(), AppError> {
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_settings.changed",
            "vat_registration",
            id,
            Some(details),
        ),
    )
    .await?;
    Ok(())
}

/// Audit d'une mutation d'année (littéraux à la position d'argument).
async fn auditer_annee(
    tx: &mut Transaction<'_, MySql>,
    user: &CurrentUser,
    id: i64,
    details: serde_json::Value,
) -> Result<(), AppError> {
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user.user_id,
            user.api_key_id,
            "vat_settings.changed",
            "vat_year",
            id,
            Some(details),
        ),
    )
    .await?;
    Ok(())
}

fn instantane_inscription(r: &VatRegistration) -> serde_json::Value {
    serde_json::json!({
        "registered_from": r.registered_from,
        "registered_to": r.registered_to,
        "vat_number": r.vat_number,
        "version": r.version,
    })
}

fn instantane_annee(y: &VatYear) -> serde_json::Value {
    serde_json::json!({
        "year": y.year,
        "method": y.method,
        "periodicity": y.periodicity,
        "consideration": y.consideration,
        "received_authorized_on": y.received_authorized_on,
        "afc_reference": y.afc_reference,
        "prices_include_vat": y.prices_include_vat,
        "round_payable_to_5ct": y.round_payable_to_5ct,
        "version": y.version,
    })
}

/// Les années déposées parmi celles qu'une mutation d'inscription touche.
async fn annees_deposees(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    touchees: &[i32],
) -> Result<BTreeSet<i32>, AppError> {
    let mut out = BTreeSet::new();
    for &y in touchees {
        if vat_settings::year_has_filed_period_on(tx, company_id, y).await? {
            out.insert(y);
        }
    }
    Ok(out)
}

fn mutation_json<T: Serialize>(
    ligne: T,
    warnings: &[Avertissement],
) -> Result<serde_json::Value, AppError> {
    let mut v = serde_json::to_value(ligne)
        .map_err(|e| AppError::Internal(format!("sérialisation : {e}")))?;
    v["warnings"] = avertissements_json(warnings);
    Ok(v)
}

fn annee_response(y: &VatYear, inscriptions: &[Inscription]) -> Result<YearResponse, AppError> {
    let r = y
        .reglage()
        .ok_or_else(|| AppError::Internal(format!("vat_years {} : énumération inconnue", y.id)))?;
    Ok(YearResponse {
        setting: YearSettingResponse::from(&r),
        version: y.version,
        registration: couverture(inscriptions, r.year).as_str(),
    })
}

// ---------------------------------------------------------------------------
// Lectures
// ---------------------------------------------------------------------------

/// `GET /api/v1/vat-settings` — inscriptions, années et règles.
pub async fn get_vat_settings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<VatSettingsResponse>, AppError> {
    let company_id = current_user.company_id;
    let (registrations, years) = vat_settings::load_for_company(&state.pool, company_id).await?;
    let inscriptions: Vec<Inscription> = registrations.iter().map(|r| r.inscription()).collect();
    let years = years
        .iter()
        .map(|y| annee_response(y, &inscriptions))
        .collect::<Result<Vec<_>, _>>()?;
    let periodicities_by_method = VatMethod::ALL
        .into_iter()
        .map(|m| {
            (
                m.as_str(),
                periodicites_admises(m).iter().map(|p| p.as_str()).collect(),
            )
        })
        .collect();
    Ok(Json(VatSettingsResponse {
        registrations: registrations
            .iter()
            .map(RegistrationResponse::from)
            .collect(),
        years,
        rules: RulesResponse {
            periodicities_by_method,
            flat_rate_allowed: est_association(&state.pool, company_id).await?,
        },
        deferred_accounts: comptes_differes(&state.pool, company_id).await?,
    }))
}

/// `GET /api/v1/vat-settings/status?date=AAAA-MM-JJ` — le statut à une date ;
/// sans `date`, le jour de Zurich.
pub async fn get_vat_status(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<StatusQuery>, QueryRejection>,
) -> Result<Json<StatusResponse>, AppError> {
    let query = requete(query)?;
    let date = match query.date.as_deref() {
        None | Some("") => state.horloge.aujourd_hui(),
        Some(s) => {
            let d = NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .map_err(|_| champ("date", format!("« {s} » n'est pas une date AAAA-MM-JJ")))?;
            borner(d, "date")?;
            d
        }
    };
    let statut = vat_settings::status_at(&state.pool, current_user.company_id, date).await?;
    Ok(Json(match statut {
        StatutTva::NonAssujetti { motif } => StatusResponse {
            date,
            subject: false,
            reason: Some(motif.as_str()),
            registration: None,
            setting: None,
        },
        StatutTva::Assujetti {
            inscription,
            reglage,
        } => StatusResponse {
            date,
            subject: true,
            reason: None,
            registration: Some(StatusRegistration {
                id: inscription.id,
                registered_from: inscription.du,
                registered_to: inscription.au,
            }),
            setting: Some(YearSettingResponse::from(&reglage)),
        },
    }))
}

// ---------------------------------------------------------------------------
// Inscriptions
// ---------------------------------------------------------------------------

/// `POST /api/v1/vat-settings/registrations` — crée une inscription. `201`.
pub async fn create_registration(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<MutationQuery>, QueryRejection>,
    CreateRegistrationExtractor(body): CreateRegistrationExtractor,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let dry_run = requete(query)?.dry_run()?;
    let fields = analyser_inscription(&body.fields)?;
    let reason = motif(body.reason.as_deref())?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let etat = lire_etat(&mut tx, company_id).await?;
    let proposee = Inscription {
        id: None,
        du: fields.registered_from,
        au: fields.registered_to,
    };
    let touchees = annees_touchees(None, Some(&proposee), &etat.annees);
    let deposees = annees_deposees(&mut tx, company_id, &touchees).await?;
    let warnings = controler_inscription(
        OperationInscription::Creation {
            proposee: &proposee,
        },
        ContexteInscription {
            inscriptions: &etat.inscriptions,
            annees: &etat.annees,
            aujourd_hui: state.horloge.aujourd_hui(),
            annees_deposees: &deposees,
        },
    )
    .map_err(AppError::VatSettingsRefused)?;
    if let Some(simulation) = decider(&warnings, dry_run, &reason)? {
        return Ok((StatusCode::OK, Json(simulation)));
    }
    let created = vat_settings::create_registration_in_tx(&mut tx, company_id, &fields).await?;
    auditer_inscription(
        &mut tx,
        &current_user,
        created.id,
        details(
            "created",
            None,
            Some(instantane_inscription(&created)),
            &warnings,
            &reason,
        ),
    )
    .await?;
    commit(tx).await?;
    Ok((
        StatusCode::CREATED,
        Json(mutation_json(
            RegistrationResponse::from(&created),
            &warnings,
        )?),
    ))
}

/// `PUT /api/v1/vat-settings/registrations/{id}` — remplace une inscription.
pub async fn update_registration(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    query: Result<Query<MutationQuery>, QueryRejection>,
    UpdateRegistrationExtractor(body): UpdateRegistrationExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let dry_run = requete(query)?.dry_run()?;
    let fields = analyser_inscription(&body.fields)?;
    let reason = motif(body.reason.as_deref())?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let before = vat_settings::find_registration_for_company(&mut tx, company_id, id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    if before.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let etat = lire_etat(&mut tx, company_id).await?;
    let avant = before.inscription();
    let proposee = Inscription {
        id: Some(id),
        du: fields.registered_from,
        au: fields.registered_to,
    };
    let touchees = annees_touchees(Some(&avant), Some(&proposee), &etat.annees);
    let deposees = annees_deposees(&mut tx, company_id, &touchees).await?;
    let warnings = controler_inscription(
        OperationInscription::Modification {
            avant: &avant,
            proposee: &proposee,
        },
        ContexteInscription {
            inscriptions: &etat.inscriptions,
            annees: &etat.annees,
            aujourd_hui: state.horloge.aujourd_hui(),
            annees_deposees: &deposees,
        },
    )
    .map_err(AppError::VatSettingsRefused)?;
    if let Some(simulation) = decider(&warnings, dry_run, &reason)? {
        return Ok(Json(simulation));
    }
    let updated =
        vat_settings::update_registration_in_tx(&mut tx, company_id, id, &fields, body.version)
            .await?;
    auditer_inscription(
        &mut tx,
        &current_user,
        id,
        details(
            "updated",
            Some(instantane_inscription(&before)),
            Some(instantane_inscription(&updated)),
            &warnings,
            &reason,
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Json(mutation_json(
        RegistrationResponse::from(&updated),
        &warnings,
    )?))
}

/// `DELETE /api/v1/vat-settings/registrations/{id}` — supprime une inscription.
pub async fn delete_registration(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    query: Result<Query<MutationQuery>, QueryRejection>,
    DeleteExtractor(body): DeleteExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let dry_run = requete(query)?.dry_run()?;
    let reason = motif(body.reason.as_deref())?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let before = vat_settings::find_registration_for_company(&mut tx, company_id, id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    if before.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let etat = lire_etat(&mut tx, company_id).await?;
    let avant = before.inscription();
    let touchees = annees_touchees(Some(&avant), None, &etat.annees);
    let deposees = annees_deposees(&mut tx, company_id, &touchees).await?;
    let warnings = controler_inscription(
        OperationInscription::Suppression { avant: &avant },
        ContexteInscription {
            inscriptions: &etat.inscriptions,
            annees: &etat.annees,
            aujourd_hui: state.horloge.aujourd_hui(),
            annees_deposees: &deposees,
        },
    )
    .map_err(AppError::VatSettingsRefused)?;
    if let Some(simulation) = decider(&warnings, dry_run, &reason)? {
        return Ok(Json(simulation));
    }
    vat_settings::delete_registration_in_tx(&mut tx, company_id, id, body.version).await?;
    auditer_inscription(
        &mut tx,
        &current_user,
        id,
        details(
            "deleted",
            Some(instantane_inscription(&before)),
            None,
            &warnings,
            &reason,
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Json(
        serde_json::json!({ "warnings": avertissements_json(&warnings) }),
    ))
}

// ---------------------------------------------------------------------------
// Années
// ---------------------------------------------------------------------------

/// `PUT /api/v1/vat-settings/years/{year}` — crée l'année si elle est absente
/// (`version` omise, `201`), la remplace sinon (`version` exigée, `200`).
pub async fn put_year(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(year): Path<String>,
    query: Result<Query<MutationQuery>, QueryRejection>,
    VatYearExtractor(body): VatYearExtractor,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let dry_run = requete(query)?.dry_run()?;
    let year = annee_du_chemin(&year)?;
    let proposee = analyser_annee(year, &body)?;
    let reason = motif(body.reason.as_deref())?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let before = vat_settings::find_year_for_company(&mut tx, company_id, year).await?;
    match (&before, body.version) {
        (Some(b), Some(v)) if b.version == v => {}
        (None, None) => {}
        _ => return Err(AppError::Database(DbError::OptimisticLockConflict)),
    }
    let etat = lire_etat(&mut tx, company_id).await?;
    let annee_deposee = vat_settings::year_has_filed_period_on(&mut tx, company_id, year).await?;
    let avant = before.as_ref().map(|b| b.reglage()).map(|r| {
        r.ok_or_else(|| AppError::Internal(format!("vat_years {year} : énumération inconnue")))
    });
    let avant = avant.transpose()?;
    let operation = match &avant {
        Some(a) => OperationAnnee::Modification {
            avant: a,
            proposee: &proposee,
        },
        None => OperationAnnee::Creation {
            proposee: &proposee,
        },
    };
    let warnings = controler_annee(
        operation,
        ContexteAnnee {
            annees: &etat.annees,
            inscriptions: &etat.inscriptions,
            est_association: etat.est_association,
            aujourd_hui: state.horloge.aujourd_hui(),
            annee_deposee,
        },
    )
    .map_err(AppError::VatSettingsRefused)?;
    if let Some(simulation) = decider(&warnings, dry_run, &reason)? {
        return Ok((StatusCode::OK, Json(simulation)));
    }
    let (status, row, operation) = match &before {
        Some(b) => (
            StatusCode::OK,
            vat_settings::update_year_in_tx(&mut tx, company_id, &proposee, b.version).await?,
            "updated",
        ),
        None => (
            StatusCode::CREATED,
            vat_settings::create_year_in_tx(&mut tx, company_id, &proposee).await?,
            "created",
        ),
    };
    auditer_annee(
        &mut tx,
        &current_user,
        row.id,
        details(
            operation,
            before.as_ref().map(instantane_annee),
            Some(instantane_annee(&row)),
            &warnings,
            &reason,
        ),
    )
    .await?;
    commit(tx).await?;
    let resp = annee_response(&row, &etat.inscriptions)?;
    Ok((status, Json(mutation_json(resp, &warnings)?)))
}

/// `DELETE /api/v1/vat-settings/years/{year}` — supprime le réglage d'une année
/// (elle redevient non assujettie). Année non réglée → `404`.
pub async fn delete_year(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(year): Path<String>,
    query: Result<Query<MutationQuery>, QueryRejection>,
    DeleteExtractor(body): DeleteExtractor,
) -> Result<Json<serde_json::Value>, AppError> {
    let dry_run = requete(query)?.dry_run()?;
    let year = annee_du_chemin(&year)?;
    let reason = motif(body.reason.as_deref())?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let before = vat_settings::find_year_for_company(&mut tx, company_id, year)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    if before.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let etat = lire_etat(&mut tx, company_id).await?;
    let annee_deposee = vat_settings::year_has_filed_period_on(&mut tx, company_id, year).await?;
    let avant = before
        .reglage()
        .ok_or_else(|| AppError::Internal(format!("vat_years {year} : énumération inconnue")))?;
    let warnings = controler_annee(
        OperationAnnee::Suppression { avant: &avant },
        ContexteAnnee {
            annees: &etat.annees,
            inscriptions: &etat.inscriptions,
            est_association: etat.est_association,
            aujourd_hui: state.horloge.aujourd_hui(),
            annee_deposee,
        },
    )
    .map_err(AppError::VatSettingsRefused)?;
    if let Some(simulation) = decider(&warnings, dry_run, &reason)? {
        return Ok(Json(simulation));
    }
    vat_settings::delete_year_in_tx(&mut tx, company_id, year, body.version).await?;
    auditer_annee(
        &mut tx,
        &current_user,
        before.id,
        details(
            "deleted",
            Some(instantane_annee(&before)),
            None,
            &warnings,
            &reason,
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Json(
        serde_json::json!({ "warnings": avertissements_json(&warnings) }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annee_du_chemin_bornee() {
        assert_eq!(annee_du_chemin("2026").unwrap(), 2026);
        for brut in ["999", "10000", "abc", "-2026", ""] {
            assert!(annee_du_chemin(brut).is_err(), "{brut}");
        }
    }

    #[test]
    fn motif_rogne_et_borne() {
        assert_eq!(motif(None).unwrap(), None);
        assert_eq!(motif(Some("  ")).unwrap(), None);
        assert_eq!(motif(Some(" AFC ")).unwrap(), Some("AFC".into()));
        assert!(motif(Some(&"x".repeat(501))).is_err());
        assert!(motif(Some(&"x".repeat(500))).is_ok());
    }
}
