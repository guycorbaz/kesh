//! Story tva1-3 (AC-10 à AC-13) — les routes `/api/v1/vat-settings`.
//!
//! Couvre : CRUD des inscriptions et des années, statut à une date et à ses
//! bornes, chaque refus de l'AC-12 (validation qui nomme le champ, refus de
//! droit, conflits, `404`), l'ordre des contrôles (AC-6, C-3-25), le RBAC et les
//! clés d'API, `dryRun` (rien d'écrit ni d'audité), le motif exigé pour une
//! exception et non pour un « à vérifier », l'entrée d'audit complète,
//! l'horloge fixée (`ANNOUNCEMENT_DEADLINE_PASSED`, `MID_YEAR_CHANGE`), le taux
//! forfaitaire d'une association, et l'isolation entre deux sociétés.

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{companies, users};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

/// Numéro TVA d'exemple, à somme de contrôle valide (documentation de
/// `CheNumber`).
const NUMERO: &str = "CHE-109.322.551 TVA";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test".into(),
        "admin".into(),
        "e2e-test-password".into(),
        std::str::from_utf8(TEST_JWT_SECRET).unwrap().to_string(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

/// Le 15 juin 2030 à midi à Zurich : l'horloge par défaut des tests.
fn juin_2030() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2030, 6, 15, 10, 0, 0).unwrap()
}

async fn spawn_app(pool: MySqlPool, instant: DateTime<Utc>) -> TestApp {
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
    let state = common::horloge::avec_horloge(state, instant);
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server not ready in 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{addr}"),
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

async fn create_company(pool: &MySqlPool, name: &str, org_type: OrgType) -> i64 {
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
            org_type,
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

struct Societe {
    id: i64,
    jwt: String,
}

async fn societe(pool: &MySqlPool, nom: &str, admin: &str, org: OrgType) -> Societe {
    let id = create_company(pool, nom, org).await;
    let user = create_user(pool, admin, Role::Admin, id).await;
    Societe {
        id,
        jwt: forge_jwt(user, "Admin", id),
    }
}

async fn montage_a(pool: &MySqlPool, instant: DateTime<Utc>) -> (TestApp, Societe) {
    kesh_db::test_fixtures::mark_onboarding_complete(pool)
        .await
        .unwrap();
    let s = societe(pool, "Acme SA", "admin", OrgType::Independant).await;
    (spawn_app(pool.clone(), instant).await, s)
}

async fn montage(pool: &MySqlPool) -> (TestApp, Societe) {
    montage_a(pool, juin_2030()).await
}

async fn send(
    app: &TestApp,
    method: reqwest::Method,
    path: &str,
    token: &str,
    body: Option<Value>,
) -> (u16, Value) {
    let mut req = app
        .client
        .request(method, format!("{}{}", app.base_url, path))
        .header("Authorization", format!("Bearer {token}"));
    if let Some(b) = body {
        req = req.json(&b);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    let v = if text.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    };
    (status, v)
}

async fn get(app: &TestApp, path: &str, token: &str) -> (u16, Value) {
    send(app, reqwest::Method::GET, path, token, None).await
}

async fn post(app: &TestApp, path: &str, token: &str, body: Value) -> (u16, Value) {
    send(app, reqwest::Method::POST, path, token, Some(body)).await
}

async fn put(app: &TestApp, path: &str, token: &str, body: Value) -> (u16, Value) {
    send(app, reqwest::Method::PUT, path, token, Some(body)).await
}

async fn delete(app: &TestApp, path: &str, token: &str, body: Value) -> (u16, Value) {
    send(app, reqwest::Method::DELETE, path, token, Some(body)).await
}

fn code(body: &Value) -> &str {
    body["error"]["code"].as_str().unwrap_or("")
}

fn message(body: &Value) -> &str {
    body["error"]["message"].as_str().unwrap_or("")
}

fn codes_avertis(body: &Value) -> Vec<(String, String)> {
    body["warnings"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|w| {
            (
                w["code"].as_str().unwrap().to_string(),
                w["nature"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn a_l_avertissement(body: &Value, c: &str) -> bool {
    codes_avertis(body).iter().any(|(x, _)| x == c)
}

fn annee(method: &str, periodicity: &str) -> Value {
    json!({"method": method, "periodicity": periodicity, "consideration": "agreed"})
}

async fn compter_audit(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'vat_settings.changed'")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Une inscription en cours depuis le 1er janvier 2020.
async fn inscrire(app: &TestApp, s: &Societe) -> Value {
    let (st, r) = post(
        app,
        "/api/v1/vat-settings/registrations",
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    r
}

// ---------------------------------------------------------------------------
// CRUD et statut
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn crud_des_inscriptions_et_des_annees(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let r = inscrire(&app, &s).await;
    assert_eq!(r["vatNumber"], "CHE109322551");
    assert_eq!(r["vatNumberFormatted"], "CHE-109.322.551");
    assert!(r["registeredTo"].is_null());
    assert!(r.get("companyId").is_none());
    assert!(a_l_avertissement(&r, "REGISTRATION_YEARS_NOT_SET"), "{r}");
    assert!(a_l_avertissement(&r, "EXEMPTION_THRESHOLD"), "{r}");
    let w = r["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["code"] == "REGISTRATION_YEARS_NOT_SET")
        .unwrap();
    assert_eq!(
        w["params"]["years"],
        json!([
            2020, 2021, 2022, 2023, 2024, 2025, 2026, 2027, 2028, 2029, 2030
        ])
    );
    let reg_id = r["id"].as_i64().unwrap();

    // Une année à venir : créée (201), version omise.
    let (st, y) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201, "{y}");
    assert_eq!(y["year"], 2031);
    assert_eq!(y["registration"], "full");
    assert_eq!(y["version"], 0);
    assert_eq!(y["pricesIncludeVat"], false);
    assert_eq!(y["roundPayableTo5ct"], false);
    // Remplacée (200), version exigée.
    let mut b = annee("effective", "quarterly");
    b["version"] = json!(0);
    b["roundPayableTo5ct"] = json!(true);
    let (st, y) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!(st, 200, "{y}");
    assert_eq!(y["version"], 1);
    assert_eq!(y["roundPayableTo5ct"], true);

    let (st, all) = get(&app, "/api/v1/vat-settings", &s.jwt).await;
    assert_eq!(st, 200);
    assert_eq!(all["registrations"].as_array().unwrap().len(), 1);
    assert_eq!(all["years"].as_array().unwrap().len(), 1);
    assert_eq!(
        all["rules"]["periodicitiesByMethod"]["net_tax_rate"],
        json!(["half_yearly", "yearly"])
    );
    assert_eq!(
        all["rules"]["periodicitiesByMethod"]["effective"],
        json!(["monthly", "quarterly", "yearly"])
    );
    assert_eq!(all["rules"]["flatRateAllowed"], false);

    // Modifier l'inscription (fin) et la supprimer.
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-settings/registrations/{reg_id}"),
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "registeredTo": "2031-12-31",
               "vatNumber": "CHE109322551 MWST", "version": 0}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["version"], 1);
    assert_eq!(r["registeredTo"], "2031-12-31");

    let (st, r) = delete(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        json!({"version": 1}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert!(r["warnings"].is_array());
    let (st, r) = delete(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        json!({"version": 1}),
    )
    .await;
    assert_eq!(st, 404, "{r}");
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-settings/registrations/{reg_id}"),
        &s.jwt,
        json!({"version": 1}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    let (_, all) = get(&app, "/api/v1/vat-settings", &s.jwt).await;
    assert!(all["registrations"].as_array().unwrap().is_empty());
    assert!(all["years"].as_array().unwrap().is_empty());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn statut_aux_bornes_d_une_inscription(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let (st, r) = post(
        &app,
        "/api/v1/vat-settings/registrations",
        &s.jwt,
        json!({"registeredFrom": "2031-03-01", "registeredTo": "2031-09-30", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert_eq!(r["registration"], "partial");
    let statut = |date: &'static str| {
        let app = &app;
        let jwt = s.jwt.clone();
        async move {
            get(
                app,
                &format!("/api/v1/vat-settings/status?date={date}"),
                &jwt,
            )
            .await
        }
    };
    let (_, r) = statut("2031-02-28").await;
    assert_eq!(
        (r["subject"].clone(), r["reason"].clone()),
        (json!(false), json!("not_registered"))
    );
    let (_, r) = statut("2031-03-01").await;
    assert_eq!(r["subject"], true, "{r}");
    assert_eq!(r["setting"]["method"], "effective");
    assert_eq!(r["registration"]["registeredFrom"], "2031-03-01");
    let (_, r) = statut("2031-09-30").await;
    assert_eq!(r["subject"], true);
    let (_, r) = statut("2031-10-01").await;
    assert_eq!(r["subject"], false);
    // Sans date : le jour de l'horloge (15 juin 2030), hors inscription.
    let (st, r) = get(&app, "/api/v1/vat-settings/status", &s.jwt).await;
    assert_eq!(st, 200);
    assert_eq!(r["date"], "2030-06-15");
    assert_eq!(r["subject"], false);
    // Année non réglée dans une inscription.
    let (_, r) = post(
        &app,
        "/api/v1/vat-settings/registrations",
        &s.jwt,
        json!({"registeredFrom": "2032-01-01", "vatNumber": NUMERO}),
    )
    .await;
    assert!(r["id"].is_i64(), "{r}");
    let (_, r) = statut("2032-05-01").await;
    assert_eq!(r["reason"], "year_not_set");
    // Dates mal formées ou hors plage : 400 JSON.
    for bad in ["2026-13-01", "0999-12-31", "hier"] {
        let (st, r) = get(
            &app,
            &format!("/api/v1/vat-settings/status?date={bad}"),
            &s.jwt,
        )
        .await;
        assert_eq!(st, 400, "{bad} {r}");
        assert_eq!(code(&r), "VALIDATION_ERROR");
        assert!(message(&r).starts_with("date"), "{r}");
    }
}

// ---------------------------------------------------------------------------
// Refus
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chaque_refus_de_validation_nomme_son_champ(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let y = "/api/v1/vat-settings/years/2031";
    let regs = "/api/v1/vat-settings/registrations";
    let cas: Vec<(reqwest::Method, String, Value, &str)> = vec![
        (
            reqwest::Method::PUT,
            y.into(),
            annee("Effective", "quarterly"),
            "method",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            annee("effective", "weekly"),
            "periodicity",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            json!({"method": "effective", "periodicity": "quarterly", "consideration": "convenu"}),
            "consideration",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            json!({"method": "effective", "periodicity": "quarterly", "consideration": "agreed",
                   "receivedAuthorizedOn": "2030-01-01"}),
            "receivedAuthorizedOn",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            json!({"method": "effective", "periodicity": "quarterly", "consideration": "agreed",
                   "afcReference": "AFC-1"}),
            "afcReference",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            json!({"method": "effective", "periodicity": "quarterly", "consideration": "received",
                   "afcReference": "  "}),
            "afcReference",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            json!({"method": "effective", "periodicity": "quarterly", "consideration": "received",
                   "afcReference": "x".repeat(65)}),
            "afcReference",
        ),
        (
            reqwest::Method::PUT,
            y.into(),
            json!({"method": "effective", "periodicity": "quarterly", "consideration": "agreed",
                   "reason": "x".repeat(501)}),
            "reason",
        ),
        (
            reqwest::Method::PUT,
            "/api/v1/vat-settings/years/999".into(),
            annee("effective", "quarterly"),
            "year",
        ),
        (
            reqwest::Method::PUT,
            "/api/v1/vat-settings/years/10000".into(),
            annee("effective", "quarterly"),
            "year",
        ),
        (
            reqwest::Method::PUT,
            format!("{y}?dryRun=oui"),
            annee("effective", "quarterly"),
            "dryRun",
        ),
        (
            reqwest::Method::POST,
            regs.into(),
            json!({"registeredFrom": "2030-01-01", "vatNumber": "CHE-109.322.552"}),
            "vatNumber",
        ),
        (
            reqwest::Method::POST,
            regs.into(),
            json!({"registeredFrom": "2030-02-01", "registeredTo": "2030-01-31",
                   "vatNumber": NUMERO}),
            "registeredTo",
        ),
        (
            reqwest::Method::POST,
            regs.into(),
            json!({"registeredFrom": "0999-01-01", "vatNumber": NUMERO}),
            "registeredFrom",
        ),
    ];
    for (m, path, body, champ) in cas {
        let (st, r) = send(&app, m, &path, &s.jwt, Some(body.clone())).await;
        assert_eq!(st, 400, "{path} {body} → {r}");
        assert_eq!(code(&r), "VALIDATION_ERROR", "{path} {body} → {r}");
        assert!(
            message(&r).starts_with(champ),
            "{champ} attendu en tête : {r}"
        );
    }
    // Une date mal formée et un corps non JSON : 400 VALIDATION_ERROR.
    let (st, r) = post(
        &app,
        regs,
        &s.jwt,
        json!({"registeredFrom": "2026-13-01", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!((st, code(&r)), (400, "VALIDATION_ERROR"), "{r}");
    let resp = app
        .client
        .put(format!("{}{y}", app.base_url))
        .header("Authorization", format!("Bearer {}", s.jwt))
        .header("Content-Type", "application/json")
        .body("pas du json")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 400);
    let r: Value = resp.json().await.unwrap();
    assert_eq!(code(&r), "VALIDATION_ERROR");
    assert_eq!(compter_audit(&pool).await, 0);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_droit_et_conflits(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    // Périodicité incompatible avec la méthode.
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("net_tax_rate", "quarterly"),
    )
    .await;
    assert_eq!((st, code(&r)), (400, "VAT_PERIODICITY_INCOMPATIBLE"), "{r}");
    assert!(message(&r).contains("art. 35"), "{r}");
    // Taux forfaitaire d'une société non association.
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("flat_rate", "yearly"),
    )
    .await;
    assert_eq!((st, code(&r)), (400, "VAT_FLAT_RATE_NOT_ALLOWED"), "{r}");
    assert!(message(&r).contains("art. 37"), "{r}");

    // Chevauchement d'inscriptions.
    let reg = inscrire(&app, &s).await;
    let (st, r) = post(
        &app,
        "/api/v1/vat-settings/registrations",
        &s.jwt,
        json!({"registeredFrom": "2025-06-01", "registeredTo": "2025-12-31", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!((st, code(&r)), (409, "VAT_REGISTRATION_OVERLAP"), "{r}");

    // Version : omise pour une année existante, fournie pour une absente,
    // périmée.
    let (st, _) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201);
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("effective", "monthly"),
    )
    .await;
    assert_eq!((st, code(&r)), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let mut b = annee("effective", "quarterly");
    b["version"] = json!(0);
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2032", &s.jwt, b.clone()).await;
    assert_eq!((st, code(&r)), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    b["version"] = json!(7);
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!((st, code(&r)), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let id = reg["id"].as_i64().unwrap();
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-settings/registrations/{id}"),
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "vatNumber": NUMERO, "version": 3}),
    )
    .await;
    assert_eq!((st, code(&r)), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-settings/registrations/{id}"),
        &s.jwt,
        json!({"version": 3}),
    )
    .await;
    assert_eq!((st, code(&r)), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    // Absente : 404.
    let (st, _) = put(
        &app,
        "/api/v1/vat-settings/registrations/999999",
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "vatNumber": NUMERO, "version": 0}),
    )
    .await;
    assert_eq!(st, 404);
    let (st, _) = delete(
        &app,
        "/api/v1/vat-settings/years/2040",
        &s.jwt,
        json!({"version": 0}),
    )
    .await;
    assert_eq!(st, 404);
}

/// AC-6, C-3-25 — l'ordre des contrôles : un `400` de validation passe avant un
/// `409` de version.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn validation_avant_version(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let (st, _) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201);
    let body = json!({"method": "effective", "periodicity": "quarterly", "consideration": "agreed",
                      "receivedAuthorizedOn": "2030-01-01", "version": 9});
    for chemin in [
        "/api/v1/vat-settings/years/2031",
        "/api/v1/vat-settings/years/2031?dryRun=true",
    ] {
        let (st, r) = put(&app, chemin, &s.jwt, body.clone()).await;
        assert_eq!((st, code(&r)), (400, "VALIDATION_ERROR"), "{chemin} {r}");
    }
    // Version périmée et périodicité incompatible : le 409 d'abord.
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        json!({"method": "net_tax_rate", "periodicity": "quarterly", "consideration": "agreed",
               "version": 9}),
    )
    .await;
    assert_eq!((st, code(&r)), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
}

// ---------------------------------------------------------------------------
// RBAC, clés d'API, deux sociétés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rbac_et_cles_d_api(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    inscrire(&app, &s).await;
    let compta = create_user(&pool, "compta", Role::Comptable, s.id).await;
    let consult = create_user(&pool, "consult", Role::Consultation, s.id).await;
    for jwt in [
        forge_jwt(compta, "Comptable", s.id),
        forge_jwt(consult, "Consultation", s.id),
    ] {
        let (st, r) = get(&app, "/api/v1/vat-settings", &jwt).await;
        assert_eq!(st, 200, "{r}");
        assert_eq!(r["registrations"].as_array().unwrap().len(), 1);
        let (st, _) = get(&app, "/api/v1/vat-settings/status", &jwt).await;
        assert_eq!(st, 200);
        let (st, _) = put(
            &app,
            "/api/v1/vat-settings/years/2031",
            &jwt,
            annee("effective", "quarterly"),
        )
        .await;
        assert_eq!(st, 403);
        let (st, _) = post(
            &app,
            "/api/v1/vat-settings/registrations",
            &jwt,
            json!({"registeredFrom": "2040-01-01", "vatNumber": NUMERO}),
        )
        .await;
        assert_eq!(st, 403);
    }
    let (_, rw) =
        common::create_key_via_http(&app.client, &app.base_url, &s.jwt, "k", "read-write").await;
    let (st, _) = get(&app, "/api/v1/vat-settings", &rw).await;
    assert_eq!(st, 200);
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &rw,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!((st, code(&r)), (403, "API_KEY_ADMIN_FORBIDDEN"), "{r}");
    let (_, ro) =
        common::create_key_via_http(&app.client, &app.base_url, &s.jwt, "ro", "read").await;
    let (st, _) = get(&app, "/api/v1/vat-settings/status", &ro).await;
    assert_eq!(st, 200);
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &ro,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!((st, code(&r)), (403, "API_KEY_READ_ONLY"), "{r}");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_years")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_societes_ne_se_voient_pas(pool: MySqlPool) {
    let (app, a) = montage(&pool).await;
    let b = societe(&pool, "Beta Sàrl", "admin-b", OrgType::Pme).await;
    let reg = inscrire(&app, &a).await;
    let (st, _) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &a.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201);
    let (_, all) = get(&app, "/api/v1/vat-settings", &b.jwt).await;
    assert!(all["registrations"].as_array().unwrap().is_empty());
    assert!(all["years"].as_array().unwrap().is_empty());
    let id = reg["id"].as_i64().unwrap();
    let (st, _) = put(
        &app,
        &format!("/api/v1/vat-settings/registrations/{id}"),
        &b.jwt,
        json!({"registeredFrom": "2020-01-01", "vatNumber": NUMERO, "version": 0}),
    )
    .await;
    assert_eq!(st, 404);
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-settings/registrations/{id}"),
        &b.jwt,
        json!({"version": 0}),
    )
    .await;
    assert_eq!(st, 404);
    // La même année dans l'autre société, et une inscription qui chevaucherait
    // celle de la première : admises.
    let (st, _) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &b.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201);
    let (st, _) = post(
        &app,
        "/api/v1/vat-settings/registrations",
        &b.jwt,
        json!({"registeredFrom": "2025-01-01", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!(st, 201);
    let (_, st_a) = get(&app, "/api/v1/vat-settings/status?date=2031-02-01", &a.jwt).await;
    assert_eq!(st_a["subject"], true);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn taux_forfaitaire_d_une_association(pool: MySqlPool) {
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .unwrap();
    let s = societe(&pool, "Club", "admin", OrgType::Association).await;
    let app = spawn_app(pool.clone(), juin_2030()).await;
    let (_, all) = get(&app, "/api/v1/vat-settings", &s.jwt).await;
    assert_eq!(all["rules"]["flatRateAllowed"], true);
    assert_eq!(
        all["rules"]["periodicitiesByMethod"]["flat_rate"],
        json!(["monthly", "quarterly", "half_yearly", "yearly"])
    );
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("flat_rate", "quarterly"),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert!(
        a_l_avertissement(&r, "FLAT_RATE_PERIODICITY_UNCONFIRMED"),
        "{r}"
    );
}

// ---------------------------------------------------------------------------
// dryRun, motif, audit, horloge
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn dry_run_n_ecrit_ni_n_audite_rien(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let avant = compter_audit(&pool).await;
    let (st, r) = post(
        &app,
        "/api/v1/vat-settings/registrations?dryRun=true",
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert!(a_l_avertissement(&r, "EXEMPTION_THRESHOLD"));
    assert!(r.get("id").is_none());
    // Mode reçu sans autorisation : exception, mais le dryRun n'exige pas de
    // motif.
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031?dryRun=true",
        &s.jwt,
        json!({"method": "effective", "periodicity": "quarterly", "consideration": "received"}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert!(
        codes_avertis(&r).contains(&("RECEIVED_NOT_AUTHORIZED".into(), "exception".into())),
        "{r}"
    );
    // Un refus y rend le même code que la mutation réelle.
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031?dryRun=true",
        &s.jwt,
        annee("net_tax_rate", "quarterly"),
    )
    .await;
    assert_eq!((st, code(&r)), (400, "VAT_PERIODICITY_INCOMPATIBLE"));
    assert_eq!(compter_audit(&pool).await, avant);
    let n: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM vat_years) + (SELECT COUNT(*) FROM vat_registrations)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0);
    // `dryRun=false` : mutation réelle.
    let (st, _) = post(
        &app,
        "/api/v1/vat-settings/registrations?dryRun=false",
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "vatNumber": NUMERO}),
    )
    .await;
    assert_eq!(st, 201);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn motif_exige_pour_une_exception_et_audit_complet(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    inscrire(&app, &s).await;
    let recu =
        json!({"method": "effective", "periodicity": "quarterly", "consideration": "received"});
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        recu.clone(),
    )
    .await;
    assert_eq!((st, code(&r)), (400, "VAT_SETTINGS_REASON_REQUIRED"), "{r}");
    assert_eq!(
        r["error"]["details"]["warnings"][0]["code"],
        "RECEIVED_NOT_AUTHORIZED"
    );
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_years")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "rien n'est écrit");
    // Motif blanc : toujours exigé.
    let mut b = recu.clone();
    b["reason"] = json!("   ");
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!((st, code(&r)), (400, "VAT_SETTINGS_REASON_REQUIRED"), "{r}");
    let mut b = recu.clone();
    b["reason"] = json!("Autorisation demandée à l'AFC");
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!(st, 201, "{r}");
    let year_id: i64 = sqlx::query_scalar("SELECT id FROM vat_years WHERE year = 2031")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (entity, entity_id, details): (String, i64, Value) = sqlx::query_as(
        "SELECT entity_type, entity_id, details_json FROM audit_log \
         WHERE action = 'vat_settings.changed' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(entity, "vat_year");
    assert_eq!(entity_id, year_id);
    assert_eq!(details["operation"], "created");
    assert!(details["before"].is_null());
    assert_eq!(details["after"]["consideration"], "received");
    assert_eq!(details["reason"], "Autorisation demandée à l'AFC");
    assert!(
        details["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["code"] == "RECEIVED_NOT_AUTHORIZED" && w["nature"] == "exception")
    );
    // Un « à vérifier » seul n'exige pas de motif (annuel : YEARLY_CONDITIONS).
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2032",
        &s.jwt,
        annee("effective", "yearly"),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert!(
        codes_avertis(&r).contains(&("YEARLY_CONDITIONS".into(), "to_verify".into())),
        "{r}"
    );
    // L'entrée d'une inscription : type vat_registration, avant et après.
    let (entity, details): (String, Value) = sqlx::query_as(
        "SELECT entity_type, details_json FROM audit_log \
         WHERE action = 'vat_settings.changed' ORDER BY id ASC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(entity, "vat_registration");
    assert_eq!(details["after"]["vat_number"], "CHE109322551");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn horloge_delai_d_annonce_et_changement_en_cours_d_annee(pool: MySqlPool) {
    // Le 1er avril 2031 : plus de 60 jours après le 1er janvier 2031.
    let (app, s) = montage_a(&pool, Utc.with_ymd_and_hms(2031, 4, 1, 10, 0, 0).unwrap()).await;
    inscrire(&app, &s).await;
    for y in [2028, 2029, 2030] {
        let (st, r) = put(
            &app,
            &format!("/api/v1/vat-settings/years/{y}"),
            &s.jwt,
            annee("effective", "quarterly"),
        )
        .await;
        assert_eq!(st, 201, "{r}");
    }
    // 2031 créée en TDFN : délai d'annonce dépassé, à vérifier, sans motif.
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("net_tax_rate", "half_yearly"),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert!(
        codes_avertis(&r).contains(&("ANNOUNCEMENT_DEADLINE_PASSED".into(), "to_verify".into())),
        "{r}"
    );
    // La modifier en cours d'année : MID_YEAR_CHANGE, motif exigé.
    let mut b = annee("effective", "quarterly");
    b["version"] = json!(0);
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b.clone()).await;
    assert_eq!((st, code(&r)), (400, "VAT_SETTINGS_REASON_REQUIRED"), "{r}");
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031?dryRun=true",
        &s.jwt,
        b.clone(),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert!(codes_avertis(&r).contains(&("MID_YEAR_CHANGE".into(), "exception".into())));
    b["reason"] = json!("Décision de l'AFC");
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!(st, 200, "{r}");
    // La supprimer en cours d'année : motif exigé.
    let (st, r) = delete(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        json!({"version": 1}),
    )
    .await;
    assert_eq!((st, code(&r)), (400, "VAT_SETTINGS_REASON_REQUIRED"), "{r}");
    let (st, r) = delete(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        json!({"version": 1, "reason": "Saisie erronée"}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
}

/// Revue de code P2, L-3 : la route enregistre la référence AFC rognée, et admet
/// une référence de 64 caractères entourée d'espaces (le rognage précède le contrôle de longueur).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reference_afc_enregistree_rognee(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    inscrire(&app, &s).await;
    let corps = |reference: String| {
        json!({"method": "effective", "periodicity": "quarterly", "consideration": "received",
               "afcReference": reference, "reason": "Autorisation de l'AFC"})
    };
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        corps("  AFC-1  ".into()),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert_eq!(r["afcReference"], "AFC-1", "{r}");
    let stockee: Option<String> =
        sqlx::query_scalar("SELECT afc_reference FROM vat_years WHERE year = 2031")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stockee.as_deref(), Some("AFC-1"));
    // 64 caractères entourés d'espaces : admis une fois rognés.
    let longue = "x".repeat(64);
    let (st, r) = put(
        &app,
        "/api/v1/vat-settings/years/2032",
        &s.jwt,
        corps(format!("  {longue}  ")),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    let stockee: Option<String> =
        sqlx::query_scalar("SELECT afc_reference FROM vat_years WHERE year = 2032")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stockee.as_deref(), Some(longue.as_str()));
}

/// Story 81-1c (AC-5) — une inscription étrangère (guichet unique, `DE`) est
/// invisible des routes du réglage suisse : `PUT` et `DELETE` rendent `404`
/// (la ligne reste intacte), la liste ne la montre pas, et une inscription
/// suisse qui la chevauche dans le temps se crée (`201`, aucun refus
/// `VAT_REGISTRATION_OVERLAP`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_inscription_etrangere_est_invisible_des_routes_suisses(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let de: i64 = sqlx::query_scalar(
        "INSERT INTO vat_registrations (company_id, jurisdiction, scheme, registered_from, \
         vat_number) VALUES (?, 'DE', 'oss_union', '2020-01-01', 'DE123456789') RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-settings/registrations/{de}"),
        &s.jwt,
        json!({"registeredFrom": "2020-01-01", "registeredTo": "2031-12-31",
               "vatNumber": "CHE109322551 MWST", "version": 0}),
    )
    .await;
    assert_eq!(st, 404, "{r}");
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-settings/registrations/{de}"),
        &s.jwt,
        json!({"version": 0}),
    )
    .await;
    assert_eq!(st, 404, "{r}");

    // La ligne étrangère est intacte, et la liste suisse ne la montre pas.
    let (juridiction, numero, version): (String, String, i64) = sqlx::query_as(
        "SELECT jurisdiction, vat_number, version FROM vat_registrations WHERE id = ?",
    )
    .bind(de)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (juridiction.as_str(), numero.as_str(), version),
        ("DE", "DE123456789", 0)
    );
    let (st, all) = get(&app, "/api/v1/vat-settings", &s.jwt).await;
    assert_eq!(st, 200);
    assert_eq!(all["registrations"], json!([]), "{all}");

    // Une inscription suisse qui chevauche l'étrangère : aucun refus.
    let r = inscrire(&app, &s).await;
    assert!(r["id"].as_i64().is_some_and(|id| id != de), "{r}");
}

/// Story 84-1 (AC-11) — le refus `VAT_YEAR_FILED` devient atteignable : un
/// décompte déposé par le dépôt fige la méthode de son année ; une convention
/// (`roundPayableTo5ct`) reste libre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_annee_deposee_refuse_le_changement_de_methode(pool: MySqlPool) {
    use kesh_core::accounting::vat_form::{
        EntreeFormulaire, PeriodeCalendaire, calculer_formulaire,
    };
    use kesh_core::accounting::vat_returns::{EnteteFige, VatReturnKind, instantane_du_formulaire};
    use kesh_core::accounting::vat_settings::{Inscription, ReglageAnnee};
    let (app, s) = montage(&pool).await;
    inscrire(&app, &s).await;
    let (st, y) = put(
        &app,
        "/api/v1/vat-settings/years/2031",
        &s.jwt,
        annee("effective", "quarterly"),
    )
    .await;
    assert_eq!(st, 201, "{y}");
    let user: i64 = sqlx::query_scalar("SELECT id FROM users WHERE company_id = ? LIMIT 1")
        .bind(s.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    // Un décompte de la période 1 de 2031, posé et déposé par le dépôt.
    let du = chrono::NaiveDate::from_ymd_opt(2031, 1, 1).unwrap();
    let au = chrono::NaiveDate::from_ymd_opt(2031, 3, 31).unwrap();
    let entree = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2031,
            method: kesh_core::accounting::vat_codes::VatMethod::Effective,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::Quarterly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
        periode: PeriodeCalendaire { numero: 1, du, au },
        inscriptions: vec![Inscription {
            id: None,
            du: chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            au: None,
        }],
        lignes: Vec::new(),
        codes: Default::default(),
        taux: Default::default(),
        historique_des_taux: Vec::new(),
        aujourd_hui: au,
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Acme SA".into(),
        generation_time: 1_900_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    let (i, l) =
        instantane_du_formulaire(&calculer_formulaire(&entree), &entree.codes, entete).unwrap();
    let instant = au.and_hms_opt(12, 0, 0).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let v = kesh_db::repositories::vat_returns::create_draft_in_tx(
        &mut tx,
        s.id,
        user,
        instant,
        VatReturnKind::Initial,
        None,
        &i,
        &l,
    )
    .await
    .unwrap();
    kesh_db::repositories::vat_returns::lock_for_filing_in_tx(&mut tx, s.id, v.id, v.version)
        .await
        .unwrap();
    kesh_db::repositories::vat_returns::mark_filed_in_tx(&mut tx, s.id, v.id, user, instant, None)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // Changer la méthode de l'année : refusé.
    let mut b = annee("net_tax_rate", "half_yearly");
    b["version"] = json!(0);
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!(st, 409, "{r}");
    assert_eq!(r["error"]["code"], "VAT_YEAR_FILED", "{r}");
    // Ne toucher qu'à l'arrondi : admis.
    let mut b = annee("effective", "quarterly");
    b["version"] = json!(0);
    b["roundPayableTo5ct"] = json!(true);
    let (st, r) = put(&app, "/api/v1/vat-settings/years/2031", &s.jwt, b).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["roundPayableTo5ct"], true);
}
