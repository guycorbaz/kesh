//! Story 87-4 — `GET /api/v1/vat-calendar?year=` : l'échéancier de la TVA
//! (lecture, tous rôles, clés d'API `read` comprises ; jamais au MCP ; sans
//! trace). Le handler passe les paramètres bruts au service, qui exige d'abord
//! puis valide `year` (règles R2, R6 et R7 de `services/mod.rs`).

use axum::Json;
use axum::extract::{Extension, Query, State};

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::services::acces::ContexteAcces;
use crate::services::echeancier_tva::{self, Echeancier};

/// `GET /api/v1/vat-calendar?year=` (AC-8 à AC-10).
pub async fn get_vat_calendar(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(paires): Query<Vec<(String, String)>>,
) -> Result<Json<Echeancier>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        echeancier_tva::echeancier(&acces, &state.lecture(), &paires).await?,
    ))
}
