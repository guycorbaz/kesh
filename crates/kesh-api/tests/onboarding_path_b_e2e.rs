//! Tests E2E API — Onboarding Chemin B (Story 2.3).

mod common;

use std::sync::Arc;

use chrono::TimeDelta;
use common::create_test_company;
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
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

/// Helper : advance through shared steps (language + mode) to step=2
async fn advance_to_step_2(app: &TestApp, token: &str) {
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

// --- Tests ---

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn start_production_advances_to_step_3(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 3);
    assert_eq!(body["isDemo"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn org_type_invalid_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    app.client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(&token))
        .json(&json!({ "orgType": "Invalid" }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_validates_ide(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    // Advance to step 5
    app.client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(&token))
        .json(&json!({ "orgType": "Pme" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/accounting-language"))
        .header("Authorization", auth(&token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();

    // Invalid IDE
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Test SA", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}, "ideNumber": "INVALID" }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    // Story v017-6 (#832) — le message de `kesh-core` nomme déjà le champ : la
    // route ne le préfixe pas une seconde fois (« IDE invalide : Numéro IDE
    // invalide : … » avant le correctif). Égalité exacte, entrée synthétique.
    assert_eq!(
        body["error"]["message"],
        "Numéro IDE invalide : doit commencer par CHE"
    );
}

/// Story v017-2 (#809, AC-8) — le contrat du refus que l'assistant affiche désormais :
/// un pays écrit en toutes lettres (« Suisse ») est refusé en 400 `VALIDATION_ERROR`,
/// avec un motif qui dit la forme attendue, et l'étape n'avance pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_country_name(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    for (path, body) in [
        ("/api/v1/onboarding/start-production", None),
        (
            "/api/v1/onboarding/org-type",
            Some(json!({ "orgType": "Pme" })),
        ),
        (
            "/api/v1/onboarding/accounting-language",
            Some(json!({ "language": "FR" })),
        ),
    ] {
        let mut req = app
            .client
            .post(app.url(path))
            .header("Authorization", auth(&token));
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.unwrap();
        assert_eq!(resp.status(), 200, "{path}");
    }

    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Test SA", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"Suisse"}, "ideNumber": null }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let message = body["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("code ISO à 2 lettres"),
        "motif inattendu : {message}"
    );

    let resp = app
        .client
        .get(app.url("/api/v1/onboarding/state"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 5);
}

/// Story v0174-correctifs-2 (#817, AC-2.7) — un code de deux lettres hors de la
/// liste ISO (« XX ») est refusé à l'étape des coordonnées, en 400
/// `VALIDATION_ERROR` qui le nomme ; l'étape n'avance pas, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_unknown_iso_country_817(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;
    for (path, body) in [
        ("/api/v1/onboarding/start-production", None),
        (
            "/api/v1/onboarding/org-type",
            Some(json!({ "orgType": "Pme" })),
        ),
        (
            "/api/v1/onboarding/accounting-language",
            Some(json!({ "language": "FR" })),
        ),
    ] {
        let mut req = app
            .client
            .post(app.url(path))
            .header("Authorization", auth(&token));
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.unwrap();
        assert_eq!(resp.status(), 200, "{path}");
    }
    let avant: Vec<(String, String)> =
        sqlx::query_as("SELECT name, address_country FROM companies ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Test SA", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"XX"}, "ideNumber": null }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let message = body["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("« XX »"), "motif inattendu : {message}");

    let apres: Vec<(String, String)> =
        sqlx::query_as("SELECT name, address_country FROM companies ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(apres, avant, "rien d'écrit");
    let resp = app
        .client
        .get(app.url("/api/v1/onboarding/state"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 5);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_path_b_flow(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    // Step 2→3: start production
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Step 3→4: org type
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(&token))
        .json(&json!({ "orgType": "Independant" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Step 4→5: accounting language
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/accounting-language"))
        .header("Authorization", auth(&token))
        .json(&json!({ "language": "DE" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Step 5→6: coordinates
    let resp = app.client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Ma Société SA", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}, "ideNumber": "CHE-109.322.551" }))
        .send().await.unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 6);

    // Step 6→7: bank account
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/bank-account"))
        .header("Authorization", auth(&token))
        .json(&json!({ "bankName": "UBS", "iban": "CH93 0076 2011 6238 5295 7", "qrIban": null }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 7);
    assert_eq!(body["isDemo"], false);

    // Story 15-7a1 (test 8) — finalisation, puis état après `finalize`. Seul test
    // qui traverse les quatre fonctions du socle par la route de production :
    // `bulk_create_from_chart` (accounting-language), `upsert_primary`
    // (bank-account), `insert_with_defaults_in_tx` et
    // `seed_default_swiss_rates_in_tx` (finalize).
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 8);

    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let categories: Vec<String> =
        sqlx::query_scalar("SELECT category FROM vat_rates WHERE company_id = ? ORDER BY id")
            .bind(company_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    // Story tva1-1a (AC-9) : les quatre taux de 2024, puis les quatre de 2018-2023
    // posés par l'installation du jeu suisse, dans l'ordre de `DEFAULT_SWISS_RATES`.
    assert_eq!(
        categories,
        [
            "normal", "special", "reduced", "exempt", "normal", "special", "reduced", "exempt"
        ]
    );
    let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_codes WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        codes, 31,
        "le jeu suisse de codes TVA (Story 81-1c ; 83-4a : deux familles d'acquisitions ; 85-7a : l'achat sans impôt préalable ; 85-6b1 : les services à un assujetti de l'UE)"
    );
    let settings_rows: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings WHERE company_id = ?")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(settings_rows, 1, "une ligne de réglages de facturation");
    // Story 31-5 (#707, AC2, C-31-5-3) — le chemin production ne désigne AUCUN
    // compte de TVA : un assujetti les désigne dans Administration → Facturation,
    // et un non-assujetti qui saisirait un taux par erreur voit la validation
    // refusée au lieu d'écrire de la TVA due. Seule la démonstration les désigne.
    // Garde éprouvée par la mutation M8 (appel de la désignation dans `finalize`).
    let (vat_payable, vat_recoverable, vat_decompte): (Option<i64>, Option<i64>, Option<i64>) =
        sqlx::query_as(
            "SELECT default_vat_payable_account_id, default_vat_recoverable_account_id, \
                    default_vat_decompte_account_id \
             FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(vat_payable, None, "TVA due non désignée en production");
    assert_eq!(
        vat_recoverable, None,
        "impôt préalable non désigné en production"
    );
    assert_eq!(vat_decompte, None, "décompte TVA non désigné en production");
    // `user.created` : bootstrap (`ensure_admin_user`), avant toute route ; puis
    // la séquence de l'onboarding (Story 15-7a2, AC 2). Société de
    // `create_test_company` (non provisoire, `Independant`, FR/FR) : la langue
    // FR et le type `Independant` ne changent rien, d'où l'absence de
    // `company.updated` pour `language` et `org-type` ; les coordonnées ne
    // portent pas la levée du drapeau provisoire.
    let actions = common::audit_sequence(&pool).await;
    assert_eq!(
        actions,
        [
            "user.created",
            "installation.step_completed",
            "installation.ui_mode_changed",
            "installation.step_completed",
            "installation.step_completed",
            "installation.step_completed",
            "company.updated",
            "account.chart_loaded",
            "installation.step_completed",
            "company.updated",
            "installation.step_completed",
            "bank_account.created",
            "installation.step_completed",
            "company_invoice_settings.created",
            "vat_rate.created",
            "vat_rate.created",
            "vat_rate.created",
            "vat_rate.created",
            "vat_code.swiss_set_installed",
            "fiscal_year.created",
            "installation.step_completed",
        ]
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn skip_bank_advances_to_step_7(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    // Advance to step 6
    app.client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(&token))
        .json(&json!({ "orgType": "Association" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/accounting-language"))
        .header("Authorization", auth(&token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Mon Asso", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}, "ideNumber": null }))
        .send()
        .await
        .unwrap();

    // Skip bank
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/skip-bank"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 7);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bank_account_validates_iban(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_2(&app, &token).await;

    // Advance to step 6
    app.client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(&token))
        .json(&json!({ "orgType": "Pme" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/accounting-language"))
        .header("Authorization", auth(&token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Test", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}, "ideNumber": null }))
        .send()
        .await
        .unwrap();

    // Invalid IBAN
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/bank-account"))
        .header("Authorization", auth(&token))
        .json(&json!({ "bankName": "UBS", "iban": "INVALID", "qrIban": null }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");

    // Story v017-6 (#832) — chaque refus dit son mot une fois, et désigne le
    // bon champ. Égalités exactes, entrées synthétiques ; l'IBAN valide est
    // l'exemple de la suite (`full_path_b_flow`), son QR-IID 00762 hors plage.
    let cas = [
        // (b) IBAN mal formé : le message de `kesh-core`, sans second préfixe.
        (
            json!({ "bankName": "UBS", "iban": "BAD", "qrIban": null }),
            "IBAN invalide : trop court",
        ),
        // (c) QR-IBAN mal formé : `QrIban::new` propage l'erreur d'IBAN, que la
        // route étiquette du champ QR-IBAN (sinon « IBAN invalide : … »).
        (
            json!({ "bankName": "UBS", "iban": "CH93 0076 2011 6238 5295 7", "qrIban": "BAD" }),
            "QR-IBAN invalide : trop court",
        ),
        // (c, second cas) IBAN valide hors de la plage QR-IID : toute autre
        // variante passe telle quelle.
        (
            json!({ "bankName": "UBS", "iban": "CH93 0076 2011 6238 5295 7", "qrIban": "CH93 0076 2011 6238 5295 7" }),
            "QR-IBAN invalide : QR-IID 762 hors plage 30000-31999",
        ),
    ];
    for (corps, attendu) in cas {
        let resp = app
            .client
            .post(app.url("/api/v1/onboarding/bank-account"))
            .header("Authorization", auth(&token))
            .json(&corps)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400, "corps {corps}");
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "corps {corps}");
        assert_eq!(body["error"]["message"], attendu, "corps {corps}");
    }
}

/// Story v011-2 (Issue #120) — fresh install : pas de `create_test_company`, le
/// bootstrap crée lui-même la company stub (`is_stub=TRUE`). `GET /state` expose
/// `isStub=true` à step 0 (AC #8-9, #14e), et le flag retombe à `false` une fois
/// les coordonnées renseignées (AC #10, #15).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fresh_install_stub_exposed_then_cleared_by_coordinates(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    // PAS de create_test_company : le bootstrap doit créer la company stub.
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;

    // GET /state : step 0 + isStub true (company issue du bootstrap stub).
    let resp = app
        .client
        .get(app.url("/api/v1/onboarding/state"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 0);
    assert_eq!(body["isStub"], true);

    // Avance jusqu'aux coordonnées (step 5→6).
    advance_to_step_2(&app, &token).await;
    app.client
        .post(app.url("/api/v1/onboarding/start-production"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/org-type"))
        .header("Authorization", auth(&token))
        .json(&json!({ "orgType": "Pme" }))
        .send()
        .await
        .unwrap();
    app.client
        .post(app.url("/api/v1/onboarding/accounting-language"))
        .header("Authorization", auth(&token))
        .json(&json!({ "language": "FR" }))
        .send()
        .await
        .unwrap();

    // set_coordinates → isStub doit retomber à false.
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(&token))
        .json(&json!({ "name": "Vraie Société SA", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}, "ideNumber": null }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 6);
    assert_eq!(body["isStub"], false);

    // Persistance : GET /state reflète isStub=false.
    let resp = app
        .client
        .get(app.url("/api/v1/onboarding/state"))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["isStub"], false);
}

// ─── Story 36-19 (#1200, refs #987) : la finalisation complète les comptes vides ───

/// Le message du refus de la finalisation, au gabarit de la fiche (D5).
fn finalize_refusal(phrases: &[&str]) -> String {
    format!(
        "La configuration ne peut pas se terminer. {} Réessayez ensuite.",
        phrases.join(" ")
    )
}

/// Étapes 2 à 7, sans compte bancaire à l'étape 6 (`skip-bank`), plan
/// `Independant` ; rend l'identifiant de la société.
async fn advance_to_step_7_without_bank(app: &TestApp, token: &str, pool: &MySqlPool) -> i64 {
    advance_to_step_2(app, token).await;
    for (path, body) in [
        ("/api/v1/onboarding/start-production", json!(null)),
        (
            "/api/v1/onboarding/org-type",
            json!({ "orgType": "Independant" }),
        ),
        (
            "/api/v1/onboarding/accounting-language",
            json!({ "language": "FR" }),
        ),
        (
            "/api/v1/onboarding/coordinates",
            json!({ "name": "Vierge SA", "address": {"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}, "ideNumber": null }),
        ),
        ("/api/v1/onboarding/skip-bank", json!(null)),
    ] {
        let mut req = app
            .client
            .post(app.url(path))
            .header("Authorization", auth(token));
        if !body.is_null() {
            req = req.json(&body);
        }
        let resp = req.send().await.unwrap();
        assert_eq!(resp.status(), 200, "montage : {path}");
    }
    sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `GET /api/v1/company/invoice-settings` — ce qu'appellent le journal, les
/// comptes bancaires et les factures avant la fin de l'assistant.
async fn get_invoice_settings(app: &TestApp, token: &str) -> serde_json::Value {
    let resp = app
        .client
        .get(app.url("/api/v1/company/invoice-settings"))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

async fn post_finalize(app: &TestApp, token: &str) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/onboarding/finalize"))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap()
}

async fn role_account(pool: &MySqlPool, company_id: i64, role: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND singleton_role = ?")
        .bind(company_id)
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `POST /api/v1/bank-accounts` lié au compte `account_id`.
async fn post_linked_bank_account(app: &TestApp, token: &str, account_id: i64) {
    let resp = app
        .client
        .post(app.url("/api/v1/bank-accounts"))
        .header("Authorization", auth(token))
        .json(&json!({
            "bankName": "PostFinance",
            "iban": "CH3908704016075473007",
            "journalAccountId": account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "montage : compte bancaire lié créé");
}

/// L'état observable que la finalisation ne doit pas toucher quand elle refuse.
async fn unwritten_state(pool: &MySqlPool) -> (Vec<String>, i64, Option<i32>) {
    let step: i64 = sqlx::query_scalar("SELECT step_completed FROM onboarding_state LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    let version: Option<i32> =
        sqlx::query_scalar("SELECT version FROM company_invoice_settings LIMIT 1")
            .fetch_optional(pool)
            .await
            .unwrap();
    (common::audit_sequence(pool).await, step, version)
}

/// T-H1 (AC1, AC5) — un `GET` des réglages à l'étape 7 crée la ligne vierge ; la
/// finalisation la complète au lieu de refuser : `200`, étape 8, comptes de rôle
/// posés, `version` 2, et l'audit porte `company_invoice_settings.updated`
/// (`trigger` = `onboarding`) à la place de `…created`. Puis T-H4 (AC6).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn finalize_completes_settings_created_by_an_earlier_get(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    let company_id = advance_to_step_7_without_bank(&app, &token, &pool).await;
    let vierge = get_invoice_settings(&app, &token).await;
    assert!(vierge["defaultReceivableAccountId"].is_null(), "montage");
    assert_eq!(vierge["version"], 1, "montage");

    let resp = post_finalize(&app, &token).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 8);

    let s = get_invoice_settings(&app, &token).await;
    assert_eq!(
        s["defaultReceivableAccountId"],
        role_account(&pool, company_id, "Receivable").await
    );
    assert_eq!(
        s["defaultRevenueAccountId"],
        role_account(&pool, company_id, "DefaultRevenue").await
    );
    assert_eq!(
        s["defaultPayableAccountId"],
        role_account(&pool, company_id, "Payable").await
    );
    assert!(s["defaultVatPayableAccountId"].is_null());
    assert_eq!(s["version"], 2);

    let actions = common::audit_sequence(&pool).await;
    assert_eq!(
        &actions[actions.len() - 8..],
        [
            "company_invoice_settings.updated",
            "vat_rate.created",
            "vat_rate.created",
            "vat_rate.created",
            "vat_rate.created",
            "vat_code.swiss_set_installed",
            "fiscal_year.created",
            "installation.step_completed",
        ],
        "séquence de la finalisation"
    );
    assert!(
        !actions
            .iter()
            .any(|a| a == "company_invoice_settings.created"),
        "pas de `…created` pour une ligne qui existait"
    );
    let details: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'company_invoice_settings.updated'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["trigger"], "onboarding");
    assert!(details["before"]["defaultReceivableAccountId"].is_null());
    assert_eq!(
        details["after"]["defaultReceivableAccountId"],
        s["defaultReceivableAccountId"]
    );
    assert_eq!(details["after"]["version"], 2);

    // T-H4 (AC6) — l'écran ouvert avant la finalisation renvoie `version` 1 : 409,
    // et les comptes complétés restent.
    let mut stale = vierge.clone();
    stale.as_object_mut().unwrap().remove("companyId");
    let resp = app
        .client
        .put(app.url("/api/v1/company/invoice-settings"))
        .header("Authorization", auth(&token))
        .json(&stale)
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        409,
        "écran périmé : conflit, pas d'effacement"
    );
    let apres = get_invoice_settings(&app, &token).await;
    assert_eq!(
        apres["defaultReceivableAccountId"],
        s["defaultReceivableAccountId"]
    );
    assert_eq!(apres["version"], 2);
}

/// T-H2 (AC4 a) et T-H2e (AC4 e) — le refus dit ce qui manque : un rôle absent,
/// puis les deux, débiteurs d'abord ; rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn finalize_refusal_names_each_missing_role(pool: MySqlPool) {
    const DEBITEURS: &str = "Compte débiteurs : le réglage est vide et aucun compte actif du plan comptable ne porte le rôle « Créances clients » — désignez-le dans Administration → Facturation, ou attribuez ce rôle à un compte dans le plan comptable.";
    const PRODUIT: &str = "Compte de produit par défaut : le réglage est vide et aucun compte actif du plan comptable ne porte le rôle « Produit par défaut » — désignez-le dans Administration → Facturation, ou attribuez ce rôle à un compte dans le plan comptable.";

    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    let company_id = advance_to_step_7_without_bank(&app, &token, &pool).await;
    get_invoice_settings(&app, &token).await;

    for (roles, phrases) in [
        (vec!["Receivable"], vec![DEBITEURS]),
        (
            vec!["Receivable", "DefaultRevenue"],
            vec![DEBITEURS, PRODUIT],
        ),
    ] {
        for role in &roles {
            sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND role = ?")
                .bind(company_id)
                .bind(role)
                .execute(&pool)
                .await
                .unwrap();
        }
        let avant = unwritten_state(&pool).await;
        let resp = post_finalize(&app, &token).await;
        assert_eq!(resp.status(), 400, "{roles:?}");
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{roles:?}");
        assert_eq!(
            body["error"]["message"],
            finalize_refusal(&phrases),
            "{roles:?}"
        );
        assert_eq!(
            unwritten_state(&pool).await,
            avant,
            "{roles:?} : rien d'écrit"
        );
    }
}

/// T-H3 (AC4 c) — un compte bancaire lié au compte de rôle débiteurs à l'étape
/// 7 : la finalisation refuse et dit comment faire ; avec un correctif sans la
/// garde (M6a), elle rendrait 200 et désignerait un compte lié.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn finalize_refuses_a_receivable_role_account_linked_to_a_bank_account(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    let company_id = advance_to_step_7_without_bank(&app, &token, &pool).await;
    get_invoice_settings(&app, &token).await;
    let receivable = role_account(&pool, company_id, "Receivable").await;
    post_linked_bank_account(&app, &token, receivable).await;

    let avant = unwritten_state(&pool).await;
    let resp = post_finalize(&app, &token).await;
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    assert_eq!(
        body["error"]["message"],
        finalize_refusal(&[
            "Compte débiteurs : le compte 1100, qui porte le rôle « Créances clients », est le compte du compte bancaire « PostFinance » — déliez ce compte bancaire dans Administration → Comptes bancaires (s'il est clos, rouvrez-le d'abord), ou désignez un autre compte débiteurs dans Administration → Facturation."
        ])
    );
    assert_eq!(unwritten_state(&pool).await, avant, "rien d'écrit");
}

/// T-H3d (AC4 bis d) — un compte bancaire lié au compte de rôle **créanciers** :
/// la finalisation aboutit, créanciers vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn finalize_leaves_payable_empty_when_linked_to_a_bank_account(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    let company_id = advance_to_step_7_without_bank(&app, &token, &pool).await;
    get_invoice_settings(&app, &token).await;
    let payable = role_account(&pool, company_id, "Payable").await;
    post_linked_bank_account(&app, &token, payable).await;

    let resp = post_finalize(&app, &token).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["stepCompleted"], 8);
    let s = get_invoice_settings(&app, &token).await;
    assert!(
        s["defaultPayableAccountId"].is_null(),
        "créanciers lié jamais désigné"
    );
    assert_eq!(
        s["defaultReceivableAccountId"],
        role_account(&pool, company_id, "Receivable").await
    );
}

/// AC11 (mutation M12) — le bras de `DefaultInvoiceAccountsUnavailable` lit
/// **sa** clé du catalogue chargé : le test unitaire du bras (`errors.rs`) ne
/// voit que le repli, égal au texte de la clé, et ne distingue donc pas une
/// autre clé. Ici le catalogue est chargé (`spawn_app` → `init_error_i18n`, la
/// locale de la configuration, `fr-CH`) : le message est le texte de
/// `error-default-invoice-accounts-unavailable`, non celui
/// d'`error-inactive-accounts`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn default_invoice_accounts_unavailable_reads_its_catalogue_key(pool: MySqlPool) {
    use axum::response::IntoResponse;
    use http_body_util::BodyExt;
    use kesh_db::errors::{
        DbError, DefaultInvoiceAccountCause, DefaultInvoiceSetting,
        UnavailableDefaultInvoiceAccount,
    };

    let _app = spawn_app(pool).await;
    let catalogue = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../kesh-i18n/locales/fr-CH/messages.ftl"
    ))
    .unwrap();
    let texte = |cle: &str| -> String {
        catalogue
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{cle} = ")))
            .unwrap_or_else(|| panic!("clé {cle} absente"))
            .to_string()
    };
    let resp =
        kesh_api::errors::AppError::Database(DbError::DefaultInvoiceAccountsUnavailable(vec![
            UnavailableDefaultInvoiceAccount {
                setting: DefaultInvoiceSetting::Revenue,
                cause: DefaultInvoiceAccountCause::NoRoleAccount,
            },
        ]))
        .into_response();
    assert_eq!(resp.status(), 400);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    assert_eq!(
        body["error"]["message"],
        texte("error-default-invoice-accounts-unavailable")
    );
    assert_ne!(
        body["error"]["message"],
        texte("error-inactive-accounts"),
        "montage : les deux textes diffèrent"
    );
}

// ─── Story 48-13 (#1226) : l'assistant juge le nom et l'adresse comme la QR-facture ───

/// Étapes 2 à 5 (type `Pme`, langue FR) : l'assistant attend les coordonnées.
async fn advance_to_step_5(app: &TestApp, token: &str) {
    advance_to_step_2(app, token).await;
    for (path, body) in [
        ("/api/v1/onboarding/start-production", None),
        (
            "/api/v1/onboarding/org-type",
            Some(json!({ "orgType": "Pme" })),
        ),
        (
            "/api/v1/onboarding/accounting-language",
            Some(json!({ "language": "FR" })),
        ),
    ] {
        let mut req = app
            .client
            .post(app.url(path))
            .header("Authorization", auth(token));
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.unwrap();
        assert_eq!(resp.status(), 200, "{path}");
    }
}

/// Une adresse valide pour la QR-facture (données factices).
fn adresse_valide() -> serde_json::Value {
    json!({"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"})
}

async fn post_coordinates(
    app: &TestApp,
    token: &str,
    body: serde_json::Value,
) -> (u16, serde_json::Value) {
    let resp = app
        .client
        .post(app.url("/api/v1/onboarding/coordinates"))
        .header("Authorization", auth(token))
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap())
}

/// Nom, prénom, nom de famille et adresse de chaque société : ce que
/// `set_coordinates` écrirait.
type CompanyRow = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

async fn companies_snapshot(pool: &MySqlPool) -> Vec<CompanyRow> {
    sqlx::query_as(
        "SELECT name, first_name, last_name, address_street, address_building, \
         address_postal_code, address_city, address_country FROM companies ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn step_completed(app: &TestApp, token: &str) -> serde_json::Value {
    let resp = app
        .client
        .get(app.url("/api/v1/onboarding/state"))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    body["stepCompleted"].clone()
}

/// AC6 — un nom que la QR-facture refuserait est refusé à l'assistant, en
/// `400 VALIDATION_ERROR`, sans rien écrire (société inchangée, étape toujours
/// à 5), et le message contient chacun des `attendus`.
///
/// Un cas par test, chacun sur sa base (revue P1, E7) : un cas accepté à tort
/// franchirait l'étape et fausserait le cas suivant ; ainsi une mutation montre
/// chaque cas rouge pour sa propre raison.
async fn assert_name_refused(pool: MySqlPool, corps: serde_json::Value, attendus: &[&str]) {
    let message = coordinates_refused(pool, corps).await;
    for attendu in attendus {
        assert!(
            message.contains(attendu),
            "« {attendu} » absent de « {message} »"
        );
    }
}

/// Le socle d'[`assert_name_refused`] : `400 VALIDATION_ERROR`, société
/// inchangée, étape toujours à 5 ; rend le message, que l'appelant juge.
async fn coordinates_refused(pool: MySqlPool, corps: serde_json::Value) -> String {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;
    let avant = companies_snapshot(&pool).await;

    let (status, body) = post_coordinates(&app, &token, corps).await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let message = body["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert_eq!(companies_snapshot(&pool).await, avant, "rien d'écrit");
    assert_eq!(step_completed(&app, &token).await, 5);
    message
}

/// #1343 (story v0200-corrections-mineures, AC10) — un champ fait de caractères
/// invisibles est refusé, et le message **commence** par le champ et le constat.
/// Lire le début du message, non le seul statut : un prénom U+200B rendait déjà
/// `400` par le contrôle QR du nom composé, avec un autre message (V1-11).
async fn assert_invisible_refused(pool: MySqlPool, corps: serde_json::Value, debut: &str) {
    let message = coordinates_refused(pool, corps).await;
    assert!(
        message.starts_with(debut),
        "« {message} » ne commence pas par « {debut} »"
    );
    assert!(
        message.contains("effacez le champ et saisissez-le de nouveau"),
        "le geste manque : « {message} »"
    );
}

/// AC10 — prénom fait du seul trait d'union conditionnel. Rouge : M11, M16.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_an_invisible_first_name_1343(pool: MySqlPool) {
    assert_invisible_refused(
        pool,
        json!({
            "name": "",
            "firstName": "\u{AD}",
            "lastName": "Dupont",
            "address": adresse_valide(),
            "ideNumber": null
        }),
        "Prénom : aucun caractère visible",
    )
    .await;
}

/// AC10 — nom fait du seul trait d'union conditionnel. Rouge : M12, M16.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_an_invisible_last_name_1343(pool: MySqlPool) {
    assert_invisible_refused(
        pool,
        json!({
            "name": "",
            "firstName": "Jean",
            "lastName": "\u{AD}",
            "address": adresse_valide(),
            "ideNumber": null
        }),
        "Nom : aucun caractère visible",
    )
    .await;
}

/// AC10 — prénom U+200B : **filet de message** ; sans la règle neuve, le contrôle QR
/// du nom composé rendait déjà 400, avec un autre message. Rouge : M11 (message).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_zero_width_first_name_with_its_own_message_1343(pool: MySqlPool) {
    assert_invisible_refused(
        pool,
        json!({
            "name": "",
            "firstName": "\u{200B}",
            "lastName": "Dupont",
            "address": adresse_valide(),
            "ideNumber": null
        }),
        "Prénom : aucun caractère visible",
    )
    .await;
}

/// AC10 (filet) — un prénom qui MÊLE invisible et visible passe, enregistré tel quel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_accept_a_mixed_first_name_as_typed_1343(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;
    let (status, body) = post_coordinates(
        &app,
        &token,
        json!({
            "name": "",
            "firstName": "Jean\u{AD}Pierre",
            "lastName": "Dupont",
            "address": adresse_valide(),
            "ideNumber": null
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let lignes = companies_snapshot(&pool).await;
    assert_eq!(lignes.len(), 1);
    // Story 94-6 (#1586) : le nom composé (celui qui part au PDF) est « prénom nom », tel que saisi.
    assert_eq!(lignes[0].0, "Jean\u{AD}Pierre Dupont");
    assert_eq!(lignes[0].1.as_deref(), Some("Jean\u{AD}Pierre"));
    assert_eq!(lignes[0].2.as_deref(), Some("Dupont"));
}

/// Story 94-6 (#1586) — prénom ET nom fournis : le nom de la société est « prénom nom », la
/// raison sociale `name` (non vide) est écartée. Mutations : M4 (`{l} {f}`) et M5 (bras
/// unique `body.name.trim()`) rougissent `lignes[0].0`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_compose_the_name_from_first_and_last_name_1586(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;
    let (status, body) = post_coordinates(
        &app,
        &token,
        json!({
            "name": "Démo SA",
            "firstName": "Marie",
            "lastName": "Dupont",
            "address": adresse_valide(),
            "ideNumber": null
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let lignes = companies_snapshot(&pool).await;
    assert_eq!(lignes.len(), 1);
    assert_eq!(lignes[0].0, "Marie Dupont");
    assert_eq!(lignes[0].1.as_deref(), Some("Marie"));
    assert_eq!(lignes[0].2.as_deref(), Some("Dupont"));
}

/// AC10 (filet) — prénom absent : `name` fait le nom de la société, comme avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_without_first_name_keep_the_company_name_1343(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;
    let (status, body) = post_coordinates(
        &app,
        &token,
        json!({ "name": "Démo SA", "address": adresse_valide(), "ideNumber": null }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let lignes = companies_snapshot(&pool).await;
    assert_eq!(lignes[0].0, "Démo SA");
    assert_eq!(lignes[0].1, None);
}

/// AC6, D5 — un « prénom nom » composé au-delà de 70 caractères est refusé :
/// c'est le nom **composé**, celui qui part au PDF, qui est jugé (chaque moitié
/// fait 35 caractères, le nom composé 71 avec l'espace). Story 119-2 (#1345) : le
/// refus parle du prénom et du nom, non d'une société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_composed_name_over_70_1226(pool: MySqlPool) {
    assert_name_refused(
        pool,
        json!({
            "name": "",
            "firstName": "P".repeat(35),
            "lastName": "F".repeat(35),
            "address": adresse_valide(),
            "ideNumber": null
        }),
        &["Le prénom et le nom", "70", "(71, espace compris)"],
    )
    .await;
}

/// AC6 — un nom de 71 caractères : le message dit `70` et le nombre saisi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_71_character_name_1226(pool: MySqlPool) {
    assert_name_refused(
        pool,
        json!({ "name": "N".repeat(71), "address": adresse_valide(), "ideNumber": null }),
        &["70", "(71)"],
    )
    .await;
}

/// AC6 — un caractère hors du jeu de la QR-facture, nommé avec son point de code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_name_character_the_qr_bill_refuses_1226(pool: MySqlPool) {
    assert_name_refused(
        pool,
        json!({ "name": "Démo 张 SA", "address": adresse_valide(), "ideNumber": null }),
        &["张", "U+5F20"],
    )
    .await;
}

/// AC6 — un nom fait du seul U+00AD est vide au sens de la QR-facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_soft_hyphen_only_name_1226(pool: MySqlPool) {
    assert_name_refused(
        pool,
        json!({ "name": "\u{00AD}", "address": adresse_valide(), "ideNumber": null }),
        &["obligatoire"],
    )
    .await;
}

/// AC6 (filet : ces noms étaient déjà acceptés) — un nom de 70 caractères portant
/// « & », « é » et « ’ » (U+2019), entouré d'espaces, est accepté et enregistré
/// **rogné**. Les caractères multi-octets en font aussi la preuve d'un compte en
/// caractères, non en octets.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_accepts_a_70_character_name_and_trims_it_1226(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;

    let debut = "Démo & Fils l\u{2019}Atelier ";
    let nom = format!("{debut}{}", "x".repeat(70 - debut.chars().count()));
    assert_eq!(nom.chars().count(), 70, "montage");
    let (status, body) = post_coordinates(
        &app,
        &token,
        json!({ "name": format!("  {nom}  "), "address": adresse_valide(), "ideNumber": null }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["stepCompleted"], 6);
    let lignes = companies_snapshot(&pool).await;
    assert_eq!(lignes.len(), 1);
    assert_eq!(lignes[0].0, nom, "nom enregistré rogné, entier");
}

/// AC7 — une rue ou une localité portant un caractère que la QR-facture n'admet
/// pas est refusée à l'assistant, le champ et le caractère nommés, sans rien
/// écrire (le défaut de #1097, pour l'adresse).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_an_address_character_the_qr_bill_refuses_1226(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;
    let avant = companies_snapshot(&pool).await;

    let cas = [
        (
            "rue",
            json!({"street":"Rue de l\u{02BC}Église","building":"1","postalCode":"1000","city":"Lausanne","country":"CH"}),
            "U+02BC",
        ),
        (
            "localité",
            json!({"street":"Rue Test","building":"1","postalCode":"1000","city":"Lausanne 张","country":"CH"}),
            "U+5F20",
        ),
    ];
    for (champ, adresse, point) in cas {
        let (status, body) = post_coordinates(
            &app,
            &token,
            json!({ "name": "Démo SA", "address": adresse, "ideNumber": null }),
        )
        .await;
        assert_eq!(status, 400, "{champ} : {body}");
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{champ}");
        let message = body["error"]["message"].as_str().unwrap_or_default();
        assert!(
            message.contains(&format!("le champ {champ} contient un caractère")),
            "{champ} : {message}"
        );
        assert!(message.contains(point), "{champ} : {message}");
        assert_eq!(
            companies_snapshot(&pool).await,
            avant,
            "{champ} : rien d'écrit"
        );
        assert_eq!(step_completed(&app, &token).await, 5, "{champ}");
    }
}

/// AC9 d (non-régression, ne rougit pas) — une société déjà configurée ne repasse
/// pas par l'assistant : l'étape 5 franchie, le même `POST` valide rend le refus
/// d'étape existant et la société reste inchangée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_after_step_5_leave_the_company_unchanged_1226(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;
    let (status, body) = post_coordinates(
        &app,
        &token,
        json!({ "name": "Démo SA", "address": adresse_valide(), "ideNumber": null }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let configuree = companies_snapshot(&pool).await;

    let (status, body) = post_coordinates(
        &app,
        &token,
        json!({ "name": "Autre Démo SA", "address": adresse_valide(), "ideNumber": null }),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "ONBOARDING_STEP_ALREADY_COMPLETED");
    assert_eq!(companies_snapshot(&pool).await, configuree);
    assert_eq!(step_completed(&app, &token).await, 6);
}

// ─── Story 48-15 (#1334) : le prénom et le nom, bornés chacun à 70 ───

/// AC3 — un **prénom seul** de 71 caractères (le nom de la société vient alors
/// de `name`) est refusé en `400 VALIDATION_ERROR` qui nomme « Prénom », sans
/// rien écrire. Sans la borne, il partait à `companies.first_name`
/// `VARCHAR(70)` et MariaDB rendait `DATA_LENGTH_OR_RANGE`, qui ne nomme rien.
/// Rouge sans le contrôle : M4.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_lone_71_character_first_name_1334(pool: MySqlPool) {
    assert_name_refused(
        pool,
        json!({
            "name": "Démo SA",
            "firstName": "P".repeat(71),
            "address": adresse_valide(),
            "ideNumber": null
        }),
        &["Prénom : 70 caractères maximum"],
    )
    .await;
}

/// AC3 — idem pour un **nom seul** de 71 caractères. Rouge sans le contrôle : M5.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_rejects_a_lone_71_character_last_name_1334(pool: MySqlPool) {
    assert_name_refused(
        pool,
        json!({
            "name": "Démo SA",
            "lastName": "N".repeat(71),
            "address": adresse_valide(),
            "ideNumber": null
        }),
        &["Nom : 70 caractères maximum"],
    )
    .await;
}

/// AC3 (filets) et AC9 — un prénom seul (ou un nom seul) de 70 est accepté et
/// enregistré entier : la borne égale la colonne. Rend la ligne enregistrée.
/// (Prénom 70 et nom 70 ensemble feraient un nom composé de 141, refusé par la
/// 48-13 : ce n'est pas le cas jugé ici.)
async fn assert_lone_70_accepted(pool: MySqlPool, cle: &str, valeur: &str) -> CompanyRow {
    let app = spawn_app(pool.clone()).await;
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    advance_to_step_5(&app, &token).await;

    let mut corps = json!({ "name": "Démo SA", "address": adresse_valide(), "ideNumber": null });
    corps[cle] = json!(valeur);
    let (status, body) = post_coordinates(&app, &token, corps).await;
    assert_eq!(status, 200, "{cle} seul de 70 accepté : {body}");
    assert_eq!(body["stepCompleted"], 6);
    let mut lignes = companies_snapshot(&pool).await;
    assert_eq!(lignes.len(), 1);
    let ligne = lignes.remove(0);
    // Story 94-6 (#1586) : un prénom ou un nom seul ne compose jamais le nom de la société
    // (mutation M6 : un bras `(Some(f), None) => f`).
    assert_eq!(ligne.0, "Démo SA");
    ligne
}

/// Revue P1 (B4, E3) — la borne compte des **caractères** sur la valeur
/// **rognée** : un prénom seul de 70 « é » (140 octets), entouré de blancs, est
/// accepté et stocké rogné. Rouge si la borne comptait en octets (mutation M21).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_count_a_lone_first_name_in_characters_after_trimming_1334(pool: MySqlPool) {
    let prenom = "é".repeat(70);
    let ligne = assert_lone_70_accepted(pool, "firstName", &format!("  {prenom}  ")).await;
    assert_eq!(
        ligne.1.as_deref(),
        Some(prenom.as_str()),
        "stocké rogné, entier"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_accept_a_lone_70_character_first_name_1334(pool: MySqlPool) {
    let ligne = assert_lone_70_accepted(pool, "firstName", &"x".repeat(70)).await;
    assert_eq!(
        ligne.1.as_deref(),
        Some("x".repeat(70).as_str()),
        "stocké entier"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coordinates_accept_a_lone_70_character_last_name_1334(pool: MySqlPool) {
    let ligne = assert_lone_70_accepted(pool, "lastName", &"x".repeat(70)).await;
    assert_eq!(
        ligne.2.as_deref(),
        Some("x".repeat(70).as_str()),
        "stocké entier"
    );
}
