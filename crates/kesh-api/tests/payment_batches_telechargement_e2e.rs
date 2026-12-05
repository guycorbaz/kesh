//! Lots pain.001 : la facture d'un lot téléchargé ne part jamais deux fois —
//! Story 89-1 (#1873, #1913).
//!
//! Ce que ce binaire prouve par HTTP :
//! - le fichier se fige au premier téléchargement et se rend ensuite à
//!   l'identique (mêmes octets, même `MsgId`), chaque téléchargement étant
//!   inscrit au journal d'audit ;
//! - un lot téléchargé ne s'annule plus par le geste ordinaire (`409
//!   PAYMENT_BATCH_FILE_DOWNLOADED`) ;
//! - une facture **retenue** par un lot (téléchargé, confirmé, ou annulé alors
//!   que son fichier avait été remis ou que son état est inconnu) n'entre dans
//!   aucun autre lot sans une **libération**, réservée à l'Administrateur en
//!   session ;
//! - l'annulation par un administrateur (`cancel-declared`) et ses deux motifs.
//!
//! Pré-requis : MariaDB démarré.

mod common {
    pub mod audit_traces;
}

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta};
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{NewSupplierInvoice, NewSupplierInvoiceLine};
use kesh_db::repositories::{contacts, supplier_invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";
const PASSWORD: &str = "password123";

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

async fn login(app: &TestApp, username: &str, password: &str) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": username, "password": password }))
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

async fn user(pool: &MySqlPool, seeded: &SeededCompany, name: &str, role: kesh_db::entities::Role) {
    kesh_db::repositories::users::create(
        pool,
        kesh_db::entities::NewUser {
            username: name.into(),
            password_hash: kesh_api::auth::password::hash_password(PASSWORD).unwrap(),
            role,
            active: true,
            company_id: seeded.company_id,
            email: None,
        },
    )
    .await
    .unwrap();
}

async fn get(app: &TestApp, token: &str, path: &str) -> reqwest::Response {
    app.client
        .get(app.url(path))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap()
}

async fn head(app: &TestApp, token: &str, path: &str) -> reqwest::Response {
    app.client
        .head(app.url(path))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap()
}

async fn post(app: &TestApp, token: &str, path: &str, body: Value) -> reqwest::Response {
    app.client
        .post(app.url(path))
        .header("Authorization", format!("Bearer {token}"))
        .json(&body)
        .send()
        .await
        .unwrap()
}

/// Le fournisseur des factures du montage ; rend son id.
async fn supplier(pool: &MySqlPool, seeded: &SeededCompany) -> i64 {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["2000"])
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .unwrap();
    contacts::create(
        pool,
        seeded.admin_user_id,
        NewContact {
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Fournisseur SA".into(),
            first_name: None,
            last_name: None,
            is_client: false,
            is_supplier: true,
            address: Some("Rue 2\n1000 Lausanne".into()),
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
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .unwrap()
    .id
}

/// Une facture fournisseur de 100.00, ouverte, payable par virement.
async fn open_invoice(pool: &MySqlPool, seeded: &SeededCompany, supplier: i64, n: &str) -> i64 {
    let id = supplier_invoices::create_validated(
        pool,
        NewSupplierInvoice {
            company_id: seeded.company_id,
            contact_id: supplier,
            supplier_invoice_number: Some(n.into()),
            invoice_date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
            due_date: None,
            creditor_iban: None,
            creditor_qr_iban: None,
            payment_reference: None,
            expected_payment_amount: None,
            project_id: None,
            lines: vec![NewSupplierInvoiceLine {
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(0),
                expense_account_id: seeded.accounts["4000"],
            }],
        },
        seeded.admin_user_id,
    )
    .await
    .expect("facture fournisseur")
    .invoice
    .id;
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = ? WHERE id = ?")
        .bind("CH5604835012345678009")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// Un compte bancaire source (IBAN valide), relié à un compte 1020.
async fn bank(pool: &MySqlPool, seeded: &SeededCompany) -> i64 {
    let ledger: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let bank = kesh_db::repositories::bank_accounts::create(
        pool,
        kesh_db::entities::NewBankAccount {
            company_id: seeded.company_id,
            bank_name: "Banque Source".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ledger)
        .bind(bank.id)
        .execute(pool)
        .await
        .unwrap();
    bank.id
}

/// Le montage commun : société, Comptable `compta`, Consultation `lecteur`,
/// compte bancaire, fournisseur et deux factures ouvertes.
struct Montage {
    seeded: SeededCompany,
    app: TestApp,
    admin: String,
    compta: String,
    lecteur: String,
    bank_id: i64,
    supplier: i64,
    f1: i64,
    f2: i64,
}

async fn montage(pool: &MySqlPool) -> Montage {
    let seeded = seed_accounting_company(pool).await.unwrap();
    user(pool, &seeded, "compta", kesh_db::entities::Role::Comptable).await;
    user(pool, &seeded, "lecteur", kesh_db::entities::Role::Consultation).await;
    let bank_id = bank(pool, &seeded).await;
    let supplier = supplier(pool, &seeded).await;
    let f1 = open_invoice(pool, &seeded, supplier, "FF-1").await;
    let f2 = open_invoice(pool, &seeded, supplier, "FF-2").await;
    let app = spawn_app(pool.clone()).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let compta = login(&app, "compta", PASSWORD).await;
    let lecteur = login(&app, "lecteur", PASSWORD).await;
    Montage {
        seeded,
        app,
        admin,
        compta,
        lecteur,
        bank_id,
        supplier,
        f1,
        f2,
    }
}

/// `POST /payment-batches` ; rend le corps.
async fn creer_lot(m: &Montage, token: &str, ids: &[i64]) -> Value {
    let resp = post(
        &m.app,
        token,
        "/api/v1/payment-batches",
        json!({
            "bankAccountId": m.bank_id,
            "requestedExecutionDate": "2026-07-01",
            "supplierInvoiceIds": ids
        }),
    )
    .await;
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

/// Un lot créé sur `ids` ; rend son id.
async fn lot(m: &Montage, ids: &[i64]) -> i64 {
    let body = creer_lot(m, &m.compta, ids).await;
    body["batch"]["id"].as_i64().expect("lot créé")
}

/// Télécharge le fichier ; rend la réponse.
async fn telecharger(m: &Montage, token: &str, batch: i64) -> reqwest::Response {
    get(
        &m.app,
        token,
        &format!("/api/v1/payment-batches/{batch}/pain001"),
    )
    .await
}

async fn confirmer(m: &Montage, batch: i64) {
    let resp = post(
        &m.app,
        &m.compta,
        &format!("/api/v1/payment-batches/{batch}/confirm"),
        json!({ "paymentDate": "2026-07-02" }),
    )
    .await;
    assert_eq!(resp.status(), 200, "{:?}", resp.text().await);
}

/// Le code d'erreur d'une réponse.
async fn code(resp: reqwest::Response) -> (u16, Value) {
    let status = resp.status().as_u16();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    (status, body)
}

/// Le seul refus de `failed[]` pour `sid`.
fn refus_de(body: &Value, sid: i64) -> &Value {
    body["failed"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["supplierInvoiceId"] == sid)
        .unwrap_or_else(|| panic!("aucun refus pour {sid} : {body}"))
}

// ---------------------------------------------------------------------------
// T1 — les trois tests rouges d'abord (#1873, #1913)
// ---------------------------------------------------------------------------

/// ⛔ AC 1 — un lot téléchargé ne s'annule plus par le geste ordinaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_lot_telecharge_ne_s_annule_plus_par_le_geste_ordinaire(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    assert_eq!(telecharger(&m, &m.compta, batch).await.status(), 200);

    let (status, body) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/payment-batches/{batch}/cancel"),
            json!({}),
        )
        .await,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["error"]["code"], "PAYMENT_BATCH_FILE_DOWNLOADED");
    assert_eq!(body["error"]["details"]["paymentBatchId"], batch);
    assert_eq!(body["error"]["details"]["fileState"], "downloaded");
    assert!(body["error"]["details"]["downloadedAt"].is_string());

    let statut: String = sqlx::query_scalar("SELECT status FROM payment_batches WHERE id = ?")
        .bind(batch)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(statut, "generated");
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert_eq!(refus_de(&body, m.f1)["errorCode"], "ALREADY_IN_GENERATED_BATCH");
}

/// ⛔ AC 2 — deux téléchargements séparés par un changement du nom du
/// créancier, de l'IBAN et du nom de la société rendent les mêmes octets.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_telechargements_rendent_les_memes_octets(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    let premier = telecharger(&m, &m.lecteur, batch).await;
    assert_eq!(premier.status(), 200);
    let premier = premier.bytes().await.unwrap();

    sqlx::query("UPDATE contacts SET name = 'Autre Nom SA' WHERE id = ?")
        .bind(m.supplier)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = 'CH9300762011623852957' WHERE id = ?")
        .bind(m.f1)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE companies SET name = 'Société Renommée SA' WHERE id = ?")
        .bind(m.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();

    let second = telecharger(&m, &m.lecteur, batch).await;
    assert_eq!(second.status(), 200);
    let second = second.bytes().await.unwrap();
    assert_eq!(
        premier, second,
        "le second téléchargement rend le fichier remis la première fois"
    );
}

/// ⛔ AC 8 et 21 (#1913) — lot confirmé, règlement d'une de ses factures
/// annulé par un Comptable : la facture reste retenue par le lot, un nouveau
/// lot la refuse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_d_un_lot_confirme_au_reglement_annule_reste_retenue(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    confirmer(&m, batch).await;
    let resp = post(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}/settlement/cancel", m.f1),
        json!({}),
    )
    .await;
    assert_eq!(resp.status(), 200);

    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert!(body["batch"].is_null(), "{body}");
    let refus = refus_de(&body, m.f1);
    assert_eq!(refus["errorCode"], "SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH");
    assert_eq!(refus["details"]["paymentBatchId"], batch);
    assert_eq!(refus["details"]["releasable"], true);
}
