//! Réactiver un contact archivé (#2304) : `PUT /api/v1/contacts/{id}/reactivate`,
//! à la frontière HTTP (AC-1, AC-2, AC-3, AC-6, AC-7).
//!
//! Noms et montants inventés. Les états se construisent par les routes ; seuls la
//! société, les utilisateurs et les clés viennent des dépôts.
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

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
use kesh_db::entities::{ApiKeyScope, NewApiKey, NewUser, Role};
use kesh_db::repositories::{api_keys, users};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use reqwest::Method;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

struct Ctx {
    base_url: String,
    client: reqwest::Client,
    seeded: SeededCompany,
    admin: String,
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

fn jeton(user_id: i64, role: &str, company_id: i64) -> String {
    let now = Utc::now().timestamp();
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &Claims {
            sub: user_id.to_string(),
            role: role.to_string(),
            company_id,
            iat: now,
            exp: now + 3600,
        },
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.unwrap();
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
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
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
    Ctx {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
        admin: jeton(seeded.admin_user_id, "Admin", seeded.company_id),
        seeded,
    }
}

impl Ctx {
    async fn envoie(&self, token: &str, method: Method, path: &str, body: Value) -> (u16, Value) {
        let mut req = self
            .client
            .request(method, format!("{}{path}", self.base_url))
            .bearer_auth(token);
        if !body.is_null() {
            req = req.json(&body);
        }
        let resp = req.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn ok(&self, method: Method, path: &str, body: Value) -> Value {
        let (status, corps) = self.envoie(&self.admin, method.clone(), path, body).await;
        assert!(
            (200..300).contains(&status),
            "{method} {path} : {status} {corps}"
        );
        corps
    }

    async fn contact(&self, name: &str, extra: Value) -> Value {
        let mut body = json!({
            "contactType": "Entreprise", "name": name, "isClient": true, "isSupplier": false,
        });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        self.ok(Method::POST, "/api/v1/contacts", body).await
    }

    async fn archive(&self, c: &Value) -> Value {
        self.ok(
            Method::PUT,
            &format!("/api/v1/contacts/{}/archive", c["id"]),
            json!({ "version": c["version"] }),
        )
        .await
    }

    /// `PUT …/reactivate` sous `token`, à la version de `c`.
    async fn reactive(&self, token: &str, c: &Value) -> (u16, Value) {
        self.envoie(
            token,
            Method::PUT,
            &format!("/api/v1/contacts/{}/reactivate", c["id"]),
            json!({ "version": c["version"] }),
        )
        .await
    }

    async fn relit(&self, c: &Value) -> Value {
        self.ok(
            Method::GET,
            &format!("/api/v1/contacts/{}", c["id"]),
            Value::Null,
        )
        .await
    }

    fn facture(&self, contact: &Value) -> Value {
        json!({
            "contactId": contact["id"],
            "date": common::jour::jours_avant(60),
            "lines": [{
                "description": "Prestation", "quantity": "1", "unitPrice": "100.00", "vatRate": "0",
            }],
        })
    }
}

async fn reactivations_auditees(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'contact.reactivated'")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-1, AC-2 — une facture est refusée à l'archivé, acceptée au réactivé ; l'IDE,
/// les personnes de contact et le nombre de factures émises sont ceux d'avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivated_contact_accepts_an_invoice_again(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx
        .contact("Atelier Exemple", json!({ "ideNumber": "CHE109322551" }))
        .await;
    let personnes = format!("/api/v1/contacts/{}/persons", c["id"]);
    ctx.ok(
        Method::POST,
        &personnes,
        json!({ "firstName": "Camille", "lastName": "Exemple" }),
    )
    .await;
    let personnes_avant = ctx.ok(Method::GET, &personnes, Value::Null).await;
    let f = ctx
        .ok(Method::POST, "/api/v1/invoices", ctx.facture(&c))
        .await;
    ctx.ok(
        Method::POST,
        &format!("/api/v1/invoices/{}/validate", f["id"]),
        json!({}),
    )
    .await;

    let archive = ctx.archive(&ctx.relit(&c).await).await;
    assert_eq!(archive["active"], false);
    let (status, corps) = ctx
        .envoie(
            &ctx.admin,
            Method::POST,
            "/api/v1/invoices",
            ctx.facture(&c),
        )
        .await;
    assert_eq!(status, 400, "archivé : facture refusée ({corps})");

    let (status, back) = ctx.reactive(&ctx.admin, &archive).await;
    assert_eq!(status, 200, "{back}");
    assert_eq!(back["active"], true);
    assert_eq!(
        back["version"].as_i64(),
        archive["version"].as_i64().map(|v| v + 1)
    );
    assert_eq!(back["ideNumber"], "CHE109322551");
    assert_eq!(back["clientInvoiceCount"], 1, "comme les autres réponses");
    assert_eq!(reactivations_auditees(&pool).await, 1);
    assert_eq!(
        ctx.ok(Method::GET, &personnes, Value::Null).await,
        personnes_avant
    );
    ctx.ok(Method::POST, "/api/v1/invoices", ctx.facture(&c))
        .await;
}

/// AC-3 — le refus porte le porteur du numéro, dans le message et dans `details` ;
/// rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivate_conflict_carries_the_holder_in_details(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let ancien = ctx
        .contact("Ancien Exemple", json!({ "clientNumber": "CLI-7" }))
        .await;
    let archive = ctx.archive(&ancien).await;
    let porteur = ctx
        .contact("Porteur Exemple", json!({ "clientNumber": "cli-7" }))
        .await;

    let (status, corps) = ctx.reactive(&ctx.admin, &archive).await;
    assert_eq!(status, 409, "{corps}");
    assert_eq!(corps["error"]["code"], "CLIENT_NUMBER_ALREADY_EXISTS");
    assert_eq!(
        corps["error"]["details"],
        json!({
            "contactId": porteur["id"], "contactName": "Porteur Exemple", "clientNumber": "cli-7",
        })
    );
    let message = corps["error"]["message"].as_str().unwrap();
    assert!(message.contains("Porteur Exemple"), "{message}");
    assert!(message.contains("cli-7"), "{message}");

    let apres = ctx.relit(&ancien).await;
    assert_eq!(apres["active"], false);
    assert_eq!(apres["version"], archive["version"]);
    assert_eq!(reactivations_auditees(&pool).await, 0);
}

/// AC-6 à la frontière HTTP : version périmée, puis no-op à la bonne version.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivate_refuses_a_stale_version_and_accepts_the_no_op(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let archive = ctx
        .archive(&ctx.contact("Version Exemple", json!({})).await)
        .await;
    let (status, back) = ctx.reactive(&ctx.admin, &archive).await;
    assert_eq!(status, 200, "{back}");

    let (status, corps) = ctx.reactive(&ctx.admin, &archive).await;
    assert_eq!(status, 409, "{corps}");
    assert_eq!(corps["error"]["code"], "OPTIMISTIC_LOCK_CONFLICT");
    let (status, encore) = ctx.reactive(&ctx.admin, &back).await;
    assert_eq!(status, 200, "{encore}");
    assert_eq!(encore["version"], back["version"]);
    assert_eq!(reactivations_auditees(&pool).await, 1);
}

/// AC-7 — Consultation et clé `read` : `403` ; Comptable et clé `read-write` : `200`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivate_requires_accountant_and_write_key(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let company_id = ctx.seeded.company_id;
    let mut jetons = Vec::new();
    for (nom, role, texte) in [
        ("lecteur", Role::Consultation, "Consultation"),
        ("comptable", Role::Comptable, "Comptable"),
    ] {
        let u = users::create(
            &pool,
            NewUser {
                username: nom.into(),
                password_hash: hash_password("password-12345").unwrap(),
                role,
                active: true,
                company_id,
                email: None,
            },
        )
        .await
        .unwrap();
        jetons.push(jeton(u.id, texte, company_id));
    }
    for scope in [ApiKeyScope::Read, ApiKeyScope::ReadWrite] {
        let (token, key_hash) = kesh_api::auth::api_key::generate_pat();
        let mut tx = pool.begin().await.unwrap();
        api_keys::create_in_tx(
            &mut tx,
            NewApiKey {
                company_id,
                created_by_user_id: ctx.seeded.admin_user_id,
                name: "essai".into(),
                key_hash,
                scope,
                expires_at: None,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        jetons.push(token);
    }

    for (jeton, attendu, qui) in [
        (&jetons[0], 403, "Consultation"),
        (&jetons[2], 403, "clé read"),
        (&jetons[1], 200, "Comptable"),
        (&jetons[3], 200, "clé read-write"),
    ] {
        let archive = ctx.archive(&ctx.contact(qui, json!({})).await).await;
        let (status, corps) = ctx.reactive(jeton, &archive).await;
        assert_eq!(status, attendu, "{qui} : {corps}");
        assert_eq!(
            ctx.relit(&archive).await["active"],
            attendu == 200,
            "{qui} : état du contact"
        );
    }
}

/// AC-7 — contact absent, ou d'une autre société : `404`, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivate_is_scoped_to_the_company(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let archive = ctx
        .archive(&ctx.contact("Ici Exemple", json!({})).await)
        .await;
    let autre = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre Exemple', 'Rue Test 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let u = users::create(
        &pool,
        NewUser {
            username: "ailleurs".into(),
            password_hash: hash_password("password-12345").unwrap(),
            role: Role::Admin,
            active: true,
            company_id: autre,
            email: None,
        },
    )
    .await
    .unwrap();

    let (status, corps) = ctx.reactive(&jeton(u.id, "Admin", autre), &archive).await;
    assert_eq!(status, 404, "{corps}");
    assert_eq!(corps["error"]["code"], "NOT_FOUND");
    let (status, _) = ctx
        .reactive(&ctx.admin, &json!({ "id": 999_999, "version": 1 }))
        .await;
    assert_eq!(status, 404);
    assert_eq!(ctx.relit(&archive).await["active"], false);
    assert_eq!(reactivations_auditees(&pool).await, 0);
}
