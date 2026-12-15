//! Story v0172-session (0.17.3, #876, CR #891) — le réglage de la durée
//! d'inactivité de la session, dans Administration → Paramètres (section
//! Session). Administrateur seul ; refusé aux clés d'API par la couche
//! `require_not_pat` du bloc `admin_routes`.
//!
//! - `GET /api/v1/admin/session-settings` ⇒ `{ sessionIdleMinutes, version,
//!   min, max, rememberDeviceEnabled, rememberDeviceDays, rememberDaysMin,
//!   rememberDaysMax }` (défauts 60, version 0, activée, 30 jours, tant que
//!   rien n'est enregistré) ;
//! - `PUT /api/v1/admin/session-settings` `{ sessionIdleMinutes, version,
//!   rememberDeviceEnabled?, rememberDeviceDays? }` (story 2067a : les deux
//!   derniers champs sont facultatifs, absents = inchangés) —
//!   corps lu par un extracteur qui rend **400 `VALIDATION_ERROR`** sur tout
//!   rejet (jamais le 422 d'Axum) ; hors bornes ⇒ 400, rien d'écrit ; version
//!   périmée ⇒ 409 `OPTIMISTIC_LOCK_CONFLICT` ; sinon 200 et le nouvel état.
//!   Rejouée sur interblocage (1213) : deux premiers enregistrements
//!   simultanés rendent 200 et 409, jamais 500.
//!   L'audit `admin.session_settings_updated` est écrit par le dépôt dans la
//!   même transaction ; une valeur inchangée n'écrit rien. Couper la fonction
//!   « rester connecté » (`rememberDeviceEnabled: true → false`) ferme, dans la
//!   même transaction, les sessions marquées et écrit
//!   `admin.remember_device_disabled`.
//!
//! Une session applique la nouvelle valeur à sa prochaine activité (le
//! battement relit N) ; une session déjà inactive garde son échéance.

use axum::Extension;
use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};

use kesh_db::repositories::installation_settings::{
    self, InstallationSettings, REMEMBER_DAYS_MAX, REMEMBER_DAYS_MIN, SESSION_IDLE_MAX,
    SESSION_IDLE_MIN, SettingsChange,
};

use crate::AppState;
use crate::errors::{AppError, t};
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;

/// Réglage de la durée d'inactivité, avec ses bornes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSettingsResponse {
    pub session_idle_minutes: i32,
    pub version: i32,
    pub min: i32,
    pub max: i32,
    /// Story 2067a — la fonction « rester connecté » est-elle activée ?
    pub remember_device_enabled: bool,
    /// Story 2067a — durée maximale d'une session « rester connecté » (jours).
    pub remember_device_days: i32,
    pub remember_days_min: i32,
    pub remember_days_max: i32,
}

impl From<InstallationSettings> for SessionSettingsResponse {
    fn from(s: InstallationSettings) -> Self {
        Self {
            session_idle_minutes: s.session_idle_minutes,
            version: s.version,
            min: SESSION_IDLE_MIN,
            max: SESSION_IDLE_MAX,
            remember_device_enabled: s.remember_device_enabled,
            remember_device_days: s.remember_device_days,
            remember_days_min: REMEMBER_DAYS_MIN,
            remember_days_max: REMEMBER_DAYS_MAX,
        }
    }
}

/// `GET /api/v1/admin/session-settings`.
pub async fn get_session_settings(
    State(state): State<AppState>,
) -> Result<Json<SessionSettingsResponse>, AppError> {
    Ok(Json(installation_settings::get(&state.pool).await?.into()))
}

/// Corps de `PUT /api/v1/admin/session-settings`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionSettingsRequest {
    pub session_idle_minutes: i32,
    pub version: i32,
    /// Story 2067a — facultatif : absent = inchangé (un client existant n'est pas
    /// rompu).
    #[serde(default)]
    pub remember_device_enabled: Option<bool>,
    /// Story 2067a — facultatif : absent = inchangé.
    #[serde(default)]
    pub remember_device_days: Option<i32>,
}

impl_validation_extractor!(
    UpdateSessionSettingsBody,
    UpdateSessionSettingsRequest,
    "sessionIdleMinutes : entier, version : entier, rememberDeviceEnabled : booléen (facultatif), rememberDeviceDays : entier (facultatif)"
);

/// `PUT /api/v1/admin/session-settings`.
pub async fn update_session_settings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    UpdateSessionSettingsBody(req): UpdateSessionSettingsBody,
) -> Result<Json<SessionSettingsResponse>, AppError> {
    if !installation_settings::is_valid_session_idle_minutes(req.session_idle_minutes) {
        // Le repli égale la valeur fr-CH du catalogue (G9, `textes_coherents.rs`).
        return Err(AppError::Validation(t(
            "admin-session-settings-error-out-of-domain",
            "Durée d'inactivité hors bornes : de 1 minute à 24 heures.",
        )));
    }
    if let Some(days) = req.remember_device_days
        && !installation_settings::is_valid_remember_device_days(days)
    {
        // Le repli égale la valeur fr-CH du catalogue (G9, `textes_coherents.rs`).
        return Err(AppError::Validation(t(
            "admin-session-settings-error-remember-days-out-of-domain",
            "Durée de la session « rester connecté » hors bornes : de 1 à 30 jours.",
        )));
    }
    let change = SettingsChange {
        session_idle_minutes: Some(req.session_idle_minutes),
        remember_device_enabled: req.remember_device_enabled,
        remember_device_days: req.remember_device_days,
    };
    // Revue de code P1 (S-B1/S-E1, choix C-v0172s-59) : deux `PUT` simultanés
    // à version 0 sur table vide prennent chacun le verrou d'intervalle du
    // `SELECT … FOR UPDATE`, puis leurs `INSERT` s'attendent l'un l'autre :
    // InnoDB annule la victime en 1213. Rejouée, elle relit la ligne validée
    // par l'autre et rend le conflit optimiste (409), non un 500.
    // Nom d'opération = la route (patron de `kesh_db::retry` ; #899, S2-B2).
    // Horloge du serveur, comme les échéances de session écrites par `auth.rs`
    // (une seule horloge pour toute la chaîne). L'instant de la coupure se lit
    // une fois, AVANT le rejeu, pour que la fermeture rejouée ne relise pas
    // l'heure ; la coupure compte les sessions vivantes à cet instant.
    let maintenant = chrono::Utc::now().naive_utc();
    let s = kesh_db::retry::retry_on_deadlock("session_settings::update_session_settings", || {
        installation_settings::update_settings(
            &state.pool,
            req.version,
            current_user.user_id,
            change,
            maintenant,
        )
    })
    .await?;
    Ok(Json(s.settings.into()))
}
