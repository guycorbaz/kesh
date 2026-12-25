//! Routes de la fiche de bail (Story 80-1a, #223).
//!
//! - `GET /api/v1/leases` et `GET /api/v1/leases/{id}` : tout rôle
//!   authentifié ;
//! - `POST /api/v1/leases`, `PUT /api/v1/leases/{id}`,
//!   `PUT /api/v1/leases/{id}/archive`, `PUT /api/v1/leases/{id}/reactivate` :
//!   Comptable et Administrateur (une clé d'API d'écriture agit comme un
//!   comptable, et l'audit porte la clé).
//!
//! Tout est scopé par la société de l'utilisateur : une fiche d'une autre
//! société est introuvable (404). Les corps passent par un extracteur qui rend
//! tout rejet en `400 VALIDATION_ERROR` (jamais le 422 natif d'Axum). Les
//! refus propres à la fiche portent les codes `LEASE_*` ([`AppError::Lease`]).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use kesh_core::leases::{self as rules, LeaseDraft, LeaseState, RentEntry};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::lease::{LeaseFields, LeaseWithRents, NewLease, NewLeaseRent};
use kesh_db::errors::DbError;
use kesh_db::repositories::leases::{self, LeaseListQuery};
use kesh_db::repositories::{vat_codes, vat_lines, vat_settings};

use crate::AppState;
use crate::contact_guard::{ContactRefusal, contact_of_company};
use crate::errors::{AppError, LeaseError};
use crate::extractors::impl_validation_extractor;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;

/// Limite maximale d'une page de la liste.
const MAX_LIST_LIMIT: i64 = 100;
/// Page par défaut.
const DEFAULT_LIST_LIMIT: i64 = 20;
/// Plafond anti-DoS du paramètre `search`, propre à ce fichier : celui de
/// `routes/products.rs` (même valeur) y est privé.
const MAX_SEARCH_LEN: usize = 100;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// Paramètres de `GET /leases`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListLeasesQuery {
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

/// Une ligne de l'historique reçue.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RentRequest {
    #[serde(deserialize_with = "crate::dates_recues::date")]
    pub valid_from: NaiveDate,
    /// Montant en chaîne JSON (F15).
    pub rent_amount: Decimal,
}

/// Le corps d'un `POST` ou d'un `PUT` de fiche : le `PUT` remplace tout,
/// l'historique compris (F4). `contactId` est obligatoire au `POST`, facultatif
/// au `PUT` (F15) ; `version` est obligatoire au `PUT`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseRequest {
    #[serde(default)]
    pub contact_id: Option<i64>,
    pub object_label: String,
    #[serde(default)]
    pub object_address: Option<String>,
    #[serde(deserialize_with = "crate::dates_recues::date")]
    pub start_date: NaiveDate,
    #[serde(default)]
    pub fixed_term: bool,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub end_date: Option<NaiveDate>,
    #[serde(default)]
    pub due_terms: Option<String>,
    #[serde(default)]
    pub notice_months: Option<i32>,
    #[serde(default)]
    pub termination_terms: Option<String>,
    #[serde(default)]
    pub reference_rate: Option<Decimal>,
    #[serde(default)]
    pub cpi_at_signature: Option<String>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub last_adjustment_date: Option<NaiveDate>,
    #[serde(default)]
    pub deposit_held: bool,
    #[serde(default)]
    pub deposit_amount: Option<Decimal>,
    #[serde(default)]
    pub deposit_bank: Option<String>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub deposit_date: Option<NaiveDate>,
    #[serde(default)]
    pub remark: Option<String>,
    pub rent_account_id: i64,
    /// Le code TVA du loyer (Story 80-1c), facultatif. Absent ou `null` au
    /// `PUT` : il s'efface (remplacement complet, comme l'article). Un ancien
    /// `vatRate` est ignoré (aucun `deny_unknown_fields`).
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    pub rents: Vec<RentRequest>,
    #[serde(default)]
    pub version: Option<i32>,
}

impl_validation_extractor!(
    LeaseBody,
    LeaseRequest,
    "objectLabel, startDate, rentAccountId, rents ; vatCodeId facultatif ; montants en chaînes"
);

/// Le corps d'un archivage ou d'une réactivation.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionRequest {
    pub version: i32,
}

impl_validation_extractor!(VersionBody, VersionRequest, "version");

/// Le locataire, tel que la liste et la fiche le rendent.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseContact {
    pub id: i64,
    pub name: String,
}

/// Une ligne de l'historique rendue.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RentResponse {
    pub valid_from: NaiveDate,
    pub rent_amount: Decimal,
}

/// Un élément de `GET /leases`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseListItem {
    pub id: i64,
    pub contact: LeaseContact,
    pub object_label: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub state: &'static str,
    /// Le loyer en vigueur au jour de Zurich ; `null` avant l'entrée seulement.
    pub current_rent: Option<Decimal>,
    pub rent_account_id: i64,
    /// Le code TVA de la fiche (Story 80-1c), `null` sans code.
    pub vat_code_id: Option<i64>,
    /// Ce que le code a de défectueux à la date du prochain loyer
    /// ([`vat_code_issues`]) ; `null` sans avertissement.
    pub vat_code_issue: Option<&'static str>,
    pub created_at: NaiveDateTime,
    pub active: bool,
    pub version: i32,
}

/// La fiche entière (`GET /leases/{id}`, et réponse des écritures).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseResponse {
    pub id: i64,
    pub contact: LeaseContact,
    pub object_label: String,
    pub object_address: Option<String>,
    pub start_date: NaiveDate,
    pub fixed_term: bool,
    pub end_date: Option<NaiveDate>,
    pub due_terms: Option<String>,
    pub notice_months: Option<i16>,
    pub termination_terms: Option<String>,
    pub reference_rate: Option<Decimal>,
    pub cpi_at_signature: Option<String>,
    pub last_adjustment_date: Option<NaiveDate>,
    pub deposit_held: bool,
    pub deposit_amount: Option<Decimal>,
    pub deposit_bank: Option<String>,
    pub deposit_date: Option<NaiveDate>,
    pub remark: Option<String>,
    pub rent_account_id: i64,
    /// Le code TVA de la fiche (Story 80-1c), `null` sans code.
    pub vat_code_id: Option<i64>,
    /// Ce que le code a de défectueux à la date du prochain loyer
    /// ([`vat_code_issues`]) ; `null` sans avertissement.
    pub vat_code_issue: Option<&'static str>,
    /// Triées par date croissante.
    pub rents: Vec<RentResponse>,
    pub state: &'static str,
    pub current_rent: Option<Decimal>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// L'état (F12, « archivé » prime) et le loyer en vigueur au jour `today`.
fn state_and_rent(l: &LeaseWithRents, today: NaiveDate) -> (&'static str, Option<Decimal>) {
    let entries: Vec<RentEntry> = l
        .rents
        .iter()
        .map(|r| RentEntry {
            valid_from: r.valid_from,
            rent_amount: r.rent_amount,
        })
        .collect();
    let state = if l.lease.active {
        rules::lease_state(l.lease.start_date, l.lease.end_date, today)
    } else {
        LeaseState::Archived
    };
    (
        state.as_str(),
        rules::rent_at(&entries, today).map(|r| r.rent_amount),
    )
}

impl LeaseListItem {
    fn new(l: LeaseWithRents, today: NaiveDate, vat_code_issue: Option<&'static str>) -> Self {
        let (state, current_rent) = state_and_rent(&l, today);
        Self {
            id: l.lease.id,
            contact: LeaseContact {
                id: l.lease.contact_id,
                name: l.contact_name,
            },
            object_label: l.lease.object_label,
            start_date: l.lease.start_date,
            end_date: l.lease.end_date,
            state,
            current_rent,
            rent_account_id: l.lease.rent_account_id,
            vat_code_id: l.lease.vat_code_id,
            vat_code_issue,
            created_at: l.lease.created_at,
            active: l.lease.active,
            version: l.lease.version,
        }
    }
}

impl LeaseResponse {
    fn new(l: LeaseWithRents, today: NaiveDate, vat_code_issue: Option<&'static str>) -> Self {
        let (state, current_rent) = state_and_rent(&l, today);
        let f = l.lease;
        Self {
            id: f.id,
            contact: LeaseContact {
                id: f.contact_id,
                name: l.contact_name,
            },
            object_label: f.object_label,
            object_address: f.object_address,
            start_date: f.start_date,
            fixed_term: f.fixed_term,
            end_date: f.end_date,
            due_terms: f.due_terms,
            notice_months: f.notice_months,
            termination_terms: f.termination_terms,
            reference_rate: f.reference_rate,
            cpi_at_signature: f.cpi_at_signature,
            last_adjustment_date: f.last_adjustment_date,
            deposit_held: f.deposit_held,
            deposit_amount: f.deposit_amount,
            deposit_bank: f.deposit_bank,
            deposit_date: f.deposit_date,
            remark: f.remark,
            rent_account_id: f.rent_account_id,
            vat_code_id: f.vat_code_id,
            vat_code_issue,
            rents: l
                .rents
                .into_iter()
                .map(|r| RentResponse {
                    valid_from: r.valid_from,
                    rent_amount: r.rent_amount,
                })
                .collect(),
            state,
            current_rent,
            active: f.active,
            version: f.version,
            created_at: f.created_at,
            updated_at: f.updated_at,
        }
    }
}

// ---------------------------------------------------------------------------
// Aides
// ---------------------------------------------------------------------------

/// Un texte facultatif réduit de ses blancs de tête et de fin ; vide → `None`.
fn trimmed(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Normalise le corps, le juge par `kesh-core` et rend les champs à écrire.
fn fields_of(req: LeaseRequest) -> Result<LeaseFields, AppError> {
    let draft = LeaseDraft {
        object_label: req.object_label.trim().to_string(),
        object_address: trimmed(req.object_address),
        start_date: req.start_date,
        fixed_term: req.fixed_term,
        end_date: req.end_date,
        due_terms: trimmed(req.due_terms),
        notice_months: req.notice_months,
        termination_terms: trimmed(req.termination_terms),
        reference_rate: req.reference_rate,
        cpi_at_signature: trimmed(req.cpi_at_signature),
        deposit_held: req.deposit_held,
        deposit_amount: req.deposit_amount,
        deposit_bank: trimmed(req.deposit_bank),
        deposit_date: req.deposit_date,
        remark: trimmed(req.remark),
        rents: req
            .rents
            .iter()
            .map(|r| RentEntry {
                valid_from: r.valid_from,
                rent_amount: r.rent_amount,
            })
            .collect(),
    };
    rules::validate(&draft).map_err(|e| AppError::Lease(LeaseError::Rule(e)))?;
    Ok(LeaseFields {
        object_label: draft.object_label,
        object_address: draft.object_address,
        start_date: draft.start_date,
        fixed_term: draft.fixed_term,
        end_date: draft.end_date,
        due_terms: draft.due_terms,
        // Borné à 0..=24 par `validate` : la conversion ne peut pas échouer.
        notice_months: draft
            .notice_months
            .map(|n| i16::try_from(n).unwrap_or(i16::MAX)),
        termination_terms: draft.termination_terms,
        reference_rate: draft.reference_rate,
        cpi_at_signature: draft.cpi_at_signature,
        last_adjustment_date: req.last_adjustment_date,
        deposit_held: draft.deposit_held,
        deposit_amount: draft.deposit_amount,
        deposit_bank: draft.deposit_bank,
        deposit_date: draft.deposit_date,
        remark: draft.remark,
        rent_account_id: req.rent_account_id,
        vat_code_id: req.vat_code_id,
        rents: draft
            .rents
            .iter()
            .map(|r| NewLeaseRent {
                valid_from: r.valid_from,
                rent_amount: r.rent_amount,
            })
            .collect(),
    })
}

/// Le locataire existe, est de la société et n'est pas archivé : contrôlé à la
/// création, et au `PUT` seulement s'il change (F14).
async fn check_tenant(state: &AppState, company_id: i64, contact_id: i64) -> Result<(), AppError> {
    match contact_of_company(&state.pool, contact_id, company_id).await? {
        Ok(_) => Ok(()),
        Err(ContactRefusal::Unknown) => Err(AppError::Lease(LeaseError::TenantInvalid)),
        Err(ContactRefusal::Archived) => Err(AppError::Lease(LeaseError::TenantArchived)),
    }
}

/// Le code TVA de la fiche (Story 80-1c, AC-6) : un code de la société, actif,
/// de vente — **le** contrôle de l'article et de la ligne de facture
/// (`vat_lines::controler_code_de_vente`), dans une transaction courte. Appelé à
/// la création si un code est posé, et au `PUT` seulement si le code change vers
/// une valeur non nulle (décision du Project Lead du 2026-12-24). Ni
/// l'inscription ni la méthode ne se jugent à la saisie : elles font
/// l'avertissement `vatCodeIssue`.
///
/// Les trois refus gardent les codes d'erreur de TVA existants, avec les
/// messages propres au bail ([`LeaseError::VatCode`]).
async fn check_vat_code(
    state: &AppState,
    company_id: i64,
    vat_code_id: i64,
) -> Result<(), AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;
    let lu = vat_lines::controler_code_de_vente(&mut tx, company_id, vat_code_id, None, true).await;
    let _ = tx.rollback().await;
    match lu {
        Ok(_) => Ok(()),
        Err(DbError::VatDocumentRefused(refus)) => match LeaseError::du_code_tva(&refus) {
            Some(e) => Err(AppError::Lease(e)),
            None => Err(DbError::VatDocumentRefused(refus).into()),
        },
        Err(e) => Err(e.into()),
    }
}

/// L'avertissement `vatCodeIssue` de chaque fiche de `fiches`, dans leur ordre
/// (Story 80-1c, AC-8). La règle est dans `kesh-core`
/// ([`rules::lease_vat_code_issue`]) ; ici, seulement les lectures :
///
/// - la date de jugement de chaque fiche est celle de son **prochain loyer**
///   ([`rules::prochain_loyer_facturable`]) ; une fiche archivée, ou sans loyer
///   à venir, n'a pas de date et ne porte aucun avertissement ;
/// - si aucune fiche n'a de date, rien n'est lu ;
/// - sinon **une** lecture des codes de la société, et **une** lecture du
///   statut TVA par date distincte : d'ordinaire une, celle du prochain 1er ;
///   au plus une de plus par mois d'entrée distinct des baux à venir de la
///   page (aucune si ce mois ne vient pas après le prochain 1er).
///
/// Un code porté mais introuvable (la clé étrangère l'exclut) rend `null`, sans
/// passer pour un « bail sans code ».
async fn vat_code_issues(
    state: &AppState,
    company_id: i64,
    fiches: &[&LeaseWithRents],
    today: NaiveDate,
) -> Result<Vec<Option<&'static str>>, AppError> {
    let jours: Vec<Option<NaiveDate>> = fiches
        .iter()
        .map(|l| {
            if l.lease.active {
                rules::prochain_loyer_facturable(l.lease.start_date, l.lease.end_date, today)
            } else {
                None
            }
        })
        .collect();
    if jours.iter().all(Option::is_none) {
        return Ok(vec![None; fiches.len()]);
    }
    let codes: HashMap<i64, _> = vat_codes::list_by_company(&state.pool, company_id, true)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let mut statuts = HashMap::new();
    for jour in jours.iter().flatten() {
        if !statuts.contains_key(jour) {
            let statut = vat_settings::status_at(&state.pool, company_id, *jour).await?;
            statuts.insert(*jour, statut);
        }
    }
    let mut issues = Vec::with_capacity(fiches.len());
    for (l, jour) in fiches.iter().zip(&jours) {
        let Some(jour) = jour else {
            issues.push(None);
            continue;
        };
        let code = match l.lease.vat_code_id {
            None => None,
            Some(id) => match codes.get(&id) {
                Some(c) => Some(vat_lines::code_lu(c)?),
                None => {
                    issues.push(None);
                    continue;
                }
            },
        };
        let defaut = match l
            .rent_account_default_vat_code_id
            .and_then(|id| codes.get(&id))
        {
            Some(c) => Some(vat_lines::code_lu(c)?),
            None => None,
        };
        issues.push(
            rules::lease_vat_code_issue(code.as_ref(), statuts.get(jour), defaut.as_ref())
                .map(rules::LeaseVatCodeIssue::as_str),
        );
    }
    Ok(issues)
}

/// La réponse d'une fiche entière, son avertissement calculé.
async fn lease_response(
    state: &AppState,
    company_id: i64,
    lease: LeaseWithRents,
) -> Result<LeaseResponse, AppError> {
    let today = state.horloge.aujourd_hui();
    let issue = vat_code_issues(state, company_id, &[&lease], today).await?[0];
    Ok(LeaseResponse::new(lease, today, issue))
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `GET /api/v1/leases` — liste paginée, triée par locataire puis objet.
pub async fn list_leases(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListLeasesQuery>,
) -> Result<Json<ListResponse<LeaseListItem>>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let limit = params.limit.unwrap_or(DEFAULT_LIST_LIMIT);
    if !(1..=MAX_LIST_LIMIT).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit doit être compris entre 1 et {MAX_LIST_LIMIT}"
        )));
    }
    let offset = params.offset.unwrap_or(0);
    if offset < 0 {
        return Err(AppError::Validation(
            "offset doit être positif ou nul".into(),
        ));
    }
    if let Some(ref s) = params.search
        && s.trim().chars().count() > MAX_SEARCH_LEN
    {
        return Err(AppError::Validation(format!(
            "search doit faire au plus {MAX_SEARCH_LEN} caractères"
        )));
    }
    let result = leases::list_by_company(
        &state.pool,
        company.id,
        LeaseListQuery {
            search: params.search,
            include_archived: params.include_archived,
            limit,
            offset,
        },
    )
    .await?;
    let today = state.horloge.aujourd_hui();
    let issues = vat_code_issues(
        &state,
        company.id,
        &result.items.iter().collect::<Vec<_>>(),
        today,
    )
    .await?;
    Ok(Json(ListResponse {
        items: result
            .items
            .into_iter()
            .zip(issues)
            .map(|(l, issue)| LeaseListItem::new(l, today, issue))
            .collect(),
        total: result.total,
        limit: result.limit,
        offset: result.offset,
    }))
}

/// `GET /api/v1/leases/{id}` — la fiche entière.
pub async fn get_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let lease = leases::find_by_id(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    Ok(Json(lease_response(&state, company.id, lease).await?))
}

/// `POST /api/v1/leases` — crée une fiche. Ordre : règles de `kesh-core`,
/// locataire, code TVA (s'il est posé), puis le compte du loyer dans la
/// transaction du dépôt.
pub async fn create_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    LeaseBody(req): LeaseBody,
) -> Result<(StatusCode, Json<LeaseResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let Some(contact_id) = req.contact_id else {
        return Err(AppError::Validation("contactId est obligatoire".into()));
    };
    let fields = fields_of(req)?;
    check_tenant(&state, company.id, contact_id).await?;
    if let Some(code) = fields.vat_code_id {
        check_vat_code(&state, company.id, code).await?;
    }
    let created = leases::create(
        &state.pool,
        Acteur::from(&current_user),
        NewLease {
            company_id: company.id,
            contact_id,
            fields,
        },
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(lease_response(&state, company.id, created).await?),
    ))
}

/// `PUT /api/v1/leases/{id}` — remplace la fiche et son historique. Ordre des
/// contrôles (AC-9) : fiche lue hors transaction ; archivée → 409
/// `LEASE_ARCHIVED` ; `version` périmée → 409 (même pour un corps identique) ;
/// règles de `kesh-core` ; locataire s'il change (`contactId` absent : il
/// reste — décision de Guy du 2026-12-05, le locataire se modifie) ; code TVA
/// **seulement s'il change** vers une valeur non nulle (Story 80-1c ; absent ou
/// `null`, il s'efface) ; le compte du loyer, s'il change, dans la transaction
/// du dépôt (F14).
pub async fn update_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    LeaseBody(req): LeaseBody,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let Some(version) = req.version else {
        return Err(AppError::Validation("version est obligatoire".into()));
    };
    let before = leases::find_by_id(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    if !before.lease.active {
        return Err(AppError::Lease(LeaseError::Refused(
            kesh_db::errors::LeaseRefusal::Archived,
        )));
    }
    if before.lease.version != version {
        return Err(DbError::OptimisticLockConflict.into());
    }
    let contact_id = req.contact_id.unwrap_or(before.lease.contact_id);
    let fields = fields_of(req)?;
    if contact_id != before.lease.contact_id {
        check_tenant(&state, company.id, contact_id).await?;
    }
    // Le code ne se contrôle que s'il change (décision du Project Lead du
    // 2026-12-24) : un code désactivé depuis reste sur la fiche, et
    // l'avertissement `vatCodeIssue` le signale.
    if let Some(code) = fields.vat_code_id
        && fields.vat_code_id != before.lease.vat_code_id
    {
        check_vat_code(&state, company.id, code).await?;
    }
    let updated = leases::update(
        &state.pool,
        company.id,
        id,
        version,
        Acteur::from(&current_user),
        contact_id,
        fields,
    )
    .await?;
    Ok(Json(lease_response(&state, company.id, updated).await?))
}

/// `PUT /api/v1/leases/{id}/archive` — archive une fiche active.
pub async fn archive_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let lease = leases::archive(
        &state.pool,
        company.id,
        id,
        req.version,
        Acteur::from(&current_user),
    )
    .await?;
    Ok(Json(lease_response(&state, company.id, lease).await?))
}

/// `PUT /api/v1/leases/{id}/reactivate` — réactive une fiche archivée, sans
/// recontrôler ni le locataire, ni le compte du loyer, ni le code TVA (F11).
pub async fn reactivate_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let lease = leases::reactivate(
        &state.pool,
        company.id,
        id,
        req.version,
        Acteur::from(&current_user),
    )
    .await?;
    Ok(Json(lease_response(&state, company.id, lease).await?))
}
