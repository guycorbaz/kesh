//! Story 86-1b (Epic 86, AC-4 à AC-9-bis) — les routes `/api/v1/vat-activities` :
//! activités TVA, taux nets par année, proposition et confirmation des codes
//! d'activité, audit, RBAC et clés d'API, deux sociétés.

mod common;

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
use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{companies, users, vat_rates};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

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

fn bundle() -> Arc<kesh_i18n::I18nBundle> {
    Arc::new(
        kesh_i18n::I18nBundle::load(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    )
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), bundle());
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
            Err(e) => panic!("test server not ready in 2s: {e}"),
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

async fn create_company(pool: &MySqlPool, name: &str, org: OrgType, langue: Language) -> i64 {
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
            org_type: org,
            accounting_language: langue,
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

/// Une société avec ses taux de 2024 et son administrateur.
struct Societe {
    id: i64,
    jwt: String,
}

async fn societe_de(
    pool: &MySqlPool,
    nom: &str,
    admin: &str,
    org: OrgType,
    langue: Language,
) -> Societe {
    let id = create_company(pool, nom, org, langue).await;
    let mut tx = pool.begin().await.unwrap();
    vat_rates::seed_default_swiss_rates_in_tx(&mut tx, id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let user = create_user(pool, admin, Role::Admin, id).await;
    Societe {
        id,
        jwt: forge_jwt(user, "Admin", id),
    }
}

async fn societe(pool: &MySqlPool, nom: &str, admin: &str) -> Societe {
    societe_de(pool, nom, admin, OrgType::Independant, Language::Fr).await
}

async fn montage(pool: &MySqlPool) -> (TestApp, Societe) {
    kesh_db::test_fixtures::mark_onboarding_complete(pool)
        .await
        .unwrap();
    let s = societe(pool, "Acme SA", "admin").await;
    (spawn_app(pool.clone()).await, s)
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
        .request(method, app.url(path))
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

fn erreur(body: &Value) -> (&str, &str) {
    (
        body["error"]["code"].as_str().unwrap_or(""),
        body["error"]["message"].as_str().unwrap_or(""),
    )
}

fn assert_validation(st: u16, body: &Value, champ: &str) {
    assert_eq!((st, erreur(body).0), (400, "VALIDATION_ERROR"), "{body}");
    assert!(
        erreur(body).1.starts_with(&format!("{champ} :")),
        "attendu {champ} : {body}"
    );
}

async fn compter(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn compter_audit(pool: &MySqlPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = ?")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn dernier_audit(pool: &MySqlPool, action: &str) -> Value {
    sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Crée une activité par l'API ; rend sa réponse `201`.
async fn creer(app: &TestApp, jwt: &str, numero: &str, libelle: &str) -> Value {
    let (st, r) = post(
        app,
        "/api/v1/vat-activities",
        jwt,
        json!({ "activityNumber": numero, "label": libelle }),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    r
}

/// Installe le jeu suisse de codes TVA (codes de vente `TVA`, `TVARED`,
/// `TVAHEB`, valides en méthode effective).
async fn jeu_suisse(app: &TestApp, jwt: &str) {
    let (st, r) = post(app, "/api/v1/vat-codes/swiss-set", jwt, json!({})).await;
    assert_eq!(st, 200, "{r}");
}

async fn id_du_code(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM vat_codes WHERE company_id = ? AND code = ?")
        .bind(company_id)
        .bind(code)
        .fetch_one(pool)
        .await
        .unwrap()
}

// ---------------------------------------------------------------------------
// Activités
// ---------------------------------------------------------------------------

/// AC-4, AC-5, AC-8 — création, lecture, modification, désactivation,
/// suppression d'une activité ; refus de forme, de règle, doublon, version ;
/// audit avant/après.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn crud_d_une_activite(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let r = creer(&app, &s.jwt, " 12345 ", " Conseil ").await;
    let a = &r["activity"];
    assert_eq!(a["activityNumber"], "12345", "rogné");
    assert_eq!(a["label"], "Conseil");
    assert_eq!(a["active"], true);
    assert_eq!(a["inUse"], false);
    assert_eq!(a["version"], 0);
    assert!(a.get("companyId").is_none());
    let id = a["id"].as_i64().unwrap();
    let audit = dernier_audit(&pool, "vat_activity.created").await;
    assert_eq!(audit["activity_number"], "12345", "{audit}");

    // Tri à l'octet ; une inactive n'est listée qu'avec `includeInactive=true`.
    creer(&app, &s.jwt, "T0005", "Technique").await;
    let (st, r) = post(
        &app,
        "/api/v1/vat-activities",
        &s.jwt,
        json!({ "activityNumber": "02000", "label": "Inactive", "active": false }),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert_eq!(
        r["codeProposal"]["codes"],
        json!([]),
        "inactive : aucune proposition"
    );
    let (_, l) = get(&app, "/api/v1/vat-activities", &s.jwt).await;
    let nums: Vec<&str> = l
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["activityNumber"].as_str().unwrap())
        .collect();
    assert_eq!(nums, ["12345", "T0005"]);
    let (_, l) = get(&app, "/api/v1/vat-activities?includeInactive=true", &s.jwt).await;
    assert_eq!(l.as_array().unwrap().len(), 3);
    assert_eq!(l[0]["activityNumber"], "02000");
    let (st, r) = get(&app, "/api/v1/vat-activities?includeInactive=oui", &s.jwt).await;
    assert_validation(st, &r, "includeInactive");

    // Refus de règle : `VAT_ACTIVITY_INVALID`, `details { field, reason }`.
    for (num, lib, field, reason) in [
        ("1234", "X", "activityNumber", "invalid_format"),
        ("T9999", "X", "activityNumber", "unknown_technical_id"),
        ("12346", "  ", "label", "label_required"),
        ("12347", &*"x".repeat(129), "label", "label_too_long"),
    ] {
        let (st, r) = post(
            &app,
            "/api/v1/vat-activities",
            &s.jwt,
            json!({ "activityNumber": num, "label": lib }),
        )
        .await;
        assert_eq!((st, erreur(&r).0), (400, "VAT_ACTIVITY_INVALID"), "{r}");
        assert_eq!(
            r["error"]["details"],
            json!({ "field": field, "reason": reason })
        );
        assert!(!erreur(&r).1.is_empty());
    }
    // Forme : un champ manquant → `400 VALIDATION_ERROR`.
    let (st, r) = post(
        &app,
        "/api/v1/vat-activities",
        &s.jwt,
        json!({ "label": "X" }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
    // Doublon : `409 VAT_ACTIVITY_DUPLICATE`.
    let (st, r) = post(
        &app,
        "/api/v1/vat-activities",
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Autre" }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_ACTIVITY_DUPLICATE"), "{r}");
    assert_eq!(r["error"]["details"]["activityNumber"], "12345");

    // Lecture d'une activité ; absente → `404 VAT_ACTIVITY_NOT_FOUND`.
    let chemin = format!("/api/v1/vat-activities/{id}");
    let (st, r) = get(&app, &chemin, &s.jwt).await;
    assert_eq!((st, r["label"].as_str()), (200, Some("Conseil")));
    let (st, r) = get(&app, "/api/v1/vat-activities/999999", &s.jwt).await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");

    // `PUT` : libellé changé, puis désactivation ; version périmée → `409`.
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Conseil 2", "active": true, "version": 0 }),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["version"], 1);
    let audit = dernier_audit(&pool, "vat_activity.updated").await;
    assert_eq!(audit["before"]["label"], "Conseil");
    assert_eq!(audit["after"]["label"], "Conseil 2");
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Conseil 2", "active": false, "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Conseil 2", "active": false, "version": 1 }),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["active"], false);
    // Doublon au `PUT` : un numéro d'une autre activité.
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "T0005", "label": "Conseil 2", "active": false, "version": 2 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_ACTIVITY_DUPLICATE"), "{r}");

    // Précédence : règle et version fausses sur une activité absente → `404` ;
    // version fausse et règle fausse → `409`.
    let (st, r) = put(
        &app,
        "/api/v1/vat-activities/999999",
        &s.jwt,
        json!({ "activityNumber": "1", "label": "X", "active": true, "version": 9 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "1", "label": "X", "active": true, "version": 9 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");

    // `DELETE` : version fausse → `409` ; exacte → `204`, puis `404`.
    let (st, r) = delete(&app, &chemin, &s.jwt, json!({ "version": 0 })).await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let (st, _) = delete(&app, &chemin, &s.jwt, json!({ "version": 2 })).await;
    assert_eq!(st, 204);
    let (st, _) = get(&app, &chemin, &s.jwt).await;
    assert_eq!(st, 404);
    let audit = dernier_audit(&pool, "vat_activity.deleted").await;
    assert_eq!(audit["activity_number"], "12345", "{audit}");
    assert_eq!(audit["net_rates"], json!([]));
}

/// AC-4, AC-5, Q-1-3 — une activité **employée** par un code : elle se
/// désactive, son libellé change, mais son numéro ne change pas et elle ne se
/// supprime pas (`409 VAT_ACTIVITY_IN_USE`) ; `inUse` vrai.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_activite_employee(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id = creer(&app, &s.jwt, "12345", "Conseil").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        json!({ "code": "ACT1", "label": "Ventes", "kind": "sale", "rateCategory": "normal",
                "methods": ["net_tax_rate"], "activityId": id }),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    let chemin = format!("/api/v1/vat-activities/{id}");
    let (_, a) = get(&app, &chemin, &s.jwt).await;
    assert_eq!(a["inUse"], true);
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "54321", "label": "Conseil", "active": true, "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_ACTIVITY_IN_USE"), "{r}");
    assert_eq!(r["error"]["details"]["id"], id);
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Conseil renommé", "active": false,
                "version": 0 }),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["inUse"], true);
    let (st, r) = delete(&app, &chemin, &s.jwt, json!({ "version": 1 })).await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_ACTIVITY_IN_USE"), "{r}");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_activities").await,
        1
    );
    // Revue de code P2 (L1) — précédence : les règles (`400`) passent avant
    // l'emploi (`409`). Un `PUT` qui change le numéro d'une activité employée vers
    // un numéro mal formé rend `VAT_ACTIVITY_INVALID`, non `VAT_ACTIVITY_IN_USE`.
    let (st, r) = put(
        &app,
        &chemin,
        &s.jwt,
        json!({ "activityNumber": "1234", "label": "Conseil renommé", "active": false,
                "version": 1 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (400, "VAT_ACTIVITY_INVALID"), "{r}");
    assert_eq!(r["error"]["details"]["reason"], "invalid_format");
}

/// AC-4 (revue de code P2, L1) — précédence de l'onboarding : tant qu'il n'est
/// pas terminé, chaque mutation rend `412 ONBOARDING_NOT_COMPLETE`, même avec un
/// corps qui violerait une règle, et rien n'est écrit ; une erreur de **forme**
/// du corps passe avant (`400 VALIDATION_ERROR`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn onboarding_inacheve(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id = creer(&app, &s.jwt, "12345", "Conseil").await["activity"]["id"]
        .as_i64()
        .unwrap();
    sqlx::query("UPDATE onboarding_state SET step_completed = 3, is_demo = FALSE")
        .execute(&pool)
        .await
        .unwrap();
    let audit = compter(&pool, "SELECT COUNT(*) FROM audit_log").await;
    let mutations: Vec<(reqwest::Method, String, Value)> = vec![
        (
            reqwest::Method::POST,
            "/api/v1/vat-activities".into(),
            json!({ "activityNumber": "1", "label": "X" }),
        ),
        (
            reqwest::Method::PUT,
            format!("/api/v1/vat-activities/{id}"),
            json!({ "activityNumber": "1", "label": "Y", "active": true, "version": 9 }),
        ),
        (
            reqwest::Method::DELETE,
            format!("/api/v1/vat-activities/{id}"),
            json!({ "version": 9 }),
        ),
        (
            reqwest::Method::POST,
            format!("/api/v1/vat-activities/{id}/codes"),
            json!({ "codes": [{ "code": "X", "label": "X", "rateCategory": "normal" }] }),
        ),
        (
            reqwest::Method::PUT,
            format!("/api/v1/vat-activities/{id}/net-rates/2025"),
            json!({ "method": "effective", "rate": "1" }),
        ),
        (
            reqwest::Method::DELETE,
            format!("/api/v1/vat-activities/{id}/net-rates/2025"),
            json!({ "version": 9 }),
        ),
    ];
    for (m, chemin, corps) in mutations {
        let (st, r) = send(&app, m.clone(), &chemin, &s.jwt, Some(corps)).await;
        assert_eq!(
            (st, erreur(&r).0),
            (412, "ONBOARDING_NOT_COMPLETE"),
            "{m} {chemin} : {r}"
        );
    }
    // La forme du corps passe avant l'onboarding.
    let (st, r) = post(
        &app,
        "/api/v1/vat-activities",
        &s.jwt,
        json!({ "label": "X" }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_activities").await,
        1
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM audit_log").await,
        audit
    );
    // Les lectures restent ouvertes.
    let (st, _) = get(&app, &format!("/api/v1/vat-activities/{id}"), &s.jwt).await;
    assert_eq!(st, 200);
}

// ---------------------------------------------------------------------------
// Taux nets
// ---------------------------------------------------------------------------

/// AC-4, AC-8, C-1-10 — le taux net d'une année : création (`201`, sans
/// version), remplacement (`200`, version exigée), lecture avec avertissements,
/// refus, suppression, audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn taux_net_d_une_annee(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id = creer(&app, &s.jwt, "12345", "Conseil").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let base = format!("/api/v1/vat-activities/{id}/net-rates");
    // L'année 2026 est réglée en méthode effective : avertissement de méthode.
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, 2026, 'effective', 'quarterly', 'agreed')",
    )
    .bind(s.id)
    .execute(&pool)
    .await
    .unwrap();

    let (st, r) = put(
        &app,
        &format!("{base}/2026"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "6.2", "grantedOn": "2025-11-03",
                "afcReference": "AFC-1" }),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    let n = &r["netRate"];
    assert_eq!(n["rate"], "6.20");
    assert_eq!(n["year"], 2026);
    assert_eq!(n["method"], "net_tax_rate");
    assert_eq!(n["ownRate"], true);
    assert_eq!(n["grantedOn"], "2025-11-03");
    assert_eq!(n["afcReference"], "AFC-1");
    assert_eq!(n["activityId"], id);
    assert_eq!(
        r["warnings"],
        json!([{ "code": "VAT_NET_RATE_METHOD_MISMATCH",
                 "params": { "year": 2026, "method": "net_tax_rate", "yearMethod": "effective" } }])
    );
    let audit = dernier_audit(&pool, "vat_net_rate.set").await;
    assert!(audit["before"].is_null(), "{audit}");
    assert_eq!(audit["after"]["rate"], "6.20");
    assert_eq!(audit["warnings"][0]["code"], "VAT_NET_RATE_METHOD_MISMATCH");

    // Remplacement sans version → `409` ; avec la version → `200`, l'avant à l'audit.
    let (st, r) = put(
        &app,
        &format!("{base}/2026"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "5.30" }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let (st, r) = put(
        &app,
        &format!("{base}/2026"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "5.30", "version": 0 }),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["netRate"]["version"], 1);
    let audit = dernier_audit(&pool, "vat_net_rate.set").await;
    assert_eq!(audit["before"]["rate"], "6.20", "{audit}");
    assert_eq!(audit["after"]["rate"], "5.30");
    // Une version donnée pour une année sans taux → `409`.
    let (st, r) = put(
        &app,
        &format!("{base}/2025"),
        &s.jwt,
        json!({ "method": "flat_rate", "rate": "1", "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    // Année sans réglage : aucun avertissement.
    let (st, r) = put(
        &app,
        &format!("{base}/2025"),
        &s.jwt,
        json!({ "method": "flat_rate", "rate": "1", "ownRate": false }),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert_eq!(r["warnings"], json!([]));

    // Lecture : année décroissante, avertissements.
    let (st, l) = get(&app, &base, &s.jwt).await;
    assert_eq!(st, 200, "{l}");
    let annees: Vec<i64> = l
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["year"].as_i64().unwrap())
        .collect();
    assert_eq!(annees, [2026, 2025]);
    assert_eq!(l[0]["warnings"][0]["code"], "VAT_NET_RATE_METHOD_MISMATCH");
    assert_eq!(l[1]["warnings"], json!([]));
    assert_eq!(l[1]["ownRate"], false);

    // Refus : année du chemin, taux, méthode, référence.
    for an in ["abc", "999"] {
        let (st, r) = put(
            &app,
            &format!("{base}/{an}"),
            &s.jwt,
            json!({ "method": "net_tax_rate", "rate": "1" }),
        )
        .await;
        assert_validation(st, &r, "year");
        let (st, r) = delete(
            &app,
            &format!("{base}/{an}"),
            &s.jwt,
            json!({ "version": 0 }),
        )
        .await;
        assert_validation(st, &r, "year");
    }
    for (corps, field, reason) in [
        (
            json!({ "method": "effective", "rate": "1" }),
            "method",
            "method_invalid",
        ),
        (
            json!({ "method": "net_tax_rate", "rate": "0" }),
            "rate",
            "rate_out_of_range",
        ),
        (
            json!({ "method": "net_tax_rate", "rate": "100.01" }),
            "rate",
            "rate_out_of_range",
        ),
        (
            json!({ "method": "net_tax_rate", "rate": "2.555" }),
            "rate",
            "rate_too_precise",
        ),
    ] {
        let (st, r) = put(&app, &format!("{base}/2024"), &s.jwt, corps).await;
        assert_eq!((st, erreur(&r).0), (400, "VAT_NET_RATE_INVALID"), "{r}");
        assert_eq!(
            r["error"]["details"],
            json!({ "field": field, "reason": reason })
        );
    }
    let (st, r) = put(
        &app,
        &format!("{base}/2024"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "abc" }),
    )
    .await;
    assert_validation(st, &r, "rate");
    let (st, r) = put(
        &app,
        &format!("{base}/2024"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "1", "afcReference": "" }),
    )
    .await;
    assert_validation(st, &r, "afcReference");
    let (st, r) = put(
        &app,
        &format!("{base}/2024"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "1", "afcReference": "x".repeat(65) }),
    )
    .await;
    assert_validation(st, &r, "afcReference");
    let (st, r) = put(
        &app,
        "/api/v1/vat-activities/999999/net-rates/2024",
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "1" }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_net_rates").await,
        2,
        "aucun refus n'a écrit"
    );

    // `DELETE` : année sans taux → `404 NOT_FOUND` ; version fausse → `409` ;
    // exacte → `204`, l'avant à l'audit.
    let (st, r) = delete(
        &app,
        &format!("{base}/2024"),
        &s.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "NOT_FOUND"), "{r}");
    let (st, r) = delete(
        &app,
        &format!("{base}/2025"),
        &s.jwt,
        json!({ "version": 3 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let (st, _) = delete(
        &app,
        &format!("{base}/2025"),
        &s.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!(st, 204);
    let audit = dernier_audit(&pool, "vat_net_rate.deleted").await;
    assert_eq!(audit["before"]["year"], 2025, "{audit}");
    assert_eq!(compter_audit(&pool, "vat_net_rate.set").await, 3);

    // Une activité supprimée emporte ses taux, inscrits à l'audit.
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-activities/{id}"),
        &s.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!(st, 204);
    let audit = dernier_audit(&pool, "vat_activity.deleted").await;
    assert_eq!(audit["net_rates"][0]["year"], 2026, "{audit}");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_net_rates").await,
        0
    );
}

/// AC-4, C-1-3, C-0-27 — un code technique porte le taux de la norme : un autre
/// taux est refusé `400 VAT_NET_RATE_TECHNICAL_MISMATCH`, `details` en chaînes
/// décimales, message à la forme de 85-9 (C-0-30 : le nombre seul, le « % »
/// au gabarit ; texte vérifié par
/// `errors::tests::message_du_taux_technique_dans_les_quatre_langues`) ; un
/// `PUT` d'activité qui passe à un code technique dont un taux existant
/// diffère est refusé de même.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_technique_et_son_taux(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let t = creer(&app, &s.jwt, "T0005", "Technique").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-activities/{t}/net-rates/2025"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "2.5" }),
    )
    .await;
    assert_eq!(
        (st, erreur(&r).0),
        (400, "VAT_NET_RATE_TECHNICAL_MISMATCH"),
        "{r}"
    );
    assert_eq!(
        r["error"]["details"],
        json!({ "activityNumber": "T0005", "expectedRate": "3.00", "rate": "2.50" })
    );
    // Message de l'installation (français) : « 3 % » et « 2,5 % ».
    let m = erreur(&r).1;
    assert!(m.contains("3 %") && m.contains("2,5 %"), "{m}");
    assert!(!m.contains("3.00") && !m.contains('\u{2068}'), "{m}");
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-activities/{t}/net-rates/2025"),
        &s.jwt,
        json!({ "method": "flat_rate", "rate": "3" }),
    )
    .await;
    assert_eq!(st, 201, "{r}");

    // `PUT` d'une activité vers `T0005` alors que son taux 2025 vaut 4 % : refusé.
    let a = creer(&app, &s.jwt, "12345", "Conseil").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-activities/{a}/net-rates/2025"),
        &s.jwt,
        json!({ "method": "net_tax_rate", "rate": "4" }),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-activities/{a}"),
        &s.jwt,
        json!({ "activityNumber": "T0001", "label": "Conseil", "active": true, "version": 0 }),
    )
    .await;
    assert_eq!(
        (st, erreur(&r).0),
        (400, "VAT_NET_RATE_TECHNICAL_MISMATCH"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["expectedRate"], "0.10");
    assert_eq!(r["error"]["details"]["rate"], "4.00");
}

// ---------------------------------------------------------------------------
// Proposition et confirmation des codes
// ---------------------------------------------------------------------------

/// AC-6 — la proposition : la même au `POST` et au `GET …/code-proposal`, avec
/// une équivalence par catégorie quand un seul code de vente s'y prête ; rien
/// n'est créé (comptes de `vat_codes` et `vat_code_equivalences` inchangés,
/// aucun audit de code).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_n_ecrit_rien(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    jeu_suisse(&app, &s.jwt).await;
    let codes = compter(&pool, "SELECT COUNT(*) FROM vat_codes").await;
    let eqs = compter(&pool, "SELECT COUNT(*) FROM vat_code_equivalences").await;
    let audit = compter(
        &pool,
        "SELECT COUNT(*) FROM audit_log WHERE action LIKE 'vat_code.%'",
    )
    .await;
    let r = creer(&app, &s.jwt, "12345", "Conseil").await;
    let id = r["activity"]["id"].as_i64().unwrap();
    let (st, p) = get(
        &app,
        &format!("/api/v1/vat-activities/{id}/code-proposal"),
        &s.jwt,
    )
    .await;
    assert_eq!(st, 200, "{p}");
    assert_eq!(p, r["codeProposal"], "même proposition au POST et au GET");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_codes").await,
        codes
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_code_equivalences").await,
        eqs
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM audit_log WHERE action LIKE 'vat_code.%'"
        )
        .await,
        audit
    );

    let tva = id_du_code(&pool, s.id, "TVA").await;
    let normal = &p["codes"][0];
    assert_eq!(normal["code"], "ACT12345");
    assert_eq!(normal["label"], "Ventes — Conseil");
    assert_eq!(normal["kind"], "sale");
    assert_eq!(normal["rateCategory"], "normal");
    assert_eq!(normal["methods"], json!(["net_tax_rate", "flat_rate"]));
    assert_eq!(normal["activityId"], id);
    assert_eq!(normal["selected"], true);
    assert_eq!(normal["codeTaken"], false);
    assert_eq!(
        normal["equivalences"],
        json!([{ "method": "effective", "equivalentCodeId": tva }])
    );
    // Une société qui n'est pas une association : `net_tax_rate` seule.
    assert_eq!(
        normal["reverseEquivalences"],
        json!([{ "codeId": tva, "method": "net_tax_rate" }])
    );
    assert_eq!(normal["equivalenceCandidates"], json!([tva]));
    assert_eq!(normal["existingEquivalences"], json!([]));
    let codes_proposes: Vec<&str> = p["codes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes_proposes, ["ACT12345", "ACT12345RED", "ACT12345HEB"]);
    assert_eq!(p["codes"][1]["selected"], false);

    // Activité absente → `404` ; inactive → `codes: []`.
    let (st, r) = get(&app, "/api/v1/vat-activities/999999/code-proposal", &s.jwt).await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    let (st, _) = put(
        &app,
        &format!("/api/v1/vat-activities/{id}"),
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Conseil", "active": false, "version": 0 }),
    )
    .await;
    assert_eq!(st, 200);
    let (st, p) = get(
        &app,
        &format!("/api/v1/vat-activities/{id}/code-proposal"),
        &s.jwt,
    )
    .await;
    assert_eq!((st, &p), (200, &json!({ "codes": [] })));
}

/// AC-1, C-1-12 — le libellé proposé dans la langue comptable de la société,
/// sans les marques d'isolation de Fluent, borné à 128 caractères.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_libelle_propose_dans_la_langue_comptable(pool: MySqlPool) {
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone()).await;
    for (i, (langue, prefixe)) in [
        (Language::Fr, "Ventes — "),
        (Language::De, "Verkäufe — "),
        (Language::It, "Vendite — "),
        (Language::En, "Sales — "),
    ]
    .into_iter()
    .enumerate()
    {
        let s = societe_de(
            &pool,
            &format!("Société {i}"),
            &format!("admin{i}"),
            OrgType::Independant,
            langue,
        )
        .await;
        let r = creer(&app, &s.jwt, "12345", "Conseil").await;
        let label = r["codeProposal"]["codes"][0]["label"].as_str().unwrap();
        assert_eq!(label, format!("{prefixe}Conseil"), "{langue:?}");
        assert!(!label.contains(['\u{2068}', '\u{2069}']), "{label:?}");
        let long = creer(&app, &s.jwt, "23456", &"é".repeat(128)).await;
        let label = long["codeProposal"]["codes"][0]["label"].as_str().unwrap();
        assert_eq!(label.chars().count(), 128, "{langue:?}");
    }
}

/// Le corps de confirmation d'un code proposé, tel quel.
fn confirme(c: &Value) -> Value {
    json!({
        "code": c["code"],
        "label": c["label"],
        "rateCategory": c["rateCategory"],
        "equivalences": c["equivalences"],
        "reverseEquivalences": c["reverseEquivalences"],
    })
}

/// La version d'un code, lue par SQL.
async fn version_du_code(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar::<_, i32>("SELECT version FROM vat_codes WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .map(i64::from)
        .unwrap()
}

/// Les équivalences d'un code, `(méthode, cible)` triées, lues par SQL.
async fn equivalences_du_code(pool: &MySqlPool, id: i64) -> Vec<(String, i64)> {
    sqlx::query_as(
        "SELECT method, equivalent_code_id FROM vat_code_equivalences WHERE code_id = ? \
         ORDER BY method, equivalent_code_id",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// AC-7, AC-8, C-1-13, C-1-14 — confirmation d'une association : les codes
/// créés (audit `vat_code.created`) ; `TVARED` reçoit `net_tax_rate` **et**
/// `flat_rate` (version + 1, **une** entrée d'audit, **une** ligne de
/// `updatedCodes`) ; `TVA`, qui portait déjà `net_tax_rate` (jamais remplacée,
/// `existingEquivalences`), reçoit `flat_rate` seule et garde l'antérieure ; tous
/// aussitôt employés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_confirmation_cree_et_rattache(pool: MySqlPool) {
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .unwrap();
    let s = societe_de(&pool, "Club", "admin", OrgType::Association, Language::Fr).await;
    let app = spawn_app(pool.clone()).await;
    jeu_suisse(&app, &s.jwt).await;
    let tva = id_du_code(&pool, s.id, "TVA").await;
    let tvared = id_du_code(&pool, s.id, "TVARED").await;
    // Une équivalence antérieure de `TVA` pour `net_tax_rate`, posée en SQL vers un
    // code d'export.
    let export: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate) VALUES (?, 'EXPTD', 'Export', 'sale', 220, \
         FALSE, TRUE, FALSE) RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
         VALUES (?, 'net_tax_rate', ?)",
    )
    .bind(tva)
    .bind(export)
    .execute(&pool)
    .await
    .unwrap();
    let version_tva = version_du_code(&pool, tva).await;
    let version_red = version_du_code(&pool, tvared).await;

    let r = creer(&app, &s.jwt, "12345", "Conseil").await;
    let id = r["activity"]["id"].as_i64().unwrap();
    let normal = &r["codeProposal"]["codes"][0];
    let reduit = &r["codeProposal"]["codes"][1];
    assert_eq!(
        normal["reverseEquivalences"],
        json!([{ "codeId": tva, "method": "flat_rate" }])
    );
    assert_eq!(
        normal["existingEquivalences"],
        json!([{ "codeId": tva, "method": "net_tax_rate" }])
    );
    assert_eq!(
        reduit["reverseEquivalences"],
        json!([{ "codeId": tvared, "method": "net_tax_rate" },
               { "codeId": tvared, "method": "flat_rate" }])
    );
    let created_avant = compter_audit(&pool, "vat_code.created").await;
    let updated_avant = compter_audit(&pool, "vat_code.updated").await;
    let (st, c) = post(
        &app,
        &format!("/api/v1/vat-activities/{id}/codes"),
        &s.jwt,
        json!({ "codes": [confirme(normal), confirme(reduit)] }),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    let cree = &c["codes"][0];
    assert_eq!(cree["code"], "ACT12345");
    assert_eq!(cree["activityId"], id);
    assert_eq!(cree["methods"], json!(["net_tax_rate", "flat_rate"]));
    assert_eq!(
        cree["inUse"], true,
        "cible de l'équivalence du code de vente"
    );
    assert_eq!(
        cree["equivalences"],
        json!([{ "method": "effective", "equivalentCodeId": tva }])
    );
    let act_red = c["codes"][1]["id"].as_i64().unwrap();
    let maj = c["updatedCodes"].as_array().unwrap();
    assert_eq!(maj.len(), 2, "une ligne par code de vente touché");
    let ligne = |code: i64| maj.iter().find(|m| m["id"] == code).unwrap();
    assert_eq!(ligne(tva)["version"], version_tva + 1);
    assert_eq!(
        ligne(tvared)["version"],
        version_red + 1,
        "deux méthodes, une version"
    );
    assert_eq!(
        ligne(tvared)["inUse"],
        true,
        "cible de l'équivalence effective"
    );
    assert_eq!(version_du_code(&pool, tvared).await, version_red + 1);
    assert_eq!(
        equivalences_du_code(&pool, tva).await,
        vec![
            ("flat_rate".to_string(), cree["id"].as_i64().unwrap()),
            ("net_tax_rate".to_string(), export),
        ],
        "l'équivalence antérieure est conservée"
    );
    assert_eq!(
        equivalences_du_code(&pool, tvared).await,
        vec![
            ("flat_rate".to_string(), act_red),
            ("net_tax_rate".to_string(), act_red),
        ]
    );
    assert_eq!(
        compter_audit(&pool, "vat_code.created").await,
        created_avant + 2
    );
    assert_eq!(
        compter_audit(&pool, "vat_code.updated").await,
        updated_avant + 2,
        "une entrée par code de vente touché"
    );
    let n_red: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'vat_code.updated' AND entity_id = ?",
    )
    .bind(tvared)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n_red, 1);
    let audit = dernier_audit(&pool, "vat_code.created").await;
    assert_eq!(audit["activity_id"], id, "{audit}");

    // Un `PUT` du code de vente parti de la version d'avant : `409`.
    let corps = json!({ "code": "TVARED", "label": "TVA réduite", "kind": "sale",
                        "rateCategory": "reduced", "methods": ["effective"],
                        "version": version_red });
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{tvared}"), &s.jwt, corps).await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");

    // La proposition relue : le code court est pris, les équivalences inverses
    // existent.
    let (_, p) = get(
        &app,
        &format!("/api/v1/vat-activities/{id}/code-proposal"),
        &s.jwt,
    )
    .await;
    assert_eq!(p["codes"][0]["codeTaken"], true);
    assert_eq!(p["codes"][1]["reverseEquivalences"], json!([]));
    assert_eq!(
        p["codes"][1]["existingEquivalences"],
        json!([{ "codeId": tvared, "method": "net_tax_rate" },
               { "codeId": tvared, "method": "flat_rate" }])
    );
}

/// AC-7 — refus de la confirmation, tout ou rien : `codes` vide ou de quatre
/// entrées, entrée refusée nommée `codes[i].…`, équivalence inverse déjà portée,
/// doublon, activité inactive ; rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_confirmation_refuse_tout_ou_rien(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    jeu_suisse(&app, &s.jwt).await;
    let r = creer(&app, &s.jwt, "12345", "Conseil").await;
    let id = r["activity"]["id"].as_i64().unwrap();
    let chemin = format!("/api/v1/vat-activities/{id}/codes");
    let proposes: Vec<Value> = r["codeProposal"]["codes"]
        .as_array()
        .unwrap()
        .iter()
        .map(confirme)
        .collect();
    // Revue de code P2 (L5) : un achat et une vente d'une autre juridiction, posés
    // en SQL, ne reçoivent pas l'équivalence inverse d'un code d'activité.
    let mut etrangers = Vec::new();
    for (code, kind, juridiction) in [("ACHAT", "purchase", "CH"), ("DEV", "sale", "DE")] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
             rate_category, valid_effective) VALUES (?, ?, ?, 'X', ?, ?, 'normal', TRUE) \
             RETURNING id",
        )
        .bind(s.id)
        .bind(juridiction)
        .bind(code)
        .bind(kind)
        .bind(if kind == "purchase" { Some(400) } else { None })
        .fetch_one(&pool)
        .await
        .unwrap();
        etrangers.push((
            id,
            if kind == "purchase" {
                "genre"
            } else {
                "juridiction"
            },
        ));
    }
    let codes = compter(&pool, "SELECT COUNT(*) FROM vat_codes").await;
    let eqs = compter(&pool, "SELECT COUNT(*) FROM vat_code_equivalences").await;
    let audit = compter(&pool, "SELECT COUNT(*) FROM audit_log").await;

    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": [] })).await;
    assert_validation(st, &r, "codes");
    let mut quatre = proposes.clone();
    quatre.push(proposes[0].clone());
    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": quatre })).await;
    assert_validation(st, &r, "codes");
    // Libellé de 129 caractères en entrée 1 : `codes[1].label`, l'entrée 0 annulée.
    let mut deux = vec![proposes[0].clone(), proposes[1].clone()];
    deux[1]["label"] = json!("x".repeat(129));
    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": deux })).await;
    assert_validation(st, &r, "codes[1].label");
    // Équivalence inverse vers un code qui la porte déjà (deux fois la même) :
    // `codes[1].reverseEquivalences[0]`.
    let mut deux = vec![proposes[0].clone(), proposes[1].clone()];
    deux[1]["reverseEquivalences"] = deux[0]["reverseEquivalences"].clone();
    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": deux })).await;
    assert_validation(st, &r, "codes[1].reverseEquivalences[0]");
    // Équivalence inverse vers un achat ou un code `DE` : refusée (L5).
    for (cible, motif) in &etrangers {
        let mut un = proposes[0].clone();
        un["reverseEquivalences"] = json!([{ "codeId": cible, "method": "net_tax_rate" }]);
        let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": [un] })).await;
        assert_validation(st, &r, "codes[0].reverseEquivalences[0]");
        assert!(erreur(&r).1.contains(motif), "{r}");
    }
    // Méthode `effective` d'une équivalence inverse : refusée.
    let mut un = proposes[0].clone();
    un["reverseEquivalences"][0]["method"] = json!("effective");
    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": [un] })).await;
    assert_validation(st, &r, "codes[0].reverseEquivalences[0]");
    // Story 86-4c (test 7, mutation M8) : refusée par le filtre de la méthode
    // (`impot_au_decompte`), non par un contrôle suivant sur la cible.
    assert!(erreur(&r).1.contains("net_tax_rate ou flat_rate"), "{r}");
    // Doublon de code : `409 VAT_CODE_DUPLICATE`, `details.code`.
    let mut dup = proposes[0].clone();
    dup["code"] = json!("TVA");
    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": [dup] })).await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_CODE_DUPLICATE"), "{r}");
    assert_eq!(r["error"]["details"]["code"], "TVA");
    // Catégorie inconnue : `codes[0].rateCategory`.
    let mut cat = proposes[0].clone();
    cat["rateCategory"] = json!("inconnue");
    let (st, r) = post(&app, &chemin, &s.jwt, json!({ "codes": [cat] })).await;
    assert_validation(st, &r, "codes[0].rateCategory");
    // Activité absente → `404`.
    let (st, r) = post(
        &app,
        "/api/v1/vat-activities/999999/codes",
        &s.jwt,
        json!({ "codes": [proposes[0].clone()] }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_codes").await,
        codes
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_code_equivalences").await,
        eqs
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM audit_log").await,
        audit
    );

    // Activité inactive : `400` `activityId`, rien d'écrit.
    let (st, _) = put(
        &app,
        &format!("/api/v1/vat-activities/{id}"),
        &s.jwt,
        json!({ "activityNumber": "12345", "label": "Conseil", "active": false, "version": 0 }),
    )
    .await;
    assert_eq!(st, 200);
    let (st, r) = post(
        &app,
        &chemin,
        &s.jwt,
        json!({ "codes": [proposes[0].clone()] }),
    )
    .await;
    assert_validation(st, &r, "activityId");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_codes").await,
        codes
    );
}

// ---------------------------------------------------------------------------
// RBAC, clés d'API, deux sociétés
// ---------------------------------------------------------------------------

/// AC-4 (C-1-8) — mutations Administrateur seul, fermées aux clés ; lectures à
/// tout rôle, clés `read` comprises.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles_d_api(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id = creer(&app, &s.jwt, "12345", "Conseil").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let comptable = create_user(&pool, "compta", Role::Comptable, s.id).await;
    let consult = create_user(&pool, "consult", Role::Consultation, s.id).await;
    let (_, cle_rw) =
        common::create_key_via_http(&app.client, &app.base_url, &s.jwt, "rw", "read-write").await;
    let (_, cle_ro) =
        common::create_key_via_http(&app.client, &app.base_url, &s.jwt, "ro", "read").await;
    let mutations: Vec<(reqwest::Method, String, Value)> = vec![
        (
            reqwest::Method::POST,
            "/api/v1/vat-activities".into(),
            json!({ "activityNumber": "23456", "label": "X" }),
        ),
        (
            reqwest::Method::PUT,
            format!("/api/v1/vat-activities/{id}"),
            json!({ "activityNumber": "12345", "label": "Y", "active": true, "version": 0 }),
        ),
        (
            reqwest::Method::DELETE,
            format!("/api/v1/vat-activities/{id}"),
            json!({ "version": 0 }),
        ),
        (
            reqwest::Method::POST,
            format!("/api/v1/vat-activities/{id}/codes"),
            json!({ "codes": [] }),
        ),
        (
            reqwest::Method::PUT,
            format!("/api/v1/vat-activities/{id}/net-rates/2025"),
            json!({ "method": "net_tax_rate", "rate": "1" }),
        ),
        (
            reqwest::Method::DELETE,
            format!("/api/v1/vat-activities/{id}/net-rates/2025"),
            json!({ "version": 0 }),
        ),
    ];
    for (jeton, attendu) in [
        (forge_jwt(comptable, "Comptable", s.id), None),
        (forge_jwt(consult, "Consultation", s.id), None),
        (cle_rw.clone(), Some("API_KEY_ADMIN_FORBIDDEN")),
        (cle_ro.clone(), None),
    ] {
        for (m, chemin, corps) in &mutations {
            let (st, r) = send(&app, m.clone(), chemin, &jeton, Some(corps.clone())).await;
            assert_eq!(st, 403, "{m} {chemin} : {r}");
            if let Some(code) = attendu {
                assert_eq!(erreur(&r).0, code, "{m} {chemin}");
            }
        }
    }
    let (_, a) = get(&app, &format!("/api/v1/vat-activities/{id}"), &s.jwt).await;
    assert_eq!(
        (a["label"].as_str(), a["version"].as_i64()),
        (Some("Conseil"), Some(0))
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_activities").await,
        1
    );
    for jeton in [
        forge_jwt(comptable, "Comptable", s.id),
        forge_jwt(consult, "Consultation", s.id),
        cle_rw,
        cle_ro,
    ] {
        for chemin in [
            "/api/v1/vat-activities".to_string(),
            format!("/api/v1/vat-activities/{id}"),
            format!("/api/v1/vat-activities/{id}/net-rates"),
            format!("/api/v1/vat-activities/{id}/code-proposal"),
        ] {
            let (st, r) = get(&app, &chemin, &jeton).await;
            assert_eq!(st, 200, "{chemin} : {r}");
        }
    }
}

/// AC-9 — deux sociétés : chaque route rend `404` (chemin) ou `400` (corps)
/// pour un identifiant de l'autre société, et rien n'est écrit chez elle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_societes_ne_se_voient_pas(pool: MySqlPool) {
    let (app, a) = montage(&pool).await;
    let b = societe(&pool, "Beta SA", "admin-b").await;
    jeu_suisse(&app, &a.jwt).await;
    jeu_suisse(&app, &b.jwt).await;
    let act_a = creer(&app, &a.jwt, "12345", "Conseil A").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let (st, _) = put(
        &app,
        &format!("/api/v1/vat-activities/{act_a}/net-rates/2025"),
        &a.jwt,
        json!({ "method": "net_tax_rate", "rate": "5" }),
    )
    .await;
    assert_eq!(st, 201);
    let act_b = creer(&app, &b.jwt, "12345", "Conseil B").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let audit = compter(&pool, "SELECT COUNT(*) FROM audit_log").await;
    let (_, l) = get(&app, "/api/v1/vat-activities", &b.jwt).await;
    assert_eq!(l.as_array().unwrap().len(), 1);
    assert_eq!(l[0]["id"], act_b);
    for chemin in [
        format!("/api/v1/vat-activities/{act_a}"),
        format!("/api/v1/vat-activities/{act_a}/net-rates"),
        format!("/api/v1/vat-activities/{act_a}/code-proposal"),
    ] {
        let (st, r) = get(&app, &chemin, &b.jwt).await;
        assert_eq!(
            (st, erreur(&r).0),
            (404, "VAT_ACTIVITY_NOT_FOUND"),
            "{chemin}"
        );
    }
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-activities/{act_a}"),
        &b.jwt,
        json!({ "activityNumber": "12345", "label": "Pris", "active": true, "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-activities/{act_a}/net-rates/2025"),
        &b.jwt,
        json!({ "method": "net_tax_rate", "rate": "1", "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-activities/{act_a}/net-rates/2025"),
        &b.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    let (st, r) = post(
        &app,
        &format!("/api/v1/vat-activities/{act_a}/codes"),
        &b.jwt,
        json!({ "codes": [{ "code": "X", "label": "X", "rateCategory": "normal" }] }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    // Corps : le code de vente de A comme cible d'une équivalence de B → `400`.
    let tva_a = id_du_code(&pool, a.id, "TVA").await;
    let (st, r) = post(
        &app,
        &format!("/api/v1/vat-activities/{act_b}/codes"),
        &b.jwt,
        json!({ "codes": [{ "code": "ACTB", "label": "B", "rateCategory": "normal",
                            "reverseEquivalences": [{ "codeId": tva_a, "method": "net_tax_rate" }] }] }),
    )
    .await;
    assert_validation(st, &r, "codes[0].reverseEquivalences[0]");
    let (st, r) = post(
        &app,
        &format!("/api/v1/vat-activities/{act_b}/codes"),
        &b.jwt,
        json!({ "codes": [{ "code": "ACTB", "label": "B", "rateCategory": "normal",
                            "equivalences": [{ "method": "effective", "equivalentCodeId": tva_a }] }] }),
    )
    .await;
    assert_validation(st, &r, "codes[0].equivalences[0]");
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM audit_log").await,
        audit
    );
    let (label, n): (String, i64) = sqlx::query_as(
        "SELECT a.label, (SELECT COUNT(*) FROM vat_net_rates r WHERE r.activity_id = a.id) \
         FROM vat_activities a WHERE a.id = ?",
    )
    .bind(act_a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((label.as_str(), n), ("Conseil A", 1));
}

/// Une activité de la société, employée par un code de la société (posé en SQL).
async fn employer(pool: &MySqlPool, company_id: i64, activity_id: i64, code: &str) {
    sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, activity_id) VALUES (?, ?, 'Emploi', 'sale', 'normal', FALSE, TRUE, ?)",
    )
    .bind(company_id)
    .bind(code)
    .bind(activity_id)
    .execute(pool)
    .await
    .unwrap();
}

/// AC-9-bis — la suppression bornée à la société courante : (1) B supprime
/// l'activité de A → `404` (version exacte ou fausse), rien de touché, aucun
/// audit ; (2) A l'emploie : le `404` ne devient pas `409` ; (3) l'emploi ne se
/// compte que dans la société courante ; (4) la version précède l'emploi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_suppression_bornee_a_la_societe(pool: MySqlPool) {
    let (app, a) = montage(&pool).await;
    let b = societe(&pool, "Beta SA", "admin-b").await;
    let act_a = creer(&app, &a.jwt, "12345", "Conseil A").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let (st, _) = put(
        &app,
        &format!("/api/v1/vat-activities/{act_a}/net-rates/2025"),
        &a.jwt,
        json!({ "method": "net_tax_rate", "rate": "5" }),
    )
    .await;
    assert_eq!(st, 201);
    let audit = compter(&pool, "SELECT COUNT(*) FROM audit_log").await;
    // (1)
    for version in [0, 7] {
        let (st, r) = delete(
            &app,
            &format!("/api/v1/vat-activities/{act_a}"),
            &b.jwt,
            json!({ "version": version }),
        )
        .await;
        assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    }
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_activities").await,
        1
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM vat_net_rates").await,
        1
    );
    assert_eq!(
        compter(&pool, "SELECT COUNT(*) FROM audit_log").await,
        audit
    );
    // (2)
    employer(&pool, a.id, act_a, "ACTA").await;
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-activities/{act_a}"),
        &b.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
    // (3) B supprime sa propre activité employée chez B → `409` ; une non
    // employée de B, alors que A en emploie une → `204`.
    let emp_b = creer(&app, &b.jwt, "12345", "Conseil B").await["activity"]["id"]
        .as_i64()
        .unwrap();
    employer(&pool, b.id, emp_b, "ACTB").await;
    let libre_b = creer(&app, &b.jwt, "23456", "Libre B").await["activity"]["id"]
        .as_i64()
        .unwrap();
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-activities/{emp_b}"),
        &b.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_ACTIVITY_IN_USE"), "{r}");
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-activities/{libre_b}"),
        &b.jwt,
        json!({ "version": 0 }),
    )
    .await;
    assert_eq!(st, 204);
    // (4) version fausse sur une activité employée → `409 OPTIMISTIC_LOCK_CONFLICT`.
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-activities/{emp_b}"),
        &b.jwt,
        json!({ "version": 5 }),
    )
    .await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
}
