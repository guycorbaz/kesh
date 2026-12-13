//! Routes CRUD des niveaux de rappel (`dunning_levels`) — Epic 21, Story 21-3.
//!
//! Calqué sur `routes/vat.rs` : `Response` sans `company_id`, mutations Admin sous
//! sentinel lock + audit dans la même tx, verrou optimiste. GET ouvert à tous les
//! rôles authentifiés. Bornes frais 0..10'000 (scale 2), délai ≥ 0.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{DunningLevel, NewDunningLevel, UpdateDunningLevel};
use kesh_db::repositories::{audit_log, bank_accounts, company_dunning_settings, dunning_levels};

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::routes::limits::scale_within;

const FEE_MAX: i64 = 10_000;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DunningLevelResponse {
    pub id: i64,
    pub level_number: i16,
    pub delay_days: i32,
    pub fee_amount: Decimal,
    pub version: i32,
}

impl From<DunningLevel> for DunningLevelResponse {
    fn from(l: DunningLevel) -> Self {
        Self {
            id: l.id,
            level_number: l.level_number,
            delay_days: l.delay_days,
            fee_amount: l.fee_amount,
            version: l.version,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDunningLevelBody {
    pub delay_days: i32,
    pub fee_amount: Decimal,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDunningLevelBody {
    pub delay_days: i32,
    pub fee_amount: Decimal,
    pub version: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteDunningLevelBody {
    pub version: i32,
}

/// Plafond technique (5 ans) d'un délai de niveau et de la période de grâce (#949) : il évite
/// qu'une valeur absurde sorte de la plage des dates ; ce n'est pas un délai légal de prescription.
pub(crate) const DELAY_MAX_DAYS: i32 = 1825;

fn validate_delay(delay_days: i32) -> Result<(), AppError> {
    if delay_days < 0 {
        return Err(AppError::Validation(
            "Le délai en jours ne peut être négatif.".into(),
        ));
    }
    if delay_days > DELAY_MAX_DAYS {
        return Err(AppError::Validation(format!(
            "Le délai en jours ne peut dépasser {DELAY_MAX_DAYS}."
        )));
    }
    Ok(())
}

fn validate_fee(fee: &Decimal) -> Result<(), AppError> {
    if *fee < Decimal::ZERO || *fee > Decimal::from(FEE_MAX) {
        return Err(AppError::Validation(format!(
            "Les frais de rappel doivent être compris entre 0 et {FEE_MAX}."
        )));
    }
    if !scale_within(fee, 2) {
        return Err(AppError::Validation(
            "Les frais de rappel ne peuvent avoir plus de 2 décimales.".into(),
        ));
    }
    Ok(())
}

/// `GET /api/v1/dunning-levels` — tous les niveaux (tout rôle authentifié).
pub async fn list_dunning_levels(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<Vec<DunningLevelResponse>>, AppError> {
    let levels = dunning_levels::list_all_by_company(&state.pool, current_user.company_id).await?;
    Ok(Json(levels.into_iter().map(Into::into).collect()))
}

/// `POST /api/v1/dunning-levels` — ajoute un niveau à la suite (Administrateur).
pub async fn create_dunning_level(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(body): Json<CreateDunningLevelBody>,
) -> Result<(StatusCode, Json<DunningLevelResponse>), AppError> {
    validate_delay(body.delay_days)?;
    validate_fee(&body.fee_amount)?;

    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;
    // Story 90-3 (#1876) : des frais exigent un compte de produit des frais utilisable.
    // Un refus abandonne la transaction : ni niveau, ni audit.
    company_dunning_settings::require_fee_account_for_fee(
        &mut tx,
        current_user.company_id,
        body.fee_amount,
    )
    .await?;

    let new = NewDunningLevel {
        company_id: current_user.company_id,
        delay_days: body.delay_days,
        fee_amount: body.fee_amount,
    };
    let created = dunning_levels::create_for_company(&mut tx, &new).await?;

    let details = serde_json::json!({
        "dunning_level_id": created.id,
        "level_number": created.level_number,
        "delay_days": created.delay_days,
        "fee_amount": created.fee_amount.to_string(),
    });
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "dunning_level.created",
            "dunning_level",
            created.id,
            Some(details),
        ),
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("commit tx: {e}")))?;

    Ok((StatusCode::CREATED, Json(created.into())))
}

/// `PUT /api/v1/dunning-levels/{id}` — modifie délai + frais (Administrateur).
pub async fn update_dunning_level(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(body): Json<UpdateDunningLevelBody>,
) -> Result<Json<DunningLevelResponse>, AppError> {
    validate_delay(body.delay_days)?;
    validate_fee(&body.fee_amount)?;

    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;

    let before = dunning_levels::find_by_id_for_company(&mut tx, current_user.company_id, id)
        .await?
        .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))?;

    // Story 90-3 (#1876) — ordre des contrôles : corps (400), verrou, existence (404),
    // version (409), puis frais (400 `DUNNING_FEE_ACCOUNT_REQUIRED`) : le refus des frais
    // ne masque ni un 404 ni un 409. La version se compare ici, car `update_for_company`
    // ne la compare qu'à son tour.
    if before.version != body.version {
        return Err(AppError::Database(
            kesh_db::errors::DbError::OptimisticLockConflict,
        ));
    }
    // Les frais DEMANDÉS sont jugés, non leur variation : un niveau existant à frais dont
    // seul le délai change est refusé tant que le compte manque.
    company_dunning_settings::require_fee_account_for_fee(
        &mut tx,
        current_user.company_id,
        body.fee_amount,
    )
    .await?;

    let fields = UpdateDunningLevel {
        delay_days: body.delay_days,
        fee_amount: body.fee_amount,
    };
    let updated = dunning_levels::update_for_company(
        &mut tx,
        current_user.company_id,
        id,
        &fields,
        body.version,
    )
    .await?;

    let details = serde_json::json!({
        "before": { "delay_days": before.delay_days, "fee_amount": before.fee_amount.to_string(), "version": before.version },
        "after": { "delay_days": updated.delay_days, "fee_amount": updated.fee_amount.to_string(), "version": updated.version },
    });
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "dunning_level.updated",
            "dunning_level",
            id,
            Some(details),
        ),
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("commit tx: {e}")))?;

    Ok(Json(updated.into()))
}

/// `DELETE /api/v1/dunning-levels/{id}` — supprime + renumérote (Administrateur) ; refuse
/// (409 `DUNNING_LEVEL_IN_USE`) tant qu'un modèle ou une facture en cours en dépend (fix-2071).
pub async fn delete_dunning_level(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(body): Json<DeleteDunningLevelBody>,
) -> Result<StatusCode, AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;

    let before = dunning_levels::find_by_id_for_company(&mut tx, current_user.company_id, id)
        .await?
        .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))?;

    // fix-2071 (#2071) — ordre : introuvable, version, dépendances, suppression. La version
    // se contrôle ici, avant le comptage, pour qu'une version périmée rende toujours
    // `OPTIMISTIC_LOCK_CONFLICT` (`delete_and_renumber` la revérifie, sans effet).
    if before.version != body.version {
        return Err(AppError::Database(
            kesh_db::errors::DbError::OptimisticLockConflict,
        ));
    }
    // `M` lu par le pool : créer, modifier et supprimer un niveau prennent tous le verrou
    // sentinelle, que cette transaction tient — aucun niveau ne change d'ici le commit.
    let max_level = dunning_levels::count_for_company(&state.pool, current_user.company_id).await?;
    let dependents = dunning_levels::count_dependents_in_tx(
        &mut tx,
        current_user.company_id,
        before.level_number,
        max_level,
    )
    .await?;
    if dependents.any() {
        // La transaction est abandonnée : rien n'est écrit, pas d'audit.
        return Err(AppError::DunningLevelInUse {
            template_count: dependents.templates,
            invoice_count: dependents.invoices,
        });
    }

    dunning_levels::delete_and_renumber(&mut tx, current_user.company_id, id, body.version).await?;

    let details = serde_json::json!({
        "dunning_level_id": id,
        "level_number": before.level_number,
    });
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "dunning_level.deleted",
            "dunning_level",
            id,
            Some(details),
        ),
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("commit tx: {e}")))?;

    Ok(StatusCode::NO_CONTENT)
}
