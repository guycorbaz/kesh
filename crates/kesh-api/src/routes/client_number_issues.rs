//! Story 106-1 (#2049) — `GET /api/v1/admin/client-number-issues` : les fiches
//! de client **actives** dont le numéro se heurte à celui d'une autre fiche
//! active ou dont la forme normalisée dépasse 50 caractères.
//!
//! Administrateur seulement, refusé aux clés d'API (couche `require_not_pat`
//! du bloc `admin_routes`). Lecture seule, relue à chaque appel (rien n'est
//! gardé depuis le démarrage), limitée à la société de l'utilisateur, sans
//! audit (convention des backfills, `kesh-db/src/backfill.rs`). Un contact
//! archivé trop long n'y figure pas (décision de Guy du 2026-12-16).

use axum::extract::State;
use axum::{Extension, Json};
use serde::Serialize;

use kesh_db::backfill::scan_client_numbers;
use kesh_db::errors::map_db_error;

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;

/// Une fiche d'un groupe en collision.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueContact {
    pub id: i64,
    pub client_number: String,
}

/// Un groupe de fiches actives dont les numéros partagent la même forme
/// normalisée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueCollision {
    pub canonical: String,
    pub contacts: Vec<IssueContact>,
}

/// Une fiche active dont la forme normalisée est trop longue.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueOverlong {
    pub contact_id: i64,
    pub client_number: String,
    pub canonical_chars: usize,
}

/// Réponse : `count` est le nombre de **fiches** (membres de tous les groupes
/// en collision plus les fiches trop longues), non de groupes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientNumberIssuesResponse {
    pub count: usize,
    pub collisions: Vec<IssueCollision>,
    pub overlong: Vec<IssueOverlong>,
}

/// `GET /api/v1/admin/client-number-issues`.
pub async fn get_client_number_issues(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<ClientNumberIssuesResponse>, AppError> {
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(map_db_error(e)))?;
    let rapport = scan_client_numbers(&mut conn, Some(current_user.company_id))
        .await
        .map_err(|e| AppError::Database(map_db_error(e)))?;
    let collisions: Vec<IssueCollision> = rapport
        .collisions
        .into_iter()
        .map(|c| IssueCollision {
            canonical: c.canonical,
            contacts: c
                .contacts
                .into_iter()
                .map(|(id, client_number)| IssueContact { id, client_number })
                .collect(),
        })
        .collect();
    let overlong: Vec<IssueOverlong> = rapport
        .overlong
        .into_iter()
        .map(|o| IssueOverlong {
            contact_id: o.contact_id,
            client_number: o.displayed,
            canonical_chars: o.canonical_chars,
        })
        .collect();
    let count = collisions.iter().map(|c| c.contacts.len()).sum::<usize>() + overlong.len();
    Ok(Json(ClientNumberIssuesResponse {
        count,
        collisions,
        overlong,
    }))
}
