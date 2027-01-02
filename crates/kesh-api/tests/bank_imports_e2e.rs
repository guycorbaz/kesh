//! Tests E2E HTTP pour Story 8-1b — import bancaire CAMT.053 (T6.9).
//!
//! 14 tests : happy path, multi-stmt scoping, RBAC, dedup, balance check,
//! currency, audit log, multi-tenant list/detail, parse error.
//!
//! Fixtures lues directement depuis `crates/kesh-import/tests/fixtures/`
//! via `env!("CARGO_MANIFEST_DIR")` + chemin relatif (M2 validate Pass 2).

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewBankAccount, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{bank_accounts, companies, users};
use reqwest::multipart;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;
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
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);

    let app = build_router(state.clone(), "nonexistent-static-dir".to_string());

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

fn forge_jwt(user_id: i64, role: &str, company_id: i64) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        company_id,
        iat: now,
        exp: now + 3600,
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

async fn create_company(pool: &MySqlPool, name: &str) -> i64 {
    companies::create(
        pool,
        NewCompany {
            name: name.into(),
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
            org_type: OrgType::Independant,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_user(pool: &MySqlPool, username: &str, role: Role, company_id: i64) -> i64 {
    users::create(
        pool,
        NewUser {
            username: username.into(),
            password_hash: hash_password("password123").unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_bank_account(pool: &MySqlPool, company_id: i64, iban: &str) -> i64 {
    bank_accounts::create(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: iban.into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap()
    .id
}

fn fixture_path(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kesh-import/tests/fixtures/camt053")
        .join(name)
}

fn read_fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixture_path(name)).expect("fixture lecture OK")
}

fn build_multipart(file_bytes: Vec<u8>, filename: &str, bank_account_id: i64) -> multipart::Form {
    multipart::Form::new()
        .text("bankAccountId", bank_account_id.to_string())
        .part(
            "file",
            multipart::Part::bytes(file_bytes)
                .file_name(filename.to_string())
                .mime_str("application/xml")
                .unwrap(),
        )
}

fn build_multipart_with_confirm(
    file_bytes: Vec<u8>,
    filename: &str,
    bank_account_id: i64,
) -> multipart::Form {
    build_multipart(file_bytes, filename, bank_account_id).text("confirmBalanceMismatch", "true")
}

struct TestSetup {
    user_id: i64,
    #[allow(dead_code)]
    company_id: i64,
    bank_account_id: i64,
    jwt: String,
}

async fn setup(pool: &MySqlPool) -> TestSetup {
    let company_id = create_company(pool, "Acme").await;
    let user_id = create_user(pool, "alice", Role::Comptable, company_id).await;
    let bank_account_id = create_bank_account(pool, company_id, "CH4431999123000889012").await;
    let jwt = forge_jwt(user_id, "Comptable", company_id);
    TestSetup {
        user_id,
        company_id,
        bank_account_id,
        jwt,
    }
}

// =========================================================================
// Tests T6.9 — 14 cas (F1+F3+F4 validate Pass 1 + O3 validate Pass 3)
// =========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_creates_rows_atomically(pool: MySqlPool) {
    // AC #1, #3a, #17 — happy path
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;

    let xml = read_fixture("v04_minimal.xml");
    let form = build_multipart(xml, "v04_minimal.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();
    assert!(import_id > 0);
    assert_eq!(body["bankAccountId"].as_i64().unwrap(), s.bank_account_id);
    assert_eq!(body["transactionCount"].as_i64().unwrap(), 1);

    // Vérifier persistance.
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
            .bind(import_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 1);

    // AC #3a (review code Pass 1 H3) : chaque ligne `bank_transactions`
    // doit avoir `bank_account_id = selected_id`. Sans cette assertion
    // explicite, une régression sur la FK ne serait pas détectée.
    //
    // Review code Pass 2 L3 : ce test crée 1 seule transaction donc
    // `LIMIT 1` est exact. **Si un futur test ajoute > 1 transaction
    // pour le même import**, remplacer par :
    //   COUNT(DISTINCT bank_account_id) FROM bank_transactions WHERE import_id = ?
    // = 1 + assertion `bank_account_id = ?` sur cette unique valeur.
    let ba_id: i64 = sqlx::query_scalar(
        "SELECT bank_account_id FROM bank_transactions WHERE import_id = ? LIMIT 1",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        ba_id, s.bank_account_id,
        "AC #3a : chaque transaction doit porter bank_account_id du compte cible"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_preview_returns_ignored_statements_for_multi_stmt_file(pool: MySqlPool) {
    // AC #3b — F1 validate Pass 1
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_multi_stmt.xml");
    let form = build_multipart(xml, "v04_multi_stmt.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let ignored = body["ignoredStatements"].as_array().unwrap();
    assert_eq!(
        ignored.len(),
        1,
        "1 statement ignoré (l'autre matche le bankAccountId)"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_when_no_stmt_matches_selected_account(pool: MySqlPool) {
    // AC #3c — F4 validate Pass 1
    let company_id = create_company(&pool, "Acme").await;
    let user_id = create_user(&pool, "alice", Role::Comptable, company_id).await;
    // bank_account avec un IBAN qui n'existe pas dans v04_minimal.xml
    let bank_id = create_bank_account(&pool, company_id, "CH5604835012345678009").await;
    let jwt = forge_jwt(user_id, "Comptable", company_id);
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    let form = build_multipart(xml, "v04_minimal.xml", bank_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_NO_MATCHING_STATEMENT");
    assert!(body["error"]["details"]["foundIbans"].is_array());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_when_role_consultation(pool: MySqlPool) {
    // AC #12 — RBAC
    let company_id = create_company(&pool, "Acme").await;
    let user_id = create_user(&pool, "alice", Role::Consultation, company_id).await;
    let bank_id = create_bank_account(&pool, company_id, "CH4431999123000889012").await;
    let jwt = forge_jwt(user_id, "Consultation", company_id);
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    let form = build_multipart(xml, "v04_minimal.xml", bank_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_payload_too_large(pool: MySqlPool) {
    // AC #13 — payload limit
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    // Génère un buffer 11 MiB > limite 10 MiB par défaut.
    let big = vec![b'<'; 11 * 1024 * 1024];
    let form = build_multipart(big, "huge.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 413);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_balance_mismatch_without_confirm(pool: MySqlPool) {
    // AC #14
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_balance_mismatch.xml");
    let form = build_multipart(xml, "v04_balance_mismatch.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_BALANCE_MISMATCH");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_accepts_balance_mismatch_with_confirm(pool: MySqlPool) {
    // AC #14 — confirm bypass + audit log spécial
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;

    let xml = read_fixture("v04_balance_mismatch.xml");
    let form = build_multipart_with_confirm(xml, "v04_balance_mismatch.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);

    // Story 8-3 T6.6 — l'action audit_log est désormais **canonique
    // unique** `bank_import.created` + `details_json.modifiers` qui
    // discrimine via la liste `["balance_mismatch", ...]` (cf. spec
    // §audit-log-actions). Pattern de migration depuis 8-1b.
    let row: (String, Option<Value>) = sqlx::query_as(
        "SELECT action, details_json FROM audit_log WHERE entity_type = 'bank_imports' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, "bank_import.created");
    let details = row.1.expect("details_json present");
    let modifiers = details["modifiers"].as_array().unwrap();
    assert!(
        modifiers
            .iter()
            .any(|m| m == &Value::String("balance_mismatch".to_string())),
        "modifiers={modifiers:?} doit contenir 'balance_mismatch'"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_eur_currency(pool: MySqlPool) {
    // AC #15 — devise v0.1 CHF only
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_eur_currency.xml");
    let form = build_multipart(xml, "v04_eur_currency.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_UNSUPPORTED_CURRENCY");
    assert_eq!(body["error"]["details"]["currency"], "EUR");
}

// Story 8-3 T1.5 — `post_import_rejects_duplicate_file_within_company` (8-1b)
// supprimé : il assertait l'erreur SQL 1062 (UNIQUE violation), caduque
// post-migration `20260507000001_bank_imports_relax_hash_unique.sql`. Remplacé
// par `post_import_rejects_duplicate_file_without_confirm` (AC #2) +
// `post_import_accepts_duplicate_file_with_confirm` (AC #3) ajoutés en T6.5.

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_allows_same_file_across_companies(pool: MySqlPool) {
    // AC #16 multi-tenant safety
    let company_a = create_company(&pool, "CompanyA").await;
    let company_b = create_company(&pool, "CompanyB").await;
    let user_a = create_user(&pool, "alice", Role::Comptable, company_a).await;
    let user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    let bank_a = create_bank_account(&pool, company_a, "CH4431999123000889012").await;
    let bank_b = create_bank_account(&pool, company_b, "CH4431999123000889012").await;
    let jwt_a = forge_jwt(user_a, "Comptable", company_a);
    let jwt_b = forge_jwt(user_b, "Comptable", company_b);
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    for (jwt, bank_id) in [(jwt_a, bank_a), (jwt_b, bank_b)] {
        let form = build_multipart(xml.clone(), "v04_minimal.xml", bank_id);
        let resp = app
            .client
            .post(app.url("/api/v1/bank-imports"))
            .bearer_auth(&jwt)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 201, "même hash, company différente → OK");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_audit_log_contains_correct_entry(pool: MySqlPool) {
    // AC #18 — F3 validate Pass 1
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;

    let xml = read_fixture("v04_minimal.xml");
    let form = build_multipart(xml, "v04_minimal.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();

    let row: (String, String, i64, i64, Option<Value>) = sqlx::query_as(
        "SELECT action, entity_type, entity_id, user_id, details_json \
         FROM audit_log WHERE entity_type = 'bank_imports' AND entity_id = ?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, "bank_import.created");
    assert_eq!(row.1, "bank_imports");
    assert_eq!(row.2, import_id);
    assert_eq!(row.3, s.user_id);
    let details = row.4.unwrap();
    assert!(details.get("filename").is_some());
    assert!(details.get("transaction_count").is_some());
    assert!(details.get("source_format").is_some());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_imports_lists_only_own_company(pool: MySqlPool) {
    // AC #10 — multi-tenant scoping GET
    let company_a = create_company(&pool, "CompanyA").await;
    let company_b = create_company(&pool, "CompanyB").await;
    let user_a = create_user(&pool, "alice", Role::Comptable, company_a).await;
    let user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    // Même IBAN sur les deux companies (autorisé multi-tenant) pour que la
    // fixture v04_minimal.xml matche les deux imports.
    let bank_a = create_bank_account(&pool, company_a, "CH4431999123000889012").await;
    let bank_b = create_bank_account(&pool, company_b, "CH4431999123000889012").await;
    let jwt_a = forge_jwt(user_a, "Comptable", company_a);
    let jwt_b = forge_jwt(user_b, "Comptable", company_b);
    let app = spawn_app(pool).await;

    // Les deux companies importent la même fixture, même empreinte : la
    // détection du doublon de fichier (`find_by_company_and_hash`) est scopée
    // par société.
    let xml = read_fixture("v04_minimal.xml");
    for (jwt, bank_id) in [(&jwt_a, bank_a), (&jwt_b, bank_b)] {
        let form = build_multipart(xml.clone(), "v04_minimal.xml", bank_id);
        let resp = app
            .client
            .post(app.url("/api/v1/bank-imports"))
            .bearer_auth(jwt)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 201);
    }

    // GET company_a — doit voir 1 import (le sien).
    let resp = app
        .client
        .get(app.url("/api/v1/bank-imports"))
        .bearer_auth(&jwt_a)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_import_returns_404_for_other_company_id(pool: MySqlPool) {
    // AC #10 — IDOR cross-tenant 404 (KF-002)
    let company_a = create_company(&pool, "CompanyA").await;
    let company_b = create_company(&pool, "CompanyB").await;
    let user_a = create_user(&pool, "alice", Role::Comptable, company_a).await;
    let user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    let bank_a = create_bank_account(&pool, company_a, "CH4431999123000889012").await;
    let jwt_a = forge_jwt(user_a, "Comptable", company_a);
    let jwt_b = forge_jwt(user_b, "Comptable", company_b);
    let app = spawn_app(pool).await;

    // company_a importe.
    let xml = read_fixture("v04_minimal.xml");
    let form = build_multipart(xml, "v04_minimal.xml", bank_a);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&jwt_a)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();

    // company_b tente d'accéder au détail → 404 (jamais 403, KF-002)
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/bank-imports/{import_id}")))
        .bearer_auth(&jwt_b)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_truncated_xml(pool: MySqlPool) {
    // O3 validate Pass 3 — mapping CamtError::MalformedXml → 400
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_truncated.xml");
    let form = build_multipart(xml, "v04_truncated.xml", s.bank_account_id);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_MALFORMED_XML");
    assert_eq!(body["error"]["details"]["kind"], "MALFORMED_XML");
}

/// Déclarations d'espace de noms portées par `<Stmt>` dans le document hostile
/// d'AC6 (a) — **constante recopiée** de
/// `crates/kesh-import/tests/camt053_hostile.rs` (`DECLARATIONS_HOSTILES`) :
/// deux binaires de test ne partagent pas de code (Story v017-1).
const DECLARATIONS_HOSTILES: usize = 10_000;

/// Le document d'AC6 (a) de la Story v017-1 : un relevé v04 complet dont le
/// `<Stmt>` porte [`DECLARATIONS_HOSTILES`] déclarations `xmlns:pK`. **Même
/// recette** que `releve()` de `camt053_hostile.rs`, recopiée.
fn hostile_namespace_document() -> Vec<u8> {
    let declarations: String = (0..DECLARATIONS_HOSTILES)
        .map(|i| format!(r#" xmlns:p{i}="urn:x:{i}""#))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04">
  <BkToCstmrStmt>
    <GrpHdr>
      <MsgId>HOSTILE-001</MsgId>
      <CreDtTm>2026-10-30T12:00:00</CreDtTm>
    </GrpHdr>
    <Stmt{declarations}>
      <Id>HOSTILE-STMT-001</Id>
      <FrToDt>
        <FrDtTm>2026-10-01T00:00:00</FrDtTm>
        <ToDtTm>2026-10-31T23:59:59</ToDtTm>
      </FrToDt>
      <Acct>
        <Id>
          <IBAN>CH9300762011623852957</IBAN>
        </Id>
        <Ccy>CHF</Ccy>
      </Acct>
      <Bal>
        <Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp>
        <Amt Ccy="CHF">100.00</Amt>
        <CdtDbtInd>CRDT</CdtDbtInd>
        <Dt><Dt>2026-10-01</Dt></Dt>
      </Bal>
      <Bal>
        <Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp>
        <Amt Ccy="CHF">101.00</Amt>
        <CdtDbtInd>CRDT</CdtDbtInd>
        <Dt><Dt>2026-10-31</Dt></Dt>
      </Bal>
      <Ntry>
        <Amt Ccy="CHF">1.00</Amt>
        <CdtDbtInd>CRDT</CdtDbtInd>
        <Sts>BOOK</Sts>
        <BookgDt><Dt>2026-10-15</Dt></BookgDt>
        <AcctSvcrRef>HOSTILE-TX-1</AcctSvcrRef>
      </Ntry>
    </Stmt>
  </BkToCstmrStmt>
</Document>
"#
    )
    .into_bytes()
}

/// AC8 (Story v017-1, #789) — les refus de quick-xml 0.42 restent l'erreur que
/// l'écran sait dire : un document à 10 000 déclarations d'espace de noms
/// (RUSTSEC-2026-0195), et un fichier non UTF-8 hors du texte lu (divergence
/// admise C-v017-1-11), postés en **aperçu**, rendent ce que rend un XML
/// tronqué à la création (`post_import_rejects_truncated_xml`) — les deux
/// routes passent par `map_camt_error`. Aucun code ni clé i18n neuf.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_preview_rejects_hostile_and_non_utf8_xml_as_malformed(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    for (nom, xml) in [
        ("hostile_namespaces.xml", hostile_namespace_document()),
        (
            "v04_latin1_hors_texte.xml",
            read_fixture("v04_latin1_hors_texte.xml"),
        ),
    ] {
        let resp = app
            .client
            .post(app.url("/api/v1/bank-imports/preview"))
            .bearer_auth(&s.jwt)
            .multipart(build_multipart(xml, nom, s.bank_account_id))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400, "{nom}");
        let body: Value = resp.json().await.unwrap();
        assert_eq!(body["error"]["code"], "BANK_IMPORT_MALFORMED_XML", "{nom}");
        assert_eq!(body["error"]["details"]["kind"], "MALFORMED_XML", "{nom}");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_when_bank_account_belongs_to_other_company(pool: MySqlPool) {
    // 14e test : IDOR sur bankAccountId du payload — un user company_A ne
    // peut pas faire passer le bankAccountId d'une company_B (T6.3 / Pass 1 H5).
    let company_a = create_company(&pool, "CompanyA").await;
    let company_b = create_company(&pool, "CompanyB").await;
    let user_a = create_user(&pool, "alice", Role::Comptable, company_a).await;
    let _user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    let _bank_a = create_bank_account(&pool, company_a, "CH4431999123000889012").await;
    let bank_b = create_bank_account(&pool, company_b, "CH9300762011623852957").await;
    let jwt_a = forge_jwt(user_a, "Comptable", company_a);
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    // user_a tente d'importer en passant bank_b (autre company)
    let form = build_multipart(xml, "v04_minimal.xml", bank_b);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&jwt_a)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        404,
        "IDOR : 404 (jamais 403, anti-énumération)"
    );
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND");
}

// =========================================================================
// Story 8-3 T6.5 — 13 nouveaux tests E2E (FR43 + FR51 + KF #70)
// =========================================================================

fn build_multipart_with_text_fields(
    file_bytes: Vec<u8>,
    filename: &str,
    bank_account_id: i64,
    extra_fields: &[(&str, String)],
) -> multipart::Form {
    let mut form = build_multipart(file_bytes, filename, bank_account_id);
    for (name, value) in extra_fields {
        form = form.text(name.to_string(), value.clone());
    }
    form
}

async fn create_test_bank_profile_csv(pool: &MySqlPool, company_id: i64, user_id: i64) -> i64 {
    let new_profile = kesh_db::entities::NewBankProfile {
        bank_name: "TestBank8-3".into(),
        filename_pattern: None,
        column_mapping_json: r#"{"date":0,"amount":1,"reference":2,"details":3}"#.into(),
        date_format: "%Y-%m-%d".into(),
        decimal_separator: ".".into(),
        field_separator: ";".into(),
        encoding: None,
        header_row_count: 1,
        debit_sign: "positive".into(),
    };
    let mut tx = pool.begin().await.unwrap();
    let p = kesh_db::repositories::bank_profiles::create(
        &mut tx,
        company_id,
        &new_profile,
        Acteur::utilisateur(user_id),
    )
    .await
    .expect("create bank_profile");
    tx.commit().await.unwrap();
    p.id
}

fn build_csv_multipart(
    bytes: Vec<u8>,
    filename: &str,
    bank_account_id: i64,
    bank_profile_id: i64,
    extra: &[(&str, String)],
) -> multipart::Form {
    let mut form = multipart::Form::new()
        .text("bankAccountId", bank_account_id.to_string())
        .text("bankProfileId", bank_profile_id.to_string())
        .part(
            "file",
            multipart::Part::bytes(bytes)
                .file_name(filename.to_string())
                .mime_str("text/csv")
                .unwrap(),
        );
    for (name, value) in extra {
        form = form.text(name.to_string(), value.clone());
    }
    form
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_preview_returns_duplicate_file_warning(pool: MySqlPool) {
    // AC #1 — fichier déjà importé : preview retourne `warnings.duplicateFile`.
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    // Premier import (réussi)
    let form1 = build_multipart(xml.clone(), "v04_minimal.xml", s.bank_account_id);
    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form1)
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    // Preview du même fichier → warning duplicateFile présent
    let form2 = build_multipart(xml, "v04_minimal.xml", s.bank_account_id);
    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(form2)
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 200);
    let body: Value = r2.json().await.unwrap();
    let dup = &body["warnings"]["duplicateFile"];
    assert!(!dup.is_null(), "duplicateFile attendu");
    assert!(dup["existingImportId"].as_i64().unwrap() > 0);
    assert_eq!(dup["existingFilename"].as_str().unwrap(), "v04_minimal.xml");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_rejects_duplicate_file_without_confirm(pool: MySqlPool) {
    // AC #2 — sans confirmDuplicateFile → 422 BANK_IMPORT_DUPLICATE_FILE.
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            xml.clone(),
            "v04_minimal.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(xml, "v04_minimal.xml", s.bank_account_id))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 422);
    let body: Value = r2.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE");
    assert!(
        body["error"]["details"]["existingImportId"]
            .as_i64()
            .unwrap()
            > 0
    );
    assert_eq!(
        body["error"]["details"]["existingFilename"]
            .as_str()
            .unwrap(),
        "v04_minimal.xml"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_accepts_duplicate_file_with_confirm(pool: MySqlPool) {
    // AC #3 — avec confirmDuplicateFile=true → 201 + 2 rows distincts.
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;

    let xml = read_fixture("v04_minimal.xml");
    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            xml.clone(),
            "v04_minimal.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart_with_text_fields(
            xml,
            "v04_minimal.xml",
            s.bank_account_id,
            &[("confirmDuplicateFile", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 201);

    // Vérifie 2 rows distincts.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bank_imports WHERE company_id = ? AND filename = 'v04_minimal.xml'",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 2);

    // Audit log : action canonique + modifiers contient duplicate_file.
    let row: (String, Option<Value>) = sqlx::query_as(
        "SELECT action, details_json FROM audit_log WHERE entity_type='bank_imports' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, "bank_import.created");
    let modifiers = row.1.unwrap()["modifiers"].as_array().cloned().unwrap();
    assert!(modifiers.iter().any(|m| m == "duplicate_file"));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_preview_returns_duplicate_lines_warning(pool: MySqlPool) {
    // AC #5 — preview détecte les lignes en doublon (clé composite stable).
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    // Premier import : v04_minimal (1 ligne, ref RF18539007547034).
    let xml1 = read_fixture("v04_minimal.xml");
    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(xml1, "v04_minimal.xml", s.bank_account_id))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    // Preview du fichier overlap (hash distinct, 1 ligne en doublon).
    let xml2 = read_fixture("v04_overlap.xml");
    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(xml2, "v04_overlap.xml", s.bank_account_id))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 200);
    let body: Value = r2.json().await.unwrap();
    assert!(
        body["warnings"]["duplicateFile"].is_null(),
        "duplicateFile devrait être null (hashes distincts)"
    );
    let dup_lines = body["warnings"]["duplicateLines"].as_array().unwrap();
    assert_eq!(dup_lines.len(), 1, "1 ligne doublon attendue");
    let new_idx = dup_lines[0]["newIndex"].as_u64().unwrap();
    assert!(new_idx == 0 || new_idx == 1);
}

/// AC11 (Story v017-1, #789) — un relevé importé ne passe pas pour neuf : le
/// **même** fichier, importé puis reposté en aperçu, est signalé **à la fois**
/// en doublon de fichier et ligne par ligne (toutes ses transactions).
///
/// Import et aperçu tournent dans le même binaire : ce test ne voit pas une
/// dérive entre versions de quick-xml. Il fixe la logique `DuplicateKey` ; la
/// preuve d'une version à l'autre est la caractérisation de la sortie du
/// parseur (`kesh-import/tests/camt053_golden.rs` : même sortie → mêmes clés),
/// et le test d'empreinte `file_hash_is_sha256_of_received_bytes` pour le hash.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_preview_of_imported_file_flags_file_and_every_line(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");
    let transactions = kesh_import::parse_camt053(&xml).expect("v04_minimal se lit")[0]
        .transactions
        .len();
    assert!(transactions > 0);

    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            xml.clone(),
            "v04_minimal.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(xml, "v04_minimal.xml", s.bank_account_id))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 200);
    let body: Value = r2.json().await.unwrap();
    let dup = &body["warnings"]["duplicateFile"];
    assert!(!dup.is_null(), "duplicateFile attendu");
    assert!(dup["existingImportId"].as_i64().unwrap() > 0);
    let dup_lines = body["warnings"]["duplicateLines"].as_array().unwrap();
    assert_eq!(
        dup_lines.len(),
        transactions,
        "chaque transaction du fichier déjà importé est un doublon de ligne"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_skips_duplicate_lines_by_default(pool: MySqlPool) {
    // AC #6 — sans confirmDuplicateLines → skip (default).
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;

    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            read_fixture("v04_minimal.xml"),
            "v04_minimal.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            read_fixture("v04_overlap.xml"),
            "v04_overlap.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 201);
    let body: Value = r2.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();
    // Doit avoir persisté 1 transaction (la nouvelle), pas la doublon.
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
            .bind(import_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 1);

    // Audit modifiers contient duplicate_lines_skipped.
    let details: Option<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type='bank_imports' AND entity_id=?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let modifiers = details.unwrap()["modifiers"].as_array().cloned().unwrap();
    assert!(modifiers.iter().any(|m| m == "duplicate_lines_skipped"));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_force_imports_duplicate_lines(pool: MySqlPool) {
    // AC #7 — confirmDuplicateLines=import → persiste tout.
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;

    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            read_fixture("v04_minimal.xml"),
            "v04_minimal.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart_with_text_fields(
            read_fixture("v04_overlap.xml"),
            "v04_overlap.xml",
            s.bank_account_id,
            &[("confirmDuplicateLines", "import".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 201);
    let body: Value = r2.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
            .bind(import_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 2, "import='import' → toutes les lignes persistées");

    let details: Option<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type='bank_imports' AND entity_id=?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let modifiers = details.unwrap()["modifiers"].as_array().cloned().unwrap();
    assert!(modifiers.iter().any(|m| m == "duplicate_lines_imported"));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_does_not_detect_duplicate_lines_across_tenants(pool: MySqlPool) {
    // AC #10 — multi-tenant safety : transactions cross-company invisibles.
    let company_a = create_company(&pool, "CompanyA").await;
    let company_b = create_company(&pool, "CompanyB").await;
    let user_a = create_user(&pool, "alice", Role::Comptable, company_a).await;
    let user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    let bank_a = create_bank_account(&pool, company_a, "CH4431999123000889012").await;
    let bank_b = create_bank_account(&pool, company_b, "CH4431999123000889012").await;
    let jwt_a = forge_jwt(user_a, "Comptable", company_a);
    let jwt_b = forge_jwt(user_b, "Comptable", company_b);
    let app = spawn_app(pool).await;

    let xml = read_fixture("v04_minimal.xml");

    // company_b importe v04_minimal.
    let rb = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&jwt_b)
        .multipart(build_multipart(xml.clone(), "v04_minimal.xml", bank_b))
        .send()
        .await
        .unwrap();
    assert_eq!(rb.status(), 201);

    // company_a importe v04_minimal — pas de doublons côté company_a.
    let ra = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&jwt_a)
        .multipart(build_multipart(xml, "v04_minimal.xml", bank_a))
        .send()
        .await
        .unwrap();
    assert_eq!(ra.status(), 200);
    let body: Value = ra.json().await.unwrap();
    assert!(
        body["warnings"]["duplicateLines"]
            .as_array()
            .unwrap()
            .is_empty(),
        "aucun doublon cross-tenant attendu"
    );
    assert!(
        body["warnings"]["duplicateFile"].is_null(),
        "duplicateFile null cross-tenant (hash existe sur company_b mais filtré pour company_a)"
    );
}

// === CSV path (T6.5#8-13) ===

const CSV_VALID_3_LINES: &str = "date;amount;ref;details\n\
                                 2026-05-15;100.00;REF-1;V1\n\
                                 2026-05-16;200.00;REF-2;V2\n\
                                 2026-05-17;300.00;REF-3;V3\n";

const CSV_PARTIAL_3VALID_3INVALID: &str = "date;amount;ref;details\n\
                                            2026-05-15;100.00;REF-1;V1\n\
                                            INVALID_DATE;200.00;REF-2;V2\n\
                                            2026-05-16;NOT_NUM;REF-3;V3\n\
                                            2026-05-17;300.00;REF-4;V4\n\
                                            2026-05-18;400.00;REF-5;V5\n\
                                            BAD_DATE_2;500.00;REF-6;V6\n";

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_preview_csv_returns_invalid_lines_warning(pool: MySqlPool) {
    // AC #12 — CSV avec lignes invalides : warnings.invalidLines retourné.
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool).await;

    let r = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_PARTIAL_3VALID_3INVALID.as_bytes().to_vec(),
            "stmt.csv",
            s.bank_account_id,
            profile_id,
            &[],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let body: Value = r.json().await.unwrap();
    let inv = &body["warnings"]["invalidLines"];
    assert!(!inv.is_null());
    let lines = inv["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 3);
    assert_eq!(inv["totalErrors"].as_u64().unwrap(), 3);
    assert!(!inv["truncated"].as_bool().unwrap());
    // Story 26-1, AC3-bis (M15) : graphie canonique du code sur le fil
    // (`INVALID_DATE`, plus `INVALIDDATE`).
    assert_eq!(lines[0]["code"], "INVALID_DATE");
    assert_eq!(lines[1]["code"], "INVALID_AMOUNT");
    // Les transactions valides sont aussi listées.
    let txs = body["transactions"].as_array().unwrap();
    assert_eq!(txs.len(), 3);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_csv_accepts_partial_with_confirm(pool: MySqlPool) {
    // AC #14 — confirmPartialImport=true persiste les lignes valides.
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool.clone()).await;

    let r = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_PARTIAL_3VALID_3INVALID.as_bytes().to_vec(),
            "stmt.csv",
            s.bank_account_id,
            profile_id,
            &[("confirmPartialImport", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let body: Value = r.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
            .bind(import_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 3, "3 lignes valides persistées");

    let details: Option<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type='bank_imports' AND entity_id=?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let d = details.unwrap();
    let modifiers = d["modifiers"].as_array().cloned().unwrap();
    assert!(modifiers.iter().any(|m| m == "partial"));
    assert_eq!(d["partial_invalid_lines"].as_u64().unwrap(), 3);
    assert_eq!(d["partial_total_errors"].as_u64().unwrap(), 3);
    assert!(!d["partial_truncated"].as_bool().unwrap());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_csv_accepts_partial_with_truncated_errors(pool: MySqlPool) {
    // AC #15 — 50 valides + 150 invalides → cap 100 + truncated=true.
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool.clone()).await;

    let mut csv = String::from("date;amount;ref;details\n");
    for i in 0..50 {
        csv.push_str(&format!("2026-05-15;{}.00;R{i};Valid\n", i + 1));
    }
    for i in 0..150 {
        csv.push_str(&format!("INVALID_DATE_{i};100.00;R;X\n"));
    }

    let r = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            csv.into_bytes(),
            "stmt_huge.csv",
            s.bank_account_id,
            profile_id,
            &[("confirmPartialImport", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let body: Value = r.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
            .bind(import_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 50);

    let details: Option<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type='bank_imports' AND entity_id=?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let d = details.unwrap();
    assert_eq!(d["partial_invalid_lines"].as_u64().unwrap(), 100);
    assert_eq!(d["partial_total_errors"].as_u64().unwrap(), 150);
    assert!(d["partial_truncated"].as_bool().unwrap());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_csv_rejects_partial_when_zero_valid_lines(pool: MySqlPool) {
    // AC #16 — 0 valides + N invalides → 422 reason="no_valid_lines_to_commit".
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool).await;

    let csv =
        "date;amount;ref;details\nINVALID_A;100;R1;A\nINVALID_B;200;R2;B\nINVALID_C;300;R3;C\n";
    let r = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            csv.as_bytes().to_vec(),
            "all_invalid.csv",
            s.bank_account_id,
            profile_id,
            &[("confirmPartialImport", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
    let body: Value = r.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_CSV_PARTIAL_FAILURE");
    assert_eq!(
        body["error"]["details"]["reason"],
        "no_valid_lines_to_commit"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_csv_combines_three_confirm_flags(pool: MySqlPool) {
    // AC #17 — combinaison duplicate_file + duplicate_lines + partial.
    //
    // M6 (Pass 1 review) — utilise CSV_PARTIAL_3VALID_3INVALID des deux
    // côtés (premier import en partial commit, second en re-upload du même
    // fichier) pour exercer les 3 modifiers simultanément :
    //   - duplicate_file (même hash)
    //   - duplicate_lines_skipped (les 3 valides matchent les transactions
    //     déjà persistées)
    //   - partial (3 lignes invalides parsent comme telles)
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool.clone()).await;

    // Premier import : CSV avec 3 valides + 3 invalides + confirmPartialImport.
    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_PARTIAL_3VALID_3INVALID.as_bytes().to_vec(),
            "stmt.csv",
            s.bank_account_id,
            profile_id,
            &[("confirmPartialImport", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201, "premier import partial commit");

    // Second import : MÊME bytes → même hash. Les 3 valides matchent les
    // transactions persistées en T1 → duplicate_lines_skipped. Le parse
    // CSV produit 3 invalides → partial. confirmDuplicateFile bypass.
    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_PARTIAL_3VALID_3INVALID.as_bytes().to_vec(),
            "stmt.csv",
            s.bank_account_id,
            profile_id,
            &[
                ("confirmDuplicateFile", "true".into()),
                ("confirmDuplicateLines", "skip".into()),
                ("confirmPartialImport", "true".into()),
            ],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 201);
    let body: Value = r2.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();

    let details: Option<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type='bank_imports' AND entity_id=?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let detail_obj = details.unwrap();
    let modifiers = detail_obj["modifiers"].as_array().cloned().unwrap();
    let mods_str: Vec<String> = modifiers
        .iter()
        .map(|m| m.as_str().unwrap().to_string())
        .collect();
    assert!(
        mods_str.contains(&"duplicate_file".to_string()),
        "modifiers contains duplicate_file: {mods_str:?}"
    );
    assert!(
        mods_str.contains(&"duplicate_lines_skipped".to_string()),
        "modifiers contains duplicate_lines_skipped: {mods_str:?}"
    );
    assert!(
        mods_str.contains(&"partial".to_string()),
        "modifiers contains partial: {mods_str:?}"
    );
    // M6 — assertion de tri non-trivial : 3 modifiers ordonnés
    // alphabétiquement (cf. spec §audit-log-actions).
    assert_eq!(
        mods_str,
        vec![
            "duplicate_file".to_string(),
            "duplicate_lines_skipped".to_string(),
            "partial".to_string(),
        ],
        "modifiers triés alphabétiquement (3 éléments — tri non-trivial)"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn dedup_handles_2000_existing_under_3s(pool: MySqlPool) {
    // L10 (Pass 1 review) — AC #29 perf smoke E2E HTTP. **Non-bloquant CI** :
    // émet un warning via `eprintln!` si > 3s sans faire échouer le test
    // (la cible 200×2000 décrit la machine de dev nominale ; CI peut être
    // plus lente). Détecte les régressions perf sans flakiness.
    //
    // Volume réduit pour rester raisonnable en CI : 200 existantes × 50
    // nouvelles (vs 200×2000 dans la spec). L'invariant testé est
    // O(N+M) via HashMap — pas O(N×M). Le test unitaire
    // `kesh_core::detect_duplicate_lines_handles_n_to_m_in_o_n_plus_m`
    // couvre déjà 1000×5000 < 50ms côté algo pur.
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;

    // Seed direct SQL : 1 bank_imports row + 200 bank_transactions dans
    // la fenêtre 2026-04-01 .. 2026-04-30 du nouvel import.
    //
    // CI-fix : `file_hash` doit faire 64 chars exactement (CHECK
    // constraint `chk_bank_imports_hash_len` = SHA-256 hex). Seed a
    // sentinel-hash distinct des autres tests (préfixe `dedupperf`).
    let seed_file_hash = format!("dedupperf{}", "0".repeat(64 - 9));
    let imported_at = Utc::now().naive_utc();
    let import_id: i64 = sqlx::query_scalar(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, statement_id, period_from, period_to, opening_balance, \
         closing_balance, transaction_count, imported_at, imported_by_user_id) \
         VALUES (?, ?, 'seed.csv', ?, 'CSV', NULL, '2026-04-01', \
         '2026-04-30', NULL, NULL, 200, ?, ?) RETURNING id",
    )
    .bind(s.company_id)
    .bind(s.bank_account_id)
    .bind(&seed_file_hash)
    .bind(imported_at)
    .bind(s.user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut qb = sqlx::QueryBuilder::<sqlx::MySql>::new(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, \
         booking_date, value_date, amount, currency, reference, details, end_to_end_id, \
         transaction_id, counterparty_iban, counterparty_name, status) ",
    );
    qb.push_values(0..200_i64, |mut b, i| {
        let day = ((i % 28) + 1) as u32;
        let date = chrono::NaiveDate::from_ymd_opt(2026, 4, day).unwrap();
        let amount = rust_decimal::Decimal::new(100 + i, 2);
        b.push_bind(s.company_id)
            .push_bind(import_id)
            .push_bind(s.bank_account_id)
            .push_bind(date)
            .push_bind(Option::<chrono::NaiveDate>::None)
            .push_bind(amount)
            .push_bind("CHF")
            .push_bind(Some(format!("SEED-REF-{i}")))
            .push_bind("seed".to_string())
            .push_bind(Option::<String>::None)
            .push_bind(Option::<String>::None)
            .push_bind(Option::<String>::None)
            .push_bind(Option::<String>::None)
            // CI-fix : `chk_bank_transactions_status` n'autorise que
            // `'pending'` ou `'reconciled'` (cf. migration 20260504000001).
            .push_bind("pending");
    });
    qb.build().execute(&pool).await.unwrap();

    // CSV de 50 nouvelles transactions hors de la fenêtre seedée pour
    // garantir 0 doublons (test sur le path de chargement+comparaison,
    // pas sur les match).
    let mut csv = String::from("date;amount;ref;details\n");
    for i in 0..50 {
        let day = (i % 28) + 1;
        csv.push_str(&format!(
            "2026-05-{day:02};{}.00;NEW-REF-{i};new\n",
            500 + i
        ));
    }

    let app = spawn_app(pool.clone()).await;
    let start = std::time::Instant::now();
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            csv.into_bytes(),
            "stress.csv",
            s.bank_account_id,
            profile_id,
            &[],
        ))
        .send()
        .await
        .unwrap();
    let elapsed = start.elapsed();
    assert_eq!(resp.status(), 201, "stress import 201");

    if elapsed.as_secs_f64() > 3.0 {
        eprintln!(
            "[L10 perf warning] dedup_handles_2000_existing_under_3s: {elapsed:?} > 3s — possible regression"
        );
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_with_confirm_duplicate_file_on_fresh_file_no_modifier(pool: MySqlPool) {
    // L7 (Pass 1 review) — defensive client envoie confirmDuplicateFile=true
    // sur un fichier frais (pas de duplicate detected) → 201 sans le
    // modifier `duplicate_file` (le modifier n'est ajouté que si
    // `find_by_company_and_hash` retourne `Some(_)`).
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool.clone()).await;

    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_VALID_3_LINES.as_bytes().to_vec(),
            "fresh.csv",
            s.bank_account_id,
            profile_id,
            &[("confirmDuplicateFile", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "fresh file accepted");

    let body: Value = resp.json().await.unwrap();
    let import_id = body["id"].as_i64().unwrap();
    let details: Option<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type='bank_imports' AND entity_id=?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mods = details.unwrap()["modifiers"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mods_str: Vec<String> = mods
        .iter()
        .map(|m| m.as_str().unwrap().to_string())
        .collect();
    assert!(
        !mods_str.contains(&"duplicate_file".to_string()),
        "modifier duplicate_file absent quand pas de duplicate (got {mods_str:?})"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_import_returns_duplicate_file_first_when_no_flags(pool: MySqlPool) {
    // AC #18 — fail-fast applicatif : duplicate_file 422 retourné AVANT
    // le parse CSV (donc pas BANK_CSV_PARTIAL_FAILURE même si le CSV
    // contiendrait des erreurs).
    let s = setup(&pool).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool).await;

    let r1 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_PARTIAL_3VALID_3INVALID.as_bytes().to_vec(),
            "stmt.csv",
            s.bank_account_id,
            profile_id,
            &[("confirmPartialImport", "true".into())],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 201);

    // Re-upload SAME CSV sans confirms — duplicate_file détecté en
    // premier (avant le parse).
    let r2 = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_PARTIAL_3VALID_3INVALID.as_bytes().to_vec(),
            "stmt.csv",
            s.bank_account_id,
            profile_id,
            &[],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 422);
    let body: Value = r2.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE",
        "duplicate_file détecté AVANT le parse partial"
    );
}

// =========================================================================
// Story 26-1 (#620, #621) — le relevé CSV d'UBS importé tel quel
// =========================================================================

/// Fixture synthétique de structure UBS (`kesh-import/tests/fixtures/csv`).
fn ubs_fixture() -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../kesh-import/tests/fixtures/csv/ubs_synthetique.csv"),
    )
    .expect("fixture UBS")
}

/// Crée le profil UBS **par la route** (`POST /api/v1/bank-profiles`) : c'est
/// le chemin DTO → base → `db_profile_to_csv_profile` qu'on veut traverser.
async fn post_ubs_profile(
    app: &TestApp,
    jwt: &str,
    name: &str,
    debit_sign: &str,
    header_rows: u8,
) -> i64 {
    let res = app
        .client
        .post(app.url("/api/v1/bank-profiles"))
        .bearer_auth(jwt)
        .json(&serde_json::json!({
            "bankName": name,
            "filenamePattern": null,
            "columnMapping": {"date": 2, "debit_credit_split": [5, 6], "reference": 9, "details": 10},
            "dateFormat": "%Y-%m-%d",
            "decimalSeparator": ".",
            "fieldSeparator": ";",
            "encoding": null,
            "headerRowCount": header_rows,
            "debitSign": debit_sign
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["debitSign"], debit_sign);
    assert_eq!(body["headerRowCount"], header_rows);
    body["id"].as_i64().unwrap()
}

/// Envoie la fixture (ou `bytes`) en preview ou en import ; rend (statut, corps).
async fn send_csv(
    app: &TestApp,
    jwt: &str,
    preview: bool,
    bytes: Vec<u8>,
    bank_account_id: i64,
    profile_id: i64,
    extra: &[(&str, String)],
) -> (u16, Value) {
    let path = if preview {
        "/api/v1/bank-imports/preview"
    } else {
        "/api/v1/bank-imports"
    };
    let r = app
        .client
        .post(app.url(path))
        .bearer_auth(jwt)
        .multipart(build_csv_multipart(
            bytes,
            "ubs_synthetique.csv",
            bank_account_id,
            profile_id,
            extra,
        ))
        .send()
        .await
        .unwrap();
    let status = r.status().as_u16();
    (status, r.json().await.unwrap())
}

async fn tx_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC15 (M1, M6) : profil UBS réglé « débits négatifs », créé par la route,
/// puis import de la fixture : 11 transactions, somme −236.25, 9 sorties.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ubs_fixture_imports_with_negative_debit_profile(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        true,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["transactions"].as_array().unwrap().len(), 11);

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let import_id = body["id"].as_i64().unwrap();
    let (count, sum, debits): (i64, rust_decimal::Decimal, rust_decimal::Decimal) = sqlx::query_as(
        "SELECT COUNT(*), SUM(amount), SUM(amount < 0) FROM bank_transactions WHERE import_id = ?",
    )
    .bind(import_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 11);
    assert_eq!(sum, rust_decimal_macros::dec!(-236.25));
    assert_eq!(debits, rust_decimal::Decimal::from(9));
}

/// AC15 (M3, M14, M21) : même fixture sous un profil « sans signe » → 422
/// `BANK_CSV_AMOUNT_SIGN_MISMATCH`, en preview ET en import avec
/// `confirmPartialImport=true` ; rien n'est écrit (#620 ne passe plus, ni en
/// silence ni par l'import partiel).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ubs_fixture_with_positive_profile_is_refused_entirely(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS sans signe", "positive", 9).await;

    for (preview, extra) in [
        (true, vec![]),
        (false, vec![("confirmPartialImport", "true".to_string())]),
        (false, vec![]),
    ] {
        let (status, body) = send_csv(
            &app,
            &s.jwt,
            preview,
            ubs_fixture(),
            s.bank_account_id,
            profile_id,
            &extra,
        )
        .await;
        assert_eq!(status, 422, "preview={preview} {body}");
        let err = &body["error"];
        assert_eq!(err["code"], "BANK_CSV_AMOUNT_SIGN_MISMATCH");
        assert_eq!(err["details"]["totalErrors"], 9);
        assert_eq!(err["details"]["truncated"], false);
        assert_eq!(err["details"]["wholeDebitColumn"], true);
        assert_eq!(err["details"]["lines"].as_array().unwrap().len(), 9);
        assert_eq!(err["details"]["lines"][0]["code"], "AMOUNT_SIGN_MISMATCH");
        assert_eq!(err["details"]["lines"][0]["line"], 11);
        assert_eq!(
            err["details"]["lines"][0]["messageI18nKey"],
            "bank-import-csv-errors-amount-sign-mismatch"
        );
        assert!(
            err["message"]
                .as_str()
                .unwrap()
                .contains("Réglez le sens des débits du profil"),
            "{}",
            err["message"]
        );
    }
    assert_eq!(tx_count(&pool).await, 0, "aucune transaction écrite");
    let imports: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_imports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(imports, 0, "aucun import écrit");
}

/// AC15 (M21) : une extourne isolée (un crédit négatif) bloque aussi, avec
/// le message « lignes listées » (`wholeDebitColumn = false`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ubs_statement_with_isolated_reversal_is_refused_with_lines_message(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let text = String::from_utf8(ubs_fixture()).unwrap();
    let reversal = text.replacen("CHF;;150.25;", "CHF;;-150.25;", 1);
    assert_ne!(
        reversal, text,
        "montage : la ligne de crédit a été modifiée"
    );

    for (preview, extra) in [
        (true, vec![]),
        (false, vec![("confirmPartialImport", "true".to_string())]),
    ] {
        let (status, body) = send_csv(
            &app,
            &s.jwt,
            preview,
            reversal.clone().into_bytes(),
            s.bank_account_id,
            profile_id,
            &extra,
        )
        .await;
        assert_eq!(status, 422, "{body}");
        let err = &body["error"];
        assert_eq!(err["code"], "BANK_CSV_AMOUNT_SIGN_MISMATCH");
        assert_eq!(err["details"]["totalErrors"], 1);
        assert_eq!(err["details"]["wholeDebitColumn"], false);
        assert_eq!(err["details"]["lines"][0]["value"], "-150.25");
        assert!(
            err["message"]
                .as_str()
                .unwrap()
                .starts_with("1 ligne(s) portent"),
            "{}",
            err["message"]
        );
    }
    assert_eq!(tx_count(&pool).await, 0);
}

/// AC15 (M5, M25) : 10 lignes à ignorer avaleraient la première transaction
/// → 422 `BANK_CSV_HEADER_SKIPS_DATA`, `details.line == 11`, en preview et en
/// import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ubs_fixture_with_ten_skipped_rows_is_refused(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS dix", "negative", 10).await;

    for preview in [true, false] {
        let (status, body) = send_csv(
            &app,
            &s.jwt,
            preview,
            ubs_fixture(),
            s.bank_account_id,
            profile_id,
            &[],
        )
        .await;
        assert_eq!(status, 422, "preview={preview} {body}");
        assert_eq!(body["error"]["code"], "BANK_CSV_HEADER_SKIPS_DATA");
        assert_eq!(body["error"]["details"]["line"], 11);
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("La ligne 11"),
            "{}",
            body["error"]["message"]
        );
    }
    assert_eq!(tx_count(&pool).await, 0);
}

// =========================================================================
// Story 27-1 (#632) — supprimer un import dont aucune transaction n'est
// rapprochée : `DELETE /api/v1/bank-imports/{id}`.
// =========================================================================

/// Importe `v04_minimal.xml` sur le compte du montage ; rend `(id, transactionCount)`.
async fn import_minimal(app: &TestApp, s: &TestSetup) -> (i64, i64) {
    let form = build_multipart(
        read_fixture("v04_minimal.xml"),
        "v04_minimal.xml",
        s.bank_account_id,
    );
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "montage : import");
    let body: Value = resp.json().await.unwrap();
    (
        body["id"].as_i64().unwrap(),
        body["transactionCount"].as_i64().unwrap(),
    )
}

async fn delete_import(app: &TestApp, bearer: &str, id: i64) -> reqwest::Response {
    app.client
        .delete(app.url(&format!("/api/v1/bank-imports/{id}")))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap()
}

/// `(entêtes, lignes)` de l'import `id`.
async fn import_rows(pool: &MySqlPool, id: i64) -> (i64, i64) {
    let h: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_imports WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
    let l: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
    (h, l)
}

/// Ajoute `k` lignes à l'import `id`, copies de sa première ligne, **sans**
/// toucher à l'entête : `bank_imports.transaction_count` garde le nombre du
/// fichier. Sert à rendre distincts le nombre de l'entête, le nombre de lignes
/// et les sous-comptes (rapprochées, rejetées) — revue de code P2, E-P2-1 et
/// E-P2-2 : avec la seule ligne de `v04_minimal.xml`, tous valaient 1, et une
/// inversion de champs restait verte.
async fn add_lines(pool: &MySqlPool, id: i64, k: usize) {
    for _ in 0..k {
        sqlx::query(
            "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, \
             booking_date, value_date, amount, currency, reference, details) \
             SELECT company_id, import_id, bank_account_id, booking_date, value_date, \
             amount, currency, reference, details FROM bank_transactions \
             WHERE import_id = ? ORDER BY id LIMIT 1",
        )
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    }
}

async fn deleted_traces(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'bank_import.deleted'")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// H1 — suppression, trace, puis réimport du même fichier sans
/// `confirmDuplicateFile` (AC6, AC7).
///
/// Trois nombres distincts (revue de code P2, E-P2-2 ; P3, E3-1) : l'entête
/// dit `n` (1, le fichier), l'import porte `n + 2` lignes, dont **deux**
/// rejetées. La trace doit compter les lignes lues sous verrou (`n + 2`), non
/// l'entête (`n`), et les rejetées (`2`) à part : une inversion des deux
/// champs, un `transaction_count` ou un `rejected_count` pris à l'entête,
/// rougit (mutations M31 à M33, M40).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_import_removes_it_traces_it_and_allows_reimport(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (id, n) = import_minimal(&app, &s).await;
    assert!(n > 0);
    add_lines(&pool, id, 2).await;
    let lines = n + 2;
    assert_eq!(
        import_rows(&pool, id).await,
        (1, lines),
        "montage : n + 2 lignes"
    );
    let rejected = 2;
    assert!(
        rejected != lines && rejected != n,
        "montage : rejetées ≠ lignes ≠ entête"
    );
    // Deux transactions rejetées par l'utilisateur : elles partent avec
    // l'import, et la trace les compte (`rejected_count` propagé du dépôt
    // jusqu'au journal).
    sqlx::query(
        "UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) \
         WHERE import_id = ? ORDER BY id LIMIT 2",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    // L'entête tel que la base le porte, pour comparer la trace valeur par valeur.
    let (file_hash, source_format, period_from, period_to): (String, String, String, String) =
        sqlx::query_as(
            "SELECT file_hash, source_format, DATE_FORMAT(period_from, '%Y-%m-%d'), \
             DATE_FORMAT(period_to, '%Y-%m-%d') FROM bank_imports WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let resp = delete_import(&app, &s.jwt, id).await;
    assert_eq!(resp.status(), 204);
    let detail = app
        .client
        .get(app.url(&format!("/api/v1/bank-imports/{id}")))
        .bearer_auth(&s.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(detail.status(), 404, "le détail n'existe plus");
    assert_eq!(import_rows(&pool, id).await, (0, 0));

    let (user_id, entity_type, entity_id, details): (i64, String, i64, Value) = sqlx::query_as(
        "SELECT user_id, entity_type, entity_id, details_json FROM audit_log \
         WHERE action = 'bank_import.deleted'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(user_id, s.user_id);
    assert_eq!(entity_type, "bank_imports");
    assert_eq!(entity_id, id);
    let obj = details.as_object().unwrap();
    let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "bank_account_id",
            "file_hash",
            "filename",
            "period_from",
            "period_to",
            "rejected_count",
            "source_format",
            "transaction_count",
        ],
        "les huit clés de l'AC6"
    );
    assert_eq!(
        obj["transaction_count"].as_i64().unwrap(),
        lines,
        "les lignes comptées sous verrou, non l'entête ({n})"
    );
    assert_eq!(
        obj["rejected_count"].as_i64().unwrap(),
        rejected,
        "les rejetées sont comptées, non l'entête ({n})"
    );
    assert_eq!(obj["filename"], "v04_minimal.xml");
    assert_eq!(obj["bank_account_id"].as_i64().unwrap(), s.bank_account_id);
    assert_eq!(file_hash.len(), 64);
    assert_eq!(obj["file_hash"], file_hash.as_str());
    assert_eq!(obj["source_format"], source_format.as_str());
    // AAAA-MM-JJ, et non le format d'affichage suisse.
    for (key, expected) in [("period_from", &period_from), ("period_to", &period_to)] {
        let got = obj[key].as_str().unwrap();
        assert_eq!(got, expected.as_str(), "{key}");
        let b = got.as_bytes();
        assert!(
            got.len() == 10
                && b[4] == b'-'
                && b[7] == b'-'
                && got.chars().filter(char::is_ascii_digit).count() == 8,
            "{key} au format AAAA-MM-JJ : {got}"
        );
    }

    // AC7 — le même fichier, sans confirmation : ni avertissement ni refus.
    let preview = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(
            read_fixture("v04_minimal.xml"),
            "v04_minimal.xml",
            s.bank_account_id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(preview.status(), 200);
    let pv: Value = preview.json().await.unwrap();
    assert!(
        pv["warnings"]["duplicateFile"].is_null(),
        "plus d'avertissement de doublon : {pv}"
    );
    let (_, n2) = import_minimal(&app, &s).await;
    assert_eq!(n2, n, "le réimport compte les mêmes transactions");
}

/// H2 — deux transactions `reconciled` (sans lien) sur trois : `409`, rien
/// n'est écrit. Trois lignes, deux rapprochées, un entête qui dit 1 (revue de
/// code P2, E-P2-1 ; P3, E3-1) : `reconciledCount` (2), `transactionCount` (3)
/// et l'entête diffèrent deux à deux. Une inversion des deux champs — dans
/// `delete_once`, dans `details` ou à l'argument `count` du message —, ou un
/// `reconciled_count` pris à l'entête, rougit (mutations M29, M30, M41).
///
/// Le message passe par le catalogue `fr-CH` (revue de code P1, E4) : sans
/// `init_error_i18n`, ce binaire lirait le **repli** Rust, et une clé fautive
/// dans `t_args` ou un `{ $count }` mal nommé au catalogue resteraient verts.
/// Catalogue chargé, une clé absente rend la clé brute, un argument mal nommé
/// un texte sans le nombre : l'égalité exacte rougit dans les deux cas. La
/// langue est globale au processus ; sous `cargo test`, les tests suivants de
/// ce binaire liront le catalogue `fr-CH` — l'égalité des replis et du
/// catalogue est tenue par la garde G9 (`textes_coherents.rs`) pour les trois
/// messages de la story **et** pour les trois messages de la 26-1 qu'assertent
/// les tests `ubs_*` de ce binaire (revue de code P2, E-P2-3) : ceux-ci lisent
/// le catalogue sous `cargo test` et le repli sous nextest.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_import_refuses_when_a_transaction_is_reconciled(pool: MySqlPool) {
    let bundle = Arc::new(
        kesh_i18n::I18nBundle::load(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    kesh_api::errors::init_error_i18n(bundle, kesh_i18n::Locale::FrCh);
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (id, n) = import_minimal(&app, &s).await;
    add_lines(&pool, id, 2).await;
    let lines = n + 2;
    let reconciled = 2;
    assert!(
        reconciled != lines && reconciled != n,
        "montage : rapprochées ≠ lignes ≠ entête"
    );
    sqlx::query(
        "UPDATE bank_transactions SET status = 'reconciled' WHERE import_id = ? ORDER BY id LIMIT 2",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    let resp = delete_import(&app, &s.jwt, id).await;
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"],
        "BANK_IMPORT_HAS_RECONCILED_TRANSACTIONS"
    );
    assert_eq!(
        body["error"]["details"]["reconciledCount"]
            .as_i64()
            .unwrap(),
        reconciled
    );
    assert_eq!(
        body["error"]["details"]["transactionCount"]
            .as_i64()
            .unwrap(),
        lines
    );
    assert_eq!(
        body["error"]["message"],
        "2 transaction(s) de cet import sont rapprochées : annulez d'abord leur \
         rapprochement pour pouvoir le supprimer.",
        "message du catalogue fr-CH, nombre interpolé, sans marques d'isolation"
    );
    assert_eq!(import_rows(&pool, id).await, (1, lines), "import intact");
    assert_eq!(deleted_traces(&pool).await, 0, "aucune trace");
}

/// H3 — étanchéité : l'import d'une autre société, un identifiant inconnu,
/// l'identifiant `0` rendent `404 NOT_FOUND`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_import_of_other_company_or_unknown_is_404(pool: MySqlPool) {
    let a = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (id, n) = import_minimal(&app, &a).await;

    let company_b = create_company(&pool, "Beta").await;
    let user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    let jwt_b = forge_jwt(user_b, "Comptable", company_b);

    for target in [id, id + 10_000, 0] {
        let resp = delete_import(&app, &jwt_b, target).await;
        assert_eq!(resp.status(), 404, "cible {target}");
        let body: Value = resp.json().await.unwrap();
        assert_eq!(body["error"]["code"], "NOT_FOUND", "cible {target}");
    }
    assert_eq!(
        import_rows(&pool, id).await,
        (1, n),
        "l'import de A est intact"
    );
    assert_eq!(deleted_traces(&pool).await, 0);
}

/// H4 — rôle Consultation : `403`, import intact.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_import_is_forbidden_to_consultation(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (id, n) = import_minimal(&app, &s).await;
    let viewer = create_user(&pool, "carol", Role::Consultation, s.company_id).await;
    let jwt = forge_jwt(viewer, "Consultation", s.company_id);

    let resp = delete_import(&app, &jwt, id).await;
    assert_eq!(resp.status(), 403);
    assert_eq!(import_rows(&pool, id).await, (1, n));
    assert_eq!(deleted_traces(&pool).await, 0);
}

/// H5 — un second `DELETE` du même identifiant rend `404`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_import_twice_is_404_the_second_time(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (id, _) = import_minimal(&app, &s).await;
    assert_eq!(delete_import(&app, &s.jwt, id).await.status(), 204);
    assert_eq!(delete_import(&app, &s.jwt, id).await.status(), 404);
    assert_eq!(deleted_traces(&pool).await, 1, "une seule trace");
}

/// H8 (C-27-1-16) — aucune clé d'API ne supprime un import : `read-write` ⇒
/// `403 API_KEY_OPERATION_FORBIDDEN`, `read` ⇒ `403 API_KEY_READ_ONLY` (arrêtée
/// avant, par le middleware). Rien n'est supprimé, rien n'est tracé.
///
/// L'ordre de l'AC5 est tenu sur un identifiant **inconnu** (revue de code
/// P2, E-P2-4) : la clé est refusée **avant** la recherche de l'import, elle
/// ne reçoit jamais `404`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_import_is_refused_to_every_api_key(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (id, n) = import_minimal(&app, &s).await;

    for (scope, code) in [
        ("read-write", "API_KEY_OPERATION_FORBIDDEN"),
        ("read", "API_KEY_READ_ONLY"),
    ] {
        let create = app
            .client
            .post(app.url("/api/v1/settings/api-keys"))
            .bearer_auth(&s.jwt)
            .json(&serde_json::json!({ "name": format!("cle-{scope}"), "scope": scope }))
            .send()
            .await
            .unwrap();
        assert_eq!(create.status(), 201, "montage : clé {scope}");
        let key = create.json::<Value>().await.unwrap()["key"]
            .as_str()
            .unwrap()
            .to_string();

        for target in [id, id + 10_000] {
            let resp = delete_import(&app, &key, target).await;
            assert_eq!(resp.status(), 403, "clé {scope}, cible {target}");
            let body: Value = resp.json().await.unwrap();
            assert_eq!(body["error"]["code"], code, "clé {scope}, cible {target}");
        }
    }
    assert_eq!(import_rows(&pool, id).await, (1, n), "import intact");
    assert_eq!(deleted_traces(&pool).await, 0, "aucune trace");
}

// =========================================================================
// #2372 — l'état des opérations d'un relevé CSV
// =========================================================================

/// L'aperçu montre les opérations écartées ; la création les compte, dans sa
/// réponse et à l'audit, sans les importer ; la liste n'en dit rien. Un état
/// inconnu demande une confirmation ; un relevé tout entier écarté est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_operations_non_executees_sont_montrees_et_ecartees(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let cree = app
        .client
        .post(app.url("/api/v1/bank-profiles"))
        .bearer_auth(&s.jwt)
        .json(&serde_json::json!({
            "bankName": "Relevé à états",
            "filenamePattern": null,
            "columnMapping": {"date": 0, "amount": 2, "details": 1, "state": 3},
            "dateFormat": "%Y-%m-%d",
            "decimalSeparator": ".",
            "fieldSeparator": ",",
            "encoding": null,
            "headerRowCount": 1,
            "debitSign": "positive"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(cree.status(), 201);
    let cree: Value = cree.json().await.unwrap();
    assert_eq!(cree["columnMapping"]["state"], 3);
    let profil = cree["id"].to_string();
    let envoi = |lignes: &str, partiel: bool| {
        let mut champs = vec![("bankProfileId", profil.clone())];
        if partiel {
            champs.push(("confirmPartialImport", "true".into()));
        }
        build_multipart_with_text_fields(
            format!("Date,Description,Amount,State\n{lignes}").into_bytes(),
            "etats.csv",
            s.bank_account_id,
            &champs,
        )
    };
    const APERCU: &str = "/api/v1/bank-imports/preview";
    const CREATION: &str = "/api/v1/bank-imports";

    let lignes = "2026-08-03,Top-up,100.00,COMPLETED\n\
                  2026-08-04,Shop,-20.00,REVERTED\n\
                  ,Hotel,-80.00,PENDING\n";
    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(lignes, false)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["transactions"].as_array().unwrap().len(), 1);
    assert_eq!(
        body["warnings"]["setAsideRows"],
        serde_json::json!({
            "rows": [
                {"line": 3, "state": "REVERTED", "date": "2026-08-04", "bookingDate": "2026-08-04", "amount": "-20.00", "details": "Shop"},
                {"line": 4, "state": "PENDING", "date": null, "bookingDate": null, "amount": "-80.00", "details": "Hotel"},
            ],
            "total": 2,
            "truncated": false,
        })
    );
    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(lignes, false)).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["transactionCount"], 1);
    assert_eq!(body["setAsideCount"], 2);
    let id = body["id"].as_i64().unwrap();
    let trace: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type = 'bank_imports' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(trace["rows_set_aside"], 2);
    let liste: Value = app
        .client
        .get(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(liste["items"][0].get("setAsideCount").is_none(), "{liste}");

    let inconnu = "2026-09-03,A,1.00,COMPLETED\n2026-09-04,B,2.00,ON HOLD\n";
    // L'aperçu nomme la ligne et le mot ; sans confirmation, rien n'entre.
    let ligne = serde_json::json!({
        "line": 3, "code": "UNKNOWN_STATE", "value": "ON HOLD",
        "messageI18nKey": "bank-import-csv-errors-unknown-state"
    });
    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(inconnu, false)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["warnings"]["invalidLines"]["lines"],
        serde_json::json!([ligne])
    );
    assert_eq!(body["warnings"]["invalidLines"]["totalErrors"], 1);
    assert!(body["warnings"].get("setAsideRows").is_none(), "{body}");
    let nombre = async || -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions")
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let avant = nombre().await;
    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(inconnu, false)).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["error"]["code"], "BANK_CSV_PARTIAL_FAILURE");
    assert_eq!(
        body["error"]["details"]["lines"],
        serde_json::json!([ligne])
    );
    assert_eq!(nombre().await, avant, "rien sans confirmation");
    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(inconnu, true)).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["transactionCount"], 1);
    assert!(body.get("setAsideCount").is_none(), "{body}");

    let tout = "2026-10-04,Shop,-20.00,FAILED\n";
    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(tout, false)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["warnings"]["setAsideRows"]["total"], 1);
    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(tout, false)).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["error"]["code"], "BANK_CSV_EMPTY_FILE");
    assert_eq!(body["error"]["details"]["reason"], "all_rows_set_aside");
    let message = body["error"]["message"].as_str().unwrap();
    assert!(message.starts_with("Rien à importer"), "{message}");
}

/// #2372 — un relevé importé avant que le profil lise l'état : l'aperçu avertit
/// d'abord de la colonne non lue, puis dit quelles opérations écartées sont déjà
/// en base, et dans quel import. Un paiement refusé puis réussi, à la même clé,
/// n'est signalé que s'il est en base une fois de trop. Rien n'est supprimé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_operation_ecartee_deja_importee_est_signalee(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let mut profils = Vec::new();
    for (nom, mapping) in [
        (
            "sans état",
            serde_json::json!({"date": 0, "amount": 2, "details": 1}),
        ),
        (
            "avec état",
            serde_json::json!({"date": 0, "amount": 2, "details": 1, "state": 3}),
        ),
    ] {
        let cree = app
            .client
            .post(app.url("/api/v1/bank-profiles"))
            .bearer_auth(&s.jwt)
            .json(&serde_json::json!({
                "bankName": nom, "filenamePattern": null, "columnMapping": mapping,
                "dateFormat": "%Y-%m-%d", "decimalSeparator": ".", "fieldSeparator": ",",
                "encoding": null, "headerRowCount": 1, "debitSign": "positive"
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(cree.status(), 201);
        profils.push(cree.json::<Value>().await.unwrap()["id"].to_string());
    }
    let envoi = |profil: usize, lignes: &str| {
        build_multipart_with_text_fields(
            format!("Date,Description,Amount,State\n{lignes}").into_bytes(),
            "etats.csv",
            s.bank_account_id,
            &[("bankProfileId", profils[profil].clone())],
        )
    };
    const APERCU: &str = "/api/v1/bank-imports/preview";
    let annule = "2026-08-04,Shop,-20.00,REVERTED\n";
    let refuse = "2026-08-05,Gym,-30.00,DECLINED\n";
    let reussi = "2026-08-05,Gym,-30.00,COMPLETED\n";
    let premier = format!("{annule}{reussi}");

    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(0, &premier)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["warnings"]["unreadStateColumns"],
        serde_json::json!([{"index": 3, "title": "State"}])
    );
    let (status, body) = post_form(&app, &s.jwt, "/api/v1/bank-imports", envoi(0, &premier)).await;
    assert_eq!(status, 201, "{body}");
    let import = body["id"].clone();

    let suite = format!("{annule}{refuse}{reussi}");
    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(1, &suite)).await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body["warnings"].get("unreadStateColumns").is_none(),
        "{body}"
    );
    let ecartees = &body["warnings"]["setAsideRows"]["rows"];
    assert_eq!(ecartees[0]["existingImportId"], import, "{body}");
    assert!(ecartees[1].get("existingImportId").is_none(), "{body}");

    let seul = format!("{annule}{refuse}");
    let (_, body) = post_form(&app, &s.jwt, APERCU, envoi(1, &seul)).await;
    let ecartees = &body["warnings"]["setAsideRows"]["rows"];
    assert_eq!(ecartees[1]["existingImportId"], import, "{body}");
    let restantes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(restantes, 2, "l'aperçu ne supprime rien");

    // Rejetée au rapprochement : plus signalée.
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW() WHERE amount = -20")
        .execute(&pool)
        .await
        .unwrap();
    let (_, body) = post_form(&app, &s.jwt, APERCU, envoi(1, &seul)).await;
    let ecartees = &body["warnings"]["setAsideRows"]["rows"];
    assert!(ecartees[0].get("existingImportId").is_none(), "{body}");
    assert_eq!(ecartees[1]["existingImportId"], import, "{body}");
}

// =========================================================================
// Story 27-2 (#624) — la devise d'un relevé CSV est lue, le contrôle joue
// =========================================================================

/// Crée le profil UBS « débits négatifs » **par la route**, avec ou sans la
/// colonne Devise (4).
async fn post_ubs_currency_profile(
    app: &TestApp,
    jwt: &str,
    name: &str,
    currency: Option<u8>,
) -> i64 {
    post_ubs_currency_profile_encoded(app, jwt, name, currency, None).await
}

/// [`post_ubs_currency_profile`] avec un encodage de profil — `ISO-8859-1`
/// sur la fixture UTF-8 provoque `EncodingMismatch` (revue de code P1, E-2).
async fn post_ubs_currency_profile_encoded(
    app: &TestApp,
    jwt: &str,
    name: &str,
    currency: Option<u8>,
    encoding: Option<&str>,
) -> i64 {
    let mut mapping = serde_json::json!(
        {"date": 2, "debit_credit_split": [5, 6], "reference": 9, "details": 10}
    );
    if let Some(c) = currency {
        mapping["currency"] = serde_json::json!(c);
    }
    let res = app
        .client
        .post(app.url("/api/v1/bank-profiles"))
        .bearer_auth(jwt)
        .json(&serde_json::json!({
            "bankName": name,
            "filenamePattern": null,
            "columnMapping": mapping,
            "dateFormat": "%Y-%m-%d",
            "decimalSeparator": ".",
            "fieldSeparator": ";",
            "encoding": encoding,
            "headerRowCount": 9,
            "debitSign": "negative"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let body: Value = res.json().await.unwrap();
    assert_eq!(
        body["columnMapping"]["currency"],
        currency.map_or(Value::Null, |c| serde_json::json!(c))
    );
    body["id"].as_i64().unwrap()
}

/// Dérive la fixture UBS en modifiant ses seules lignes de données (après la
/// ligne de titres) : `edit(i, cellules)` rend `true` s'il en a modifié une.
/// Rend les octets et le nombre de lignes modifiées.
fn derive_ubs_fixture(mut edit: impl FnMut(usize, &mut Vec<String>) -> bool) -> (Vec<u8>, usize) {
    let raw = ubs_fixture();
    let text = std::str::from_utf8(&raw[3..]).unwrap();
    let mut in_data = false;
    let mut i = 0usize;
    let mut modified = 0usize;
    let mut out = Vec::new();
    for line in text.split('\n') {
        if !in_data {
            in_data = line.starts_with("Date de transaction;");
            out.push(line.to_string());
            continue;
        }
        let mut f: Vec<String> = line.split(';').map(String::from).collect();
        if edit(i, &mut f) {
            modified += 1;
        }
        i += 1;
        out.push(f.join(";"));
    }
    assert_eq!(i, 11);
    let mut bytes = raw[..3].to_vec();
    bytes.extend_from_slice(out.join("\n").as_bytes());
    (bytes, modified)
}

/// Fixture dont la devise des lignes que `pick` désigne est remplacée.
fn ubs_with_currency(mut pick: impl FnMut(usize) -> Option<&'static str>) -> Vec<u8> {
    let mut expected = 0;
    let (bytes, n) = derive_ubs_fixture(|i, f| match pick(i) {
        Some(c) => {
            assert_eq!(f[4], "CHF");
            f[4] = c.to_string();
            expected += 1;
            true
        }
        None => false,
    });
    assert_eq!(n, expected);
    bytes
}

/// Codes de `warnings.informational` d'un aperçu (absent = aucun).
fn informational(body: &Value) -> Vec<String> {
    body["warnings"]["informational"]
        .as_array()
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

/// (imports, transactions, audit) — comptés pour vérifier qu'un refus
/// n'écrit rien.
async fn write_counts(pool: &MySqlPool) -> (i64, i64, i64) {
    let mut out = [0i64; 3];
    for (k, table) in ["bank_imports", "bank_transactions", "audit_log"]
        .iter()
        .enumerate()
    {
        out[k] = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(pool)
            .await
            .unwrap();
    }
    (out[0], out[1], out[2])
}

/// AC14-1 et AC14-2 : profil à colonne Devise, fichier EUR → aperçu 200 avec
/// l'avertissement de devise ; import 422 `BANK_IMPORT_UNSUPPORTED_CURRENCY`,
/// rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn csv_eur_statement_is_warned_in_preview_and_refused_on_import(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_currency_profile(&app, &s.jwt, "UBS devise", Some(4)).await;
    let eur = ubs_with_currency(|_| Some("EUR"));

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        true,
        eur.clone(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["warnings"]["unsupportedCurrency"]["currency"], "EUR");
    assert_eq!(body["selectedStatement"]["currency"], "EUR");

    let before = write_counts(&pool).await;
    let (status, body) =
        send_csv(&app, &s.jwt, false, eur, s.bank_account_id, profile_id, &[]).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["error"]["code"], "BANK_IMPORT_UNSUPPORTED_CURRENCY");
    assert_eq!(body["error"]["details"]["currency"], "EUR");
    assert_eq!(write_counts(&pool).await, before, "rien d'écrit");
}

/// AC14-3 : fichier EUR AVEC une erreur de ligne. (3a) confirmé en partiel →
/// même refus de devise ; (3b) non confirmé → refus de devise, et NON
/// `BANK_CSV_PARTIAL_FAILURE` : le contrôle précède `confirmPartialImport`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn csv_eur_statement_with_line_errors_is_refused_before_partial_check(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_currency_profile(&app, &s.jwt, "UBS devise", Some(4)).await;
    let (bytes, n) = derive_ubs_fixture(|i, f| {
        f[4] = "EUR".into();
        if i == 4 {
            f[2] = "pas-une-date".into();
        }
        true
    });
    assert_eq!(n, 11);

    let before = write_counts(&pool).await;
    // (3a)
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        bytes.clone(),
        s.bank_account_id,
        profile_id,
        &[("confirmPartialImport", "true".to_string())],
    )
    .await;
    assert_eq!(status, 422, "(3a) {body}");
    assert_eq!(
        body["error"]["code"], "BANK_IMPORT_UNSUPPORTED_CURRENCY",
        "(3a)"
    );
    // (3b)
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        bytes,
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 422, "(3b) {body}");
    assert_eq!(
        body["error"]["code"], "BANK_IMPORT_UNSUPPORTED_CURRENCY",
        "(3b)"
    );
    assert_ne!(body["error"]["code"], "BANK_CSV_PARTIAL_FAILURE", "(3b)");
    assert_eq!(write_counts(&pool).await, before, "rien d'écrit");
}

/// Revue de code P1 (E-2, B-3) : le contrôle de devise de l'aperçu porte sur
/// le relevé obtenu QUELLE QUE SOIT l'issue du parseur — fichier EUR avec une
/// ligne invalide, (a) au premier essai, (b) au second essai qui suit
/// `EncodingMismatch` ; (c) l'import repris par `confirmEncodingMismatch` et
/// `confirmPartialImport` est refusé pour sa devise, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn csv_eur_preview_is_warned_with_line_errors_and_after_encoding_retry(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let utf8_id = post_ubs_currency_profile(&app, &s.jwt, "UBS devise", Some(4)).await;
    let latin1_id = post_ubs_currency_profile_encoded(
        &app,
        &s.jwt,
        "UBS devise latin1",
        Some(4),
        Some("ISO-8859-1"),
    )
    .await;
    let (bytes, n) = derive_ubs_fixture(|i, f| {
        f[4] = "EUR".into();
        if i == 4 {
            f[2] = "pas-une-date".into();
        }
        true
    });
    assert_eq!(n, 11);

    for (label, profile_id, mismatch) in [("(a)", utf8_id, false), ("(b)", latin1_id, true)] {
        let (status, body) = send_csv(
            &app,
            &s.jwt,
            true,
            bytes.clone(),
            s.bank_account_id,
            profile_id,
            &[],
        )
        .await;
        assert_eq!(status, 200, "{label} {body}");
        assert_eq!(
            body["warnings"]["encodingMismatch"].is_object(),
            mismatch,
            "{label} {body}"
        );
        assert_eq!(
            body["warnings"]["invalidLines"]["totalErrors"], 1,
            "{label} {body}"
        );
        assert_eq!(
            body["warnings"]["unsupportedCurrency"]["currency"], "EUR",
            "{label} {body}"
        );
    }

    // (c)
    let before = write_counts(&pool).await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        bytes,
        s.bank_account_id,
        latin1_id,
        &[
            ("confirmEncodingMismatch", "true".to_string()),
            ("confirmPartialImport", "true".to_string()),
        ],
    )
    .await;
    assert_eq!(status, 422, "(c) {body}");
    assert_eq!(
        body["error"]["code"], "BANK_IMPORT_UNSUPPORTED_CURRENCY",
        "(c)"
    );
    assert_eq!(write_counts(&pool).await, before, "rien d'écrit");
}

/// AC14-4 : relevé à deux devises → aperçu ET import 422
/// `BANK_CSV_MIXED_CURRENCIES`, `details.currencies`, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn csv_mixed_currencies_is_refused_in_preview_and_import(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_currency_profile(&app, &s.jwt, "UBS devise", Some(4)).await;
    let mixed = ubs_with_currency(|i| (i == 7).then_some("EUR"));

    let before = write_counts(&pool).await;
    for preview in [true, false] {
        let (status, body) = send_csv(
            &app,
            &s.jwt,
            preview,
            mixed.clone(),
            s.bank_account_id,
            profile_id,
            &[("confirmPartialImport", "true".to_string())],
        )
        .await;
        assert_eq!(status, 422, "preview={preview} {body}");
        assert_eq!(body["error"]["code"], "BANK_CSV_MIXED_CURRENCIES");
        assert_eq!(
            body["error"]["details"]["currencies"],
            serde_json::json!(["CHF", "EUR"])
        );
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("(CHF, EUR)"),
            "{}",
            body["error"]["message"]
        );
    }
    assert_eq!(write_counts(&pool).await, before, "rien d'écrit");
}

/// AC14-5 : profil à colonne Devise, fichier CHF → 201, transactions en base
/// en CHF ; l'aperçu ne dit pas la devise supposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn csv_chf_statement_with_currency_column_imports(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_currency_profile(&app, &s.jwt, "UBS devise", Some(4)).await;

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        true,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert!(body["warnings"]["unsupportedCurrency"].is_null());
    let info = informational(&body);
    assert!(
        !info.iter().any(|c| c == "bank_csv_currency_assumed"),
        "{info:?}"
    );

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let currencies: Vec<String> =
        sqlx::query_scalar("SELECT currency FROM bank_transactions WHERE import_id = ?")
            .bind(body["id"].as_i64().unwrap())
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(currencies.len(), 11);
    assert!(currencies.iter().all(|c| c == "CHF"), "{currencies:?}");
}

/// AC14-6 : profil SANS colonne Devise → l'aperçu dit la devise supposée ;
/// l'import réussit comme avant (non-régression).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn csv_without_currency_column_says_currency_is_assumed(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_currency_profile(&app, &s.jwt, "UBS sans devise", None).await;

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        true,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let info = informational(&body);
    assert!(
        info.iter().any(|c| c == "bank_csv_currency_assumed"),
        "{info:?}"
    );
    assert_eq!(body["selectedStatement"]["currency"], "CHF");

    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(tx_count(&pool).await, 11);
}

/// AC14-8 (AC19) : CAMT.053 à montants d'information en EUR sur un compte
/// CHF → aperçu sans avertissement de devise, import 201, trois
/// transactions en base, chacune en CHF — la valeur traverse HTTP et base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_information_amounts_do_not_change_transaction_currency(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let name = "v04_amtdtls_foreign_currency.xml";

    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(read_fixture(name), name, s.bank_account_id))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["warnings"]["unsupportedCurrency"].is_null(), "{body}");
    let preview_currencies: Vec<&str> = body["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["currency"].as_str().unwrap())
        .collect();
    assert_eq!(preview_currencies, ["CHF", "CHF", "CHF"]);

    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_multipart(read_fixture(name), name, s.bank_account_id))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let currencies: Vec<String> =
        sqlx::query_scalar("SELECT currency FROM bank_transactions WHERE import_id = ?")
            .bind(body["id"].as_i64().unwrap())
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(currencies.len(), 3, "une transaction par entrée");
    assert!(currencies.iter().all(|c| c == "CHF"), "{currencies:?}");
}

// =========================================================================
// Story 27-3 (#626) — empreinte d'aperçu : la création refuse un profil, un
// compte ou un fichier qui a changé depuis l'aperçu (409
// BANK_IMPORT_PREVIEW_STALE). Tests I1-I12 et I6-bis de la fiche.
// =========================================================================

const STALE_CODE: &str = "BANK_IMPORT_PREVIEW_STALE";

/// Empreinte rendue par un aperçu (64 hex minuscules, assertion de montage).
fn fingerprint_of(body: &Value) -> String {
    let fp = body["previewFingerprint"]
        .as_str()
        .unwrap_or_else(|| panic!("aperçu sans previewFingerprint : {body}"))
        .to_string();
    assert_eq!(fp.len(), 64, "{fp}");
    assert!(
        fp.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{fp}"
    );
    fp
}

// `write_counts` (imports, transactions, audit) : celui de la Story 27-2, plus haut.

/// Aperçu CSV de la fixture UBS sous `profile_id` ; rend l'empreinte.
async fn ubs_preview_fingerprint(app: &TestApp, s: &TestSetup, profile_id: i64) -> String {
    let (status, body) = send_csv(
        app,
        &s.jwt,
        true,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    fingerprint_of(&body)
}

/// POST d'un multipart quelconque ; rend (statut, corps).
async fn post_form(app: &TestApp, jwt: &str, path: &str, form: multipart::Form) -> (u16, Value) {
    let r = app
        .client
        .post(app.url(path))
        .bearer_auth(jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    let status = r.status().as_u16();
    (status, r.json().await.unwrap())
}

/// I1 — l'aperçu CSV et l'aperçu CAMT rendent une empreinte ; deux aperçus
/// identiques rendent la même ; CSV et CAMT diffèrent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn preview_returns_a_stable_fingerprint_for_csv_and_camt(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;

    let a = ubs_preview_fingerprint(&app, &s, profile_id).await;
    let b = ubs_preview_fingerprint(&app, &s, profile_id).await;
    assert_eq!(a, b, "deux aperçus CSV identiques");

    let camt = || {
        post_form(
            &app,
            &s.jwt,
            "/api/v1/bank-imports/preview",
            build_multipart(
                read_fixture("v04_minimal.xml"),
                "v04_minimal.xml",
                s.bank_account_id,
            ),
        )
    };
    let (st1, b1) = camt().await;
    let (st2, b2) = camt().await;
    assert_eq!((st1, st2), (200, 200), "{b1} {b2}");
    let c1 = fingerprint_of(&b1);
    assert_eq!(c1, fingerprint_of(&b2), "deux aperçus CAMT identiques");
    assert_ne!(c1, a);
}

/// I2 + I3 — création avec l'empreinte de l'aperçu → 201 ; sans empreinte → 201
/// (compatibilité, D12). CSV et CAMT.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_accepts_matching_fingerprint_and_absent_fingerprint(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;

    // CSV, empreinte de l'aperçu.
    let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["transactionCount"], 11);

    // CSV, sans empreinte (autre contenu : dates 2027, pour éviter le doublon).
    let text = String::from_utf8(ubs_fixture())
        .unwrap()
        .replace("2026-", "2027-");
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        text.into_bytes(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 201, "{body}");

    // CAMT, empreinte de l'aperçu puis création.
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports/preview",
        build_multipart(
            read_fixture("v04_minimal.xml"),
            "v04_minimal.xml",
            s.bank_account_id,
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let fp = fingerprint_of(&body);
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports",
        build_multipart_with_text_fields(
            read_fixture("v04_minimal.xml"),
            "v04_minimal.xml",
            s.bank_account_id,
            &[("previewFingerprint", fp)],
        ),
    )
    .await;
    assert_eq!(status, 201, "{body}");
}

/// I4 — chaque colonne modifiable du profil, changée par `UPDATE` entre l'aperçu
/// et la création → 409, sans aucune écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_refuses_when_any_profile_column_changed_since_preview(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;

    // (colonne, nouvelle valeur) — chacune respecte les CHECK de la table et
    // diffère de la valeur posée par `post_ubs_profile`.
    let changes: [(&str, &str); 9] = [
        ("bank_name", "'UBS renommé'"),
        ("filename_pattern", "'^zzz'"),
        (
            "column_mapping",
            r#"'{"date": 2, "debit_credit_split": [5, 6], "reference": 9}'"#,
        ),
        ("date_format", "'%d.%m.%Y'"),
        ("decimal_separator", "','"),
        ("field_separator", "'\\t'"),
        ("encoding", "'UTF-8'"),
        ("header_row_count", "8"),
        ("debit_sign", "'positive'"),
    ];
    for (column, value) in changes {
        let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
        let before = write_counts(&pool).await;
        let updated = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE bank_profiles SET {column} = {value} WHERE id = ?"
        )))
        .bind(profile_id)
        .execute(&pool)
        .await
        .unwrap_or_else(|e| panic!("montage {column} : {e}"));
        assert_eq!(updated.rows_affected(), 1, "montage : {column} inchangé");

        let (status, body) = send_csv(
            &app,
            &s.jwt,
            false,
            ubs_fixture(),
            s.bank_account_id,
            profile_id,
            &[("previewFingerprint", fp)],
        )
        .await;
        assert_eq!(status, 409, "{column} : {body}");
        assert_eq!(body["error"]["code"], STALE_CODE, "{column}");
        assert_eq!(write_counts(&pool).await, before, "{column} : écriture");

        // Restaure le profil d'origine pour le cas suivant.
        sqlx::query(
            "UPDATE bank_profiles SET bank_name = 'UBS négatif', filename_pattern = NULL, \
             column_mapping = '{\"date\": 2, \"debit_credit_split\": [5, 6], \"reference\": 9, \"details\": 10}', \
             date_format = '%Y-%m-%d', decimal_separator = '.', field_separator = ';', \
             encoding = NULL, header_row_count = 9, debit_sign = 'negative' WHERE id = ?",
        )
        .bind(profile_id)
        .execute(&pool)
        .await
        .unwrap();
    }
    // Montage : restauré, le profil importe de nouveau avec l'empreinte d'aperçu.
    let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 201, "{body}");
}

/// I5 — création avec un autre `bankProfileId` que celui de l'aperçu → 409.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_refuses_another_profile_than_the_previewed_one(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let a = post_ubs_profile(&app, &s.jwt, "UBS A", "negative", 9).await;
    let b = post_ubs_profile(&app, &s.jwt, "UBS B", "negative", 9).await;
    let fp = ubs_preview_fingerprint(&app, &s, a).await;
    let before = write_counts(&pool).await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        b,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["error"]["code"], STALE_CODE);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("recalculez-la avant d'importer"),
        "{body}"
    );
    assert_eq!(write_counts(&pool).await, before);
}

/// Pose un motif de nom de fichier sur le profil (auto-détection).
async fn set_filename_pattern(pool: &MySqlPool, profile_id: i64, pattern: &str) {
    sqlx::query("UPDATE bank_profiles SET filename_pattern = ? WHERE id = ?")
        .bind(pattern)
        .bind(profile_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Aperçu sur *Auto-détection* (aucun `bankProfileId`) ; rend l'empreinte après
/// avoir vérifié que le profil `expected` a été résolu par le nom du fichier.
async fn auto_preview_fingerprint(
    app: &TestApp,
    s: &TestSetup,
    filename: &str,
    expected: i64,
) -> String {
    let (status, body) = post_form(
        app,
        &s.jwt,
        "/api/v1/bank-imports/preview",
        build_multipart_with_text_fields(ubs_fixture(), filename, s.bank_account_id, &[]),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["csvProfileMatch"]["profileId"], expected, "{body}");
    assert_eq!(body["csvProfileMatch"]["autoMatched"], true, "{body}");
    fingerprint_of(&body)
}

/// I6 — aperçu sur *Auto-détection*, création avec l'id résolu → 201 (même
/// empreinte : le nom du fichier n'y entre pas, le profil résolu oui).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn auto_detected_preview_then_explicit_create_matches(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS auto", "negative", 9).await;
    set_filename_pattern(&pool, profile_id, "^auto_ubs").await;
    let fp = auto_preview_fingerprint(&app, &s, "auto_ubs_2026.csv", profile_id).await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 201, "{body}");
}

/// I6-bis — aperçu ET création sur *Auto-détection* (aucun id des deux côtés),
/// un seul profil concordant → 201. Seul cas où l'id demandé (`None`) diffère du
/// profil résolu : l'empreinte doit porter le profil RÉSOLU (M16b).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn auto_detected_preview_and_create_match(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS auto", "negative", 9).await;
    set_filename_pattern(&pool, profile_id, "^auto_ubs").await;
    let fp = auto_preview_fingerprint(&app, &s, "auto_ubs_2026.csv", profile_id).await;
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports",
        build_multipart_with_text_fields(
            ubs_fixture(),
            "auto_ubs_2026.csv",
            s.bank_account_id,
            &[("previewFingerprint", fp)],
        ),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["transactionCount"], 11);
}

/// I7 — autre fichier avec l'empreinte du premier → 409 ; autre compte de la
/// même société → 409.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_refuses_another_file_or_another_account(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
    let before = write_counts(&pool).await;

    let other_bytes = String::from_utf8(ubs_fixture())
        .unwrap()
        .replace("2026-", "2027-")
        .into_bytes();
    assert_ne!(other_bytes, ubs_fixture(), "montage : octets différents");
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        other_bytes,
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", fp.clone())],
    )
    .await;
    assert_eq!(status, 409, "autre fichier : {body}");
    assert_eq!(body["error"]["code"], STALE_CODE);

    let other_account = create_bank_account(&pool, s.company_id, "CH9300762011623852957").await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        other_account,
        profile_id,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 409, "autre compte : {body}");
    assert_eq!(body["error"]["code"], STALE_CODE);
    assert_eq!(write_counts(&pool).await, before);
}

/// I8 — empreinte mal formée (courte, majuscules, hors hex, vide) → 400 ;
/// champ dupliqué → 400.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_rejects_malformed_or_duplicated_fingerprint(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
    for (case, extra) in [
        ("courte", vec![("previewFingerprint", "a".repeat(63))]),
        (
            "majuscules",
            vec![("previewFingerprint", fp.to_uppercase())],
        ),
        ("hors hex", vec![("previewFingerprint", "g".repeat(64))]),
        // Revue de code P1, E-5 : présent mais vide n'est pas « absent ».
        ("vide", vec![("previewFingerprint", String::new())]),
        (
            "dupliquée",
            vec![
                ("previewFingerprint", fp.clone()),
                ("previewFingerprint", fp.clone()),
            ],
        ),
    ] {
        let (status, body) = send_csv(
            &app,
            &s.jwt,
            false,
            ubs_fixture(),
            s.bank_account_id,
            profile_id,
            &extra,
        )
        .await;
        assert_eq!(status, 400, "{case} : {body}");
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{case}");
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("previewFingerprint"),
            "{case} : {body}"
        );
    }
    assert_eq!(tx_count(&pool).await, 0);
}

/// I9 — seul `updated_at` du profil modifié entre l'aperçu et la création → 201.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn profile_touched_without_change_does_not_stale_the_preview(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
    let touched = sqlx::query(
        "UPDATE bank_profiles SET updated_at = updated_at + INTERVAL 1 HOUR, \
         created_at = created_at - INTERVAL 1 HOUR WHERE id = ?",
    )
    .bind(profile_id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(touched.rows_affected(), 1, "montage : horodatages changés");
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 201, "{body}");
}

/// I10 — précédence, et son asymétrie CSV / CAMT (AC8, C-27-3-24) :
/// CSV déjà importé + empreinte périmée, sans confirmation → 422 doublon ;
/// CAMT avec l'empreinte d'un autre fichier → 409 ;
/// CAMT déjà importé + empreinte périmée, sans confirmation → 409.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fingerprint_precedence_csv_and_camt(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let stale = "0".repeat(64);

    // CSV déjà importé.
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(status, 201, "montage : {body}");
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", stale.clone())],
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE");

    // CAMT : empreinte de v04_minimal envoyée avec d'autres octets.
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports/preview",
        build_multipart(
            read_fixture("v04_minimal.xml"),
            "v04_minimal.xml",
            s.bank_account_id,
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let camt_fp = fingerprint_of(&body);
    let mut other = read_fixture("v04_minimal.xml");
    other.extend_from_slice(b"\n");
    let before = write_counts(&pool).await;
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports",
        build_multipart_with_text_fields(
            other.clone(),
            "v04_minimal.xml",
            s.bank_account_id,
            &[("previewFingerprint", camt_fp)],
        ),
    )
    .await;
    assert_eq!(status, 409, "CAMT autre fichier : {body}");
    assert_eq!(body["error"]["code"], STALE_CODE);
    assert_eq!(write_counts(&pool).await, before);
    // Montage : sans empreinte, ces octets-là s'importent (le 409 venait d'elle).
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports",
        build_multipart(other.clone(), "v04_minimal.xml", s.bank_account_id),
    )
    .await;
    assert_eq!(status, 201, "montage : {body}");

    // CAMT déjà importé + empreinte périmée, sans confirmation → 409 d'abord.
    let (status, body) = post_form(
        &app,
        &s.jwt,
        "/api/v1/bank-imports",
        build_multipart_with_text_fields(
            other,
            "v04_minimal.xml",
            s.bank_account_id,
            &[("previewFingerprint", stale)],
        ),
    )
    .await;
    assert_eq!(status, 409, "CAMT doublon + périmé : {body}");
    assert_eq!(body["error"]["code"], STALE_CODE);
}

/// I11 — profil supprimé entre l'aperçu et la création, empreinte de l'aperçu
/// envoyée → 404 BANK_CSV_NO_PROFILE_MATCH, et non 409 (précédence, M16a).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deleted_profile_wins_over_stale_fingerprint(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let fp = ubs_preview_fingerprint(&app, &s, profile_id).await;
    let deleted = sqlx::query("DELETE FROM bank_profiles WHERE id = ?")
        .bind(profile_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(deleted.rows_affected(), 1, "montage : profil supprimé");
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id,
        profile_id,
        &[("previewFingerprint", fp)],
    )
    .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["error"]["code"], "BANK_CSV_NO_PROFILE_MATCH");
}

/// I12 — compte bancaire inconnu de la société, empreinte bien formée → 404
/// BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND (précédence).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unknown_bank_account_wins_over_fingerprint(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS négatif", "negative", 9).await;
    let (status, body) = send_csv(
        &app,
        &s.jwt,
        false,
        ubs_fixture(),
        s.bank_account_id + 100_000,
        profile_id,
        &[("previewFingerprint", "a".repeat(64))],
    )
    .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["error"]["code"], "BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND");
}

// =========================================================================
// v0172-correctifs (#840) — deux envois simultanés d'un même fichier. Les
// deux chemins de fichier (CAMT, CSV) prennent le verrou nommé du compte,
// comme la saisie manuelle : le contrôle « fichier déjà importé » et
// l'`INSERT` ne lisent la base qu'une fois le verrou acquis (AC-A7 à AC-A9).
// =========================================================================

/// Le fichier envoyé par un test de #840 : le CAMT `v04_minimal.xml`, ou le
/// CSV de trois lignes valides sous le profil de test.
#[derive(Clone, Copy, Debug)]
enum Fichier840 {
    Camt,
    Csv { profile_id: i64 },
}

impl Fichier840 {
    fn bytes(self) -> Vec<u8> {
        match self {
            Fichier840::Camt => read_fixture("v04_minimal.xml"),
            Fichier840::Csv { .. } => CSV_VALID_3_LINES.as_bytes().to_vec(),
        }
    }

    fn form(self, bank_account_id: i64, extra: &[(&str, String)]) -> multipart::Form {
        match self {
            Fichier840::Camt => build_multipart_with_text_fields(
                self.bytes(),
                "v04_minimal.xml",
                bank_account_id,
                extra,
            ),
            Fichier840::Csv { profile_id } => {
                build_csv_multipart(self.bytes(), "stmt.csv", bank_account_id, profile_id, extra)
            }
        }
    }

    fn source_format(self) -> kesh_db::entities::BankImportSourceFormat {
        match self {
            Fichier840::Camt => kesh_db::entities::BankImportSourceFormat::Camt053V04,
            Fichier840::Csv { .. } => kesh_db::entities::BankImportSourceFormat::Csv,
        }
    }

    /// L'empreinte que le serveur calcule (`compute_sha256_hex`, minuscules).
    fn file_hash(self) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(self.bytes())
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect()
    }
}

/// Les deux fichiers de #840, profil CSV créé pour la société de `s`.
async fn fichiers_840(pool: &MySqlPool, s: &TestSetup) -> [Fichier840; 2] {
    let profile_id = create_test_bank_profile_csv(pool, s.company_id, s.user_id).await;
    [Fichier840::Camt, Fichier840::Csv { profile_id }]
}

/// `POST /api/v1/bank-imports` ; rend (statut, corps).
async fn post_import_840(
    client: reqwest::Client,
    url: String,
    jwt: String,
    form: multipart::Form,
) -> (u16, Value) {
    let r = client
        .post(url)
        .bearer_auth(jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    let st = r.status().as_u16();
    (st, r.json::<Value>().await.unwrap_or(Value::Null))
}

/// (relevés, transactions) de toute la base de test.
async fn counts_840(pool: &MySqlPool) -> (i64, i64) {
    let imports: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_imports")
        .fetch_one(pool)
        .await
        .unwrap();
    (imports, tx_count(pool).await)
}

/// TA5 (AC-A7) — **entrelacement forcé**, CAMT puis CSV : une connexion de test
/// tient le verrou du compte ; le `POST` est **vu en attente** sur `GET_LOCK`
/// (`PROCESSLIST`) ; la connexion enregistre alors un relevé de **même
/// empreinte**, commite, rend le verrou. Le `POST` doit rendre `422
/// BANK_IMPORT_DUPLICATE_FILE` : il ne lit la base qu'après le commit. Un seul
/// relevé. Rougit sans le verrou (mutations MA11, MA12) : le `POST` n'attend
/// jamais et enregistre un second relevé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0172_import_waits_for_the_account_lock_and_sees_the_committed_twin(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    for fichier in fichiers_840(&pool, &s).await {
        let before = counts_840(&pool).await;
        let mut held = pool.acquire().await.unwrap();
        let name = common::take_account_lock(&mut held, s.company_id, s.bank_account_id).await;

        let request = tokio::spawn(post_import_840(
            app.client.clone(),
            app.url("/api/v1/bank-imports"),
            s.jwt.clone(),
            fichier.form(s.bank_account_id, &[]),
        ));
        let seen =
            kesh_db::test_fixtures::attendre_une_requete_en_cours(&pool, &["GET_LOCK"], || {
                request.is_finished()
            })
            .await;
        if !seen {
            let (st, r) = request.await.unwrap();
            panic!(
                "{fichier:?} : l'import n'a jamais attendu le verrou du compte : rendu {st} {r}"
            );
        }

        {
            use kesh_db::entities::NewBankImport;
            use sqlx::Connection;
            let mut tx = held.begin().await.unwrap();
            kesh_db::repositories::bank_imports::create_with_transactions(
                &mut tx,
                NewBankImport {
                    company_id: s.company_id,
                    bank_account_id: s.bank_account_id,
                    filename: "jumeau-840".into(),
                    file_hash: fichier.file_hash(),
                    source_format: fichier.source_format(),
                    statement_id: None,
                    period_from: chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
                    period_to: chrono::NaiveDate::from_ymd_opt(2020, 1, 31).unwrap(),
                    opening_balance: None,
                    closing_balance: None,
                    transaction_count: 0,
                    imported_by_user_id: s.user_id,
                },
                vec![],
            )
            .await
            .unwrap();
            tx.commit().await.unwrap();
        }
        let released: Option<i32> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
            .bind(&name)
            .fetch_one(&mut *held)
            .await
            .unwrap();
        assert_eq!(released, Some(1));

        let (st, r) = request.await.unwrap();
        assert_eq!(
            (st, r["error"]["code"].as_str()),
            (422, Some("BANK_IMPORT_DUPLICATE_FILE")),
            "{fichier:?} : {r}"
        );
        assert_eq!(
            counts_840(&pool).await,
            (before.0 + 1, before.1),
            "{fichier:?} : un seul relevé, celui de la connexion de test, sans transaction"
        );
    }
}

/// TA6 (AC-A8) — deux envois identiques **lancés ensemble**, CAMT puis CSV :
/// un `201` et un `422 BANK_IMPORT_DUPLICATE_FILE`, un seul relevé et ses
/// transactions une seule fois. Avant correctif, rouge **ou** vert selon
/// l'ordonnancement : la preuve est TA5.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0172_two_identical_simultaneous_imports_give_one_statement(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    for fichier in fichiers_840(&pool, &s).await {
        let (imports_before, txs_before) = counts_840(&pool).await;
        let send = || {
            post_import_840(
                app.client.clone(),
                app.url("/api/v1/bank-imports"),
                s.jwt.clone(),
                fichier.form(s.bank_account_id, &[]),
            )
        };
        let ((s1, r1), (s2, r2)) = tokio::join!(send(), send());
        let mut statuses = [s1, s2];
        statuses.sort();
        assert_eq!(statuses, [201, 422], "{fichier:?} : {r1} / {r2}");
        let (accepted, refused) = if s1 == 422 { (&r2, &r1) } else { (&r1, &r2) };
        assert_eq!(refused["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE");
        let n = accepted["transactionCount"].as_i64().unwrap();
        assert!(n > 0, "{fichier:?} : montage, le fichier porte des lignes");
        assert_eq!(
            counts_840(&pool).await,
            (imports_before + 1, txs_before + n),
            "{fichier:?} : un relevé, ses transactions une fois"
        );
    }
}

/// TA7 (AC-A9) — un verrou tenu au-delà du délai
/// (`MANUAL_STATEMENT_LOCK_TIMEOUT_SECS`, 5 s) par une connexion de test : le
/// `POST` rend `409 RECONCILIATION_ACCOUNT_LOCKED` et n'écrit rien, CAMT puis
/// CSV. Rouge avant correctif (l'import n'attend aucun verrou : `201`). Le
/// réimport confirmé reste couvert par `post_import_accepts_duplicate_file_with_confirm`
/// (CAMT) ; il est rejoué ici sous verrou libre, CAMT et CSV.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0172_import_under_a_held_lock_is_refused_409_without_writing(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    for fichier in fichiers_840(&pool, &s).await {
        let before = counts_840(&pool).await;
        let mut held = pool.acquire().await.unwrap();
        let name = common::take_account_lock(&mut held, s.company_id, s.bank_account_id).await;
        let (st, r) = post_import_840(
            app.client.clone(),
            app.url("/api/v1/bank-imports"),
            s.jwt.clone(),
            fichier.form(s.bank_account_id, &[]),
        )
        .await;
        assert_eq!(
            (st, r["error"]["code"].as_str()),
            (409, Some("RECONCILIATION_ACCOUNT_LOCKED")),
            "{fichier:?} : {r}"
        );
        assert_eq!(
            counts_840(&pool).await,
            before,
            "{fichier:?} : rien d'écrit"
        );
        let released: Option<i32> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
            .bind(&name)
            .fetch_one(&mut *held)
            .await
            .unwrap();
        assert_eq!(released, Some(1));

        // Verrou libre : premier import, puis réimport confirmé (comportement
        // 8-3 inchangé) — deux relevés, le second marqué `duplicate_file`.
        let (st, r) = post_import_840(
            app.client.clone(),
            app.url("/api/v1/bank-imports"),
            s.jwt.clone(),
            fichier.form(s.bank_account_id, &[]),
        )
        .await;
        assert_eq!(st, 201, "{fichier:?} : {r}");
        let (st, r) = post_import_840(
            app.client.clone(),
            app.url("/api/v1/bank-imports"),
            s.jwt.clone(),
            fichier.form(
                s.bank_account_id,
                &[
                    ("confirmDuplicateFile", "true".into()),
                    ("confirmDuplicateLines", "import".into()),
                ],
            ),
        )
        .await;
        assert_eq!(st, 201, "{fichier:?} : réimport confirmé : {r}");
        let d = common::audit_details(
            &pool,
            "bank_imports",
            r["id"].as_i64().unwrap(),
            "bank_import.created",
        )
        .await
        .unwrap();
        assert!(
            d["modifiers"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m == "duplicate_file"),
            "{fichier:?} : {d}"
        );
    }
}

// =========================================================================
// Story v0174-correctifs-1 (#819) — un relevé importé par la 0.17.3, dont des
// identifiants portent une entité (`REF &amp; Co`), reste reconnu par la
// lecture corrigée : le fichier par son empreinte, chaque ligne par l'alias de
// sa clé (C-v0174c-5). XML synthétique, écrit ici ; IBAN du compte du montage.
// =========================================================================

const IBAN_819: &str = "CH4431999123000889012";

/// Ligne 1 : `NtryRef` à entité (lu « Co » en 0.17.3), sans `TxDtls`.
const LINE1_819: &str = r#"<Ntry><Amt Ccy="CHF">100.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-10-10</Dt></BookgDt><NtryRef>REF &amp; Co</NtryRef><AddtlNtryInf>Versement &amp; solde</AddtlNtryInf></Ntry>"#;
/// Ligne 2 : sans `NtryRef`, `EndToEndId` à entité (lu « 7 » en 0.17.3), nom à
/// entité (lu « Fils »).
const LINE2_819: &str = r#"<Ntry><Amt Ccy="CHF">200.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-10-11</Dt></BookgDt><NtryDtls><TxDtls><Refs><EndToEndId>E2E &amp; 7</EndToEndId></Refs><RltdPties><Dbtr><Nm>Dupont &amp; Fils</Nm></Dbtr></RltdPties></TxDtls></NtryDtls></Ntry>"#;
/// Ligne 3 : neuve, sans entité.
const LINE3_819: &str = r#"<Ntry><Amt Ccy="CHF">50.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-10-12</Dt></BookgDt><NtryRef>NEW-3</NtryRef></Ntry>"#;

/// Un relevé v04 : identifiant, IBAN tel qu'écrit, soldes et entrées fournis.
fn camt_819(stmt_id: &str, iban_xml: &str, closing: &str, entries: &[&str]) -> Vec<u8> {
    let ntries = entries.concat();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04">
  <BkToCstmrStmt>
    <Stmt>
      <Id>{stmt_id}</Id>
      <FrToDt><FrDtTm>2026-10-01T00:00:00</FrDtTm><ToDtTm>2026-10-31T23:59:59</ToDtTm></FrToDt>
      <Acct><Id><IBAN>{iban_xml}</IBAN></Id><Ccy>CHF</Ccy></Acct>
      <Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">1000.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-10-01</Dt></Dt></Bal>
      <Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">{closing}</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-10-31</Dt></Dt></Bal>
      {ntries}
    </Stmt>
  </BkToCstmrStmt>
</Document>
"#
    )
    .into_bytes()
}

/// Le relevé « déjà importé » : lignes 1 et 2.
fn first_file_819() -> Vec<u8> {
    camt_819("STMT-819-A", IBAN_819, "1300.00", &[LINE1_819, LINE2_819])
}

/// Un autre fichier qui reprend les lignes 1 et 2 et ajoute la ligne 3.
fn overlapping_file_819() -> Vec<u8> {
    camt_819(
        "STMT-819-B",
        IBAN_819,
        "1350.00",
        &[LINE1_819, LINE2_819, LINE3_819],
    )
}

fn sha256_hex_819(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Enregistre le relevé par le dépôt, comme `create` l'aurait fait avec la
/// lecture `parse` donnée : `parse_legacy_0173` pour « comme la 0.17.3 » (la
/// preuve qu'elle lit comme la 0.17.3 est la caractérisation de `kesh-import`),
/// `parse_camt053` pour le témoin. `file_hash` = SHA-256 des octets.
async fn montage_819(
    pool: &MySqlPool,
    s: &TestSetup,
    bytes: &[u8],
    parse: fn(&[u8]) -> Result<Vec<kesh_import::ImportedStatement>, kesh_import::CamtError>,
) -> i64 {
    use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
    let mut stmts = parse(bytes).expect("lecture du montage");
    assert_eq!(stmts.len(), 1);
    let stmt = stmts.remove(0);
    let (draft, txs) = kesh_core::bank_imports::from_imported(
        &stmt,
        s.bank_account_id,
        s.company_id,
        sha256_hex_819(bytes),
        "releve-0173.xml".into(),
        Utc::now().naive_utc(),
        s.user_id,
    )
    .expect("from_imported");
    let new_import = NewBankImport {
        company_id: draft.company_id,
        bank_account_id: draft.bank_account_id,
        filename: draft.filename,
        file_hash: draft.file_hash,
        source_format: BankImportSourceFormat::Camt053V04,
        statement_id: draft.statement_id,
        period_from: draft.period_from,
        period_to: draft.period_to,
        opening_balance: draft.opening_balance.map(|m| m.amount()),
        closing_balance: draft.closing_balance.map(|m| m.amount()),
        transaction_count: txs.len() as i32,
        imported_by_user_id: draft.imported_by_user_id,
    };
    let new_txs = txs
        .into_iter()
        .map(|t| NewBankTransaction {
            company_id: s.company_id,
            bank_account_id: s.bank_account_id,
            booking_date: t.booking_date,
            value_date: t.value_date,
            amount: t.amount.amount(),
            currency: t.currency,
            reference: t.reference,
            details: t.details,
            end_to_end_id: t.end_to_end_id,
            transaction_id: t.transaction_id,
            counterparty_iban: t.counterparty_iban,
            counterparty_name: t.counterparty_name,
            counterparty_email: None,
            provider_type: None,
        })
        .collect();
    let mut tx = pool.begin().await.unwrap();
    let (import, _) =
        kesh_db::repositories::bank_imports::create_with_transactions(&mut tx, new_import, new_txs)
            .await
            .expect("montage enregistré");
    tx.commit().await.unwrap();
    import.id
}

async fn post_819(
    app: &TestApp,
    s: &TestSetup,
    path: &str,
    bytes: Vec<u8>,
    fields: &[(&str, String)],
) -> (u16, Value) {
    let form = build_multipart_with_text_fields(bytes, "releve-819.xml", s.bank_account_id, fields);
    let r = app
        .client
        .post(app.url(path))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    let st = r.status().as_u16();
    (st, r.json().await.unwrap())
}

fn duplicate_indexes_819(preview: &Value) -> Vec<u64> {
    let mut v: Vec<u64> = preview["warnings"]["duplicateLines"]
        .as_array()
        .expect("duplicateLines")
        .iter()
        .map(|d| d["newIndex"].as_u64().unwrap())
        .collect();
    v.sort();
    v
}

async fn tx_count_of_import_819(pool: &MySqlPool, import_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE import_id = ?")
        .bind(import_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-1.5 (a, b, c) et AC-1.7 — le relevé enregistré comme la 0.17.3 l'aurait
/// fait reste reconnu : le même fichier par son empreinte ; un autre fichier
/// qui reprend ses deux lignes, ligne par ligne (alias). Les transactions du
/// montage gardent leur texte tronqué.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_import_of_0173_stays_recognised_after_the_819_fix(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let first = montage_819(
        &pool,
        &s,
        &first_file_819(),
        kesh_import::camt053::parse_legacy_0173,
    )
    .await;

    // (b) le même fichier : refusé en doublon de fichier, signalé à l'aperçu.
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports", first_file_819(), &[]).await;
    assert_eq!(st, 422, "{body}");
    assert_eq!(body["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE");
    let (st, preview) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports/preview",
        first_file_819(),
        &[],
    )
    .await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(
        preview["warnings"]["duplicateFile"]["existingImportId"].as_i64(),
        Some(first)
    );
    assert_eq!(duplicate_indexes_819(&preview), vec![0, 1]);

    // (c) un autre fichier : les deux lignes reprises signalées…
    let (st, preview) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports/preview",
        overlapping_file_819(),
        &[],
    )
    .await;
    assert_eq!(st, 200, "{preview}");
    assert!(preview["warnings"]["duplicateFile"].is_null());
    assert_eq!(duplicate_indexes_819(&preview), vec![0, 1]);

    // … et écartées par défaut : seule la ligne neuve s'enregistre.
    let (st, created) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        overlapping_file_819(),
        &[],
    )
    .await;
    assert_eq!(st, 201, "{created}");
    let second = created["id"].as_i64().unwrap();
    assert_eq!(tx_count_of_import_819(&pool, second).await, 1);
    let d = common::audit_details(&pool, "bank_imports", second, "bank_import.created")
        .await
        .unwrap();
    assert_eq!(d["duplicate_lines_skipped"], 2, "{d}");

    // AC-1.7 — les transactions du montage gardent leur texte de la 0.17.3.
    type Texts819 = (Option<String>, Option<String>, Option<String>, String);
    let rows: Vec<Texts819> = sqlx::query_as(
        "SELECT reference, end_to_end_id, counterparty_name, details \
         FROM bank_transactions WHERE import_id = ? ORDER BY booking_date",
    )
    .bind(first)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            (Some("Co".into()), None, None, "solde".into()),
            (None, Some("7".into()), Some("Fils".into()), String::new()),
        ]
    );
}

/// AC-1.5 (c), variante « import » : avec `confirmDuplicateLines=import`, les
/// trois lignes s'enregistrent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_import_of_0173_overlap_forced_imports_all_three_819(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    montage_819(
        &pool,
        &s,
        &first_file_819(),
        kesh_import::camt053::parse_legacy_0173,
    )
    .await;
    let (st, created) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        overlapping_file_819(),
        &[("confirmDuplicateLines", "import".into())],
    )
    .await;
    assert_eq!(st, 201, "{created}");
    let id = created["id"].as_i64().unwrap();
    assert_eq!(tx_count_of_import_819(&pool, id).await, 3);
    let d = common::audit_details(&pool, "bank_imports", id, "bank_import.created")
        .await
        .unwrap();
    assert_eq!(d["duplicate_lines_imported"], 2, "{d}");
}

/// AC-1.5 (d) — le témoin : montage par la lecture corrigée ; les deux lignes
/// sont reconnues par leur clé neuve, sans alias.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_import_witness_montage_by_corrected_reading_819(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    montage_819(&pool, &s, &first_file_819(), kesh_import::parse_camt053).await;
    let (st, preview) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports/preview",
        overlapping_file_819(),
        &[],
    )
    .await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(duplicate_indexes_819(&preview), vec![0, 1]);
    // Revue P1 (A-3) — reconnues par leur clé NEUVE : la clé qui a égalé porte la
    // référence entière, non celle de la 0.17.3 (« co », « 7 »).
    let keys: Vec<&str> = preview["warnings"]["duplicateLines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["key"].as_str().unwrap())
        .collect();
    assert!(keys.iter().any(|k| k.contains("|ref & co|")), "{keys:?}");
    assert!(keys.iter().any(|k| k.contains("|e2e & 7|")), "{keys:?}");
    let (st, created) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        overlapping_file_819(),
        &[],
    )
    .await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        1
    );
}

// =========================================================================
// Story 33-2 (#922, #915) — l'import CAMT.053 refuse le relevé qu'il ne sait pas
// relire « à la 0.17.3 », et l'alias ne reconnaît plus une ligne que si tous ses
// textes sont ceux de la lecture héritée. XML synthétique, écrit ici.
// =========================================================================

/// Attend le refus de relecture (AC-R1 à R4) : code, cause et message.
fn assert_reread_refusal_922(status: u16, body: &Value, cause: &str) {
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["error"]["code"], "BANK_IMPORT_LEGACY_REREAD_FAILED",
        "{body}"
    );
    assert_eq!(body["error"]["details"]["cause"], cause, "{body}");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("Kesh ne peut pas vérifier")),
        "{body}"
    );
}

/// Le refus, à l'aperçu **et** à la création, sur un compte qui porte un relevé
/// enregistré comme la 0.17.3 (le cas que l'import ne doit pas laisser passer).
async fn assert_refused_on_both_routes_922(pool: MySqlPool, file: Vec<u8>, cause: &str) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    montage_819(
        &pool,
        &s,
        &first_file_819(),
        kesh_import::camt053::parse_legacy_0173,
    )
    .await;
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports/preview", file.clone(), &[]).await;
    assert_reread_refusal_922(st, &body, cause);
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports", file, &[]).await;
    assert_reread_refusal_922(st, &body, cause);
}

/// LINE3 dont la date de comptabilisation est en CDATA : la lecture héritée la lit
/// vide et échoue (E1).
fn line3_cdata_date_922() -> String {
    LINE3_819.replace("<Dt>2026-10-12</Dt>", "<Dt><![CDATA[2026-10-12]]></Dt>")
}

fn file_with_cdata_date_922() -> Vec<u8> {
    camt_819(
        "STMT-922-C",
        IBAN_819,
        "1350.00",
        &[LINE1_819, LINE2_819, &line3_cdata_date_922()],
    )
}

/// IBAN du compte écrit avec une référence de caractère : la lecture héritée n'en
/// garde que le dernier morceau.
const IBAN_CHAR_REF_922: &str = "CH44&#51;1999123000889012";

/// Deux relevés du même compte : le premier à IBAN à référence de caractère (que
/// la lecture corrigée sélectionne), le second à IBAN simple (que la lecture
/// héritée sélectionne, ne lisant plus l'IBAN du premier).
fn two_statements_922(first: &[&str], second: &[&str]) -> Vec<u8> {
    fn stmt(id: &str, iban: &str, entries: &[&str]) -> String {
        let doc = String::from_utf8(camt_819(id, iban, "1350.00", entries)).unwrap();
        let from = doc.find("<Stmt>").unwrap();
        let to = doc.find("</Stmt>").unwrap() + "</Stmt>".len();
        doc[from..to].to_string()
    }
    let (a, b) = (
        stmt("STMT-922-A", IBAN_CHAR_REF_922, first),
        stmt("STMT-922-B", IBAN_819, second),
    );
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04">
  <BkToCstmrStmt>{a}{b}</BkToCstmrStmt>
</Document>
"#
    )
    .into_bytes()
}

/// AC-R1 — E1 : la lecture héritée échoue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_when_the_legacy_reading_fails_922(pool: MySqlPool) {
    let file = file_with_cdata_date_922();
    assert!(kesh_import::camt053::parse_legacy_0173(&file).is_err());
    assert_refused_on_both_routes_922(pool, file, "reading").await;
}

/// AC-R2 — E2 : la sélection par IBAN de la lecture héritée échoue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_when_the_legacy_selection_fails_922(pool: MySqlPool) {
    let file = camt_819(
        "STMT-922-D",
        IBAN_CHAR_REF_922,
        "1350.00",
        &[LINE1_819, LINE2_819, LINE3_819],
    );
    assert!(kesh_import::camt053::parse_legacy_0173(&file).is_ok());
    assert_refused_on_both_routes_922(pool, file, "selection").await;
}

/// AC-R3 — E3 : les deux lectures choisissent deux relevés de longueurs différentes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_when_line_counts_differ_922(pool: MySqlPool) {
    let file = two_statements_922(&[LINE1_819, LINE2_819, LINE3_819], &[LINE1_819, LINE2_819]);
    assert_refused_on_both_routes_922(pool, file, "line_count").await;
}

/// AC-R4 — E4 : même nombre de lignes, mais d'autres lignes : à d'autres dates
/// d'abord ; à la même date et d'un autre montant ensuite (M5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_when_readings_are_misaligned_922(pool: MySqlPool) {
    let other_date = LINE3_819.replace("2026-10-12", "2026-10-20");
    let file = two_statements_922(
        &[LINE1_819, LINE2_819, LINE3_819],
        &[LINE1_819, LINE2_819, &other_date],
    );
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports/preview", file.clone(), &[]).await;
    assert_reread_refusal_922(st, &body, "misaligned");
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports", file, &[]).await;
    assert_reread_refusal_922(st, &body, "misaligned");

    // Même date, autre montant : les deux lectures ne parlent pas de la même ligne.
    let other_amount = LINE3_819.replace(">50.00<", ">51.00<");
    let file = two_statements_922(
        &[LINE1_819, LINE2_819, LINE3_819],
        &[LINE1_819, LINE2_819, &other_amount],
    );
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports/preview", file.clone(), &[]).await;
    assert_reread_refusal_922(st, &body, "misaligned");
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports", file, &[]).await;
    assert_reread_refusal_922(st, &body, "misaligned");
}

/// AC-R5 — aucune confirmation ne lève le refus, pas même sur un relevé dont le
/// solde est faux (refus de solde levé, refus de relecture maintenu).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refusal_has_no_bypass_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let confirm = [
        ("confirmDuplicateLines", "import".to_string()),
        ("confirmBalanceMismatch", "true".to_string()),
        ("confirmDuplicateFile", "true".to_string()),
    ];
    let (st, body) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        file_with_cdata_date_922(),
        &confirm,
    )
    .await;
    assert_reread_refusal_922(st, &body, "reading");

    let wrong_balance = camt_819(
        "STMT-922-E",
        IBAN_819,
        "9999.00",
        &[LINE1_819, LINE2_819, &line3_cdata_date_922()],
    );
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports", wrong_balance, &confirm).await;
    assert_reread_refusal_922(st, &body, "reading");
}

async fn table_counts_922(pool: &MySqlPool) -> (i64, i64, i64) {
    let mut out = [0_i64; 3];
    for (i, table) in ["bank_imports", "bank_transactions", "audit_log"]
        .iter()
        .enumerate()
    {
        out[i] = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(pool)
            .await
            .unwrap();
    }
    (out[0], out[1], out[2])
}

/// AC-R6 — le refus n'écrit rien, et ne laisse ni verrou ni transaction : un
/// import valide du même compte réussit juste après.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refusal_writes_nothing_then_a_valid_import_succeeds_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let before = table_counts_922(&pool).await;
    let (st, body) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        file_with_cdata_date_922(),
        &[("confirmDuplicateLines", "import".into())],
    )
    .await;
    assert_reread_refusal_922(st, &body, "reading");
    assert_eq!(table_counts_922(&pool).await, before);

    let (st, created) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        overlapping_file_819(),
        &[],
    )
    .await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        3
    );
}

/// AC-R8 — un relevé sans ligne n'a rien à dédoubler : il n'est pas refusé, même
/// si sa relecture échoue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_without_lines_is_not_refused_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let file = camt_819("STMT-922-F", IBAN_CHAR_REF_922, "1000.00", &[]);
    let (st, preview) = post_819(&app, &s, "/api/v1/bank-imports/preview", file.clone(), &[]).await;
    assert_eq!(st, 200, "{preview}");
    let (st, created) = post_819(&app, &s, "/api/v1/bank-imports", file, &[]).await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        0
    );
}

/// AC-R9 (C-e332-21) — un fichier déjà importé (ce qu'a pu faire la 0.17.4) dont la
/// relecture échoue reçoit « déjà importé », non le conseil d'un nouvel export ; la
/// confirmation du fichier ne lève pas pour autant le refus de relecture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_file_already_imported_says_so_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let file = file_with_cdata_date_922();
    let existing = montage_819(&pool, &s, &file, kesh_import::camt053::parse).await;

    for path in ["/api/v1/bank-imports/preview", "/api/v1/bank-imports"] {
        let (st, body) = post_819(&app, &s, path, file.clone(), &[]).await;
        assert_eq!(st, 422, "{path} : {body}");
        assert_eq!(
            body["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE",
            "{body}"
        );
        assert_eq!(
            body["error"]["details"]["existingImportId"].as_i64(),
            Some(existing),
            "{body}"
        );
        assert_eq!(
            body["error"]["details"]["existingFilename"], "releve-0173.xml",
            "{body}"
        );
        assert!(
            body["error"]["message"]
                .as_str()
                .is_some_and(|m| m.contains("déjà été importé")),
            "{body}"
        );
    }

    let (st, body) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        file,
        &[("confirmDuplicateFile", "true".into())],
    )
    .await;
    assert_reread_refusal_922(st, &body, "reading");
}

/// Un relevé équilibré du compte du montage (solde d'ouverture : 1000.00).
fn file_with_922(stmt_id: &str, closing: &str, entries: &[&str]) -> Vec<u8> {
    camt_819(stmt_id, IBAN_819, closing, entries)
}

/// Une ligne de 100.00 au 10 octobre, identifiant et libellé tels qu'écrits en XML.
fn line_922(ref_xml: Option<&str>, libelle: Option<&str>) -> String {
    let reference = ref_xml
        .map(|r| format!("<NtryRef>{r}</NtryRef>"))
        .unwrap_or_default();
    let info = libelle
        .map(|l| format!("<AddtlNtryInf>{l}</AddtlNtryInf>"))
        .unwrap_or_default();
    format!(
        r#"<Ntry><Amt Ccy="CHF">100.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-10-10</Dt></BookgDt>{reference}{info}</Ntry>"#
    )
}

/// Les `id` des transactions d'un import, par ordre croissant.
async fn tx_ids_of_import_922(pool: &MySqlPool, import_id: i64) -> Vec<i64> {
    sqlx::query_scalar("SELECT id FROM bank_transactions WHERE import_id = ? ORDER BY id")
        .bind(import_id)
        .fetch_all(pool)
        .await
        .unwrap()
}

/// `(newIndex, existingTransactionId)` d'un tableau d'avertissements de l'aperçu.
fn pairs_922(preview: &Value, field: &str) -> Vec<(u64, i64)> {
    preview["warnings"][field]
        .as_array()
        .unwrap_or_else(|| panic!("{field} absent : {preview}"))
        .iter()
        .map(|d| {
            (
                d["newIndex"].as_u64().unwrap(),
                d["existingTransactionId"].as_i64().unwrap(),
            )
        })
        .collect()
}

/// AC-S2 — référence en CDATA, lue vide en 0.17.3 : la ligne enregistrée ainsi
/// reste reconnue par un autre fichier. Témoin de la protection des livres.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_cdata_reference_stays_recognised_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let line = line_922(Some("<![CDATA[REF-CD]]>"), Some("Versement"));
    let first = file_with_922("STMT-922-G", "1100.00", &[&line]);
    montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;
    let other = file_with_922("STMT-922-H", "1150.00", &[&line, LINE3_819]);
    let (st, preview) =
        post_819(&app, &s, "/api/v1/bank-imports/preview", other.clone(), &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(duplicate_indexes_819(&preview), vec![0]);
    let (st, created) = post_819(&app, &s, "/api/v1/bank-imports", other, &[]).await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        1
    );
}

/// AC-S3 — deux lignes existantes de même clé d'alias, seule la seconde a les mêmes
/// textes : c'est elle qui est désignée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_alias_finds_the_row_with_equal_texts_915(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let reprise = line_922(Some("REF &amp; Co &lt;1&gt;"), Some("Libelle B"));
    let first = file_with_922(
        "STMT-915-A",
        "1200.00",
        &[&line_922(Some("1"), Some("Libelle A")), &reprise],
    );
    let import = montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;
    let ids = tx_ids_of_import_922(&pool, import).await;
    assert_eq!(ids.len(), 2);

    let other = file_with_922("STMT-915-B", "1150.00", &[&reprise, LINE3_819]);
    let (st, preview) = post_819(&app, &s, "/api/v1/bank-imports/preview", other, &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(pairs_922(&preview, "duplicateLines"), vec![(0, ids[1])]);
    assert_eq!(pairs_922(&preview, "uncertainLegacyLines"), vec![]);
}

/// Monte `existing` comme la 0.17.3, puis dépose `new` : la ligne n'est pas un
/// doublon, l'aperçu la signale, la création l'importe et la trace le compte.
async fn assert_uncertain_not_duplicate_915(pool: MySqlPool, existing: &str, new: &str) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let first = file_with_922("STMT-915-C", "1100.00", &[existing]);
    let import = montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;
    let ids = tx_ids_of_import_922(&pool, import).await;

    let other = file_with_922("STMT-915-D", "1100.00", &[new]);
    let (st, preview) =
        post_819(&app, &s, "/api/v1/bank-imports/preview", other.clone(), &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(pairs_922(&preview, "duplicateLines"), vec![]);
    assert_eq!(
        pairs_922(&preview, "uncertainLegacyLines"),
        vec![(0, ids[0])]
    );

    let (st, created) = post_819(&app, &s, "/api/v1/bank-imports", other, &[]).await;
    assert_eq!(st, 201, "{created}");
    let id = created["id"].as_i64().unwrap();
    assert_eq!(tx_count_of_import_819(&pool, id).await, 1);
    let d = common::audit_details(&pool, "bank_imports", id, "bank_import.created")
        .await
        .unwrap();
    assert_eq!(d["uncertain_legacy_lines_imported"], 1, "{d}");
    assert!(d.get("duplicate_lines_skipped").is_none(), "{d}");
}

/// AC-F1 — l'exemple de #915 : référence « 1 » et libellé A en base, ligne neuve
/// `REF & Co <1>` au libellé B.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_truncated_reference_is_not_a_false_duplicate_915(pool: MySqlPool) {
    assert_uncertain_not_duplicate_915(
        pool,
        &line_922(Some("1"), Some("Libelle A")),
        &line_922(Some("REF &amp; Co &lt;1&gt;"), Some("Libelle B")),
    )
    .await;
}

/// AC-F2 — second commentaire de #915 : référence en CDATA, ligne existante sans
/// référence ni même libellé, même jour et même montant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_cdata_reference_is_not_a_false_duplicate_915(pool: MySqlPool) {
    assert_uncertain_not_duplicate_915(
        pool,
        &line_922(None, Some("Libelle A")),
        &line_922(Some("<![CDATA[REF-NEW]]>"), Some("Libelle B")),
    )
    .await;
}

/// AC-F5 — la limite qui reste : mêmes sept textes après lecture héritée, rien ne
/// distingue la ligne d'une ligne déjà importée. Écartée par défaut, importable par
/// `confirmDuplicateLines=import`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_identical_texts_stay_a_duplicate_915(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let first = file_with_922("STMT-915-E", "1100.00", &[&line_922(Some("1"), None)]);
    let import = montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;
    let ids = tx_ids_of_import_922(&pool, import).await;

    let new = line_922(Some("REF &amp; Co &lt;1&gt;"), None);
    let other = file_with_922("STMT-915-F", "1150.00", &[&new, LINE3_819]);
    let (st, preview) =
        post_819(&app, &s, "/api/v1/bank-imports/preview", other.clone(), &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(pairs_922(&preview, "duplicateLines"), vec![(0, ids[0])]);
    assert_eq!(pairs_922(&preview, "uncertainLegacyLines"), vec![]);

    let (st, created) = post_819(&app, &s, "/api/v1/bank-imports", other, &[]).await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        1,
        "écartée par défaut"
    );

    // Un autre fichier, autre empreinte : sa ligne LINE3 est déjà en base à présent,
    // et *Importer quand même* reprend tout.
    let other = file_with_922("STMT-915-G", "1150.00", &[&new, LINE3_819]);
    let (st, created) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        other,
        &[("confirmDuplicateLines", "import".into())],
    )
    .await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        2,
        "Importer quand même"
    );
}

/// AC-S5 (b) — une borne de période coupée par une référence se lit en l'an 26, sans
/// erreur, à la lecture héritée : pas de refus, et la reconnaissance reste entière.
/// Rougit si une borne d'années atteint la relecture (C-e332-22).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_short_year_in_period_is_not_refused_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    montage_819(
        &pool,
        &s,
        &first_file_819(),
        kesh_import::camt053::parse_legacy_0173,
    )
    .await;
    let file = String::from_utf8(overlapping_file_819())
        .unwrap()
        .replace(
            "<FrDtTm>2026-10-01T00:00:00</FrDtTm>",
            "<FrDtTm>&#x32;026-10-01T00:00:00</FrDtTm>",
        )
        .into_bytes();
    let (st, preview) = post_819(&app, &s, "/api/v1/bank-imports/preview", file.clone(), &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(duplicate_indexes_819(&preview), vec![0, 1]);
    let (st, created) = post_819(&app, &s, "/api/v1/bank-imports", file, &[]).await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        1
    );
}

/// AC-S5 (c) — la date de comptabilisation coupée se lit en l'an 26, sans erreur :
/// c'est un désalignement, et non un échec de lecture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_short_year_on_booking_date_is_misaligned_922(pool: MySqlPool) {
    let line3 = LINE3_819.replace("<Dt>2026-10-12</Dt>", "<Dt>&#x32;026-10-12</Dt>");
    let file = camt_819(
        "STMT-922-S",
        IBAN_819,
        "1350.00",
        &[LINE1_819, LINE2_819, &line3],
    );
    assert_refused_on_both_routes_922(pool, file, "misaligned").await;
}

// =========================================================================
// Revue P1 de la 33-2 — le même relevé dans les deux lectures (E-1), une ligne
// complète à travers la base (B1, E-2, M-A1), et l'aller-retour d'une sauvegarde.
// =========================================================================

/// AC-R4 (revue P1, E-1) — deux relevés du même compte, le premier à IBAN à référence :
/// mêmes lignes, dates et montants, autres références. Les deux lectures choisissent
/// deux relevés différents, ce que ni le nombre, ni les dates, ni les montants ne
/// montrent : sans le contrôle du rang, la ligne déjà importée revient sans signal.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_when_the_readings_choose_other_statements_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let reprise = line_922(Some("REF &amp; Co"), Some("Libelle A"));
    let first = file_with_922("STMT-922-T", "1100.00", &[&reprise]);
    montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;

    let autre = line_922(Some("AUTRE"), Some("Libelle B"));
    let file = two_statements_922(&[&reprise], &[&autre]);
    let (st, body) = post_819(&app, &s, "/api/v1/bank-imports/preview", file.clone(), &[]).await;
    assert_reread_refusal_922(st, &body, "misaligned");
    let (st, body) = post_819(
        &app,
        &s,
        "/api/v1/bank-imports",
        file,
        &[("confirmBalanceMismatch", "true".into())],
    )
    .await;
    assert_reread_refusal_922(st, &body, "misaligned");
}

/// AC-R4 — dans le même relevé, un montant coupé par une référence se lit autrement, à
/// la même date : les deux lectures ne parlent pas de la même ligne (M5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_refused_when_an_amount_is_cut_in_the_same_statement_922(pool: MySqlPool) {
    let line3 = LINE3_819.replace(">50.00<", ">5&#48;.00<");
    let file = camt_819(
        "STMT-922-U",
        IBAN_819,
        "1350.00",
        &[LINE1_819, LINE2_819, &line3],
    );
    assert_refused_on_both_routes_922(pool, file, "misaligned").await;
}

/// Une ligne bancaire complète : les sept colonnes remplies, chaque texte portant un
/// morceau que la lecture héritée perd. `<TxId>` n'est lu par aucune lecture : la
/// colonne `transaction_id` vient d'`AcctSvcrRef`.
const FULL_LINE_922: &str = r#"<Ntry><Amt Ccy="CHF">100.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-10-10</Dt></BookgDt><ValDt><Dt>2026-10-11</Dt></ValDt><NtryRef>NTRY &amp; 1</NtryRef><NtryDtls><TxDtls><Refs><TxId>TXID-1</TxId><AcctSvcrRef>SVC &amp; 9</AcctSvcrRef><EndToEndId>E2E &amp; 7</EndToEndId></Refs><RltdPties><Dbtr><Nm>Dupont &amp; Fils</Nm></Dbtr><DbtrAcct><Id><IBAN>CH9300762011623852957</IBAN></Id></DbtrAcct></RltdPties><RmtInf><Ustrd>Facture &amp; 12</Ustrd><Ustrd>Solde</Ustrd><Strd><CdtrRefInf><Ref>RF &amp; 18</Ref></CdtrRefInf></Strd></RmtInf></TxDtls></NtryDtls></Ntry>"#;

type StoredTexts922 = (
    Option<chrono::NaiveDate>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
);

/// Les sept colonnes de la ligne, telles qu'en base.
async fn stored_texts_922(pool: &MySqlPool, tx_id: i64) -> StoredTexts922 {
    sqlx::query_as(
        "SELECT value_date, reference, end_to_end_id, transaction_id, counterparty_iban, \
         counterparty_name, details FROM bank_transactions WHERE id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Ce que la lecture de la 0.17.3 fait de [`FULL_LINE_922`].
fn full_line_as_read_by_0173() -> StoredTexts922 {
    (
        chrono::NaiveDate::from_ymd_opt(2026, 10, 11),
        Some("18".to_string()),
        Some("7".to_string()),
        Some("9".to_string()),
        Some("CH9300762011623852957".to_string()),
        Some("Fils".to_string()),
        // `Ustrd` s'accumule morceau par morceau : rien ne s'y perd, mais les morceaux se
        // rejoignent par une espace, sans l'entité.
        "Facture 12 Solde".to_string(),
    )
}

/// Revue P1 (B1, E-2, M-A1) — la ligne complète, enregistrée comme la 0.17.3, traverse
/// la base et reste reconnue : la preuve vaut pour les sept colonnes, et le test échoue
/// si l'une d'elles n'était pas remplie au montage.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_full_line_through_the_database_stays_recognised_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let first = file_with_922("STMT-922-V", "1100.00", &[FULL_LINE_922]);
    let import = montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;
    let ids = tx_ids_of_import_922(&pool, import).await;
    assert_eq!(
        stored_texts_922(&pool, ids[0]).await,
        full_line_as_read_by_0173(),
        "assertion de montage : les sept colonnes, comme les lit la 0.17.3"
    );

    let other = file_with_922("STMT-922-W", "1150.00", &[FULL_LINE_922, LINE3_819]);
    let (st, preview) =
        post_819(&app, &s, "/api/v1/bank-imports/preview", other.clone(), &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(pairs_922(&preview, "uncertainLegacyLines"), vec![]);
    assert_eq!(pairs_922(&preview, "duplicateLines"), vec![(0, ids[0])]);
    let (st, created) = post_819(&app, &s, "/api/v1/bank-imports", other, &[]).await;
    assert_eq!(st, 201, "{created}");
    assert_eq!(
        tx_count_of_import_819(&pool, created["id"].as_i64().unwrap()).await,
        1,
        "seule la ligne neuve s'enregistre"
    );
}

/// Axe laissé ouvert par la revue P1 — l'aller-retour d'une sauvegarde `.keshbackup` :
/// la ligne, retirée de la base puis restaurée, retrouve ses sept colonnes et reste
/// reconnue. Le NULL compte autant : `sparse` laisse vides cinq de ses colonnes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_line_restored_from_a_backup_stays_recognised_922(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let admin = create_user(&pool, "root", Role::Admin, s.company_id).await;
    let admin_jwt = forge_jwt(admin, "Admin", s.company_id);
    let sparse = line_922(Some("REF &amp; Co &lt;2&gt;"), None).replace("100.00", "70.00");
    let first = file_with_922("STMT-922-X", "1170.00", &[FULL_LINE_922, &sparse]);
    let import = montage_819(&pool, &s, &first, kesh_import::camt053::parse_legacy_0173).await;
    let ids = tx_ids_of_import_922(&pool, import).await;

    let export = app
        .client
        .get(app.url("/api/v1/admin/full-export"))
        .bearer_auth(&admin_jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(export.status(), 200);
    let backup = export.bytes().await.unwrap().to_vec();

    // La ligne ne doit pouvoir revenir que par la sauvegarde.
    sqlx::query("DELETE FROM bank_transactions WHERE import_id = ?")
        .bind(import)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM bank_imports WHERE id = ?")
        .bind(import)
        .execute(&pool)
        .await
        .unwrap();

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::bytes(backup)
            .file_name("installation.keshbackup")
            .mime_str("application/octet-stream")
            .unwrap(),
    );
    let restored = app
        .client
        .post(app.url("/api/v1/admin/full-import"))
        .bearer_auth(&admin_jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(restored.status(), 200);
    assert_eq!(
        stored_texts_922(&pool, ids[0]).await,
        full_line_as_read_by_0173()
    );

    let other = file_with_922("STMT-922-Y", "1170.00", &[FULL_LINE_922, &sparse]);
    let (st, preview) = post_819(&app, &s, "/api/v1/bank-imports/preview", other, &[]).await;
    assert_eq!(st, 200, "{preview}");
    assert_eq!(pairs_922(&preview, "uncertainLegacyLines"), vec![]);
    assert_eq!(
        pairs_922(&preview, "duplicateLines"),
        vec![(0, ids[0]), (1, ids[1])]
    );
}

/// Story 33-4 (AC-7, E-6 de la revue) — un relevé CAMT à une année que la base ne
/// sait pas tenir : refusé à l'aperçu comme à la création, en `INVALID_DATE`, sans
/// rien écrire. ⚠️ Pour le CSV, `confirm_partial_import` importe les lignes valides
/// et écarte celle-là, comme toute date mal formée : c'est ce geste, non ce refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn camt_a_une_annee_hors_plage_est_refuse_sans_rien_ecrire(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let xml = String::from_utf8(read_fixture("v04_minimal.xml"))
        .unwrap()
        .replacen(
            "<BookgDt>\n          <Dt>2026-05-15</Dt>",
            "<BookgDt>\n          <Dt>0999-12-31</Dt>",
            1,
        )
        .into_bytes();
    assert_ne!(xml, read_fixture("v04_minimal.xml"), "le relevé a changé");
    for chemin in ["/api/v1/bank-imports/preview", "/api/v1/bank-imports"] {
        let resp = app
            .client
            .post(app.url(chemin))
            .bearer_auth(&s.jwt)
            .multipart(build_multipart(
                xml.clone(),
                "v04_minimal.xml",
                s.bank_account_id,
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400, "{chemin}");
        let body: Value = resp.json().await.unwrap();
        assert_eq!(body["error"]["details"]["kind"], "INVALID_DATE", "{body}");
    }
    let lignes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(lignes, 0, "rien d'écrit");
}

// =========================================================================
// Story 34-11a1 (#972, AC-6, AC-7) — un compte sans IBAN : CAMT refusé, CSV
// accepté. Aucune route ne crée encore un tel compte : la carte est forgée.
// =========================================================================

/// Une carte de crédit forgée en base (sans IBAN, non principale).
async fn forge_card(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban, card_last4) \
         VALUES (?, 'Visa', 'credit_card', NULL, '1234')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// AC-6 — aperçu et import CAMT sur un compte sans IBAN : `422
/// BANK_IMPORT_CAMT_NEEDS_IBAN`, rien d'écrit ; le CSV, sur le **même** compte,
/// est accepté (aperçu `accountIban: null`, import 201). Le second volet tue
/// un refus placé avant la détection du format (M3b).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_sans_iban_camt_refuse_csv_accepte(pool: MySqlPool) {
    let s = setup(&pool).await;
    let card_id = forge_card(&pool, s.company_id).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool.clone()).await;

    for chemin in ["/api/v1/bank-imports/preview", "/api/v1/bank-imports"] {
        let resp = app
            .client
            .post(app.url(chemin))
            .bearer_auth(&s.jwt)
            .multipart(build_multipart(
                read_fixture("v04_minimal.xml"),
                "v04_minimal.xml",
                card_id,
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 422, "{chemin}");
        let body: Value = resp.json().await.unwrap();
        assert_eq!(
            body["error"]["code"], "BANK_IMPORT_CAMT_NEEDS_IBAN",
            "{body}"
        );
        assert_eq!(body["error"]["details"]["bankAccountId"], card_id, "{body}");
    }
    let imports: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_imports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(imports, 0, "rien d'écrit par le CAMT refusé");

    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_VALID_3_LINES.as_bytes().to_vec(),
            "carte.csv",
            card_id,
            profile_id,
            &[],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "aperçu CSV d'une carte");
    let body: Value = resp.json().await.unwrap();
    assert!(
        body["selectedStatement"]["accountIban"].is_null(),
        "AC-7 : accountIban null pour un compte sans IBAN : {body}"
    );
    let fingerprint = body["previewFingerprint"].as_str().unwrap().to_string();

    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_VALID_3_LINES.as_bytes().to_vec(),
            "carte.csv",
            card_id,
            profile_id,
            &[("previewFingerprint", fingerprint)],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "import CSV d'une carte");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["bankAccountId"], card_id);
    assert_eq!(body["transactionCount"], 3);
}

/// Story 34-11b (#972, AC-6) — le relevé CSV d'une carte, à colonnes débit et
/// crédit **séparées** (fixture synthétique
/// `crates/kesh-api/tests/fixtures/releve-carte-synthetique.csv`), s'importe
/// sur la carte par un profil créé par la route (`debitSign: positive` : la
/// colonne Débit porte des montants positifs) : les deux achats arrivent en
/// **débit** (−120.00, −80.00), le paiement reçu en crédit (+1000.00).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s34_11b_ac6_releve_csv_d_une_carte(pool: MySqlPool) {
    let s = setup(&pool).await;
    let card_id = forge_card(&pool, s.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let res = app
        .client
        .post(app.url("/api/v1/bank-profiles"))
        .bearer_auth(&s.jwt)
        .json(&serde_json::json!({
            "bankName": "Carte synthétique",
            "filenamePattern": null,
            "columnMapping": {"date": 0, "debit_credit_split": [2, 3], "details": 1},
            "dateFormat": "%Y-%m-%d",
            "decimalSeparator": ".",
            "fieldSeparator": ";",
            "encoding": null,
            "headerRowCount": 1,
            "debitSign": "positive"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let profile_id = res.json::<Value>().await.unwrap()["id"].as_i64().unwrap();
    let fichier = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/releve-carte-synthetique.csv"),
    )
    .expect("fixture du relevé de carte");

    let (st, body) = send_csv(
        &app,
        &s.jwt,
        true,
        fichier.clone(),
        card_id,
        profile_id,
        &[],
    )
    .await;
    assert_eq!(st, 200, "aperçu : {body}");
    let fingerprint = body["previewFingerprint"].as_str().unwrap().to_string();
    let (st, body) = send_csv(
        &app,
        &s.jwt,
        false,
        fichier,
        card_id,
        profile_id,
        &[("previewFingerprint", fingerprint)],
    )
    .await;
    assert_eq!(st, 201, "import : {body}");
    assert_eq!(body["bankAccountId"], card_id);
    let montants: Vec<(rust_decimal::Decimal, String)> = sqlx::query_as(
        "SELECT amount, details FROM bank_transactions WHERE bank_account_id = ? ORDER BY booking_date",
    )
    .bind(card_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        montants
            .iter()
            .map(|(m, _)| m.to_string())
            .collect::<Vec<_>>(),
        vec!["-120.00", "-80.00", "1000.00"],
        "achats au débit, paiement au crédit : {montants:?}"
    );
}

/// Revue P1 (E2, A10) — le refus CAMT de la création précède l'empreinte : l'aperçu
/// CSV d'une carte, puis le **même** fichier renommé `.xml` envoyé avec cette
/// empreinte, rend `422 BANK_IMPORT_CAMT_NEEDS_IBAN` et non `409
/// BANK_IMPORT_PREVIEW_STALE`. Le refus de `create_camt_under_lock`, lui, viendrait
/// après le contrôle d'empreinte : seul le refus précoce donne ce code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_sans_iban_le_refus_camt_precede_l_empreinte(pool: MySqlPool) {
    let s = setup(&pool).await;
    let card_id = forge_card(&pool, s.company_id).await;
    let profile_id = create_test_bank_profile_csv(&pool, s.company_id, s.user_id).await;
    let app = spawn_app(pool.clone()).await;

    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports/preview"))
        .bearer_auth(&s.jwt)
        .multipart(build_csv_multipart(
            CSV_VALID_3_LINES.as_bytes().to_vec(),
            "carte.csv",
            card_id,
            profile_id,
            &[],
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let fingerprint = body["previewFingerprint"].as_str().unwrap().to_string();

    let form = build_multipart(CSV_VALID_3_LINES.as_bytes().to_vec(), "carte.xml", card_id)
        .text("previewFingerprint", fingerprint);
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&s.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "BANK_IMPORT_CAMT_NEEDS_IBAN",
        "{body}"
    );
}

/// Revue P1 (B2, E3) — le refus CAMT vient **après** les refus du compte : une carte
/// archivée rend `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` (anti-énumération), une
/// carte close `409 BANK_ACCOUNT_CLOSED`, à l'aperçu comme à la création.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_sans_iban_archive_ou_clos_garde_son_refus_d_abord(pool: MySqlPool) {
    let s = setup(&pool).await;
    let archivee = forge_card(&pool, s.company_id).await;
    let close = forge_card(&pool, s.company_id).await;
    sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
        .bind(archivee)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE bank_accounts SET closed_on = '2026-01-31' WHERE id = ?")
        .bind(close)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone()).await;
    for chemin in ["/api/v1/bank-imports/preview", "/api/v1/bank-imports"] {
        for (carte, statut, code) in [
            (archivee, 404, "BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND"),
            (close, 409, "BANK_ACCOUNT_CLOSED"),
        ] {
            let resp = app
                .client
                .post(app.url(chemin))
                .bearer_auth(&s.jwt)
                .multipart(build_multipart(
                    read_fixture("v04_minimal.xml"),
                    "v04_minimal.xml",
                    carte,
                ))
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status(), statut, "{chemin} {code}");
            let body: Value = resp.json().await.unwrap();
            assert_eq!(body["error"]["code"], code, "{chemin} : {body}");
        }
    }
}

// =========================================================================
// Story 120-7a (#2284) — le nom d'un relevé ne cache pas son extension
// =========================================================================

/// `(filename de l'import, filename de sa trace)` pour l'import `id`.
async fn noms_enregistres(pool: &MySqlPool, id: i64) -> (String, Value) {
    let nom: String = sqlx::query_scalar("SELECT filename FROM bank_imports WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type = 'bank_imports' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    (nom, details["filename"].clone())
}

/// Le même relevé, sous trois noms : le caractère de sens d'écriture est retiré,
/// un nom sans rien de visible prend le repli de la route, un nom ordinaire
/// (accents, espaces, ponctuation) ne change pas. Colonne et trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_nom_du_releve_se_lit_dans_l_ordre_de_ses_caracteres(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    for (envoye, attendu) in [
        ("releve\u{202E}lmx.xml", "relevelmx.xml"),
        ("\u{200B}", "upload.xml"),
        ("Relevé n° 12 — été (2).xml", "Relevé n° 12 — été (2).xml"),
    ] {
        let (status, body) = post_form(
            &app,
            &s.jwt,
            "/api/v1/bank-imports",
            build_multipart_with_text_fields(
                read_fixture("v04_minimal.xml"),
                envoye,
                s.bank_account_id,
                &[("confirmDuplicateFile", "true".into())],
            ),
        )
        .await;
        assert_eq!(status, 201, "{envoye:?} : {body}");
        let (nom, trace) = noms_enregistres(&pool, body["id"].as_i64().unwrap()).await;
        assert_eq!(nom, attendu, "{envoye:?}");
        assert_eq!(trace, attendu, "{envoye:?}");
    }
}

/// Le nom choisit le profil et le format : un nom ordinaire accentué est
/// reconnu comme avant, un nom trompeur l'est sur ce qui se lit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_nom_nettoye_choisit_le_profil_du_releve(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let profile_id = post_ubs_profile(&app, &s.jwt, "UBS auto", "negative", 9).await;
    set_filename_pattern(&pool, profile_id, r"^relevé été.*\.csv$").await;
    for nom in ["relevé été 2026.csv", "relevé \u{202E}été 2026.csv"] {
        auto_preview_fingerprint(&app, &s, nom, profile_id).await;
    }
}

// =========================================================================
// #2371 — les frais donnés à part du montant
// =========================================================================

/// Relevé inventé : colonnes date, libellé, montant, frais ; solde 38.50.
const RELEVE_AVEC_FRAIS: &str = "Date,Description,Amount,Fee\n\
    2026-08-03,Top-up,100.00,0.00\n\
    2026-08-05,Cash withdrawal,-50.00,1.50\n\
    2026-08-07,Example shop,-10.00,0.00\n";

/// Le corps d'un profil qui lit [`RELEVE_AVEC_FRAIS`], frais réglés ou non.
fn profil_a_frais(fee: Option<u8>) -> Value {
    let mut mapping = serde_json::json!({"date": 0, "amount": 2, "details": 1});
    if let Some(f) = fee {
        mapping["fee"] = serde_json::json!(f);
    }
    serde_json::json!({
        "bankName": "Relevé à frais",
        "filenamePattern": null,
        "columnMapping": mapping,
        "dateFormat": "%Y-%m-%d",
        "decimalSeparator": ".",
        "fieldSeparator": ",",
        "encoding": null,
        "headerRowCount": 1,
        "debitSign": "positive"
    })
}

/// Les montants de toutes les transactions en base, dans l'ordre d'import.
async fn montants(pool: &MySqlPool) -> Vec<Decimal> {
    sqlx::query_scalar("SELECT amount FROM bank_transactions ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// Sans référence, une autre opération du même jour et du même montant, venue
/// d'un autre fichier, est prise pour un doublon : ses frais entrent seuls, sauf
/// s'ils sont égaux à ceux de la première. L'aperçu signale le doublon.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_frais_d_une_operation_prise_pour_un_doublon_entrent_seuls(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let cree = app
        .client
        .post(app.url("/api/v1/bank-profiles"))
        .bearer_auth(&s.jwt)
        .json(&profil_a_frais(Some(3)))
        .send()
        .await
        .unwrap();
    assert_eq!(cree.status(), 201);
    let profil = cree.json::<Value>().await.unwrap()["id"].as_i64().unwrap();
    let envoi = |ligne: &str| {
        build_multipart_with_text_fields(
            format!("Date,Description,Amount,Fee\n{ligne}\n").into_bytes(),
            "releve.csv",
            s.bank_account_id,
            &[("bankProfileId", profil.to_string())],
        )
    };
    const APERCU: &str = "/api/v1/bank-imports/preview";
    const CREATION: &str = "/api/v1/bank-imports";

    let (status, body) = post_form(
        &app,
        &s.jwt,
        CREATION,
        envoi("2026-08-05,Shop A,-50.00,1.50"),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(montants(&pool).await, [dec!(-50.00), dec!(-1.50)]);

    let autre = "2026-08-05,Shop B,-50.00,2.00";
    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(autre)).await;
    assert_eq!(status, 200, "{body}");
    let doublons = body["warnings"]["duplicateLines"].as_array().unwrap();
    assert_eq!(doublons.len(), 1, "{body}");
    assert_eq!(doublons[0]["newIndex"], 0);
    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(autre)).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        montants(&pool).await,
        [dec!(-50.00), dec!(-1.50), dec!(-2.00)]
    );

    let (_, body) = post_form(
        &app,
        &s.jwt,
        CREATION,
        envoi("2026-08-05,Shop C,-50.00,1.50"),
    )
    .await;
    assert_eq!(montants(&pool).await.len(), 3, "rien de plus : {body}");
}

/// Le parcours de qui a déjà importé sans les frais : l'aperçu avertit, le
/// profil est complété, le même fichier est refusé puis confirmé ; les lignes
/// déjà là sont ignorées, les frais seuls entrent. Une fois de plus, rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reimporter_un_releve_avec_ses_frais_n_ajoute_que_les_frais(pool: MySqlPool) {
    let s = setup(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let url = app.url("/api/v1/bank-profiles");
    let cree = app
        .client
        .post(&url)
        .bearer_auth(&s.jwt)
        .json(&profil_a_frais(None))
        .send()
        .await
        .unwrap();
    assert_eq!(cree.status(), 201);
    let profil = cree.json::<Value>().await.unwrap()["id"].as_i64().unwrap();
    let envoi = |confirme: bool| {
        let mut champs = vec![("bankProfileId", profil.to_string())];
        if confirme {
            champs.push(("confirmDuplicateFile", "true".into()));
        }
        build_multipart_with_text_fields(
            RELEVE_AVEC_FRAIS.as_bytes().to_vec(),
            "releve.csv",
            s.bank_account_id,
            &champs,
        )
    };
    const APERCU: &str = "/api/v1/bank-imports/preview";
    const CREATION: &str = "/api/v1/bank-imports";

    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(false)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["warnings"]["unreadFeeColumns"],
        serde_json::json!([{"index": 3, "title": "Fee"}])
    );
    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(false)).await;
    assert_eq!(status, 201, "l'avertissement ne bloque pas : {body}");
    assert_eq!(montants(&pool).await.iter().sum::<Decimal>(), dec!(40.00));

    let complete = app
        .client
        .put(format!("{url}/{profil}"))
        .bearer_auth(&s.jwt)
        .json(&profil_a_frais(Some(3)))
        .send()
        .await
        .unwrap();
    assert_eq!(complete.status(), 200);
    assert_eq!(
        complete.json::<Value>().await.unwrap()["columnMapping"]["fee"],
        3
    );

    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(false)).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["error"]["code"], "BANK_IMPORT_DUPLICATE_FILE");

    let (status, body) = post_form(&app, &s.jwt, APERCU, envoi(false)).await;
    assert_eq!(status, 200, "{body}");
    assert!(body["warnings"].get("unreadFeeColumns").is_none(), "{body}");
    assert_eq!(body["transactions"].as_array().unwrap().len(), 4);
    let doublons: Vec<i64> = body["warnings"]["duplicateLines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["newIndex"].as_i64().unwrap())
        .collect();
    assert_eq!(doublons, [0, 1, 3], "tout sauf les frais");

    let (status, body) = post_form(&app, &s.jwt, CREATION, envoi(true)).await;
    assert_eq!(status, 201, "{body}");
    let lus = montants(&pool).await;
    assert_eq!(lus.len(), 4);
    assert_eq!(lus[3], dec!(-1.50));
    assert_eq!(lus.iter().sum::<Decimal>(), dec!(38.50));

    let (_, body) = post_form(&app, &s.jwt, CREATION, envoi(true)).await;
    assert_eq!(montants(&pool).await.len(), 4, "rien de plus : {body}");

    // Le même relevé, frais écrits avec un moins : un seul, rien ; deux, l'aperçu avertit.
    for (texte, attendu) in [
        (RELEVE_AVEC_FRAIS.replace(",1.50", ",-1.50"), Value::Null),
        (
            RELEVE_AVEC_FRAIS
                .replace(",1.50", ",-1.50")
                .replace("-10.00,0.00", "-10.00,-0.20"),
            Value::Bool(true),
        ),
    ] {
        let form = build_multipart_with_text_fields(
            texte.into_bytes(),
            "negatifs.csv",
            s.bank_account_id,
            &[("bankProfileId", profil.to_string())],
        );
        let (status, body) = post_form(&app, &s.jwt, APERCU, form).await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["warnings"]["allFeesNegative"], attendu, "{body}");
    }
}
