//! Story 80-6, lot B (refs #223) — le réglage « Gérer des loyers et des baux » par la route
//! `PUT /api/v1/companies/current/leases-settings`, et sa lecture dans
//! `GET /api/v1/companies/current` (AC-7 à AC-9, AC-16).

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use reqwest::Method;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";
const ROUTE: &str = "/api/v1/companies/current/leases-settings";
const SOCIETE: &str = "/api/v1/companies/current";

// ============================================================
// Harnais (patron currency_settings_e2e.rs)
// ============================================================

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

struct Ctx {
    app: TestApp,
    /// Jeton de l'Administrateur.
    admin: String,
    s: SeededCompany,
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let s = seed_accounting_company(pool).await.unwrap();
    let app = spawn_app(pool.clone()).await;
    let admin = forge_jwt(s.admin_user_id, "Admin", s.company_id);
    Ctx { app, admin, s }
}

/// Un utilisateur du rôle donné, et son jeton.
async fn jeton_du_role(pool: &MySqlPool, ctx: &Ctx, role: &str) -> String {
    let id = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES (?, ?, ?, TRUE, ?)",
    )
    .bind(format!("u-{role}"))
    .bind(kesh_db::test_fixtures::ADMIN_PASSWORD_HASH)
    .bind(role)
    .bind(ctx.s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    forge_jwt(id, role, ctx.s.company_id)
}

async fn appeler(
    ctx: &Ctx,
    jeton: &str,
    methode: Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut requete = ctx
        .app
        .client
        .request(methode, ctx.app.url(chemin))
        .bearer_auth(jeton);
    if let Some(corps) = corps {
        requete = requete.json(&corps);
    }
    let resp = requete.send().await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// La société lue par la route, avec ce jeton.
async fn societe(ctx: &Ctx, jeton: &str) -> Value {
    let (status, body) = appeler(ctx, jeton, Method::GET, SOCIETE, None).await;
    assert_eq!(status, 200, "{body}");
    body["company"].clone()
}

/// `PUT` du réglage à la version courante.
async fn regler(ctx: &Ctx, jeton: &str, valeur: bool) -> (u16, Value) {
    let version = societe(ctx, &ctx.admin).await["version"].clone();
    appeler(
        ctx,
        jeton,
        Method::PUT,
        ROUTE,
        Some(json!({ "managesLeases": valeur, "version": version })),
    )
    .await
}

async fn audits(pool: &MySqlPool) -> Vec<(i64, i64, Value)> {
    let lignes: Vec<(i64, i64, Vec<u8>)> = sqlx::query_as(
        "SELECT user_id, entity_id, details_json FROM audit_log \
         WHERE action = 'company.updated' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(u, e, d)| (u, e, serde_json::from_slice(&d).unwrap()))
        .collect()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn administrateur_coche_et_relit(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    assert_eq!(societe(&ctx, &ctx.admin).await["managesLeases"], false);
    let (status, body) = regler(&ctx, &ctx.admin, true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["managesLeases"], true, "la réponse est la société");
    assert_eq!(body["id"], ctx.s.company_id);
    let relue = societe(&ctx, &ctx.admin).await;
    assert_eq!(relue["managesLeases"], true);
    assert_eq!(relue["version"], body["version"]);
    let (status, body) = regler(&ctx, &ctx.admin, false).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(societe(&ctx, &ctx.admin).await["managesLeases"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn consultation_et_cle_de_lecture_lisent_le_reglage(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (status, body) = regler(&ctx, &ctx.admin, true).await;
    assert_eq!(status, 200, "{body}");
    let consultation = jeton_du_role(&pool, &ctx, "Consultation").await;
    assert_eq!(societe(&ctx, &consultation).await["managesLeases"], true);

    let (status, cle) = appeler(
        &ctx,
        &ctx.admin,
        Method::POST,
        "/api/v1/settings/api-keys",
        Some(json!({ "name": "lecture", "scope": "read" })),
    )
    .await;
    assert_eq!(status, 201, "{cle}");
    let cle = cle["key"].as_str().unwrap().to_string();
    assert_eq!(societe(&ctx, &cle).await["managesLeases"], true);
}

/// La version se juge avant la valeur : périmée, elle est refusée même pour la valeur en place.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn version_perimee_rend_409(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let version = societe(&ctx, &ctx.admin).await["version"].as_i64().unwrap();
    for valeur in [true, false] {
        let (status, body) = appeler(
            &ctx,
            &ctx.admin,
            Method::PUT,
            ROUTE,
            Some(json!({ "managesLeases": valeur, "version": version + 1 })),
        )
        .await;
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["error"]["code"], "OPTIMISTIC_LOCK_CONFLICT", "{body}");
    }
    assert_eq!(societe(&ctx, &ctx.admin).await["managesLeases"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn comptable_et_consultation_recoivent_403(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for role in ["Comptable", "Consultation"] {
        let jeton = jeton_du_role(&pool, &ctx, role).await;
        let (status, body) = regler(&ctx, &jeton, true).await;
        assert_eq!(status, 403, "{role} : {body}");
    }
    assert_eq!(societe(&ctx, &ctx.admin).await["managesLeases"], false);
    assert!(audits(&pool).await.is_empty());
}

/// Les deux champs sont exigés ; tout corps mal formé rend `400 VALIDATION_ERROR`, jamais le
/// `422` d'Axum.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn corps_incomplet_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let version = societe(&ctx, &ctx.admin).await["version"].clone();
    for corps in [
        json!({}),
        json!({ "managesLeases": true }),
        json!({ "version": version }),
        json!({ "managesLeases": null, "version": version }),
        json!({ "managesLeases": "true", "version": version }),
        json!({ "managesLeases": true, "version": "1" }),
    ] {
        let (status, body) =
            appeler(&ctx, &ctx.admin, Method::PUT, ROUTE, Some(corps.clone())).await;
        assert_eq!(status, 400, "{corps} : {body}");
        assert_eq!(
            body["error"]["code"], "VALIDATION_ERROR",
            "{corps} : {body}"
        );
    }
    assert_eq!(societe(&ctx, &ctx.admin).await["managesLeases"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_avant_et_apres(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for valeur in [true, true, false] {
        let (status, body) = regler(&ctx, &ctx.admin, valeur).await;
        assert_eq!(status, 200, "{body}");
    }
    let qui = (ctx.s.admin_user_id, ctx.s.company_id);
    assert_eq!(
        audits(&pool).await,
        vec![
            (
                qui.0,
                qui.1,
                json!({ "before": { "managesLeases": false }, "after": { "managesLeases": true } })
            ),
            (
                qui.0,
                qui.1,
                json!({ "before": { "managesLeases": true }, "after": { "managesLeases": false } })
            ),
        ],
        "la valeur renvoyée à l'identique n'a rien écrit"
    );
}

/// AC-16 (C3) — la case décide d'un menu, non d'un droit : décochée, les routes des baux et
/// des immeubles répondent comme avant, en lecture et en écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_routes_des_baux_repondent_case_decochee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    assert_eq!(societe(&ctx, &ctx.admin).await["managesLeases"], false);
    for chemin in ["/api/v1/leases", "/api/v1/buildings"] {
        let (status, body) = appeler(&ctx, &ctx.admin, Method::GET, chemin, None).await;
        assert_eq!(status, 200, "{chemin} : {body}");
    }
    let (status, body) = appeler(
        &ctx,
        &ctx.admin,
        Method::POST,
        "/api/v1/buildings",
        Some(json!({ "name": "Immeuble des Tilleuls", "address": null })),
    )
    .await;
    assert_eq!(status, 201, "{body}");
}
