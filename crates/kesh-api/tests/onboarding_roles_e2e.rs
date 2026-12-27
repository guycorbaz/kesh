//! Story 113-1 (#2072) — les étapes de l'assistant de configuration sont
//! réservées à l'Administrateur.
//!
//! Les gardes des dix étapes étaient des **états** (`step_completed` sous
//! verrou) et non des **droits** : un Comptable ou un Consultation amenait
//! l'installation où il voulait. Chaque test ci-dessous mène l'assistant **en
//! session d'Administrateur, par l'API réelle,** jusqu'à l'étape attendue par la
//! route, puis la fait appeler par un Comptable et par un Consultation : sans la
//! garde de groupe, l'appel aboutirait (corps valide, étape attendue) ; avec
//! elle, il rend `403 FORBIDDEN` sans rien écrire.
//!
//! Mutations nommées (fiche, T1) : **M1** — remettre une route dans
//! `authenticated_routes` fait rougir son test ; **M2** — la chaîner après le
//! `route_layer` de `require_admin_role` le fait rougir aussi (et
//! `admin_pat_denied_e2e`). **M3** — déplacer `GET /onboarding/state` dans le
//! bloc admin fait rougir `state_stays_readable_by_every_role`.
//!
//! Le refus par clé d'API (`API_KEY_ADMIN_FORBIDDEN`) s'écrit une seule fois,
//! dans la boucle de `admin_pat_denied_e2e` (décision de Guy du 2026-12-23).

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use common::create_test_company;
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    let app = build_router(state, "nonexistent-static-dir".to_string());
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
    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

async fn login_as(app: &TestApp, username: &str) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": username, "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .expect("login request");
    assert_eq!(resp.status(), 200, "montage : connexion de {username}");
    let body: Value = resp.json().await.expect("login json");
    body["accessToken"]
        .as_str()
        .expect("access token")
        .to_string()
}

/// `POST` authentifié, corps JSON facultatif.
async fn post(app: &TestApp, token: &str, path: &str, body: Option<Value>) -> reqwest::Response {
    let mut req = app
        .client
        .post(app.url(path))
        .header("Authorization", format!("Bearer {token}"));
    if let Some(b) = body {
        req = req.json(&b);
    }
    req.send().await.expect("requête")
}

/// Les étapes du chemin production, dans l'ordre : l'étape `n` du tableau est
/// celle qu'attend `step_completed == n`. Corps valides : sans garde de droit,
/// l'appel aboutirait.
fn production_steps() -> Vec<(&'static str, Option<Value>)> {
    vec![
        (
            "/api/v1/onboarding/language",
            Some(json!({ "language": "FR" })),
        ),
        ("/api/v1/onboarding/mode", Some(json!({ "mode": "guided" }))),
        ("/api/v1/onboarding/start-production", None),
        (
            "/api/v1/onboarding/org-type",
            Some(json!({ "orgType": "Independant" })),
        ),
        (
            "/api/v1/onboarding/accounting-language",
            Some(json!({ "language": "FR" })),
        ),
        (
            "/api/v1/onboarding/coordinates",
            Some(json!({
                "name": "Vierge SA",
                "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"},
                "ideNumber": null
            })),
        ),
        ("/api/v1/onboarding/skip-bank", None),
    ]
}

/// Mène l'assistant en session d'Administrateur jusqu'à `step_completed == step`.
async fn advance_as_admin(app: &TestApp, admin: &str, step: usize) {
    for (path, body) in production_steps().into_iter().take(step) {
        let resp = post(app, admin, path, body).await;
        assert_eq!(resp.status(), 200, "montage (Administrateur) : {path}");
    }
}

/// Crée un utilisateur actif du rôle donné et rend son jeton.
async fn user_token(app: &TestApp, pool: &MySqlPool, username: &str, role: &str) -> String {
    let company_id: i64 = sqlx::query_scalar("SELECT MIN(id) FROM companies")
        .fetch_one(pool)
        .await
        .expect("société de test");
    sqlx::query(
        "INSERT INTO users (company_id, username, password_hash, role, active) \
         VALUES (?, ?, ?, ?, TRUE)",
    )
    .bind(company_id)
    .bind(username)
    .bind(kesh_api::auth::password::hash_password(TEST_ADMIN_PASSWORD).expect("hash"))
    .bind(role)
    .execute(pool)
    .await
    .expect("insert utilisateur");
    login_as(app, username).await
}

/// Ce qui est lu pour prouver que le refus n'écrit rien : l'état de
/// l'assistant (`step_completed`, `version`, `is_demo`, `ui_mode`), les
/// sociétés (nom, type, langue comptable, localité, et leur nombre) et le
/// journal d'audit (`MAX(id)`) ne bougent pas.
type Observable = (
    (i64, i64, bool, Option<String>),
    Vec<String>,
    i64,
    Option<i64>,
);

async fn observable(pool: &MySqlPool) -> Observable {
    let state: (i64, i64, bool, Option<String>) = sqlx::query_as(
        "SELECT CAST(step_completed AS SIGNED), CAST(version AS SIGNED), is_demo, ui_mode \
         FROM onboarding_state LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .expect("état d'onboarding");
    let companies: Vec<String> = sqlx::query_scalar(
        "SELECT CONCAT_WS('|', name, COALESCE(org_type, ''), COALESCE(accounting_language, ''), \
         COALESCE(address_city, '')) FROM companies ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .expect("sociétés");
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
        .fetch_one(pool)
        .await
        .expect("compte des sociétés");
    let max_audit: Option<i64> = sqlx::query_scalar("SELECT MAX(id) FROM audit_log")
        .fetch_one(pool)
        .await
        .expect("journal d'audit");
    (state, companies, count, max_audit)
}

/// Le cœur de chaque test : l'Administrateur amène l'assistant à `step`, puis un
/// Comptable et un Consultation appellent la route `step` — `403 FORBIDDEN`,
/// et l'état de l'assistant, les sociétés et le journal d'audit ne bougent pas
/// (voir `observable`).
async fn assert_step_refused_to_non_admins(
    pool: MySqlPool,
    path: &str,
    step: usize,
    body: Option<Value>,
) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    kesh_db::repositories::onboarding::init_state(&pool)
        .await
        .unwrap();
    let admin = login_as(&app, "admin").await;
    advance_as_admin(&app, &admin, step).await;
    let comptable = user_token(&app, &pool, "compt_113_1", "Comptable").await;
    let consultation = user_token(&app, &pool, "consult_113_1", "Consultation").await;

    let before = observable(&pool).await;
    assert_eq!(
        before.0.0, step as i64,
        "montage : l'assistant doit attendre la route {path}"
    );

    for (role, token) in [("Comptable", &comptable), ("Consultation", &consultation)] {
        let resp = post(&app, token, path, body.clone()).await;
        let status = resp.status().as_u16();
        let corps: Value = resp.json().await.unwrap_or(Value::Null);
        assert_eq!(
            (status, corps["error"]["code"].as_str()),
            (403, Some("FORBIDDEN")),
            "POST {path} par un {role} à l'étape {step} : refus de droit attendu ({corps})"
        );
        assert_eq!(
            observable(&pool).await,
            before,
            "POST {path} refusé à un {role} ne doit rien écrire"
        );
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn language_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(
        pool,
        "/api/v1/onboarding/language",
        0,
        Some(json!({ "language": "FR" })),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mode_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(
        pool,
        "/api/v1/onboarding/mode",
        1,
        Some(json!({ "mode": "guided" })),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_demo_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(pool, "/api/v1/onboarding/seed-demo", 2, None).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn start_production_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(pool, "/api/v1/onboarding/start-production", 2, None).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn org_type_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(
        pool,
        "/api/v1/onboarding/org-type",
        3,
        Some(json!({ "orgType": "Pme" })),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accounting_language_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(
        pool,
        "/api/v1/onboarding/accounting-language",
        4,
        Some(json!({ "language": "DE" })),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(
        pool,
        "/api/v1/onboarding/coordinates",
        5,
        Some(json!({
            "name": "Usurpée SA",
            "address": {"street":"Rue Autre","building":"2","postalCode":"1200","city":"Genève","country":"CH"},
            "ideNumber": null
        })),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bank_account_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(
        pool,
        "/api/v1/onboarding/bank-account",
        6,
        Some(json!({ "bankName": "PostFinance", "iban": "CH3908704016075473007" })),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn skip_bank_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(pool, "/api/v1/onboarding/skip-bank", 6, None).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn finalize_is_refused_to_non_admins(pool: MySqlPool) {
    assert_step_refused_to_non_admins(pool, "/api/v1/onboarding/finalize", 7, None).await;
}

/// AC4 — sonde positive : `GET /onboarding/state` reste lue par tout rôle (la
/// mise en page de l'application la lit pour tout utilisateur connecté).
/// **M3** : déplacer la route dans le bloc admin fait rougir ce test.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn state_stays_readable_by_every_role(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let comptable = user_token(&app, &pool, "compt_state", "Comptable").await;
    let consultation = user_token(&app, &pool, "consult_state", "Consultation").await;

    for (role, token) in [("Comptable", &comptable), ("Consultation", &consultation)] {
        let resp = app
            .client
            .get(app.url("/api/v1/onboarding/state"))
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .await
            .expect("requête");
        assert_eq!(resp.status(), 200, "GET /onboarding/state par un {role}");
        let body: Value = resp.json().await.expect("json");
        assert_eq!(body["stepCompleted"], 0, "état lu par un {role}");
    }
}
