//! Story 66-1a (#1771) — l'e-mail d'essai de l'Administrateur, au niveau de la route :
//! `POST /api/v1/admin/email-test` (AC1 à AC9, AC11 à AC14).
//!
//! Montage de `invoice_send_email_e2e.rs` : `AppState` littéral, serveur Axum réel sur
//! `127.0.0.1:0`, `MockMailer` (capture) ou `SmtpMailer::pour_test` vers le faux serveur
//! SMTP scripté (`common::faux_serveur_smtp`). La classification elle-même (AC10) est dans
//! `mail_classify.rs`.

mod common;

use kesh_db::entities::Acteur;
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use axum::response::IntoResponse;
use chrono::{NaiveDate, TimeDelta, TimeZone, Utc};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::mail::assainir::base64;
use kesh_api::mail::{
    Echeances, Mailer, MockMailer, SecretsSmtp, SmtpFailure, SmtpFailureKind, SmtpMailer,
    SmtpPhase, TexteServeurBrut, assainir,
};
use kesh_api::middleware::rate_limit::RateLimiter;
use kesh_api::routes::invoice_pdf_service::{PdfDocument, render_document};
use kesh_api::{AppState, build_router};
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::invoice::{NewInvoice, NewInvoiceLine};
use kesh_db::entities::user::{NewUser, Role};
use kesh_db::repositories::{bank_accounts, companies, contacts, invoices, users};
use kesh_db::test_fixtures::seed_accounting_company;
use kesh_qrbill::analyse_filigrane::{bloc_du_filigrane, couleur_de_remplissage_avant};
use kesh_qrbill::empreinte::{operations, textes};
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use common::capture_trace::CaptureTrace;
use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script};
use common::sommes_de_controle::{auto_increments, sommes_de_controle};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";
const ROUTE: &str = "/api/v1/admin/email-test";
const SMTP_UTILISATEUR: &str = "kesh-essai";
const SMTP_MOT_DE_PASSE: &str = "Secret-De-Test-66";
const SMTP_EXPEDITEUR: &str = "noreply@kesh.test";
/// L'instant de l'horloge arrêtée : le 28 novembre 2026 à Zurich.
const JOUR: (i32, u32, u32) = (2026, 11, 28);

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

fn i18n() -> Arc<kesh_i18n::I18nBundle> {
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

/// Le montage d'un essai : le mailer, la garde SMTP, les limiteurs (partagés si l'on veut
/// les observer), la configuration.
struct Montage {
    mailer: Arc<dyn Mailer>,
    smtp_ready: bool,
    limiteur_essai: Arc<RateLimiter<(i64, i64)>>,
    limiteur_factures: Arc<RateLimiter<(i64, i64)>>,
    config: Config,
    test_mock_mailer: Option<MockMailer>,
}

impl Montage {
    fn avec(mailer: Arc<dyn Mailer>) -> Self {
        Self {
            mailer,
            smtp_ready: true,
            limiteur_essai: Arc::new(kesh_api::build_email_test_rate_limiter()),
            limiteur_factures: Arc::new(kesh_api::build_send_email_rate_limiter()),
            config: test_config(),
            test_mock_mailer: None,
        }
    }
}

async fn spawn(pool: MySqlPool, m: Montage) -> TestApp {
    let config = m.config;
    let rate_limiter = RateLimiter::new(&config);
    let i18n = i18n();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let instant = Utc
        .with_ymd_and_hms(JOUR.0, JOUR.1, JOUR.2, 10, 0, 0)
        .unwrap();
    let state = AppState {
        pool,
        rate_limiter_password_change: Arc::new(kesh_api::middleware::rate_limit::RateLimiter::new(
            &config,
        )),
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        rate_limiter_recovery: Arc::new(kesh_api::build_recovery_rate_limiter()),
        rate_limiter_send_email: m.limiteur_factures,
        rate_limiter_email_test: m.limiteur_essai,
        i18n,
        users_exist: Arc::new(AtomicBool::new(true)),
        mailer: m.mailer,
        smtp_ready: m.smtp_ready,
        test_mock_mailer: m.test_mock_mailer,
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: kesh_api::horloge::horloge_de_test(),
        rate_source: Arc::new(kesh_api::exchange_rates::MockRateSource::new()),
        rate_fetch_lock: Arc::new(tokio::sync::Mutex::new(())),
        rate_fetch_memo: Arc::default(),
        rate_login_trigger: Arc::new(std::sync::Mutex::new(Some(std::time::Instant::now()))),
        test_rate_source: None,
        provider_downloads: Default::default(),
    };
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
    assert_eq!(resp.status(), 200, "login {username}");
    let body: Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

async fn essai(app: &TestApp, jeton: &str, corps: Value) -> reqwest::Response {
    app.client
        .post(app.url(ROUTE))
        .bearer_auth(jeton)
        .json(&corps)
        .send()
        .await
        .unwrap()
}

async fn seed(pool: &MySqlPool) -> (i64, i64) {
    let s = seed_accounting_company(pool).await.expect("seed");
    (s.admin_user_id, s.company_id)
}

async fn utilisateur(pool: &MySqlPool, company_id: i64, nom: &str, role: Role) {
    users::create(
        pool,
        NewUser {
            username: nom.into(),
            password_hash: hash_password("password-66-1a-e2e").unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap();
}

async fn audits_essai(pool: &MySqlPool) -> Vec<(i64, String, i64, Value)> {
    let lignes: Vec<(i64, String, i64, Option<Value>)> = sqlx::query_as(
        "SELECT user_id, entity_type, entity_id, details_json FROM audit_log \
         WHERE action = 'admin.email_test' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(u, t, i, d)| (u, t, i, d.unwrap_or(Value::Null)))
        .collect()
}

/// Un contact à adresse complète et une facture validée d'une ligne.
async fn facture_validee(pool: &MySqlPool, company_id: i64, user_id: i64) -> i64 {
    let contact = contacts::create(
        pool,
        Acteur::utilisateur(user_id),
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Entreprise,
            name: "Client Court SA".into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Rue".into()),
            address_building: Some("2".into()),
            address_postal_code: Some("2000".into()),
            address_city: Some("Neuchâtel".into()),
            address_country: Some("CH".into()),
            email: None,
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
    .unwrap();
    let (invoice, _) = invoices::create(
        pool,
        Acteur::utilisateur(user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id,
            contact_id: contact.id,
            date: NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(),
            due_date: Some(NaiveDate::from_ymd_opt(2026, 5, 14).unwrap()),
            payment_terms: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(8.10),
            }],
            project_id: None,
        },
    )
    .await
    .unwrap();
    invoices::validate_invoice(pool, company_id, invoice.id, Acteur::utilisateur(user_id))
        .await
        .expect("validation");
    invoice.id
}

/// Le calcul de la clé d'un IBAN suisse (mod 97) : `CH` + clé + BBAN.
fn iban_ch(bban: &str) -> String {
    let chiffres: String = format!("{bban}121700")
        .chars()
        .map(|c| c.to_digit(36).unwrap().to_string())
        .collect();
    let reste = chiffres
        .chars()
        .fold(0u32, |r, c| (r * 10 + c.to_digit(10).unwrap()) % 97);
    format!("CH{:02}{bban}", 98 - reste)
}

async fn compte_principal(pool: &MySqlPool, company_id: i64, iban: &str, qr: Option<&str>) {
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "Banque 66".into(),
            iban: iban.into(),
            qr_iban: qr.map(String::from),
            is_primary: true,
        },
    )
    .await
    .unwrap();
}

/// La réponse HTTP qu'un `AppError` produirait : statut et corps JSON.
async fn reponse_de(err: kesh_api::errors::AppError) -> (u16, Value) {
    let resp = err.into_response();
    let statut = resp.status().as_u16();
    let octets = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    (statut, serde_json::from_slice(&octets).unwrap())
}

async fn rendu_de_la_facture(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
) -> Result<Vec<u8>, kesh_api::errors::AppError> {
    let company = companies::find_by_id(pool, company_id)
        .await
        .unwrap()
        .unwrap();
    render_document(
        pool,
        &i18n(),
        kesh_i18n::Locale::FrCh,
        &company,
        invoice_id,
        PdfDocument::Invoice,
    )
    .await
    .map(|r| r.bytes)
}

/// Le texte d'un PDF, `Tj` bout à bout.
fn texte_du_pdf(octets: &[u8]) -> String {
    textes(octets)
        .into_iter()
        .map(|(_, _, t)| t)
        .collect::<Vec<_>>()
        .join("\n")
}

/// La recherche d'un IBAN dans un texte, sous ses deux formes : compacte et groupée par
/// quatre.
fn porte_l_iban(texte: &str, iban: &str) -> bool {
    let groupe = iban
        .chars()
        .collect::<Vec<_>>()
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ");
    texte.contains(iban) || texte.contains(&groupe)
}

// ---------------------------------------------------------------------------
// AC1, AC2 — droits
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac1_administrateur_seul_et_rien_ne_part_pour_les_refuses(pool: MySqlPool) {
    let (_, company_id) = seed(&pool).await;
    utilisateur(&pool, company_id, "compta", Role::Comptable).await;
    utilisateur(&pool, company_id, "lecteur", Role::Consultation).await;
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;

    let sans_session = app
        .client
        .post(app.url(ROUTE))
        .json(&json!({ "to": "dest@example.ch" }))
        .send()
        .await
        .unwrap();
    assert_eq!(sans_session.status(), 401);
    for nom in ["compta", "lecteur"] {
        let jeton = login(&app, nom, "password-66-1a-e2e").await;
        let r = essai(&app, &jeton, json!({ "to": "dest@example.ch" })).await;
        assert_eq!(r.status(), 403, "{nom}");
        let corps: Value = r.json().await.unwrap();
        assert_eq!(corps["error"]["code"], "FORBIDDEN", "{nom} : {corps}");
    }
    assert!(mock.sent_emails().is_empty(), "rien ne part pour un refus");
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let r = essai(&app, &admin, json!({ "to": "dest@example.ch" })).await;
    assert_eq!(r.status(), 200);
    assert_eq!(mock.sent_emails().len(), 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac2_les_cles_d_api_sont_refusees(pool: MySqlPool) {
    seed(&pool).await;
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    for (portee, code) in [
        ("read-write", "API_KEY_ADMIN_FORBIDDEN"),
        ("read", "API_KEY_READ_ONLY"),
    ] {
        let (_, cle) = common::audit_traces::create_key_via_http(
            &app.client,
            &app.base_url,
            &admin,
            &format!("cle {portee}"),
            portee,
        )
        .await;
        let r = essai(&app, &cle, json!({ "to": "dest@example.ch" })).await;
        assert_eq!(r.status(), 403, "{portee}");
        let corps: Value = r.json().await.unwrap();
        assert_eq!(corps["error"]["code"], code, "{portee} : {corps}");
    }
    assert!(mock.sent_emails().is_empty());
}

// ---------------------------------------------------------------------------
// AC3, AC4 — corps, SMTP absent
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_corps_refuses_en_400_enveloppe_sans_rien_consommer(pool: MySqlPool) {
    seed(&pool).await;
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let mut corps_json = vec![
        json!({}),
        json!({ "to": "" }),
        json!({ "to": "   " }),
        json!({ "to": format!("{}@b.ch", "a".repeat(316)) }),
        json!({ "to": "pas une adresse" }),
        json!({ "to": "Nom <a@b.ch>" }),
        json!({ "to": "<a@b.ch>" }),
        json!({ "to": "Nom<a@b.ch>" }),
        json!({ "to": "a@b.ch\r\nBcc: x@y.ch" }),
        json!({ "to": "a@b.ch, c@d.ch" }),
        json!({ "to": "a@b.ch,c@d.ch" }),
        json!({ "to": "a@b.ch", "language": "ES" }),
        json!({ "to": "a@b.ch", "subject": "texte libre" }),
        json!({ "to": "a@b.ch", "body": "texte libre" }),
    ];
    // 321 caractères exactement : le message dit le maximum.
    assert_eq!(corps_json[3]["to"].as_str().unwrap().chars().count(), 321);
    let mut reponses = Vec::new();
    for c in corps_json.drain(..) {
        reponses.push((c.to_string(), essai(&app, &admin, c).await));
    }
    // Corps illisibles : pas du JSON, Content-Type absent, corps vide.
    for (nom, requete) in [
        (
            "pas du JSON",
            app.client
                .post(app.url(ROUTE))
                .bearer_auth(&admin)
                .header("Content-Type", "application/json")
                .body("{pas du json"),
        ),
        (
            "Content-Type absent",
            app.client
                .post(app.url(ROUTE))
                .bearer_auth(&admin)
                .body(r#"{"to":"a@b.ch"}"#),
        ),
        (
            "corps vide",
            app.client
                .post(app.url(ROUTE))
                .bearer_auth(&admin)
                .header("Content-Type", "application/json"),
        ),
    ] {
        reponses.push((nom.to_string(), requete.send().await.unwrap()));
    }
    for (nom, r) in reponses {
        assert_eq!(r.status(), 400, "{nom}");
        let corps: Value = r.json().await.unwrap_or(Value::Null);
        assert_eq!(
            corps["error"]["code"], "VALIDATION_ERROR",
            "{nom} : enveloppe de Kesh attendue, reçu {corps}"
        );
        if nom.contains("aaaa") {
            assert!(
                corps["error"]["message"].as_str().unwrap().contains("320"),
                "{corps}"
            );
        }
    }
    assert!(mock.sent_emails().is_empty(), "rien envoyé");
    assert!(audits_essai(&pool).await.is_empty(), "rien audité");
    // Créneau non consommé.
    let r = essai(&app, &admin, json!({ "to": "dest@example.ch" })).await;
    assert_eq!(r.status(), 200);
}

/// Un corps au-delà du plafond d'axum rend un message qui le dit (et non « JSON invalide »).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_un_corps_trop_gros_le_dit(pool: MySqlPool) {
    seed(&pool).await;
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let r = app
        .client
        .post(app.url(ROUTE))
        .bearer_auth(&admin)
        .header("Content-Type", "application/json")
        .body(format!(
            r#"{{"to":"{}@b.ch"}}"#,
            "a".repeat(3 * 1024 * 1024)
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
    let corps: Value = r.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "VALIDATION_ERROR");
    let message = corps["error"]["message"].as_str().unwrap();
    assert!(message.contains("trop volumineux"), "{message}");
    assert!(mock.sent_emails().is_empty());
    assert!(audits_essai(&pool).await.is_empty());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_smtp_absent_rend_412_sans_rien_consommer(pool: MySqlPool) {
    seed(&pool).await;
    let mock = MockMailer::new();
    let limiteur = Arc::new(kesh_api::build_email_test_rate_limiter());
    let mut m = Montage::avec(Arc::new(mock.clone()));
    m.smtp_ready = false;
    m.limiteur_essai = limiteur.clone();
    let app = spawn(pool.clone(), m).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let r = essai(&app, &admin, json!({ "to": "dest@example.ch" })).await;
    assert_eq!(r.status(), 412);
    let corps: Value = r.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "SMTP_NOT_CONFIGURED");
    assert!(mock.sent_emails().is_empty());
    assert!(audits_essai(&pool).await.is_empty());
    // Le même limiteur, sous une installation dont le SMTP est prêt : le créneau est libre.
    let mut m2 = Montage::avec(Arc::new(mock.clone()));
    m2.limiteur_essai = limiteur;
    let app2 = spawn(pool.clone(), m2).await;
    let admin2 = login(&app2, "admin", TEST_ADMIN_PASSWORD).await;
    assert_eq!(
        essai(&app2, &admin2, json!({ "to": "dest@example.ch" }))
            .await
            .status(),
        200
    );
}

/// AC4 (b) — une société incomplète est refusée **comme une facture** de cette société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4b_societe_incomplete_refusee_comme_une_facture(pool: MySqlPool) {
    let (admin_id, company_id) = seed(&pool).await;
    compte_principal(&pool, company_id, "CH9300762011623852957", None).await;
    let facture = facture_validee(&pool, company_id, admin_id).await;
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let lignes_longues: String = (1..=22)
        .map(|i| format!("Ligne d'adresse numéro {i} assez longue"))
        .collect::<Vec<_>>()
        .join("\n");
    let cas: [(&str, &str, &str, &str); 4] = [
        (
            "sans NPA",
            "address_postal_code",
            "''",
            "INVOICE_NOT_PDF_READY",
        ),
        (
            "sans localité",
            "address_city",
            "''",
            "INVOICE_NOT_PDF_READY",
        ),
        (
            "nom hors SIX",
            "name",
            "'CI Test Company ✓'",
            "INVOICE_NOT_PDF_READY",
        ),
        (
            "en-tête débordant",
            "address",
            "?",
            "INVOICE_PDF_HEADER_OVERFLOW",
        ),
    ];
    for (nom, colonne, valeur, code) in cas {
        let sql = format!("UPDATE companies SET {colonne} = {valeur} WHERE id = ?");
        let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()));
        if valeur == "?" {
            q = q.bind(&lignes_longues);
        }
        q.bind(company_id).execute(&pool).await.unwrap();
        if nom == "en-tête débordant" {
            sqlx::query(
                "UPDATE companies SET ide_number = 'CHE109322551', phone = '+41 32 555 01 02', \
                 email = 'info@ci-test.ch', website = 'https://ci-test.ch' WHERE id = ?",
            )
            .bind(company_id)
            .execute(&pool)
            .await
            .unwrap();
        }
        let (statut_facture, corps_facture) = reponse_de(
            rendu_de_la_facture(&pool, company_id, facture)
                .await
                .expect_err(nom),
        )
        .await;
        let r = essai(&app, &admin, json!({ "to": "dest@example.ch" })).await;
        let statut = r.status().as_u16();
        let corps: Value = r.json().await.unwrap();
        assert_eq!((statut, statut_facture), (400, 400), "{nom} : {corps}");
        assert_eq!(corps["error"]["code"], code, "{nom}");
        assert_eq!(corps_facture["error"]["code"], code, "{nom}");
        assert_eq!(
            corps["error"]["message"], corps_facture["error"]["message"],
            "{nom} : le même message qu'une facture"
        );
        assert!(mock.sent_emails().is_empty(), "{nom} : rien envoyé");
        assert!(audits_essai(&pool).await.is_empty(), "{nom} : rien audité");
        // La société complétée, un essai immédiat passe : créneau non consommé.
        sqlx::query(
            "UPDATE companies SET name = 'CI Test Company', address = 'Test Address 1\n1000 Lausanne', \
             address_postal_code = '1000', address_city = 'Lausanne' WHERE id = ?",
        )
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    }
    let r = essai(&app, &admin, json!({ "to": "dest@example.ch" })).await;
    assert_eq!(r.status(), 200, "société complétée");
}

// ---------------------------------------------------------------------------
// AC5, AC6, AC7 — le courriel et le spécimen
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac5_un_essai_reussi_rend_delivered_et_part_avec_le_specimen(pool: MySqlPool) {
    let (_, company_id) = seed(&pool).await;
    sqlx::query("UPDATE companies SET email = 'info@ci-test.ch' WHERE id = ?")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let r = essai(&app, &admin, json!({ "to": "  dest@example.ch \t" })).await;
    assert_eq!(r.status(), 200);
    let corps: Value = r.json().await.unwrap();
    assert_eq!(
        corps,
        json!({
            "status": "delivered",
            "to": "dest@example.ch",
            "language": "FR",
            "attachmentFilename": "kesh-specimen.pdf",
        })
    );
    let envoyes = mock.sent_emails();
    assert_eq!(envoyes.len(), 1);
    let e = &envoyes[0];
    assert_eq!(e.to, "dest@example.ch", "adresse rognée");
    assert_eq!(e.from_display_name.as_deref(), Some("CI Test Company"));
    assert_eq!(e.reply_to.as_deref(), Some("info@ci-test.ch"));
    assert!(e.subject.starts_with("[Essai Kesh] "), "{}", e.subject);
    assert!(
        e.body
            .starts_with("Ceci est un e-mail d'essai envoyé depuis Kesh"),
        "{}",
        e.body
    );
    assert_eq!(e.attachment_filename.as_deref(), Some("kesh-specimen.pdf"));
    assert_eq!(
        e.attachment_content_type.as_deref(),
        Some("application/pdf")
    );
    assert!(e.attachment_bytes.starts_with(b"%PDF"));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac6_les_quatre_langues_suivent_leur_modele_et_la_surcharge(pool: MySqlPool) {
    seed(&pool).await;
    let mock = MockMailer::new();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let surcharge = app
        .client
        .put(app.url("/api/v1/admin/email-templates/invoice_send/DE"))
        .bearer_auth(&admin)
        .json(&json!({
            "subject": "Überschrieben {invoiceNumber} von {companyName}",
            "body": "{salutation}, Betrag {amount}, fällig am {dueDate}, für {contactName}.",
            "expectedVersion": null,
        }))
        .send()
        .await
        .unwrap();
    assert!(surcharge.status().is_success(), "surcharge DE posée");
    let echeance = "28.12.2026";
    let montant = kesh_i18n::format_money(&dec!(351.87));
    for (langue, prefixe, objet) in [
        ("FR", "[Essai Kesh]", "Facture Spécimen — CI Test Company"),
        (
            "DE",
            "[Kesh-Test]",
            "Überschrieben Muster von CI Test Company",
        ),
        ("IT", "[Prova Kesh]", "Fattura Facsimile — CI Test Company"),
        ("EN", "[Kesh test]", "Invoice Specimen — CI Test Company"),
    ] {
        mock.clear();
        // Une fenêtre par essai : le limiteur se vide d'une installation à l'autre.
        let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
        let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
        let r = essai(
            &app,
            &jeton,
            json!({ "to": "dest@example.ch", "language": langue }),
        )
        .await;
        assert_eq!(r.status(), 200, "{langue}");
        let corps: Value = r.json().await.unwrap();
        assert_eq!(corps["language"], langue);
        let e = &mock.sent_emails()[0];
        // L'objet : le préfixe localisé, puis l'objet rendu du modèle de la langue (la
        // surcharge en allemand, le défaut ailleurs).
        assert_eq!(e.subject, format!("{prefixe} {objet}"), "{langue}");
        let tout = format!("{}\n{}", e.subject, e.body);
        assert!(
            !tout.contains('{') && !tout.contains('}'),
            "{langue} : {tout}"
        );
        assert!(
            e.body.contains(echeance),
            "{langue} : {{dueDate}} : {}",
            e.body
        );
        assert!(
            e.body.contains(&montant),
            "{langue} : {{amount}} : {}",
            e.body
        );
        if langue == "DE" {
            assert!(e.body.contains("für Client Exemple Sàrl"), "{}", e.body);
        } else {
            assert!(
                e.body.contains("CI Test Company"),
                "{langue} : {{companyName}}"
            );
        }
        // L'échéance imprimée sur le PDF est celle du courriel.
        assert!(
            texte_du_pdf(&e.attachment_bytes).contains(echeance),
            "{langue} : échéance du PDF"
        );
    }
}

/// AC7 — le PDF joint, dans les quatre langues : filigrane localisé (quatre littéraux),
/// créancier = la société, débiteur fictif, jamais l'IBAN ni le QR-IBAN de la société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_le_specimen_porte_l_en_tete_de_la_societe_et_jamais_ses_comptes(pool: MySqlPool) {
    let (admin_id, company_id) = seed(&pool).await;
    sqlx::query(
        "UPDATE companies SET ide_number = 'CHE109322551', phone = '+41 32 555 01 02', \
         email = 'info@ci-test.ch', website = 'https://ci-test.ch' WHERE id = ?",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    let qr_propre = iban_ch("30808004567890123");
    let iban_propre = iban_ch("00762011623852958");
    assert_ne!(qr_propre, kesh_test_exemple_qr_iban());
    assert_ne!(iban_propre, "CH9300762011623852957");
    let facture = facture_validee(&pool, company_id, admin_id).await;
    // (i) Une vraie facture sur un compte à QR-IBAN imprime ce QR-IBAN.
    compte_principal(&pool, company_id, &iban_propre, Some(&qr_propre)).await;
    let a = texte_du_pdf(
        &rendu_de_la_facture(&pool, company_id, facture)
            .await
            .unwrap(),
    );
    assert!(porte_l_iban(&a, &qr_propre), "sonde QR-IBAN : {a}");
    // (ii) Sans QR-IBAN, elle imprime l'IBAN.
    compte_principal(&pool, company_id, &iban_propre, None).await;
    let b = texte_du_pdf(
        &rendu_de_la_facture(&pool, company_id, facture)
            .await
            .unwrap(),
    );
    assert!(porte_l_iban(&b, &iban_propre), "sonde IBAN : {b}");
    // Le compte principal porte les deux ; le spécimen n'en porte aucun.
    compte_principal(&pool, company_id, &iban_propre, Some(&qr_propre)).await;

    for (langue, filigrane) in [
        ("FR", "SPÉCIMEN"),
        ("DE", "MUSTER"),
        ("IT", "FACSIMILE"),
        ("EN", "SPECIMEN"),
    ] {
        let mock = MockMailer::new();
        let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
        let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
        let r = essai(
            &app,
            &jeton,
            json!({ "to": "dest@example.ch", "language": langue }),
        )
        .await;
        assert_eq!(r.status(), 200, "{langue} : (a) se génère");
        let pdf = mock.sent_emails()[0].attachment_bytes.clone();
        // (b) Le filigrane, par les opérations.
        let ops = operations(&pdf);
        let bloc = bloc_du_filigrane(&ops, filigrane).expect("filigrane localisé");
        // Un seul tracé du libellé dans tout le PDF : aucun second filigrane, notamment
        // dans la section de paiement.
        assert_eq!(
            textes(&pdf)
                .iter()
                .filter(|(_, _, s)| s == filigrane)
                .count(),
            1,
            "{langue} : un seul bloc du filigrane"
        );
        let tm = bloc.tm.expect("Tm");
        assert!(
            bloc.ordonnee_mm().unwrap() > 105.0,
            "{langue} : partie haute"
        );
        assert!(tm[1] > 0.0, "{langue} : rotation montante");
        assert!(!bloc.td, "{langue} : sans Td");
        assert!(bloc.q.is_some() && bloc.fin_q.is_some(), "{langue} : q … Q");
        assert!(bloc.couleur_dans_l_encadrement, "{langue} : gris encadré");
        let premier = ops
            .iter()
            .enumerate()
            .skip(bloc.et + 1)
            .find(|(_, op)| op.operator == "Tj")
            .map(|(i, _)| i)
            .unwrap();
        assert!(
            !ops[..bloc.bt].iter().any(|op| op.operator == "Tj"),
            "{langue} : le filigrane précède le contenu"
        );
        assert_eq!(
            couleur_de_remplissage_avant(&ops, premier),
            couleur_de_remplissage_avant(&ops, bloc.q.unwrap()),
            "{langue} : le texte n'hérite pas du gris"
        );
        // (c) Le créancier de la société, le débiteur fictif, aucun compte de la société.
        // Les sondes de l'en-tête lisent la seule PARTIE HAUTE (ordonnée > 105 mm) : le nom
        // et l'adresse du créancier figurent aussi dans la section de paiement, qui ne dit
        // rien de l'en-tête (mutation M34b, créancier fictif dans l'en-tête seul).
        let t = texte_du_pdf(&pdf);
        let haut: String = textes(&pdf)
            .into_iter()
            .filter(|(_, y, _)| *y > 105.0)
            .map(|(_, _, s)| s)
            .collect::<Vec<_>>()
            .join("\n");
        for attendu in [
            "CI Test Company",
            "Test Address 1",
            "1000 Lausanne",
            "CHE109322551",
            "+41 32 555 01 02",
            "info@ci-test.ch",
            "https://ci-test.ch",
            "Client Exemple Sàrl",
        ] {
            assert!(
                haut.contains(attendu),
                "{langue} : « {attendu} » absent de la partie haute : {haut}"
            );
        }
        assert!(
            !porte_l_iban(&t, &qr_propre),
            "{langue} : QR-IBAN de la société"
        );
        assert!(
            !porte_l_iban(&t, &iban_propre),
            "{langue} : IBAN de la société"
        );
        assert!(
            porte_l_iban(&t, kesh_test_exemple_qr_iban()),
            "{langue} : QR-IBAN d'exemple de SIX"
        );
    }
}

/// Le QR-IBAN d'exemple de SIX, celui du spécimen.
fn kesh_test_exemple_qr_iban() -> &'static str {
    "CH4431999123000889012"
}

// ---------------------------------------------------------------------------
// AC9 — aucune écriture
// ---------------------------------------------------------------------------

/// La liste d'un dossier, récursive : (chemin relatif, taille, SHA-256).
fn liste_du_dossier(racine: &Path) -> BTreeMap<String, (u64, String)> {
    let mut v = BTreeMap::new();
    let mut pile = vec![racine.to_path_buf()];
    while let Some(d) = pile.pop() {
        for entree in std::fs::read_dir(&d).unwrap() {
            let p = entree.unwrap().path();
            if p.is_dir() {
                pile.push(p);
            } else {
                let octets = std::fs::read(&p).unwrap();
                v.insert(
                    p.strip_prefix(racine).unwrap().display().to_string(),
                    (
                        octets.len() as u64,
                        format!("{:x}", Sha256::digest(&octets)),
                    ),
                );
            }
        }
    }
    v
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_l_essai_n_ecrit_que_sa_ligne_d_audit(pool: MySqlPool) {
    let (admin_id, company_id) = seed(&pool).await;
    compte_principal(&pool, company_id, "CH9300762011623852957", None).await;
    let facture = facture_validee(&pool, company_id, admin_id).await;
    let documents = tempfile::tempdir().unwrap();
    let company = companies::find_by_id(&pool, company_id)
        .await
        .unwrap()
        .unwrap();
    let i18n = i18n();
    let ctx = kesh_api::routes::issued_invoice_pdf::PdfContext {
        pool: &pool,
        i18n: &i18n,
        documents_dir: documents.path(),
        company: &company,
        user_id: admin_id,
        actor_api_key_id: None,
    };
    kesh_api::routes::issued_invoice_pdf::get_or_freeze(
        &ctx,
        facture,
        kesh_api::routes::issued_invoice_pdf::Usage::Download,
    )
    .await
    .expect("PDF figé");
    // Une seconde facture validée, NON figée : un essai qui figerait un PDF de facture
    // (mutation `get_or_freeze`) y écrirait un fichier et une empreinte.
    facture_validee(&pool, company_id, admin_id).await;
    let dossier_initial = liste_du_dossier(documents.path());
    assert!(
        !dossier_initial.is_empty(),
        "le dossier des documents a un objet"
    );

    let echec = SmtpFailure {
        kind: SmtpFailureKind::SendRejected,
        smtp_code: Some(553),
        temporary: false,
        server_reply: Some(TexteServeurBrut::new("553 refus".into())),
        phase: Some(SmtpPhase::Envoi),
    };
    for (nom, mailer) in [
        ("réussi", MockMailer::new()),
        ("échoué", MockMailer::failing_test_with(echec)),
    ] {
        let mut m = Montage::avec(Arc::new(mailer));
        m.config.documents_dir = documents.path().display().to_string();
        let app = spawn(pool.clone(), m).await;
        let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
        let sommes_avant = sommes_de_controle(&pool).await;
        let ai_avant = auto_increments(&pool).await;
        let r = essai(&app, &jeton, json!({ "to": "dest@example.ch" })).await;
        assert_eq!(r.status(), 200, "{nom}");
        let sommes_apres = sommes_de_controle(&pool).await;
        let ai_apres = auto_increments(&pool).await;
        let changees: Vec<&String> = sommes_avant
            .keys()
            .filter(|t| sommes_avant[*t] != sommes_apres[*t])
            .collect();
        assert_eq!(changees, ["audit_log"], "{nom} : seule audit_log change");
        assert_eq!(
            sommes_apres["audit_log"].0,
            sommes_avant["audit_log"].0 + 1,
            "{nom} : une ligne d'audit de plus"
        );
        let ai_changes: Vec<(&String, i64)> = ai_avant
            .iter()
            .filter(|(t, v)| ai_apres.get(*t) != Some(v))
            .map(|(t, v)| (t, ai_apres[t] - v))
            .collect();
        assert_eq!(
            ai_changes,
            [(&"audit_log".to_string(), 1)],
            "{nom} : seul l'AUTO_INCREMENT d'audit_log avance"
        );
        assert_eq!(
            liste_du_dossier(documents.path()),
            dossier_initial,
            "{nom} : dossier des documents inchangé"
        );
    }
    // Sonde positive : un fichier déposé à la main entre deux mesures se voit.
    std::fs::write(documents.path().join("sonde.txt"), b"sonde").unwrap();
    assert_ne!(liste_du_dossier(documents.path()), dossier_initial);
}

// ---------------------------------------------------------------------------
// AC11 — aucun secret dans ce qui est rendu
// ---------------------------------------------------------------------------

fn secrets_cherches() -> [String; 3] {
    [
        SMTP_MOT_DE_PASSE.to_string(),
        base64(SMTP_MOT_DE_PASSE.as_bytes()),
        base64(format!("\0{SMTP_UTILISATEUR}\0{SMTP_MOT_DE_PASSE}").as_bytes()),
    ]
}

async fn essai_contre_le_faux_serveur(
    pool: &MySqlPool,
    scripts: Vec<Script>,
) -> (Value, FauxServeurSmtp) {
    let serveur = FauxServeurSmtp::demarrer(scripts).await;
    let mailer = SmtpMailer::pour_test(
        "127.0.0.1",
        serveur.port(),
        false,
        SMTP_UTILISATEUR,
        SMTP_MOT_DE_PASSE,
        SMTP_EXPEDITEUR.parse().unwrap(),
        i18n(),
        30,
        Echeances {
            connexion: Duration::from_secs(5),
            envoi: Duration::from_secs(5),
            ..Echeances::default()
        },
    )
    .unwrap();
    let mut m = Montage::avec(Arc::new(mailer));
    m.config = test_config().with_smtp_for_test(
        "127.0.0.1",
        serveur.port(),
        SMTP_UTILISATEUR,
        SMTP_MOT_DE_PASSE,
        SMTP_EXPEDITEUR,
        false,
    );
    let app = spawn(pool.clone(), m).await;
    let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let r = essai(&app, &jeton, json!({ "to": "dest@example.ch" })).await;
    assert_eq!(r.status(), 200);
    (r.json().await.unwrap(), serveur)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac11_aucun_secret_dans_la_reponse_l_audit_ni_le_journal(pool: MySqlPool) {
    seed(&pool).await;
    let capture = CaptureTrace::installer();
    let cas: Vec<(&str, Vec<Script>, &str)> = vec![
        (
            "MAIL FROM refusé, ligne AUTH renvoyée",
            vec![
                Script::default(),
                Script {
                    mail: Reponse::RenvoieAuth("550 5.7.1 refusé après".into()),
                    ..Script::default()
                },
            ],
            "sendRejected",
        ),
        (
            "MAIL FROM refusé, mot de passe en clair",
            vec![
                Script::default(),
                Script {
                    mail: Reponse::ligne(&format!("550 5.7.1 mauvais {SMTP_MOT_DE_PASSE}")),
                    ..Script::default()
                },
            ],
            "sendRejected",
        ),
        (
            "535 en phase A, ligne AUTH renvoyée",
            vec![Script {
                auth: Reponse::RenvoieAuth("535 5.7.8 invalide :".into()),
                ..Script::default()
            }],
            "authRejected",
        ),
        (
            "530 en phase A, ligne AUTH renvoyée",
            vec![Script {
                auth: Reponse::RenvoieAuth("530 5.7.0 refusé :".into()),
                ..Script::default()
            }],
            "serverRejected",
        ),
    ];
    let plain = base64(format!("\0{SMTP_UTILISATEUR}\0{SMTP_MOT_DE_PASSE}").as_bytes());
    for (nom, scripts, kind) in cas {
        let (corps, serveur) = essai_contre_le_faux_serveur(&pool, scripts).await;
        assert!(
            serveur.commandes().iter().any(|c| c.contains(&plain)),
            "{nom} : sonde, le faux serveur a reçu AUTH"
        );
        assert_eq!(corps["status"], "failed", "{nom}");
        assert_eq!(corps["failure"]["kind"], kind, "{nom} : {corps}");
        assert!(
            corps["failure"]["serverReply"].is_string(),
            "{nom} : serverReply non nul (D11)"
        );
        let texte_http = corps.to_string();
        for s in secrets_cherches() {
            assert!(!texte_http.contains(&s), "{nom} : secret dans la réponse");
        }
    }
    let audits = serde_json::to_string(&audits_essai(&pool).await).unwrap();
    assert_eq!(audits_essai(&pool).await.len(), 4, "quatre essais audités");
    for s in secrets_cherches() {
        assert!(!audits.contains(&s), "secret dans l'audit");
        capture.exiger_absent(&s);
    }
    // Témoin : la capture voit le journal de la tâche lancée par `tokio::spawn`.
    capture.exiger("e-mail d'essai en échec");
}

// ---------------------------------------------------------------------------
// AC12 — les sept genres, injectés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac12_chaque_genre_rend_200_failed_fidele_audite_et_journalise(pool: MySqlPool) {
    seed(&pool).await;
    let capture = CaptureTrace::installer();
    use SmtpFailureKind as K;
    let genres = [
        (
            K::Unreachable,
            None,
            false,
            Some("connexion refusée"),
            Some(SmtpPhase::Connexion),
        ),
        (K::Timeout, None, false, None, Some(SmtpPhase::Envoi)),
        (
            K::Tls,
            None,
            false,
            Some("invalid peer certificate"),
            Some(SmtpPhase::Connexion),
        ),
        (
            K::AuthRejected,
            Some(535),
            false,
            Some("5.7.8 bad"),
            Some(SmtpPhase::Connexion),
        ),
        (
            K::ServerRejected,
            Some(454),
            true,
            Some("4.7.0 try later"),
            Some(SmtpPhase::Connexion),
        ),
        (
            K::SendRejected,
            Some(553),
            false,
            Some("Sender\r\nrejected"),
            Some(SmtpPhase::Envoi),
        ),
        (
            K::Other,
            None,
            false,
            Some("incomplete response"),
            Some(SmtpPhase::Envoi),
        ),
    ];
    for (kind, code, temporaire, reponse, phase) in genres {
        let echec = SmtpFailure {
            kind,
            smtp_code: code,
            temporary: temporaire,
            server_reply: reponse.map(|r| TexteServeurBrut::new(r.to_string())),
            phase,
        };
        let mock = MockMailer::failing_test_with(echec.clone());
        let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
        let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
        let r = essai(&app, &jeton, json!({ "to": "dest@example.ch" })).await;
        assert_eq!(r.status(), 200, "{kind:?}");
        let corps: Value = r.json().await.unwrap();
        let assaini = echec
            .server_reply
            .as_ref()
            .map(|t| assainir(t, &SecretsSmtp::default()));
        assert_eq!(
            corps,
            json!({
                "status": "failed",
                "to": "dest@example.ch",
                "language": "FR",
                "failure": {
                    "kind": kind.as_str(),
                    "smtpCode": code,
                    "temporary": temporaire,
                    "serverReply": assaini,
                },
            }),
            "{kind:?}"
        );
        assert!(corps.get("attachmentFilename").is_none());
        assert_ne!(corps["status"], "delivered");
        assert_eq!(
            corps["failure"].as_object().unwrap().len(),
            4,
            "quatre clés, pas de phase"
        );
        assert!(mock.sent_emails().is_empty(), "{kind:?} : rien capturé");
        let (_, _, _, details) = audits_essai(&pool).await.pop().unwrap();
        assert_eq!(details["status"], "failed");
        assert_eq!(details["failureKind"], kind.as_str());
        assert_eq!(details["smtpCode"], json!(code), "{kind:?}");
        // Journal : une ligne WARN avec le genre, la phase et le texte assaini.
        let mut fragments = vec!["WARN", kind.as_str(), phase.unwrap().as_str()];
        if let Some(a) = &assaini {
            fragments.push(a.as_str());
        }
        capture.exiger_ensemble(&fragments);
    }
}

// ---------------------------------------------------------------------------
// AC13 — la cadence
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac13_deux_essais_simultanes_n_envoient_qu_un_courriel(pool: MySqlPool) {
    let (admin_id, company_id) = seed(&pool).await;
    let mock = MockMailer::new();
    let factures = Arc::new(kesh_api::build_send_email_rate_limiter());
    let mut m = Montage::avec(Arc::new(mock.clone()));
    m.limiteur_factures = factures.clone();
    let app = spawn(pool.clone(), m).await;
    let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let (a, b) = tokio::join!(
        essai(&app, &jeton, json!({ "to": "dest@example.ch" })),
        essai(&app, &jeton, json!({ "to": "dest@example.ch" })),
    );
    let mut statuts = vec![a.status().as_u16(), b.status().as_u16()];
    let refusee = if a.status() == 429 { a } else { b };
    statuts.sort();
    assert_eq!(statuts, [200, 429]);
    let retry: u64 = refusee.headers()["retry-after"]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=30).contains(&retry), "Retry-After = {retry}");
    let corps: Value = refusee.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "RATE_LIMITED");
    assert_eq!(mock.sent_emails().len(), 1, "un seul courriel");
    assert_eq!(
        audits_essai(&pool).await.len(),
        1,
        "une seule ligne d'audit"
    );
    // Dans la fenêtre : 429.
    assert_eq!(
        essai(&app, &jeton, json!({ "to": "dest@example.ch" }))
            .await
            .status(),
        429
    );
    // Indépendance : l'essai ne retire aucun créneau aux factures.
    assert_eq!(factures.remaining_slots((company_id, admin_id)), 20);
    // Deux Administrateurs ne se bloquent pas.
    let autre = login(&app, "changeme", "changeme").await;
    assert_eq!(
        essai(&app, &autre, json!({ "to": "dest@example.ch" }))
            .await
            .status(),
        200
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac13_apres_la_fenetre_un_essai_repasse_et_les_factures_ne_bloquent_pas(pool: MySqlPool) {
    let (admin_id, company_id) = seed(&pool).await;
    let mock = MockMailer::new();
    let factures = Arc::new(kesh_api::build_send_email_rate_limiter());
    // Les factures ont épuisé leur quota : l'essai n'en dépend pas.
    for _ in 0..20 {
        let _ = factures.check_and_record((company_id, admin_id));
    }
    assert_eq!(factures.remaining_slots((company_id, admin_id)), 0);
    let mut m = Montage::avec(Arc::new(mock.clone()));
    m.limiteur_factures = factures;
    // Le limiteur de production (un essai par 30 s), injecté ; la sortie de fenêtre est
    // simulée par `reset` (aucun temps réel : le test ne dépend pas de la charge de la
    // machine). L'expiration réelle d'une fenêtre est celle de `rate_limit.rs`.
    let limiteur = Arc::new(kesh_api::build_email_test_rate_limiter());
    m.limiteur_essai = limiteur.clone();
    let app = spawn(pool.clone(), m).await;
    let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    assert_eq!(
        essai(&app, &jeton, json!({ "to": "dest@example.ch" }))
            .await
            .status(),
        200
    );
    assert_eq!(
        essai(&app, &jeton, json!({ "to": "dest@example.ch" }))
            .await
            .status(),
        429
    );
    limiteur.reset((company_id, admin_id));
    assert_eq!(
        essai(&app, &jeton, json!({ "to": "dest@example.ch" }))
            .await
            .status(),
        200,
        "après la fenêtre"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac13_le_seed_de_test_vide_le_limiteur_de_l_essai(pool: MySqlPool) {
    seed(&pool).await;
    let limiteur = Arc::new(kesh_api::build_email_test_rate_limiter());
    let _ = limiteur.check_and_record((1, 1));
    assert_eq!(limiteur.remaining_slots((1, 1)), 0);
    let mock = MockMailer::new();
    let mut m = Montage::avec(Arc::new(mock.clone()));
    m.limiteur_essai = limiteur.clone();
    m.config = test_config().with_test_mode(true);
    m.test_mock_mailer = Some(mock);
    let app = spawn(pool.clone(), m).await;
    let r = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "with-company" }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(limiteur.remaining_slots((1, 1)), 1, "créneau rendu");
}

// ---------------------------------------------------------------------------
// AC14 — l'audit
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac14_un_essai_reussi_ecrit_sa_ligne_d_audit(pool: MySqlPool) {
    let (admin_id, _) = seed(&pool).await;
    let app = spawn(pool.clone(), Montage::avec(Arc::new(MockMailer::new()))).await;
    let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    assert_eq!(
        essai(
            &app,
            &jeton,
            json!({ "to": "dest@example.ch", "language": "IT" })
        )
        .await
        .status(),
        200
    );
    assert_eq!(
        audits_essai(&pool).await,
        [(
            admin_id,
            "installation".to_string(),
            0,
            json!({ "to": "dest@example.ch", "language": "IT", "status": "delivered" })
        )]
    );
}

/// Client abandonné (F7) : la requête est abandonnée pendant que le faux serveur tient la
/// phase B ; l'essai et sa ligne d'audit vont à leur terme.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac14_un_client_parti_n_empeche_ni_l_essai_ni_son_audit(pool: MySqlPool) {
    seed(&pool).await;
    let serveur = FauxServeurSmtp::deux_phases(
        Script::default(),
        Script {
            data_fin: Reponse::Apres(
                Duration::from_millis(1500),
                Box::new(Reponse::ligne("250 2.0.0 Queued")),
            ),
            ..Script::default()
        },
    )
    .await;
    let mailer = SmtpMailer::pour_test(
        "127.0.0.1",
        serveur.port(),
        false,
        SMTP_UTILISATEUR,
        SMTP_MOT_DE_PASSE,
        SMTP_EXPEDITEUR.parse().unwrap(),
        i18n(),
        30,
        Echeances {
            connexion: Duration::from_secs(5),
            envoi: Duration::from_secs(5),
            ..Echeances::default()
        },
    )
    .unwrap();
    let app = spawn(pool.clone(), Montage::avec(Arc::new(mailer))).await;
    let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let abandon = tokio::time::timeout(
        Duration::from_millis(400),
        essai(&app, &jeton, json!({ "to": "dest@example.ch" })),
    )
    .await;
    assert!(abandon.is_err(), "la requête est abandonnée avant la fin");
    assert!(audits_essai(&pool).await.is_empty(), "pas encore d'audit");
    let mut audits = Vec::new();
    for _ in 0..50 {
        audits = audits_essai(&pool).await;
        if !audits.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(
        serveur.connexions().len(),
        2,
        "sonde : la phase B a eu lieu"
    );
    assert_eq!(audits.len(), 1, "la ligne d'audit existe");
    assert_eq!(audits[0].3["status"], "delivered");
}

/// Recette visuelle (L12-P7) — dépose les quatre spécimens que **la route** joint au
/// courriel dans le dossier `KESH_CAPTURE_SPECIMEN` (hors dépôt), pour les captures du
/// Dev Agent Record. Ignoré : il ne prouve rien, il montre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore]
async fn capture_des_quatre_specimens(pool: MySqlPool) {
    let dossier = std::env::var("KESH_CAPTURE_SPECIMEN").expect("KESH_CAPTURE_SPECIMEN");
    let (_, company_id) = seed(&pool).await;
    sqlx::query(
        "UPDATE companies SET ide_number = 'CHE109322551', phone = '+41 32 555 01 02', \
         email = 'info@ci-test.ch', website = 'https://ci-test.ch' WHERE id = ?",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    for langue in ["FR", "DE", "IT", "EN"] {
        let mock = MockMailer::new();
        let app = spawn(pool.clone(), Montage::avec(Arc::new(mock.clone()))).await;
        let jeton = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
        let r = essai(
            &app,
            &jeton,
            json!({ "to": "dest@example.ch", "language": langue }),
        )
        .await;
        assert_eq!(r.status(), 200);
        std::fs::write(
            Path::new(&dossier).join(format!("specimen-{langue}.pdf")),
            &mock.sent_emails()[0].attachment_bytes,
        )
        .unwrap();
    }
}
