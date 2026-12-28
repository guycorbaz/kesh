//! Story 86-1b (Epic 86, TDFN et taux forfaitaires) — les routes
//! `/api/v1/vat-activities` : les **activités** TVA d'une société, leur **taux
//! net** par année, la **proposition** des codes TVA d'activité et leur
//! **confirmation**.
//!
//! Partage des rôles (C-1-8) : les lectures (`GET`) sont ouvertes à tout rôle,
//! clés d'API `read` comprises (`authenticated_routes`) ; les mutations sont
//! **Administrateur seul**, fermées aux clés (`admin_routes`), sous le verrou de
//! société et avec leur entrée d'audit dans la transaction.
//!
//! Ordre des contrôles (AC-4) : forme du corps (`400`) → onboarding → verrou →
//! lecture de l'activité (`404 VAT_ACTIVITY_NOT_FOUND`) → version (`409`) →
//! règles (`400`) → doublon / emploi (`409`).
//!
//! « Un appariement propose, il ne crée jamais » : la proposition des codes
//! d'activité (`proposer_codes`) n'écrit rien ; seule la confirmation explicite
//! (`POST …/{id}/codes`) crée codes et équivalences, dans une transaction.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::str::FromStr;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_activities::{
    ActiviteExistante, AvertissementTauxNet, CATEGORIES_PROPOSEES, CodeExistant,
    ContexteProposition, PropositionDeCodes, VatNetRateRuleError, avertissements_taux_net,
    proposer_codes, valider_activite, valider_taux_net,
};
use kesh_core::accounting::vat_codes::{VatCodeKind, VatMethod};
use kesh_core::accounting::vat_returns::{
    avertissement_taux_net_apres_depot, decompte_depose_a_un_autre_taux, taux_net_change,
};
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{VatActivity, VatActivityFields, VatCode, VatNetRate, VatNetRateFields};
use kesh_db::errors::DbError;
use kesh_db::repositories::{
    audit_log, bank_accounts, vat_activities, vat_codes, vat_net_rates, vat_rates, vat_returns,
    vat_settings,
};
use kesh_i18n::Locale;
use kesh_vat::ActivityId;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{MySql, Transaction};

use super::tx::{begin, commit};
use super::vat_codes::{
    EquivalenceBody, VatCodeBody, VatCodeResponse, analyser_creation, creer_code_in_tx,
    equivalence_admise, lire_include_inactive, response_in_tx, snapshot,
};
use super::vat_settings::{annee_du_chemin, est_association};
use crate::AppState;
use crate::errors::{AppError, pourcent_deux_decimales};
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::routes::vat::{assert_onboarding_complete, requete};

/// Longueur maximale de la référence de l'AFC d'un taux net
/// (`vat_net_rates.afc_reference`, `VARCHAR(64)`).
const AFC_REFERENCE_MAX: usize = 64;

/// Nombre d'entrées admises par une confirmation de codes (une par catégorie
/// proposée, `CATEGORIES_PROPOSEES`).
const CONFIRMATION_MAX: usize = CATEGORIES_PROPOSEES.len();

/// Refus `400 VALIDATION_ERROR` qui nomme le champ.
fn champ(nom: &str, message: impl std::fmt::Display) -> AppError {
    AppError::Validation(format!("{nom} : {message}"))
}

// ---------------------------------------------------------------------------
// Formes JSON
// ---------------------------------------------------------------------------

/// Une activité, en réponse — jamais `companyId`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityResponse {
    pub id: i64,
    pub activity_number: String,
    pub label: String,
    pub active: bool,
    /// `true` si un code TVA porte l'activité.
    pub in_use: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl ActivityResponse {
    fn build(a: VatActivity, in_use: bool) -> Self {
        Self {
            id: a.id,
            activity_number: a.activity_number,
            label: a.label,
            active: a.active,
            in_use,
            version: a.version,
            created_at: a.created_at,
            updated_at: a.updated_at,
        }
    }
}

/// Un avertissement d'un taux net (jamais bloquant) : liste ouverte (86-5a2 y
/// ajoute `VAT_NET_RATE_CHANGED_AFTER_FILING`).
#[derive(Debug, Clone, Serialize)]
pub struct NetRateWarning {
    pub code: &'static str,
    pub params: serde_json::Value,
}

/// Un taux net, en réponse ; `rate` en chaîne décimale (`"7.80"`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetRateResponse {
    pub id: i64,
    pub activity_id: i64,
    pub year: i16,
    pub method: String,
    pub rate: String,
    pub own_rate: bool,
    pub granted_on: Option<NaiveDate>,
    pub afc_reference: Option<String>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl NetRateResponse {
    fn build(r: &VatNetRate) -> Self {
        Self {
            id: r.id,
            activity_id: r.activity_id,
            year: r.year,
            method: r.method.clone(),
            rate: pourcent_deux_decimales(&r.rate),
            own_rate: r.own_rate,
            granted_on: r.granted_on,
            afc_reference: r.afc_reference.clone(),
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

/// Un taux net et ses avertissements (`GET …/net-rates`).
#[derive(Debug, Serialize)]
pub struct NetRateWithWarnings {
    #[serde(flatten)]
    pub net_rate: NetRateResponse,
    pub warnings: Vec<NetRateWarning>,
}

/// Réponse de `PUT …/net-rates/{year}`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PutNetRateResponse {
    pub net_rate: NetRateResponse,
    pub warnings: Vec<NetRateWarning>,
}

/// Une équivalence d'un code proposé : `method → equivalentCodeId`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedEquivalence {
    pub method: &'static str,
    pub equivalent_code_id: i64,
}

/// Une équivalence à poser sur un code existant : `codeId` reçoit `method →
/// <code proposé>`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedReverseEquivalence {
    pub code_id: i64,
    pub method: &'static str,
}

/// Un code d'activité proposé (AC-6).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedCode {
    pub code: String,
    pub label: String,
    pub kind: &'static str,
    pub rate_category: String,
    pub methods: Vec<&'static str>,
    pub activity_id: i64,
    pub selected: bool,
    pub code_taken: bool,
    pub equivalences: Vec<ProposedEquivalence>,
    pub reverse_equivalences: Vec<ProposedReverseEquivalence>,
    pub equivalence_candidates: Vec<i64>,
    pub existing_equivalences: Vec<ProposedReverseEquivalence>,
}

/// La proposition des codes d'activité.
#[derive(Debug, Serialize)]
pub struct CodeProposal {
    pub codes: Vec<ProposedCode>,
}

impl CodeProposal {
    fn build(p: PropositionDeCodes) -> Self {
        let inverses = |v: Vec<(i64, VatMethod)>| {
            v.into_iter()
                .map(|(code_id, m)| ProposedReverseEquivalence {
                    code_id,
                    method: m.as_str(),
                })
                .collect()
        };
        Self {
            codes: p
                .codes
                .into_iter()
                .map(|c| ProposedCode {
                    code: c.code,
                    label: c.label,
                    kind: c.kind.as_str(),
                    rate_category: c.rate_category,
                    methods: c.methods.to_vec().into_iter().map(|m| m.as_str()).collect(),
                    activity_id: c.activity_id,
                    selected: c.selected,
                    code_taken: c.code_taken,
                    equivalences: c
                        .equivalences
                        .into_iter()
                        .map(|(m, id)| ProposedEquivalence {
                            method: m.as_str(),
                            equivalent_code_id: id,
                        })
                        .collect(),
                    reverse_equivalences: inverses(c.reverse_equivalences),
                    equivalence_candidates: c.equivalence_candidates,
                    existing_equivalences: inverses(c.existing_equivalences),
                })
                .collect(),
        }
    }
}

/// Réponse `201` de `POST /vat-activities`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateActivityResponse {
    pub activity: ActivityResponse,
    pub code_proposal: CodeProposal,
}

/// Réponse `201` de `POST …/{id}/codes` (C-1-14).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmCodesResponse {
    pub codes: Vec<VatCodeResponse>,
    pub updated_codes: Vec<VatCodeResponse>,
}

/// Corps de `POST /vat-activities`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateActivityBody {
    pub activity_number: String,
    pub label: String,
    /// `true` par défaut.
    #[serde(default)]
    pub active: Option<bool>,
}

/// Corps de `PUT /vat-activities/{id}`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateActivityBody {
    pub activity_number: String,
    pub label: String,
    pub active: bool,
    pub version: i32,
}

/// Corps des `DELETE` (activité, taux net).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionBody {
    pub version: i32,
}

/// Corps de `PUT …/net-rates/{year}`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PutNetRateBody {
    /// `net_tax_rate` ou `flat_rate`.
    pub method: String,
    /// Chaîne décimale en pour-cent (`"7.80"`).
    pub rate: String,
    /// `true` par défaut.
    #[serde(default)]
    pub own_rate: Option<bool>,
    /// `AAAA-MM-JJ` ou `null`.
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub granted_on: Option<NaiveDate>,
    /// 64 caractères au plus, ou `null` ; vide refusé.
    #[serde(default)]
    pub afc_reference: Option<String>,
    /// Omise à la création, exigée au remplacement.
    #[serde(default)]
    pub version: Option<i32>,
}

/// Une équivalence à ajouter à un code existant, reçue par la confirmation.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReverseEquivalenceBody {
    pub code_id: i64,
    /// Méthode, reçue en chaîne (refus qui nomme l'entrée).
    pub method: String,
}

/// Une entrée de la confirmation : un code d'activité confirmé, éventuellement
/// renommé.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmedCodeBody {
    pub code: String,
    pub label: String,
    #[serde(default)]
    pub rate_category: Option<String>,
    #[serde(default)]
    pub equivalences: Vec<EquivalenceBody>,
    #[serde(default)]
    pub reverse_equivalences: Vec<ReverseEquivalenceBody>,
}

/// Corps de `POST …/{id}/codes`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmCodesBody {
    pub codes: Vec<ConfirmedCodeBody>,
}

impl_validation_extractor!(
    CreateActivityExtractor,
    CreateActivityBody,
    "`activityNumber`, `label` (chaînes), `active` (booléen)"
);
impl_validation_extractor!(
    UpdateActivityExtractor,
    UpdateActivityBody,
    "`activityNumber`, `label` (chaînes), `active` (booléen), `version` i32"
);
impl_validation_extractor!(VersionExtractor, VersionBody, "`version` i32");
impl_validation_extractor!(
    PutNetRateExtractor,
    PutNetRateBody,
    "`method`, `rate` (chaînes), `ownRate` (booléen), `grantedOn` (AAAA-MM-JJ ou null), `afcReference` (chaîne ou null), `version` i32"
);
impl_validation_extractor!(
    ConfirmCodesExtractor,
    ConfirmCodesBody,
    "`codes` : tableau de `{ code, label, rateCategory, equivalences, reverseEquivalences }`"
);

/// Query params de `GET /vat-activities`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListActivitiesQuery {
    /// `true` : actives et inactives ; `false` ou absent : actives seules.
    #[serde(default)]
    pub include_inactive: Option<String>,
}

// ---------------------------------------------------------------------------
// Aides
// ---------------------------------------------------------------------------

/// L'activité de la société, ou `404 VAT_ACTIVITY_NOT_FOUND`.
async fn activite_ou_404<'e, E>(
    executor: E,
    company_id: i64,
    id: i64,
) -> Result<VatActivity, AppError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    vat_activities::find_by_id_for_company(executor, company_id, id)
        .await?
        .ok_or(AppError::VatActivityNotFound)
}

/// `NotFound` d'un dépôt d'activité → `404 VAT_ACTIVITY_NOT_FOUND`.
fn activite_introuvable(e: DbError) -> AppError {
    match e {
        DbError::NotFound => AppError::VatActivityNotFound,
        autre => AppError::Database(autre),
    }
}

/// L'activité est-elle employée (un code la porte, ou une ligne d'écriture
/// d'exportation depuis la Story 86-3b) ?
async fn employee(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<bool, AppError> {
    Ok(!vat_activities::references_of_in_tx(tx, company_id, id)
        .await?
        .is_empty())
}

/// Instantané d'une activité pour l'audit (`snake_case`).
fn snapshot_activite(a: &VatActivity) -> serde_json::Value {
    serde_json::json!({
        "activity_number": a.activity_number,
        "label": a.label,
        "active": a.active,
        "version": a.version,
    })
}

/// Instantané d'un taux net pour l'audit (`snake_case`).
fn snapshot_taux(r: &VatNetRate) -> serde_json::Value {
    serde_json::json!({
        "activity_id": r.activity_id,
        "year": r.year,
        "method": r.method,
        "rate": pourcent_deux_decimales(&r.rate),
        "own_rate": r.own_rate,
        "granted_on": r.granted_on,
        "afc_reference": r.afc_reference,
        "version": r.version,
    })
}

/// Les avertissements d'un taux de méthode `method` pour l'année `year` dont le
/// réglage porte `methode_de_l_annee` (C-1-10, jamais bloquants).
fn avertissements(
    year: i16,
    method: Option<VatMethod>,
    methode_de_l_annee: Option<VatMethod>,
) -> Vec<NetRateWarning> {
    let Some(method) = method else {
        return Vec::new();
    };
    avertissements_taux_net(method, methode_de_l_annee)
        .into_iter()
        .map(|a| avertissement_de(year, a))
        .collect()
}

/// L'avertissement de la réponse et de l'audit : `{ code, params }`, le code
/// tiré de [`AvertissementTauxNet::code`] (aucun second littéral).
fn avertissement_de(year: i16, a: AvertissementTauxNet) -> NetRateWarning {
    let params = match a {
        AvertissementTauxNet::MethodeDifferente {
            method,
            methode_de_l_annee,
        } => serde_json::json!({
            "year": year,
            "method": method.as_str(),
            "yearMethod": methode_de_l_annee.as_str(),
        }),
        AvertissementTauxNet::ChangeApresDepot {
            year,
            vat_return_id,
            period_start,
            period_end,
        } => serde_json::json!({
            "year": year,
            "vatReturnId": vat_return_id,
            "periodStart": period_start,
            "periodEnd": period_end,
        }),
    };
    NetRateWarning {
        code: a.code(),
        params,
    }
}

/// Story 86-5a2 (AC-9) — l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`
/// d'un taux net qui passe de `avant` à `apres` (`None` : absent) : lu dans les
/// instantanés **déposés** de l'année (lecture simple, sous la sentinelle de
/// société déjà prise, C-5a2-6), seulement si le taux change. Ne touche à
/// aucun décompte.
async fn avertissement_apres_depot(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    activity_id: i64,
    year: i16,
    avant: Option<&VatNetRate>,
    apres: Option<&VatNetRate>,
) -> Result<Option<NetRateWarning>, AppError> {
    fn cle(r: Option<&VatNetRate>) -> Option<(&str, Decimal)> {
        r.map(|r| (r.method.as_str(), r.rate))
    }
    let (avant, apres) = (cle(avant), cle(apres));
    if !taux_net_change(avant, apres) {
        return Ok(None);
    }
    let mut instantanes = Vec::new();
    for v in vat_returns::filed_snapshots_of_year_in_tx(tx, company_id, i32::from(year)).await? {
        instantanes.push((v.id, v.period_start, v.period_end, v.instantane()?));
    }
    // Story 86-9 (R-16a) : comparé au taux **déposé**, non à la valeur
    // précédente — revenir au taux déposé, ou le recréer, n'avertit pas.
    let compte = decompte_depose_a_un_autre_taux(&instantanes, activity_id, apres);
    Ok(
        avertissement_taux_net_apres_depot(avant, apres, compte, i32::from(year))
            .map(|a| avertissement_de(year, a)),
    )
}

/// Le refus d'un taux net : `TauxTechniqueDifferent` → `400
/// VAT_NET_RATE_TECHNICAL_MISMATCH` ; le reste → `400 VAT_NET_RATE_INVALID`.
fn refus_du_taux(e: VatNetRateRuleError, activity_number: &str, rate: Decimal) -> AppError {
    match e {
        VatNetRateRuleError::TauxTechniqueDifferent { attendu } => {
            AppError::VatNetRateTechnicalMismatch {
                activity_number: activity_number.to_string(),
                expected_rate: Decimal::new(i64::from(attendu), 2),
                rate,
            }
        }
        autre => AppError::VatNetRateInvalid {
            field: autre.champ(),
            reason: autre.raison(),
        },
    }
}

/// Le numéro d'une activité lue, sous sa forme `activityID` (contrôlée par la
/// base : une erreur ici est un état impossible).
fn numero_lu(a: &VatActivity) -> Result<ActivityId, AppError> {
    ActivityId::parse(&a.activity_number).map_err(|_| {
        AppError::Internal(format!(
            "vat_activities {} : numéro mal formé {:?}",
            a.id, a.activity_number
        ))
    })
}

/// Le libellé proposé d'un code d'activité, dans la langue comptable de la
/// société, sans les marques d'isolation que Fluent pose autour d'une variable
/// (le libellé est stocké à la confirmation ; C-1-12). Seule fabrique de ce
/// libellé.
fn libelle_propose(i18n: &kesh_i18n::I18nBundle, locale: &Locale, libelle: &str) -> String {
    let mut args = kesh_i18n::FluentArgs::new();
    args.set("label", libelle.to_string());
    i18n.format(locale, "vat-activity-proposed-code-label", Some(&args))
        .replace(['\u{2068}', '\u{2069}'], "")
}

/// La proposition des codes d'une activité (AC-6), lue dans la transaction :
/// catégories des taux `CH`, codes et équivalences de la société, statut
/// d'association. N'écrit rien.
async fn proposition_in_tx(
    state: &AppState,
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    locale: &Locale,
    activite: &VatActivity,
) -> Result<CodeProposal, AppError> {
    let categories = vat_rates::categories_in_tx(tx, company_id, Juridiction::CH).await?;
    let codes = vat_codes::list_by_company_in_tx(tx, company_id, true).await?;
    let eqs = vat_codes::list_equivalences_by_company_in_tx(tx, company_id).await?;
    let flat_rate_admis = est_association(&mut **tx, company_id).await?;
    let mut par_code: HashMap<i64, Vec<(VatMethod, i64)>> = HashMap::new();
    for e in &eqs {
        if let Some(m) = e.method() {
            par_code
                .entry(e.code_id)
                .or_default()
                .push((m, e.equivalent_code_id));
        }
    }
    let existants: Vec<CodeExistant> = codes
        .iter()
        .filter_map(|c| code_existant(c, &mut par_code))
        .collect();
    let libelle = |l: &str| libelle_propose(&state.i18n, locale, l);
    let p = proposer_codes(
        &ActiviteExistante {
            id: activite.id,
            numero: activite.activity_number.clone(),
            libelle: activite.label.clone(),
            active: activite.active,
        },
        &categories,
        &existants,
        &ContexteProposition {
            flat_rate_admis,
            libelle_du_code: &libelle,
        },
    );
    Ok(CodeProposal::build(p))
}

/// Un code lu, vu par la proposition (`None` : genre ou juridiction illisibles,
/// le code n'est candidat à rien).
fn code_existant(
    c: &VatCode,
    par_code: &mut HashMap<i64, Vec<(VatMethod, i64)>>,
) -> Option<CodeExistant> {
    Some(CodeExistant {
        id: c.id,
        code: c.code.clone(),
        kind: c.kind()?,
        form_box: c.form_box_u16(),
        rate_category: c.rate_category.clone(),
        juridiction: c.juridiction()?,
        activity_id: c.activity_id,
        methods: c.methods(),
        active: c.active,
        equivalences: par_code.remove(&c.id).unwrap_or_default(),
    })
}

/// La langue comptable de la société (celle du libellé proposé).
async fn langue_comptable(
    state: &AppState,
    current_user: &CurrentUser,
) -> Result<Locale, AppError> {
    let company = crate::helpers::get_company_for(current_user, &state.pool).await?;
    Ok(Locale::from(company.accounting_language.as_str()))
}

/// Analyse d'une activité reçue (`POST`, `PUT`) : champs rognés.
fn champs_activite(numero: &str, libelle: &str, active: bool) -> VatActivityFields {
    VatActivityFields {
        activity_number: numero.trim().to_string(),
        label: libelle.trim().to_string(),
        active,
    }
}

/// Les règles d'une activité (`valider_activite`) → `400 VAT_ACTIVITY_INVALID`.
fn regles_activite(f: &VatActivityFields) -> Result<(), AppError> {
    valider_activite(&f.activity_number, &f.label).map_err(|e| AppError::VatActivityInvalid {
        field: e.champ(),
        reason: e.raison(),
    })
}

/// La violation d'unicité du numéro (course que le contrôle préalable n'aurait
/// pas vue) → `409 VAT_ACTIVITY_DUPLICATE`.
fn doublon_numero(e: DbError, numero: &str) -> AppError {
    match e {
        DbError::UniqueConstraintViolation(_) => AppError::VatActivityDuplicate {
            activity_number: numero.to_string(),
        },
        autre => activite_introuvable(autre),
    }
}

/// La clé étrangère `RESTRICT` de `vat_codes.activity_id` ou, depuis la Story
/// 86-3b, de `journal_entry_lines.vat_activity_id` (1451) d'un `DELETE`
/// qu'un emploi posé pendant la suppression fait échouer → `409
/// VAT_ACTIVITY_IN_USE`. Toute autre erreur passe inchangée (patron de
/// `delete_fk_to_in_use` des codes TVA).
fn delete_fk_to_in_use(err: AppError, id: i64) -> AppError {
    match err {
        AppError::Database(DbError::ForeignKeyViolation(ref m))
            if m.contains("Cannot delete or update a parent row") =>
        {
            AppError::VatActivityInUse { id }
        }
        autre => autre,
    }
}

// ---------------------------------------------------------------------------
// Lectures
// ---------------------------------------------------------------------------

/// `GET /api/v1/vat-activities?includeInactive=` — les activités de la société,
/// triées par numéro (octet), chacune avec `inUse` (tout rôle).
pub async fn list_vat_activities(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<ListActivitiesQuery>, QueryRejection>,
) -> Result<Json<Vec<ActivityResponse>>, AppError> {
    let q = requete(query)?;
    let include_inactive = lire_include_inactive(q.include_inactive.as_deref())?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    let activites = vat_activities::list_by_company(&mut *tx, company_id, include_inactive).await?;
    let mut out = Vec::with_capacity(activites.len());
    for a in activites {
        let in_use = employee(&mut tx, company_id, a.id).await?;
        out.push(ActivityResponse::build(a, in_use));
    }
    commit(tx).await?;
    Ok(Json(out))
}

/// Story 86-3 (AC-11) — la requête de `GET /api/v1/vat-activities/shares` :
/// `year`, lu en chaîne puis par `annee_du_chemin` (le refus nomme `year`).
#[derive(Debug, Deserialize)]
pub struct SharesQuery {
    pub year: Option<String>,
}

/// `GET /api/v1/vat-activities/shares?year=AAAA` — les parts des activités sur
/// trois années civiles et les deux avertissements annuels de la TDFN (Story
/// 86-3, AC-11 ; tout rôle, clés d'API comprises ; lecture seule). Le calcul et
/// la lecture vivent au service `parts_activites` ; le handler ne garde que
/// l'année et la présentation.
pub async fn get_vat_activity_shares(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<SharesQuery>, QueryRejection>,
) -> Result<Json<crate::services::parts_activites::PartsDesActivites>, AppError> {
    let q = requete(query)?;
    let year = annee_du_chemin(q.year.as_deref().unwrap_or(""))?;
    let acces = crate::services::acces::ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        crate::services::parts_activites::parts_des_activites(&acces, &state.lecture(), year)
            .await?,
    ))
}

/// `GET /api/v1/vat-activities/{id}` — une activité (tout rôle).
pub async fn get_vat_activity(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<ActivityResponse>, AppError> {
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    let a = activite_ou_404(&mut *tx, company_id, id).await?;
    let in_use = employee(&mut tx, company_id, id).await?;
    commit(tx).await?;
    Ok(Json(ActivityResponse::build(a, in_use)))
}

/// `GET /api/v1/vat-activities/{id}/net-rates` — les taux nets d'une activité,
/// année décroissante, chacun avec ses avertissements (tout rôle). Les réglages
/// de toutes les années se lisent en une requête.
pub async fn list_net_rates(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<NetRateWithWarnings>>, AppError> {
    let company_id = current_user.company_id;
    activite_ou_404(&state.pool, company_id, id).await?;
    let taux = vat_net_rates::list_for_activity(&state.pool, company_id, id).await?;
    let (_, years) = vat_settings::load_for_company(&state.pool, company_id).await?;
    let methode_par_annee: BTreeMap<i16, Option<VatMethod>> = years
        .iter()
        .map(|y| (y.year, y.method.parse::<VatMethod>().ok()))
        .collect();
    Ok(Json(
        taux.iter()
            .map(|r| NetRateWithWarnings {
                net_rate: NetRateResponse::build(r),
                warnings: avertissements(
                    r.year,
                    r.method(),
                    methode_par_annee.get(&r.year).copied().flatten(),
                ),
            })
            .collect(),
    ))
}

/// `GET /api/v1/vat-activities/{id}/code-proposal` — la proposition des codes
/// d'activité (AC-6, tout rôle). N'écrit rien.
pub async fn get_code_proposal(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<CodeProposal>, AppError> {
    let company_id = current_user.company_id;
    let locale = langue_comptable(&state, &current_user).await?;
    let mut tx = begin(&state).await?;
    let a = activite_ou_404(&mut *tx, company_id, id).await?;
    let p = proposition_in_tx(&state, &mut tx, company_id, &locale, &a).await?;
    commit(tx).await?;
    Ok(Json(p))
}

// ---------------------------------------------------------------------------
// Mutations (Administrateur)
// ---------------------------------------------------------------------------

/// `POST /api/v1/vat-activities` — crée une activité (Administrateur). `201`,
/// l'activité et la proposition de ses codes (rien n'est créé d'autre).
pub async fn create_vat_activity(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    CreateActivityExtractor(body): CreateActivityExtractor,
) -> Result<(StatusCode, Json<CreateActivityResponse>), AppError> {
    let f = champs_activite(
        &body.activity_number,
        &body.label,
        body.active.unwrap_or(true),
    );
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let locale = langue_comptable(&state, &current_user).await?;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    regles_activite(&f)?;
    if vat_activities::number_exists_in_tx(&mut tx, company_id, &f.activity_number, None).await? {
        return Err(AppError::VatActivityDuplicate {
            activity_number: f.activity_number,
        });
    }
    let created = vat_activities::create_in_tx(&mut tx, company_id, &f)
        .await
        .map_err(|e| doublon_numero(e, &f.activity_number))?;
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            current_user.acteur(),
            "vat_activity.created",
            "vat_activity",
            created.id,
            Some(snapshot_activite(&created)),
        ),
    )
    .await?;
    let code_proposal = proposition_in_tx(&state, &mut tx, company_id, &locale, &created).await?;
    commit(tx).await?;
    Ok((
        StatusCode::CREATED,
        Json(CreateActivityResponse {
            activity: ActivityResponse::build(created, false),
            code_proposal,
        }),
    ))
}

/// `PUT /api/v1/vat-activities/{id}` — remplace une activité (Administrateur).
/// `active: false` est toujours admis (AC-5) ; le numéro d'une activité
/// employée ne change pas (`409 VAT_ACTIVITY_IN_USE`, Q-1-3) ; un numéro
/// technique dont un taux existant diffère de la norme est refusé (`400
/// VAT_NET_RATE_TECHNICAL_MISMATCH`).
pub async fn update_vat_activity(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    UpdateActivityExtractor(body): UpdateActivityExtractor,
) -> Result<Json<ActivityResponse>, AppError> {
    let f = champs_activite(&body.activity_number, &body.label, body.active);
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let before = activite_ou_404(&mut *tx, company_id, id).await?;
    if before.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    regles_activite(&f)?;
    let numero_change = f.activity_number.as_bytes() != before.activity_number.as_bytes();
    if numero_change {
        // Un numéro technique porte le taux de la norme : chaque taux existant
        // de l'activité doit l'avoir (règle de `valider_taux_net`).
        let nouveau =
            ActivityId::parse(&f.activity_number).map_err(|_| AppError::VatActivityInvalid {
                field: "activityNumber",
                reason: "invalid_format",
            })?;
        for r in vat_net_rates::list_for_activity(&mut *tx, company_id, id).await? {
            if let Err(e @ VatNetRateRuleError::TauxTechniqueDifferent { .. }) =
                valider_taux_net(&nouveau, r.rate, &r.method)
            {
                return Err(refus_du_taux(e, &f.activity_number, r.rate));
            }
        }
        if vat_activities::number_exists_in_tx(&mut tx, company_id, &f.activity_number, Some(id))
            .await?
        {
            return Err(AppError::VatActivityDuplicate {
                activity_number: f.activity_number,
            });
        }
    }
    let in_use = employee(&mut tx, company_id, id).await?;
    if numero_change && in_use {
        return Err(AppError::VatActivityInUse { id });
    }
    let updated = vat_activities::update_in_tx(&mut tx, company_id, id, &f, body.version)
        .await
        .map_err(|e| doublon_numero(e, &f.activity_number))?;
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            current_user.acteur(),
            "vat_activity.updated",
            "vat_activity",
            id,
            Some(serde_json::json!({
                "before": snapshot_activite(&before),
                "after": snapshot_activite(&updated),
            })),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(Json(ActivityResponse::build(updated, in_use)))
}

/// `DELETE /api/v1/vat-activities/{id}` — supprime une activité **non
/// employée** et ses taux nets (Administrateur). `204`.
///
/// AC-9-bis : l'appartenance à la société courante se vérifie **d'abord**, par
/// la route (`find_by_id_for_company`, sous le verrou) — `404` sans rien lire
/// d'une autre société —, puis la version (`409 OPTIMISTIC_LOCK_CONFLICT`), puis
/// les emplois de la **société courante** (`409 VAT_ACTIVITY_IN_USE`) ;
/// `delete_in_tx` refait l'appartenance et la version en seconde barrière. Un
/// emploi posé pendant la suppression (1451) est traduit en `409`.
pub async fn delete_vat_activity(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionExtractor(body): VersionExtractor,
) -> Result<StatusCode, AppError> {
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let lue = activite_ou_404(&mut *tx, company_id, id).await?;
    if lue.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    if employee(&mut tx, company_id, id).await? {
        return Err(AppError::VatActivityInUse { id });
    }
    let (before, taux) = vat_activities::delete_in_tx(&mut tx, company_id, id, body.version)
        .await
        .map_err(activite_introuvable)
        .map_err(|e| delete_fk_to_in_use(e, id))?;
    let mut details = snapshot_activite(&before);
    details["net_rates"] = serde_json::Value::Array(taux.iter().map(snapshot_taux).collect());
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            current_user.acteur(),
            "vat_activity.deleted",
            "vat_activity",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Analyse de forme d'un taux net reçu (avant toute lecture).
fn analyser_taux(b: &PutNetRateBody) -> Result<(Decimal, Option<String>), AppError> {
    let rate = Decimal::from_str(b.rate.trim()).map_err(|_| {
        champ(
            "rate",
            format!("« {} » n'est pas un nombre décimal", b.rate),
        )
    })?;
    let afc_reference = match b.afc_reference.as_deref().map(str::trim) {
        None => None,
        Some("") => {
            return Err(champ(
                "afcReference",
                "la référence de l'AFC ne peut être vide (null pour aucune)",
            ));
        }
        Some(r) if r.chars().count() > AFC_REFERENCE_MAX => {
            return Err(champ(
                "afcReference",
                format!("la référence de l'AFC ne peut dépasser {AFC_REFERENCE_MAX} caractères"),
            ));
        }
        Some(r) => Some(r.to_string()),
    };
    Ok((rate, afc_reference))
}

/// `PUT /api/v1/vat-activities/{id}/net-rates/{year}` — écrit le taux net de
/// l'année (Administrateur) : `201` à la création (`version` omise), `200` au
/// remplacement (`version` exigée). Rend le taux et ses avertissements, inscrits
/// à l'audit `vat_net_rate.set` avec le taux d'avant (lu sous le verrou).
pub async fn put_net_rate(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, annee)): Path<(i64, String)>,
    PutNetRateExtractor(body): PutNetRateExtractor,
) -> Result<(StatusCode, Json<PutNetRateResponse>), AppError> {
    let year = annee_du_chemin(&annee)?;
    let year16 = i16::try_from(year).map_err(|_| champ("year", "année hors bornes"))?;
    let (rate, afc_reference) = analyser_taux(&body)?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let activite = activite_ou_404(&mut *tx, company_id, id).await?;
    let avant = vat_net_rates::find_for_activity_year(&mut *tx, company_id, id, year16).await?;
    match (&avant, body.version) {
        (None, None) => {}
        (Some(a), Some(v)) if a.version == v => {}
        _ => return Err(AppError::Database(DbError::OptimisticLockConflict)),
    }
    let methode = valider_taux_net(&numero_lu(&activite)?, rate, &body.method)
        .map_err(|e| refus_du_taux(e, &activite.activity_number, rate))?;
    let methode_de_l_annee = vat_settings::find_year_for_company(&mut tx, company_id, year)
        .await?
        .and_then(|y| y.method.parse::<VatMethod>().ok());
    let mut warnings = avertissements(year16, Some(methode), methode_de_l_annee);
    let f = VatNetRateFields {
        method: methode,
        rate,
        own_rate: body.own_rate.unwrap_or(true),
        granted_on: body.granted_on,
        afc_reference,
    };
    let apres = vat_net_rates::upsert_in_tx(&mut tx, company_id, id, year16, &f, body.version)
        .await
        .map_err(activite_introuvable)?;
    // Story 86-5a2 (AC-9) : après le désaccord de méthode, l'avertissement du
    // taux changé alors qu'un décompte déposé de l'année compte l'activité.
    warnings.extend(
        avertissement_apres_depot(
            &mut tx,
            company_id,
            id,
            year16,
            avant.as_ref(),
            Some(&apres),
        )
        .await?,
    );
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            current_user.acteur(),
            "vat_net_rate.set",
            "vat_net_rate",
            apres.id,
            Some(serde_json::json!({
                "before": avant.as_ref().map(snapshot_taux),
                "after": snapshot_taux(&apres),
                "warnings": warnings.iter().map(|w| serde_json::json!({
                    "code": w.code,
                    "params": w.params,
                })).collect::<Vec<_>>(),
            })),
        ),
    )
    .await?;
    commit(tx).await?;
    let statut = if avant.is_none() {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        statut,
        Json(PutNetRateResponse {
            net_rate: NetRateResponse::build(&apres),
            warnings,
        }),
    ))
}

/// `DELETE /api/v1/vat-activities/{id}/net-rates/{year}` — supprime le taux net
/// de l'année (Administrateur). `204` ; activité absente → `404
/// VAT_ACTIVITY_NOT_FOUND` ; aucun taux pour l'année → `404 NOT_FOUND`.
pub async fn delete_net_rate(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, annee)): Path<(i64, String)>,
    VersionExtractor(body): VersionExtractor,
) -> Result<StatusCode, AppError> {
    let year = annee_du_chemin(&annee)?;
    let year16 = i16::try_from(year).map_err(|_| champ("year", "année hors bornes"))?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    activite_ou_404(&mut *tx, company_id, id).await?;
    let avant = vat_net_rates::delete_in_tx(&mut tx, company_id, id, year16, body.version).await?;
    // Story 86-5a2 (AC-9, C-5a2-5) : l'avertissement d'une suppression va à
    // l'audit seul (clé `warnings`, absente quand il n'y a rien) ; la réponse
    // reste `204` sans corps.
    let mut details = serde_json::json!({ "before": snapshot_taux(&avant) });
    if let Some(w) =
        avertissement_apres_depot(&mut tx, company_id, id, year16, Some(&avant), None).await?
    {
        details["warnings"] = serde_json::json!([{ "code": w.code, "params": w.params }]);
    }
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            current_user.acteur(),
            "vat_net_rate.deleted",
            "vat_net_rate",
            avant.id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Préfixe le refus `400 VALIDATION_ERROR` d'une entrée de la confirmation de
/// son rang (`codes[i].label : …`) ; tout autre refus passe inchangé.
fn de_l_entree(i: usize, e: AppError) -> AppError {
    match e {
        AppError::Validation(m) => AppError::Validation(format!("codes[{i}].{m}")),
        autre => autre,
    }
}

/// `POST /api/v1/vat-activities/{id}/codes` — crée les codes d'activité
/// confirmés et ajoute les équivalences inverses confirmées (Administrateur),
/// dans **une** transaction, tout ou rien (AC-7). `201 { codes, updatedCodes }`.
pub async fn confirm_activity_codes(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    ConfirmCodesExtractor(body): ConfirmCodesExtractor,
) -> Result<(StatusCode, Json<ConfirmCodesResponse>), AppError> {
    if body.codes.is_empty() || body.codes.len() > CONFIRMATION_MAX {
        return Err(champ(
            "codes",
            format!("de 1 à {CONFIRMATION_MAX} codes confirmés"),
        ));
    }
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let activite = activite_ou_404(&mut *tx, company_id, id).await?;
    if !activite.active {
        return Err(champ("activityId", "l'activité est inactive"));
    }

    let mut crees = Vec::with_capacity(body.codes.len());
    // Équivalences inverses par code de vente : un appel, une entrée d'audit et
    // une ligne de `updatedCodes` par code touché.
    let mut inverses: BTreeMap<i64, Vec<(VatMethod, i64)>> = BTreeMap::new();
    let mut vues: HashSet<(i64, VatMethod)> = HashSet::new();
    for (i, entree_recue) in body.codes.iter().enumerate() {
        let corps = VatCodeBody {
            code: entree_recue.code.clone(),
            label: entree_recue.label.clone(),
            kind: VatCodeKind::Sale.as_str().to_string(),
            form_box: None,
            rate_category: entree_recue.rate_category.clone(),
            methods: vec![
                VatMethod::NetTaxRate.as_str().to_string(),
                VatMethod::FlatRate.as_str().to_string(),
            ],
            deductible_pct: None,
            active: Some(true),
            equivalences: entree_recue
                .equivalences
                .iter()
                .map(|e| EquivalenceBody {
                    method: e.method.clone(),
                    equivalent_code_id: e.equivalent_code_id,
                })
                .collect(),
            reverse_charge: None,
            activity_id: Some(Some(id)),
        };
        let a = analyser_creation(&corps).map_err(|e| de_l_entree(i, e))?;
        let (cree, eqs) = creer_code_in_tx(&mut tx, &current_user, a)
            .await
            .map_err(|e| de_l_entree(i, e))?;
        for (j, inv) in entree_recue.reverse_equivalences.iter().enumerate() {
            let nom = format!("codes[{i}].reverseEquivalences[{j}]");
            let m = VatMethod::from_str(&inv.method)
                .ok()
                // Story 86-4c (AC-12) : le prédicat unique « TDFN ou taux
                // forfaitaire ».
                .filter(|m| m.impot_au_decompte())
                .ok_or_else(|| {
                    champ(
                        &nom,
                        format!(
                            "« {} » : la méthode est net_tax_rate ou flat_rate",
                            inv.method
                        ),
                    )
                })?;
            let cible = vat_codes::find_by_id_for_company(&mut tx, company_id, inv.code_id)
                .await?
                .ok_or_else(|| champ(&nom, "le code est introuvable"))?;
            if !cible.active {
                return Err(champ(&nom, "le code est inactif"));
            }
            // Revue de code P2 (L5) : le code qui reçoit l'équivalence est de même
            // genre et de même juridiction que le code d'activité créé (vente, `CH`).
            equivalence_admise(VatCodeKind::Sale, Juridiction::CH, &cible)
                .map_err(|m| champ(&nom, m))?;
            if cible.methods().contains(m) {
                return Err(champ(
                    &nom,
                    format!("le code est déjà valide pour la méthode « {m} »"),
                ));
            }
            let portees = vat_codes::equivalences_of_in_tx(&mut tx, cible.id).await?;
            if portees.iter().any(|e| e.method() == Some(m)) || !vues.insert((cible.id, m)) {
                return Err(champ(
                    &nom,
                    format!("le code porte déjà une équivalence pour la méthode « {m} »"),
                ));
            }
            inverses.entry(cible.id).or_default().push((m, cree.id));
        }
        crees.push((cree, eqs));
    }

    let mut updated_codes = Vec::with_capacity(inverses.len());
    for (code_id, ajouts) in inverses {
        let avant = vat_codes::find_by_id_for_company(&mut tx, company_id, code_id)
            .await?
            .ok_or(AppError::Database(DbError::NotFound))?;
        let eqs_avant = vat_codes::equivalences_of_in_tx(&mut tx, code_id).await?;
        let apres =
            vat_codes::add_equivalences_in_tx(&mut tx, company_id, code_id, &ajouts).await?;
        let eqs_apres = vat_codes::equivalences_of_in_tx(&mut tx, code_id).await?;
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                current_user.acteur(),
                "vat_code.updated",
                "vat_code",
                code_id,
                Some(serde_json::json!({
                    "before": snapshot(&avant, &eqs_avant),
                    "after": snapshot(&apres, &eqs_apres),
                })),
            ),
        )
        .await?;
        updated_codes.push(response_in_tx(&mut tx, apres, &eqs_apres).await?);
    }
    let mut codes = Vec::with_capacity(crees.len());
    for (cree, eqs) in crees {
        codes.push(response_in_tx(&mut tx, cree, &eqs).await?);
    }
    commit(tx).await?;
    Ok((
        StatusCode::CREATED,
        Json(ConfirmCodesResponse {
            codes,
            updated_codes,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La 1451 d'un `DELETE` (parent) devient `VAT_ACTIVITY_IN_USE` ; toute autre
    /// erreur passe inchangée (patron de `delete_fk_to_in_use` des codes TVA).
    #[test]
    fn delete_fk_to_in_use_ne_traduit_que_la_1451() {
        let parent = AppError::Database(DbError::ForeignKeyViolation(
            "Cannot delete or update a parent row: a foreign key constraint fails \
             (`k`.`vat_codes`, CONSTRAINT `fk_vat_codes_activity` …)"
                .into(),
        ));
        assert!(matches!(
            delete_fk_to_in_use(parent, 7),
            AppError::VatActivityInUse { id: 7 }
        ));
        let enfant = AppError::Database(DbError::ForeignKeyViolation(
            "Cannot add or update a child row: …".into(),
        ));
        assert!(matches!(
            delete_fk_to_in_use(enfant, 7),
            AppError::Database(DbError::ForeignKeyViolation(_))
        ));
        assert!(matches!(
            delete_fk_to_in_use(AppError::Database(DbError::NotFound), 7),
            AppError::Database(DbError::NotFound)
        ));
    }

    /// Le refus d'une entrée de la confirmation nomme son rang.
    #[test]
    fn le_refus_d_une_entree_nomme_son_rang() {
        match de_l_entree(1, champ("label", "trop long")) {
            AppError::Validation(m) => assert_eq!(m, "codes[1].label : trop long"),
            autre => panic!("{autre:?}"),
        }
        assert!(matches!(
            de_l_entree(0, AppError::VatCodeDuplicate { code: "X".into() }),
            AppError::VatCodeDuplicate { .. }
        ));
    }

    /// Les taux nets de l'API : chaînes décimales en pour-cent, deux décimales.
    #[test]
    fn taux_en_pourcent_a_deux_decimales() {
        assert_eq!(pourcent_deux_decimales(&Decimal::new(3, 0)), "3.00");
        assert_eq!(pourcent_deux_decimales(&Decimal::new(78, 1)), "7.80");
        assert_eq!(pourcent_deux_decimales(&Decimal::new(250, 2)), "2.50");
    }
}
