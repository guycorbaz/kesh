//! Tests E2E API — Story 3.7 Gestion des exercices comptables.

mod common;

use kesh_db::entities::Acteur;
use std::sync::Arc;

use chrono::{Datelike, TimeDelta};
use common::create_test_company;
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::repositories::audit_log;
use serde_json::json;
use sqlx::MySqlPool;
use std::net::SocketAddr;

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
    spawn_app_a(pool, None).await
}

/// Story 35-5a — le serveur, son horloge arrêtée sur `instant` s'il y en a un
/// (sinon l'horloge de test, `new_for_tests`).
async fn spawn_app_a(pool: MySqlPool, instant: Option<chrono::DateTime<chrono::Utc>>) -> TestApp {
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

    let mut state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    if let Some(i) = instant {
        state = common::horloge::avec_horloge(state, i);
    }

    let app = build_router(state, "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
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

async fn login(app: &TestApp) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    let body: serde_json::Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

fn auth(token: &str) -> String {
    format!("Bearer {token}")
}

/// Setup minimal : company + admin user + login → token Comptable+ (Admin).
async fn bootstrap_admin(pool: &MySqlPool) -> (TestApp, String) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(pool).await;
    ensure_admin_user(pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    (app, token)
}

/// Crée un user `Consultation` (lecture seule, pas Comptable+) pour les tests RBAC.
async fn create_consultation_user_and_login(app: &TestApp, pool: &MySqlPool) -> String {
    use kesh_db::entities::{NewUser, Role};

    // Le mot de passe doit être hashé Argon2id par auth::login. Pour simplifier,
    // on insère un hash factice et on bypass via JWT direct. Plus simple :
    // utiliser le module auth comme bootstrap mais avec rôle Consultation.
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();

    // Hash réel d'un mot de passe connu.
    let password_plain = "consultation-test-pw-12345";
    let hash = kesh_api::auth::password::hash_password(password_plain).expect("hash");

    kesh_db::repositories::users::create(
        pool,
        NewUser {
            username: "consultation".into(),
            password_hash: hash,
            role: Role::Consultation,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("create consultation user");

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "consultation", "password": password_plain }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "consultation login should succeed");
    let body: serde_json::Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

// ===========================================================================
// CREATE — happy path + multi-tenant defense + erreurs
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_happy_path(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body["id"].as_i64().is_some());
    assert_eq!(body["name"], "Exercice 2027");
    assert_eq!(body["status"], "Open");
    assert_eq!(body["startDate"], "2027-01-01");
    assert_eq!(body["endDate"], "2027-12-31");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_with_injected_company_id_ignored(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Récupérer le company_id de l'admin pour comparer.
    let admin_company_id: i64 =
        sqlx::query_scalar("SELECT company_id FROM users WHERE username = 'admin'")
            .fetch_one(&pool)
            .await
            .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31",
            // Tentative d'injection : doit être ignoré par le backend.
            "companyId": 999
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["companyId"], admin_company_id);

    // Code Review Pass 1 F13 — vérification DB directe en plus du body HTTP :
    // s'assurer que le `company_id` stocké correspond à celui du JWT, pas au
    // 999 injecté dans le payload.
    let new_id: i64 = body["id"].as_i64().expect("id in response");
    let stored_company_id: i64 =
        sqlx::query_scalar("SELECT company_id FROM fiscal_years WHERE id = ?")
            .bind(new_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        stored_company_id, admin_company_id,
        "stored company_id must equal JWT company_id, not payload-injected value"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_overlap(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Pré-insérer Exercice 2027 (Jan-Dec).
    app.client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();

    // Tentative Mid 2027 → overlap.
    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Mid 2027",
            "startDate": "2027-07-01",
            "endDate": "2028-06-30"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("chevauche") || msg.contains("overlap"),
        "expected overlap message, got: {msg}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_duplicate_name(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    app.client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2028-01-01",
            "endDate": "2028-12-31"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("nom") || msg.contains("name") || msg.contains("existe"),
        "expected duplicate-name message, got: {msg}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_dates_invalid(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Bad",
            "startDate": "2027-12-31",
            "endDate": "2027-01-01"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
}

// ===========================================================================
// LIST + GET
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn list_empty(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(body.is_array());
    assert_eq!(body.as_array().unwrap().len(), 0);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn list_populated_desc_order(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    for year in [2025, 2026, 2027] {
        app.client
            .post(app.url("/api/v1/fiscal-years"))
            .header("Authorization", auth(&token))
            .json(&json!({
                "name": format!("Exercice {year}"),
                "startDate": format!("{year}-01-01"),
                "endDate": format!("{year}-12-31"),
            }))
            .send()
            .await
            .unwrap();
    }

    let resp = app
        .client
        .get(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();

    let body: serde_json::Value = resp.json().await.unwrap();
    let arr = body.as_array().unwrap();
    assert_eq!(arr.len(), 3);
    // DESC: le plus récent en tête.
    assert_eq!(arr[0]["name"], "Exercice 2027");
    assert_eq!(arr[1]["name"], "Exercice 2026");
    assert_eq!(arr[2]["name"], "Exercice 2025");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_by_id_happy(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();
    let created: serde_json::Value = create.json().await.unwrap();
    let id = created["id"].as_i64().unwrap();

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/fiscal-years/{id}")))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["id"], id);
    assert_eq!(body["name"], "Exercice 2027");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_by_id_missing(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/fiscal-years/9999"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_by_id_other_company_returns_404(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Créer une 2e company + un fiscal_year direct DB pour cette company.
    use kesh_db::entities::{Language, NewCompany, NewFiscalYear, OrgType};
    let other_company = kesh_db::repositories::companies::create(
        &pool,
        NewCompany {
            name: "Other SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap();

    let other_fy = kesh_db::repositories::fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: other_company.id,
            name: "Other FY 2027".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/fiscal-years/{}", other_fy.id)))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "anti-énumération : 404 et pas 403");
}

// ===========================================================================
// UPDATE NAME
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_name_happy(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/fiscal-years/{id}")))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "FY 2027" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["name"], "FY 2027");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_name_duplicate(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    app.client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();

    let create_2028: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2028",
            "startDate": "2028-01-01",
            "endDate": "2028-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id_2028 = create_2028["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/fiscal-years/{id_2028}")))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Exercice 2027" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_name_other_company_returns_404(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    use kesh_db::entities::{Language, NewCompany, NewFiscalYear, OrgType};
    let other_company = kesh_db::repositories::companies::create(
        &pool,
        NewCompany {
            name: "Other SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap();

    let other_fy = kesh_db::repositories::fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: other_company.id,
            name: "Other FY 2027".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/fiscal-years/{}", other_fy.id)))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Hijacked" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_name_empty(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/fiscal-years/{id}")))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "   " }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
}

// ===========================================================================
// CLOSE
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn close_happy(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/close")))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["status"], "Closed");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn close_already_closed(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    // Premier close OK.
    app.client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/close")))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();

    // Second close → 409 ILLEGAL_STATE_TRANSITION.
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/close")))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn close_other_company_returns_404(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    use kesh_db::entities::{Language, NewCompany, NewFiscalYear, OrgType};
    let other_company = kesh_db::repositories::companies::create(
        &pool,
        NewCompany {
            name: "Other SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap();

    let other_fy = kesh_db::repositories::fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: other_company.id,
            name: "Other FY 2027".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{}/close", other_fy.id)))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

// ===========================================================================
// RBAC — Consultation et auth
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rbac_post_create_consultation_returns_403(pool: MySqlPool) {
    let (app, _admin_token) = bootstrap_admin(&pool).await;
    let consultation_token = create_consultation_user_and_login(&app, &pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&consultation_token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rbac_put_update_consultation_returns_403(pool: MySqlPool) {
    let (app, admin_token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&admin_token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let consultation_token = create_consultation_user_and_login(&app, &pool).await;

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/fiscal-years/{id}")))
        .header("Authorization", auth(&consultation_token))
        .json(&json!({ "name": "Hijacked" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rbac_post_close_consultation_returns_403(pool: MySqlPool) {
    let (app, admin_token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&admin_token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let consultation_token = create_consultation_user_and_login(&app, &pool).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/close")))
        .header("Authorization", auth(&consultation_token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rbac_get_list_no_auth_returns_401(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/fiscal-years"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// ===========================================================================
// AC #23 — DELETE non supporté
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_fiscal_year_returns_405(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let resp = app
        .client
        .delete(app.url(&format!("/api/v1/fiscal-years/{id}")))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 405);
}

// ===========================================================================
// AUDIT LOG — création scopée company
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_writes_audit_log(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let entries = audit_log::find_by_entity(&pool, "fiscal_year", id, 10)
        .await
        .unwrap();
    assert!(entries.iter().any(|e| e.action == "fiscal_year.created"));
}

// ===========================================================================
// PATH B FINALIZE — auto-create fiscal_year
// ===========================================================================

async fn advance_to_step_2_path_b(app: &TestApp, token: &str) {
    app.client
        .post(app.url("/api/v1/onboarding/language"))
        .header("Authorization", auth(token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/mode"))
        .header("Authorization", auth(token))
        .json(&json!({ "mode": "guided" }))
        .send()
        .await
        .unwrap();
}

async fn run_path_b_until_finalize(app: &TestApp, token: &str) {
    advance_to_step_2_path_b(app, token).await;
    app.client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(token))
        .json(&json!({ "orgType": "Pme" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/accounting-language"))
        .header("Authorization", auth(token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(token))
        .json(&json!({
            "name": "Ma SARL",
            "address": {
                "street": "Rue Test",
                "building": "1",
                "postalCode": "1000",
                "city": "Lausanne",
                "country": "CH"
            },
            "ideNumber": "CHE-109.322.551"
        }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/skip-bank"))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
}

/// Pré-requis Path B finalize : `insert_with_defaults_in_tx` exige des comptes
/// actifs portant les rôles `Receivable`/`DefaultRevenue` (Story 14-3b, résolution
/// par rôle) pour pré-remplir les `company_invoice_settings`.
/// On les insère directement en SQL pour éviter de dépendre du chart loader
/// (la route `accounts::create` requiert un user_id et passe par audit log
/// — superflu pour un setup de test).
async fn seed_minimal_chart(pool: &MySqlPool, company_id: i64) {
    // Story 14-3b (Chantier C) : `company_invoice_settings::insert_with_defaults_in_tx`
    // résout désormais les comptes de facturation par `role` (et non plus par
    // `number = '1100'/'3000'`). Un vrai plan Kesh porte ces rôles (backfill 14-3a
    // ou charts JSON annotés) ; ce fixture minimal doit donc les poser explicitement,
    // sinon le fail-fast `InactiveOrInvalidAccounts` fait échouer `finalize` en 400.
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, role, active) \
         VALUES (?, '1100', 'Créances clients', 'Asset', 'Receivable', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("seed account 1100");
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, role, active) \
         VALUES (?, '3000', 'Ventes', 'Revenue', 'DefaultRevenue', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("seed account 3000");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_creates_fiscal_year(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    seed_minimal_chart(&pool, company_id).await;

    run_path_b_until_finalize(&app, &token).await;
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Vérifier qu'un fiscal_year a été créé pour l'année courante.
    let list = kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    // Story 35-5a — l'année du jour du serveur (horloge de test), non du jour UTC.
    let year = crate::common::jour::aujourd_hui_test().year();
    assert_eq!(list[0].name, format!("Exercice {year}"));
    // Story 37-1 (AC-11) — sans corps : l'année civile du jour, comme avant ;
    // AC-3 bis : mono-devise, genres d'ouverture et de clôture `day`.
    assert_eq!(
        (list[0].start_date.to_string(), list[0].end_date.to_string()),
        (format!("{year}-01-01"), format!("{year}-12-31"))
    );
    assert!(!list[0].multi_currency);
    assert_eq!(
        (
            list[0].opening_rate_kind.as_str(),
            list[0].closing_rate_kind.as_str()
        ),
        ("day", "day")
    );

    // AC #18 — audit log présent avec user_id = admin.
    let entries = audit_log::find_by_entity(&pool, "fiscal_year", list[0].id, 10)
        .await
        .unwrap();
    let admin_user_id: i64 =
        sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin' LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    let create_entry = entries
        .iter()
        .find(|e| e.action == "fiscal_year.created")
        .expect("audit entry present");
    assert_eq!(create_entry.user_id, admin_user_id);
}

/// Story 35-5a, AC5 (site 17, C-e350-23) — la finalisation du chemin B à
/// 23 h 30 UTC le 31 décembre (00 h 30 le 1er janvier à Zurich) crée
/// « Exercice 2026 », qui couvre 2026 (le jour UTC créait « Exercice 2025 »).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_a_minuit_le_1er_janvier_cree_l_exercice_suisse(pool: MySqlPool) {
    let instant = chrono::DateTime::parse_from_rfc3339("2025-12-31T23:30:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let app = spawn_app_a(pool.clone(), Some(instant)).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    seed_minimal_chart(&pool, company_id).await;

    run_path_b_until_finalize(&app, &token).await;
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let list = kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Exercice 2026");
    assert_eq!(
        (list[0].start_date.to_string(), list[0].end_date.to_string()),
        ("2026-01-01".to_string(), "2026-12-31".to_string())
    );
}

/// Story 35-5b, AC6 (site 26) — la démonstration semée à 23 h 30 UTC le
/// 31 décembre (00 h 30 le 1er janvier à Zurich) crée « Exercice 2026 », du
/// 1er janvier au 31 décembre 2026 (le jour UTC créait « Exercice 2025 »).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn demo_a_minuit_le_1er_janvier_cree_l_exercice_suisse(pool: MySqlPool) {
    let instant = chrono::DateTime::parse_from_rfc3339("2025-12-31T23:30:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let app = spawn_app_a(pool.clone(), Some(instant)).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    for (chemin, corps) in [
        (
            "/api/v1/onboarding/language",
            Some(json!({ "language": "FR" })),
        ),
        ("/api/v1/onboarding/mode", Some(json!({ "mode": "guided" }))),
        ("/api/v1/onboarding/seed-demo", None),
    ] {
        let mut req = app
            .client
            .post(app.url(chemin))
            .header("Authorization", auth(&token));
        if let Some(c) = corps {
            req = req.json(&c);
        }
        let resp = req.send().await.unwrap();
        assert_eq!(resp.status(), 200, "{chemin}");
    }
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let list = kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(
        (
            list[0].name.as_str(),
            list[0].start_date.to_string(),
            list[0].end_date.to_string()
        ),
        (
            "Exercice 2026",
            "2026-01-01".to_string(),
            "2026-12-31".to_string()
        )
    );
}

// --- Story 37-1 (AC-11) — dates du premier exercice dans l'assistant ---

/// Chemin B mené jusqu'à l'étape 7 (plan minimal semé) : rend l'application,
/// le jeton et l'id de la société.
async fn path_b_ready_to_finalize(pool: &MySqlPool) -> (TestApp, String, i64) {
    let (app, token) = bootstrap_admin(pool).await;
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    seed_minimal_chart(pool, company_id).await;
    run_path_b_until_finalize(&app, &token).await;
    (app, token, company_id)
}

/// `POST /api/v1/onboarding/finalize` avec un corps JSON : statut et corps rendu.
async fn finalize_with(
    app: &TestApp,
    token: &str,
    body: serde_json::Value,
) -> (u16, serde_json::Value) {
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(token))
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(serde_json::Value::Null))
}

/// (nom, début, fin) des exercices de la société, par date de début.
async fn exercices(pool: &MySqlPool, company_id: i64) -> Vec<(String, String, String)> {
    kesh_db::repositories::fiscal_years::list_by_company(pool, company_id)
        .await
        .unwrap()
        .into_iter()
        .map(|fy| (fy.name, fy.start_date.to_string(), fy.end_date.to_string()))
        .collect()
}

async fn step_completed(pool: &MySqlPool) -> i32 {
    sqlx::query_scalar("SELECT step_completed FROM onboarding_state WHERE singleton = TRUE")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 37-1 (AC-11) — un début au 1er avril 2026 seul : fin au 31 mars 2027,
/// « Exercice 2026/2027 », mono-devise ; l'audit `fiscal_year.created` porte
/// les dates choisies ; une finalisation rejouée avec d'autres dates rend
/// l'état sans toucher l'exercice ni l'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_debut_au_1er_avril_calcule_la_fin(pool: MySqlPool) {
    let (app, token, company_id) = path_b_ready_to_finalize(&pool).await;

    let (status, body) =
        finalize_with(&app, &token, json!({ "fiscalYearStartDate": "2026-04-01" })).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["stepCompleted"], 8);
    assert_eq!(
        exercices(&pool, company_id).await,
        [(
            "Exercice 2026/2027".to_string(),
            "2026-04-01".to_string(),
            "2027-03-31".to_string()
        )]
    );
    let fy = &kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap()[0];
    assert!(!fy.multi_currency, "l'exercice initial est mono-devise");

    let audit = audit_log::find_by_entity(&pool, "fiscal_year", fy.id, 10)
        .await
        .unwrap();
    let created: Vec<_> = audit
        .iter()
        .filter(|e| e.action == "fiscal_year.created")
        .collect();
    assert_eq!(created.len(), 1);
    let details = created[0].details_json.as_ref().expect("détails d'audit");
    assert_eq!(details["startDate"], "2026-04-01");
    assert_eq!(details["endDate"], "2027-03-31");
    assert_eq!(details["name"], "Exercice 2026/2027");

    // Rejouée après succès, avec d'autres dates : état rendu, rien ne change.
    let audit_avant = common::audit_sequence(&pool).await;
    let (status, body) = finalize_with(
        &app,
        &token,
        json!({ "fiscalYearStartDate": "2027-01-01", "fiscalYearEndDate": "2027-12-31" }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["stepCompleted"], 8);
    assert_eq!(
        exercices(&pool, company_id).await,
        [(
            "Exercice 2026/2027".to_string(),
            "2026-04-01".to_string(),
            "2027-03-31".to_string()
        )]
    );
    assert_eq!(common::audit_sequence(&pool).await, audit_avant);
}

/// Story 37-1 (AC-11) — début et fin fournis à dix-huit mois : admis, aucune
/// borne de durée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_dix_huit_mois_admis(pool: MySqlPool) {
    let (app, token, company_id) = path_b_ready_to_finalize(&pool).await;
    let (status, body) = finalize_with(
        &app,
        &token,
        json!({ "fiscalYearStartDate": "2026-07-01", "fiscalYearEndDate": "2027-12-31" }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        exercices(&pool, company_id).await,
        [(
            "Exercice 2026/2027".to_string(),
            "2026-07-01".to_string(),
            "2027-12-31".to_string()
        )]
    );
}

/// Story 37-1 (AC-11) — cas limites du 29 février, partagés avec le miroir de
/// l'écran : début 29.02.2028 → fin 28.02.2029 ; début 01.03.2027 → fin
/// 29.02.2028.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_debut_au_29_fevrier(pool: MySqlPool) {
    let (app, token, company_id) = path_b_ready_to_finalize(&pool).await;
    let (status, body) =
        finalize_with(&app, &token, json!({ "fiscalYearStartDate": "2028-02-29" })).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        exercices(&pool, company_id).await,
        [(
            "Exercice 2028/2029".to_string(),
            "2028-02-29".to_string(),
            "2029-02-28".to_string()
        )]
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_debut_au_1er_mars_avant_une_annee_bissextile(pool: MySqlPool) {
    let (app, token, company_id) = path_b_ready_to_finalize(&pool).await;
    let (status, body) =
        finalize_with(&app, &token, json!({ "fiscalYearStartDate": "2027-03-01" })).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        exercices(&pool, company_id).await,
        [(
            "Exercice 2027/2028".to_string(),
            "2027-03-01".to_string(),
            "2028-02-29".to_string()
        )]
    );
}

/// Story 37-1 (AC-11) — fin ≤ début, ou date hors de la plage de la base :
/// 400 avant toute écriture, rien de créé, étape inchangée (7) ; une
/// finalisation valide passe ensuite, et une finalisation rejouée après elle
/// avec ces mêmes dates invalides rend l'état (le corps est ignoré, revue de
/// code P2, 37-1-CR-P1-3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_refuse_les_dates_invalides_sans_rien_creer(pool: MySqlPool) {
    let (app, token, company_id) = path_b_ready_to_finalize(&pool).await;
    let audit_avant = common::audit_sequence(&pool).await;

    for (corps, attendu) in [
        (
            json!({ "fiscalYearStartDate": "2026-04-01", "fiscalYearEndDate": "2026-04-01" }),
            "postérieure",
        ),
        (
            json!({ "fiscalYearStartDate": "2026-04-01", "fiscalYearEndDate": "2026-03-31" }),
            "postérieure",
        ),
        (
            json!({ "fiscalYearStartDate": "0999-04-01" }),
            "fiscalYearStartDate",
        ),
        (
            json!({ "fiscalYearStartDate": "2026-01-01", "fiscalYearEndDate": "+10000-01-01" }),
            "fiscalYearEndDate",
        ),
    ] {
        let (status, body) = finalize_with(&app, &token, corps.clone()).await;
        assert_eq!(status, 400, "{corps} → {body}");
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{corps}");
        let msg = body["error"]["message"].as_str().unwrap_or("");
        assert!(msg.contains(attendu), "{corps} → {msg}");
        assert!(exercices(&pool, company_id).await.is_empty(), "{corps}");
        assert_eq!(step_completed(&pool).await, 7, "{corps}");
    }
    assert_eq!(
        common::audit_sequence(&pool).await,
        audit_avant,
        "aucune trace d'un refus"
    );
    let settings: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings WHERE company_id = ?")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(settings, 0, "rien de la finalisation n'a été écrit");

    let (status, body) = finalize_with(&app, &token, json!({})).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(step_completed(&pool).await, 8);
    let exercice_cree = exercices(&pool, company_id).await;
    assert_eq!(exercice_cree.len(), 1);

    // 37-1-CR-P1-3 : déjà faite, la finalisation ignore le corps, même invalide.
    let audit_apres = common::audit_sequence(&pool).await;
    for corps in [
        json!({ "fiscalYearStartDate": "2026-04-01", "fiscalYearEndDate": "2026-03-31" }),
        json!({ "fiscalYearStartDate": "0999-04-01" }),
    ] {
        let (status, body) = finalize_with(&app, &token, corps.clone()).await;
        assert_eq!(status, 200, "{corps} → {body}");
        assert_eq!(body["stepCompleted"], 8, "{corps}");
        assert_eq!(exercices(&pool, company_id).await, exercice_cree, "{corps}");
    }
    assert_eq!(common::audit_sequence(&pool).await, audit_apres);
}

/// Story 7.2 (KF-003) — vérifie que `finalize` Path B seed les 4 taux TVA
/// suisses 2024+ pour la nouvelle company, dans la même tx que le reste du
/// finalize. Test exécute le full Path B + finalize, puis lit `vat_rates`
/// directement et via `GET /api/v1/vat-rates`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_seeds_vat_rates(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Pass 1 remediation #11 : récupérer `company_id` via le user admin
    // (déterministe — `bootstrap_admin` crée admin avec username 'admin')
    // plutôt que via `ORDER BY id LIMIT 1` qui suppose une unique company.
    //
    // Invariant documenté (Pass 2 LOW) : `bootstrap_admin` crée toujours
    // un user `username = 'admin'` (cf. helper ligne ~106). Si un futur
    // helper introduisait un nom différent, ce test cassera explicitement
    // (`fetch_one` panique avec « no rows ») plutôt que de lire la mauvaise
    // company silencieusement.
    let company_id: i64 =
        sqlx::query_scalar("SELECT company_id FROM users WHERE username = 'admin'")
            .fetch_one(&pool)
            .await
            .expect("bootstrap_admin must create user 'admin' — see helper bootstrap_admin");
    seed_minimal_chart(&pool, company_id).await;

    run_path_b_until_finalize(&app, &token).await;
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // 8 vat_rates en DB (DB-side check) : les 4 de 2024 et, depuis la Story
    // tva1-1a (AC-9), les 4 de 2018-2023 posés par l'installation du jeu suisse.
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_rates WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 8, "Path B finalize should seed 8 vat_rates");

    // L'endpoint REST, sans paramètre, ne rend que les 4 taux en vigueur : ceux de
    // 2018-2023 sont échus (Story tva1-1a, AC-12).
    let resp = app
        .client
        .get(app.url("/api/v1/vat-rates"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body.as_array().unwrap().len(), 4);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_idempotent_with_existing_fiscal_year(pool: MySqlPool) {
    use kesh_db::entities::NewFiscalYear;

    let (app, token) = bootstrap_admin(&pool).await;

    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    seed_minimal_chart(&pool, company_id).await;
    let admin_user_id: i64 =
        sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin' LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();

    // Code Review Pass 1 F18 — pré-insérer via `create()` (qui audit) au lieu
    // de `create_for_seed()` (qui n'audit pas). De cette façon, la vérification
    // qu'« aucun audit fiscal_year.created n'a été ajouté » devient vraiment
    // significative — on s'assure qu'il n'y a qu'**une seule** entrée audit
    // existante (pré-insertion) après le finalize idempotent, pas zéro et pas
    // deux.
    let preexisting = kesh_db::repositories::fiscal_years::create(
        &pool,
        Acteur::utilisateur(admin_user_id),
        NewFiscalYear {
            company_id,
            name: "Pre-existing".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    // Vérification baseline : 1 audit fiscal_year.created issu de `create()`.
    let baseline_audit = audit_log::find_by_entity(&pool, "fiscal_year", preexisting.id, 10)
        .await
        .unwrap();
    let baseline_created_count = baseline_audit
        .iter()
        .filter(|e| e.action == "fiscal_year.created")
        .count();
    assert_eq!(
        baseline_created_count, 1,
        "1 baseline audit entry from create()"
    );

    run_path_b_until_finalize(&app, &token).await;
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let list = kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(list.len(), 1, "no duplicate created");
    assert_eq!(list[0].name, "Pre-existing");

    // Le finalize idempotent ne doit AUCUNEMENT toucher au compteur d'audit :
    // toujours 1 entrée fiscal_year.created (celle de la pré-insertion), pas 2.
    let after_audit = audit_log::find_by_entity(&pool, "fiscal_year", preexisting.id, 10)
        .await
        .unwrap();
    let after_created_count = after_audit
        .iter()
        .filter(|e| e.action == "fiscal_year.created")
        .count();
    assert_eq!(
        after_created_count, 1,
        "finalize must be idempotent on audit log (still 1 fiscal_year.created entry, not 2)"
    );
}

/// Code Review Pass 1 F9 — AC #14 : couvre la non-régression du flow démo
/// (Path A) après le refactor T1.9 (`kesh_seed::seed_demo` migré vers
/// `create_for_seed`). On vérifie :
/// - Le fiscal_year est bien créé (`status='Open'`, dates 1er janvier-31 décembre).
/// - Le nom est bien `Exercice {YYYY}` où YYYY = année courante.
/// - **Aucun audit log fiscal_year.created** n'est inséré (cohérent avec
///   `create_for_seed` qui n'audit pas).
///
/// Pattern aligné sur `onboarding_e2e::full_onboarding_flow_demo_path` :
/// language → mode=guided → seed-demo (3 calls successifs).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn demo_path_creates_fiscal_year(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Avancer jusqu'au step demo : language → mode=guided → seed-demo.
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/language"))
        .header("Authorization", auth(&token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "language step should succeed");

    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/mode"))
        .header("Authorization", auth(&token))
        .json(&json!({ "mode": "guided" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "mode step should succeed");

    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/seed-demo"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "seed-demo should succeed");

    // Vérifier le fiscal_year créé par seed_demo.
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let list = kesh_db::repositories::fiscal_years::list_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(
        list.len(),
        1,
        "exactly one fiscal_year created by seed_demo"
    );
    let fy = &list[0];
    // Story 35-5b : l'année du jour de l'horloge de test, celle que le serveur lit.
    let current_year = common::jour::aujourd_hui_test().year();
    assert_eq!(fy.name, format!("Exercice {current_year}"));
    assert_eq!(fy.start_date.year(), current_year);
    assert_eq!(fy.start_date.month(), 1);
    assert_eq!(fy.start_date.day(), 1);
    assert_eq!(fy.end_date.year(), current_year);
    assert_eq!(fy.end_date.month(), 12);
    assert_eq!(fy.end_date.day(), 31);
    assert_eq!(
        fy.status,
        kesh_db::entities::FiscalYearStatus::Open,
        "seed_demo creates an Open fiscal year"
    );

    // AC #14 — pas d'entrée audit fiscal_year.created : la démonstration est
    // tracée par sa synthèse `installation.demo_seeded` (Story 15-7b1).
    let entries = audit_log::find_by_entity(&pool, "fiscal_year", fy.id, 10)
        .await
        .unwrap();
    assert!(
        !entries.iter().any(|e| e.action == "fiscal_year.created"),
        "create_for_seed must NOT write an audit log entry (system seed context)"
    );
}

// ---------------------------------------------------------------------------
// Code Review Pass 1 F2 — multi-tenant defense in depth pour update_name + close
// ---------------------------------------------------------------------------

async fn create_other_company(pool: &MySqlPool) -> i64 {
    use kesh_db::entities::{Language, NewCompany, OrgType};
    kesh_db::repositories::companies::create(
        pool,
        NewCompany {
            name: "Other Co".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id
}

/// F2 — `update_name` repo refuse une mutation cross-tenant même si le
/// pre-check du handler est bypassé (ex. caller direct hors route).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_name_repo_rejects_cross_tenant(pool: MySqlPool) {
    use kesh_db::entities::NewFiscalYear;
    use kesh_db::errors::DbError;

    let (_app, _token) = bootstrap_admin(&pool).await;

    let admin_company_id: i64 =
        sqlx::query_scalar("SELECT company_id FROM users WHERE username = 'admin'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let admin_user_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Créer une 2e company avec son propre fiscal_year.
    let other_company_id = create_other_company(&pool).await;
    let other_fy = kesh_db::repositories::fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: other_company_id,
            name: "Other FY".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    // Tentative cross-tenant : admin (company 1) tente de renommer le fiscal_year
    // de Other Co (company 2). Le repo doit retourner NotFound, pas autoriser.
    let result = kesh_db::repositories::fiscal_years::update_name(
        &pool,
        Acteur::utilisateur(admin_user_id),
        admin_company_id,
        other_fy.id,
        "hacked".into(),
    )
    .await;
    assert!(
        matches!(result, Err(DbError::NotFound)),
        "update_name must reject cross-tenant mutation, got {:?}",
        result
    );

    // Vérifier que le nom n'a PAS changé en DB.
    let unchanged = kesh_db::repositories::fiscal_years::find_by_id(&pool, other_fy.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.name, "Other FY", "name must remain unchanged");
}

/// F2 — `close` repo refuse une mutation cross-tenant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn close_repo_rejects_cross_tenant(pool: MySqlPool) {
    use kesh_db::entities::{FiscalYearStatus, NewFiscalYear};
    use kesh_db::errors::DbError;

    let (_app, _token) = bootstrap_admin(&pool).await;

    let admin_company_id: i64 =
        sqlx::query_scalar("SELECT company_id FROM users WHERE username = 'admin'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let admin_user_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let other_company_id = create_other_company(&pool).await;
    let other_fy = kesh_db::repositories::fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: other_company_id,
            name: "Other FY".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    let result = kesh_db::repositories::fiscal_years::close(
        &pool,
        Acteur::utilisateur(admin_user_id),
        admin_company_id,
        other_fy.id,
    )
    .await;
    assert!(
        matches!(result, Err(DbError::NotFound)),
        "close must reject cross-tenant mutation, got {:?}",
        result
    );

    // Vérifier que le fiscal_year est toujours Open en DB.
    let unchanged = kesh_db::repositories::fiscal_years::find_by_id(&pool, other_fy.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.status, FiscalYearStatus::Open);
}

// ===========================================================================
// Story 14-2 — reopen : POST /api/v1/fiscal-years/{id}/reopen (Admin-only)
// ===========================================================================

/// Crée un user `Comptable` (Comptable+ mais PAS Admin) pour les tests RBAC de
/// la réouverture (Admin-only, plus strict que la clôture).
async fn create_comptable_user_and_login(app: &TestApp, pool: &MySqlPool) -> String {
    use kesh_db::entities::{NewUser, Role};

    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();

    let password_plain = "comptable-test-pw-12345";
    let hash = kesh_api::auth::password::hash_password(password_plain).expect("hash");
    kesh_db::repositories::users::create(
        pool,
        NewUser {
            username: "comptable".into(),
            password_hash: hash,
            role: Role::Comptable,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("create comptable user");

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "comptable", "password": password_plain }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "comptable login should succeed");
    let body: serde_json::Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

/// Crée un exercice via l'API puis le clôture ; retourne son id.
async fn create_and_close_fy(app: &TestApp, token: &str, name: &str, year: i32) -> i64 {
    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(token))
        .json(&json!({
            "name": name,
            "startDate": format!("{year}-01-01"),
            "endDate": format!("{year}-12-31"),
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/close")))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "close should succeed for {name}");
    id
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_admin_happy_path(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &token, "Exercice 2027", 2027).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": "Correction TVA Q3 oubliée" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["status"], "Open");

    // Audit : entrée fiscal_year.reopened avec motif.
    let entries = audit_log::find_by_entity(&pool, "fiscal_year", id, 10)
        .await
        .unwrap();
    let entry = entries
        .iter()
        .find(|e| e.action == "fiscal_year.reopened")
        .expect("reopened audit entry");
    assert_eq!(
        entry.details_json.as_ref().unwrap()["motif"],
        "Correction TVA Q3 oubliée"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_comptable_returns_403(pool: MySqlPool) {
    let (app, admin_token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &admin_token, "Exercice 2027", 2027).await;
    let comptable_token = create_comptable_user_and_login(&app, &pool).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&comptable_token))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        403,
        "Comptable → 403 (réouverture Admin-only)"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_consultation_returns_403(pool: MySqlPool) {
    let (app, admin_token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &admin_token, "Exercice 2027", 2027).await;
    let consultation_token = create_consultation_user_and_login(&app, &pool).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&consultation_token))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_without_auth_returns_401(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &token, "Exercice 2027", 2027).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_via_pat_returns_403(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &token, "Exercice 2027", 2027).await;

    // Crée une clé PAT read-write via l'endpoint HTTP (JWT admin).
    let create = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "ci-pat", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(create.status(), 201);
    let key = create.json::<serde_json::Value>().await.unwrap()["key"]
        .as_str()
        .unwrap()
        .to_string();

    // Réouverture via PAT → 403 (opération privilégiée, ensure_not_pat, D5).
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", format!("Bearer {key}"))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403, "réouverture via PAT → 403");
    // Code-review Pass 3 (F3) — asserter le CODE prouve que le 403 ne vient pas
    // du middleware RBAC : la clé PAT porte le rôle Admin de son créateur, donc
    // `require_admin_role` passe. Le raisonnement reste entier ; seule la garde
    // qui refuse a changé.
    //
    // Story 22-4a (#167) — c'est désormais la COUCHE posée sur `admin_routes`
    // qui répond, avant le handler ; son `ensure_not_pat` (D3) subsiste sans
    // être atteint, et son câblage est prouvé par l'assertion de source de
    // `admin_pat_denied_e2e`.
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "API_KEY_ADMIN_FORBIDDEN");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_empty_motif_returns_400(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &token, "Exercice 2027", 2027).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": "   " }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_motif_too_long_returns_400(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &token, "Exercice 2027", 2027).await;

    let long_motif = "x".repeat(501);
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": long_motif }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// M2 (code-review Pass 1) — borne EXACTE : un motif de 500 caractères (==
/// `REOPEN_MOTIF_MAX`) est **accepté** (200). Caractérise la stricte inégalité
/// `> REOPEN_MOTIF_MAX` : une régression `>` → `>=` casserait ce test.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_motif_exactly_max_is_accepted(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let id = create_and_close_fy(&app, &token, "Exercice 2027", 2027).await;

    let motif = "x".repeat(500);
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": motif }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "motif de 500 caractères doit être accepté"
    );
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["status"], "Open");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_other_company_returns_404(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    use kesh_db::entities::{Language, NewCompany, NewFiscalYear, OrgType};
    let other_company = kesh_db::repositories::companies::create(
        &pool,
        NewCompany {
            name: "Other SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap();
    let other_fy = kesh_db::repositories::fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: other_company.id,
            name: "Other FY 2027".into(),
            start_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: chrono::NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{}/reopen", other_fy.id)))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "anti-énumération cross-tenant → 404");
}

/// P1-C1 — exercice déjà ouvert → 409 ILLEGAL_STATE_TRANSITION avec message
/// DISTINCT (error-fiscal-year-already-open), pas le générique.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_already_open_returns_409_distinct_message(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Exercice ouvert (jamais clos).
    let create: serde_json::Value = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(
            &json!({ "name": "Exercice 2027", "startDate": "2027-01-01", "endDate": "2027-12-31" }),
        )
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = create["id"].as_i64().unwrap();

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/reopen")))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION");
    let msg = body["error"]["message"].as_str().unwrap();
    // fr-CH localisé DISTINCT — PAS le générique « Transition d'état interdite ».
    assert!(
        msg.contains("déjà ouvert"),
        "expected distinct already-open message, got: {msg}"
    );
    assert!(
        !msg.contains("Transition d'état interdite"),
        "must not be the generic log-only message, got: {msg}"
    );
}

/// P1-C1 — garde LIFO violée → 409 avec message DISTINCT
/// (error-fiscal-year-reopen-blocked), différent du message already-open.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopen_lifo_blocked_returns_409_distinct_message(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;

    // Deux exercices clos ; rouvrir le plus ancien alors que le plus récent
    // reste clos → LIFO bloqué.
    let id2025 = create_and_close_fy(&app, &token, "Exercice 2025", 2025).await;
    let _id2026 = create_and_close_fy(&app, &token, "Exercice 2026", 2026).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{id2025}/reopen")))
        .header("Authorization", auth(&token))
        .json(&json!({ "motif": "tentative" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION");
    let msg = body["error"]["message"].as_str().unwrap();
    assert!(
        msg.contains("postérieur"),
        "expected distinct LIFO-blocked message, got: {msg}"
    );
    assert!(
        !msg.contains("déjà ouvert") && !msg.contains("Transition d'état interdite"),
        "LIFO message must differ from already-open and generic, got: {msg}"
    );
}

/// Story 25-4-c3-a2 (#476) — de bout en bout, chemin « production » : l'étape 4
/// sème le plan PME **livré** (aucun plan minimal posé avant), la finalisation —
/// une autre requête — crée les réglages de facturation, et le compte de
/// différences d'arrondi y est désigné d'office : le `6940` que le plan marque.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn path_b_finalize_designates_the_charts_marked_accounts(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    run_path_b_until_finalize(&app, &token).await;
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "{}",
        resp.text().await.unwrap_or_default()
    );

    let rounding: Option<i64> = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .expect("réglages créés");
    let expected: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '6940'")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .expect("le plan livré porte le 6940");
    assert_eq!(
        rounding,
        Some(expected),
        "le compte marqué est désigné d'office"
    );

    // Story 25-4-d1 (#384) — les comptes des natures d'écart soldé que le plan
    // PME marque : 3800 (escompte), 6900 (frais bancaires), 3805 (pertes).
    for (column, number) in [
        ("default_discount_account_id", "3800"),
        ("default_bank_fees_account_id", "6900"),
        ("default_bad_debt_account_id", "3805"),
    ] {
        let designated: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {column} FROM company_invoice_settings WHERE company_id = ?"
        )))
        .bind(company_id)
        .fetch_one(&pool)
        .await
        .expect("réglages créés");
        let expected: i64 =
            sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = ?")
                .bind(company_id)
                .bind(number)
                .fetch_one(&pool)
                .await
                .unwrap_or_else(|e| panic!("le plan livré porte le {number} : {e}"));
        assert_eq!(designated, Some(expected), "{column} désigné d'office");
    }
}

// ---------------------------------------------------------------------------
// Story 15-12a (#543) — les exercices se clôturent dans l'ordre
// ---------------------------------------------------------------------------

/// Crée un exercice `année` (1er janvier – 31 décembre) via l'API ; rend son id.
async fn create_fy(app: &TestApp, token: &str, year: i32) -> i64 {
    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(token))
        .json(&json!({
            "name": format!("Exercice {year}"),
            "startDate": format!("{year}-01-01"),
            "endDate": format!("{year}-12-31"),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "création de l'exercice {year}");
    let body: serde_json::Value = resp.json().await.unwrap();
    body["id"].as_i64().unwrap()
}

async fn close_fy(app: &TestApp, token: &str, id: i64) -> reqwest::Response {
    app.client
        .post(app.url(&format!("/api/v1/fiscal-years/{id}/close")))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap()
}

/// AC 4 — la clôture d'un exercice précédé d'un exercice ouvert rend **409
/// `EARLIER_FISCAL_YEAR_OPEN`**, corps complet : `details` nommant l'exercice à
/// clôturer d'abord, message de `error-fiscal-year-close-earlier-open`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn close_with_an_earlier_open_year_returns_409_earlier_fiscal_year_open(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let y2026 = create_fy(&app, &token, 2026).await;
    let y2027 = create_fy(&app, &token, 2027).await;

    let resp = close_fy(&app, &token, y2027).await;
    assert_eq!(resp.status(), 409);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "EARLIER_FISCAL_YEAR_OPEN");
    assert_eq!(body["error"]["details"]["fiscalYearId"], y2026);
    assert_eq!(body["error"]["details"]["fiscalYearName"], "Exercice 2026");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.starts_with("Clôturez d’abord « Exercice 2026 », plus ancien et encore ouvert"),
        "message attendu de error-fiscal-year-close-earlier-open, obtenu : {msg}"
    );

    // Dans l'ordre : 200, puis 200.
    assert_eq!(close_fy(&app, &token, y2026).await.status(), 200);
    assert_eq!(close_fy(&app, &token, y2027).await.status(), 200);
}

/// AC 5 — `POST /fiscal-years` sous un exercice clos rend **400
/// `LATER_FISCAL_YEAR_CLOSED`**, corps complet, message **propre à la
/// création** (`error-fiscal-year-create-later-closed`, C-15-12a-1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_before_a_closed_year_returns_400_later_fiscal_year_closed(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let y2026 = create_fy(&app, &token, 2026).await;
    assert_eq!(close_fy(&app, &token, y2026).await.status(), 200);

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2025",
            "startDate": "2025-01-01",
            "endDate": "2025-12-31"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "LATER_FISCAL_YEAR_CLOSED");
    assert_eq!(body["error"]["details"]["fiscalYearId"], y2026);
    assert_eq!(body["error"]["details"]["fiscalYearName"], "Exercice 2026");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.starts_with("« Exercice 2026 », postérieur, est clôturé (le plus proche)")
            && msg.contains("aucun exercice ne peut être créé avant sa date de début"),
        "message de création attendu, obtenu : {msg}"
    );
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM fiscal_years WHERE name = 'Exercice 2025'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 0, "rien n'est inséré");
}

/// Story 37-1 (AC-2, AC-3 bis, D-CR7-2) — les exercices exposent `multiCurrency`,
/// `openingRateKind` et `closingRateKind` (toujours présents) ; dans une société
/// multi-devises, `POST /fiscal-years` avant un exercice mono-devise rend **400
/// `LATER_FISCAL_YEAR_MONO_CURRENCY`**, mêmes `details` que
/// `LATER_FISCAL_YEAR_CLOSED`, message propre ; rien n'est inséré ni audité.
/// L'activation (phase suivante) est simulée en SQL direct.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_before_a_mono_currency_year_returns_400_later_fiscal_year_mono_currency(
    pool: MySqlPool,
) {
    let (app, token) = bootstrap_admin(&pool).await;
    let y2026 = create_fy(&app, &token, 2026).await;

    // Lecture : mono-devise, genres `day`, en liste et au détail.
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/fiscal-years/{y2026}")))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let detail: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(detail["multiCurrency"], false);
    assert_eq!(detail["openingRateKind"], "day");
    assert_eq!(detail["closingRateKind"], "day");

    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE fiscal_years SET closing_rate_kind = 'month' WHERE id = ?")
        .bind(y2026)
        .execute(&pool)
        .await
        .unwrap();
    let audits_avant: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'fiscal_year.created'")
            .fetch_one(&pool)
            .await
            .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2025",
            "startDate": "2025-01-01",
            "endDate": "2025-12-31"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "LATER_FISCAL_YEAR_MONO_CURRENCY");
    assert_eq!(body["error"]["details"]["fiscalYearId"], y2026);
    assert_eq!(body["error"]["details"]["fiscalYearName"], "Exercice 2026");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.starts_with("« Exercice 2026 », postérieur, est mono-devise"),
        "message de error-fiscal-year-create-later-mono-currency attendu, obtenu : {msg}"
    );
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM fiscal_years WHERE name = 'Exercice 2025'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 0, "rien n'est inséré");
    let audits_apres: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'fiscal_year.created'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(audits_apres, audits_avant, "rien n'est audité");

    // Après lui : multi-devises, ouverture reprise de sa clôture `month`.
    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice 2027",
            "startDate": "2027-01-01",
            "endDate": "2027-12-31"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let cree: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(cree["multiCurrency"], true);
    assert_eq!(cree["openingRateKind"], "month");
    assert_eq!(cree["closingRateKind"], "day");

    let resp = app
        .client
        .get(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    let liste: serde_json::Value = resp.json().await.unwrap();
    for fy in liste.as_array().expect("liste") {
        assert!(fy.get("multiCurrency").is_some(), "{fy}");
        assert!(fy.get("openingRateKind").is_some(), "{fy}");
        assert!(fy.get("closingRateKind").is_some(), "{fy}");
    }
}

/// AC 4 / AC 5 (revue P1, E5) — les deux refus neufs atteignent une
/// **intégration** : avec une clé d'API `read-write`, la clôture hors d'ordre rend
/// `409 EARLIER_FISCAL_YEAR_OPEN` et la création sous un exercice clos `400
/// LATER_FISCAL_YEAR_CLOSED` (le « changement de contrat » du CHANGELOG).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn both_refusals_reach_a_read_write_api_key(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let y2026 = create_fy(&app, &token, 2026).await;
    let y2027 = create_fy(&app, &token, 2027).await;

    let create = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "integration", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(create.status(), 201);
    let key = create.json::<serde_json::Value>().await.unwrap()["key"]
        .as_str()
        .unwrap()
        .to_string();
    let bearer = format!("Bearer {key}");

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{y2027}/close")))
        .header("Authorization", &bearer)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409, "clôture hors d'ordre par clé");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "EARLIER_FISCAL_YEAR_OPEN");
    assert_eq!(body["error"]["details"]["fiscalYearId"], y2026);

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/fiscal-years/{y2026}/close")))
        .header("Authorization", &bearer)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "clôture dans l'ordre par clé");

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", &bearer)
        .json(&json!({
            "name": "Exercice 2025",
            "startDate": "2025-01-01",
            "endDate": "2025-12-31"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "création sous un exercice clos par clé");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "LATER_FISCAL_YEAR_CLOSED");
    assert_eq!(body["error"]["details"]["fiscalYearId"], y2026);
}

/// AC 5 — précédence : une demande qui **chevauche** un exercice et précède un
/// exercice clos rend **`400 VALIDATION_ERROR`**, message
/// `error-fiscal-year-overlap` — le pré-contrôle existant parle d'abord.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_overlapping_and_before_a_closed_year_returns_the_overlap(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let y2024 = create_fy(&app, &token, 2024).await;
    let y2026 = create_fy(&app, &token, 2026).await;
    assert_eq!(close_fy(&app, &token, y2024).await.status(), 200);
    assert_eq!(close_fy(&app, &token, y2026).await.status(), 200);

    let resp = app
        .client
        .post(app.url("/api/v1/fiscal-years"))
        .header("Authorization", auth(&token))
        .json(&json!({
            "name": "Exercice décalé",
            "startDate": "2024-07-01",
            "endDate": "2025-06-30"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("chevauche") || msg.contains("overlap"),
        "message de chevauchement attendu, obtenu : {msg}"
    );
}
