//! Tests d'intégration E2E de l'authentification (story 1.5).
//!
//! Chaque test utilise `#[sqlx::test(migrations = "../kesh-db/test-schema")]`
//! pour obtenir une DB propre avec les migrations appliquées. Le helper
//! `spawn_app` construit un routeur Axum via `build_router` puis merge
//! une route de test protégée `/api/v1/_test/me` pour valider l'injection
//! de `CurrentUser` via le middleware.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::{Extension, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::errors::AppError;
use kesh_api::middleware::auth::CurrentUser;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::refresh_tokens::token_digest;
use kesh_db::repositories::{companies, users};
use serde_json::json;
use sqlx::MySqlPool;

mod common;

/// Secret JWT utilisé par tous les tests ≥ 32 bytes.
const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

/// Application de test : serveur Axum bind sur port éphémère + client HTTP.
struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

/// Mot de passe admin explicite pour les tests E2E.
///
/// Volontairement distinct de `"changeme"` (le défaut de dev) et de
/// `"bootstrap-e2e-password"` (celui utilisé par les tests bootstrap E2E)
/// pour éviter toute confusion entre helpers de test et comportement
/// bootstrap réel. Patch V3.
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

/// Construit un `Config` de test sans toucher aux variables d'env.
///
/// Utilise `from_fields_for_test` qui applique désormais (patch #4) les
/// mêmes invariants que `from_env()` via des `assert!`.
fn test_config() -> Config {
    kesh_api::config::Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100, // High threshold for non-rate-limit tests (timing test does 30+ attempts)
        TimeDelta::minutes(30),
        12,
    )
}

/// Config spécifique pour les tests de rate limiting avec seuil bas.
fn test_config_rate_limit(max_attempts: u32, block_secs: i64) -> Config {
    kesh_api::config::Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        max_attempts,
        TimeDelta::seconds(block_secs),
        12,
    )
}

/// Construit un routeur complet (prod + route de test protégée) et lance
/// un serveur éphémère sur 127.0.0.1:0.
async fn spawn_app(pool: MySqlPool) -> TestApp {
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = std::sync::Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state =
        AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n.clone());

    // Sous-routeur de test protégé : route AVANT layer (Axum 0.8 exige
    // qu'il y ait au moins une route quand on applique route_layer).
    let protected_test_router: Router<AppState> = Router::new()
        .route("/api/v1/_test/me", get(test_me_handler))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            kesh_api::middleware::auth::require_auth,
        ));

    // Routeur prod (public) construit via build_router, puis on merge
    // le sous-routeur de test. build_router fait déjà `.with_state(state)`,
    // donc protected_test_router doit être Router<AppState> avant le merge.
    let prod_router = build_router(state.clone(), "nonexistent-static-dir".to_string());
    let app = prod_router.merge(protected_test_router.with_state(state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind should succeed");
    let addr: SocketAddr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });

    // Patch #12 : attendre activement que le serveur accepte des connexions
    // avant de retourner le TestApp. `yield_now` seul ne garantit pas que
    // `axum::serve` a atteint son `accept()`, causant des flakys sous charge
    // CI (connection refused sur le premier reqwest). On boucle sur un
    // connect TCP court avec timeout total de 2 secondes.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server did not become ready within 2s: {e}"),
        }
    }

    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
    }
}

/// Handler de test qui retourne l'identité extraite du middleware.
async fn test_me_handler(
    Extension(user): Extension<CurrentUser>,
    State(_state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    Ok(Json(json!({
        "userId": user.user_id,
        "role": user.role.as_str(),
    })))
}

/// Ensures test company with id=1 exists. Creates if necessary.
async fn ensure_test_company(pool: &MySqlPool) {
    let existing = companies::find_by_id(pool, 1)
        .await
        .expect("find should succeed");
    if existing.is_none() {
        sqlx::query(
            "INSERT INTO companies (id, name, address, org_type, accounting_language, instance_language) \
             VALUES (1, 'Test Company', 'Test Address', 'Independant', 'FR', 'FR')",
        )
        .execute(pool)
        .await
        .expect("company insert should succeed");
    }
}

/// Crée un utilisateur dans la DB pour les besoins du test.
async fn create_user(pool: &MySqlPool, username: &str, password: &str, active: bool) -> i64 {
    create_user_in_company(pool, username, password, active, 1).await
}

/// Crée un utilisateur dans une company spécifique pour les besoins du test.
async fn create_user_in_company(
    pool: &MySqlPool,
    username: &str,
    password: &str,
    active: bool,
    company_id: i64,
) -> i64 {
    ensure_test_company(pool).await;
    let phc = hash_password(password).expect("hash should succeed");
    let user = users::create(
        pool,
        NewUser {
            username: username.to_string(),
            password_hash: phc,
            role: Role::Comptable,
            active,
            company_id,
            email: None,
        },
    )
    .await
    .expect("user create should succeed");
    user.id
}

// =========================================================================
// === Login tests ===
// =========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_success_returns_tokens(pool: MySqlPool) {
    let user_id = create_user(&pool, "alice", "password123", true).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "alice", "password": "password123"}))
        .send()
        .await
        .expect("request should succeed");

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.expect("json body");
    assert!(body["accessToken"].is_string());
    // Story 113-2 (#2070) : le jeton de renouvellement n'est plus dans le corps.
    common::assert_no_refresh_in_body(&body, "login");
    assert_eq!(body["expiresIn"], 900); // 15 min * 60

    // Décoder le JWT pour vérifier le sub
    let token = body["accessToken"].as_str().unwrap();
    let mut validation = jsonwebtoken::Validation::new(Algorithm::HS256);
    validation.leeway = 60;
    validation.required_spec_claims = ["exp", "sub", "iat"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let decoded = jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
        &validation,
    )
    .expect("JWT should decode");
    assert_eq!(decoded.claims.sub, user_id.to_string());
    assert_eq!(decoded.claims.role, "Comptable");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_unknown_username_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "nobody", "password": "whatever"}))
        .send()
        .await
        .expect("request should succeed");

    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.expect("json body");
    assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_wrong_password_returns_401(pool: MySqlPool) {
    create_user(&pool, "bob", "correct-password", true).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "bob", "password": "wrong-password"}))
        .send()
        .await
        .expect("request should succeed");

    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.expect("json body");
    assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_inactive_user_returns_401(pool: MySqlPool) {
    create_user(&pool, "carol", "password123", false).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "carol", "password": "password123"}))
        .send()
        .await
        .expect("request should succeed");

    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.expect("json body");
    assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_empty_fields_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "", "password": ""}))
        .send()
        .await
        .expect("request should succeed");

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.expect("json body");
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// Patch #15 : cas per-field — seul le username vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_empty_username_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "   ", "password": "non-empty"}))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// Patch #15 : cas per-field — seul le password vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_empty_password_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "alice", "password": ""}))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// Patch V2 anti-régression : un password composé UNIQUEMENT de whitespace
/// doit être rejeté avec 400 (symétrie avec le username trim et fermeture
/// du side-channel d'énumération "password vide" vs "password whitespace").
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_whitespace_only_password_returns_400(pool: MySqlPool) {
    create_user(&pool, "alice-v2", "real-password", true).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "alice-v2", "password": "    "}))
        .send()
        .await
        .unwrap();

    assert_eq!(
        resp.status(),
        400,
        "whitespace-only password should be rejected at validation"
    );
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// Patch V2 anti-régression : un password qui COMMENCE ou FINIT par un
/// espace mais contient du contenu non-whitespace doit être accepté
/// (byte-exact semantics préservées).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_password_with_leading_trailing_spaces_is_accepted(pool: MySqlPool) {
    // Créer un user avec un password qui a des espaces autour
    let user_pwd = "  secret  ";
    create_user(&pool, "alice-v2b", user_pwd, true).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "alice-v2b", "password": user_pwd}))
        .send()
        .await
        .unwrap();

    assert_eq!(
        resp.status(),
        200,
        "password with leading/trailing spaces is valid (byte-exact semantics)"
    );
}

/// Patch #8 anti-régression : un username avec whitespace autour (`"alice "`)
/// doit matcher le user `"alice"` en base et fonctionner comme un login normal.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_trims_username_whitespace(pool: MySqlPool) {
    create_user(&pool, "alice", "password123", true).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "  alice  ", "password": "password123"}))
        .send()
        .await
        .unwrap();

    assert_eq!(
        resp.status(),
        200,
        "whitespace-wrapped username should be trimmed and match the user"
    );
}

/// Patch #9 anti-régression : l'en-tête Authorization avec scheme
/// lowercase (`bearer`) doit être accepté (RFC 7235 §2.1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_accepts_lowercase_bearer_scheme(pool: MySqlPool) {
    let user_id = create_user(&pool, "case-insensitive-user", "password123", true).await;
    let app = spawn_app(pool).await;

    let login_resp: serde_json::Value = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "case-insensitive-user", "password": "password123"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = login_resp["accessToken"].as_str().unwrap();

    // Lowercase "bearer"
    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("bearer {}", token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Mixed case "BeArEr"
    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("BeArEr {}", token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["userId"], user_id);
}

/// Patch #16 : logout avec refreshToken manquant ou null doit être
/// rejeté par serde avant d'atteindre le handler (422 Unprocessable Entity).
/// Document le comportement attendu et prévient toute future régression
/// vers un 500 ou un 204 silencieux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn logout_with_missing_refresh_token_field_returns_204(pool: MySqlPool) {
    // Story 10-5 (T2.3) : LogoutRequest.refresh_token est maintenant Option<String>
    // pour permettre le logout cookie-only (sans body). Donc un POST /logout
    // avec body `{}` est valide → 204 No Content (logout idempotent sans token).
    // Pré-Story 10-5 : refresh_token required → serde rejetait avec 422.
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({})) // champ refreshToken absent (Option<String> accepte None)
        .send()
        .await
        .unwrap();

    assert_eq!(
        resp.status(),
        204,
        "missing refreshToken should be accepted (cookie-only logout) and return 204"
    );
}

/// Test anti-régression timing-attack (M5/M-B).
///
/// Mesure N=10 médianes pour 3 scénarios (user absent, inactif, actif +
/// bad password). Tolérance large 5× pour absorber le jitter CI, mais
/// suffisante pour détecter une suppression accidentelle de `dummy_verify`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_timing_normalized(pool: MySqlPool) {
    create_user(&pool, "active_user", "correct-password", true).await;
    create_user(&pool, "inactive_user", "correct-password", false).await;
    let app = spawn_app(pool).await;

    // N=10 comme spécifié (patch #6) — robuste statistiquement.
    // Coût : Argon2 ~50ms × 30 appels ≈ 1.5s. Acceptable pour CI.
    const N: usize = 10;
    let mut durations_absent = Vec::with_capacity(N);
    let mut durations_inactive = Vec::with_capacity(N);
    let mut durations_bad_pwd = Vec::with_capacity(N);

    // Chauffe LazyLock DUMMY_HASH via un premier appel absent (ignoré dans les mesures)
    let _ = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "warmup", "password": "warmup"}))
        .send()
        .await;

    for _ in 0..N {
        let start = Instant::now();
        let _ = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "ghost", "password": "any"}))
            .send()
            .await
            .unwrap();
        durations_absent.push(start.elapsed().as_millis() as u64);

        let start = Instant::now();
        let _ = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "inactive_user", "password": "correct-password"}))
            .send()
            .await
            .unwrap();
        durations_inactive.push(start.elapsed().as_millis() as u64);

        let start = Instant::now();
        let _ = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "active_user", "password": "wrong"}))
            .send()
            .await
            .unwrap();
        durations_bad_pwd.push(start.elapsed().as_millis() as u64);
    }

    fn median(mut v: Vec<u64>) -> u64 {
        v.sort();
        let n = v.len();
        assert!(n > 0, "median of empty vec");
        if n % 2 == 1 {
            v[n / 2]
        } else {
            // Patch #17 : moyenne des deux valeurs centrales sur N pair.
            (v[n / 2 - 1] + v[n / 2]) / 2
        }
    }

    let median_absent = median(durations_absent);
    let median_inactive = median(durations_inactive);
    let median_bad_pwd = median(durations_bad_pwd);

    eprintln!(
        "Timing medians (ms): absent={}, inactive={}, bad_pwd={}",
        median_absent, median_inactive, median_bad_pwd
    );

    let max = median_absent.max(median_inactive).max(median_bad_pwd);
    let min = median_absent.min(median_inactive).min(median_bad_pwd);

    assert!(
        min >= 10,
        "all medians should be > 10ms (sanity check — Argon2 should take ~50ms), got min={}ms",
        min
    );
    assert!(
        (max as f64) / (min as f64) < 5.0,
        "timing ratio max/min should be < 5x, got max={}ms min={}ms (ratio={})",
        max,
        min,
        (max as f64) / (min as f64)
    );
}

// =========================================================================
// === Logout tests ===
// =========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn logout_revokes_refresh_token(pool: MySqlPool) {
    create_user(&pool, "dave", "password123", true).await;
    let app = spawn_app(pool.clone()).await;

    // 1. Login pour obtenir un refresh_token
    let login_resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "dave", "password": "password123"}))
        .send()
        .await
        .unwrap();
    // Story 113-2 (#2070) : le jeton ne se lit plus que dans le cookie.
    let refresh_token = common::refresh_cookie(&login_resp);

    // 2. Logout
    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({"refreshToken": refresh_token}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);

    // 3. Vérifier en base que revoked_at IS NOT NULL
    let revoked_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&refresh_token))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        revoked_at.is_some(),
        "refresh_token should be revoked in DB"
    );
}

// --- 113-2 : le cookie prime sur le corps (logout) ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn logout_prefers_cookie_over_body(pool: MySqlPool) {
    create_user(&pool, "user_cb2", "password123", true).await;
    let other = create_user(&pool, "user_cb3", "password123", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "user_cb2", "password123").await;
    let (_at2, other_rt) = login_and_get_tokens(&app, "user_cb3", "password123").await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .header("Cookie", format!("kesh_refresh_token={rt}"))
        .json(&json!({"refreshToken": other_rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);

    let revoked: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&rt))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(revoked.is_some(), "le jeton du cookie doit être révoqué");
    let other_revoked: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ? AND user_id = ?")
            .bind(token_digest(&other_rt))
            .bind(other)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        other_revoked.is_none(),
        "le jeton du corps ne doit pas bouger"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn logout_idempotent(pool: MySqlPool) {
    create_user(&pool, "eve", "password123", true).await;
    let app = spawn_app(pool).await;

    let login_resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "eve", "password": "password123"}))
        .send()
        .await
        .unwrap();
    // Story 113-2 (#2070) : le jeton ne se lit plus que dans le cookie.
    let refresh_token = common::refresh_cookie(&login_resp);

    // Deux logouts consécutifs → 204 dans les deux cas
    for _ in 0..2 {
        let resp = app
            .client
            .post(app.url("/api/v1/auth/logout"))
            .json(&json!({"refreshToken": refresh_token}))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 204);
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn logout_unknown_token_returns_204(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    let random_uuid = uuid::Uuid::new_v4().to_string();

    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({"refreshToken": random_uuid}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);
}

// =========================================================================
// === Protected route tests ===
// =========================================================================

/// Forge un JWT arbitraire pour les tests (permet de tester les cas
/// d'échec : expiré, mauvaise signature, sub non-parseable).
fn forge_jwt(sub: &str, role: &str, exp_offset_secs: i64, secret: &[u8]) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: sub.to_string(),
        role: role.to_string(),
        company_id: 1,
        iat: now,
        exp: now + exp_offset_secs,
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret).expect("secret de test"),
    )
    .expect("forge encode should succeed")
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_without_jwt_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_with_valid_jwt_returns_200(pool: MySqlPool) {
    let user_id = create_user(&pool, "frank", "password123", true).await;
    let app = spawn_app(pool).await;

    let login_resp: serde_json::Value = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "frank", "password": "password123"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = login_resp["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["userId"], user_id);
    assert_eq!(body["role"], "Comptable");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_with_expired_jwt_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    // exp dans le passé au-delà du leeway 60s
    let token = forge_jwt("42", "Comptable", -120, TEST_JWT_SECRET);

    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_with_expired_jwt_within_leeway_returns_200(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    // exp dans le passé MAIS dans le leeway 60s
    let token = forge_jwt("42", "Comptable", -30, TEST_JWT_SECRET);

    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "token within leeway should be accepted");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_with_wrong_signature_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    let wrong_secret = b"wrong-secret-32-bytes-minimum-padding-long-enough";
    let token = forge_jwt("42", "Comptable", 900, wrong_secret);

    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_with_malformed_sub_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    let token = forge_jwt("not-a-number", "Comptable", 900, TEST_JWT_SECRET);

    let resp = app
        .client
        .get(app.url("/api/v1/_test/me"))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// =========================================================================
// === Bootstrap E2E scenarios (AC9, AC10 — Task 10.3) ===
// =========================================================================
//
// Ces scénarios couvrent l'intégralité du flux bootstrap admin au niveau
// E2E : construction d'un AppState + appel à ensure_admin_user + login via
// HTTP avec les credentials bootstrap.

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bootstrap_creates_admin_and_login_works_end_to_end(pool: MySqlPool) {
    // Construire un Config de test avec un admin_password connu
    let config = Config::from_fields_for_test(
        "mysql://stub:stub@127.0.0.1:3306/stub".to_string(),
        "admin".to_string(),
        "bootstrap-e2e-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        5,
        TimeDelta::minutes(30),
        12,
    );

    // Create test company first (required by Story 6.2 for users.company_id FK)
    ensure_test_company(&pool).await;

    // Bootstrap sur DB avec company
    ensure_admin_user(&pool, &config)
        .await
        .expect("bootstrap should succeed with company");

    // Vérifier en base que l'admin existe
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users WHERE username = 'admin' AND role = 'Admin' AND active = TRUE",
    )
    .fetch_one(&pool)
    .await
    .expect("count should succeed");
    assert_eq!(count, 1, "admin should be created by bootstrap");

    // Lancer le serveur E2E avec l'AppState post-bootstrap et tenter un login HTTP
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "admin", "password": "bootstrap-e2e-password"}))
        .send()
        .await
        .expect("login request should succeed");

    assert_eq!(
        resp.status(),
        200,
        "bootstrapped admin should be able to login"
    );
    let body: serde_json::Value = resp.json().await.expect("json body");
    assert!(body["accessToken"].is_string());
    // Story 113-2 (#2070) : le jeton de renouvellement n'est plus dans le corps.
    common::assert_no_refresh_in_body(&body, "login (admin bootstrap)");

    // Vérifier que le JWT contient role=Admin
    let token = body["accessToken"].as_str().unwrap();
    let mut validation = jsonwebtoken::Validation::new(Algorithm::HS256);
    validation.leeway = 60;
    validation.required_spec_claims = ["exp", "sub", "iat"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let decoded = jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
        &validation,
    )
    .expect("JWT should decode");
    assert_eq!(decoded.claims.role, "Admin");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bootstrap_is_idempotent_at_e2e_level(pool: MySqlPool) {
    let config = Config::from_fields_for_test(
        "mysql://stub:stub@127.0.0.1:3306/stub".to_string(),
        "admin".to_string(),
        "idempotent-pwd".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        5,
        TimeDelta::minutes(30),
        12,
    );

    // Create test company first (required by Story 6.2 for users.company_id FK)
    ensure_test_company(&pool).await;

    // Trois appels consécutifs : le premier crée, les suivants sont no-op
    for i in 0..3 {
        ensure_admin_user(&pool, &config)
            .await
            .unwrap_or_else(|e| panic!("bootstrap call #{i} should succeed: {e:?}"));
    }

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("count should succeed");
    assert_eq!(
        count, 1,
        "three bootstrap calls should produce exactly one admin"
    );
}

// =========================================================================
// Story 1.6 E2E tests
// =========================================================================

/// Spawn app avec une config custom (pour tests rate limiting).
async fn spawn_app_with_config(pool: MySqlPool, config: Config) -> TestApp {
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = std::sync::Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state =
        AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n.clone());

    // build_router already includes login, logout, refresh (public) and
    // change_password (protected). We just add the test-only route.
    let protected_test = Router::new()
        .route("/api/v1/_test/me", get(test_me_handler))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            kesh_api::middleware::auth::require_auth,
        ))
        .with_state(state.clone());

    let app = kesh_api::build_router(state, "nonexistent-static".to_string()).merge(protected_test);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind should succeed");
    let addr: SocketAddr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server did not become ready within 2s: {e}"),
        }
    }

    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
    }
}

/// Helper : login and return (access_token, refresh_token)
async fn login_and_get_tokens(app: &TestApp, username: &str, password: &str) -> (String, String) {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": username, "password": password}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "login should succeed");
    // Story 113-2 (#2070) : le jeton de renouvellement se lit dans le cookie.
    let rt = common::refresh_cookie(&resp);
    let body: serde_json::Value = resp.json().await.unwrap();
    (body["accessToken"].as_str().unwrap().to_string(), rt)
}

// --- 9.1 refresh_success_returns_new_tokens ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_success_returns_new_tokens(pool: MySqlPool) {
    create_user(&pool, "user1", "password123!", true).await;
    let app = spawn_app(pool).await;
    let (_at, rt) = login_and_get_tokens(&app, "user1", "password123!").await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let new_rt = common::refresh_cookie(&resp);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["accessToken"].is_string());
    // Story 113-2 (#2070) : le jeton neuf n'est que dans le cookie.
    common::assert_no_refresh_in_body(&body, "refresh");
    assert!(body["expiresIn"].as_i64().unwrap() > 0);
    // New refresh token must be different from old
    assert_ne!(new_rt, rt);
}

// --- 113-2 : le cookie prime sur le corps (refresh) ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_prefers_cookie_over_body(pool: MySqlPool) {
    create_user(&pool, "user_cb1", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "user_cb1", "password123!").await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .header("Cookie", format!("kesh_refresh_token={rt}"))
        .json(&json!({"refreshToken": "jeton-du-corps-invalide"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "le jeton du cookie doit être celui lu");
    // C'est bien le jeton du cookie qui a été consommé (rotation).
    let rotated: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&rt))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(rotated.is_some(), "le jeton du cookie doit être consommé");
}

// --- 9.2 refresh_rotates_token ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_rotates_token(pool: MySqlPool) {
    create_user(&pool, "user2", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "user2", "password123!").await;

    // Refresh : old token should be revoked with reason=rotation
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Verify old token is revoked with reason=rotation in DB
    let row: (Option<String>,) =
        sqlx::query_as("SELECT revoked_reason FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&rt))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row.0.as_deref(), Some("rotation"));
}

// --- 9.3 refresh_replay_after_rotation_revokes_all ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_replay_after_rotation_revokes_all(pool: MySqlPool) {
    let user_id = create_user(&pool, "user3", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt_old) = login_and_get_tokens(&app, "user3", "password123!").await;

    // Refresh : rotates old token
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let rt_new = common::refresh_cookie(&resp);
    let rt_new = rt_new.as_str();

    // Story v0172-session (#876, C-v0172s-17) — un rejeu dans les 30 s d'une
    // rotation relève de la grâce (deux onglets) ; la détection de vol joue
    // au-delà : la rotation est reculée de 60 s avant le rejeu.
    let reculee = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3) - INTERVAL 60 SECOND WHERE token = ?",
    )
    .bind(token_digest(&rt_old))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(reculee.rows_affected(), 1, "la rotation est bien reculée");

    // Replay old token → theft detection → mass revoke
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);

    // New token should also be revoked (mass revoke)
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_new}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);

    // Verify all tokens are revoked in DB
    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        active_count, 0,
        "all tokens should be revoked after theft detection"
    );
}

/// #898 (S-E3) — la fenêtre de grâce de rotation vaut 30 s, ni moins ni plus :
/// une rotation reculée de `secs` secondes puis rejouée. Rend (statut, nombre
/// de lignes actives de l'utilisateur, nombre de lignes `theft_detected`).
async fn replay_after_rotation_aged(
    pool: &MySqlPool,
    username: &str,
    secs: i64,
) -> (u16, i64, i64) {
    let user_id = create_user(pool, username, "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt_old) = login_and_get_tokens(&app, username, "password123!").await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let reculee = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3) - INTERVAL ? SECOND WHERE token = ?",
    )
    .bind(secs)
    .bind(token_digest(&rt_old))
    .execute(pool)
    .await
    .unwrap();
    assert_eq!(reculee.rows_affected(), 1, "la rotation est bien reculée");
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let (actives, vols): (i64, i64) = sqlx::query_as(
        "SELECT CAST(COALESCE(SUM(revoked_at IS NULL), 0) AS SIGNED), \
                CAST(COALESCE(SUM(revoked_reason = 'theft_detected'), 0) AS SIGNED) \
         FROM refresh_tokens WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap();
    (status, actives, vols)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rotation_replayed_after_29_seconds_is_grace(pool: MySqlPool) {
    let (status, actives, vols) = replay_after_rotation_aged(&pool, "grace29", 29).await;
    assert_eq!(status, 401);
    assert_eq!(actives, 1, "la ligne neuve reste active (grâce)");
    assert_eq!(vols, 0, "aucune révocation pour vol");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rotation_replayed_after_31_seconds_is_theft(pool: MySqlPool) {
    let (status, actives, vols) = replay_after_rotation_aged(&pool, "theft31", 31).await;
    assert_eq!(status, 401);
    assert_eq!(actives, 0, "toutes les lignes révoquées (vol)");
    assert_eq!(vols, 1, "la ligne neuve révoquée pour vol");
}

// --- 9.4 refresh_after_logout_does_not_mass_revoke ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_after_logout_does_not_mass_revoke(pool: MySqlPool) {
    let _user_id = create_user(&pool, "user4", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt1) = login_and_get_tokens(&app, "user4", "password123!").await;
    // Create a second session
    let (_at2, rt2) = login_and_get_tokens(&app, "user4", "password123!").await;

    // Logout session 1
    app.client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({"refreshToken": rt1}))
        .send()
        .await
        .unwrap();

    // Re-present logged-out token → should NOT mass revoke
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt1}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);

    // Session 2 should still work
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt2}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "second session should survive after logout of first"
    );
}

// --- 9.5 refresh_with_expired_token_returns_401 ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_with_expired_token_returns_401(pool: MySqlPool) {
    let user_id = create_user(&pool, "user5", "password123!", true).await;
    // Insert an already-expired token directly in DB — son empreinte (#890) :
    // sans quoi le 401 viendrait d'un jeton « inconnu », non expiré (M15).
    let expired_token = uuid::Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?)")
        .bind(user_id)
        .bind(token_digest(&expired_token))
        .bind(chrono::Utc::now().naive_utc() - chrono::TimeDelta::hours(1))
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": expired_token}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_REFRESH_TOKEN");
}

// --- 9.6 refresh_with_unknown_token_returns_401 ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_with_unknown_token_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": uuid::Uuid::new_v4().to_string()}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_REFRESH_TOKEN");
}

// --- 9.7 refresh_with_inactive_user_returns_401 ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_with_inactive_user_returns_401(pool: MySqlPool) {
    create_user(&pool, "user7", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "user7", "password123!").await;

    // Deactivate user directly in DB
    sqlx::query("UPDATE users SET active = false WHERE username = 'user7'")
        .execute(&pool)
        .await
        .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// --- 9.8 refresh_returns_updated_role ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_returns_updated_role(pool: MySqlPool) {
    create_user(&pool, "user8", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "user8", "password123!").await;

    // Change role directly in DB
    sqlx::query("UPDATE users SET role = 'Admin' WHERE username = 'user8'")
        .execute(&pool)
        .await
        .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();

    // Decode the new JWT and verify role is updated
    let new_at = body["accessToken"].as_str().unwrap();
    let mut validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    validation.required_spec_claims = ["exp", "sub", "iat"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let decoded = jsonwebtoken::decode::<Claims>(
        new_at,
        &jsonwebtoken::DecodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
        &validation,
    )
    .expect("JWT should decode");
    assert_eq!(decoded.claims.role, "Admin");
}

// --- 9.9 rate_limit_blocks_after_threshold ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rate_limit_blocks_after_threshold(pool: MySqlPool) {
    create_user(&pool, "user9", "password123!", true).await;
    let config = test_config_rate_limit(5, 1800);
    let app = spawn_app_with_config(pool, config).await;

    // 5 failed attempts
    for i in 0..5 {
        let resp = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "user9", "password": "wrong"}))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 401, "attempt {} should return 401", i + 1);
    }

    // 6th attempt → 429
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "user9", "password": "wrong"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 429);
    let has_retry_after = resp.headers().get("retry-after").is_some();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "RATE_LIMITED");
    assert!(
        has_retry_after,
        "429 response should include Retry-After header"
    );
}

// --- 9.10 rate_limit_resets_after_block_duration ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rate_limit_resets_after_block_duration(pool: MySqlPool) {
    create_user(&pool, "user10", "password123!", true).await;
    let config = test_config_rate_limit(2, 1); // block for 1 second
    let app = spawn_app_with_config(pool, config).await;

    // 2 failed → blocked
    for _ in 0..2 {
        app.client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "user10", "password": "wrong"}))
            .send()
            .await
            .unwrap();
    }
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "user10", "password": "password123!"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 429, "should be blocked");

    // Wait for block to expire
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;

    // Should be able to login now
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "user10", "password": "password123!"}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "should be unblocked after block_duration"
    );
}

// --- 9.11 rate_limit_resets_on_success ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rate_limit_resets_on_success(pool: MySqlPool) {
    create_user(&pool, "user11", "password123!", true).await;
    let config = test_config_rate_limit(5, 1800);
    let app = spawn_app_with_config(pool, config).await;

    // 3 failed attempts
    for _ in 0..3 {
        app.client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "user11", "password": "wrong"}))
            .send()
            .await
            .unwrap();
    }

    // 1 success → resets counter
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "user11", "password": "password123!"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // 5 more failed attempts before block (counter reset to 0)
    for i in 0..5 {
        let resp = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "user11", "password": "wrong"}))
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            401,
            "attempt {} after reset should be 401",
            i + 1
        );
    }

    // 6th → now blocked
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "user11", "password": "wrong"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 429);
}

// --- 9.12 change_password_revokes_all_tokens ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn change_password_revokes_all_tokens(pool: MySqlPool) {
    create_user(&pool, "user12", "old-password12", true).await;
    let app = spawn_app(pool.clone()).await;
    let (at, rt_old) = login_and_get_tokens(&app, "user12", "old-password12").await;

    // Change password
    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {at}"))
        .json(&json!({"currentPassword": "old-password12", "newPassword": "new-password-12chars"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["accessToken"].is_string());
    // Story 113-2 (#2070, D1) : le changement de mot de passe ne rend pas non
    // plus le jeton de renouvellement dans le corps.
    common::assert_no_refresh_in_body(&body, "PUT /auth/password");

    // Old refresh token should be revoked
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        401,
        "old refresh token should be revoked after password change"
    );
}

// --- 9.13 change_password_wrong_current_returns_401 ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn change_password_wrong_current_returns_401(pool: MySqlPool) {
    create_user(&pool, "user13", "correct-pwd12", true).await;
    let app = spawn_app(pool).await;
    let (at, _rt) = login_and_get_tokens(&app, "user13", "correct-pwd12").await;

    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {at}"))
        .json(&json!({"currentPassword": "wrong-password", "newPassword": "new-password-12chars"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
}

// --- 9.14 change_password_returns_new_tokens ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn change_password_returns_new_tokens(pool: MySqlPool) {
    create_user(&pool, "user14", "old-password14", true).await;
    let app = spawn_app(pool).await;
    let (at, _rt) = login_and_get_tokens(&app, "user14", "old-password14").await;

    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {at}"))
        .json(&json!({"currentPassword": "old-password14", "newPassword": "new-password-14chars"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // New tokens should work (Story 113-2 : le jeton neuf vient du cookie)
    let new_rt = common::refresh_cookie(&resp);
    let new_rt = new_rt.as_str();
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": new_rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "new refresh token from password change should work"
    );
}

// --- 9.15 change_password_too_short_returns_400 ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn change_password_too_short_returns_400(pool: MySqlPool) {
    create_user(&pool, "user15", "password-15ch!", true).await;
    let app = spawn_app(pool).await;
    let (at, _rt) = login_and_get_tokens(&app, "user15", "password-15ch!").await;

    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {at}"))
        .json(&json!({"currentPassword": "password-15ch!", "newPassword": "short"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

// --- 9.16 cleanup_removes_old_tokens ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cleanup_removes_old_tokens(pool: MySqlPool) {
    let user_id = create_user(&pool, "user16", "password123!", true).await;

    // Story v0174-session-1 (#890, AC-4) : toutes les lignes portent des
    // EMPREINTES — une ligne claire serait effacée par le prédicat des jetons
    // d'avant la 0.17.4, quel que soit son âge, et le test deviendrait muet
    // sur les clauses d'âge (M13).
    let now = chrono::Utc::now().naive_utc();
    let insert = |expires: chrono::NaiveDateTime, revoked: Option<chrono::NaiveDateTime>| {
        let pool = pool.clone();
        async move {
            let r = sqlx::query(
                "INSERT INTO refresh_tokens (user_id, token, expires_at, revoked_at, revoked_reason) \
                 VALUES (?, ?, ?, ?, IF(? IS NULL, NULL, 'logout'))",
            )
            .bind(user_id)
            .bind(token_digest(&uuid::Uuid::new_v4().to_string()))
            .bind(expires)
            .bind(revoked)
            .bind(revoked)
            .execute(&pool)
            .await
            .unwrap();
            assert_eq!(r.rows_affected(), 1);
        }
    };
    // Old expired token (8 days ago)
    insert(now - chrono::TimeDelta::days(8), None).await;
    // Old revoked token (8 days ago)
    insert(
        now + chrono::TimeDelta::days(1),
        Some(now - chrono::TimeDelta::days(8)),
    )
    .await;
    // À garder : une ligne récente non révoquée, une révoquée depuis moins de 7 jours.
    insert(now + chrono::TimeDelta::hours(1), None).await;
    insert(
        now + chrono::TimeDelta::days(1),
        Some(now - chrono::TimeDelta::days(6)),
    )
    .await;

    let before_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(before_count, 4);

    // Cleanup : remove tokens older than 7 days
    let cutoff = (chrono::Utc::now() - chrono::TimeDelta::days(7)).naive_utc();
    let removed = kesh_db::repositories::refresh_tokens::delete_expired_and_revoked(&pool, cutoff)
        .await
        .unwrap();
    assert_eq!(removed, 2, "both old tokens should be removed");

    let after_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(after_count, 2, "the two recent tokens are kept");
}

// --- 9.17 login_timing_still_normalized (anti-regression) ---
// Explicit anti-regression test: verifies that rate limiter integration
// did not break the timing normalization from story 1.5.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_timing_still_normalized(pool: MySqlPool) {
    create_user(&pool, "timing_active", "correct-password", true).await;
    create_user(&pool, "timing_inactive", "correct-password", false).await;
    let app = spawn_app(pool).await;

    const N: usize = 10;
    let mut d_absent = Vec::with_capacity(N);
    let mut d_inactive = Vec::with_capacity(N);
    let mut d_bad_pwd = Vec::with_capacity(N);

    // Warm up
    let _ = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "warmup", "password": "warmup"}))
        .send()
        .await;

    for _ in 0..N {
        let s = Instant::now();
        let _ = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "ghost_timing", "password": "any"}))
            .send()
            .await
            .unwrap();
        d_absent.push(s.elapsed().as_millis() as u64);

        let s = Instant::now();
        let _ = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "timing_inactive", "password": "correct-password"}))
            .send()
            .await
            .unwrap();
        d_inactive.push(s.elapsed().as_millis() as u64);

        let s = Instant::now();
        let _ = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": "timing_active", "password": "wrong"}))
            .send()
            .await
            .unwrap();
        d_bad_pwd.push(s.elapsed().as_millis() as u64);
    }

    fn median(mut v: Vec<u64>) -> u64 {
        v.sort();
        let n = v.len();
        if n % 2 == 1 {
            v[n / 2]
        } else {
            (v[n / 2 - 1] + v[n / 2]) / 2
        }
    }

    let m_a = median(d_absent);
    let m_i = median(d_inactive);
    let m_b = median(d_bad_pwd);
    eprintln!("Story 1.6 timing medians (ms): absent={m_a}, inactive={m_i}, bad_pwd={m_b}");

    let max = m_a.max(m_i).max(m_b);
    let min = m_a.min(m_i).min(m_b);
    assert!(
        min >= 10,
        "all medians should be > 10ms (Argon2 ~50ms), got min={min}ms"
    );
    assert!(
        (max as f64) / (min as f64) < 5.0,
        "timing ratio max/min should be < 5x, got max={max}ms min={min}ms"
    );
}

// --- 9.18 all_refresh_error_codes_are_identical ---
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn all_refresh_error_codes_are_identical(pool: MySqlPool) {
    let user_id = create_user(&pool, "user18", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "user18", "password123!").await;

    // Case 1: unknown token
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": uuid::Uuid::new_v4().to_string()}))
        .send()
        .await
        .unwrap();
    let body1: serde_json::Value = resp.json().await.unwrap();

    // Case 2: expired token — son empreinte (#890), sans quoi ce cas
    // retomberait sur le cas 1 (jeton inconnu).
    let expired = uuid::Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?)")
        .bind(user_id)
        .bind(token_digest(&expired))
        .bind(chrono::Utc::now().naive_utc() - chrono::TimeDelta::hours(1))
        .execute(&pool)
        .await
        .unwrap();
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": expired}))
        .send()
        .await
        .unwrap();
    let body2: serde_json::Value = resp.json().await.unwrap();

    // Case 3: revoked token (rotate, then re-present)
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200); // first refresh succeeds
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt})) // re-present rotated token
        .send()
        .await
        .unwrap();
    let body3: serde_json::Value = resp.json().await.unwrap();

    // Case 4 (Story v0172-session, #876) : le cas 3 passe désormais par la
    // grâce de rotation (30 s) ; le rejeu reculé de 60 s emprunte le chemin de
    // la détection de vol — même code.
    let reculee = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3) - INTERVAL 60 SECOND WHERE token = ?",
    )
    .bind(token_digest(&rt))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(reculee.rows_affected(), 1, "la rotation est bien reculée");
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
    let body4: serde_json::Value = resp.json().await.unwrap();

    // All should return the same error code (anti-enumeration)
    assert_eq!(body1["error"]["code"], "INVALID_REFRESH_TOKEN");
    assert_eq!(body2["error"]["code"], "INVALID_REFRESH_TOKEN");
    assert_eq!(body3["error"]["code"], "INVALID_REFRESH_TOKEN");
    assert_eq!(body4["error"]["code"], "INVALID_REFRESH_TOKEN");
}

// --- Story v0172-session (#876, C-v0172s-17) : la grâce de rotation ---
//
// Deux onglets qui renouvellent avec le même jeton à quelques secondes
// d'intervalle : le second reçoit 401, mais la session de l'autre reste vive
// (pas de révocation générale).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_replay_within_grace_does_not_revoke_all(pool: MySqlPool) {
    let user_id = create_user(&pool, "user_grace", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt_old) = login_and_get_tokens(&app, "user_grace", "password123!").await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let rt_new = common::refresh_cookie(&resp);

    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt_old}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_REFRESH_TOKEN");

    let active: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND token = ? AND revoked_at IS NULL",
    )
    .bind(user_id)
    .bind(token_digest(&rt_new))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active, 1, "la ligne neuve reste active (grâce, pas de vol)");
}

// =========================================================================
// === Story v0174-session-1 (#890) : seule l'empreinte est en base ===
// =========================================================================
//
// Les empreintes attendues sont recalculées par
// `common::independent_refresh_digest`, jamais par `token_digest` : sans quoi
// la mutation « empreinte = identité » passerait (C-v0174s-19).

/// Aucune ligne ne porte la valeur claire `clear`, et la ligne la plus récente
/// de l'utilisateur porte son empreinte.
async fn assert_only_digest_stored(pool: &MySqlPool, user_id: i64, clear: &str, what: &str) {
    let clear_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE token = ?")
        .bind(clear)
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(
        clear_rows, 0,
        "{what} : aucune ligne ne porte le jeton clair"
    );
    let stored: String = sqlx::query_scalar(
        "SELECT token FROM refresh_tokens WHERE user_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(
        stored,
        common::independent_refresh_digest(clear),
        "{what} : la ligne neuve porte l'empreinte du cookie"
    );
}

#[test]
fn independent_digest_matches_the_ac1_vector() {
    // `printf '%s' '00000000-0000-4000-8000-000000000000' | sha256sum`
    // ⇒ db8055e0e0307d5a016bec4dc338d698…, 13ᵉ chiffre `7` forcé à `0`.
    assert_eq!(
        common::independent_refresh_digest("00000000-0000-4000-8000-000000000000"),
        "db8055e0-e030-0d5a-016b-ec4dc338d698"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_stores_only_the_token_digest(pool: MySqlPool) {
    let user_id = create_user(&pool, "digest1", "old-password-digest", true).await;
    let app = spawn_app(pool.clone()).await;

    // Connexion.
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "digest1", "password": "old-password-digest"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let c = common::refresh_cookie(&resp);
    let body: serde_json::Value = resp.json().await.unwrap();
    let at = body["accessToken"].as_str().unwrap().to_string();
    assert_only_digest_stored(&pool, user_id, &c, "connexion").await;

    // Renouvellement : la ligne neuve.
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": c}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let c2 = common::refresh_cookie(&resp);
    assert_ne!(c2, c);
    assert_only_digest_stored(&pool, user_id, &c2, "renouvellement").await;

    // Changement de mot de passe.
    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {at}"))
        .json(&json!({"currentPassword": "old-password-digest", "newPassword": "new-password-digest-14"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let c3 = common::refresh_cookie(&resp);
    assert_only_digest_stored(&pool, user_id, &c3, "changement de mot de passe").await;
}

/// AC-3 : une ligne forme 0.17.3 (UUID v4 clair, active, échéance future)
/// n'ouvre rien — renouvellement 401, battement 401, déconnexion 204 sans la
/// révoquer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn legacy_clear_token_row_opens_nothing(pool: MySqlPool) {
    let user_id = create_user(&pool, "legacy1", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (at, _rt) = login_and_get_tokens(&app, "legacy1", "password123!").await;

    let legacy = uuid::Uuid::new_v4().to_string();
    let inserted =
        sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?)")
            .bind(user_id)
            .bind(&legacy)
            .bind(chrono::Utc::now().naive_utc() + chrono::TimeDelta::minutes(30))
            .execute(&pool)
            .await
            .unwrap();
    assert_eq!(inserted.rows_affected(), 1);

    // Renouvellement, par le corps puis par le cookie.
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": legacy}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "renouvellement par le corps");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_REFRESH_TOKEN");
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .header("Cookie", format!("kesh_refresh_token={legacy}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "renouvellement par le cookie");

    // Battement d'activité avec ce cookie.
    let resp = app
        .client
        .post(app.url("/api/v1/auth/activity"))
        .header(
            "Cookie",
            format!("kesh_access_token={at}; kesh_refresh_token={legacy}"),
        )
        .json(&json!({ "idleMs": 0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "battement");

    // Déconnexion : 204, rien à révoquer.
    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({"refreshToken": legacy}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204, "déconnexion");
    let revoked: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ?")
            .bind(&legacy)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        revoked.is_none(),
        "la déconnexion ne touche pas la ligne forme 0.17.3"
    );
}

// =========================================================================
// === Story 113-2 (#2070) : le jeton de renouvellement par le cookie seul ===
// =========================================================================
//
// Les réponses de `login`, `refresh`, `PUT /auth/password` (D1) et
// `setup/admin` (`setup_admin_e2e.rs`) ne portent plus le jeton de
// renouvellement dans leur corps ; il voyage par le cookie `kesh_refresh_token`
// (`HttpOnly`). Le corps de `refresh` et de `logout` l'accepte encore (D2).

/// La ligne `Set-Cookie` entière du cookie de renouvellement.
fn refresh_set_cookie_line(resp: &reqwest::Response) -> String {
    resp.headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|h| h.to_str().ok())
        .find(|c| c.starts_with("kesh_refresh_token="))
        .expect("Set-Cookie kesh_refresh_token")
        .to_string()
}

/// AC1 — mutations M1 (champ rendu dans `LoginResponse`) et M6 (cookie non
/// posé) : le corps de la connexion garde tous ses champs sauf le jeton de
/// renouvellement, et le cookie `HttpOnly` est posé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s113_2_login_rend_le_jeton_par_le_cookie_seul(pool: MySqlPool) {
    create_user(&pool, "s1132a", "password123!", true).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "s1132a", "password": "password123!"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let ligne = refresh_set_cookie_line(&resp);
    assert!(ligne.contains("HttpOnly"), "cookie HttpOnly : {ligne}");
    assert!(!common::refresh_cookie(&resp).is_empty());
    let body: serde_json::Value = resp.json().await.unwrap();
    common::assert_no_refresh_in_body(&body, "login");
    for champ in [
        "accessToken",
        "expiresIn",
        "userId",
        "username",
        "role",
        "idleTimeoutMinutes",
        "idleExpiresIn",
        "rememberDevice",
    ] {
        assert!(body.get(champ).is_some(), "login : champ {champ} attendu");
    }
}

/// AC2 — mutation M2 (champ rendu dans `RefreshResponse`) : le renouvellement
/// ne rend pas le jeton dans le corps, et le cookie posé est un jeton neuf.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s113_2_refresh_rend_le_jeton_par_le_cookie_seul(pool: MySqlPool) {
    create_user(&pool, "s1132b", "password123!", true).await;
    let app = spawn_app(pool).await;
    let (_at, rt) = login_and_get_tokens(&app, "s1132b", "password123!").await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .header("Cookie", format!("kesh_refresh_token={rt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert!(refresh_set_cookie_line(&resp).contains("HttpOnly"));
    let neuf = common::refresh_cookie(&resp);
    assert_ne!(neuf, rt, "rotation : jeton neuf");
    let body: serde_json::Value = resp.json().await.unwrap();
    common::assert_no_refresh_in_body(&body, "refresh");
    assert!(body["accessToken"].is_string());
}

/// AC4 (D1) — mutations M2 et M4 (champ rendu par `change_password` seul) :
/// le changement de mot de passe ne rend pas le jeton dans le corps ; le
/// cookie posé est neuf et renouvelle la session.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s113_2_change_password_rend_le_jeton_par_le_cookie_seul(pool: MySqlPool) {
    create_user(&pool, "s1132c", "old-password-1132", true).await;
    let app = spawn_app(pool).await;
    let (at, rt) = login_and_get_tokens(&app, "s1132c", "old-password-1132").await;
    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {at}"))
        .json(&json!({"currentPassword": "old-password-1132", "newPassword": "new-password-1132x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert!(refresh_set_cookie_line(&resp).contains("HttpOnly"));
    let neuf = common::refresh_cookie(&resp);
    assert_ne!(neuf, rt);
    let body: serde_json::Value = resp.json().await.unwrap();
    common::assert_no_refresh_in_body(&body, "PUT /auth/password");
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .header("Cookie", format!("kesh_refresh_token={neuf}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "le cookie neuf renouvelle la session");
}

/// AC5 — mutations M5 (lecture du cookie retirée de `refresh`) et M6 : le
/// jeton lu dans le `Set-Cookie` de la connexion, renvoyé par `Cookie:` avec
/// un corps vide, renouvelle la session ; l'ancien est révoqué (`rotation`),
/// le neuf actif.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s113_2_refresh_par_le_cookie_seul_corps_vide(pool: MySqlPool) {
    create_user(&pool, "s1132d", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "s1132d", "password123!").await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .header("Cookie", format!("kesh_refresh_token={rt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "cookie seul, corps vide");
    let neuf = common::refresh_cookie(&resp);
    let ancien: (Option<String>,) =
        sqlx::query_as("SELECT revoked_reason FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&rt))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(ancien.0.as_deref(), Some("rotation"));
    let actif: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&neuf))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(actif.is_none(), "le jeton neuf est actif");
}

/// AC6 (D2) — un client hors navigateur lit le jeton dans le `Set-Cookie`
/// et le renvoie dans le corps : `refresh` renouvelle, `logout` révoque.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s113_2_client_hors_navigateur_renvoie_le_jeton_par_le_corps(pool: MySqlPool) {
    create_user(&pool, "s1132e", "password123!", true).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt) = login_and_get_tokens(&app, "s1132e", "password123!").await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": rt}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "refresh par le corps");
    let neuf = common::refresh_cookie(&resp);
    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({"refreshToken": neuf}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204, "logout par le corps");
    let revoque: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&neuf))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(revoque.is_some(), "logout par le corps révoque");
}

// =========================================================================
// La limite des essais de mot de passe : une règle, la connexion et le
// changement de mot de passe.
// =========================================================================

/// Un client dont les demandes partent d'une autre adresse de la machine.
fn client_depuis(adresse: &str) -> reqwest::Client {
    reqwest::Client::builder()
        .local_address(adresse.parse::<std::net::IpAddr>().unwrap())
        .build()
        .unwrap()
}

/// Une connexion depuis `client` ; rend la réponse.
async fn connexion(
    client: &reqwest::Client,
    app: &TestApp,
    nom: &str,
    mot_de_passe: &str,
) -> reqwest::Response {
    client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": nom, "password": mot_de_passe}))
        .send()
        .await
        .unwrap()
}

/// Le statut d'une connexion depuis l'adresse ordinaire.
async fn statut(app: &TestApp, nom: &str, mot_de_passe: &str) -> u16 {
    connexion(&app.client, app, nom, mot_de_passe)
        .await
        .status()
        .as_u16()
}

/// Les statuts de `n` connexions lancées ensemble.
async fn salve_de(app: &TestApp, n: usize, nom: &str, mot_de_passe: &str) -> Vec<u16> {
    let mut demandes = tokio::task::JoinSet::new();
    for _ in 0..n {
        let demande = app
            .client
            .post(app.url("/api/v1/auth/login"))
            .json(&json!({"username": nom, "password": mot_de_passe}));
        demandes.spawn(async move { demande.send().await.unwrap().status().as_u16() });
    }
    demandes.join_all().await
}

/// Un changement de mot de passe depuis `client` ; rend la réponse.
async fn changement(
    client: &reqwest::Client,
    app: &TestApp,
    jeton: &str,
    courant: &str,
    nouveau: &str,
) -> reqwest::Response {
    client
        .put(app.url("/api/v1/auth/password"))
        .header("Authorization", format!("Bearer {jeton}"))
        .json(&json!({"currentPassword": courant, "newPassword": nouveau}))
        .send()
        .await
        .unwrap()
}

/// L'attente annoncée par un `429`, en secondes.
fn attente(resp: &reqwest::Response) -> u64 {
    resp.headers()
        .get("retry-after")
        .expect("Retry-After")
        .to_str()
        .unwrap()
        .parse()
        .unwrap()
}

const MDP_A: &str = "mot-de-passe-de-a";
const MDP_B: &str = "mot-de-passe-de-b";

/// Une connexion réussie efface les échecs de son compte ; ceux d'un autre
/// compte, d'un nom inconnu ou d'un compte désactivé restent comptés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_succes_efface_les_echecs_de_son_compte(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    create_user(&pool, "limite-b", MDP_B, true).await;
    create_user(&pool, "limite-inactif", MDP_B, false).await;

    for autre in ["limite-b", "limite-inconnu", "limite-inactif"] {
        let app = spawn_app_with_config(pool.clone(), test_config_rate_limit(5, 1800)).await;
        for _ in 0..4 {
            assert_eq!(statut(&app, autre, "faux").await, 401, "{autre}");
        }
        assert_eq!(statut(&app, "limite-a", MDP_A).await, 200, "{autre}");
        assert_eq!(statut(&app, autre, "faux").await, 401, "{autre}");
        assert_eq!(statut(&app, autre, "faux").await, 429, "{autre}");
    }
}

/// Le dernier essai permis, s'il est juste, ouvre la session sans bloquer
/// l'adresse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_succes_au_dernier_essai_ne_bloque_pas(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    create_user(&pool, "limite-b", MDP_B, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(5, 1800)).await;
    for _ in 0..4 {
        assert_eq!(statut(&app, "limite-b", "faux").await, 401);
    }
    assert_eq!(statut(&app, "limite-a", MDP_A).await, 200);
    assert_eq!(statut(&app, "limite-b", MDP_B).await, 200);
}

/// Des connexions justes et simultanées, autant que la limite, passent toutes,
/// deux fois de suite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn des_connexions_justes_simultanees_passent_toutes(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(5, 1800)).await;
    for salve in 1..=2 {
        let reponses = salve_de(&app, 5, "limite-a", MDP_A).await;
        assert_eq!(reponses, vec![200; 5], "salve {salve}");
    }
}

/// Une salve d'essais faux : au plus « limite » vérifications, les autres
/// demandes attendent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_salve_d_essais_faux_tient_la_limite(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(5, 1800)).await;
    let reponses = salve_de(&app, 20, "limite-a", "faux").await;
    let verifiees = reponses.iter().filter(|s| **s == 401).count();
    let refusees = reponses.iter().filter(|s| **s == 429).count();
    assert!((1..=5).contains(&verifiees), "{reponses:?}");
    assert_eq!(verifiees + refusees, 20, "{reponses:?}");
}

/// La limite de connexion est celle d'une adresse : une autre n'est pas touchée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_limite_de_connexion_est_par_adresse(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(2, 1800)).await;
    for _ in 0..2 {
        assert_eq!(statut(&app, "limite-a", "faux").await, 401);
    }
    assert_eq!(statut(&app, "limite-a", MDP_A).await, 429);
    let ailleurs = connexion(&client_depuis("127.0.0.2"), &app, "limite-a", MDP_A).await;
    assert_eq!(ailleurs.status(), 200);
}

/// Un corps refusé à la validation ne demande aucune place, même sur une
/// adresse bloquée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_validation_precede_la_limite(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(1, 1800)).await;
    let (jeton, _) = login_and_get_tokens(&app, "limite-a", MDP_A).await;

    assert_eq!(statut(&app, "limite-a", "faux").await, 401);
    assert_eq!(statut(&app, "limite-a", MDP_A).await, 429);
    assert_eq!(statut(&app, "limite-a", "").await, 400);

    let r = changement(&app.client, &app, &jeton, "faux", "nouveau-mot-de-passe").await;
    assert_eq!(r.status(), 401);
    let r = changement(&app.client, &app, &jeton, "faux", "nouveau-mot-de-passe").await;
    assert_eq!(r.status(), 429);
    let r = changement(&app.client, &app, &jeton, "faux", "court").await;
    assert_eq!(r.status(), 400);
}

/// Une erreur interne n'est pas un échec : l'essai suivant est jugé de même.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_erreur_interne_n_est_pas_un_echec(pool: MySqlPool) {
    let id = create_user(&pool, "limite-a", MDP_A, true).await;
    sqlx::query("UPDATE users SET password_hash = REPEAT('illisible', 5) WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app_with_config(pool, test_config_rate_limit(1, 1800)).await;
    for essai in 1..=2 {
        assert_eq!(statut(&app, "limite-a", MDP_A).await, 500, "essai {essai}");
    }
}

/// Le changement de mot de passe a sa propre limite, par utilisateur et par
/// adresse ; elle n'empêche personne de se connecter.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_changement_de_mot_de_passe_a_sa_limite(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    create_user(&pool, "limite-b", MDP_B, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(3, 1800)).await;
    let (jeton_a, _) = login_and_get_tokens(&app, "limite-a", MDP_A).await;
    let (jeton_b, _) = login_and_get_tokens(&app, "limite-b", MDP_B).await;
    let neuf = "un-nouveau-mot-de-passe";

    for _ in 0..3 {
        let r = changement(&app.client, &app, &jeton_a, "faux", neuf).await;
        assert_eq!(r.status(), 401);
    }
    let r = changement(&app.client, &app, &jeton_a, MDP_A, neuf).await;
    assert_eq!(r.status(), 429);
    assert!(attente(&r) > 60, "l'attente du blocage");
    let corps: serde_json::Value = r.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "RATE_LIMITED");

    // Un autre utilisateur de la même adresse, et toute connexion.
    let r = changement(&app.client, &app, &jeton_b, "faux", neuf).await;
    assert_eq!(r.status(), 401);
    assert_eq!(statut(&app, "limite-a", MDP_A).await, 200);

    // Le même utilisateur, d'une autre adresse.
    let r = changement(&client_depuis("127.0.0.2"), &app, &jeton_a, MDP_A, neuf).await;
    assert_eq!(r.status(), 200);
}

/// Un mot de passe courant juste vide le compteur du changement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_changement_reussi_vide_son_compteur(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, test_config_rate_limit(5, 1800)).await;
    let (jeton, _) = login_and_get_tokens(&app, "limite-a", MDP_A).await;
    for (courant, attendu) in [
        ("faux", 401),
        ("faux", 401),
        ("faux", 401),
        ("faux", 401),
        (MDP_A, 200),
        ("faux", 401),
        ("faux", 401),
        ("faux", 401),
        ("faux", 401),
    ] {
        let r = changement(
            &app.client,
            &app,
            &jeton,
            courant,
            "un-nouveau-mot-de-passe",
        )
        .await;
        assert_eq!(r.status(), attendu, "{courant}");
    }
}

/// Un refus qui suit un mot de passe courant juste n'est pas un échec.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_refus_apres_un_mot_de_passe_juste_ne_compte_pas(pool: MySqlPool) {
    let id = create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool.clone(), test_config_rate_limit(1, 1800)).await;
    let (jeton, _) = login_and_get_tokens(&app, "limite-a", MDP_A).await;
    sqlx::query("UPDATE users SET active = FALSE WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    for essai in 1..=2 {
        let r = changement(&app.client, &app, &jeton, MDP_A, "un-nouveau-mot-de-passe").await;
        assert_eq!(r.status(), 401, "essai {essai}");
        let corps: serde_json::Value = r.json().await.unwrap();
        assert_eq!(corps["error"]["code"], "UNAUTHENTICATED", "essai {essai}");
    }
}

/// Pendant qu'une session s'ouvre, la vérification est finie et sa place est
/// libre ; un blocage posé entre-temps survit au succès.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_place_est_libre_pendant_l_ouverture_de_la_session(pool: MySqlPool) {
    let id = create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool.clone(), test_config_rate_limit(1, 1800)).await;

    // Le test retient la ligne du compte : la session s'arrête à sa relecture.
    let mut verrou = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *verrou)
        .await
        .unwrap();

    let demande = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "limite-a", "password": MDP_A}));
    let premiere = tokio::spawn(async move { demande.send().await.unwrap().status().as_u16() });

    let limite = Instant::now() + std::time::Duration::from_secs(20);
    loop {
        let en_attente: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.PROCESSLIST \
             WHERE DB = DATABASE() AND ID <> CONNECTION_ID() \
               AND INFO LIKE '%FROM users%LOCK IN SHARE MODE%'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        if en_attente > 0 {
            break;
        }
        assert!(
            Instant::now() < limite,
            "la relecture du compte n'attend pas"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    // Limite 1 : cet essai n'entre que si la place de la première est rendue.
    assert_eq!(statut(&app, "limite-a", "faux").await, 401);
    assert!(!premiere.is_finished());

    verrou.rollback().await.unwrap();
    assert_eq!(premiere.await.unwrap(), 200);

    let r = connexion(&app.client, &app, "limite-a", MDP_A).await;
    assert_eq!(r.status(), 429);
    assert!(attente(&r) > 60, "le blocage n'est pas levé");
}

// =========================================================================
// #173 — les essais derrière un proxy (`KESH_TRUSTED_PROXIES`). Le proxy est
// 127.0.0.1, l'adresse du client de test ; un émetteur non déclaré, 127.0.0.2.
// =========================================================================

/// Une limite de `max_attempts` essais, derrière le proxy 127.0.0.1.
fn config_derriere_un_proxy(max_attempts: u32) -> Config {
    let mut config = test_config_rate_limit(max_attempts, 1800);
    config.trusted_proxies = vec!["127.0.0.1/32".parse().unwrap()];
    config
}

/// Une valeur de `X-Forwarded-For`, octets libres.
fn transmis(valeur: impl AsRef<[u8]>) -> reqwest::header::HeaderValue {
    reqwest::header::HeaderValue::from_bytes(valeur.as_ref()).unwrap()
}

/// Le statut d'une connexion depuis `client`, avec ce `X-Forwarded-For`.
async fn statut_transmis(
    client: &reqwest::Client,
    app: &TestApp,
    valeur: impl AsRef<[u8]>,
    mot_de_passe: &str,
) -> u16 {
    client
        .post(app.url("/api/v1/auth/login"))
        .header("x-forwarded-for", transmis(valeur))
        .json(&json!({"username": "limite-a", "password": mot_de_passe}))
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

/// Les erreurs d'un client ne bloquent que lui ; ce qu'il écrit à gauche de son
/// adresse, valide ou non, ne lui donne aucun essai de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn derriere_un_proxy_declare_la_limite_est_par_client(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(5)).await;
    let c = &app.client;

    let essais: [&[u8]; 5] = [
        b"203.0.113.7",
        b"198.51.100.1, 203.0.113.7",
        b"unknown, 203.0.113.7",
        b", 203.0.113.7",
        b"\xe9, 203.0.113.7",
    ];
    for essai in essais {
        assert_eq!(statut_transmis(c, &app, essai, "faux").await, 401);
    }
    for essai in essais {
        assert_eq!(statut_transmis(c, &app, essai, MDP_A).await, 429);
    }
    let autre = statut_transmis(c, &app, "203.0.113.8", MDP_A).await;
    assert_eq!(autre, 200, "un autre client du même proxy");
}

/// Une entrée illisible à droite, ou un en-tête absent, ne refuse pas la demande : le
/// proxy se compte, en un seul compteur, et un client lu garde le sien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_entree_illisible_a_droite_compte_le_proxy(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(5)).await;
    let c = &app.client;

    let illisibles: [&[u8]; 5] = [
        b"203.0.113.7, unknown",
        b"203.0.113.7:443",
        b"203.0.113.7,",
        b"\xe9",
        b"[2001:db8::1]",
    ];
    for valeur in illisibles {
        assert_eq!(statut_transmis(c, &app, valeur, "faux").await, 401);
    }
    for valeur in illisibles {
        assert_eq!(statut_transmis(c, &app, valeur, MDP_A).await, 429);
    }
    let sans_en_tete = connexion(c, &app, "limite-a", MDP_A).await;
    assert_eq!(sans_en_tete.status(), 429, "le compteur du proxy");
    assert_eq!(statut_transmis(c, &app, "203.0.113.7", MDP_A).await, 200);
}

/// Derrière une valeur inventée, le journal porte l'adresse réelle, et elle seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_trace_porte_l_adresse_reelle_non_l_inventee(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(1)).await;
    let capture = common::capture_trace::CaptureTrace::installer();
    let c = &app.client;
    let chaine = "198.51.100.1, 203.0.113.7";
    assert_eq!(statut_transmis(c, &app, chaine, "faux").await, 401);
    capture.exiger_ensemble(&["rate limit: failed attempt", "ip=203.0.113.7"]);
    assert_eq!(statut_transmis(c, &app, chaine, "faux").await, 429);
    capture.exiger_ensemble(&["rate limit triggered", "ip=203.0.113.7"]);
    capture.exiger_absent("198.51.100.1");
}

/// L'en-tête d'un émetteur non déclaré ne se lit pas : le changer ne donne
/// aucun essai de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_emetteur_non_declare_ne_choisit_pas_son_adresse(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(3)).await;
    let direct = client_depuis("127.0.0.2");
    for n in 1..=3 {
        let valeur = format!("203.0.113.{n}");
        assert_eq!(statut_transmis(&direct, &app, valeur, "faux").await, 401);
    }
    let r = statut_transmis(&direct, &app, "203.0.113.4", MDP_A).await;
    assert_eq!(r, 429);
}

/// Le changement de mot de passe compte lui aussi le client réel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_changement_de_mot_de_passe_compte_le_client_reel(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(2)).await;
    let (jeton, _) = login_and_get_tokens(&app, "limite-a", MDP_A).await;
    for (transmise, courant, attendu) in [
        ("2001:db8:1:2::1", "faux", 401),
        ("2001:db8:1:2::2", "faux", 401),
        ("2001:db8:1:2::3", MDP_A, 429),
        ("2001:db8:1:3::1", MDP_A, 200),
    ] {
        let r = app
            .client
            .put(app.url("/api/v1/auth/password"))
            .header("Authorization", format!("Bearer {jeton}"))
            .header("x-forwarded-for", transmise)
            .json(&json!({"currentPassword": courant, "newPassword": "un-nouveau-mot-de-passe"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), attendu, "{transmise}");
    }
}

/// Une IPv6 se compte par réseau `/64` ; une IPv4 mappée, comme l'IPv4.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_ipv6_d_un_reseau_partagent_la_limite(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(2)).await;
    let c = &app.client;
    for (memes, autre) in [
        (
            ["2001:db8:1:2::1", "2001:db8:1:2::2", "2001:db8:1:2:f::3"],
            "2001:db8:1:3::1",
        ),
        (
            ["203.0.113.7", "::ffff:203.0.113.7", "203.0.113.7"],
            "::ffff:203.0.113.8",
        ),
    ] {
        assert_eq!(statut_transmis(c, &app, memes[0], "faux").await, 401);
        assert_eq!(statut_transmis(c, &app, memes[1], "faux").await, 401);
        assert_eq!(statut_transmis(c, &app, memes[2], MDP_A).await, 429);
        assert_eq!(statut_transmis(c, &app, autre, MDP_A).await, 200, "{autre}");
    }
}

/// Le journal porte l'adresse entière du client, non le réseau compté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_trace_du_limiteur_porte_l_adresse_entiere(pool: MySqlPool) {
    create_user(&pool, "limite-a", MDP_A, true).await;
    let app = spawn_app_with_config(pool, config_derriere_un_proxy(1)).await;
    let (jeton, _) = login_and_get_tokens(&app, "limite-a", MDP_A).await;
    let capture = common::capture_trace::CaptureTrace::installer();
    let transmise = "2001:db8:1:2:a:b:c:d";
    let ip = &format!("ip={transmise}");

    let c = &app.client;
    assert_eq!(statut_transmis(c, &app, transmise, "faux").await, 401);
    capture.exiger_ensemble(&["rate limit: failed attempt", ip]);
    assert_eq!(statut_transmis(c, &app, transmise, "faux").await, 429);
    capture.exiger_ensemble(&["rate limit triggered", ip]);

    for attendu in [401, 429] {
        let r = c
            .put(app.url("/api/v1/auth/password"))
            .header("Authorization", format!("Bearer {jeton}"))
            .header("x-forwarded-for", transmise)
            .json(&json!({"currentPassword": "faux", "newPassword": "un-nouveau-mot-de-passe"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), attendu);
    }
    capture.exiger_ensemble(&["change-password: rate limit triggered", ip]);
}
