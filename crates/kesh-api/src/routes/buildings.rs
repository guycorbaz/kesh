//! Routes des immeubles et de leurs objets (Story 80-4a, #223).
//!
//! - `GET /api/v1/buildings`, `GET /api/v1/buildings/{id}` et
//!   `GET /api/v1/building-units` : tout rôle authentifié ;
//! - création, modification, archivage, réactivation et effacement des uns et
//!   des autres : Comptable et Administrateur (une clé d'API d'écriture agit
//!   comme un comptable, et l'audit porte la clé).
//!
//! Tout est borné à la société de l'utilisateur : un immeuble ou un objet d'une
//! autre société est introuvable (404). Les saisies se jugent dans
//! [`kesh_core::buildings`] ; les autres refus, dans la transaction du dépôt.
//! Aucune liste n'est paginée : une société a quelques dizaines d'objets.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use kesh_core::buildings::{BuildingFields, BuildingUnitFields};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::building::{BuildingUnitWithBuilding, BuildingWithCount};
use kesh_db::errors::DbError;
use kesh_db::repositories::buildings;
use kesh_db::retry::retry_on_deadlock;

use crate::AppState;
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::vat::requete;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// Paramètres de `GET /buildings`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListBuildingsQuery {
    #[serde(default)]
    pub include_archived: bool,
}

/// Paramètres de `GET /building-units`.
#[derive(Deserialize)]
pub struct ListUnitsQuery {
    /// Seulement les objets actifs d'un immeuble actif.
    #[serde(default)]
    pub available: bool,
}

/// Le corps d'une création d'immeuble.
#[derive(Debug, Deserialize)]
pub struct BuildingRequest {
    pub name: String,
    #[serde(default)]
    pub address: Option<String>,
}

impl_validation_extractor!(BuildingBody, BuildingRequest, "name ; address facultatif");

/// Le corps d'une modification d'immeuble : il remplace les deux champs.
#[derive(Debug, Deserialize)]
pub struct UpdateBuildingRequest {
    #[serde(flatten)]
    pub fields: BuildingRequest,
    pub version: i32,
}

impl_validation_extractor!(
    UpdateBuildingBody,
    UpdateBuildingRequest,
    "name, version ; address facultatif"
);

/// Le corps d'une création d'objet ; surface et volume en chaînes décimales.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitRequest {
    pub label: String,
    /// Absent ou `null` : `dwelling`.
    #[serde(default)]
    pub usage: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub floor_area: Option<Decimal>,
    #[serde(default)]
    pub volume: Option<Decimal>,
}

impl_validation_extractor!(
    UnitBody,
    UnitRequest,
    "label ; usage, description, floorArea et volume facultatifs, mesures en chaînes"
);

/// Le corps d'une modification d'objet : il remplace tous les champs.
#[derive(Debug, Deserialize)]
pub struct UpdateUnitRequest {
    #[serde(flatten)]
    pub fields: UnitRequest,
    pub version: i32,
}

impl_validation_extractor!(
    UpdateUnitBody,
    UpdateUnitRequest,
    "label, version ; usage, description, floorArea et volume facultatifs, mesures en chaînes"
);

/// Le corps d'un archivage, d'une réactivation ou d'un effacement.
#[derive(Debug, Deserialize)]
pub struct VersionRequest {
    pub version: i32,
}

impl_validation_extractor!(VersionBody, VersionRequest, "version");

/// Un immeuble rendu.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingResponse {
    pub id: i64,
    pub name: String,
    pub address: Option<String>,
    pub active: bool,
    /// Tous ses objets, archivés compris.
    pub unit_count: i64,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Un immeuble et ses objets.
#[derive(Serialize)]
pub struct BuildingDetailResponse {
    #[serde(flatten)]
    pub building: BuildingResponse,
    pub units: Vec<UnitResponse>,
}

/// L'immeuble d'un objet rendu.
#[derive(Serialize)]
pub struct UnitBuilding {
    pub id: i64,
    pub name: String,
    pub active: bool,
}

/// Un objet rendu.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitResponse {
    pub id: i64,
    pub building: UnitBuilding,
    pub label: String,
    pub usage: String,
    pub description: Option<String>,
    pub floor_area: Option<Decimal>,
    pub volume: Option<Decimal>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl From<BuildingWithCount> for BuildingResponse {
    fn from(b: BuildingWithCount) -> Self {
        let f = b.building;
        Self {
            id: f.id,
            name: f.name,
            address: f.address,
            active: f.active,
            unit_count: b.unit_count,
            version: f.version,
            created_at: f.created_at,
            updated_at: f.updated_at,
        }
    }
}

impl From<BuildingUnitWithBuilding> for UnitResponse {
    fn from(u: BuildingUnitWithBuilding) -> Self {
        let f = u.unit;
        Self {
            id: f.id,
            building: UnitBuilding {
                id: f.building_id,
                name: u.building_name,
                active: u.building_active,
            },
            label: f.label,
            usage: f.unit_usage,
            description: f.description,
            floor_area: f.floor_area,
            volume: f.volume,
            active: f.active,
            version: f.version,
            created_at: f.created_at,
            updated_at: f.updated_at,
        }
    }
}

fn building_fields(req: &BuildingRequest) -> Result<BuildingFields, AppError> {
    BuildingFields::new(&req.name, req.address.as_deref()).map_err(AppError::BuildingRule)
}

fn unit_fields(req: &UnitRequest) -> Result<BuildingUnitFields, AppError> {
    BuildingUnitFields::new(
        &req.label,
        req.usage.as_deref(),
        req.description.as_deref(),
        req.floor_area,
        req.volume,
    )
    .map_err(AppError::BuildingRule)
}

// ---------------------------------------------------------------------------
// Immeubles
// ---------------------------------------------------------------------------

/// `GET /api/v1/buildings` — les immeubles, triés par nom ; les archivés avec
/// `includeArchived=true`.
pub async fn list_buildings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<ListBuildingsQuery>, QueryRejection>,
) -> Result<Json<Vec<BuildingResponse>>, AppError> {
    let params = requete(query)?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let rows = buildings::list(&state.pool, company.id, params.include_archived).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

/// `GET /api/v1/buildings/{id}` — l'immeuble et ses objets, archivés compris,
/// triés par libellé.
pub async fn get_building(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<BuildingDetailResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let (building, units) = buildings::find(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    Ok(Json(BuildingDetailResponse {
        building: building.into(),
        units: units.into_iter().map(Into::into).collect(),
    }))
}

/// `POST /api/v1/buildings` — crée un immeuble (`201`).
pub async fn create_building(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    BuildingBody(req): BuildingBody,
) -> Result<(StatusCode, Json<BuildingResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let fields = building_fields(&req)?;
    let created = buildings::create(
        &state.pool,
        Acteur::from(&current_user),
        company.id,
        &fields,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created.into())))
}

/// `PUT /api/v1/buildings/{id}` — modifie un immeuble actif.
pub async fn update_building(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    UpdateBuildingBody(req): UpdateBuildingBody,
) -> Result<Json<BuildingResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let fields = building_fields(&req.fields)?;
    let updated = buildings::update(
        &state.pool,
        Acteur::from(&current_user),
        company.id,
        id,
        req.version,
        &fields,
    )
    .await?;
    Ok(Json(updated.into()))
}

/// `PUT /api/v1/buildings/{id}/archive` — archive un immeuble, sans toucher ses
/// objets.
pub async fn archive_building(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<BuildingResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let b = buildings::set_active(&state.pool, acteur, company.id, id, req.version, false).await?;
    Ok(Json(b.into()))
}

/// `PUT /api/v1/buildings/{id}/reactivate` — réactive un immeuble archivé.
pub async fn reactivate_building(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<BuildingResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let b = buildings::set_active(&state.pool, acteur, company.id, id, req.version, true).await?;
    Ok(Json(b.into()))
}

/// `DELETE /api/v1/buildings/{id}` — efface un immeuble sans objet (`204`) ;
/// rejoué sur interblocage (cf. le dépôt).
pub async fn delete_building(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<StatusCode, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    retry_on_deadlock("buildings::delete", || {
        buildings::delete(&state.pool, acteur, company.id, id, req.version)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------
// Objets
// ---------------------------------------------------------------------------

/// `GET /api/v1/building-units` — tous les objets de la société avec leur
/// immeuble, triés par immeuble puis libellé ; `available=true` : les seuls
/// disponibles.
pub async fn list_units(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<ListUnitsQuery>, QueryRejection>,
) -> Result<Json<Vec<UnitResponse>>, AppError> {
    let params = requete(query)?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let rows = buildings::list_units(&state.pool, company.id, params.available).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

/// `POST /api/v1/buildings/{id}/units` — ajoute un objet à un immeuble actif
/// (`201`).
pub async fn create_unit(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(building_id): Path<i64>,
    UnitBody(req): UnitBody,
) -> Result<(StatusCode, Json<UnitResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let fields = unit_fields(&req)?;
    let created = buildings::create_unit(
        &state.pool,
        Acteur::from(&current_user),
        company.id,
        building_id,
        &fields,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created.into())))
}

/// `PUT /api/v1/building-units/{id}` — modifie un objet actif d'un immeuble
/// actif.
///
/// Rejouée sur interblocage : un nouveau libellé réécrit l'index unique
/// `(building_id, label)`, et la clé étrangère prend alors l'immeuble en
/// partagé **après** l'objet, dans l'ordre inverse de son effacement.
pub async fn update_unit(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    UpdateUnitBody(req): UpdateUnitBody,
) -> Result<Json<UnitResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let fields = unit_fields(&req.fields)?;
    let acteur = Acteur::from(&current_user);
    let updated = retry_on_deadlock("buildings::update_unit", || {
        buildings::update_unit(&state.pool, acteur, company.id, id, req.version, &fields)
    })
    .await?;
    Ok(Json(updated.into()))
}

/// `PUT /api/v1/building-units/{id}/archive` — archive un objet.
pub async fn archive_unit(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<UnitResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let u =
        buildings::set_unit_active(&state.pool, acteur, company.id, id, req.version, false).await?;
    Ok(Json(u.into()))
}

/// `PUT /api/v1/building-units/{id}/reactivate` — réactive un objet archivé d'un
/// immeuble actif.
pub async fn reactivate_unit(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<UnitResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let u =
        buildings::set_unit_active(&state.pool, acteur, company.id, id, req.version, true).await?;
    Ok(Json(u.into()))
}

/// `DELETE /api/v1/building-units/{id}` — efface un objet (`204`) ; rejoué sur
/// interblocage.
pub async fn delete_unit(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<StatusCode, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    retry_on_deadlock("buildings::delete_unit", || {
        buildings::delete_unit(&state.pool, acteur, company.id, id, req.version)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
