//! End-to-end HTTP — Story 70-1a (#1832, au service de #223) : prix datés et
//! type de produit.
//!
//! Couvre, au niveau des routes :
//! - **F8** : `GET /api/v1/products?priceDate=` et `GET /api/v1/products/{id}?priceDate=`
//!   rendent le prix **en vigueur** à la date demandée, et l'écho `priceDate` ;
//! - **F4** : ajout et retrait d'un prix daté, leurs refus (date déjà portée,
//!   dernière entrée, produit archivé, `version` périmée ou absente, `priceId`
//!   d'un autre produit de la société) ;
//! - **F5** : un prix changé par `PUT` vaut à partir d'**aujourd'hui** (horloge
//!   de l'état, arrêtée sur un jour différent du jour réel) ;
//! - **F7** : `productType` à la création et au `PUT`, code inconnu refusé,
//!   `GET /api/v1/product-types` ;
//! - **F6** : une facture émise — et un brouillon — ne changent jamais quand
//!   l'historique des prix change (AC-9).

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use chrono::{NaiveDate, TimeDelta, TimeZone, Utc};
use kesh_api::config::Config;
use kesh_api::mail::MockMailer;
use kesh_api::middleware::rate_limit::RateLimiter;
use kesh_api::{AppState, build_router};
use kesh_core::horloge::HorlogeFixe;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::invoice::{Invoice, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::{bank_accounts, contacts, invoices};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";

/// Le « aujourd'hui » de ces tests : un jour **différent** du jour réel, pour
/// qu'une date tirée de `created_at` (posé par la base, à l'heure réelle) ne
/// puisse pas passer pour celle de l'horloge (mutation M11).
fn aujourd_hui() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
}

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    token: String,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn get(&self, path: &str) -> reqwest::Response {
        self.client
            .get(self.url(path))
            .bearer_auth(&self.token)
            .send()
            .await
            .unwrap()
    }

    async fn post(&self, path: &str, body: Value) -> reqwest::Response {
        self.client
            .post(self.url(path))
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    async fn put(&self, path: &str, body: Value) -> reqwest::Response {
        self.client
            .put(self.url(path))
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    async fn delete(&self, path: &str) -> reqwest::Response {
        self.client
            .delete(self.url(path))
            .bearer_auth(&self.token)
            .send()
            .await
            .unwrap()
    }
}

fn load_i18n() -> Arc<kesh_i18n::I18nBundle> {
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

fn unique_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kesh-701-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Serveur de test, horloge arrêtée sur [`aujourd_hui`] à midi (UTC, donc
/// le même jour à Zurich), connecté en `admin`.
async fn spawn_app(pool: MySqlPool) -> TestApp {
    let mut config = Config::from_fields_for_test(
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
    );
    config.documents_dir = unique_dir().to_string_lossy().to_string();
    let rate_limiter = RateLimiter::new(&config);
    let i18n = load_i18n();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let midi = Utc.from_utc_datetime(&aujourd_hui().and_hms_opt(12, 0, 0).unwrap());

    let state = AppState {
        pool,
        rate_limiter_password_change: Arc::new(RateLimiter::new(&config)),
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        rate_limiter_recovery: Arc::new(kesh_api::build_recovery_rate_limiter()),
        rate_limiter_send_email: Arc::new(RateLimiter::with_thresholds(
            100,
            Duration::from_secs(15 * 60),
            Duration::from_secs(15 * 60),
        )),
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        i18n,
        users_exist: Arc::new(AtomicBool::new(true)),
        mailer: Arc::new(MockMailer::new()),
        smtp_ready: true,
        test_mock_mailer: None,
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: Arc::new(HorlogeFixe(midi)),
        rate_source: Arc::new(kesh_api::exchange_rates::MockRateSource::new()),
        rate_fetch_lock: Arc::new(tokio::sync::Mutex::new(())),
        rate_fetch_memo: Arc::default(),
        rate_login_trigger: Arc::new(std::sync::Mutex::new(Some(std::time::Instant::now()))),
        test_rate_source: None,
        provider_downloads: Default::default(),
    };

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

    let client = reqwest::Client::new();
    let resp = client
        .post(format!("http://{addr}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "login admin");
    let body: Value = resp.json().await.unwrap();
    TestApp {
        base_url: format!("http://{addr}"),
        client,
        token: body["accessToken"].as_str().unwrap().to_string(),
    }
}

async fn error_code(resp: reqwest::Response) -> String {
    let body: Value = resp.json().await.unwrap();
    body["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// Crée un article à 100.00 (TVA 8.10) ; rend son corps.
async fn create_product(app: &TestApp, name: &str) -> Value {
    let resp = app
        .post(
            "/api/v1/products",
            json!({ "name": name, "unitPrice": "100.00", "vatRate": "8.10" }),
        )
        .await;
    assert_eq!(resp.status(), 201, "création de {name}");
    resp.json().await.unwrap()
}

/// Ajoute un prix daté ; rend la réponse brute.
async fn add_price(
    app: &TestApp,
    id: i64,
    version: i64,
    valid_from: &str,
    price: &str,
) -> reqwest::Response {
    app.post(
        &format!("/api/v1/products/{id}/prices"),
        json!({ "validFrom": valid_from, "unitPrice": price, "version": version }),
    )
    .await
}

/// Ajoute un prix daté qui doit réussir ; rend le produit relu.
async fn add_price_ok(
    app: &TestApp,
    id: i64,
    version: i64,
    valid_from: &str,
    price: &str,
) -> Value {
    let resp = add_price(app, id, version, valid_from, price).await;
    assert_eq!(resp.status(), 201, "ajout du prix {price} au {valid_from}");
    resp.json().await.unwrap()
}

/// L'historique `[(validFrom, unitPrice, id)]`.
async fn prices(app: &TestApp, id: i64) -> Vec<(String, String, i64)> {
    let resp = app.get(&format!("/api/v1/products/{id}/prices")).await;
    assert_eq!(resp.status(), 200, "historique des prix");
    let body: Vec<Value> = resp.json().await.unwrap();
    body.iter()
        .map(|e| {
            (
                e["validFrom"].as_str().unwrap().to_string(),
                e["unitPrice"].as_str().unwrap().to_string(),
                e["id"].as_i64().unwrap(),
            )
        })
        .collect()
}

fn dates_et_prix(h: &[(String, String, i64)]) -> Vec<(&str, &str)> {
    h.iter().map(|(d, p, _)| (d.as_str(), p.as_str())).collect()
}

/// **AC-12, cas d'API rouge d'abord** (mutation M13) : la liste rend, à
/// `priceDate=2027-03-01`, le prix daté du 2027-02-01.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn liste_au_prix_de_price_date(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;
    let p = create_product(&app, "Loyer atelier").await;
    let id = p["id"].as_i64().unwrap();
    let p = add_price_ok(
        &app,
        id,
        p["version"].as_i64().unwrap(),
        "2027-02-01",
        "200.00",
    )
    .await;
    add_price_ok(
        &app,
        id,
        p["version"].as_i64().unwrap(),
        "2027-04-01",
        "300.00",
    )
    .await;

    let resp = app.get("/api/v1/products?priceDate=2027-03-01").await;
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let item = &body["items"][0];
    assert_eq!(item["unitPrice"], "200.0000", "prix daté du 2027-02-01");
    assert_eq!(item["priceDate"], "2027-03-01", "la date demandée, en écho");
    assert_eq!(item["productType"], "other");

    // Sans `priceDate` : le prix du jour, et le jour de l'horloge en écho.
    let body: Value = app.get("/api/v1/products").await.json().await.unwrap();
    assert_eq!(body["items"][0]["unitPrice"], "100.0000");
    assert_eq!(body["items"][0]["priceDate"], "2026-06-15");

    // La fiche fait de même ; avant la première entrée, le premier prix (DP4).
    let one: Value = app
        .get(&format!("/api/v1/products/{id}?priceDate=2027-04-01"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(one["unitPrice"], "300.0000", "une entrée vaut dès sa date");
    let one: Value = app
        .get(&format!("/api/v1/products/{id}?priceDate=2020-01-01"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(
        one["unitPrice"], "100.0000",
        "avant la première entrée : le premier prix"
    );
}

/// F4 : l'historique est trié, chaque geste fait monter la `version`, le retrait
/// rend le produit relu au jour.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn historique_ajout_et_retrait(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;
    let p = create_product(&app, "Abonnement").await;
    let id = p["id"].as_i64().unwrap();
    assert_eq!(p["version"], 1);
    let p = add_price_ok(&app, id, 1, "2027-04-01", "300.00").await;
    assert_eq!(p["version"], 2);
    assert_eq!(p["unitPrice"], "100.0000", "le produit est relu au jour");
    let p = add_price_ok(&app, id, 2, "2026-01-01", "90.00").await;
    assert_eq!(p["version"], 3);

    let h = prices(&app, id).await;
    assert_eq!(
        dates_et_prix(&h),
        vec![
            ("2026-01-01", "90.0000"),
            ("2026-06-15", "100.0000"),
            ("2027-04-01", "300.0000"),
        ],
        "trié par date croissante ; la création date sa première entrée du jour"
    );

    let resp = app
        .delete(&format!(
            "/api/v1/products/{id}/prices/{}?version=3",
            h[2].2
        ))
        .await;
    assert_eq!(resp.status(), 200);
    let p: Value = resp.json().await.unwrap();
    assert_eq!(p["version"], 4);
    assert_eq!(p["unitPrice"], "100.0000");
    assert_eq!(prices(&app, id).await.len(), 2);
}

/// F4 : une date déjà portée → 409 `PRODUCT_PRICE_DATE_TAKEN` ; la dernière
/// entrée n'est pas retirable → 409 `PRODUCT_PRICE_LAST_ENTRY` (mutation M5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_date_portee_et_derniere_entree(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;
    let p = create_product(&app, "Cotisation").await;
    let id = p["id"].as_i64().unwrap();

    let resp = add_price(&app, id, 1, "2026-06-15", "120.00").await;
    assert_eq!(resp.status(), 409);
    assert_eq!(error_code(resp).await, "PRODUCT_PRICE_DATE_TAKEN");

    let h = prices(&app, id).await;
    assert_eq!(h.len(), 1);
    let resp = app
        .delete(&format!(
            "/api/v1/products/{id}/prices/{}?version=1",
            h[0].2
        ))
        .await;
    assert_eq!(resp.status(), 409);
    assert_eq!(error_code(resp).await, "PRODUCT_PRICE_LAST_ENTRY");
    assert_eq!(prices(&app, id).await.len(), 1, "l'entrée est restée");
}

/// Un `priceId` d'un **autre** produit de la même société, ou inexistant →
/// 404 (mutation M10b).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn price_id_d_un_autre_produit_404(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;
    let a = create_product(&app, "Article A").await;
    let b = create_product(&app, "Article B").await;
    let a_id = a["id"].as_i64().unwrap();
    let b_id = b["id"].as_i64().unwrap();
    add_price_ok(&app, a_id, 1, "2027-01-01", "110.00").await;
    add_price_ok(&app, b_id, 1, "2027-01-01", "120.00").await;
    let prix_de_b = prices(&app, b_id).await;

    let resp = app
        .delete(&format!(
            "/api/v1/products/{a_id}/prices/{}?version=2",
            prix_de_b[1].2
        ))
        .await;
    assert_eq!(
        resp.status(),
        404,
        "le prix d'un autre produit n'est pas à lui"
    );
    assert_eq!(
        prices(&app, b_id).await.len(),
        2,
        "B garde ses deux entrées"
    );

    let resp = app
        .delete(&format!("/api/v1/products/{a_id}/prices/999999?version=2"))
        .await;
    assert_eq!(resp.status(), 404);
}

/// Produit archivé → 409 `ILLEGAL_STATE_TRANSITION` ; `version` périmée → 409
/// `OPTIMISTIC_LOCK_CONFLICT` ; `version` absente → 422 (`POST`, corps JSON) et
/// 400 (`DELETE`, paramètre de requête).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_archive_version_perimee_et_absente(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;
    let p = create_product(&app, "Prestation").await;
    let id = p["id"].as_i64().unwrap();
    add_price_ok(&app, id, 1, "2027-01-01", "110.00").await;
    let h = prices(&app, id).await;

    let resp = add_price(&app, id, 1, "2027-02-01", "120.00").await;
    assert_eq!(resp.status(), 409);
    assert_eq!(error_code(resp).await, "OPTIMISTIC_LOCK_CONFLICT");
    let resp = app
        .delete(&format!(
            "/api/v1/products/{id}/prices/{}?version=1",
            h[1].2
        ))
        .await;
    assert_eq!(resp.status(), 409);
    assert_eq!(error_code(resp).await, "OPTIMISTIC_LOCK_CONFLICT");

    let resp = app
        .post(
            &format!("/api/v1/products/{id}/prices"),
            json!({ "validFrom": "2027-02-01", "unitPrice": "120.00" }),
        )
        .await;
    assert_eq!(resp.status(), 422, "version absente du corps");
    let resp = app
        .delete(&format!("/api/v1/products/{id}/prices/{}", h[1].2))
        .await;
    assert_eq!(resp.status(), 400, "version absente de la requête");

    let resp = app
        .put(
            &format!("/api/v1/products/{id}/archive"),
            json!({ "version": 2 }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    let resp = add_price(&app, id, 3, "2027-02-01", "120.00").await;
    assert_eq!(resp.status(), 409);
    assert_eq!(error_code(resp).await, "ILLEGAL_STATE_TRANSITION");
    let resp = app
        .delete(&format!(
            "/api/v1/products/{id}/prices/{}?version=3",
            h[1].2
        ))
        .await;
    assert_eq!(resp.status(), 409);
    assert_eq!(error_code(resp).await, "ILLEGAL_STATE_TRANSITION");
}

/// F5, DP5 (mutation M11) : un prix changé par `PUT` vaut **à partir
/// d'aujourd'hui** — l'entrée du jour est remplacée, le prix futur reste, et
/// le miroir n'est pas recopié du corps.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_prix_vaut_a_partir_d_aujourd_hui(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool.clone()).await;
    let p = create_product(&app, "Location salle").await;
    let id = p["id"].as_i64().unwrap();
    add_price_ok(&app, id, 1, "2026-07-01", "150.00").await;

    let resp = app
        .put(
            &format!("/api/v1/products/{id}"),
            json!({ "name": "Location salle", "unitPrice": "110.00", "vatRate": "8.10", "version": 2 }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    let p: Value = resp.json().await.unwrap();
    assert_eq!(p["unitPrice"], "110.0000", "le prix du jour");
    assert_eq!(p["version"], 3);
    assert_eq!(
        dates_et_prix(&prices(&app, id).await),
        vec![("2026-06-15", "110.0000"), ("2026-07-01", "150.0000")],
        "l'entrée du jour (horloge, non `created_at`) est remplacée ; le prix futur reste"
    );
    let miroir: rust_decimal::Decimal =
        sqlx::query_scalar("SELECT unit_price FROM products WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(miroir, dec!(150), "le miroir reste le dernier prix daté");
}

/// F7 : `productType` à la création (défaut `other`), au `PUT` (absent =
/// inchangé), code inconnu refusé ; `GET /api/v1/product-types`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn type_de_produit(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;

    let resp = app.get("/api/v1/product-types").await;
    assert_eq!(resp.status(), 200);
    let types: Vec<Value> = resp.json().await.unwrap();
    let codes: Vec<&str> = types.iter().map(|t| t["code"].as_str().unwrap()).collect();
    assert_eq!(
        codes,
        vec![
            "goods",
            "service",
            "rent",
            "subscription",
            "membership",
            "other"
        ]
    );
    for t in &types {
        if t["code"] == "rent" {
            assert_eq!(t["proposedVatRate"], "0");
        } else {
            assert!(t["proposedVatRate"].is_null(), "{t}");
        }
    }

    let resp = app
        .post(
            "/api/v1/products",
            json!({ "name": "Loyer", "unitPrice": "1000.00", "vatRate": "0.00", "productType": "rent" }),
        )
        .await;
    assert_eq!(resp.status(), 201);
    let p: Value = resp.json().await.unwrap();
    assert_eq!(p["productType"], "rent");
    let id = p["id"].as_i64().unwrap();

    let resp = app
        .post(
            "/api/v1/products",
            json!({ "name": "Inconnu", "unitPrice": "1.00", "vatRate": "8.10", "productType": "bogus" }),
        )
        .await;
    assert_eq!(resp.status(), 400);
    assert_eq!(error_code(resp).await, "PRODUCT_TYPE_UNKNOWN");

    // `PUT` sans `productType` : inchangé (client v1 qui ne le connaît pas).
    let resp = app
        .put(
            &format!("/api/v1/products/{id}"),
            json!({ "name": "Loyer garage", "unitPrice": "1000.00", "vatRate": "0.00", "version": 1 }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    let p: Value = resp.json().await.unwrap();
    assert_eq!(p["productType"], "rent");
    assert_eq!(p["version"], 2);

    let resp = app
        .put(
            &format!("/api/v1/products/{id}"),
            json!({ "name": "Loyer garage", "unitPrice": "1000.00", "vatRate": "0.00", "productType": "BOGUS", "version": 2 }),
        )
        .await;
    assert_eq!(resp.status(), 400);
    assert_eq!(error_code(resp).await, "PRODUCT_TYPE_UNKNOWN");

    let resp = app
        .put(
            &format!("/api/v1/products/{id}"),
            json!({ "name": "Loyer garage", "unitPrice": "1000.00", "vatRate": "0.00", "productType": "service", "version": 2 }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    let p: Value = resp.json().await.unwrap();
    assert_eq!(p["productType"], "service");
    assert_eq!(p["version"], 3);
    assert_eq!(
        p["vatRate"], "0.00",
        "le serveur n'applique aucune TVA selon le type"
    );
}

/// Une facture **validée** et un **brouillon** au 2027-01-15, d'une ligne « Loyer
/// janvier » à 100.00 : ce que les changements de prix ne doivent jamais toucher.
async fn facture_et_brouillon(
    pool: &MySqlPool,
    company_id: i64,
    admin_user_id: i64,
) -> (Invoice, Invoice) {
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "Banque".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let contact = contacts::create(
        pool,
        Acteur::utilisateur(admin_user_id),
        NewContact {
            company_id,
            contact_type: ContactType::Personne,
            name: "Locataire Fictif".into(),
            first_name: Some("Locataire".into()),
            last_name: Some("Fictif".into()),
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Rue Fictive".into()),
            address_building: Some("1".into()),
            address_postal_code: Some("1000".into()),
            address_city: Some("Lausanne".into()),
            address_country: Some("CH".into()),
            email: None,
            phone: None,
            ide_number: None,
            vat_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
        },
    )
    .await
    .unwrap();

    // L'exercice de la fixture couvre 2020 à 2030 : 2027 y est ouvert.
    let new_invoice = || NewInvoice {
        company_id,
        contact_id: contact.id,
        date: NaiveDate::from_ymd_opt(2027, 1, 15).unwrap(),
        due_date: Some(NaiveDate::from_ymd_opt(2027, 2, 14).unwrap()),
        payment_terms: Some("30 jours net".into()),
        lines: vec![NewInvoiceLine {
            revenue_account_id: None,
            line_type: kesh_db::entities::LineType::Priced,
            // Le NOM du produit : sans quoi M9, qui réécrit « par le nom », ne
            // mordrait pas.
            description: "Loyer janvier".into(),
            quantity: dec!(1),
            unit_price: dec!(100.00),
            vat_rate: dec!(8.10),
            vat_code_id: None,
            price_type: Default::default(),
        }],
        project_id: None,
        vat_rounding: Default::default(),
        reverse_charge: None,
    };
    let (validated, _) = invoices::create(pool, Acteur::utilisateur(admin_user_id), new_invoice())
        .await
        .unwrap();
    invoices::validate_invoice(
        pool,
        company_id,
        validated.id,
        Acteur::utilisateur(admin_user_id),
    )
    .await
    .expect("validation");
    let (draft, _) = invoices::create(pool, Acteur::utilisateur(admin_user_id), new_invoice())
        .await
        .unwrap();
    (validated, draft)
}

/// **AC-9, F6 — une facture émise ne change jamais** (mutation M9). Garde verte
/// dès l'origine : la ligne de facture porte sa propre copie du prix.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_emise_et_brouillon_ne_changent_jamais(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool.clone()).await;
    let p = create_product(&app, "Loyer janvier").await;
    let id = p["id"].as_i64().unwrap();

    let (validated, draft) =
        facture_et_brouillon(&pool, seeded.company_id, seeded.admin_user_id).await;

    // Le PDF ne se fige qu'au PREMIER téléchargement : avant les prix datés.
    let pdf_avant = pdf_bytes(&app, validated.id).await;
    let c = seeded.company_id;
    let valid_avant = invoice_snapshot(&pool, c, validated.id).await;
    let draft_avant = invoice_snapshot(&pool, c, draft.id).await;
    assert!(valid_avant.contains("100.0000"));

    // Un prix rétroactif au 2027-01-01, puis un autre au 2027-02-01.
    let p = add_price_ok(&app, id, 1, "2027-01-01", "200.00").await;
    add_price_ok(
        &app,
        id,
        p["version"].as_i64().unwrap(),
        "2027-02-01",
        "250.00",
    )
    .await;

    assert_eq!(
        invoice_snapshot(&pool, c, validated.id).await,
        valid_avant,
        "facture validée inchangée (lignes, totaux, écriture)"
    );
    assert_eq!(
        invoice_snapshot(&pool, c, draft.id).await,
        draft_avant,
        "brouillon inchangé"
    );
    assert_eq!(
        pdf_bytes(&app, validated.id).await,
        pdf_avant,
        "PDF figé : octets identiques"
    );
}

/// Story 70-1b-4 (AC-6) — remplacer le prix du jour ne touche ni la facture
/// validée ni le brouillon qui portent l'article à l'ancien prix.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remplacer_ne_change_ni_facture_emise_ni_brouillon(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let c = seeded.company_id;
    let app = spawn_app(pool.clone()).await;
    let p = create_product(&app, "Loyer janvier").await;
    let id = p["id"].as_i64().unwrap();
    let (validated, draft) = facture_et_brouillon(&pool, c, seeded.admin_user_id).await;
    let pdf_avant = pdf_bytes(&app, validated.id).await;
    let valid_avant = invoice_snapshot(&pool, c, validated.id).await;
    let draft_avant = invoice_snapshot(&pool, c, draft.id).await;
    assert!(valid_avant.contains("100.0000") && draft_avant.contains("100.0000"));

    let jour = prices(&app, id).await[0].2;
    let resp = app
        .put(
            &format!("/api/v1/products/{id}/prices/{jour}"),
            json!({ "unitPrice": "200.00", "version": 1 }),
        )
        .await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        dates_et_prix(&prices(&app, id).await),
        vec![("2026-06-15", "200.0000")]
    );

    assert_eq!(invoice_snapshot(&pool, c, validated.id).await, valid_avant);
    assert_eq!(invoice_snapshot(&pool, c, draft.id).await, draft_avant);
    assert_eq!(pdf_bytes(&app, validated.id).await, pdf_avant);
}

/// Story 70-1b-4 (AC-2) — les refus d'avant le dépôt, dans l'ordre : corps
/// illisible (400), champ absent ou mal typé (422), montant hors bornes
/// (`400 VALIDATION_ERROR`, avant le 404 de l'article) ; rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remplacer_corps_ou_montant_refuse(pool: MySqlPool) {
    seed_accounting_company(&pool).await.unwrap();
    let app = spawn_app(pool).await;
    let p = create_product(&app, "Montants refusés").await;
    let id = p["id"].as_i64().unwrap();
    let jour = prices(&app, id).await[0].2;
    let route = format!("/api/v1/products/{id}/prices/{jour}");

    let resp = app
        .client
        .put(app.url(&route))
        .bearer_auth(&app.token)
        .header("content-type", "application/json")
        .body("{ \"unitPrice\": ")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "JSON illisible");
    for corps in [
        json!({ "unitPrice": "1.00" }),
        json!({ "version": 1 }),
        json!({ "unitPrice": "1.00", "version": "un" }),
        json!({ "unitPrice": "cher", "version": 1 }),
    ] {
        let resp = app.put(&route, corps.clone()).await;
        assert_eq!(resp.status(), 422, "{corps}");
    }

    for montant in ["-0.01", "1.00001", "1000000000.01"] {
        for r in [&route, &"/api/v1/products/999999/prices/1".to_string()] {
            let resp = app
                .put(r, json!({ "unitPrice": montant, "version": 1 }))
                .await;
            assert_eq!(resp.status(), 400, "{montant} sur {r}");
            assert_eq!(error_code(resp).await, "VALIDATION_ERROR");
        }
    }
    let resp = app
        .put(
            "/api/v1/products/999999/prices/1",
            json!({ "unitPrice": "1.00", "version": 1 }),
        )
        .await;
    assert_eq!(resp.status(), 404);
    assert_eq!(
        dates_et_prix(&prices(&app, id).await),
        vec![("2026-06-15", "100.0000")]
    );
}

async fn pdf_bytes(app: &TestApp, invoice_id: i64) -> Vec<u8> {
    let resp = app.get(&format!("/api/v1/invoices/{invoice_id}/pdf")).await;
    assert_eq!(resp.status(), 200, "PDF de la facture");
    resp.bytes().await.unwrap().to_vec()
}

/// La facture, ses lignes (totaux compris) et les lignes de son écriture.
async fn invoice_snapshot(pool: &MySqlPool, company_id: i64, invoice_id: i64) -> String {
    let (inv, lines) = invoices::find_by_id_with_lines(pool, company_id, invoice_id)
        .await
        .unwrap()
        .unwrap();
    let ecriture: Vec<(i64, rust_decimal::Decimal, rust_decimal::Decimal)> =
        match inv.journal_entry_id {
            Some(e) => sqlx::query_as(
                "SELECT account_id, debit, credit FROM journal_entry_lines \
                 WHERE entry_id = ? ORDER BY id",
            )
            .bind(e)
            .fetch_all(pool)
            .await
            .unwrap(),
            None => vec![],
        };
    format!("{inv:?}\n{lines:?}\n{ecriture:?}")
}
