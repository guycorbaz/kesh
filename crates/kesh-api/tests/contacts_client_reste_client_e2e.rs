//! Story 72-6a (#2083) — un client qui a des factures émises le reste, à la
//! frontière HTTP : le `409 CONTACT_CLIENT_HAS_INVOICES` de `PUT /contacts/{id}`
//! (AC 6, 7, 9, 10) et le décompte `clientInvoiceCount` des réponses (AC 8).
//!
//! Noms et montants inventés. Chaque test nomme la mutation qu'il attrape.
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::{ApiKeyScope, NewApiKey, NewCreditNote, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::{api_keys, contacts, credit_notes, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    async fn envoyer(
        &self,
        methode: reqwest::Method,
        token: &str,
        chemin: &str,
        corps: Option<Value>,
    ) -> (u16, Value) {
        let mut r = self
            .client
            .request(methode, format!("{}{chemin}", self.base_url))
            .bearer_auth(token);
        if let Some(c) = corps {
            r = r.json(&c);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }
    async fn get(&self, token: &str, chemin: &str) -> (u16, Value) {
        self.envoyer(reqwest::Method::GET, token, chemin, None)
            .await
    }
    async fn put(&self, token: &str, chemin: &str, corps: Value) -> (u16, Value) {
        self.envoyer(reqwest::Method::PUT, token, chemin, Some(corps))
            .await
    }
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

fn admin_jwt(s: &SeededCompany) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: s.admin_user_id.to_string(),
        role: "Admin".to_string(),
        company_id: s.company_id,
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

async fn cle_api(pool: &MySqlPool, s: &SeededCompany, scope: ApiKeyScope) -> String {
    let (token, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    api_keys::create_in_tx(
        &mut tx,
        NewApiKey {
            company_id: s.company_id,
            created_by_user_id: s.admin_user_id,
            name: "essai".into(),
            key_hash,
            scope,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    token
}

async fn contact(pool: &MySqlPool, s: &SeededCompany, nom: &str, is_client: bool) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewContact {
            company_id: s.company_id,
            contact_type: ContactType::Entreprise,
            name: nom.into(),
            first_name: None,
            last_name: None,
            is_client,
            is_supplier: false,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
            vat_number: None,
        },
    )
    .await
    .expect("contact")
    .id
}

async fn brouillon(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
    invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            company_id: s.company_id,
            contact_id,
            date: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            due_date: None,
            payment_terms: None,
            project_id: None,
            vat_rounding: Default::default(),
            reverse_charge: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100),
                vat_rate: Decimal::ZERO,
            }],
        },
    )
    .await
    .expect("facture")
    .0
    .id
}

async fn facture(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
    let id = brouillon(pool, s, contact_id).await;
    invoices::validate_invoice(pool, s.company_id, id, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("validation");
    id
}

async fn avoir(pool: &MySqlPool, s: &SeededCompany, invoice_id: i64) {
    credit_notes::create_credit_note(
        pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id,
            date: NaiveDate::from_ymd_opt(2026, 3, 12).unwrap(),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir");
}

async fn audits_maj(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'contact.updated' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Le corps complet d'un `PUT` ; `is_client` omis si `None`.
fn corps_put(nom: &str, is_client: Option<bool>, version: i64) -> Value {
    let mut v = json!({
        "contactType": "Entreprise",
        "name": nom,
        "isSupplier": false,
        "version": version,
    });
    if let Some(b) = is_client {
        v["isClient"] = json!(b);
    }
    v
}

/// AC 6, 10 — le refus rendu : 409, code, message du catalogue, `details`, rien
/// d'écrit, le contact lu ensuite est inchangé. (M11, M12.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac6_le_refus_rendu(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    facture(&pool, &s, c).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = admin_jwt(&s);
    let chemin = format!("/api/v1/contacts/{c}");
    let (_, avant) = app.get(&jwt, &chemin).await;
    let audits = audits_maj(&pool, c).await;

    let (st, b) = app
        .put(&jwt, &chemin, corps_put("Dupont SA", Some(false), 1))
        .await;
    assert_eq!(st, 409, "{b}");
    assert_eq!(b["error"]["code"], "CONTACT_CLIENT_HAS_INVOICES");
    assert_eq!(b["error"]["details"]["invoiceCount"], 1);
    assert_eq!(
        b["error"]["message"],
        "Ce contact a des factures émises : il reste client."
    );
    let (_, apres) = app.get(&jwt, &chemin).await;
    assert_eq!(apres["isClient"], true);
    assert_eq!(apres["version"], avant["version"]);
    assert_eq!(
        audits_maj(&pool, c).await,
        audits,
        "aucun audit écrit (AC 10)"
    );
}

/// AC 7 — le `PUT` qui omet `isClient` : remplacement complet, comportement documenté
/// au guide de l'API (§ « Modifier un contact »).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_put_sans_is_client(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = contact(&pool, &s, "Dupont SA", true).await;
    facture(&pool, &s, a).await;
    let libre = contact(&pool, &s, "Libre SA", true).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = admin_jwt(&s);

    let (st, b) = app
        .put(
            &jwt,
            &format!("/api/v1/contacts/{a}"),
            corps_put("Dupont SA", None, 1),
        )
        .await;
    assert_eq!(
        (st, b["error"]["code"].as_str()),
        (409, Some("CONTACT_CLIENT_HAS_INVOICES"))
    );

    // Le champ omis vaut `false` (remplacement complet) : comportement voulu,
    // documenté au guide de l'API (§ « Modifier un contact »).
    let (st, b) = app
        .put(
            &jwt,
            &format!("/api/v1/contacts/{libre}"),
            corps_put("Libre SA", None, 1),
        )
        .await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(b["isClient"], false);
    // AC 10 — une décoche acceptée écrit toujours son audit, before/after.
    let (isc_av, isc_ap): (bool, bool) = sqlx::query_as::<_, (String,)>(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = 'contact.updated' AND entity_id = ?",
    )
    .bind(libre)
    .fetch_one(&pool)
    .await
    .map(|(d,)| {
        let v: Value = serde_json::from_str(&d).unwrap();
        (
            v["before"]["isClient"].as_bool().unwrap(),
            v["after"]["isClient"].as_bool().unwrap(),
        )
    })
    .unwrap();
    assert!(isc_av && !isc_ap);
}

/// AC 8 — le décompte dans les cinq réponses (liste, fiche, création,
/// modification, archivage) ; deux factures émises, dont une annulée par avoir ;
/// un brouillon seul vaut 0. (M18.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_decompte_dans_les_reponses(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = contact(&pool, &s, "Aaa SA", true).await;
    let f = facture(&pool, &s, a).await;
    avoir(&pool, &s, f).await;
    facture(&pool, &s, a).await;
    let b = contact(&pool, &s, "Bbb SA", true).await;
    brouillon(&pool, &s, b).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = admin_jwt(&s);

    let (st, liste) = app.get(&jwt, "/api/v1/contacts").await;
    assert_eq!(st, 200, "{liste}");
    let items = liste["items"].as_array().unwrap();
    let n = |id: i64| {
        items
            .iter()
            .find(|c| c["id"] == id)
            .unwrap_or_else(|| panic!("{id} absent : {liste}"))["clientInvoiceCount"]
            .clone()
    };
    assert_eq!(n(a), 2);
    assert_eq!(n(b), 0);

    let (_, fiche) = app.get(&jwt, &format!("/api/v1/contacts/{a}")).await;
    assert_eq!(fiche["clientInvoiceCount"], 2);

    let (st, cree) = app
        .envoyer(
            reqwest::Method::POST,
            &jwt,
            "/api/v1/contacts",
            Some(json!({"contactType":"Entreprise","name":"Neuf SA","isClient":true})),
        )
        .await;
    assert_eq!(st, 201, "{cree}");
    assert_eq!(cree["clientInvoiceCount"], 0);

    let (st, modif) = app
        .put(&jwt, &format!("/api/v1/contacts/{a}"), {
            let mut c = corps_put("Aaa SA", Some(true), 1);
            c["phone"] = json!("+41 21 555 00 00");
            c
        })
        .await;
    assert_eq!(st, 200, "{modif}");
    assert_eq!(modif["clientInvoiceCount"], 2);

    let (st, arch) = app
        .put(
            &jwt,
            &format!("/api/v1/contacts/{b}/archive"),
            json!({"version": 1}),
        )
        .await;
    assert_eq!(st, 200, "{arch}");
    assert_eq!(arch["clientInvoiceCount"], 0);
}

/// AC 9 — une clé `read-write` rend le même 409 ; une clé `read` garde son 403.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_api_externe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    facture(&pool, &s, c).await;
    let rw = cle_api(&pool, &s, ApiKeyScope::ReadWrite).await;
    let ro = cle_api(&pool, &s, ApiKeyScope::Read).await;
    let app = spawn_app(pool.clone()).await;
    let chemin = format!("/api/v1/contacts/{c}");

    let (st, b) = app
        .put(&rw, &chemin, corps_put("Dupont SA", Some(false), 1))
        .await;
    assert_eq!(st, 409, "{b}");
    assert_eq!(b["error"]["code"], "CONTACT_CLIENT_HAS_INVOICES");
    assert_eq!(b["error"]["details"]["invoiceCount"], 1);

    let (st, _) = app
        .put(&ro, &chemin, corps_put("Dupont SA", Some(false), 1))
        .await;
    assert_eq!(st, 403);
}

// ---------------------------------------------------------------------------
// Story 72-6b (#2083) — valider une facture pose le rôle « client » (AC 4).
// ---------------------------------------------------------------------------

/// AC 4 — la validation d'une facture d'un contact non client : `200`,
/// `contactMarkedClient: true`, le contact devient client (`clientInvoiceCount`
/// 1), et sa décoche est refusée (chaîne complète avec la 72-6a). (M9.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_validation_pose_le_role_et_le_dit(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f = brouillon(&pool, &s, c).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = admin_jwt(&s);

    let (st, b) = app
        .envoyer(
            reqwest::Method::POST,
            &jwt,
            &format!("/api/v1/invoices/{f}/validate"),
            None,
        )
        .await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(b["contactMarkedClient"], true);

    let (_, fiche) = app.get(&jwt, &format!("/api/v1/contacts/{c}")).await;
    assert_eq!(fiche["isClient"], true);
    assert_eq!(fiche["clientInvoiceCount"], 1);

    let (st, b) = app
        .put(
            &jwt,
            &format!("/api/v1/contacts/{c}"),
            corps_put(
                "Fournisseur SA",
                Some(false),
                fiche["version"].as_i64().unwrap(),
            ),
        )
        .await;
    assert_eq!(st, 409, "{b}");
    assert_eq!(b["error"]["code"], "CONTACT_CLIENT_HAS_INVOICES");

    // Le champ n'existe que dans la réponse de la validation.
    let (_, lue) = app.get(&jwt, &format!("/api/v1/invoices/{f}")).await;
    assert!(lue.get("contactMarkedClient").is_none(), "{lue}");
    let (st, undo) = app
        .envoyer(
            reqwest::Method::POST,
            &jwt,
            &format!("/api/v1/invoices/{f}/unvalidate"),
            Some(json!({"version": lue["version"]})),
        )
        .await;
    assert_eq!(st, 200, "{undo}");
    assert!(undo.get("contactMarkedClient").is_none(), "{undo}");
}

/// AC 4 — un contact déjà client : `contactMarkedClient: false`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_contact_deja_client_rend_false(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Client SA", true).await;
    let f = brouillon(&pool, &s, c).await;
    let app = spawn_app(pool.clone()).await;
    let (st, b) = app
        .envoyer(
            reqwest::Method::POST,
            &admin_jwt(&s),
            &format!("/api/v1/invoices/{f}/validate"),
            None,
        )
        .await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(b["contactMarkedClient"], false);
}

/// AC 4 — une clé `read-write` obtient la même réponse et la même pose, l'audit
/// attribué à la clé (`actor_type = api_key`, la clé nommée) et à son créateur
/// (Story 110-2, #431) ; une clé `read` garde son `403`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_api_externe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f = brouillon(&pool, &s, c).await;
    let rw = cle_api(&pool, &s, ApiKeyScope::ReadWrite).await;
    let ro = cle_api(&pool, &s, ApiKeyScope::Read).await;
    let app = spawn_app(pool.clone()).await;
    let chemin = format!("/api/v1/invoices/{f}/validate");

    let (st, _) = app.envoyer(reqwest::Method::POST, &ro, &chemin, None).await;
    assert_eq!(st, 403);

    let (st, b) = app.envoyer(reqwest::Method::POST, &rw, &chemin, None).await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(b["contactMarkedClient"], true);
    let (acteur, user, cle): (String, Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT actor_type, user_id, actor_api_key_id FROM audit_log \
         WHERE action = 'contact.updated' AND entity_id = ?",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(acteur, "api_key");
    assert_eq!(user, Some(s.admin_user_id));
    let id_rw: i64 = sqlx::query_scalar("SELECT id FROM api_keys WHERE scope = 'read-write'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cle, Some(id_rw), "la clé qui valide est nommée");
}
