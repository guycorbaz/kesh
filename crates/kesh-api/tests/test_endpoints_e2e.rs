//! Story 6.4 — tests d'intégration pour `POST /api/v1/_test/{seed,reset}`.
//!
//! Couvre :
//! - AC #6 : `KESH_TEST_MODE=false` → routes non enregistrées → 404.
//! - AC #7 / #8 / #9 / #10 : chaque preset produit l'état DB attendu
//!   (assertion par-table `SELECT COUNT(*)` — cf. AC #14d).
//! - AC #11 : preset invalide → 400.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use serde_json::json;
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &str = "test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn test_config(test_mode: bool) -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
        TEST_JWT_SECRET.to_string(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
    .with_test_mode(test_mode)
}

async fn spawn_app(pool: MySqlPool, test_mode: bool) -> TestApp {
    let config = test_config(test_mode);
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
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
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

// --- AC #6 : routes non exposées si test_mode=false --------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_endpoint_not_available_when_test_mode_off(pool: MySqlPool) {
    let app = spawn_app(pool, false).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "fresh" }))
        .send()
        .await
        .unwrap();
    // AC #6 : route non enregistrée. Axum fallback vers ServeDir qui
    // refuse POST → 405. Soit 404 (route absente) soit 405 (fallback
    // ServeDir rejette POST) — l'important est que le handler ne tourne
    // pas. Ce qui serait KO : 200 (route active) ou 5xx (handler qui
    // foire).
    let status = resp.status().as_u16();
    assert!(
        status == 404 || status == 405,
        "expected 404 or 405 when test_mode=false, got {status}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_endpoint_not_available_when_test_mode_off(pool: MySqlPool) {
    let app = spawn_app(pool, false).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/reset"))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    assert!(
        status == 404 || status == 405,
        "expected 404 or 405 when test_mode=false, got {status}"
    );
}

// --- AC #7 : preset `fresh` --------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_fresh_produces_expected_db_state(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "fresh" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "body: {:?}", resp.text().await);

    // AC #7 (updated for Story 6.2): 1 user `changeme`, 1 placeholder company (required by users.company_id NOT NULL FK),
    // no account, no fiscal_year, no onboarding_state.
    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(user_count, 1, "expected 1 user, got {user_count}");

    let changeme_exists: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = 'changeme'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(changeme_exists, 1, "changeme user must exist");

    // Story 6.2: users.company_id is NOT NULL, so a placeholder company is required.
    let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        company_count, 1,
        "expected 1 placeholder company for fresh preset"
    );

    // Story v011-2 (code-review Pass 1) : la company placeholder du preset `fresh`
    // doit être marquée `is_stub = TRUE` — c'est ce qui reflète l'état post-bootstrap
    // réel et déclenche la bannière de nudge dans le wizard E2E (#120).
    let is_stub: bool = sqlx::query_scalar("SELECT is_stub FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(is_stub, "fresh preset company must be is_stub=TRUE");

    for table in ["accounts", "fiscal_years", "onboarding_state"] {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(count, 0, "{table} must be empty in fresh preset");
    }
    // Story 32-10a-i (AC-i11) — la société provisoire reçoit les standards.
    assert_standards_seuls(&pool).await;
}

// --- AC #8 / #9 : preset `post-onboarding` et alias `with-company` ----------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_post_onboarding_produces_expected_db_state(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "post-onboarding" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "body: {:?}", resp.text().await);

    assert_row_counts(
        &pool,
        &[
            ("users", 2),
            ("companies", 1),
            ("fiscal_years", 1),
            ("accounts", 5),
            ("company_invoice_settings", 1),
            ("onboarding_state", 1),
            // Story 7.2 (KF-003) : seed_demo doit poser 4 vat_rates pour la company.
            ("vat_rates", 4),
        ],
    )
    .await;

    let both_admins: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users WHERE username IN ('admin', 'changeme') AND role = 'Admin' AND active = TRUE",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(both_admins, 2, "admin + changeme must both be active Admin");

    let step: i32 =
        sqlx::query_scalar("SELECT step_completed FROM onboarding_state WHERE singleton = TRUE")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(step, 10, "step_completed must be 10");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_with_company_is_alias_for_post_onboarding(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "with-company" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    assert_row_counts(
        &pool,
        &[
            ("users", 2),
            ("companies", 1),
            ("fiscal_years", 1),
            ("accounts", 5),
            ("contacts", 0),
            ("products", 0),
        ],
    )
    .await;
    // Story 32-10a-i (AC-i11, Mi21, Mi26) — la société du préréglage reçoit
    // les standards : l'amorçage suit la création.
    assert_standards_seuls(&pool).await;
}

// --- AC #10 : preset `with-data` --------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_with_data_adds_contact_and_product_but_no_invoice(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "with-data" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    assert_row_counts(
        &pool,
        &[
            ("users", 2),
            ("companies", 1),
            ("fiscal_years", 1),
            ("accounts", 5),
            ("contacts", 1),
            ("products", 1),
            // AC #10 H3 : PAS de facture pré-seedée.
            ("invoices", 0),
        ],
    )
    .await;
}

// --- Issue #90 / Story 9-1 AC #34 : preset `with-company-no-fy` --------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_with_company_no_fy_skips_fiscal_year(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "with-company-no-fy" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "body: {:?}", resp.text().await);

    assert_row_counts(
        &pool,
        &[
            ("users", 2),
            ("companies", 1),
            // Différence clé vs. `with-company` : aucun fiscal_year.
            ("fiscal_years", 0),
            ("accounts", 5),
            ("company_invoice_settings", 1),
            ("onboarding_state", 1),
            ("vat_rates", 4),
        ],
    )
    .await;

    let admin_active: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users WHERE username = 'admin' AND role = 'Admin' AND active = TRUE",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        admin_active, 1,
        "admin user must be active so the Playwright test can login"
    );

    let step: i32 =
        sqlx::query_scalar("SELECT step_completed FROM onboarding_state WHERE singleton = TRUE")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        step, 10,
        "step_completed must be 10 so frontend onboarding gate (step >= 6) passes"
    );
}

// --- AC #11 : preset invalide -----------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_rejects_invalid_preset(pool: MySqlPool) {
    let app = spawn_app(pool, true).await;
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "invalid-name" }))
        .send()
        .await
        .unwrap();
    // AC #11 : code review P1 — extracteur custom `SeedRequestExtractor`
    // traduit le JsonRejection de serde en 400 Bad Request avec un message
    // listant les presets valides (au lieu du 422 serde par défaut).
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    let msg = body["error"].as_str().expect("error message");
    assert!(
        msg.contains("fresh")
            && msg.contains("post-onboarding")
            && msg.contains("with-company")
            && msg.contains("with-data")
            && msg.contains("with-company-no-fy"),
        "error message must list valid presets, got: {msg}"
    );
}

// --- Reset endpoint ---------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_endpoint_produces_fresh_state(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;

    // D'abord seeder `with-company` pour avoir du state à reset.
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "with-company" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Puis reset.
    let resp = app
        .client
        .post(app.url("/api/v1/_test/reset"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Après reset : un seul user `changeme`, 1 placeholder company (Story 6.2: users.company_id NOT NULL FK).
    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(user_count, 1);
    let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        company_count, 1,
        "expected 1 placeholder company after reset"
    );
    // Story 32-10a-i (AC-i11, Mi24) — la société recréée reçoit les standards.
    assert_standards_seuls(&pool).await;
}

// --- Idempotence : seed × 2 produit le même état ---------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seed_is_idempotent_on_repeated_calls(pool: MySqlPool) {
    let app = spawn_app(pool.clone(), true).await;

    for _ in 0..3 {
        let resp = app
            .client
            .post(app.url("/api/v1/_test/seed"))
            .json(&json!({ "preset": "with-company" }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
    }

    // Après 3 appels : même état qu'après un seul appel (truncate en tête).
    assert_row_counts(
        &pool,
        &[
            ("users", 2),
            ("companies", 1),
            ("fiscal_years", 1),
            ("accounts", 5),
        ],
    )
    .await;
}

// --- Helpers ----------------------------------------------------------------

/// L'unique société porte exactement les prompts standard, une version
/// chacun, au texte du code (Story 32-10a-i, AC-i11).
async fn assert_standards_seuls(pool: &MySqlPool) {
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(
        kesh_db::test_fixtures::prompts_de_societe(pool, company_id)
            .await
            .unwrap(),
        kesh_db::test_fixtures::prompts_standard_seuls(),
        "prompts standard après le préréglage"
    );
    assert!(
        !kesh_db::test_fixtures::prompts_standard_seuls().is_empty(),
        "témoin"
    );
}

async fn assert_row_counts(pool: &MySqlPool, expected: &[(&str, i64)]) {
    for (table, expected_count) in expected {
        let actual: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                .fetch_one(pool)
                .await
                .unwrap_or_else(|e| panic!("SELECT COUNT(*) FROM {table}: {e}"));
        assert_eq!(
            actual, *expected_count,
            "table {table}: expected {expected_count} rows, got {actual}"
        );
    }
}
