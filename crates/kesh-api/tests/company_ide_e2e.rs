//! Story 96-6 (#1959) — `PUT /api/v1/companies/current/ide` : ajouter, corriger
//! ou effacer le numéro IDE de la société après l'assistant.
//!
//! Avant la story, l'assistant (étape 5) était la seule écriture utilisateur de
//! l'IDE : un administrateur qui l'avait sauté, ou saisi de travers, ne pouvait
//! plus ni l'ajouter ni le corriger. Les IDE de ce fichier sont des numéros de
//! démonstration (clé de contrôle valide, jamais un numéro réel).

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use chrono::{NaiveDate, TimeDelta};
use common::{audit_actions, audit_count, audit_details, create_key_via_http};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::mail::MockMailer;
use kesh_api::middleware::rate_limit::RateLimiter;
use kesh_api::{AppState, build_router};
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::credit_note::NewCreditNote;
use kesh_db::entities::invoice::{NewInvoice, NewInvoiceLine};
use kesh_db::entities::user::{NewUser, Role};
use kesh_db::repositories::{
    bank_accounts, company_dunning_settings, contacts, credit_notes, invoices, users,
};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";
const ROUTE: &str = "/api/v1/companies/current/ide";

/// IDE de démonstration, forme normalisée (celle du seed) et son écriture à séparateurs.
const IDE_A: &str = "CHE109322551";
const IDE_A_FORMATE: &str = "CHE-109.322.551";
/// Second IDE de démonstration, de clé valide (somme pondérée 5-4-3-2-7-6-5-4, modulo 11).
const IDE_B: &str = "CHE100000006";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    mailer: MockMailer,
    documents: std::path::PathBuf,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn login(&self, username: &str, password: &str) -> String {
        let resp = self
            .client
            .post(self.url("/api/v1/auth/login"))
            .json(&json!({ "username": username, "password": password }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "connexion de {username}");
        let body: Value = resp.json().await.unwrap();
        body["accessToken"].as_str().unwrap().to_string()
    }

    /// La société telle que l'écran la relit (`GET`, non la réponse du `PUT`).
    async fn company(&self, token: &str) -> Value {
        let resp = self
            .client
            .get(self.url("/api/v1/companies/current"))
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        resp.json::<Value>().await.unwrap()["company"].clone()
    }

    /// `PUT …/ide` avec un corps quelconque : la clé `ideNumber` peut y manquer.
    async fn put_body(&self, token: &str, body: Value) -> reqwest::Response {
        self.client
            .put(self.url(ROUTE))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    async fn put_ide(&self, token: &str, ide: Value, version: i64) -> reqwest::Response {
        self.put_body(token, json!({ "ideNumber": ide, "version": version }))
            .await
    }

    async fn get_pdf(&self, token: &str, invoice_id: i64) -> reqwest::Response {
        self.client
            .get(self.url(&format!("/api/v1/invoices/{invoice_id}/pdf")))
            .bearer_auth(token)
            .send()
            .await
            .unwrap()
    }
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

/// Un dossier de documents propre au test : plusieurs tests y figent des PDF.
fn unique_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kesh-ide-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    let mut config = test_config();
    let documents = unique_dir();
    config.documents_dir = documents.to_string_lossy().to_string();
    let rate_limiter = RateLimiter::new(&config);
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
    let mailer = MockMailer::new();
    let state = AppState {
        pool,
        rate_limiter_password_change: Arc::new(kesh_api::middleware::rate_limit::RateLimiter::new(
            &config,
        )),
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
        mailer: Arc::new(mailer.clone()),
        smtp_ready: true,
        test_mock_mailer: None,
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: kesh_api::horloge::horloge_de_test(),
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
    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
        mailer,
        documents,
    }
}

/// Société complète, connexion Admin : `(app, jeton, company_id, admin_id)`.
async fn setup(pool: &MySqlPool) -> (TestApp, String, i64, i64) {
    let seeded = seed_accounting_company(pool)
        .await
        .expect("seed_accounting_company");
    let app = spawn_app(pool.clone()).await;
    let token = app.login("admin", ADMIN_PASSWORD).await;
    (app, token, seeded.company_id, seeded.admin_user_id)
}

/// Pose l'IDE directement (état d'avant la route : assistant ou démonstration).
async fn force_ide(pool: &MySqlPool, company_id: i64, ide: Option<&str>) {
    sqlx::query("UPDATE companies SET ide_number = ? WHERE id = ?")
        .bind(ide)
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn stored_ide(pool: &MySqlPool, company_id: i64) -> Option<String> {
    sqlx::query_scalar("SELECT ide_number FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn create_user(pool: &MySqlPool, company_id: i64, name: &str, role: Role) -> String {
    let password = "password-e2e-96-6";
    users::create(
        pool,
        NewUser {
            username: name.into(),
            password_hash: hash_password(password).expect("hash"),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap();
    password.to_string()
}

/// Le message d'un refus `400 VALIDATION_ERROR`.
async fn refus_400(resp: reqwest::Response, cas: &str) -> String {
    assert_eq!(resp.status(), 400, "{cas}");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{cas} : {body}");
    body["error"]["message"].as_str().unwrap().to_string()
}

/// Le texte des PDF de `kesh-qrbill` est écrit en chaînes hexadécimales
/// (`<48656C6C6F> Tj`) : on cherche le libellé sous cette forme.
fn pdf_contains(pdf: &[u8], text: &str) -> bool {
    let hex: String = text.bytes().map(|b| format!("{b:02X}")).collect();
    String::from_utf8_lossy(pdf).contains(&hex)
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// ---------------------------------------------------------------------------
// Pièces : société, banque, contact, facture, avoir
// ---------------------------------------------------------------------------

async fn seed_bank_and_contact(pool: &MySqlPool, company_id: i64, admin_id: i64) -> i64 {
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    contacts::create(
        pool,
        Acteur::utilisateur(admin_id),
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Personne,
            name: "Pia Rutschmann".into(),
            first_name: Some("Pia".into()),
            last_name: Some("Rutschmann".into()),
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Marktgasse".into()),
            address_building: Some("28".into()),
            address_postal_code: Some("9400".into()),
            address_city: Some("Rorschach".into()),
            address_country: Some("CH".into()),
            email: Some("pia@example.ch".into()),
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
        },
    )
    .await
    .unwrap()
    .id
}

async fn seed_validated_invoice(
    pool: &MySqlPool,
    company_id: i64,
    admin_id: i64,
    contact_id: i64,
) -> i64 {
    let (invoice, _) = invoices::create(
        pool,
        Acteur::utilisateur(admin_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id,
            contact_id,
            date: NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(),
            due_date: Some(NaiveDate::from_ymd_opt(2026, 5, 14).unwrap()),
            payment_terms: Some("30 jours net".into()),
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Ligne".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(8.10),
            }],
            project_id: None,
        },
    )
    .await
    .unwrap();
    invoices::validate_invoice(pool, company_id, invoice.id, Acteur::utilisateur(admin_id))
        .await
        .expect("validation");
    invoice.id
}

/// Société complète + banque + contact + facture validée, jamais ouverte :
/// `(app, jeton, company_id, admin_id, contact_id, invoice_id)`.
async fn setup_with_invoice(pool: &MySqlPool) -> (TestApp, String, i64, i64, i64, i64) {
    let (app, token, company_id, admin_id) = setup(pool).await;
    let contact_id = seed_bank_and_contact(pool, company_id, admin_id).await;
    let invoice_id = seed_validated_invoice(pool, company_id, admin_id, contact_id).await;
    (app, token, company_id, admin_id, contact_id, invoice_id)
}

// ---------------------------------------------------------------------------
// AC 1 — ajout
// ---------------------------------------------------------------------------

/// AC 1 — l'IDE s'ajoute sous toutes ses écritures ; relu par `GET`, il est
/// normalisé ; `version` monte d'un cran.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_ide_is_added_under_every_accepted_spelling(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    for saisie in [
        "CHE-109.322.551",
        "CHE109322551",
        "che-109.322.551",
        "  CHE-109.322.551  ",
        "CHE-109.322.551 MWST",
        "CHE-109.322.551 TVA",
        "CHE-109.322.551 IVA",
        "CHE-109.322\u{a0}551",
    ] {
        force_ide(&pool, company_id, None).await;
        let version = app.company(&token).await["version"].as_i64().unwrap();
        let resp = app.put_ide(&token, json!(saisie), version).await;
        assert_eq!(resp.status(), 200, "{saisie:?}");
        let put: Value = resp.json().await.unwrap();
        assert_eq!(put["ideNumber"], IDE_A, "{saisie:?}");

        let after = app.company(&token).await;
        assert_eq!(after["ideNumber"], IDE_A, "{saisie:?}");
        assert_eq!(
            after["version"].as_i64().unwrap(),
            version + 1,
            "{saisie:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// AC 2 — correction
// ---------------------------------------------------------------------------

/// AC 2 — un autre IDE valide remplace le premier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_ide_is_corrected(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, Some(IDE_A)).await;
    let version = app.company(&token).await["version"].as_i64().unwrap();

    let resp = app.put_ide(&token, json!("CHE-100.000.006"), version).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(stored_ide(&pool, company_id).await.as_deref(), Some(IDE_B));
    assert_eq!(app.company(&token).await["ideNumber"], IDE_B);
}

// ---------------------------------------------------------------------------
// AC 3 — effacement, clé absente
// ---------------------------------------------------------------------------

/// AC 3 — `null`, `""` et `"   "` effacent : colonne `NULL`, version +1, l'audit
/// garde l'ancienne valeur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn null_empty_and_blank_erase_the_ide(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    for (i, effacement) in [json!(null), json!(""), json!("   ")]
        .into_iter()
        .enumerate()
    {
        force_ide(&pool, company_id, Some(IDE_A)).await;
        let version = app.company(&token).await["version"].as_i64().unwrap();
        let resp = app.put_ide(&token, effacement.clone(), version).await;
        assert_eq!(resp.status(), 200, "{effacement}");
        assert_eq!(stored_ide(&pool, company_id).await, None, "{effacement}");
        let after = app.company(&token).await;
        assert!(after["ideNumber"].is_null(), "{effacement}");
        assert_eq!(after["version"].as_i64().unwrap(), version + 1);

        let details = audit_details(&pool, "company", company_id, "company.updated")
            .await
            .expect("details_json");
        assert_eq!(
            details,
            json!({ "before": { "ide_number": IDE_A }, "after": { "ide_number": null } }),
            "passe {i}"
        );
    }
}

/// AC 3 — la clé `ideNumber` est exigée : absente, 400, jamais un effacement ;
/// colonne, version et audit inchangés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_absent_key_is_refused_and_never_an_erasure(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, Some(IDE_A)).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();
    let audits = audit_count(&pool).await;

    let message = refus_400(
        app.put_body(&token, json!({ "version": version })).await,
        "clé absente",
    )
    .await;
    assert!(message.contains("ideNumber"), "{message}");

    assert_eq!(stored_ide(&pool, company_id).await.as_deref(), Some(IDE_A));
    assert_eq!(app.company(&token).await, before);
    assert_eq!(audit_count(&pool).await, audits);
}

// ---------------------------------------------------------------------------
// AC 4 — contrôle identique à l'assistant
// ---------------------------------------------------------------------------

/// AC 4 — forme fausse, clé fausse, invisibles, « - » seul et « . » seul : 400
/// `Numéro IDE invalide : …`, rien d'écrit, aucun audit — jamais un effacement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn invalid_numbers_are_refused_and_nothing_is_written(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, Some(IDE_A)).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();
    let audits = audit_count(&pool).await;

    for saisie in [
        "CHE-123.456.789",
        "CHE12345",
        "ABC109322551",
        "CHE-109.322.551\u{200b}",
        "CHE\u{200b}109322551",
        "-",
        ".",
        "CHE-109.322.55X",
    ] {
        let message = refus_400(
            app.put_ide(&token, json!(saisie), version).await,
            &format!("{saisie:?}"),
        )
        .await;
        assert!(
            message.starts_with("Numéro IDE invalide : "),
            "{saisie:?} : {message}"
        );
    }
    assert_eq!(stored_ide(&pool, company_id).await.as_deref(), Some(IDE_A));
    assert_eq!(app.company(&token).await, before);
    assert_eq!(audit_count(&pool).await, audits);
}

/// AC 4 — le contrôle porte aussi sur une société sans IDE : « - » seul n'y est
/// pas un « déjà vide » mais un refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_lone_separator_is_refused_even_when_there_is_no_ide(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, None).await;
    let version = app.company(&token).await["version"].as_i64().unwrap();
    for saisie in ["-", "."] {
        refus_400(app.put_ide(&token, json!(saisie), version).await, saisie).await;
    }
    assert_eq!(stored_ide(&pool, company_id).await, None);
}

// ---------------------------------------------------------------------------
// AC 5 — verrou optimiste
// ---------------------------------------------------------------------------

/// AC 5 — version périmée : 409 `OPTIMISTIC_LOCK_CONFLICT`, rien d'écrit ; un
/// numéro invalide à version périmée est un 400 (la forme se juge avant).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_stale_version_is_a_409_and_an_invalid_number_at_it_a_400(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, Some(IDE_A)).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();

    let resp = app.put_ide(&token, json!(IDE_B), version - 1).await;
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "OPTIMISTIC_LOCK_CONFLICT");
    assert_eq!(app.company(&token).await, before);

    refus_400(
        app.put_ide(&token, json!("CHE-123.456.789"), version - 1)
            .await,
        "invalide à version périmée",
    )
    .await;
    assert_eq!(app.company(&token).await, before);
}

// ---------------------------------------------------------------------------
// AC 6, 7 — no-op, audit
// ---------------------------------------------------------------------------

/// AC 6 — le même IDE, même sous une autre écriture : 200, `version` inchangée,
/// aucun audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_identical_ide_is_a_no_op_without_audit(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, Some(IDE_A)).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();

    for saisie in [IDE_A_FORMATE, IDE_A, "CHE-109.322.551 MWST"] {
        let resp = app.put_ide(&token, json!(saisie), version).await;
        assert_eq!(resp.status(), 200, "{saisie}");
    }
    assert_eq!(app.company(&token).await, before);
    assert_eq!(audit_actions(&pool, "company", company_id).await.len(), 0);
}

/// AC 6 — effacer une société qui n'a pas d'IDE est aussi un no-op.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn erasing_an_absent_ide_is_a_no_op(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    force_ide(&pool, company_id, None).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();

    let resp = app.put_ide(&token, json!(null), version).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(app.company(&token).await, before);
    assert_eq!(audit_actions(&pool, "company", company_id).await.len(), 0);
}

/// AC 7 — un changement effectif écrit **une** ligne `company.updated`, de la
/// forme `{before, after}`, par l'administrateur en session ; l'ajout porte
/// `before.ide_number = null` (clé présente, jamais absente).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_audit_entry_carries_the_ide_only(pool: MySqlPool) {
    let (app, token, company_id, admin_id) = setup(&pool).await;
    force_ide(&pool, company_id, None).await;
    let version = app.company(&token).await["version"].as_i64().unwrap();

    let resp = app.put_ide(&token, json!(IDE_A_FORMATE), version).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        audit_actions(&pool, "company", company_id).await,
        vec!["company.updated".to_string()]
    );
    let details = audit_details(&pool, "company", company_id, "company.updated")
        .await
        .expect("details_json");
    assert_eq!(
        details,
        json!({ "before": { "ide_number": null }, "after": { "ide_number": IDE_A } })
    );
    assert!(
        details["before"]
            .as_object()
            .unwrap()
            .contains_key("ide_number"),
        "clé absente ≠ null"
    );
    let actor = common::audit_actor(&pool, "company", company_id, "company.updated").await;
    assert_eq!(actor.0, "user");
    assert_eq!(actor.1, None);
    assert_eq!(actor.2, admin_id);
}

// ---------------------------------------------------------------------------
// AC 8 — droits
// ---------------------------------------------------------------------------

/// AC 8 — Comptable et Consultation : 403 ; une clé d'API, même en écriture :
/// 403 ; non connecté : 401. Rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn only_an_administrator_in_session_may_change_the_ide(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();

    for (name, role) in [
        ("comptaide", Role::Comptable),
        ("consultide", Role::Consultation),
    ] {
        let password = create_user(&pool, company_id, name, role).await;
        let user_token = app.login(name, &password).await;
        let resp = app.put_ide(&user_token, json!(IDE_A), version).await;
        assert_eq!(resp.status(), 403, "{name}");
    }
    let (_, key) =
        create_key_via_http(&app.client, &app.base_url, &token, "cle-ide", "read-write").await;
    let resp = app.put_ide(&key, json!(IDE_A), version).await;
    assert_eq!(resp.status(), 403, "clé d'API");

    let resp = app
        .client
        .put(app.url(ROUTE))
        .json(&json!({ "ideNumber": IDE_A, "version": version }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "non connecté");

    assert_eq!(app.company(&token).await, before);
    assert_eq!(stored_ide(&pool, company_id).await, None);
}

// ---------------------------------------------------------------------------
// AC 9 — rien d'autre ne bouge
// ---------------------------------------------------------------------------

/// AC 9 — nom, prénom, nom de famille, adresse, e-mail, téléphone, site, devises
/// et `is_stub` : tous les champs de la société, sauf l'IDE et `version`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn nothing_else_of_the_company_moves(pool: MySqlPool) {
    let (app, token, company_id, _) = setup(&pool).await;
    sqlx::query(
        "UPDATE companies SET first_name = 'Prénom Essai', last_name = 'Nom Essai', \
         email = 'reply@demo.ch', phone = '+41 21 123 45 67', website = 'https://demo.ch' \
         WHERE id = ?",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    force_ide(&pool, company_id, Some(IDE_A)).await;
    let row_before: Vec<String> = company_row(&pool, company_id).await;
    let before = app.company(&token).await;
    let version = before["version"].as_i64().unwrap();

    assert_eq!(
        app.put_ide(&token, json!(IDE_B), version).await.status(),
        200
    );

    let after = app.company(&token).await;
    let strip = |v: &Value| {
        let mut v = v.clone();
        let o = v.as_object_mut().unwrap();
        o.remove("ideNumber");
        o.remove("version");
        v
    };
    assert_eq!(strip(&after), strip(&before));
    for champ in ["firstName", "lastName", "email", "phone", "website"] {
        assert!(!before[champ].is_null(), "montage : {champ} non posé");
    }
    // Toutes les colonnes, sauf `ide_number`, `version` et l'horodatage de mise à jour.
    let row_after = company_row(&pool, company_id).await;
    assert_eq!(row_before.len(), row_after.len());
    let diff: Vec<usize> = (0..row_before.len())
        .filter(|i| row_before[*i] != row_after[*i])
        .collect();
    assert!(
        diff.len() <= 3,
        "colonnes changées : {diff:?} (ide_number, version, updated_at au plus)"
    );
}

/// Les colonnes de la société, en texte (`CAST … AS CHAR`), dans l'ordre du schéma.
async fn company_row(pool: &MySqlPool, company_id: i64) -> Vec<String> {
    let cols: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_schema = DATABASE() AND table_name = 'companies' ORDER BY ordinal_position",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let select = cols
        .iter()
        .map(|c| format!("IFNULL(CAST(`{c}` AS CHAR), '<NULL>')"))
        .collect::<Vec<_>>()
        .join(", ");
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {select} FROM companies WHERE id = ?"
    )))
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    use sqlx::Row;
    (0..cols.len()).map(|i| row.get::<String, _>(i)).collect()
}

// ---------------------------------------------------------------------------
// AC 10 — pièces émises
// ---------------------------------------------------------------------------

/// AC 10 (a) — une facture au PDF figé garde ses octets et son SHA-256 après le
/// changement de l'IDE, et le refigeage d'un PDF intact reste en 409
/// `INVOICE_PDF_PRESENT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_frozen_pdf_keeps_its_bytes_and_refreeze_does_not_correct_it(pool: MySqlPool) {
    let (app, token, company_id, _, _, invoice_id) = setup_with_invoice(&pool).await;
    force_ide(&pool, company_id, Some(IDE_B)).await;
    let first = app.get_pdf(&token, invoice_id).await;
    assert_eq!(first.status(), 200);
    let first = first.bytes().await.unwrap().to_vec();
    assert!(pdf_contains(&first, IDE_B), "l'IDE du moment est imprimé");
    let sha_before = sha256(&first);

    let version = app.company(&token).await["version"].as_i64().unwrap();
    assert_eq!(
        app.put_ide(&token, json!(IDE_A), version).await.status(),
        200
    );

    let second = app
        .get_pdf(&token, invoice_id)
        .await
        .bytes()
        .await
        .unwrap()
        .to_vec();
    assert_eq!(sha256(&second), sha_before, "octets figés");
    assert!(pdf_contains(&second, IDE_B));
    assert!(!pdf_contains(&second, IDE_A));
    let sha_column: Option<String> =
        sqlx::query_scalar("SELECT pdf_sha256 FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sha_column.as_deref(), Some(sha_before.as_str()));

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/pdf/refreeze")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVOICE_PDF_PRESENT");
    let third = app
        .get_pdf(&token, invoice_id)
        .await
        .bytes()
        .await
        .unwrap()
        .to_vec();
    assert_eq!(sha256(&third), sha_before);
}

/// AC 10 (b) et AC 3 — une facture validée **jamais ouverte** prend l'IDE du moment
/// à son premier rendu ; effacé, la ligne IDE n'est plus imprimée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_unfrozen_invoice_takes_the_ide_of_the_moment(pool: MySqlPool) {
    let (app, token, company_id, admin_id, contact_id, invoice_id) =
        setup_with_invoice(&pool).await;
    let autre = seed_validated_invoice(&pool, company_id, admin_id, contact_id).await;
    force_ide(&pool, company_id, None).await;
    let version = app.company(&token).await["version"].as_i64().unwrap();

    assert_eq!(
        app.put_ide(&token, json!(IDE_A_FORMATE), version)
            .await
            .status(),
        200
    );
    let pdf = app
        .get_pdf(&token, invoice_id)
        .await
        .bytes()
        .await
        .unwrap()
        .to_vec();
    assert!(
        pdf_contains(&pdf, IDE_A),
        "le premier rendu porte le nouvel IDE"
    );

    let version = app.company(&token).await["version"].as_i64().unwrap();
    assert_eq!(
        app.put_ide(&token, json!(null), version).await.status(),
        200
    );
    let pdf = app
        .get_pdf(&token, autre)
        .await
        .bytes()
        .await
        .unwrap()
        .to_vec();
    assert!(
        !pdf_contains(&pdf, IDE_A),
        "effacé, l'IDE n'est plus imprimé"
    );
    assert!(
        pdf.starts_with(b"%PDF-"),
        "le PDF se produit sans IDE (facultatif)"
    );
}

/// AC 10 (c) — un avoir et un rappel produits ensuite portent le nouvel IDE.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_credit_note_and_a_reminder_take_the_new_ide(pool: MySqlPool) {
    let (app, token, company_id, admin_id, contact_id, invoice_id) =
        setup_with_invoice(&pool).await;
    // Le rappel va sur une autre facture : l'avoir de la première la solde.
    let a_relancer = seed_validated_invoice(&pool, company_id, admin_id, contact_id).await;
    let avoir = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id,
            invoice_id,
            date: NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        },
        Acteur::utilisateur(admin_id),
    )
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    force_ide(&pool, company_id, None).await;
    let version = app.company(&token).await["version"].as_i64().unwrap();
    assert_eq!(
        app.put_ide(&token, json!(IDE_A), version).await.status(),
        200
    );

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/credit-notes/{}/pdf",
            avoir.credit_note.id
        )))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert!(pdf_contains(&resp.bytes().await.unwrap(), IDE_A), "avoir");

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{a_relancer}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps du rappel." }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let corps = resp.text().await.unwrap();
    assert_eq!(status, 201, "envoi du rappel : {corps}");
    let sent = app.mailer.sent_emails();
    assert_eq!(sent.len(), 1);
    assert!(pdf_contains(&sent[0].attachment_bytes, IDE_A), "rappel");
    assert!(app.documents.exists());
}
