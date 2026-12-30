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
//!   que son fichier avait été téléchargé ou que son état est inconnu) n'entre dans
//!   aucun autre lot sans une **libération**, réservée à l'Administrateur en
//!   session ;
//! - l'annulation par un administrateur (`cancel-declared`) et ses deux motifs.
//!
//! Pré-requis : MariaDB démarré.

mod common {
    pub mod audit_traces;
}

use kesh_db::entities::Acteur;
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
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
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

/// Une facture fournisseur de 100.00, validée, payable par virement.
async fn open_invoice(pool: &MySqlPool, seeded: &SeededCompany, supplier: i64, n: &str) -> i64 {
    let id = supplier_invoices::create_validated(
        pool,
        NewSupplierInvoice {
            prices_include_vat: false,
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
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(0),
                expense_account_id: seeded.accounts["4000"],
            }],
        },
        Acteur::utilisateur(seeded.admin_user_id),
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
/// compte bancaire, fournisseur et deux factures validées.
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
    user(
        pool,
        &seeded,
        "lecteur",
        kesh_db::entities::Role::Consultation,
    )
    .await;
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

    // Le Comptable, et l'Administrateur que l'AC nomme (revue de code P1, LOW-2).
    for token in [&m.compta, &m.admin] {
        let (status, body) = code(
            post(
                &m.app,
                token,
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
    }
    assert_eq!(audits(&pool, "payment_batch.cancelled", batch).await, 0);

    let statut: String = sqlx::query_scalar("SELECT status FROM payment_batches WHERE id = ?")
        .bind(batch)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(statut, "generated");
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert_eq!(
        refus_de(&body, m.f1)["errorCode"],
        "ALREADY_IN_GENERATED_BATCH"
    );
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
    sqlx::query(
        "UPDATE supplier_invoices SET creditor_iban = 'CH9300762011623852957' WHERE id = ?",
    )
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
        "le second téléchargement rend le fichier téléchargé la première fois"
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

// ---------------------------------------------------------------------------
// T7 — le reste des critères (AC 2, 4 à 13, 20, 21)
// ---------------------------------------------------------------------------

/// `POST …/items/{sid}/release` ; rend `(statut, corps)`.
async fn liberer(m: &Montage, token: &str, batch: i64, sid: i64, body: Value) -> (u16, Value) {
    code(
        post(
            &m.app,
            token,
            &format!("/api/v1/payment-batches/{batch}/items/{sid}/release"),
            body,
        )
        .await,
    )
    .await
}

/// `POST …/cancel-declared` ; rend `(statut, corps)`.
async fn annuler_declare(m: &Montage, token: &str, batch: i64, body: Value) -> (u16, Value) {
    code(
        post(
            &m.app,
            token,
            &format!("/api/v1/payment-batches/{batch}/cancel-declared"),
            body,
        )
        .await,
    )
    .await
}

/// `POST …/cancel` ; rend `(statut, corps)`.
async fn annuler(m: &Montage, token: &str, batch: i64) -> (u16, Value) {
    code(
        post(
            &m.app,
            token,
            &format!("/api/v1/payment-batches/{batch}/cancel"),
            json!({}),
        )
        .await,
    )
    .await
}

/// Le nombre d'entrées d'audit `action` du lot.
async fn audits(pool: &MySqlPool, action: &str, batch: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = ? AND entity_id = ?")
        .bind(action)
        .bind(batch)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `(statut, date du premier téléchargement posée, tracé, fichier, motif)` du lot.
async fn etat_lot(
    pool: &MySqlPool,
    batch: i64,
) -> (
    String,
    Option<chrono::NaiveDateTime>,
    bool,
    Option<String>,
    Option<String>,
) {
    sqlx::query_as(
        "SELECT status, pain001_first_downloaded_at, pain001_download_tracked, \
         CAST(pain001_xml AS CHAR CHARACTER SET utf8mb4), \
         cancel_declaration FROM payment_batches WHERE id = ?",
    )
    .bind(batch)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Le statut d'une facture fournisseur.
async fn statut_facture(pool: &MySqlPool, sid: i64) -> String {
    sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(sid)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Un lot rendu « inconnu », comme un lot d'avant la migration ou restauré.
async fn rendre_inconnu(pool: &MySqlPool, batch: i64) {
    sqlx::query("UPDATE payment_batches SET pain001_download_tracked = FALSE WHERE id = ?")
        .bind(batch)
        .execute(pool)
        .await
        .unwrap();
}

/// Annule le règlement d'une facture (par `token`) ; rend la réponse.
async fn annuler_reglement(m: &Montage, token: &str, sid: i64) -> Value {
    let resp = post(
        &m.app,
        token,
        &format!("/api/v1/supplier-invoices/{sid}/settlement/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

/// AC 2 — l'audit de chaque téléchargement (`first`), `Cache-Control`, `HEAD`, le lot forgé
/// (date posée, fichier nul), et aucun fichier dans les réponses JSON.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chaque_telechargement_est_audite_et_head_compte(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;

    // HEAD d'abord : il marque, fige et audite, sans corps.
    let resp = head(
        &m.app,
        &m.lecteur,
        &format!("/api/v1/payment-batches/{batch}/pain001"),
    )
    .await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.headers().get("cache-control").unwrap(),
        "no-store",
        "le fichier porte des IBAN"
    );
    assert!(resp.bytes().await.unwrap().is_empty(), "HEAD sans corps");
    let (_, date, tracked, xml, _) = etat_lot(&pool, batch).await;
    let date = date.expect("HEAD marque le lot");
    assert!(tracked);
    let xml = xml.expect("HEAD fige le fichier");
    assert_eq!(
        audits(&pool, "payment_batch.pain001_downloaded", batch).await,
        1
    );

    let resp = telecharger(&m, &m.lecteur, batch).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.headers().get("cache-control").unwrap(), "no-store");
    assert_eq!(
        resp.text().await.unwrap(),
        xml,
        "le GET rend le fichier figé par HEAD"
    );
    assert_eq!(
        audits(&pool, "payment_batch.pain001_downloaded", batch).await,
        2
    );
    let firsts: Vec<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'payment_batch.pain001_downloaded' \
         AND entity_id = ? ORDER BY id",
    )
    .bind(batch)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(firsts[0]["first"], true);
    assert_eq!(firsts[1]["first"], false);
    assert_eq!(etat_lot(&pool, batch).await.1, Some(date), "la date reste");

    // Les réponses JSON ne portent jamais le fichier.
    let fiche: Value = get(
        &m.app,
        &m.lecteur,
        &format!("/api/v1/payment-batches/{batch}"),
    )
    .await
    .json()
    .await
    .unwrap();
    assert!(fiche.get("pain001Xml").is_none(), "{fiche}");
    assert_eq!(fiche["pain001FileState"], "downloaded");
    assert!(fiche["pain001DownloadedAt"].is_string());
    let liste: Value = get(&m.app, &m.lecteur, "/api/v1/payment-batches")
        .await
        .json()
        .await
        .unwrap();
    assert!(liste["items"][0].get("pain001Xml").is_none());
    assert_eq!(liste["items"][0]["pain001FileState"], "downloaded");

    // Lot forgé : date posée, fichier nul → généré et posé, date inchangée.
    let forge = lot(&m, &[m.f2]).await;
    sqlx::query(
        "UPDATE payment_batches SET pain001_first_downloaded_at = '2026-01-02 03:04:05.000' \
         WHERE id = ?",
    )
    .bind(forge)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(telecharger(&m, &m.admin, forge).await.status(), 200);
    let (_, date, _, xml, _) = etat_lot(&pool, forge).await;
    assert_eq!(
        date.unwrap().to_string(),
        "2026-01-02 03:04:05",
        "COALESCE : la date n'est pas écrasée"
    );
    assert!(xml.is_some());
}

/// AC 2 (clé) — une clé en lecture télécharge : fige le fichier, une entrée par requête,
/// attribuée à la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_en_lecture_telecharge_et_est_nommee(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    let (cle, secret) = common::audit_traces::create_key_via_http(
        &m.app.client,
        &m.app.base_url,
        &m.admin,
        "r",
        "read",
    )
    .await;
    assert_eq!(telecharger(&m, &secret, batch).await.status(), 200);
    assert_eq!(
        head(
            &m.app,
            &secret,
            &format!("/api/v1/payment-batches/{batch}/pain001")
        )
        .await
        .status(),
        200
    );
    let cles: Vec<Option<i64>> = sqlx::query_scalar(
        "SELECT actor_api_key_id FROM audit_log WHERE action = 'payment_batch.pain001_downloaded' \
         AND entity_id = ? ORDER BY id",
    )
    .bind(batch)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(cles, vec![Some(cle), Some(cle)]);
    assert!(
        etat_lot(&pool, batch).await.3.is_some(),
        "la clé fige le fichier"
    );
    // Et l'annulation ordinaire est fermée.
    assert_eq!(annuler(&m, &m.compta, batch).await.0, 409);
}

/// AC 4 — la libération : réponse, audit, la facture entre dans un nouveau lot, la
/// confirmation du premier ne la règle pas, son fichier ne change pas ; la dernière
/// libération annule le lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liberation_sort_la_facture_du_lot(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1, m.f2]).await;
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    let fichier = etat_lot(&pool, a).await.3.unwrap();

    let (s, b) = liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true })).await;
    assert_eq!(s, 200, "{b}");
    let ligne = b["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["supplierInvoiceId"] == m.f1)
        .unwrap();
    assert!(ligne["releasedAt"].is_string());
    assert_eq!(b["status"], "generated");
    assert_eq!(audits(&pool, "payment_batch.item_released", a).await, 1);

    // La facture libérée entre dans un nouveau lot.
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let b2 = body["batch"]["id"].as_i64().unwrap();

    // La confirmation du premier lot ne règle que la facture non libérée.
    confirmer(&m, a).await;
    assert_eq!(statut_facture(&pool, m.f1).await, "open");
    assert_eq!(statut_facture(&pool, m.f2).await, "paid");
    assert_eq!(
        etat_lot(&pool, a).await.3.unwrap(),
        fichier,
        "le fichier ne change pas"
    );

    // Libérer la dernière ligne non libérée d'un lot `generated` l'annule.
    assert_eq!(telecharger(&m, &m.compta, b2).await.status(), 200);
    let (s, b) = liberer(&m, &m.admin, b2, m.f1, json!({ "confirmed": true })).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["status"], "cancelled");
    assert_eq!(b["cancelDeclaration"], "payments_rejected");
}

/// AC 5 — `release` et `cancel-declared` : Administrateur en session seul ; corps exigé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_gestes_d_administrateur_sont_reserves(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    assert_eq!(telecharger(&m, &m.compta, batch).await.status(), 200);
    let (_, secret) = common::audit_traces::create_key_via_http(
        &m.app.client,
        &m.app.base_url,
        &m.admin,
        "rw",
        "read-write",
    )
    .await;
    let ok_release = json!({ "confirmed": true });
    let ok_cancel = json!({ "declaration": "payments_rejected", "confirmed": true });

    for (token, attendu) in [
        (&m.compta, "FORBIDDEN"),
        (&m.lecteur, "FORBIDDEN"),
        (&secret, "API_KEY_ADMIN_FORBIDDEN"),
    ] {
        let (s, b) = liberer(&m, token, batch, m.f1, ok_release.clone()).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (403, Some(attendu)),
            "{b}"
        );
        let (s, b) = annuler_declare(&m, token, batch, ok_cancel.clone()).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (403, Some(attendu)),
            "{b}"
        );
    }
    for corps in [json!({ "confirmed": false }), json!({})] {
        let (s, b) = liberer(&m, &m.admin, batch, m.f1, corps).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (400, Some("VALIDATION_ERROR")),
            "{b}"
        );
    }
    for corps in [
        json!({ "declaration": "autre", "confirmed": true }),
        json!({ "declaration": "payments_rejected", "confirmed": false }),
        json!({ "confirmed": true }),
    ] {
        let (s, b) = annuler_declare(&m, &m.admin, batch, corps).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (400, Some("VALIDATION_ERROR")),
            "{b}"
        );
    }
    let (statut, _, _, _, motif) = etat_lot(&pool, batch).await;
    assert_eq!(
        (statut.as_str(), motif),
        ("generated", None),
        "rien n'est écrit"
    );
    assert_eq!(audits(&pool, "payment_batch.item_released", batch).await, 0);
    let liberees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM payment_batch_items WHERE released_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(liberees, 0);
}

/// AC 6 — les refus de la libération, dans l'ordre de M-4 ; la ligne d'un lot confirmé
/// jamais téléchargé se libère.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_la_liberation(pool: MySqlPool) {
    let m = montage(&pool).await;
    let ok = json!({ "confirmed": true });
    let raison = |b: &Value| {
        b["error"]["details"]["reason"]
            .as_str()
            .unwrap()
            .to_string()
    };

    // file_not_downloaded : lot créé jamais téléchargé.
    let a = lot(&m, &[m.f1]).await;
    let (s, b) = liberer(&m, &m.admin, a, m.f1, ok.clone()).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("PAYMENT_BATCH_ITEM_NOT_RELEASABLE"))
    );
    assert_eq!(raison(&b), "file_not_downloaded");
    assert_eq!(b["error"]["details"]["paymentBatchId"], a);
    assert_eq!(b["error"]["details"]["supplierInvoiceId"], m.f1);

    // not_holding : annulé par le geste ordinaire, jamais téléchargé.
    assert_eq!(annuler(&m, &m.compta, a).await.0, 200);
    let (s, b) = liberer(&m, &m.admin, a, m.f1, ok.clone()).await;
    assert_eq!((s, raison(&b).as_str()), (409, "not_holding"));

    // already_released, puis invoice_not_open (facture payée par la confirmation).
    let b2 = lot(&m, &[m.f1, m.f2]).await;
    assert_eq!(telecharger(&m, &m.compta, b2).await.status(), 200);
    assert_eq!(liberer(&m, &m.admin, b2, m.f1, ok.clone()).await.0, 200);
    let (s, b) = liberer(&m, &m.admin, b2, m.f1, ok.clone()).await;
    assert_eq!((s, raison(&b).as_str()), (409, "already_released"));
    confirmer(&m, b2).await;
    let (s, b) = liberer(&m, &m.admin, b2, m.f2, ok.clone()).await;
    assert_eq!((s, raison(&b).as_str()), (409, "invoice_not_open"));

    // debit_on_statement.
    let f3 = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    let c = lot(&m, &[f3]).await;
    assert_eq!(telecharger(&m, &m.compta, c).await.status(), 200);
    let (s, _) = annuler_declare(
        &m,
        &m.admin,
        c,
        json!({ "declaration": "debit_on_statement", "confirmed": true }),
    )
    .await;
    assert_eq!(s, 200);
    let (s, b) = liberer(&m, &m.admin, c, f3, ok.clone()).await;
    assert_eq!((s, raison(&b).as_str()), (409, "debit_on_statement"));

    // Un lot confirmé jamais téléchargé : facture rouverte, libérée.
    let f4 = open_invoice(&pool, &m.seeded, m.supplier, "FF-4").await;
    let d = lot(&m, &[f4]).await;
    confirmer(&m, d).await;
    annuler_reglement(&m, &m.compta, f4).await;
    let (s, b) = liberer(&m, &m.admin, d, f4, ok.clone()).await;
    assert_eq!(s, 200, "{b}");
}

/// AC 7 — l'annulation par un administrateur : refus d'un lot jamais téléchargé, les deux
/// motifs.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_annulation_par_un_administrateur(pool: MySqlPool) {
    let m = montage(&pool).await;
    let rejet = json!({ "declaration": "payments_rejected", "confirmed": true });
    let debit = json!({ "declaration": "debit_on_statement", "confirmed": true });

    // Jamais téléchargé : refus, rien d'écrit, quel que soit le motif.
    let a = lot(&m, &[m.f1, m.f2]).await;
    for corps in [rejet.clone(), debit.clone()] {
        let (s, b) = annuler_declare(&m, &m.admin, a, corps).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (409, Some("PAYMENT_BATCH_FILE_NOT_DOWNLOADED")),
            "{b}"
        );
        assert_eq!(b["error"]["details"]["paymentBatchId"], a);
    }
    assert_eq!(etat_lot(&pool, a).await.0, "generated");

    // payments_rejected : toutes les lignes libérées, une libération antérieure gardée.
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    let (_, b) = liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true })).await;
    let avant = b["items"][0]["releasedAt"].clone();
    let avant = if avant.is_null() {
        b["items"][1]["releasedAt"].clone()
    } else {
        avant
    };
    let (s, b) = annuler_declare(&m, &m.admin, a, rejet.clone()).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["status"], "cancelled");
    assert_eq!(b["cancelDeclaration"], "payments_rejected");
    assert!(
        b["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["releasedAt"].is_string())
    );
    assert!(
        b["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["releasedAt"] == avant),
        "un released_at déjà posé reste"
    );
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'payment_batch.cancelled' AND entity_id = ?",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["declaration"], "payments_rejected");
    assert_eq!(details["fileState"], "downloaded");
    let body = creer_lot(&m, &m.compta, &[m.f1, m.f2]).await;
    assert!(
        body["failed"].as_array().unwrap().is_empty(),
        "factures libres : {body}"
    );
    let b2 = body["batch"]["id"].as_i64().unwrap();

    // debit_on_statement : annulé sans libérer ; retenues définitivement.
    assert_eq!(telecharger(&m, &m.compta, b2).await.status(), 200);
    let (s, b) = annuler_declare(&m, &m.admin, b2, debit).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["cancelDeclaration"], "debit_on_statement");
    assert!(
        b["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["releasedAt"].is_null())
    );
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    let refus = refus_de(&body, m.f1);
    assert_eq!(refus["errorCode"], "SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH");
    assert_eq!(refus["details"]["releasable"], false);
    assert_eq!(refus["details"]["paymentBatchId"], b2);

    // Un lot non `generated` : ILLEGAL_STATE_TRANSITION.
    let (s, b) = annuler_declare(&m, &m.admin, b2, rejet).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("ILLEGAL_STATE_TRANSITION"))
    );
}

/// AC 8 (L11d) — une facture d'un lot confirmé, rouverte, repassée en brouillon puis
/// revalidée, reste retenue ; en brouillon, la libération rend `invoice_not_open`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_rouverte_repassee_en_brouillon_reste_retenue(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    confirmer(&m, a).await;
    let v = annuler_reglement(&m, &m.compta, m.f1).await;
    let version = v["invoice"]["version"].clone();
    let resp = post(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}/unvalidate", m.f1),
        json!({ "version": version }),
    )
    .await;
    assert_eq!(resp.status(), 200, "{:?}", resp.text().await);
    let (s, b) = liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true })).await;
    assert_eq!(
        (s, b["error"]["details"]["reason"].as_str()),
        (409, Some("invoice_not_open"))
    );
    let draft: Value = get(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}", m.f1),
    )
    .await
    .json()
    .await
    .unwrap();
    let resp = post(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}/validate", m.f1),
        json!({ "version": draft["version"] }),
    )
    .await;
    assert_eq!(resp.status(), 200, "{:?}", resp.text().await);
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert_eq!(
        refus_de(&body, m.f1)["errorCode"],
        "SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH"
    );
    assert_eq!(
        liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
}

/// AC 9 — les lots inconnus : `generated` → refus de l'annulation ordinaire (`unknown`) ;
/// `cancelled` sans motif → ses factures validées sont retenues jusqu'à une libération.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_lots_inconnus_sont_traites_comme_telecharges(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    rendre_inconnu(&pool, a).await;
    let (s, b) = annuler(&m, &m.compta, a).await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "PAYMENT_BATCH_FILE_DOWNLOADED");
    assert_eq!(b["error"]["details"]["fileState"], "unknown");
    assert!(b["error"]["details"]["downloadedAt"].is_null());

    // Un lot annulé « d'avant la migration » : annulé, inconnu, sans motif.
    let c = lot(&m, &[m.f2]).await;
    assert_eq!(annuler(&m, &m.compta, c).await.0, 200);
    rendre_inconnu(&pool, c).await;
    let body = creer_lot(&m, &m.compta, &[m.f2]).await;
    let refus = refus_de(&body, m.f2);
    assert_eq!(refus["errorCode"], "SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH");
    assert_eq!(refus["details"]["releasable"], true);
    assert_eq!(
        liberer(&m, &m.admin, c, m.f2, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    let body = creer_lot(&m, &m.compta, &[m.f2]).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");

    // Un lot inconnu téléchargé : `downloaded` (cascade).
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    let fiche: Value = get(&m.app, &m.compta, &format!("/api/v1/payment-batches/{a}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(fiche["pain001FileState"], "downloaded");
}

/// AC 10 — jamais téléchargé : comme aujourd'hui ; ensuite le fichier ne se télécharge plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_lot_jamais_telecharge_s_annule_comme_avant(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    let fiche: Value = get(&m.app, &m.compta, &format!("/api/v1/payment-batches/{a}"))
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(fiche["pain001FileState"], "not_downloaded");
    let (s, b) = annuler(&m, &m.compta, a).await;
    assert_eq!(s, 200, "{b}");
    assert!(b["cancelDeclaration"].is_null());
    let body = creer_lot(&m, &m.compta, &[m.f1]).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let (s, b) = code(telecharger(&m, &m.compta, a).await).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("PAYMENT_BATCH_CANCELLED"))
    );
    assert_eq!(
        audits(&pool, "payment_batch.pain001_downloaded", a).await,
        0
    );
}

/// AC 11 — course annulation / téléchargement : jamais « annulé et fichier téléchargé ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_course_annulation_telechargement_ne_remet_jamais_un_fichier_annule(pool: MySqlPool) {
    let m = montage(&pool).await;
    for i in 0..5 {
        let f = open_invoice(&pool, &m.seeded, m.supplier, &format!("FF-C{i}")).await;
        let a = lot(&m, &[f]).await;
        let (t, c) = tokio::join!(telecharger(&m, &m.compta, a), annuler(&m, &m.compta, a));
        let telecharge = t.status() == 200;
        let annule = c.0 == 200;
        assert!(
            telecharge ^ annule,
            "l'un ou l'autre : {} / {}",
            t.status(),
            c.0
        );
        let (statut, date, _, xml, _) = etat_lot(&pool, a).await;
        if annule {
            assert_eq!((statut.as_str(), date, xml), ("cancelled", None, None));
        } else {
            assert_eq!(statut, "generated");
            assert!(date.is_some() && xml.is_some());
        }
    }
}

/// AC 13 — compte clos : le lot téléchargé refuse l'annulation ordinaire ; libération et
/// annulation par un administrateur restent permises, comme le téléchargement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_clos_les_gestes_d_administrateur_restent_permis(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    let b = lot(&m, &[m.f2]).await;
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    assert_eq!(telecharger(&m, &m.compta, b).await.status(), 200);
    // Clôture SQL (motif de `bank_accounts_closed_e2e.rs`) ; un compte principal ne se
    // clôt pas : il cesse d'abord de l'être.
    sqlx::query("UPDATE bank_accounts SET is_primary = 0, closed_on = '2026-07-15' WHERE id = ?")
        .bind(m.bank_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(annuler(&m, &m.compta, a).await.0, 409);
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    assert_eq!(
        liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    let (s, r) = annuler_declare(
        &m,
        &m.admin,
        b,
        json!({ "declaration": "payments_rejected", "confirmed": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
}

/// AC 20 — le fichier d'un lot partiellement libéré ne se télécharge plus, par aucun rôle
/// ni aucune clé, `HEAD` compris ; ni après la confirmation. Un lot confirmé sans ligne
/// libérée se télécharge ; un lot `payments_rejected` rend `PAYMENT_BATCH_CANCELLED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_fichier_d_un_lot_partiellement_libere_ne_se_telecharge_plus(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1, m.f2]).await;
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    let (_, date, _, xml, _) = etat_lot(&pool, a).await;
    assert_eq!(
        liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    let (_, r) = common::audit_traces::create_key_via_http(
        &m.app.client,
        &m.app.base_url,
        &m.admin,
        "r",
        "read",
    )
    .await;
    let (_, rw) = common::audit_traces::create_key_via_http(
        &m.app.client,
        &m.app.base_url,
        &m.admin,
        "rw",
        "read-write",
    )
    .await;
    let avant = audits(&pool, "payment_batch.pain001_downloaded", a).await;
    let chemin = format!("/api/v1/payment-batches/{a}/pain001");
    for token in [&m.admin, &m.compta, &m.lecteur, &r, &rw] {
        let (s, b) = code(get(&m.app, token, &chemin).await).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (409, Some("PAYMENT_BATCH_FILE_PARTLY_RELEASED")),
            "{b}"
        );
        assert_eq!(b["error"]["details"]["releasedCount"], 1);
        assert_eq!(head(&m.app, token, &chemin).await.status(), 409);
    }
    assert_eq!(
        audits(&pool, "payment_batch.pain001_downloaded", a).await,
        avant
    );
    let (_, date2, _, xml2, _) = etat_lot(&pool, a).await;
    assert_eq!((date2, xml2), (date, xml), "rien n'est écrit");

    confirmer(&m, a).await;
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 409);

    // Un lot confirmé sans ligne libérée se télécharge, mêmes octets.
    let f3 = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    let c = lot(&m, &[f3]).await;
    let premier = telecharger(&m, &m.compta, c).await.bytes().await.unwrap();
    confirmer(&m, c).await;
    let second = telecharger(&m, &m.compta, c).await;
    assert_eq!(second.status(), 200);
    assert_eq!(second.bytes().await.unwrap(), premier);

    // Un lot annulé par `payments_rejected` : CANCELLED, qui passe avant.
    let f4 = open_invoice(&pool, &m.seeded, m.supplier, "FF-4").await;
    let d = lot(&m, &[f4]).await;
    assert_eq!(telecharger(&m, &m.compta, d).await.status(), 200);
    annuler_declare(
        &m,
        &m.admin,
        d,
        json!({ "declaration": "payments_rejected", "confirmed": true }),
    )
    .await;
    let (s, b) = code(telecharger(&m, &m.compta, d).await).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("PAYMENT_BATCH_CANCELLED"))
    );
}

/// AC 21 (#1913) — `heldByConfirmedBatchId` dans la réponse de `settlement/cancel`, `null`
/// après la libération ; l'Administrateur et une clé en lecture-écriture annulent le
/// règlement comme le Comptable, la facture reste retenue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn held_by_confirmed_batch_id_suit_la_ligne(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1, m.f2]).await;
    let fiche: Value = get(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}", m.f1),
    )
    .await
    .json()
    .await
    .unwrap();
    assert!(
        fiche["heldByConfirmedBatchId"].is_null(),
        "lot `generated` : null"
    );
    confirmer(&m, a).await;
    let fiche: Value = get(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}", m.f1),
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(fiche["status"], "paid");
    assert_eq!(fiche["heldByConfirmedBatchId"], a);

    let v = annuler_reglement(&m, &m.admin, m.f1).await;
    assert_eq!(v["invoice"]["status"], "open");
    assert_eq!(
        v["invoice"]["heldByConfirmedBatchId"], a,
        "la réponse porte déjà le lot"
    );
    let (_, rw) = common::audit_traces::create_key_via_http(
        &m.app.client,
        &m.app.base_url,
        &m.admin,
        "rw",
        "read-write",
    )
    .await;
    let v = annuler_reglement(&m, &rw, m.f2).await;
    assert_eq!(v["invoice"]["heldByConfirmedBatchId"], a);
    let body = creer_lot(&m, &m.compta, &[m.f1, m.f2]).await;
    assert_eq!(body["failed"].as_array().unwrap().len(), 2, "{body}");

    assert_eq!(
        liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    let fiche: Value = get(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}", m.f1),
    )
    .await
    .json()
    .await
    .unwrap();
    assert!(
        fiche["heldByConfirmedBatchId"].is_null(),
        "null après la libération"
    );
}

/// AC 12 — D4 : la règle de restauration rend « inconnu » un lot `generated` jamais
/// téléchargé, sans toucher son `updated_at` ; un lot marqué garde sa date et son fichier.
/// Revue de code P3 (MEDIUM-1, mutation M28) : un lot **confirmé** jamais téléchargé
/// devient aussi « inconnu » ; un lot confirmé téléchargé et un lot annulé jamais
/// téléchargé restent tracés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_regle_de_restauration_rend_inconnu_un_lot_jamais_telecharge(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    let b = lot(&m, &[m.f2]).await;
    assert_eq!(telecharger(&m, &m.compta, b).await.status(), 200);
    let f3 = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    let f4 = open_invoice(&pool, &m.seeded, m.supplier, "FF-4").await;
    let f5 = open_invoice(&pool, &m.seeded, m.supplier, "FF-5").await;
    let c = lot(&m, &[f3]).await;
    confirmer(&m, c).await;
    let d = lot(&m, &[f4]).await;
    assert_eq!(telecharger(&m, &m.compta, d).await.status(), 200);
    confirmer(&m, d).await;
    let e = lot(&m, &[f5]).await;
    assert_eq!(annuler(&m, &m.compta, e).await.0, 200);
    sqlx::query("UPDATE payment_batches SET updated_at = '2026-01-01 00:00:00.000'")
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let n = kesh_db::repositories::payment_batches::mark_restored_generated_or_confirmed_batches_unknown(
        &mut tx,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(n, 2, "le lot créé A et le lot confirmé C");
    let (_, _, tracked, _, _) = etat_lot(&pool, a).await;
    assert!(!tracked, "jamais téléchargé selon la sauvegarde : inconnu");
    let (statut_c, date_c, tracked_c, _, _) = etat_lot(&pool, c).await;
    assert_eq!(statut_c, "confirmed");
    assert!(
        !tracked_c && date_c.is_none(),
        "⛔ MEDIUM-1 : lot confirmé jamais téléchargé selon la sauvegarde → inconnu"
    );
    assert_eq!(fiche_lot(&m, c).await["pain001FileState"], "unknown");
    let (_, date_d, tracked_d, xml_d, _) = etat_lot(&pool, d).await;
    assert!(
        tracked_d && date_d.is_some() && xml_d.is_some(),
        "lot confirmé téléchargé : gardé"
    );
    let (statut_e, _, tracked_e, _, _) = etat_lot(&pool, e).await;
    assert_eq!(statut_e, "cancelled");
    assert!(tracked_e, "un lot annulé n'est pas touché");
    let (_, date, tracked_b, xml, _) = etat_lot(&pool, b).await;
    assert!(
        tracked_b && date.is_some() && xml.is_some(),
        "lot marqué : gardé"
    );
    let maj: Vec<String> =
        sqlx::query_scalar("SELECT CAST(updated_at AS CHAR) FROM payment_batches ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(
        maj.iter().all(|d| d.starts_with("2026-01-01 00:00:00")),
        "{maj:?}"
    );
    assert_eq!(annuler(&m, &m.compta, a).await.0, 409);
}

// ---------------------------------------------------------------------------
// Revue de code P1 — les preuves qui manquaient (MEDIUM-1 à MEDIUM-3, LOW-1)
// ---------------------------------------------------------------------------

/// `(facture, libérable)` des lignes d'une réponse de lot, dans l'ordre.
fn liberables(lot: &Value) -> Vec<(i64, bool)> {
    lot["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["supplierInvoiceId"].as_i64().unwrap(),
                i["releasable"].as_bool().expect("releasable"),
            )
        })
        .collect()
}

/// La fiche d'un lot.
async fn fiche_lot(m: &Montage, batch: i64) -> Value {
    get(
        &m.app,
        &m.admin,
        &format!("/api/v1/payment-batches/{batch}"),
    )
    .await
    .json()
    .await
    .unwrap()
}

/// LOW-1 — `releasable` par ligne suit la règle de la libération : lot créé jamais
/// téléchargé, ligne libérée, facture payée → `false` ; lot téléchargé, facture
/// rouverte d'un lot confirmé → `true`. Revue de code P2 (LOW-4, M27) : une ligne
/// non libérée qui ne retient pas sa facture (lot annulé par le geste ordinaire) →
/// `false` — sans ce cas, ignorer la retenue dans `releasable_invoices` survivait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn releasable_suit_la_regle_de_la_liberation(pool: MySqlPool) {
    let m = montage(&pool).await;
    let f3 = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    let c = lot(&m, &[f3]).await;
    let (s, b) = annuler(&m, &m.compta, c).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        liberables(&fiche_lot(&m, c).await),
        vec![(f3, false)],
        "lot annulé jamais téléchargé : la ligne ne retient pas (not_holding)"
    );
    let a = lot(&m, &[m.f1, m.f2]).await;
    assert_eq!(
        liberables(&fiche_lot(&m, a).await),
        vec![(m.f1, false), (m.f2, false)],
        "jamais téléchargé : l'annulation ordinaire suffit"
    );
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    assert_eq!(
        liberables(&fiche_lot(&m, a).await),
        vec![(m.f1, true), (m.f2, true)]
    );
    let (s, b) = liberer(&m, &m.admin, a, m.f1, json!({ "confirmed": true })).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(liberables(&b), vec![(m.f1, false), (m.f2, true)]);
    confirmer(&m, a).await;
    assert_eq!(
        liberables(&fiche_lot(&m, a).await),
        vec![(m.f1, false), (m.f2, false)],
        "facture payée : invoice_not_open"
    );
    annuler_reglement(&m, &m.compta, m.f2).await;
    assert_eq!(
        liberables(&fiche_lot(&m, a).await),
        vec![(m.f1, false), (m.f2, true)],
        "facture rouverte d'un lot confirmé"
    );
}

/// Une transaction bancaire `pending` de `montant` sur le compte du montage, par
/// le dépôt que la route d'import appelle ; rend son id.
async fn transaction_bancaire(pool: &MySqlPool, m: &Montage, montant: &str, le: &str) -> i64 {
    let jour = NaiveDate::parse_from_str(le, "%Y-%m-%d").unwrap();
    let cle = chrono::Utc::now().timestamp_nanos_opt().unwrap();
    let mut tx = pool.begin().await.unwrap();
    let (_, txs) = kesh_db::repositories::bank_imports::create_with_transactions(
        &mut tx,
        kesh_db::entities::NewBankImport {
            company_id: m.seeded.company_id,
            bank_account_id: m.bank_id,
            filename: "releve.xml".into(),
            file_hash: format!("{:064x}", cle as u128),
            source_format: kesh_db::entities::BankImportSourceFormat::Camt053V04,
            statement_id: Some(format!("ST-89-1-{cle}")),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: m.seeded.admin_user_id,
        },
        vec![kesh_db::entities::NewBankTransaction {
            company_id: m.seeded.company_id,
            bank_account_id: m.bank_id,
            booking_date: jour,
            value_date: Some(jour),
            amount: montant.parse().unwrap(),
            currency: "CHF".into(),
            reference: None,
            details: "Débit".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: Some("Fournisseur SA".into()),
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .expect("import");
    tx.commit().await.unwrap();
    txs[0].id
}

/// Annule le rapprochement de la transaction `t` (Comptable).
async fn annuler_rapprochement(m: &Montage, t: i64) {
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/reconciliation/transactions/{t}/cancel"),
            json!({}),
        )
        .await,
    )
    .await;
    assert_eq!(s, 200, "annulation du rapprochement : {b}");
}

/// La fin commune de L11b, L11c et L11e : la facture rouverte, retenue par le lot
/// confirmé `batch`, est refusée par un nouveau lot (`releasable: true`), puis y
/// entre après sa libération par l'Administrateur.
async fn retenue_puis_liberee(m: &Montage, batch: i64, sid: i64) {
    let body = creer_lot(m, &m.compta, &[sid]).await;
    let refus = refus_de(&body, sid);
    assert_eq!(refus["errorCode"], "SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH");
    assert_eq!(refus["details"]["paymentBatchId"], batch);
    assert_eq!(refus["details"]["releasable"], true);
    let (s, b) = liberer(m, &m.admin, batch, sid, json!({ "confirmed": true })).await;
    assert_eq!(s, 200, "{b}");
    let body = creer_lot(m, &m.compta, &[sid]).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
}

/// AC 8 (L11b, MEDIUM-3) — facture payée par un lot confirmé, son règlement rapproché
/// d'un débit (rattachement à l'écriture), puis le **dé-rapprochement unitaire** la
/// rouvre : elle reste retenue jusqu'à sa libération.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l11b_le_de_rapprochement_unitaire_laisse_la_facture_retenue(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    confirmer(&m, a).await;
    let ecriture: i64 = sqlx::query_scalar(
        "SELECT settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(m.f1)
    .fetch_one(&pool)
    .await
    .unwrap();
    let t = transaction_bancaire(&pool, &m, "-100.00", "2026-07-02").await;
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/reconciliation/transactions/{t}/link-entry"),
            json!({ "journalEntryId": ecriture }),
        )
        .await,
    )
    .await;
    assert_eq!(s, 200, "rattachement : {b}");
    annuler_rapprochement(&m, t).await;
    assert_eq!(statut_facture(&pool, m.f1).await, "open");
    retenue_puis_liberee(&m, a, m.f1).await;
}

/// AC 8 (L11c, MEDIUM-3) — deux factures d'un lot confirmé, règlements annulés (elles
/// restent retenues), réglées ensemble par un **règlement groupé** de la réconciliation,
/// puis le dé-rapprochement groupé les rouvre : toujours retenues.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l11c_le_de_rapprochement_groupe_laisse_la_facture_retenue(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1, m.f2]).await;
    confirmer(&m, a).await;
    annuler_reglement(&m, &m.compta, m.f1).await;
    annuler_reglement(&m, &m.compta, m.f2).await;
    let t = transaction_bancaire(&pool, &m, "-200.00", "2026-07-03").await;
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            "/api/v1/reconciliation/accept",
            json!({
                "bankAccountId": m.bank_id,
                "proposals": [{
                    "type": "supplier_invoice_group",
                    "bankTransactionId": t,
                    "supplierInvoiceIds": [m.f1, m.f2],
                }],
            }),
        )
        .await,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    assert_eq!(statut_facture(&pool, m.f1).await, "paid");
    annuler_rapprochement(&m, t).await;
    assert_eq!(statut_facture(&pool, m.f1).await, "open");
    assert_eq!(statut_facture(&pool, m.f2).await, "open");
    retenue_puis_liberee(&m, a, m.f1).await;
}

/// AC 8 (L11e, MEDIUM-3) — facture payée par un lot confirmé, **annulée** (règlement
/// détaché), écriture du règlement contre-passée, repassée en brouillon puis revalidée :
/// toujours retenue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l11e_la_facture_payee_annulee_puis_revalidee_reste_retenue(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    confirmer(&m, a).await;
    let ecriture: i64 = sqlx::query_scalar(
        "SELECT settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(m.f1)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/supplier-invoices/{}/cancel", m.f1),
            json!({}),
        )
        .await,
    )
    .await;
    assert_eq!(s, 200, "annulation de la facture payée : {b}");
    assert_eq!(statut_facture(&pool, m.f1).await, "cancelled");
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/journal-entries/{ecriture}/reverse"),
            json!({}),
        )
        .await,
    )
    .await;
    assert!(s == 200 || s == 201, "contre-passation : {s} {b}");
    let fiche: Value = get(
        &m.app,
        &m.compta,
        &format!("/api/v1/supplier-invoices/{}", m.f1),
    )
    .await
    .json()
    .await
    .unwrap();
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/supplier-invoices/{}/unvalidate", m.f1),
            json!({ "version": fiche["version"] }),
        )
        .await,
    )
    .await;
    assert_eq!(s, 200, "brouillon : {b}");
    let (s, b) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/supplier-invoices/{}/validate", m.f1),
            json!({ "version": b["version"] }),
        )
        .await,
    )
    .await;
    assert_eq!(s, 200, "revalidation : {b}");
    assert_eq!(statut_facture(&pool, m.f1).await, "open");
    retenue_puis_liberee(&m, a, m.f1).await;
}

/// AC 11 (MEDIUM-2, mutation M5) — **aucun fichier sans marque** : l'inscription au
/// journal échoue (déclencheur `SIGNAL`) ; le téléchargement rend une erreur, ne
/// rend aucun fichier, et ne pose ni le fichier gardé ni la date.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_echec_de_la_marque_ne_rend_aucun_fichier(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    sqlx::query(
        "CREATE TRIGGER t_89_1_marque BEFORE INSERT ON audit_log FOR EACH ROW \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '89-1 marque'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let resp = telecharger(&m, &m.compta, batch).await;
    let status = resp.status().as_u16();
    let corps = resp.text().await.unwrap();
    sqlx::query("DROP TRIGGER t_89_1_marque")
        .execute(&pool)
        .await
        .unwrap();
    assert!(status >= 500, "le téléchargement échoue : {status} {corps}");
    assert!(!corps.contains("<?xml"), "aucun fichier : {corps}");
    let (statut, date, _, xml, _) = etat_lot(&pool, batch).await;
    assert_eq!((statut.as_str(), date, xml), ("generated", None, None));
    // Le déclencheur retiré, le téléchargement marque et rend le fichier.
    assert_eq!(telecharger(&m, &m.compta, batch).await.status(), 200);
    assert!(etat_lot(&pool, batch).await.3.is_some());
}

// --- AC 12 (MEDIUM-1, mutation M7) : l'import réel d'un `.keshbackup` --------

/// `GET` brut ; rend les octets (statut 200 exigé).
async fn octets(m: &Montage, token: &str, path: &str) -> Vec<u8> {
    let resp = get(&m.app, token, path).await;
    assert_eq!(resp.status(), 200, "{path}");
    resp.bytes().await.unwrap().to_vec()
}

/// Les entrées d'une archive ZIP, par nom.
fn entrees_zip(bytes: &[u8]) -> std::collections::BTreeMap<String, Vec<u8>> {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut out = std::collections::BTreeMap::new();
    for i in 0..zip.len() {
        let mut e = zip.by_index(i).unwrap();
        if e.is_dir() {
            continue;
        }
        let mut buf = Vec::new();
        e.read_to_end(&mut buf).unwrap();
        out.insert(e.name().unwrap().to_string(), buf);
    }
    out
}

/// Recompose un `.keshbackup` depuis ses entrées (manifeste réécrit).
fn rezip(entrees: &std::collections::BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    use std::io::Write;
    let mut cursor = std::io::Cursor::new(Vec::<u8>::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (nom, contenu) in entrees {
            zip.start_file(nom.as_str(), opts).unwrap();
            zip.write_all(contenu).unwrap();
        }
        zip.add_directory("files/", opts).unwrap();
        zip.finish().unwrap();
    }
    cursor.into_inner()
}

/// `POST /admin/full-import` par l'Administrateur ; `200` exigé.
async fn importer(m: &Montage, sauvegarde: Vec<u8>) {
    let resp = m
        .app
        .client
        .post(m.app.url("/api/v1/admin/full-import"))
        .header("Authorization", format!("Bearer {}", m.admin))
        .multipart(
            reqwest::multipart::Form::new().part(
                "file",
                reqwest::multipart::Part::bytes(sauvegarde)
                    .file_name("installation.keshbackup")
                    .mime_str("application/octet-stream")
                    .unwrap(),
            ),
        )
        .send()
        .await
        .unwrap();
    let status = resp.status();
    assert_eq!(status, 200, "import : {:?}", resp.text().await);
}

/// Les deux CSV des lots de l'export de souveraineté.
async fn csv_des_lots(m: &Montage, token: &str) -> (Vec<u8>, Vec<u8>) {
    let mut e = entrees_zip(&octets(m, token, "/api/v1/exports/global.zip").await);
    (
        e.remove("payment_batches.csv")
            .expect("payment_batches.csv"),
        e.remove("payment_batch_items.csv")
            .expect("payment_batch_items.csv"),
    )
}

/// `(fichier gardé en hexadécimal, date, mise à jour)` d'un lot, lus en base.
async fn empreinte_lot(pool: &MySqlPool, batch: i64) -> (Option<String>, Option<String>, String) {
    sqlx::query_as(
        "SELECT HEX(pain001_xml), CAST(pain001_first_downloaded_at AS CHAR), \
         CAST(updated_at AS CHAR) FROM payment_batches WHERE id = ?",
    )
    .bind(batch)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// AC 12 — un `.keshbackup` exporté puis importé **par la route d'import** : le lot A,
/// jamais téléchargé selon la sauvegarde, devient « inconnu » (`tracked = FALSE`,
/// `updated_at` inchangé) et refuse l'annulation ordinaire ; le lot B, téléchargé, garde
/// sa date et son fichier **octet pour octet**, et se retélécharge à l'identique ; les
/// CSV des lots sont identiques avant et après. Sans la règle D4 à l'import (M7), A
/// resterait annulable par le Comptable : #1873 rouvert. Revue de code P3 (MEDIUM-1,
/// M28) : le lot D, **confirmé** jamais téléchargé, devient aussi « inconnu ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_import_d_une_sauvegarde_rend_inconnu_le_lot_jamais_telecharge(pool: MySqlPool) {
    let mut m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    let b = lot(&m, &[m.f2]).await;
    let fichier_b = octets(
        &m,
        &m.compta,
        &format!("/api/v1/payment-batches/{b}/pain001"),
    )
    .await;
    // Une ligne libérée voyage aussi (`released_at`).
    let f3 = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    let f4 = open_invoice(&pool, &m.seeded, m.supplier, "FF-4").await;
    let c = lot(&m, &[f3, f4]).await;
    assert_eq!(telecharger(&m, &m.compta, c).await.status(), 200);
    assert_eq!(
        liberer(&m, &m.admin, c, f3, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    // Revue de code P3 (MEDIUM-1) : un lot confirmé jamais téléchargé.
    let f5 = open_invoice(&pool, &m.seeded, m.supplier, "FF-5").await;
    let d = lot(&m, &[f5]).await;
    confirmer(&m, d).await;
    let avant_a = empreinte_lot(&pool, a).await;
    let avant_b = empreinte_lot(&pool, b).await;
    let avant_d = empreinte_lot(&pool, d).await;
    assert!(avant_b.0.is_some() && avant_b.1.is_some());
    let csv_avant = csv_des_lots(&m, &m.admin).await;

    let sauvegarde = octets(&m, &m.admin, "/api/v1/admin/full-export").await;
    importer(&m, sauvegarde).await;
    m.admin = login(&m.app, "admin", TEST_ADMIN_PASSWORD).await;
    m.compta = login(&m.app, "compta", PASSWORD).await;

    let (_, _, tracked_a, _, _) = etat_lot(&pool, a).await;
    assert!(
        !tracked_a,
        "⛔ D4 : jamais téléchargé selon la sauvegarde → inconnu"
    );
    assert_eq!(
        empreinte_lot(&pool, a).await,
        avant_a,
        "updated_at inchangé"
    );
    let (s, corps) = annuler(&m, &m.compta, a).await;
    assert_eq!(s, 409, "{corps}");
    assert_eq!(corps["error"]["code"], "PAYMENT_BATCH_FILE_DOWNLOADED");
    assert_eq!(corps["error"]["details"]["fileState"], "unknown");

    let (statut_d, _, tracked_d, _, _) = etat_lot(&pool, d).await;
    assert_eq!(statut_d, "confirmed");
    assert!(
        !tracked_d,
        "⛔ D4 étendue (P3 MEDIUM-1) : lot confirmé jamais téléchargé selon la sauvegarde → inconnu"
    );
    assert_eq!(
        empreinte_lot(&pool, d).await,
        avant_d,
        "updated_at inchangé"
    );
    assert_eq!(fiche_lot(&m, d).await["pain001FileState"], "unknown");

    assert_eq!(
        empreinte_lot(&pool, b).await,
        avant_b,
        "lot marqué : date et fichier gardés, octet pour octet"
    );
    let (_, _, tracked_b, _, _) = etat_lot(&pool, b).await;
    assert!(tracked_b, "un lot téléchargé reste tracé");
    assert_eq!(
        octets(
            &m,
            &m.compta,
            &format!("/api/v1/payment-batches/{b}/pain001")
        )
        .await,
        fichier_b,
        "le fichier restauré se retélécharge à l'identique"
    );
    let liberee: Option<String> = sqlx::query_scalar(
        "SELECT CAST(released_at AS CHAR) FROM payment_batch_items WHERE supplier_invoice_id = ?",
    )
    .bind(f3)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(liberee.is_some(), "released_at voyage");
    assert_eq!(
        csv_des_lots(&m, &m.admin).await,
        csv_avant,
        "payment_batches.csv et payment_batch_items.csv identiques"
    );
}

/// AC 12 — une sauvegarde **sans les colonnes** de la migration (binaire d'avant la
/// 89-1) s'importe : tout lot y est « inconnu » (`tracked = FALSE`), aucune ligne
/// libérée, ni date, ni fichier, ni motif ; un lot `generated` refuse l'annulation
/// ordinaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_import_d_une_sauvegarde_sans_les_colonnes_rend_les_lots_inconnus(pool: MySqlPool) {
    let mut m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    let b = lot(&m, &[m.f2]).await;
    assert_eq!(telecharger(&m, &m.compta, b).await.status(), 200);
    let f3 = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    let f4 = open_invoice(&pool, &m.seeded, m.supplier, "FF-4").await;
    let c = lot(&m, &[f3, f4]).await;
    assert_eq!(telecharger(&m, &m.compta, c).await.status(), 200);
    assert_eq!(
        liberer(&m, &m.admin, c, f3, json!({ "confirmed": true }))
            .await
            .0,
        200
    );

    let mut entrees = entrees_zip(&octets(&m, &m.admin, "/api/v1/admin/full-export").await);
    let mut manifeste: Value = serde_json::from_slice(&entrees["manifest.json"]).unwrap();
    for (table, colonne) in [
        ("payment_batches", "pain001_first_downloaded_at"),
        ("payment_batches", "pain001_download_tracked"),
        ("payment_batches", "pain001_xml"),
        ("payment_batches", "cancel_declaration"),
        ("payment_batch_items", "released_at"),
    ] {
        // Les octets NDJSON restent : le restore ne cite que `columnNames`, la colonne
        // prend son défaut (motif `strip_column` d'`admin_full_import_e2e.rs`).
        let cols = manifeste["tables"][table]["columnNames"]
            .as_array_mut()
            .unwrap_or_else(|| panic!("table {table} absente du manifeste"));
        let avant = cols.len();
        cols.retain(|c| c != colonne);
        assert_eq!(
            cols.len(),
            avant - 1,
            "{table}.{colonne} présente avant retrait"
        );
    }
    entrees.insert(
        "manifest.json".into(),
        serde_json::to_vec_pretty(&manifeste).unwrap(),
    );
    importer(&m, rezip(&entrees)).await;
    m.compta = login(&m.app, "compta", PASSWORD).await;

    let lots: Vec<(i64, bool, Option<chrono::NaiveDateTime>, Option<String>)> = sqlx::query_as(
        "SELECT id, pain001_download_tracked, pain001_first_downloaded_at, cancel_declaration \
             FROM payment_batches ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lots.len(), 3);
    assert!(
        lots.iter()
            .all(|(_, tracked, date, motif)| !tracked && date.is_none() && motif.is_none()),
        "{lots:?}"
    );
    let fichiers: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM payment_batches WHERE pain001_xml IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(fichiers, 0);
    let liberees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM payment_batch_items WHERE released_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(liberees, 0, "released_at NULL");
    for lot in [a, b] {
        let (s, corps) = annuler(&m, &m.compta, lot).await;
        assert_eq!(
            (s, corps["error"]["details"]["fileState"].as_str()),
            (409, Some("unknown")),
            "{corps}"
        );
    }
}

// ---------------------------------------------------------------------------
// Story 96-1 (#1844) — une facture au total sous le centime : refus per-facture
// ---------------------------------------------------------------------------

/// Une facture d'avant la 0.17.0 (total à `100.0050`) dans un lot avec une facture au
/// centime : **200**, le lot est créé avec la seconde, la première est dans `failed[]`
/// sous `SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`, nommée par `supplierInvoiceId`, son
/// total exact en `details.totalAmount` (chaîne à quatre décimales).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_au_total_sous_le_centime_est_refusee_en_200(pool: MySqlPool) {
    let m = montage(&pool).await;
    sqlx::query("UPDATE supplier_invoices SET total_amount = 100.0050 WHERE id = ?")
        .bind(m.f1)
        .execute(&pool)
        .await
        .unwrap();

    let body = creer_lot(&m, &m.compta, &[m.f1, m.f2]).await;
    assert!(body["batch"]["id"].is_i64(), "{body}");
    assert_eq!(body["batch"]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["failed"].as_array().map(Vec::len), Some(1), "{body}");
    let refus = refus_de(&body, m.f1);
    assert_eq!(refus["errorCode"], "SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME");
    assert_eq!(refus["details"]["totalAmount"], "100.0050");
}

// ---------------------------------------------------------------------------
// Story 96-10 (#1880) — `openPaymentBatch` : le lot « Créé » qui engage la facture
// ---------------------------------------------------------------------------

/// `GET /supplier-invoices/{id}` ; rend le corps.
async fn fiche(m: &Montage, token: &str, sid: i64) -> Value {
    get(&m.app, token, &format!("/api/v1/supplier-invoices/{sid}"))
        .await
        .json()
        .await
        .unwrap()
}

/// ⛔ AC 1 — la fiche nomme le lot `generated` (id, date d'exécution) pour tous les
/// rôles ; `null` pour une facture hors lot, un lot annulé, un lot confirmé, une
/// ligne libérée. Les gestes qui écrivent portent le même champ.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_fiche_nomme_le_lot_cree_qui_engage_la_facture(pool: MySqlPool) {
    let m = montage(&pool).await;
    let hors = open_invoice(&pool, &m.seeded, m.supplier, "FF-3").await;
    assert!(fiche(&m, &m.compta, hors).await["openPaymentBatch"].is_null());

    let a = lot(&m, &[m.f1, m.f2]).await;
    for token in [&m.admin, &m.compta, &m.lecteur] {
        let f = fiche(&m, token, m.f1).await;
        assert_eq!(f["openPaymentBatch"]["id"], a, "{f}");
        assert_eq!(
            f["openPaymentBatch"]["requestedExecutionDate"],
            "2026-07-01"
        );
    }
    assert!(fiche(&m, &m.compta, hors).await["openPaymentBatch"].is_null());

    // Ligne libérée (le lot téléchargé : un administrateur libère `f2`).
    assert_eq!(telecharger(&m, &m.compta, a).await.status(), 200);
    assert_eq!(
        liberer(&m, &m.admin, a, m.f2, json!({ "confirmed": true }))
            .await
            .0,
        200
    );
    assert!(fiche(&m, &m.compta, m.f2).await["openPaymentBatch"].is_null());
    assert_eq!(
        fiche(&m, &m.compta, m.f1).await["openPaymentBatch"]["id"],
        a
    );

    // Lot confirmé : `f1` payée, puis règlement annulé (retenue, pas de lot « Créé »).
    confirmer(&m, a).await;
    assert!(fiche(&m, &m.compta, m.f1).await["openPaymentBatch"].is_null());
    let v = annuler_reglement(&m, &m.admin, m.f1).await;
    assert!(
        v["invoice"]
            .get("openPaymentBatch")
            .is_some_and(Value::is_null),
        "le champ figure dans la réponse d'un geste : {v}"
    );
}

/// ⛔ AC 1 — un lot annulé ne nomme plus rien ; la facture se paie de nouveau.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_fiche_n_a_plus_de_lot_apres_son_annulation(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    assert_eq!(
        fiche(&m, &m.compta, m.f1).await["openPaymentBatch"]["id"],
        a
    );
    assert_eq!(annuler(&m, &m.compta, a).await.0, 200);
    assert!(fiche(&m, &m.compta, m.f1).await["openPaymentBatch"].is_null());
}

/// ⛔ AC 4 (L6) — le refus du paiement d'une facture en lot est inchangé :
/// `409 ILLEGAL_STATE_TRANSITION`, rien d'écrit ; le lot annulé, il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn payer_une_facture_en_lot_reste_refuse_en_409(pool: MySqlPool) {
    let m = montage(&pool).await;
    let a = lot(&m, &[m.f1]).await;
    let corps = json!({
        "settlementType": "bank_transfer",
        "bankAccountId": m.bank_id,
        "paymentDate": "2026-07-02"
    });
    let (status, body) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/supplier-invoices/{}/pay", m.f1),
            corps.clone(),
        )
        .await,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION", "{body}");
    assert_eq!(statut_facture(&pool, m.f1).await, "open");

    assert_eq!(annuler(&m, &m.compta, a).await.0, 200);
    let (status, body) = code(
        post(
            &m.app,
            &m.compta,
            &format!("/api/v1/supplier-invoices/{}/pay", m.f1),
            corps,
        )
        .await,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body.get("openPaymentBatch").is_some_and(Value::is_null),
        "{body}"
    );
}

// ===========================================================================
// Story 101-1 (#1843) — le compte débité est suisse ou liechtensteinois et
// ordinaire ; le refus ne se rend qu'à la création
// ===========================================================================

/// Pose un IBAN sur le compte source (forgé en base : la saisie d'un compte à IBAN
/// étranger reste permise).
async fn poser_iban(pool: &MySqlPool, m: &Montage, iban: &str) {
    sqlx::query("UPDATE bank_accounts SET iban = ? WHERE id = ?")
        .bind(iban)
        .bind(m.bank_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn lots_ecrits(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM payment_batches")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `POST /payment-batches` sur `iban` : rend `(statut, corps)`.
async fn creer_sur(pool: &MySqlPool, m: &Montage, iban: &str) -> (u16, Value) {
    poser_iban(pool, m, iban).await;
    let resp = post(
        &m.app,
        &m.compta,
        "/api/v1/payment-batches",
        json!({
            "bankAccountId": m.bank_id,
            "requestedExecutionDate": "2026-07-01",
            "supplierInvoiceIds": [m.f1]
        }),
    )
    .await;
    code(resp).await
}

/// 409 `PAYMENT_BATCH_ACCOUNT_NOT_SWISS` : IBAN allemand, `details.bankAccountId`,
/// message fr (« suisse ou liechtensteinois »), rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_compte_a_iban_etranger_ne_cree_pas_de_lot(pool: MySqlPool) {
    let m = montage(&pool).await;
    let (s, b) = creer_sur(&pool, &m, "DE89370400440532013000").await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "PAYMENT_BATCH_ACCOUNT_NOT_SWISS", "{b}");
    assert_eq!(b["error"]["details"]["bankAccountId"], m.bank_id, "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("suisse ou liechtensteinois"),
        "{b}"
    );
    assert_eq!(lots_ecrits(&pool).await, 0, "aucun lot écrit");
}

/// 409 `PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN` (D2-bis) : code distinct, message « QR-IBAN ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_compte_a_qr_iban_ne_cree_pas_de_lot(pool: MySqlPool) {
    let m = montage(&pool).await;
    let (s, b) = creer_sur(&pool, &m, "CH4431999123000889012").await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(
        b["error"]["code"], "PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN",
        "{b}"
    );
    assert_eq!(b["error"]["details"]["bankAccountId"], m.bank_id, "{b}");
    let msg = b["error"]["message"].as_str().unwrap();
    assert!(msg.contains("QR-IBAN"), "{b}");
    assert!(!msg.contains("suisse ou liechtensteinois"), "{b}");
    assert_eq!(lots_ecrits(&pool).await, 0, "aucun lot écrit");
}

/// Un compte liechtensteinois ordinaire crée son lot (200).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_compte_liechtensteinois_cree_son_lot(pool: MySqlPool) {
    let m = montage(&pool).await;
    let (s, b) = creer_sur(&pool, &m, "LI21088100002324013AA").await;
    assert_eq!(s, 200, "{b}");
    assert!(b["batch"]["id"].as_i64().is_some(), "{b}");
}

/// D3 : le téléchargement ne refuse jamais. Un lot créé sur un compte suisse, dont le
/// compte reçoit ensuite `iban`, rend son fichier (200) avec l'ancienne identification
/// de banque : ni 409, ni 500.
async fn le_telechargement_rend_le_fichier_apres_changement_d_iban(pool: &MySqlPool, iban: &str) {
    let m = montage(pool).await;
    let batch = lot(&m, &[m.f1]).await;
    poser_iban(pool, &m, iban).await;
    let resp = telecharger(&m, &m.lecteur, batch).await;
    assert_eq!(resp.status(), 200, "{iban}");
    let xml = resp.text().await.unwrap();
    assert!(xml.contains("<Othr><Id>NOTPROVIDED</Id></Othr>"), "{iban}");
    assert!(!xml.contains("<ClrSysMmbId>"), "{iban}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_telechargement_d_un_compte_devenu_etranger_rend_le_fichier(pool: MySqlPool) {
    le_telechargement_rend_le_fichier_apres_changement_d_iban(&pool, "DE89370400440532013000")
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_telechargement_d_un_compte_devenu_a_qr_iban_rend_le_fichier(pool: MySqlPool) {
    le_telechargement_rend_le_fichier_apres_changement_d_iban(&pool, "CH4431999123000889012").await;
}

// ---------------------------------------------------------------------------
// #2297 — un nom trop long pour la banque : `409` nommé, jamais `500`
// ---------------------------------------------------------------------------

/// Pose un nom par SQL : la saisie n'en admet plus de trop long, une ancienne version ou
/// une sauvegarde a pu en laisser.
async fn poser_nom(pool: &MySqlPool, table: &str, id: i64, nom: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET name = ? WHERE id = ?"
    )))
    .bind(nom)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

/// Le fichier du lot n'est ni gardé, ni daté, ni audité.
async fn fichier_absent(pool: &MySqlPool, batch: i64) {
    let (garde, date): (bool, bool) = sqlx::query_as(
        "SELECT pain001_xml IS NOT NULL, pain001_first_downloaded_at IS NOT NULL \
         FROM payment_batches WHERE id = ?",
    )
    .bind(batch)
    .fetch_one(pool)
    .await
    .unwrap();
    assert!(!garde, "aucun fichier gardé");
    assert!(!date, "aucune date de téléchargement");
    assert_eq!(
        audits(pool, "payment_batch.pain001_downloaded", batch).await,
        0
    );
}

/// AC-1 — `200`, `batch: null`, le fournisseur nommé ; la facture valide n'est nulle part.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_fournisseur_trop_long_ne_cree_aucun_lot(pool: MySqlPool) {
    let m = montage(&pool).await;
    let long = supplier(&pool, &m.seeded).await;
    let nom = "x".repeat(83);
    poser_nom(&pool, "contacts", long, &nom).await;
    let f3 = open_invoice(&pool, &m.seeded, long, "FF-3").await;

    let body = creer_lot(&m, &m.compta, &[m.f1, f3]).await;

    assert!(body["batch"].is_null(), "{body}");
    assert_eq!(body["failed"].as_array().map(Vec::len), Some(1), "{body}");
    let refus = refus_de(&body, f3);
    assert_eq!(
        refus["errorCode"],
        "SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG"
    );
    assert_eq!(
        refus["details"],
        json!({ "contactId": long, "contactName": nom, "length": 83, "maxLength": 70 })
    );
    assert_eq!(lots_ecrits(&pool).await, 0);
}

/// AC-5 — un lot déjà créé : chaque fournisseur nommé une fois, dans l'ordre du lot ;
/// rien d'écrit ; le nom corrigé, le fichier sort.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_telechargement_nomme_chaque_fournisseur_trop_long_une_fois(pool: MySqlPool) {
    let m = montage(&pool).await;
    let autre = supplier(&pool, &m.seeded).await;
    let f3 = open_invoice(&pool, &m.seeded, autre, "FF-3").await;
    let batch = lot(&m, &[f3, m.f1, m.f2]).await;
    let nom_a = format!("Alpha, Bêta {}", "x".repeat(60));
    let nom_b = "é".repeat(71);
    poser_nom(&pool, "contacts", autre, &nom_a).await;
    poser_nom(&pool, "contacts", m.supplier, &nom_b).await;

    let (statut, body) = code(telecharger(&m, &m.compta, batch).await).await;

    assert_eq!(statut, 409, "{body}");
    assert_eq!(
        body["error"]["code"],
        "PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG"
    );
    assert_eq!(
        body["error"]["details"],
        json!({
            "paymentBatchId": batch,
            "maxLength": 70,
            "creditors": [
                { "contactId": autre, "contactName": nom_a, "length": 72 },
                { "contactId": m.supplier, "contactName": nom_b, "length": 71 },
            ]
        })
    );
    let message = body["error"]["message"].as_str().unwrap();
    assert!(
        message.contains(&format!("({nom_a} ; {nom_b})")),
        "{message}"
    );
    fichier_absent(&pool, batch).await;

    poser_nom(&pool, "contacts", autre, "Alpha SA").await;
    poser_nom(&pool, "contacts", m.supplier, &"é".repeat(70)).await;
    assert_eq!(telecharger(&m, &m.compta, batch).await.status(), 200);
}

/// AC-6 — la société au nom trop long, jugée avant les fournisseurs.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_telechargement_refuse_une_societe_au_nom_trop_long(pool: MySqlPool) {
    let m = montage(&pool).await;
    let batch = lot(&m, &[m.f1]).await;
    poser_nom(&pool, "companies", m.seeded.company_id, &"y".repeat(90)).await;
    poser_nom(&pool, "contacts", m.supplier, &"x".repeat(71)).await;

    let (statut, body) = code(telecharger(&m, &m.compta, batch).await).await;

    assert_eq!(statut, 409, "{body}");
    assert_eq!(body["error"]["code"], "PAYMENT_BATCH_COMPANY_NAME_TOO_LONG");
    assert_eq!(
        body["error"]["details"],
        json!({ "paymentBatchId": batch, "length": 90, "maxLength": 70 })
    );
    fichier_absent(&pool, batch).await;

    poser_nom(&pool, "companies", m.seeded.company_id, "Ma PME SA").await;
    poser_nom(&pool, "contacts", m.supplier, "Fournisseur SA").await;
    assert_eq!(telecharger(&m, &m.compta, batch).await.status(), 200);
}
