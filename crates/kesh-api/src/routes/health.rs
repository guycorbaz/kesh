//! Healthcheck endpoint (`GET /health`).
//!
//! Story 1.2 : réponse 200 si la DB est joignable, 503 sinon. Reste
//! public (pas de JWT requis).
//!
//! Story 1.5 : refactor vers `State<AppState>`. Le pool est désormais
//! toujours présent au démarrage (l'application refuse de démarrer sans
//! DB), donc plus de gestion `Option<MySqlPool>`. Le comportement dégradé
//! 503 reste déclenché uniquement par l'échec du `SELECT 1`.
//!
//! Story 10.3 : shape body alignée sur `{ status, db, version }` consommée
//! par le frontend `apiHealth.pollHealth()` (banner dégradé + auto-recovery)
//! et par le smoke test post-build `release.yml` (epic-10.md). `version` est
//! résolu via `env!("CARGO_PKG_VERSION")`, donc figé à la compilation.
//!
//! #2069 : `passwordMinLength` (entier 8..128, `KESH_PASSWORD_MIN_LENGTH`)
//! rejoint `forgotPasswordEnabled` et `smtpConfigured` dans les DEUX branches :
//! les écrans de saisie d'un mot de passe (`/setup`, utilisateurs, récupération)
//! appliquent la longueur réglée et la disent. Borne basse, la même pour tous
//! les comptes, déjà lisible sans authentification dans le refus de `/setup`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use kesh_db::repositories::installation_settings;
use serde_json::json;

use crate::AppState;

pub async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let version = env!("CARGO_PKG_VERSION");
    // Story 17-4c (DC9) — feature-flag recovery exposé dans les DEUX branches
    // (200/503), indépendant de l'état DB : le frontend (17-4d) conditionne
    // l'affichage du lien « mot de passe oublié ? » sur ce flag.
    let forgot_password_enabled = state.config.forgot_password_enabled;
    // Story 20-3b1 — flag « envoi d'e-mails métier disponible » (config SMTP
    // complète ET mailer réel construit au boot). Même contrat que
    // forgotPasswordEnabled : présent dans les DEUX branches ; le frontend
    // (20-3b2) grise le bouton « Envoyer par e-mail » quand false.
    let smtp_configured = state.smtp_ready;
    // #2069 — longueur minimale des mots de passe, dans les DEUX branches.
    let password_min_length = state.config.password_min_length;
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => {
            // Story 2067a (S18) — la fonction « rester connecté » est-elle
            // activée ? Si la lecture du réglage échoue alors que `SELECT 1`
            // réussit : 200 avec `false` et une alerte, jamais 503 (le 503 ne
            // vient que de l'échec du `SELECT 1`).
            let remember_device_enabled = match installation_settings::get(&state.pool).await {
                Ok(s) => s.remember_device_enabled,
                Err(e) => {
                    tracing::warn!(
                        "Healthcheck : lecture du réglage « rester connecté » échouée: {e:?}"
                    );
                    false
                }
            };
            (
                StatusCode::OK,
                Json(json!({
                    "status": "ok",
                    "db": true,
                    "version": version,
                    "forgotPasswordEnabled": forgot_password_enabled,
                    "passwordMinLength": password_min_length,
                    "rememberDeviceEnabled": remember_device_enabled,
                    "smtpConfigured": smtp_configured,
                })),
            )
        }
        Err(e) => {
            tracing::warn!("Healthcheck DB échoué: {}", e);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "degraded",
                    "db": false,
                    "version": version,
                    "forgotPasswordEnabled": forgot_password_enabled,
                    "passwordMinLength": password_min_length,
                    "rememberDeviceEnabled": false,
                    "smtpConfigured": smtp_configured,
                })),
            )
        }
    }
}
