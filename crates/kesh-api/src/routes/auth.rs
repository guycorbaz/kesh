//! Handlers HTTP pour `/api/v1/auth/*`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use chrono::{NaiveDateTime, SubsecRound, TimeDelta, Utc};
use kesh_db::entities::{NewAuditLogEntry, NewRefreshToken};
use kesh_db::repositories::{
    audit_log, installation_settings, password_reset_tokens, refresh_tokens, users,
};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::auth::{jwt, password};
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::mail;
use crate::middleware::adresse_client::AdresseClient;
use crate::middleware::auth::CurrentUser;
use crate::routes::api_keys::ensure_not_pat;

/// Story v0172-session (0.17.3, #876, C-v0172s-32) — l'échéance d'inactivité
/// d'une session qui commence ou reprend par un geste de l'utilisateur
/// (connexion, assistant, changement de mot de passe) : `now + N`, N lu en
/// base (`installation_settings`), tronquée à la milliseconde comme la colonne
/// `refresh_tokens.expires_at` — si bien que `idle_exp` (secondes, arrondi
/// vers le bas) se relit à l'identique de la ligne.
pub(crate) struct SessionDeadline {
    /// À écrire dans `refresh_tokens.expires_at`.
    pub expires_at: NaiveDateTime,
    /// La même échéance en secondes Unix, pour la revendication `idle_exp`.
    pub idle_exp: i64,
    /// La durée N (minutes) en vigueur.
    pub minutes: i32,
}

/// Lit N et calcule l'échéance d'une session neuve (cf. [`SessionDeadline`]).
pub(crate) async fn new_session_deadline(state: &AppState) -> Result<SessionDeadline, AppError> {
    let minutes = installation_settings::get(&state.pool)
        .await?
        .session_idle_minutes;
    Ok(idle_deadline(minutes))
}

/// L'échéance d'inactivité d'une session ordinaire : `now + N`.
fn idle_deadline(minutes: i32) -> SessionDeadline {
    // `.trunc_subsecs(3)` (#898, S-A8) : la valeur écrite est alignée sur la
    // précision de `DATETIME(3)` quel que soit le mode d'arrondi du serveur
    // (`TIME_ROUND_FRACTIONAL` arrondirait au lieu de tronquer, et `idle_exp`
    // ne serait plus la seconde de la ligne). Sous le réglage par défaut de
    // MariaDB (troncature), le retirer ne change rien : mutation équivalente.
    let expires_at = (Utc::now() + TimeDelta::minutes(i64::from(minutes)))
        .naive_utc()
        .trunc_subsecs(3);
    SessionDeadline {
        expires_at,
        idle_exp: expires_at.and_utc().timestamp(),
        minutes,
    }
}

/// Story 2067a (S1) — l'échéance **absolue** d'une session « rester connecté » :
/// `now + D` jours, tronquée comme [`idle_deadline`]. `minutes` reste N (la durée
/// d'inactivité réglée, sans objet pour cette session : `idleTimeoutMinutes`
/// est inchangé, C4).
fn remembered_deadline(minutes: i32, days: i32) -> SessionDeadline {
    let expires_at = (Utc::now() + TimeDelta::days(i64::from(days)))
        .naive_utc()
        .trunc_subsecs(3);
    SessionDeadline {
        expires_at,
        idle_exp: expires_at.and_utc().timestamp(),
        minutes,
    }
}

/// Secondes restantes avant `idle_exp` (0 si passée).
pub(crate) fn idle_expires_in(idle_exp: i64) -> i64 {
    idle_exp.saturating_sub(Utc::now().timestamp()).max(0)
}

/// Story 10-5 — construit les 2 cookies HttpOnly d'auth (access + refresh).
///
/// Centralise la création pour login/refresh/change_password (le seul endroit
/// où la logique de scope/durée diverge est logout qui émet des cookies expirés
/// via `build_expired_auth_cookies`).
///
/// - `access` : `Path=/`, `Max-Age=jwt_expiry` (typiquement 15 min)
/// - `refresh` : `Path=/api/v1/auth`, `Max-Age=refresh_token_max_lifetime` (30 jours hard ceiling browser
///   — distinct de l'échéance d'inactivité de la ligne, `expires_at` en base,
///   cf. Pass 3 F-COOKIE-LIFETIME-P3-1 et Story v0172-session)
/// - `.secure(state.config.cookie_secure)` : hotfix v0.1.3 (Issue #136) — par
///   défaut `true` (sécurité maximale, requiert HTTPS côté client). Override
///   via `KESH_COOKIE_SECURE=false` pour les déploiements LAN strict HTTP-only
///   (e.g. domaine RFC 8375 `*.home.arpa` derrière un Traefik en HTTP). Avant
///   v0.1.3 cette logique était `!test_mode` (couplée au mode test E2E), ce
///   qui rendait impossible un déploiement HTTP-only prod sans activer
///   simultanément les endpoints `/api/v1/_test/*` (footgun sécu).
///
/// **Story v011-5** — promu `pub(crate)` pour réutilisation par
/// `routes::setup::create_admin` (le 1er admin créé via web reçoit les mêmes
/// cookies HttpOnly que post-`/login`). Sans cette promotion, le helper
/// serait dupliqué dans setup.rs → risque de dérive sécu (cookies
/// HttpOnly/SameSite=Strict).
pub(crate) fn build_auth_cookies(
    state: &AppState,
    access_token: &str,
    refresh_token: &str,
    remembered_exp: Option<i64>,
) -> (Cookie<'static>, Cookie<'static>) {
    let access = build_access_cookie(state, access_token, state.config.jwt_expiry.num_seconds());

    // Story 2067a (C5, S15) : une session « rester connecté » (`remembered_exp` =
    // son échéance absolue, secondes Unix) vit dans le navigateur jusqu'à cette
    // échéance et pas au-delà ; une session ordinaire garde le plafond de
    // `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`.
    let refresh_max_age = match remembered_exp {
        Some(exp) => idle_expires_in(exp),
        None => state.config.refresh_token_max_lifetime.num_seconds(),
    };
    let refresh = Cookie::build(("kesh_refresh_token", refresh_token.to_string()))
        .http_only(true)
        .secure(state.config.cookie_secure)
        .same_site(SameSite::Strict)
        .path("/api/v1/auth")
        .max_age(time::Duration::seconds(refresh_max_age))
        .build();

    (access, refresh)
}

/// Le cookie d'accès seul, d'âge `max_age_secs` — partagé par
/// [`build_auth_cookies`] et le battement d'activité, qui réémet le jeton
/// d'accès au même `exp` (cookie d'âge `exp − now`).
fn build_access_cookie(state: &AppState, access_token: &str, max_age_secs: i64) -> Cookie<'static> {
    Cookie::build(("kesh_access_token", access_token.to_string()))
        .http_only(true)
        .secure(state.config.cookie_secure)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(time::Duration::seconds(max_age_secs))
        .build()
}

/// Story 10-5 — construit les 2 cookies d'auth expirés (Max-Age=0) pour logout.
/// Browser purge immédiatement à la réception.
///
/// v0.1.3 hotfix — `secure` lit `state.config.cookie_secure` cohérent
/// avec `build_auth_cookies` pour la symétrie. Sans ce match, un browser en
/// HTTP-only LAN ne reconnaîtrait pas les cookies expirés (Secure mismatch)
/// et garderait les cookies de session jusqu'à expiration max-age naturelle.
fn build_expired_auth_cookies(state: &AppState) -> (Cookie<'static>, Cookie<'static>) {
    let access = Cookie::build(("kesh_access_token", ""))
        .http_only(true)
        .secure(state.config.cookie_secure)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(time::Duration::seconds(0))
        .build();

    let refresh = Cookie::build(("kesh_refresh_token", ""))
        .http_only(true)
        .secure(state.config.cookie_secure)
        .same_site(SameSite::Strict)
        .path("/api/v1/auth")
        .max_age(time::Duration::seconds(0))
        .build();

    (access, refresh)
}

/// Annule la transaction `tx` de l'opération `operation` après une erreur, au
/// mieux : l'échec de l'annulation se journalise, et l'erreur que rend l'appelant
/// reste celle de l'étape.
async fn annuler_au_mieux(
    tx: sqlx::Transaction<'_, sqlx::MySql>,
    operation: &'static str,
    user_id: i64,
) {
    if let Err(annulation) = tx.rollback().await {
        tracing::warn!(error = %annulation, user_id, "{operation} tx rollback");
    }
}

// === DTOs ===

/// Corps de la requête `POST /api/v1/auth/login`.
///
/// `Debug` manuel : masque le `password` pour ne jamais le leaker
/// via `tracing::debug!("{:?}", req)`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    /// Story 2067a — demande une session « rester connecté » (absent = `false`).
    /// Ignoré, sans erreur, quand l'Administrateur a coupé la fonction.
    #[serde(default)]
    pub remember_device: bool,
}

impl std::fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginRequest")
            .field("username", &self.username)
            .field("password", &"***")
            .field("remember_device", &self.remember_device)
            .finish()
    }
}

/// Réponse de `POST /api/v1/auth/login`.
///
/// **Attention** : contient `access_token` en clair.
/// NE JAMAIS logger cette structure en entier. Logger uniquement
/// `user_id` et `expires_in` si besoin.
///
/// Story 10-5 (D6) : `user_id`/`username`/`role` permettent au frontend de set
/// directement `_currentUser` sans round-trip `/me` post-login. Les cookies
/// `kesh_access_token`/`kesh_refresh_token` sont émis en parallèle via
/// `Set-Cookie` headers (cf. `build_auth_cookies`).
///
/// Story 113-2 (#2070) : le jeton de renouvellement n'est **jamais** dans ce
/// corps ; il ne voyage que par le cookie `HttpOnly` `kesh_refresh_token`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub access_token: String,
    pub expires_in: i64,
    pub user_id: i64,
    pub username: String,
    pub role: String,
    /// Story v0172-session (#876) — la durée d'inactivité N (minutes).
    pub idle_timeout_minutes: i32,
    /// Story v0172-session (#876) — secondes restantes avant l'échéance
    /// d'inactivité de la session (`N × 60` à la connexion) ; pour une session
    /// « rester connecté », jusqu'à son échéance absolue.
    pub idle_expires_in: Option<i64>,
    /// Story 2067a — la session est-elle « rester connecté » ? `false` si la
    /// fonction est coupée, même quand le client l'a demandée.
    pub remember_device: bool,
}

/// Corps de `POST /api/v1/auth/logout`.
///
/// Story 10-5 (T2.3) : `refresh_token` rendu optionnel — le handler logout
/// lit le token en priorité depuis le cookie `kesh_refresh_token` (Path=/api/v1/auth)
/// et fallback sur le body si le cookie est absent (rétro-compat 3 tests
/// les tests `logout_*` de `auth_e2e.rs` qui envoient `refreshToken` dans body JSON).
///
/// `Debug` manuel : masque le `refresh_token`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoutRequest {
    pub refresh_token: Option<String>,
}

impl std::fmt::Debug for LogoutRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LogoutRequest")
            .field("refresh_token", &"***")
            .finish()
    }
}

/// Ce que la transaction de la connexion a écrit
/// ([`ouvrir_la_session_en_transaction`]), et le compte tel qu'elle l'a lu.
struct SessionOuverte {
    user: kesh_db::entities::User,
    remember: bool,
    remember_device_days: i32,
    deadline: SessionDeadline,
    access_token: String,
    refresh_token: String,
}

/// Les écritures de la connexion, dans la transaction de [`login`] (Story 113-6b,
/// #958), dans l'ordre de la règle commune ([`refresh`]) : le réglage, lu et
/// retenu ; le compte, lu et retenu ; la session.
///
/// `verifie` est le compte dont le mot de passe vient d'être vérifié. Rend
/// `Ok(None)` pour un refus — le compte n'existe plus, est désactivé, ou son mot de
/// passe n'est plus celui qui a été vérifié : l'appelant annule la transaction et
/// rend 401. Une erreur de la base est rendue avec le nom de l'étape.
async fn ouvrir_la_session_en_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    state: &AppState,
    verifie: &kesh_db::entities::User,
    remember_device: bool,
) -> Result<Option<SessionOuverte>, AppError> {
    // Story 2067a — « rester connecté » : demandé **et** fonction activée. La
    // session marquée porte l'échéance absolue `now + D` (`expires_at` de la ligne
    // et `idle_exp` du jeton, que le middleware refuse strictement) ; sinon,
    // `now + N`. Fonction coupée : la demande est ignorée, sans erreur (un écran
    // ouvert avant la coupure ne doit pas bloquer la connexion).
    let settings = installation_settings::get_shared_in_tx(tx)
        .await
        .map_err(|e| AppError::Internal(format!("login settings: {e}")))?;
    let remember = remember_device && settings.remember_device_enabled;

    // Le compte, relu dans la transaction : toujours là, actif, et son mot de
    // passe est encore celui qu'Argon2 vient de vérifier (même contrôle que le
    // changement de mot de passe, Story 113-3).
    let user = match users::lock_by_id_shared_in_tx(tx, verifie.id)
        .await
        .map_err(|e| AppError::Internal(format!("login account: {e}")))?
    {
        Some(u) if u.active && u.password_hash == verifie.password_hash => u,
        Some(_) | None => return Ok(None),
    };

    let deadline = if remember {
        remembered_deadline(settings.session_idle_minutes, settings.remember_device_days)
    } else {
        idle_deadline(settings.session_idle_minutes)
    };
    let refresh_token = uuid::Uuid::new_v4().to_string();
    // La ligne de renouvellement porte l'échéance d'inactivité (ou absolue).
    refresh_tokens::create_in_tx(
        tx,
        NewRefreshToken {
            user_id: user.id,
            token: refresh_token.clone(),
            expires_at: deadline.expires_at,
            remember_device: remember,
        },
    )
    .await
    .map_err(|e| AppError::Internal(format!("login create: {e}")))?;

    // JWT (Story 6.2 : company_id ; Story v0172-session : la même échéance,
    // `idle_exp`).
    let access_token = jwt::encode_session(
        user.id,
        user.role,
        user.company_id,
        state.config.jwt_secret_bytes(),
        state.config.jwt_expiry,
        deadline.idle_exp,
        remember,
    )?;

    Ok(Some(SessionOuverte {
        user,
        remember,
        remember_device_days: settings.remember_device_days,
        deadline,
        access_token,
        refresh_token,
    }))
}

// === Handlers ===

/// `POST /api/v1/auth/login`
///
/// Flow (story 1.6 : rate limiter + sliding expiry + spawn_blocking Argon2) :
/// 1. Validation : rejet si username/password vide (400).
/// 2. Une place pour l'essai (`RateLimiter::enter`), par adresse de client
///    ([`AdresseClient`]) : 429 si l'adresse est bloquée ou si trop d'essais y
///    sont en cours.
/// 3. Lookup de l'utilisateur via `users::find_by_username`.
/// 4. Vérification (`password::verifier_avec_place`), la même que le compte
///    existe, soit désactivé ou soit inconnu ; si mismatch, l'échec se compte et
///    401 générique. Juste, la place se rend aussitôt.
/// 5. **La session s'ouvre d'un bloc** (Story 113-6b, #958) : une seule
///    transaction lit le réglage « rester connecté », relit le compte et le
///    retient, crée la ligne de renouvellement (UUID v4) et encode le JWT HS256.
///    C'est la règle commune des sessions, décrite à [`refresh`]. Compte absent,
///    désactivé, ou dont le mot de passe n'est plus celui de l'étape 4 : 401
///    générique, compté par le limiteur comme à l'étape 4.
/// 6. Après le commit : entrée du journal d'une connexion marquée, remise à zéro
///    du limiteur, cours de change, cookies.
/// 7. Retourne `{accessToken, expiresIn, …}`, qui décrit le compte relu à
///    l'étape 5 ; le jeton de renouvellement ne part que dans le cookie
///    `kesh_refresh_token` (story 113-2, #2070).
///
/// **Erreur de la base** — `500 INTERNAL_ERROR`, aucun cookie : la transaction est
/// annulée, aucune session. Seule exception, la réponse de la base au commit qui se
/// perd : la session peut exister, mais personne n'en a le jeton ; refaire la
/// demande est sans danger. Pour une erreur dans la transaction, le journal du serveur nomme l'opération et
/// son étape (`login settings`, `login account`, `login create`, `login tx …`). La
/// demande n'est pas rejouée par le serveur.
pub async fn login(
    State(state): State<AppState>,
    client: AdresseClient,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<LoginResponse>), AppError> {
    let AdresseClient { adresse: ip, cle } = client;

    // Step 1 : validation
    // Username trimé pour la comparaison (patch #8) — évite qu'un user
    // qui tape accidentellement "alice " (trailing space) reçoive un
    // 401 sans comprendre pourquoi. La collation utf8mb4_unicode_ci
    // de la DB est déjà case-insensitive, mais le whitespace doit être
    // géré explicitement côté application.
    //
    // Password : on NE trim PAS (un password peut légitimement commencer
    // ou finir par un espace — byte-exact semantics). Mais on rejette un
    // password composé EXCLUSIVEMENT de whitespace, pour symétrie avec le
    // username et pour fermer un side-channel d'énumération (patch V2) :
    // sans cette vérification, un password `"   "` passe `is_empty()` et
    // atteint le verify Argon2, permettant de distinguer les codes de
    // retour entre `password=""` (400) et `password="   "` (401).
    let username = req.username.trim();
    let password_all_whitespace =
        !req.password.is_empty() && req.password.chars().all(char::is_whitespace);
    if username.is_empty() || req.password.is_empty() || password_all_whitespace {
        return Err(AppError::Validation(
            "username and password must be non-empty and non-whitespace".into(),
        ));
    }

    // Step 2 : une place pour cet essai. Lâchée en route (erreur, demande
    // abandonnée), elle se rend sans compter d'échec.
    let place = state.rate_limiter.enter(cle).map_err(|reject| {
        tracing::warn!(ip = %ip, "rate limit triggered");
        AppError::RateLimited {
            retry_after: reject.retry_after_secs,
        }
    })?;

    // Step 3 : lookup. Un compte désactivé se traite comme un nom inconnu.
    let compte = users::find_by_username(&state.pool, username)
        .await?
        .filter(|u| u.active);

    // Step 4 : verify Argon2id, par le même chemin que le compte existe ou non.
    // ⚠️ Aucun `await` entre le verdict et le compte de l'échec.
    let empreinte = compte.as_ref().map(|u| u.password_hash.clone());
    let (place, juste) =
        password::verifier_avec_place(place, req.password.clone(), empreinte).await?;
    let user = match compte {
        Some(u) if juste => u,
        autre => {
            place.fail(autre.map(|u| u.id));
            tracing::info!(ip = %ip, "rate limit: failed attempt");
            return Err(AppError::InvalidCredentials);
        }
    };
    // La vérification est finie : la place se rend avant la transaction.
    drop(place);

    // Step 5 : la session, d'un bloc (Story 113-6b, #958) — réglage, compte
    // relu, ligne de renouvellement et jeton d'accès dans une seule transaction.
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("login tx begin: {e}")))?;
    let ouverte =
        match ouvrir_la_session_en_transaction(&mut tx, &state, &user, req.remember_device).await {
            Ok(Some(ouverte)) => ouverte,
            Ok(None) => {
                tx.rollback()
                    .await
                    .map_err(|e| AppError::Internal(format!("login tx rollback: {e}")))?;
                state.rate_limiter.record_failure(cle, Some(user.id));
                tracing::info!(ip = %ip, "rate limit: failed attempt (account changed)");
                return Err(AppError::InvalidCredentials);
            }
            Err(e) => {
                annuler_au_mieux(tx, "login", user.id).await;
                return Err(e);
            }
        };
    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("login tx commit: {e}")))?;
    // Tout ce qui suit décrit le compte relu dans la transaction.
    let SessionOuverte {
        user,
        remember,
        remember_device_days,
        deadline,
        access_token,
        refresh_token,
    } = ouverte;

    // Story 2067a (C7) — la connexion marquée s'inscrit au journal, **au mieux** :
    // la ligne de session existe déjà, un échec de l'audit se journalise sans
    // fermer la porte (angle mort A-3).
    if remember {
        tracer_connexion_marquee(&state, user.id, remember_device_days).await;
    }

    // Rate limiter : une connexion réussie efface les échecs de son compte.
    state.rate_limiter.forget_failures_of(cle, user.id);

    tracing::info!(user_id = user.id, "login success");

    // Story 37-2 (AC-4) — tâche détachée, jamais attendue : la connexion ne
    // dépend jamais de la source des cours (rien en KESH_TEST_MODE).
    let _ = crate::exchange_rates::declencher_a_la_connexion(&state, user.company_id);

    // Story 10-5 — émettre les 2 cookies HttpOnly (access + refresh).
    let (access_cookie, refresh_cookie) = build_auth_cookies(
        &state,
        &access_token,
        &refresh_token,
        remember.then_some(deadline.idle_exp),
    );
    let jar = jar.add(access_cookie).add(refresh_cookie);

    Ok((
        jar,
        Json(LoginResponse {
            access_token,
            expires_in: state.config.jwt_expiry.num_seconds(),
            user_id: user.id,
            username: user.username,
            role: format!("{:?}", user.role),
            idle_timeout_minutes: deadline.minutes,
            idle_expires_in: Some(idle_expires_in(deadline.idle_exp)),
            remember_device: remember,
        }),
    ))
}

/// Les écritures de la déconnexion, dans la transaction de [`logout`] (Story
/// 113-6b, #958), dans l'ordre de la règle commune ([`refresh`]) : le compte,
/// retenu en écriture ; la session présentée, fermée ; et, si son jeton était déjà
/// renouvelé, toutes les sessions du compte.
///
/// Rend le nombre de sessions fermées. Un compte absent n'arrête rien. Une erreur
/// de la base est rendue avec le nom de l'étape.
async fn fermer_la_session_en_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    token: &kesh_db::entities::RefreshToken,
) -> Result<u64, AppError> {
    users::lock_by_id_in_tx(tx, token.user_id)
        .await
        .map_err(|e| AppError::Internal(format!("logout account: {e}")))?;
    if refresh_tokens::revoke_session_in_tx(tx, token, "logout")
        .await
        .map_err(|e| AppError::Internal(format!("logout revoke: {e}")))?
    {
        return Ok(1);
    }
    // La session était déjà fermée : c'est le motif lu ici, dans la transaction,
    // qui décide.
    let motif = refresh_tokens::revoked_reason_in_tx(tx, token)
        .await
        .map_err(|e| AppError::Internal(format!("logout reason: {e}")))?
        .flatten();
    if motif.as_deref() != Some("rotation") {
        return Ok(0);
    }
    let fermees = refresh_tokens::revoke_all_for_user_in_tx(tx, token.user_id, "logout")
        .await
        .map_err(|e| AppError::Internal(format!("logout revoke all: {e}")))?;
    tracing::warn!(
        user_id = token.user_id,
        sessions_revoked = fermees,
        "logout with an already renewed token, revoking all sessions"
    );
    Ok(fermees)
}

/// `POST /api/v1/auth/logout`
///
/// Ferme la session du jeton de renouvellement présenté (cookie, puis corps).
/// Idempotent : un jeton déjà révoqué, échu ou inconnu, ou absent, rend aussi 204.
/// N'exige PAS de JWT valide — un client avec un access_token expiré doit
/// pouvoir invalider sa session.
///
/// **La déconnexion s'écrit d'un bloc** (Story 113-6b, #958), sous la règle commune
/// des sessions, décrite à [`refresh`] : une transaction retient le compte, puis
/// ferme la session. **Un jeton déjà renouvelé ferme toutes les sessions du
/// compte**, quel que soit l'âge du renouvellement ; un jeton d'une session fermée
/// autrement ne ferme rien.
///
/// **Erreur de la base** — `500 INTERNAL_ERROR`, aucun cookie expiré : la
/// transaction est annulée, rien n'a changé. Seule exception, la réponse de la base
/// au commit qui se perd : la déconnexion peut être faite ; refaire la demande est
/// sans danger. Le journal du serveur nomme l'opération et son étape (`logout find
/// token`, `logout account`, `logout revoke`, `logout reason`, `logout revoke all`,
/// `logout tx …`). La demande n'est pas rejouée par le serveur.
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
    body: Option<Json<LogoutRequest>>,
) -> Result<impl IntoResponse, AppError> {
    // Story 10-5 (T2.3) : lire refresh_token en priorité depuis le cookie,
    // fallback sur le body (compat tests historiques `auth_e2e.rs:606,647,677`).
    let cookie_rt = jar.get("kesh_refresh_token").map(|c| c.value().to_string());
    let body_rt = body.and_then(|Json(req)| req.refresh_token);
    let rt = cookie_rt.or(body_rt);

    if let Some(rt) = rt {
        // Cette lecture ne sert qu'à trouver la session et son compte.
        let token = refresh_tokens::find_by_token_include_revoked(&state.pool, &rt)
            .await
            .map_err(|e| AppError::Internal(format!("logout find token: {e}")))?;
        let fermees = match token {
            Some(token) => {
                let mut tx = state
                    .pool
                    .begin()
                    .await
                    .map_err(|e| AppError::Internal(format!("logout tx begin: {e}")))?;
                let fermees = match fermer_la_session_en_transaction(&mut tx, &token).await {
                    Ok(fermees) => fermees,
                    Err(e) => {
                        annuler_au_mieux(tx, "logout", token.user_id).await;
                        return Err(e);
                    }
                };
                tx.commit()
                    .await
                    .map_err(|e| AppError::Internal(format!("logout tx commit: {e}")))?;
                fermees
            }
            None => 0,
        };
        tracing::info!(sessions_revoked = fermees, "logout");
    } else {
        tracing::info!("logout without token (no cookie, no body)");
    }

    // Émettre cookies expirés (Max-Age=0) pour invalidation browser immédiate.
    let (access_expired, refresh_expired) = build_expired_auth_cookies(&state);
    let jar = jar.add(access_expired).add(refresh_expired);

    Ok((jar, StatusCode::NO_CONTENT))
}

// === Story 1.6 : refresh & change_password ===

/// Corps de la requête `POST /api/v1/auth/refresh`.
///
/// Story 10-5 (T2.2) : `refresh_token` rendu optionnel — le handler refresh
/// lit le token en priorité depuis le cookie `kesh_refresh_token` et
/// fallback sur le body si le cookie est absent (rétro-compat tests historiques).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshRequest {
    pub refresh_token: Option<String>,
}

impl std::fmt::Debug for RefreshRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RefreshRequest")
            .field("refresh_token", &"***")
            .finish()
    }
}

/// Réponse de `POST /api/v1/auth/refresh` et de `PUT /api/v1/auth/password`.
///
/// Story 113-2 (#2070) : le jeton de renouvellement neuf n'est **jamais** dans
/// ce corps ; il ne voyage que par le cookie `HttpOnly` `kesh_refresh_token`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshResponse {
    pub access_token: String,
    pub expires_in: i64,
    /// Story v0172-session (#876) — la durée d'inactivité N (minutes).
    pub idle_timeout_minutes: i32,
    /// Story v0172-session (#876) — secondes restantes avant l'échéance
    /// d'inactivité de la session.
    pub idle_expires_in: Option<i64>,
    /// Story 2067a — la session est-elle « rester connecté » ? (recopié de la
    /// ligne renouvelée ; toujours `false` après un changement de mot de passe).
    pub remember_device: bool,
}

/// Story v0172-session (#876, C-v0172s-17) — fenêtre de grâce d'une rotation :
/// un jeton tourné depuis moins de 30 secondes, présenté de nouveau (deux
/// onglets qui renouvellent ensemble), rend 401 sans révocation générale.
const ROTATION_GRACE_SECS: i64 = 30;

/// Ce que la transaction du renouvellement a écrit ([`renouveler_en_transaction`]).
struct SessionRenouvelee {
    user_id: i64,
    /// La durée d'inactivité N (minutes) en vigueur.
    idle_minutes: i32,
    new_refresh_token: String,
    access_token: String,
}

/// Les écritures du renouvellement, dans la transaction de [`refresh`] (Story
/// 113-6a, #958), dans l'ordre de la règle commune : le réglage, lu et retenu
/// (Story 113-6b) ; le compte, lu et retenu ; la session présentée, révoquée ; la
/// session neuve ; le jeton d'accès, encodé depuis le compte lu ici.
///
/// Rend `Ok(Err(motif))` pour un refus (compte supprimé ou désactivé, session
/// qui n'est plus à renouveler) : l'appelant annule la transaction et rend 401.
/// Une erreur de la base est rendue avec le nom de l'étape.
///
/// ⚠️ Cette transaction n'écrit jamais `users` : elle ne fait que le retenir en
/// lecture partagée.
async fn renouveler_en_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    state: &AppState,
    token: &kesh_db::entities::RefreshToken,
) -> Result<Result<SessionRenouvelee, &'static str>, AppError> {
    // Step 6 : le réglage, **avant** le compte (Story 113-6b, #958) et **avant**
    // la rotation (#898, S-E5). Seul N sert ici : une session marquée que la
    // coupure de « rester connecté » a fermée est refusée à la rotation.
    let idle_minutes = installation_settings::get_shared_in_tx(tx)
        .await
        .map_err(|e| AppError::Internal(format!("refresh settings: {e}")))?
        .session_idle_minutes;

    // Step 7 : le compte, lu dans la transaction — actif, et son rôle actuel.
    let user = match users::lock_by_id_shared_in_tx(tx, token.user_id)
        .await
        .map_err(|e| AppError::Internal(format!("refresh account: {e}")))?
    {
        Some(u) => u,
        None => {
            tracing::warn!(user_id = token.user_id, "refresh for deleted user");
            return Ok(Err("user deleted"));
        }
    };
    if !user.active {
        tracing::warn!(user_id = user.id, "refresh for inactive user");
        return Ok(Err("user inactive"));
    }

    // Step 8 : révoquer l'ancien token (rotation), désigné par l'identifiant de
    // la ligne lue. Sans effet, la session a été fermée ou renouvelée depuis la
    // lecture du jeton : refus simple.
    if !refresh_tokens::revoke_session_in_tx(tx, token, "rotation")
        .await
        .map_err(|e| AppError::Internal(format!("refresh rotation: {e}")))?
    {
        tracing::info!(user_id = user.id, "refresh for a session no longer active");
        return Ok(Err("token no longer active"));
    }

    // Step 9 : créer nouveau refresh_token + JWT — Story v0172-session (#876,
    // C-v0172s-32) : le renouvellement n'est PAS une activité, il ne prolonge
    // rien. La ligne neuve RECOPIE l'échéance d'inactivité de l'ancienne, et le
    // jeton neuf la porte (`idle_exp`) ; seul le battement la prolonge.
    let new_refresh_token = uuid::Uuid::new_v4().to_string();
    refresh_tokens::create_in_tx(
        tx,
        NewRefreshToken {
            user_id: user.id,
            token: new_refresh_token.clone(),
            expires_at: token.expires_at,
            // Story 2067a (S5) : la marque se recopie comme l'échéance — jamais
            // recalculée, c'est ce qui rend l'échéance absolue.
            remember_device: token.remember_device,
        },
    )
    .await
    .map_err(|e| AppError::Internal(format!("refresh create: {e}")))?;

    let access_token = jwt::encode_session(
        user.id,
        user.role,
        user.company_id,
        state.config.jwt_secret_bytes(),
        state.config.jwt_expiry,
        token.expires_at.and_utc().timestamp(),
        token.remember_device,
    )?;

    Ok(Ok(SessionRenouvelee {
        user_id: user.id,
        idle_minutes,
        new_refresh_token,
        access_token,
    }))
}

/// Les deux premières étapes de la transaction du rejeu (Story 113-6a, #958) :
/// retenir le compte, puis fermer ses sessions. Rend le nombre de sessions
/// vivantes fermées. Chaque erreur nomme son étape ; l'appelant annule la
/// transaction.
async fn fermer_les_sessions_du_rejeu(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: i64,
) -> Result<u64, AppError> {
    users::lock_by_id_in_tx(tx, user_id)
        .await
        .map_err(|e| AppError::Internal(format!("refresh replay account: {e}")))?;
    refresh_tokens::revoke_all_for_user_counting_live_in_tx(tx, user_id, "theft_detected")
        .await
        .map_err(|e| AppError::Internal(format!("refresh replay revoke: {e}")))
}

/// `POST /api/v1/auth/refresh`
///
/// Rotation du jeton de renouvellement, avec détection du rejeu d'un jeton déjà
/// renouvelé (story 1.6, Task 3.3).
///
/// **Le renouvellement s'écrit d'un bloc** (Story 113-6a, #958). Le jeton se lit
/// d'abord, sur le pool ; puis **une seule transaction** lit le réglage et le
/// retient ([`installation_settings::get_shared_in_tx`], Story 113-6b), lit le
/// compte et le retient ([`users::lock_by_id_shared_in_tx`]), révoque la session
/// présentée, crée la session neuve et encode le jeton d'accès — le rôle et la
/// société viennent de la ligne lue dans la transaction. Les cookies ne se posent
/// qu'après le commit.
///
/// **La règle commune** : une transaction qui crée ou ferme des sessions d'un
/// compte retient d'abord le compte, puis écrit `refresh_tokens`. Qui ouvre une
/// session qui peut être « rester connecté » (connexion, renouvellement) retient,
/// en lecture partagée, le réglage puis le compte. Qui ferme des sessions du
/// compte le retient en écriture : déconnexion, changement et réinitialisation du
/// mot de passe, désactivation, rejeu d'un jeton déjà renouvelé. La coupure de
/// « rester connecté » retient de même le réglage en écriture.
///
/// **Refus** — `401 INVALID_REFRESH_TOKEN`, sans cookie, sans session neuve :
/// jeton absent, inconnu, échu, déjà renouvelé ou d'une session fermée, compte
/// désactivé ou supprimé. Un refus décidé dans la transaction l'annule par un
/// `ROLLBACK` explicite.
///
/// **Erreur de la base** — `500 INTERNAL_ERROR` : la transaction est annulée,
/// rien n'a changé (la session présentée se renouvelle encore), aucun cookie. Seule
/// exception, la réponse de la base au commit qui se perd : le renouvellement peut
/// être fait. Refaire la demande **aussitôt** rend alors 401 ; plus de
/// [`ROTATION_GRACE_SECS`] secondes après ce renouvellement, c'est le rejeu d'un
/// jeton déjà renouvelé, qui ferme toutes les sessions du compte. Le délai court
/// depuis le renouvellement, non depuis le 500 : le client le compte depuis l'envoi
/// de sa première demande.
/// Pour une erreur **dans la transaction**, le journal du serveur nomme
/// l'opération et son étape (`refresh settings`, `refresh account`,
/// `refresh rotation`, `refresh create`, `refresh tx …`, `refresh replay …`) ; une
/// erreur hors de la transaction, sur le pool (lectures qui la précèdent, repli du
/// rejeu), est journalisée comme toute erreur de la base. La demande n'est pas
/// rejouée par le serveur.
pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
    body: Option<Json<RefreshRequest>>,
) -> Result<(CookieJar, Json<RefreshResponse>), AppError> {
    // Story 10-5 (T2.2) : lire refresh_token cookie-first, fallback body.
    let cookie_rt = jar.get("kesh_refresh_token").map(|c| c.value().to_string());
    let body_rt = body.and_then(|Json(req)| req.refresh_token);
    let refresh_token_input = cookie_rt.or(body_rt).ok_or_else(|| {
        AppError::InvalidRefreshToken("missing refresh_token (no cookie, no body)".into())
    })?;

    // Step 1 : chercher le token (actif OU révoqué)
    let token_opt =
        refresh_tokens::find_by_token_include_revoked(&state.pool, &refresh_token_input).await?;

    let token = match token_opt {
        Some(t) => t,
        None => {
            tracing::warn!("refresh with unknown token");
            return Err(AppError::InvalidRefreshToken("unknown token".into()));
        }
    };

    // Step 2-4 : vérifier si révoqué
    if token.revoked_at.is_some() {
        if token.revoked_reason.as_deref() == Some("rotation") {
            // Story v0172-session (#876, C-v0172s-17) — grâce de rotation :
            // deux onglets qui renouvellent avec le même jeton à quelques
            // secondes d'intervalle. Mesurée à l'horloge de la base, celle
            // qui a écrit `revoked_at`.
            if refresh_tokens::was_rotated_within(
                &state.pool,
                &refresh_token_input,
                ROTATION_GRACE_SECS,
            )
            .await?
            {
                tracing::info!(
                    user_id = token.user_id,
                    "refresh with a just-rotated token (grace), no mass revoke"
                );
                return Err(AppError::InvalidRefreshToken("token just rotated".into()));
            }
            // Détection de vol : révocation de toutes les sessions de l'utilisateur
            // et entrée au journal, dans une seule transaction (Story 113-3, #958).
            //
            // L'entrée (Story 33-7, #435, C-e334-12) ne s'écrit que si une session
            // vivante a été fermée : le jeton rejoué garde son motif `rotation`,
            // chaque rejeu suivant repasse ici, et cette route est publique. L'auteur
            // écrit est le titulaire de la session, l'auteur du rejeu étant inconnu
            // de Kesh. Si l'entrée seule est refusée, la transaction s'annule et la
            // révocation se refait seule sur le pool : le 401 et la fermeture des
            // sessions ne dépendent pas de l'entrée, et seul le journal du serveur
            // garde alors la trace du refus.
            //
            // Story 113-6a (#958) — la règle commune : la transaction retient le
            // compte avant d'écrire `refresh_tokens`. Un compte absent n'arrête
            // rien : il n'a pas de session à fermer.
            let mut tx = state
                .pool
                .begin()
                .await
                .map_err(|e| AppError::Internal(format!("refresh replay tx begin: {e}")))?;
            let vivantes = match fermer_les_sessions_du_rejeu(&mut tx, token.user_id).await {
                Ok(vivantes) => vivantes,
                Err(e) => {
                    // Annulation explicite, comme pour le renouvellement ;
                    // l'erreur rendue reste celle de l'étape.
                    annuler_au_mieux(tx, "refresh replay", token.user_id).await;
                    return Err(e);
                }
            };
            let entree = if vivantes > 0 {
                tracer_vol_de_jeton(&mut tx, token.user_id, vivantes).await
            } else {
                Ok(())
            };
            match entree {
                Ok(()) => tx
                    .commit()
                    .await
                    .map_err(|e| AppError::Internal(format!("refresh replay tx commit: {e}")))?,
                Err(e) => {
                    tracing::warn!(
                        error = ?e,
                        user_id = token.user_id,
                        "audit auth.session_theft_detected non enregistré"
                    );
                    annuler_au_mieux(tx, "refresh replay", token.user_id).await;
                    refresh_tokens::revoke_all_for_user_counting_live(
                        &state.pool,
                        token.user_id,
                        "theft_detected",
                    )
                    .await?;
                }
            }
            tracing::warn!(
                user_id = token.user_id,
                live_sessions_revoked = vivantes,
                "token replay detected, revoking all sessions"
            );
            return Err(AppError::InvalidRefreshToken(
                "token replay detected".into(),
            ));
        }
        // Révoqué par logout, password_change, etc. → 401 simple
        return Err(AppError::InvalidRefreshToken("token revoked".into()));
    }

    // Step 5 : vérifier expiration — `<=`, aligné sur le middleware
    // (`now >= idle_exp` refuse) : l'échéance elle-même est passée (#898, S-E6).
    let now = Utc::now().naive_utc();
    if token.expires_at <= now {
        return Err(AppError::InvalidRefreshToken("token expired".into()));
    }

    // Steps 6 à 9, d'un bloc (Story 113-6a, #958) : le réglage, le compte, la
    // rotation, la session neuve et le jeton d'accès, dans une seule transaction.
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("refresh tx begin: {e}")))?;
    let renouvelee = match renouveler_en_transaction(&mut tx, &state, &token).await {
        Ok(Ok(renouvelee)) => renouvelee,
        Ok(Err(refus)) => {
            tx.rollback()
                .await
                .map_err(|e| AppError::Internal(format!("refresh tx rollback: {e}")))?;
            return Err(AppError::InvalidRefreshToken(refus.into()));
        }
        Err(e) => {
            annuler_au_mieux(tx, "refresh", token.user_id).await;
            return Err(e);
        }
    };
    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("refresh tx commit: {e}")))?;
    let SessionRenouvelee {
        user_id,
        idle_minutes,
        new_refresh_token,
        access_token,
    } = renouvelee;
    let idle_exp = token.expires_at.and_utc().timestamp();

    tracing::info!(user_id = user_id, "refresh successful");

    // Story 10-5 — émettre 2 nouveaux cookies (rotation access + refresh).
    let (access_cookie, refresh_cookie) = build_auth_cookies(
        &state,
        &access_token,
        &new_refresh_token,
        token.remember_device.then_some(idle_exp),
    );
    let jar = jar.add(access_cookie).add(refresh_cookie);

    Ok((
        jar,
        Json(RefreshResponse {
            access_token,
            expires_in: state.config.jwt_expiry.num_seconds(),
            idle_timeout_minutes: idle_minutes,
            idle_expires_in: Some(idle_expires_in(idle_exp)),
            remember_device: token.remember_device,
        }),
    ))
}

// --- Change password ---

/// Corps de `PUT /api/v1/auth/password`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

impl std::fmt::Debug for ChangePasswordRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChangePasswordRequest")
            .field("current_password", &"***")
            .field("new_password", &"***")
            .finish()
    }
}

/// Story 33-7 (#435) — l'entrée `auth.session_theft_detected`, écrite dans la
/// transaction de la révocation de masse (`refresh`, Story 113-3) ; une erreur
/// remonte à l'appelant, qui annule la transaction et refait la révocation seule.
async fn tracer_vol_de_jeton(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: i64,
    revoked_sessions: u64,
) -> Result<(), kesh_db::errors::DbError> {
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::user(
            user_id,
            "auth.session_theft_detected",
            "user",
            user_id,
            Some(serde_json::json!({ "revoked_sessions": revoked_sessions })),
        ),
    )
    .await?;
    Ok(())
}

/// Période (secondes) pendant laquelle une seule entrée `auth.remember_device_login`
/// s'écrit par utilisateur : une heure (décision de Guy du 2026-12-12).
const REMEMBER_LOGIN_AUDIT_WINDOW_SECS: i64 = 3600;

/// Story 2067a (C7) — l'entrée `auth.remember_device_login` d'une connexion marquée,
/// **au mieux** : écrite après la création de la ligne de session, dans sa propre
/// transaction ; un échec se journalise (`tracing::warn!`) sans faire échouer la
/// connexion ni défaire la session. Détails : le D en
/// vigueur, jamais l'adresse IP ni le jeton.
///
/// **Une entrée par utilisateur et par heure** (décision de Guy du 2026-12-12) :
/// si une entrée de cette action existe déjà pour lui dans les 60 dernières minutes,
/// on n'en écrit pas d'autre, sans quoi un titulaire de compte pourrait grossir à
/// volonté un journal append-only. La session marquée, elle, est créée normalement.
/// Le contrôle est lui aussi « au mieux » : un échec de lecture se journalise et
/// l'entrée s'écrit.
async fn tracer_connexion_marquee(state: &AppState, user_id: i64, days: i32) {
    match audit_log::exists_recent_for_user(
        &state.pool,
        user_id,
        "auth.remember_device_login",
        REMEMBER_LOGIN_AUDIT_WINDOW_SECS,
    )
    .await
    {
        Ok(true) => return,
        Ok(false) => {}
        Err(e) => {
            tracing::warn!(error = ?e, user_id, "contrôle de la fenêtre d'audit auth.remember_device_login impossible");
        }
    }
    let result = async {
        let mut tx = state
            .pool
            .begin()
            .await
            .map_err(kesh_db::errors::map_db_error)?;
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::user(
                user_id,
                "auth.remember_device_login",
                "user",
                user_id,
                Some(serde_json::json!({ "days": days })),
            ),
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = result {
        tracing::warn!(error = ?e, user_id, "audit auth.remember_device_login non enregistré");
    }
}

/// `PUT /api/v1/auth/password`
///
/// Changement de mot de passe par l'utilisateur authentifié.
/// Séquence : verify current → hash new → puis, dans une seule transaction (Story
/// 113-3, #958), update DB, audit, revoke all et session neuve → cookies.
/// Un compte inactif, ou dont le mot de passe a changé depuis la vérification, est
/// refusé (`401 UNAUTHENTICATED`), contrôle fait dans la transaction.
///
/// Les essais du mot de passe courant ont leur propre limite, par utilisateur et
/// par adresse (`429 RATE_LIMITED`), aux réglages de la connexion ; un mot de
/// passe courant juste efface les échecs.
///
/// Story 33-7 (C-e334-27) — une clé d'API qui connaît le mot de passe courant ne le
/// change pas : la route lui rendrait un cookie de session et un jeton neufs. Le corps
/// s'extrait en `Result`, jugé **après** ce refus (patron d'[`activity`], #899) : une
/// clé reçoit donc le 403 même avec un corps illisible. Une clé `read` est arrêtée
/// avant, par le middleware (`API_KEY_READ_ONLY`).
pub async fn change_password(
    State(state): State<AppState>,
    axum::Extension(current_user): axum::Extension<CurrentUser>,
    client: AdresseClient,
    jar: CookieJar,
    body: Result<Json<ChangePasswordRequest>, axum::extract::rejection::JsonRejection>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if current_user.api_key_id.is_some() {
        return AppError::ApiKeyOperationForbidden.into_response();
    }
    let Json(req) = match body {
        Ok(b) => b,
        Err(rejet) => return rejet.into_response(),
    };
    change_password_with(state, current_user, client, jar, req)
        .await
        .into_response()
}

/// Le changement, une fois la clé d'API écartée et le corps lu ([`change_password`]).
async fn change_password_with(
    state: AppState,
    current_user: CurrentUser,
    client: AdresseClient,
    jar: CookieJar,
    req: ChangePasswordRequest,
) -> Result<(CookieJar, Json<RefreshResponse>), AppError> {
    let AdresseClient { adresse: ip, cle } = client;

    // Validation du nouveau mot de passe (politique configurable — story 1.7)
    password::validate_password(&req.new_password, state.config.password_min_length)?;

    // Une place pour cet essai (même règle qu'à la connexion).
    let cle_essais = (current_user.user_id, cle);
    let place = state
        .rate_limiter_password_change
        .enter(cle_essais)
        .map_err(|reject| {
            tracing::warn!(user_id = current_user.user_id, ip = %ip, "change-password: rate limit triggered");
            AppError::RateLimited {
                retry_after: reject.retry_after_secs,
            }
        })?;

    // Charger le user pour vérifier le mot de passe courant
    let user = match users::find_by_id(&state.pool, current_user.user_id).await? {
        Some(u) => u,
        None => return Err(AppError::Internal("user not found after auth".into())),
    };

    // Step 1 : vérifier le mot de passe courant (timing-safe). ⚠️ Aucun `await`
    // entre le verdict et le compte de l'échec.
    let (place, juste) = password::verifier_avec_place(
        place,
        req.current_password.clone(),
        Some(user.password_hash.clone()),
    )
    .await?;
    if !juste {
        place.fail(Some(user.id));
        return Err(AppError::InvalidCredentials);
    }
    // Les refus qui suivent ne sont plus des échecs de mot de passe.
    drop(place);
    state
        .rate_limiter_password_change
        .forget_failures_of(cle_essais, user.id);

    // Step 2 : hasher le nouveau mot de passe
    let new_hash = password::hash_password_async(req.new_password.clone()).await?;

    // Step 2-bis : lire N **avant** d'écrire (#898, S-E5), hors de la transaction.
    // L'échéance vaut `now + N` à quelques millisecondes près de la création de la
    // ligne (étape 5).
    let deadline = new_session_deadline(&state).await?;

    // Steps 3 à 5, d'un bloc (Story 113-3, #958) : le mot de passe, l'entrée
    // d'audit (Story 33-7, #435 : un mot de passe ne change pas sans laisser sa
    // trace ; l'acteur est une session, une clé d'API étant refusée en tête ; aucun
    // secret, aucun détail), la révocation de toutes les sessions de l'utilisateur
    // et la session neuve s'écrivent dans une seule transaction. Le jeton d'accès
    // s'encode avant le commit : une étape qui échoue annule tout, l'ancien mot de
    // passe vaut et les sessions restent ouvertes.
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("change-password tx begin: {e}")))?;
    // L'écriture porte ses conditions
    // (`users::update_password_if_active_and_unchanged_in_tx`). Aucune ligne
    // écrite : refus, et la transaction est abandonnée.
    if !users::update_password_if_active_and_unchanged_in_tx(
        &mut tx,
        user.id,
        &user.password_hash,
        &new_hash,
    )
    .await?
    {
        return Err(AppError::Unauthenticated(
            "change-password: compte inactif ou mot de passe changé entre-temps".into(),
        ));
    }
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(user.id, "auth.password_changed", "user", user.id, None),
    )
    .await?;

    // Step 4 : révoquer tous les refresh_tokens, dans la transaction.
    let revoked_count =
        refresh_tokens::revoke_all_for_user_in_tx(&mut tx, user.id, "password_change").await?;

    // Step 5 : créer nouveau refresh_token + JWT — Story v0172-session : un
    // geste de l'utilisateur, la session repart à `now + N`.
    let new_refresh_token = uuid::Uuid::new_v4().to_string();

    refresh_tokens::create_in_tx(
        &mut tx,
        NewRefreshToken {
            user_id: user.id,
            token: new_refresh_token.clone(),
            expires_at: deadline.expires_at,
            // Story 2067a (Q4, S6) : après un changement de mot de passe, la
            // session neuve est **ordinaire**.
            remember_device: false,
        },
    )
    .await?;

    let access_token = jwt::encode_session(
        user.id,
        user.role,
        user.company_id,
        state.config.jwt_secret_bytes(),
        state.config.jwt_expiry,
        deadline.idle_exp,
        false,
    )?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("change-password tx commit: {e}")))?;
    tracing::info!(
        user_id = user.id,
        revoked_count = revoked_count,
        "password changed"
    );

    // Story 10-5 (T2.4 Pass 3 F-EXPIRES-IN-CHANGE-PASSWORD-P3-15) — émettre
    // les 2 nouveaux cookies (rotation post-change_password) pour ne pas
    // laisser le user sur l'ancien cookie expiré qui causerait une
    // déconnexion silencieuse au prochain refresh.
    let (access_cookie, refresh_cookie) =
        build_auth_cookies(&state, &access_token, &new_refresh_token, None);
    let jar = jar.add(access_cookie).add(refresh_cookie);

    Ok((
        jar,
        Json(RefreshResponse {
            access_token,
            expires_in: state.config.jwt_expiry.num_seconds(),
            idle_timeout_minutes: deadline.minutes,
            idle_expires_in: Some(idle_expires_in(deadline.idle_exp)),
            remember_device: false,
        }),
    ))
}

// --- Story v0172-session (0.17.3, #876) : le battement d'activité ---

/// Corps de `POST /api/v1/auth/activity` : l'âge de la dernière activité de
/// l'utilisateur au moment de l'envoi, mesuré par le navigateur.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityRequest {
    /// Millisecondes écoulées depuis la dernière activité (entier ≥ 0).
    pub idle_ms: u64,
}

impl_validation_extractor!(
    ActivityBody,
    ActivityRequest,
    "idleMs : entier positif ou nul (millisecondes)"
);

/// Réponse du battement : N et les secondes restantes avant l'échéance.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityResponse {
    pub idle_timeout_minutes: i32,
    pub idle_expires_in: i64,
}

/// `POST /api/v1/auth/activity` — Story v0172-session (#876, C-v0172s-33).
///
/// Prolonge l'échéance d'inactivité de **cette** session (la ligne que
/// désigne le cookie de renouvellement, reçu puisque la route est sous
/// `/api/v1/auth/`) : `échéance = now − âge + N`, l'âge étant borné à
/// `[0, N]`. Une lecture de la session, puis une écriture qui la désigne par son
/// identifiant (Story 113-6b, #958) ; aucune rotation, aucun jeton de
/// renouvellement émis — deux onglets qui battent ensemble ne déclenchent rien.
///
/// Le jeton d'accès est réémis avec les mêmes `sub`, `role`, `company_id` et
/// **le même `exp`** que celui présenté (le battement ne prolonge ni la
/// fenêtre d'un rôle périmé, ni le rythme des renouvellements), et le nouvel
/// `idle_exp`. Si `exp` est déjà passé (jeton présenté dans la tolérance de
/// 60 s), aucun cookie d'accès n'est posé — un `Max-Age` nul le supprimerait —
/// et le prochain appel passera par le renouvellement.
///
/// Refus, dans cet ordre (revue de code P1, S-B4/S-E8 ; ordre corrigé à la
/// 0.17.4, #899 S2-E2) : clé d'API ⇒ 403 ; corps illisible ⇒ 400
/// `VALIDATION_ERROR` ; cookie absent, ligne d'un autre utilisateur, révoquée
/// ou échue — y compris entre la lecture et l'écriture — ⇒ 401. Le corps est extrait en `Result` et ne se juge **qu'après**
/// `ensure_not_pat`, si bien qu'une clé d'API reçoit 403 même avec un corps
/// illisible ; il se juge **avant** le cookie, si bien qu'une session au corps
/// illisible et sans cookie reçoit 400.
pub async fn activity(
    State(state): State<AppState>,
    axum::Extension(current_user): axum::Extension<CurrentUser>,
    jar: CookieJar,
    body: Result<ActivityBody, axum::response::Response>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if let Err(e) = ensure_not_pat(&current_user) {
        return e.into_response();
    }
    let ActivityBody(req) = match body {
        Ok(b) => b,
        Err(rejet) => return rejet,
    };
    activity_with(state, current_user, jar, req)
        .await
        .into_response()
}

/// Le refus du battement dont le cookie ne désigne pas une session vivante du
/// compte.
fn sans_session_vivante() -> AppError {
    AppError::Unauthenticated("activity: no live session for this refresh cookie".into())
}

/// Le battement, une fois la clé d'API écartée et le corps lu ([`activity`]).
async fn activity_with(
    state: AppState,
    current_user: CurrentUser,
    jar: CookieJar,
    req: ActivityRequest,
) -> Result<(CookieJar, Json<ActivityResponse>), AppError> {
    let refresh_token = jar
        .get("kesh_refresh_token")
        .map(|c| c.value().to_string())
        .ok_or_else(|| AppError::Unauthenticated("activity: missing refresh cookie".into()))?;

    let minutes = installation_settings::get(&state.pool)
        .await?
        .session_idle_minutes;
    let now = Utc::now();

    // Story 2067a (S7) — une session « rester connecté » n'est jamais écrite par
    // le battement : la décision se lit sur la **ligne** du cookie (par jeton et
    // par `user_id`, jugée à l'horloge du serveur, `Utc::now`, comme les
    // échéances de session), non sur la revendication du jeton. Ligne marquée
    // vivante ⇒ aucune écriture, 200 avec le temps restant jusqu'à l'échéance
    // absolue, jeton non réémis. Ligne absente, révoquée, échue ou d'un autre
    // utilisateur ⇒ 401.
    let row = refresh_tokens::find_active_for_user_by_token(
        &state.pool,
        &refresh_token,
        current_user.user_id,
        now.naive_utc(),
    )
    .await?
    .ok_or_else(sans_session_vivante)?;
    if row.remember_device {
        return Ok((
            jar,
            Json(ActivityResponse {
                idle_timeout_minutes: minutes,
                idle_expires_in: idle_expires_in(row.expires_at.and_utc().timestamp()),
            }),
        ));
    }

    let window_ms = u64::try_from(minutes).unwrap_or(0) * 60_000;
    let idle_ms = req.idle_ms.min(window_ms);
    // `.trunc_subsecs(3)` : même garde que `new_session_deadline` (#898, S-A8 —
    // serveur réglé en `TIME_ROUND_FRACTIONAL` ; mutation équivalente sous le
    // réglage par défaut).
    let deadline = (now - TimeDelta::milliseconds(i64::try_from(idle_ms).unwrap_or(i64::MAX))
        + TimeDelta::minutes(i64::from(minutes)))
    .naive_utc()
    .trunc_subsecs(3);

    // La session a pu être fermée ou renouvelée depuis la lecture : même refus.
    let written =
        refresh_tokens::set_idle_deadline(&state.pool, &row, deadline, now.naive_utc()).await?;
    if !written {
        return Err(sans_session_vivante());
    }
    let idle_exp = deadline.and_utc().timestamp();

    let remaining = current_user.exp.saturating_sub(now.timestamp());
    let jar = if remaining > 0 {
        let token = jwt::encode_session_claims(
            &jwt::SessionClaims {
                claims: jwt::Claims {
                    sub: current_user.user_id.to_string(),
                    role: current_user.role.as_str().to_owned(),
                    company_id: current_user.company_id,
                    iat: now.timestamp(),
                    exp: current_user.exp,
                },
                idle_exp: Some(idle_exp),
                // Ligne ordinaire (les lignes marquées sont sorties plus haut).
                remember: false,
            },
            state.config.jwt_secret_bytes(),
        )?;
        jar.add(build_access_cookie(&state, &token, remaining))
    } else {
        jar
    };

    Ok((
        jar,
        Json(ActivityResponse {
            idle_timeout_minutes: minutes,
            idle_expires_in: idle_expires_in(idle_exp),
        }),
    ))
}

// === Story 10-5 — GET /api/v1/auth/me ===

/// Réponse de `GET /api/v1/auth/me`.
///
/// Story 10-5 (T4.1) : permet au frontend de restaurer l'état utilisateur
/// (`authState.currentUser`) au boot via `hydrate()` sans avoir besoin de
/// décoder le JWT (qui est inaccessible côté JS, stocké en cookie HttpOnly).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeResponse {
    pub user_id: i64,
    pub username: String,
    pub role: String,
    /// Secondes restantes avant expiration du JWT (calculé depuis claims.exp).
    pub expires_in: i64,
    /// Story v0172-session (#876) — la durée d'inactivité N (minutes).
    pub idle_timeout_minutes: i32,
    /// Story v0172-session (#876) — secondes restantes avant l'échéance
    /// d'inactivité (`idle_exp` du jeton), `null` pour un jeton qui n'en porte
    /// pas (émis avant la 0.17.3).
    pub idle_expires_in: Option<i64>,
    /// Story 2067a — la session est-elle « rester connecté » (revendication
    /// `remember` du jeton) ? Alors `idle_expires_in` va jusqu'à l'échéance absolue.
    pub remember_device: bool,
}

/// `GET /api/v1/auth/me`
///
/// Retourne l'identité de l'utilisateur authentifié (via cookie ou Bearer header,
/// résolu par `require_auth` middleware). Nécessaire post-Story 10-5 pour que le
/// frontend puisse restaurer son state auth après navigation/reload sans pouvoir
/// décoder le JWT (HttpOnly cookie inaccessible JS).
pub async fn me(
    State(state): State<AppState>,
    axum::Extension(current_user): axum::Extension<CurrentUser>,
) -> Result<Json<MeResponse>, AppError> {
    let user = users::find_by_id(&state.pool, current_user.user_id)
        .await?
        .ok_or_else(|| AppError::Internal("current user not found in DB".into()))?;

    let now_secs = chrono::Utc::now().timestamp();
    // CR Pass 3 ECH3-L3 : `saturating_sub` protège contre un `exp` théoriquement
    // négatif extrême (`i64::MIN`) qui produirait un panic en debug build sur la
    // soustraction native. `.max(0)` reste nécessaire pour clamper les expirations
    // déjà passées (cas normal d'un token expiré).
    let expires_in = current_user.exp.saturating_sub(now_secs).max(0);
    let idle_timeout_minutes = installation_settings::get(&state.pool)
        .await?
        .session_idle_minutes;

    Ok(Json(MeResponse {
        user_id: user.id,
        username: user.username,
        role: format!("{:?}", user.role),
        expires_in,
        idle_timeout_minutes,
        idle_expires_in: current_user.idle_exp.map(idle_expires_in),
        remember_device: current_user.remember,
    }))
}

// === Story 17-4c — Recovery self-service (forgot-password / reset-password) ===

/// Corps de `POST /api/v1/auth/forgot-password`.
///
/// `identifier` = username OU email (DC6 : un `@` aiguille vers `find_by_email`,
/// sinon `find_by_username`). Pas de secret ici, mais on garde un `Debug` sobre
/// par cohérence (l'identifiant n'est pas confidentiel, on l'affiche en clair).
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ForgotPasswordRequest {
    pub identifier: String,
}

/// Corps de `POST /api/v1/auth/reset-password`.
///
/// `Debug` manuel : masque **`token`** ET **`new_password`** (calque
/// `ChangePasswordRequest`) — ne jamais leaker le secret ni le token brut via
/// `tracing::debug!("{:?}", req)`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordRequest {
    pub token: String,
    pub new_password: String,
}

impl std::fmt::Debug for ResetPasswordRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResetPasswordRequest")
            .field("token", &"***")
            .field("new_password", &"***")
            .finish()
    }
}

/// Applique le rate-limit recovery (DC5) : check + record **atomiques** sous un
/// seul verrou ([`crate::middleware::rate_limit::RateLimiter::check_and_record`],
/// P8 — jamais `reset`).
///
/// Sémantique always-200 du flux forgot-password : le record inconditionnel est
/// le SEUL incrément du compteur — sans lui, le check serait inerte (catch P3
/// Opus F1). Chaque requête recovery (succès ou non) consomme un slot ; au 5e
/// slot dans la fenêtre, le client ([`AdresseClient`]) est bloqué 30 min.
fn enforce_recovery_rate_limit(state: &AppState, client: AdresseClient) -> Result<(), AppError> {
    let AdresseClient { adresse: ip, cle } = client;
    if let Err(reject) = state.rate_limiter_recovery.check_and_record(cle) {
        tracing::warn!(ip = %ip, "recovery rate limit triggered");
        return Err(AppError::RateLimited {
            retry_after: reject.retry_after_secs,
        });
    }
    Ok(())
}

/// `POST /api/v1/auth/forgot-password` (public, gated `forgot_password_enabled`).
///
/// Anti-énumération (DC4) : retourne **TOUJOURS `200`** corps générique, que le
/// compte existe ou non. Flux :
/// 0. Rate-limit recovery (DC5, check + record inconditionnel).
/// 1. **TOUT** le travail dépendant de l'identifiant — lookup DC6 compris —
///    part dans une tâche détachée `tokio::spawn` (cf.
///    [`process_forgot_password_request`]). Le handler ne touche JAMAIS la DB :
///    la réponse `200` a un timing strictement constant (Pass 1 P1 avait
///    détaché les écritures ; Pass 2 BH2-M6 détache aussi le lookup, dont la
///    latence présent-vs-absent restait observable).
/// 2. Toujours `200`.
pub async fn forgot_password(
    State(state): State<AppState>,
    client: AdresseClient,
    Json(req): Json<ForgotPasswordRequest>,
) -> Result<StatusCode, AppError> {
    enforce_recovery_rate_limit(&state, client)?;

    let identifier = req.identifier.trim().to_string();

    // Pass 2 ECH2-L1 — identifiant vide après trim : no-op silencieux (200
    // anti-énum), sans spawn ni DB. Évite `find_by_username("")` qui matcherait
    // un éventuel username vide legacy pathologique.
    if !identifier.is_empty() {
        let task_state = state.clone();
        tokio::spawn(async move {
            process_forgot_password_request(task_state, identifier).await;
        });
    }

    // DC4 — toujours `200`, aucun signal existant/inexistant.
    Ok(StatusCode::OK)
}

/// Lookup DC6 + traitement du match de `forgot_password`, en **tâche détachée**.
///
/// Pass 2 BH2-M6 : le lookup lui-même est ici (et plus dans le handler) — le
/// handler répond sans aucun accès DB, timing constant absolu. Les erreurs de
/// lookup sont loggées, jamais propagées (le 200 est déjà parti).
///
/// DC6 — un identifiant contenant `@` est traité comme un email (non-unique →
/// exactement 1 match actif requis), sinon comme un username (UNIQUE, ≤ 1).
/// Note (Pass 2 BH2-M3) : `find_by_username` ne filtre PAS `active` — un match
/// username inactif arrive jusqu'à [`process_forgot_password_match`], qui
/// l'audite avec `recoverable: false` et n'envoie rien. Côté email, le filtre
/// `retain(active)` s'applique AVANT le comptage « exactement 1 » (P4) pour
/// qu'un doublon désactivé ne prive pas le compte actif du recovery.
async fn process_forgot_password_request(state: AppState, identifier: String) {
    let (matched_user, identifier_kind) = if identifier.contains('@') {
        match users::find_by_email(&state.pool, &identifier).await {
            Ok(mut candidates) => {
                // P4 — seuls les comptes ACTIFS comptent pour « exactement 1 ».
                candidates.retain(|u| u.active);
                let user = if candidates.len() == 1 {
                    Some(candidates.remove(0))
                } else {
                    // Pass 3 BH3 (LOW) — > 1 actifs sur le même email : ces
                    // comptes sont privés du recovery self-service (anti-énum
                    // oblige, no-op client) ; signal SERVEUR pour le diagnostic
                    // admin. 0 actif → no-op normal, pas de log.
                    if candidates.len() > 1 {
                        tracing::warn!(
                            match_count = candidates.len(),
                            "forgot-password: email partagé par plusieurs comptes actifs — recovery self-service impossible pour ces comptes"
                        );
                    }
                    None
                };
                (user, "email")
            }
            Err(e) => {
                tracing::error!(error = %e, "forgot-password: échec lookup email (non-fatal)");
                return;
            }
        }
    } else {
        match users::find_by_username(&state.pool, &identifier).await {
            Ok(user) => (user, "username"),
            Err(e) => {
                tracing::error!(error = %e, "forgot-password: échec lookup username (non-fatal)");
                return;
            }
        }
    };

    if let Some(user) = matched_user {
        process_forgot_password_match(state, user, identifier_kind).await;
    }
}

/// Travail post-match de `forgot_password`, exécuté en **tâche détachée** (P1).
///
/// Tourne après que le `200` générique soit parti : aucune erreur n'est
/// propagée (loggée seulement), aucun timing n'est observable côté client (DC4).
/// Ordre :
/// 1. Audit `auth.password_reset_requested` — écrit pour **tout** match (AC12),
///    y compris non-recouvrable (inactif / sans email) : c'est précisément la
///    demande qu'un admin veut voir. `details_json.recoverable` porte l'issue.
/// 2. Si recouvrable (actif + email + `public_base_url`) : invalidation des
///    tokens pendants, création du nouveau token (hash seul, DC3), envoi email.
///
/// On ne logge JAMAIS `reset_url` ni le token brut — au plus `user_id`.
async fn process_forgot_password_match(
    state: AppState,
    user: kesh_db::entities::User,
    identifier_kind: &'static str,
) {
    let email = user.email.clone().filter(|e| !e.trim().is_empty());
    let recoverable = user.active && email.is_some();

    // 1. Audit du match — `NewAuditLogEntry::user` (pas de CurrentUser pré-auth).
    // Best-effort : un échec d'audit ne doit pas empêcher l'envoi du lien.
    match state.pool.begin().await {
        Ok(mut tx) => {
            let insert = audit_log::insert_in_tx(
                &mut tx,
                NewAuditLogEntry::user(
                    user.id,
                    "auth.password_reset_requested",
                    "user",
                    user.id,
                    Some(serde_json::json!({
                        "identifier_kind": identifier_kind,
                        "recoverable": recoverable,
                    })),
                ),
            )
            .await;
            match insert {
                Ok(_) => {
                    if let Err(e) = tx.commit().await {
                        tracing::error!(user_id = user.id, error = %e, "forgot-password: échec commit audit (non-fatal)");
                    }
                }
                Err(e) => {
                    tracing::error!(user_id = user.id, error = %e, "forgot-password: échec insert audit (non-fatal)");
                }
            }
        }
        Err(e) => {
            tracing::error!(user_id = user.id, error = %e, "forgot-password: échec begin tx audit (non-fatal)");
        }
    }

    // 2. Compte non-recouvrable par ce flux (fallback break-glass #121) — déjà
    // audité ci-dessus avec `recoverable: false`.
    if !user.active {
        tracing::info!(
            user_id = user.id,
            "forgot-password: compte inactif — non-recouvrable par ce flux"
        );
        return;
    }
    let Some(email) = email else {
        tracing::info!(
            user_id = user.id,
            "forgot-password: compte sans email — non-recouvrable par ce flux"
        );
        return;
    };
    // Résolution de la base AVANT toute création de token : ne jamais laisser en
    // DB un token impossible à envoyer. `public_base_url` est garanti `Some`
    // non-vide par le fail-fast boot quand le feature est activé — branche
    // défensive (pas d'`unwrap`).
    let Some(base) = state.config.public_base_url.clone() else {
        tracing::error!(
            user_id = user.id,
            "forgot-password: public_base_url absent malgré feature activé — envoi sauté"
        );
        return;
    };

    // DC3 — token base62 sans préfixe ; seul le SHA-256 est persisté.
    let (token_clear, token_hash) = crate::auth::api_key::generate_reset_token();
    let expires_at = (chrono::Utc::now()
        + chrono::TimeDelta::minutes(mail::PASSWORD_RESET_TTL_MINUTES))
    .naive_utc();

    // Anti-accumulation **best-effort** (P9) : invalidate + create ne sont pas
    // transactionnels — deux requêtes concurrentes peuvent laisser deux tokens
    // valides (les deux emails partent vers la même boîte du même user, impact
    // nul). L'invariant « au plus 1 token pendant » ne tient qu'en régime
    // non-concurrent ; un échec de purge ne casse pas le flux.
    if let Err(e) = password_reset_tokens::invalidate_all_for_user(&state.pool, user.id).await {
        tracing::warn!(user_id = user.id, error = %e, "forgot-password: échec invalidate tokens pendants (non-fatal)");
    }

    // Stocke le hash AVANT l'envoi (le token doit exister en DB quand
    // l'utilisateur clique le lien). Échec loggé seulement : pas d'email envoyé,
    // l'utilisateur retentera (anti-oracle 500, P1).
    if let Err(e) =
        password_reset_tokens::create(&state.pool, user.id, &token_hash, expires_at).await
    {
        tracing::error!(user_id = user.id, error = %e, "forgot-password: échec création token — pas d'email envoyé (non-fatal)");
        return;
    }

    let reset_url = format!("{base}/reset-password?token={token_clear}");
    if let Err(e) = state
        .mailer
        .send_password_reset(&email, &reset_url, state.config.locale)
        .await
    {
        tracing::error!(user_id = user.id, error = %e, "forgot-password: envoi email échoué (non-fatal)");
    }
}

/// Réponse minimale de `POST /api/v1/auth/reset-password`.
#[derive(Debug, Serialize)]
pub struct ResetPasswordResponse {
    pub status: &'static str,
}

/// `POST /api/v1/auth/reset-password` (public, gated `forgot_password_enabled`).
///
/// Flux :
/// 0. Rate-limit recovery (DC5, check + record inconditionnel).
/// 1. `sha256_hex(token.trim())` → `find_valid_by_hash`. Absent/expiré/utilisé →
///    `400 INVALID_OR_EXPIRED_TOKEN` générique (DC4, anti-fuite).
/// 2. Re-check `user.active` au moment de la consommation (P3) — même `400`.
/// 3. Valide la politique du nouveau mot de passe + hash Argon2id.
/// 4. **Transaction unique** (P2, Story 113-3) : `mark_used_in_tx` (garde TOCTOU —
///    `NotFound` ⇒ même `400`) + `update_password_in_tx` + audit
///    `auth.password_reset_completed` + `revoke_all_for_user_in_tx(_,
///    "password_change")` (raison réutilisée, DC8/AC14 — pas de migration CHECK).
///    Un échec rollback TOUT : le token n'est jamais brûlé sans que le mot de passe
///    ait changé et les sessions aient été fermées ; le même lien sert encore.
/// 5. `200 { "status": "ok" }`.
pub async fn reset_password(
    State(state): State<AppState>,
    client: AdresseClient,
    Json(req): Json<ResetPasswordRequest>,
) -> Result<Json<ResetPasswordResponse>, AppError> {
    enforce_recovery_rate_limit(&state, client)?;

    // 1. Lookup par hash. Les trois cas (inconnu/expiré/utilisé) convergent vers
    // le même `400` générique (DC4). Trim (P6) : les clients mail wrappent les
    // URLs longues — un copier-coller peut embarquer espace/retour-ligne ;
    // l'alphabet base62 étant strictement alphanumérique, le trim est sans
    // ambiguïté.
    let token_hash = crate::auth::api_key::sha256_hex(req.token.trim());
    let token = password_reset_tokens::find_valid_by_hash(&state.pool, &token_hash)
        .await?
        .ok_or(AppError::InvalidOrExpiredToken)?;

    // 2. Re-check de l'état du compte AU MOMENT de la consommation (P3) : un
    // compte désactivé par un admin pendant le TTL du token (gel sécurité) ne
    // doit plus pouvoir muter son état. Même `400` générique (DC4, pas de fuite).
    users::find_by_id(&state.pool, token.user_id)
        .await?
        .filter(|u| u.active)
        .ok_or(AppError::InvalidOrExpiredToken)?;

    // 3. Validation politique mdp + hash (avant toute mutation).
    password::validate_password(&req.new_password, state.config.password_min_length)?;
    let new_hash = password::hash_password_async(req.new_password.clone()).await?;

    // 4. Transaction unique (P2) : mark_used_in_tx (garde TOCTOU `AND used_at IS
    // NULL`, identique sous verrou de ligne InnoDB) + update_password_in_tx
    // (garde rows_affected, bump version) + audit. Un retour anticipé droppe la
    // transaction → rollback : le token reste consommable si le changement de
    // mot de passe n'a pas abouti.
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("reset-password tx begin: {e}")))?;

    if let Err(e) = password_reset_tokens::mark_used_in_tx(&mut tx, token.id).await {
        return match e {
            // Course concurrente / double-consume → même `400` anti-fuite (DC4).
            kesh_db::errors::DbError::NotFound => Err(AppError::InvalidOrExpiredToken),
            other => Err(AppError::Database(other)),
        };
    }

    if let Err(e) = users::update_password_in_tx(&mut tx, token.user_id, &new_hash).await {
        return match e {
            // User supprimé entre le re-check et la tx (ultra-rare) → même `400`
            // générique, cohérent DC4.
            kesh_db::errors::DbError::NotFound => Err(AppError::InvalidOrExpiredToken),
            other => Err(AppError::Database(other)),
        };
    }

    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            token.user_id,
            "auth.password_reset_completed",
            "user",
            token.user_id,
            None,
        ),
    )
    .await?;

    // Révoque tous les refresh tokens du user, dans la même transaction. Raison
    // `"password_change"` réutilisée (DC8/AC14 — le distinguo recovery est porté
    // par `audit_log.action`, pas par `revoked_reason`).
    let count =
        refresh_tokens::revoke_all_for_user_in_tx(&mut tx, token.user_id, "password_change")
            .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("reset-password tx commit: {e}")))?;
    tracing::info!(
        user_id = token.user_id,
        revoked_count = count,
        "password reset completed"
    );

    Ok(Json(ResetPasswordResponse { status: "ok" }))
}

#[cfg(test)]
mod tests {
    use super::{LoginResponse, RefreshResponse};

    /// Les clés sérialisées d'une réponse qui contiennent `refresh`.
    fn cles_refresh(v: &serde_json::Value) -> Vec<String> {
        v.as_object()
            .expect("objet JSON")
            .keys()
            .filter(|k| k.to_ascii_lowercase().contains("refresh"))
            .cloned()
            .collect()
    }

    /// Story 113-2 (#2070, AC7 ; mutations M1, M2) : aucune clé des corps de
    /// connexion et de renouvellement ne contient `refresh` — le jeton de
    /// renouvellement ne voyage que par le cookie. Attrape aussi un champ
    /// rajouté plus tard sous un autre nom.
    #[test]
    fn les_reponses_ne_portent_aucun_jeton_de_renouvellement() {
        let login = serde_json::to_value(LoginResponse {
            access_token: "a".into(),
            expires_in: 900,
            user_id: 1,
            username: "u".into(),
            role: "Admin".into(),
            idle_timeout_minutes: 60,
            idle_expires_in: Some(3600),
            remember_device: false,
        })
        .unwrap();
        assert!(cles_refresh(&login).is_empty(), "LoginResponse : {login}");
        assert!(login.get("accessToken").is_some());

        let refresh = serde_json::to_value(RefreshResponse {
            access_token: "a".into(),
            expires_in: 900,
            idle_timeout_minutes: 60,
            idle_expires_in: Some(3600),
            remember_device: false,
        })
        .unwrap();
        assert!(
            cles_refresh(&refresh).is_empty(),
            "RefreshResponse : {refresh}"
        );
        assert!(refresh.get("accessToken").is_some());
    }
}
