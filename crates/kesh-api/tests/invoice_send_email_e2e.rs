//! Story 20-3b1 — tests E2E pour l'envoi d'une facture validée par e-mail.
//!
//! `GET /api/v1/invoices/{id}/email-preview` + `POST /api/v1/invoices/{id}/send-email`.
//! MockMailer injecté via AppState littéral (pattern `password_recovery_e2e`),
//! seed facture validée + banque primary + adresses via le flow normal
//! (pattern `invoice_pdf_e2e`). Couvre : happy path (mock capture to/subject
//! rendu/attachment + `emailed_at`/`emailed_to` DB + audit `invoice.emailed`),
//! langue contact DE (preview + PDF à l'envoi), renvoi, contact sans e-mail
//! (400), facture draft (400), IDOR (404), Consultation (403), objet vide
//! (422), SMTP down (500 + non marquée), SMTP non configuré (412), rate-limit
//! (429), preview, `PUT /companies/current/email` (Reply-To : happy path +
//! effacement, e-mail invalide 400, RBAC Admin-only 403), contact archivé
//! (400 preview+send), et sémantique `mark_emailed` mid-flight (cancelled →
//! marque quand même, supprimée → NotFound ; review Pass 1 ECH-1/ECH-2).
//!
//! Story 21-5b — envoi de **rappels** (preview / unitaire / lot). Couvre AC 15-16 :
//! preview par niveau (level requis 400, inexistant 422), happy path unitaire
//! (PDF joint + `invoice_reminders` + audit), gardes pré-SMTP (payée 422,
//! suspendue 422, contact sans e-mail 400, contenu vide 422 — chacune vérifiant
//! qu'AUCUN e-mail n'est parti, garantie C1), D18 (saut de niveau 409 / ré-émission
//! autorisée), SMTP down (500 + rien enregistré), SMTP non configuré (412),
//! anti-IDOR cross-tenant (404 unitaire / `INVOICE_NOT_FOUND` en lot), RBAC
//! Consultation (403 sur les 3 routes), pré-check de capacité du lot (429 +
//! `Retry-After` réel) et succès partiel (1 accepted / 2 failed + cap dur 20).

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeDelta, Utc};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::mail::{Mailer, MockMailer};
use kesh_api::middleware::rate_limit::RateLimiter;
use kesh_api::{AppState, build_router};
use kesh_db::entities::Language;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::email_template::EmailTemplateType;
use kesh_db::entities::invoice::{NewInvoice, NewInvoiceLine};
use kesh_db::entities::user::{NewUser, Role};
use kesh_db::repositories::{
    bank_accounts, company_dunning_settings, contacts, email_templates, invoices, users,
};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use serde_json::json;
use sqlx::MySqlPool;

mod common;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";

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

/// Options du spawn : mailer injecté, gate SMTP, seuil rate-limit send-email
/// (pattern seuils injectables de `password_recovery_e2e::spawn_app`).
async fn spawn_app(
    pool: MySqlPool,
    mailer: MockMailer,
    smtp_ready: bool,
    send_email_max: u32,
) -> TestApp {
    spawn_app_avec_mailer(pool, Arc::new(mailer), smtp_ready, send_email_max).await
}

/// Comme [`spawn_app`], avec un mailer quelconque (Story 71-1a : un vrai `SmtpMailer`
/// contre un faux serveur, pour exercer l'échéance de Kesh).
async fn spawn_app_avec_mailer(
    pool: MySqlPool,
    mailer: Arc<dyn kesh_api::mail::Mailer>,
    smtp_ready: bool,
    send_email_max: u32,
) -> TestApp {
    spawn_app_a(pool, mailer, smtp_ready, send_email_max, None).await
}

/// Comme [`spawn_app_avec_mailer`], l'horloge de l'état arrêtée sur `instant` si présent
/// (Story 118-5, #2052).
async fn spawn_app_a(
    pool: MySqlPool,
    mailer: Arc<dyn kesh_api::mail::Mailer>,
    smtp_ready: bool,
    send_email_max: u32,
    instant: Option<DateTime<Utc>>,
) -> TestApp {
    let config = test_config();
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

    let state = AppState {
        pool,
        rate_limiter_password_change: Arc::new(kesh_api::middleware::rate_limit::RateLimiter::new(
            &config,
        )),
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        rate_limiter_recovery: Arc::new(kesh_api::build_recovery_rate_limiter()),
        rate_limiter_send_email: Arc::new(RateLimiter::with_thresholds(
            send_email_max,
            Duration::from_secs(15 * 60),
            Duration::from_secs(15 * 60),
        )),
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        i18n,
        users_exist: Arc::new(AtomicBool::new(true)),
        mailer,
        smtp_ready,
        test_mock_mailer: None,
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: kesh_api::horloge::horloge_de_test(),
        // Story 37-2 — source factice, comme `new_for_tests`.
        rate_source: Arc::new(kesh_api::exchange_rates::MockRateSource::new()),
        rate_fetch_lock: Arc::new(tokio::sync::Mutex::new(())),
        rate_fetch_memo: Arc::default(),
        rate_login_trigger: Arc::new(std::sync::Mutex::new(Some(std::time::Instant::now()))),
        test_rate_source: None,
        provider_downloads: Default::default(),
    };

    let state = match instant {
        Some(i) => common::horloge::avec_horloge(state, i),
        None => state,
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
    let body: serde_json::Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

async fn seed_base(pool: &MySqlPool) -> (i64, i64) {
    let seeded = seed_accounting_company(pool)
        .await
        .expect("seed_accounting_company");
    (seeded.admin_user_id, seeded.company_id)
}

/// Contact PDF-ready (adresse structurée complète) avec e-mail, langue et
/// civilité paramétrables.
#[allow(clippy::too_many_arguments)]
async fn seed_contact(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    email: Option<&str>,
    language: Option<Language>,
    salutation: Salutation,
    last_name: Option<&str>,
) -> i64 {
    let contact = contacts::create(
        pool,
        Acteur::utilisateur(user_id),
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Personne,
            name: "Pia Rutschmann".into(),
            first_name: Some("Pia".into()),
            last_name: last_name.map(String::from),
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Marktgasse".into()),
            address_building: Some("28".into()),
            address_postal_code: Some("9400".into()),
            address_city: Some("Rorschach".into()),
            address_country: Some("CH".into()),
            email: email.map(String::from),
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language,
            salutation,
        },
    )
    .await
    .unwrap();
    contact.id
}

async fn seed_primary_bank(pool: &MySqlPool, company_id: i64) {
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
}

async fn seed_validated_invoice(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
    user_id: i64,
) -> i64 {
    seed_validated_invoice_lines(pool, company_id, contact_id, user_id, false).await
}

/// Une facture validée par le dépôt d'une ligne chiffrée, et, si `trop_haute`, d'un
/// commentaire de 51 lignes imprimées : le seul refus du rendu depuis fix-1374 (#1374, D9),
/// une ligne plus haute qu'une page.
async fn seed_validated_invoice_lines(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
    user_id: i64,
    trop_haute: bool,
) -> i64 {
    let mut lines = vec![NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        revenue_account_id: None,
        line_type: kesh_db::entities::LineType::Priced,
        description: "Prestation".into(),
        quantity: dec!(1),
        unit_price: dec!(100.00),
        vat_rate: dec!(8.10),
    }];
    if trop_haute {
        lines.push(NewInvoiceLine {
            vat_code_id: None,
            price_type: Default::default(),
            revenue_account_id: None,
            line_type: kesh_db::entities::LineType::Comment,
            description: format!("Début{}Fin", "\n".repeat(50)),
            quantity: dec!(0),
            unit_price: dec!(0),
            vat_rate: dec!(0),
        });
    }
    let new = NewInvoice {
        vat_rounding: Default::default(),
        reverse_charge: None,
        company_id,
        contact_id,
        date: NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(),
        due_date: Some(NaiveDate::from_ymd_opt(2026, 5, 14).unwrap()),
        payment_terms: Some("30 jours net".into()),
        lines,
        project_id: None,
    };
    let (invoice, _lines) = invoices::create(pool, Acteur::utilisateur(user_id), new)
        .await
        .unwrap();
    invoices::validate_invoice(pool, company_id, invoice.id, Acteur::utilisateur(user_id))
        .await
        .expect("validate_invoice");
    invoice.id
}

/// Date l'échéance de toutes les factures à 30 jours avant le jour du test : le premier rappel d'un
/// lot est alors dû (grâce 5, délai du niveau 1 de 10 jours), quel que soit le jour où l'on
/// teste (Story 118-8, #2272).
async fn echues_il_y_a_30_jours(pool: &MySqlPool) {
    sqlx::query("UPDATE invoices SET due_date = ?")
        .bind(common::jour::jours_avant(30))
        .execute(pool)
        .await
        .unwrap();
}

/// Seed complet PDF-ready + envoi-ready : contact avec e-mail, banque
/// primary, facture validée. Retourne (admin_id, company_id, invoice_id).
async fn seed_sendable(pool: &MySqlPool) -> (i64, i64, i64) {
    let (admin_id, company_id) = seed_base(pool).await;
    let contact_id = seed_contact(
        pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(pool, company_id).await;
    let invoice_id = seed_validated_invoice(pool, company_id, contact_id, admin_id).await;
    (admin_id, company_id, invoice_id)
}

async fn fetch_emailed(pool: &MySqlPool, invoice_id: i64) -> (Option<String>, Option<String>) {
    let row: (Option<chrono::NaiveDateTime>, Option<String>) =
        sqlx::query_as("SELECT emailed_at, emailed_to FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(pool)
            .await
            .unwrap();
    (row.0.map(|d| d.to_string()), row.1)
}

async fn count_audit_emailed(pool: &MySqlPool, invoice_id: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'invoice.emailed' \
         AND entity_type = 'invoice' AND entity_id = ?",
    )
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .unwrap();
    n
}

/// Dernière entrée d'audit `invoice.emailed` → `details_json` parsé
/// (review Pass 1 AA-1 : l'AC #19 exige to+subject DANS l'audit, pas
/// seulement le comptage).
async fn last_audit_emailed_details(pool: &MySqlPool, invoice_id: i64) -> serde_json::Value {
    let (details,): (Option<serde_json::Value>,) = sqlx::query_as(
        "SELECT details_json FROM audit_log WHERE action = 'invoice.emailed' \
         AND entity_type = 'invoice' AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .unwrap();
    details.expect("details_json présent")
}

// --- Tests --------------------------------------------------------------

/// Happy path : preview pré-remplie (défaut FR rendu) puis envoi → 200,
/// mock capture to/subject/body/attachment/display-name, DB marquée, audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_email_happy_path(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    // Preview : to = e-mail contact, subject/body rendus (template défaut FR).
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{invoice_id}/email-preview")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let preview: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(preview["to"], "pia@example.ch");
    assert_eq!(preview["language"], "FR");
    let subject = preview["subject"].as_str().unwrap().to_string();
    let body = preview["body"].as_str().unwrap().to_string();
    assert!(
        !subject.contains('{') && !body.contains('{'),
        "toutes les variables doivent être substituées dans les défauts : {subject} / {body}"
    );
    assert!(
        body.contains("Chère Madame Rutschmann"),
        "salutation genrée FR attendue, corps : {body}"
    );

    // Envoi avec le texte de la preview (léger édit du corps).
    let edited_body = format!("{body}\nPS: merci !");
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": subject, "body": edited_body }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let inv: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(inv["emailedTo"], "pia@example.ch");
    assert!(inv["emailedAt"].is_string(), "emailedAt posé");

    // Mock : message complet capturé.
    let sent = mock.sent_emails();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].to, "pia@example.ch");
    assert_eq!(sent[0].subject, subject);
    assert!(sent[0].body.ends_with("PS: merci !"), "corps édité envoyé");
    assert_eq!(
        sent[0].from_display_name.as_deref(),
        Some("CI Test Company"),
        "display-name = nom société"
    );
    let filename = sent[0].attachment_filename.as_deref().unwrap();
    assert!(
        filename.starts_with("facture-") && filename.ends_with(".pdf"),
        "attachment nommé facture-*.pdf : {filename}"
    );
    assert_eq!(
        sent[0].attachment_content_type.as_deref(),
        Some("application/pdf")
    );
    assert!(sent[0].attachment_size > 1000, "PDF non vide");
    // companies.email non renseigné dans le seed → Reply-To omis.
    assert_eq!(sent[0].reply_to, None);

    // DB : marquée + audit (avec to+subject dans details — AC #19).
    let (emailed_at, emailed_to) = fetch_emailed(&pool, invoice_id).await;
    assert!(emailed_at.is_some());
    assert_eq!(emailed_to.as_deref(), Some("pia@example.ch"));
    assert_eq!(count_audit_emailed(&pool, invoice_id).await, 1);
    let details = last_audit_emailed_details(&pool, invoice_id).await;
    assert_eq!(details["to"], "pia@example.ch", "audit details.to");
    assert_eq!(details["subject"], subject, "audit details.subject");
}

/// Langue contact DE → preview rendue avec le template défaut DE
/// (décision #11 : le corps suit la langue du contact, pas l'instance FR).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn preview_uses_contact_language(pool: MySqlPool) {
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("de@example.ch"),
        Some(Language::De),
        Salutation::Monsieur,
        Some("Muster"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    let invoice_id = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;

    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{invoice_id}/email-preview")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let preview: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(preview["language"], "DE");
    assert!(
        preview["body"]
            .as_str()
            .unwrap()
            .contains("Sehr geehrter Herr Muster"),
        "salutation DE genrée attendue : {}",
        preview["body"]
    );
}

/// Langue contact DE à l'ENVOI : le PDF joint est rendu via la locale du
/// contact (`Locale::from("DE")`, décision #11) — 200 + attachment non vide
/// prouvent que le chemin de rendu DE aboutit (le texte du PDF n'est pas
/// extractible ici, streams compressés — même limite qu'invoice_pdf_e2e).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_uses_contact_language_for_pdf(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("de@example.ch"),
        Some(Language::De),
        Salutation::Monsieur,
        Some("Muster"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    let invoice_id = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "Rechnung", "body": "Guten Tag" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let sent = mock.sent_emails();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].to, "de@example.ch");
    assert!(
        sent[0].attachment_size > 1000,
        "PDF locale DE rendu et joint (taille {})",
        sent[0].attachment_size
    );
}

/// Renvoi : 2e POST → 200, emailed_at écrasé, 2 entrées d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn resend_overwrites_and_audits_each_send(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    for _ in 0..2 {
        let resp = app
            .client
            .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
            .bearer_auth(&token)
            .json(&json!({ "subject": "Facture", "body": "Bonjour" }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
    }

    assert_eq!(mock.sent_emails().len(), 2);
    assert_eq!(count_audit_emailed(&pool, invoice_id).await, 2);
    let (emailed_at, _) = fetch_emailed(&pool, invoice_id).await;
    assert!(emailed_at.is_some());
}

/// Contact sans e-mail → 400 CONTACT_EMAIL_MISSING (destinataire verrouillé),
/// et la preview renvoie to=null.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contact_without_email_returns_400(pool: MySqlPool) {
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        None,
        None,
        Salutation::Neutre,
        None,
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    let invoice_id = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;

    let app = spawn_app(pool.clone(), MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{invoice_id}/email-preview")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let preview: serde_json::Value = resp.json().await.unwrap();
    assert!(preview["to"].is_null(), "preview to=null sans e-mail");

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CONTACT_EMAIL_MISSING");
    let (emailed_at, _) = fetch_emailed(&pool, invoice_id).await;
    assert!(emailed_at.is_none(), "non marquée");
}

/// Facture draft → 400 INVOICE_NOT_VALIDATED (garde du handler depuis la Story
/// 25-6-b — elle était auparavant héritée du rendu PDF).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn draft_invoice_returns_400_not_validated(pool: MySqlPool) {
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Neutre,
        None,
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    // Facture créée mais PAS validée.
    let (invoice, _) = invoices::create(
        &pool,
        Acteur::utilisateur(admin_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id,
            contact_id,
            date: NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(),
            due_date: None,
            payment_terms: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Draft".into(),
                quantity: dec!(1),
                unit_price: dec!(50.00),
                vat_rate: dec!(8.10),
            }],
            project_id: None,
        },
    )
    .await
    .unwrap();

    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{}/send-email", invoice.id)))
        .bearer_auth(&token)
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVOICE_NOT_VALIDATED");
}

/// IDOR : facture d'une autre company → 404 (scoping find_by_id_with_lines).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn idor_other_company_invoice_returns_404(pool: MySqlPool) {
    let (_, _, invoice_id) = seed_sendable(&pool).await;

    // 2e company + admin2 (pattern IDOR des e2e existants).
    let other_company = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Other Co', 'X 1\n1000 L', 'Pme', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let phc = hash_password("password-admin2-e2e").expect("hash");
    users::create(
        &pool,
        NewUser {
            username: "admin2".into(),
            password_hash: phc,
            role: Role::Admin,
            active: true,
            company_id: other_company,
            email: None,
        },
    )
    .await
    .unwrap();

    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "admin2", "password-admin2-e2e").await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "facture d'une autre company invisible");
}

/// RBAC : Consultation → 403 (route dans comptable_routes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn consultation_role_returns_403(pool: MySqlPool) {
    let (_, company_id, invoice_id) = {
        let (a, c, i) = seed_sendable(&pool).await;
        (a, c, i)
    };
    let phc = hash_password("password-consult-e2e").expect("hash");
    users::create(
        &pool,
        NewUser {
            username: "consult".into(),
            password_hash: phc,
            role: Role::Consultation,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap();

    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "consult", "password-consult-e2e").await;
    for (method, path) in [
        (
            "GET",
            format!("/api/v1/invoices/{invoice_id}/email-preview"),
        ),
        ("POST", format!("/api/v1/invoices/{invoice_id}/send-email")),
    ] {
        let req = match method {
            "GET" => app.client.get(app.url(&path)),
            _ => app
                .client
                .post(app.url(&path))
                .json(&json!({ "subject": "s", "body": "b" })),
        };
        let resp = req.bearer_auth(&token).send().await.unwrap();
        assert_eq!(resp.status(), 403, "{method} {path} en Consultation");
    }
}

/// Objet vide (après trim) → 422 INVOICE_EMAIL_EMPTY_CONTENT.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn empty_subject_returns_422(pool: MySqlPool) {
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "   ", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVOICE_EMAIL_EMPTY_CONTENT");
}

/// SMTP down (MockMailer::failing) → 500 SMTP_SEND_FAILED et facture NON
/// marquée (décision #16 : pas de marquage sur échec).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn smtp_failure_returns_500_and_does_not_mark(pool: MySqlPool) {
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool.clone(), MockMailer::failing(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 500);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "SMTP_SEND_FAILED");
    let (emailed_at, emailed_to) = fetch_emailed(&pool, invoice_id).await;
    assert!(emailed_at.is_none() && emailed_to.is_none(), "non marquée");
    assert_eq!(count_audit_emailed(&pool, invoice_id).await, 0);
}

/// SMTP non configuré (smtp_ready=false) → 412 SMTP_NOT_CONFIGURED, aucune
/// capture mock (garde AVANT l'envoi — anti « envoi fantôme » NoopMailer).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn smtp_not_configured_returns_412(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool.clone(), mock.clone(), false, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 412);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "SMTP_NOT_CONFIGURED");
    assert!(mock.sent_emails().is_empty(), "rien n'est parti");
    let (emailed_at, _) = fetch_emailed(&pool, invoice_id).await;
    assert!(emailed_at.is_none(), "non marquée");
}

/// Rate-limit (company, user) : seuil 2 → 3e envoi 429 avec Retry-After.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_email_rate_limited_returns_429(pool: MySqlPool) {
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool, MockMailer::new(), true, 2).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    for i in 1..=2 {
        let resp = app
            .client
            .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
            .bearer_auth(&token)
            .json(&json!({ "subject": "s", "body": "b" }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "envoi {i}/2");
    }
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 429, "3e envoi bloqué");
    assert!(
        resp.headers().get("retry-after").is_some(),
        "header Retry-After présent"
    );
}

/// 401 sans token (middleware auth en amont du rôle).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_email_requires_auth_returns_401(pool: MySqlPool) {
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .json(&json!({ "subject": "s", "body": "b" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

/// `PUT /companies/current/email` (Admin) : pose l'e-mail société → le
/// Reply-To des envois suivants l'utilise (décision #2 epic-20) ; effacement
/// (`email: null`) → Reply-To de nouveau omis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn company_email_endpoint_sets_reply_to(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    // Version courante via GET /companies/current (verrou optimiste).
    let current: serde_json::Value = app
        .client
        .get(app.url("/api/v1/companies/current"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let version = current["company"]["version"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url("/api/v1/companies/current/email"))
        .bearer_auth(&token)
        .json(&json!({ "email": "info@ci-test.ch", "version": version }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let updated: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(updated["email"], "info@ci-test.ch");
    let new_version = updated["version"].as_i64().unwrap();
    assert!(new_version > version, "verrou optimiste incrémenté");

    // L'envoi reprend l'e-mail société en Reply-To.
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "Facture", "body": "Bonjour" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let sent = mock.sent_emails();
    assert_eq!(
        sent.last().unwrap().reply_to.as_deref(),
        Some("info@ci-test.ch")
    );

    // Effacement : email null → Reply-To omis au prochain envoi.
    let resp = app
        .client
        .put(app.url("/api/v1/companies/current/email"))
        .bearer_auth(&token)
        .json(&json!({ "email": null, "version": new_version }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let cleared: serde_json::Value = resp.json().await.unwrap();
    assert!(cleared["email"].is_null());
}

/// E-mail société invalide → 400 VALIDATION_ERROR (aucune écriture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn company_email_invalid_returns_400(pool: MySqlPool) {
    let (_, _, _) = seed_sendable(&pool).await;
    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .put(app.url("/api/v1/companies/current/email"))
        .bearer_auth(&token)
        .json(&json!({ "email": "pas-un-email", "version": 1 }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// `PUT /companies/current/email` est Admin-only : Comptable → 403.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn company_email_requires_admin(pool: MySqlPool) {
    let (_, company_id, _) = seed_sendable(&pool).await;
    let phc = hash_password("password-compta-e2e").expect("hash");
    users::create(
        &pool,
        NewUser {
            username: "compta".into(),
            password_hash: phc,
            role: Role::Comptable,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap();
    let app = spawn_app(pool, MockMailer::new(), true, 20).await;
    let token = login(&app, "compta", "password-compta-e2e").await;
    let resp = app
        .client
        .put(app.url("/api/v1/companies/current/email"))
        .bearer_auth(&token)
        .json(&json!({ "email": "info@ci-test.ch", "version": 1 }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

/// Contact archivé (`active = false`) → 400 CONTACT_ARCHIVED sur preview ET
/// send (review Pass 1 ECH-2 : le carnet d'adresses le considère « à ne plus
/// utiliser » ; son e-mail ne doit plus recevoir de factures).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn archived_contact_returns_400(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, company_id, invoice_id) = seed_sendable(&pool).await;
    sqlx::query("UPDATE contacts SET active = FALSE WHERE company_id = ?")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{invoice_id}/email-preview")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "preview refusée");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CONTACT_ARCHIVED");

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "Facture", "body": "Bonjour" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "envoi refusé");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CONTACT_ARCHIVED");
    assert!(mock.sent_emails().is_empty(), "aucun e-mail parti");
    let (emailed_at, _) = fetch_emailed(&pool, invoice_id).await;
    assert!(emailed_at.is_none(), "facture non marquée");
}

/// Réactivation d'un contact (#2304, AC-2) : archivé, l'aperçu et l'envoi sont
/// refusés ; réactivé par la route, les deux passent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivated_contact_is_no_longer_refused_by_email(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, company_id, invoice_id) = seed_sendable(&pool).await;
    sqlx::query("UPDATE contacts SET active = FALSE WHERE company_id = ?")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (contact_id, version): (i64, i32) = sqlx::query_as(
        "SELECT c.id, c.version FROM contacts c JOIN invoices i ON i.contact_id = c.id \
         WHERE i.id = ?",
    )
    .bind(invoice_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let apercu = || async {
        app.client
            .get(app.url(&format!("/api/v1/invoices/{invoice_id}/email-preview")))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .status()
            .as_u16()
    };
    assert_eq!(apercu().await, 400, "archivé : aperçu refusé");

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/contacts/{contact_id}/reactivate")))
        .bearer_auth(&token)
        .json(&json!({ "version": version }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "réactivation");

    assert_eq!(apercu().await, 200, "réactivé : aperçu rendu");
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "Facture", "body": "Bonjour" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "envoi accepté");
    assert_eq!(mock.sent_emails().len(), 1);
}

/// `mark_emailed` marque même une facture passée `cancelled` mid-flight
/// (review Pass 1 ECH-1 : l'e-mail est PARTI — un avoir émis entre l'envoi
/// SMTP et le marquage ne doit pas faire perdre la trace emailed_at/audit).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mark_emailed_survives_cancelled_status(pool: MySqlPool) {
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    sqlx::query("UPDATE invoices SET status = 'cancelled' WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();

    let updated = invoices::mark_emailed(
        &pool,
        company_id,
        invoice_id,
        "pia@example.ch",
        "Facture",
        admin_id,
        None,
    )
    .await
    .expect("marquage malgré status cancelled");
    assert!(updated.emailed_at.is_some());
    assert_eq!(count_audit_emailed(&pool, invoice_id).await, 1);
}

/// `mark_emailed` sur facture supprimée → `DbError::NotFound` (le handler
/// mappe en 409 EMAIL_SENT_INVOICE_GONE + audit best-effort — la fenêtre
/// exacte n'est pas simulable en E2E, le mapping est vérifié au niveau repo).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mark_emailed_deleted_invoice_returns_not_found(pool: MySqlPool) {
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    sqlx::query("DELETE FROM invoice_lines WHERE invoice_id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();

    let r = invoices::mark_emailed(
        &pool,
        company_id,
        invoice_id,
        "pia@example.ch",
        "Facture",
        admin_id,
        None,
    )
    .await;
    assert!(
        matches!(r, Err(kesh_db::errors::DbError::NotFound)),
        "facture disparue → NotFound : {r:?}"
    );
}

/// Story 20-4 — `GET /_test/sent-emails` : capture disponible quand le boot
/// est en mode capture (test-mode + MockMailer partagé), 409 sinon.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn test_sent_emails_endpoint_captures_and_guards(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, _, invoice_id) = seed_sendable(&pool).await;

    // Spawn dédié : config test-mode (routes /_test montées) + poignée Some.
    let config = test_config().with_test_mode(true);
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
    let state = AppState {
        pool: pool.clone(),
        rate_limiter_password_change: Arc::new(kesh_api::middleware::rate_limit::RateLimiter::new(
            &config,
        )),
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        rate_limiter_recovery: Arc::new(kesh_api::build_recovery_rate_limiter()),
        rate_limiter_send_email: Arc::new(kesh_api::build_send_email_rate_limiter()),
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        i18n,
        users_exist: Arc::new(AtomicBool::new(true)),
        mailer: Arc::new(mock.clone()),
        smtp_ready: true,
        test_mock_mailer: Some(mock.clone()),
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: kesh_api::horloge::horloge_de_test(),
        // Story 37-2 — source factice, comme `new_for_tests`.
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
    let app = TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
    };
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    // Vide au départ (endpoint non authentifié — monté hors require_auth).
    let resp = app
        .client
        .get(app.url("/api/v1/_test/sent-emails"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["emails"].as_array().unwrap().len(), 0);

    // Un envoi → capturé avec le mapping camelCase complet.
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "Facture capture", "body": "Bonjour" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = app
        .client
        .get(app.url("/api/v1/_test/sent-emails"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let emails = body["emails"].as_array().unwrap();
    assert_eq!(emails.len(), 1);
    assert_eq!(emails[0]["to"], "pia@example.ch");
    assert_eq!(emails[0]["subject"], "Facture capture");
    assert_eq!(emails[0]["attachmentContentType"], "application/pdf");
    assert!(
        emails[0]["attachmentFilename"]
            .as_str()
            .unwrap()
            .starts_with("facture-"),
        "filename: {}",
        emails[0]["attachmentFilename"]
    );
    assert!(emails[0]["attachmentSize"].as_u64().unwrap() > 1000);

    // Purge au seed : POST /_test/seed vide le buffer.
    let resp = app
        .client
        .post(app.url("/api/v1/_test/seed"))
        .json(&json!({ "preset": "with-company" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "seed");
    let body: serde_json::Value = app
        .client
        .get(app.url("/api/v1/_test/sent-emails"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(body["emails"].as_array().unwrap().len(), 0, "buffer purgé");
}

/// Story 20-4 — test-mode SANS poignée de capture (boot sans SMTP factice)
/// → 400 VALIDATION_ERROR explicite (déviation documentée vs spec [409]),
/// pas un 200 vide ambigu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn test_sent_emails_endpoint_400_without_capture(pool: MySqlPool) {
    let config = test_config().with_test_mode(true);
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
    let state = AppState {
        pool,
        rate_limiter_password_change: Arc::new(kesh_api::middleware::rate_limit::RateLimiter::new(
            &config,
        )),
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        rate_limiter_recovery: Arc::new(kesh_api::build_recovery_rate_limiter()),
        rate_limiter_send_email: Arc::new(kesh_api::build_send_email_rate_limiter()),
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        i18n,
        users_exist: Arc::new(AtomicBool::new(true)),
        mailer: Arc::new(kesh_api::mail::NoopMailer),
        smtp_ready: false,
        test_mock_mailer: None,
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: kesh_api::horloge::horloge_de_test(),
        // Story 37-2 — source factice, comme `new_for_tests`.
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
    let resp = reqwest::Client::new()
        .get(format!("http://{addr}/api/v1/_test/sent-emails"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "AppError::Validation → 400 explicite");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("capture d'e-mails indisponible")
    );
}

// --- Story 21-5b : envoi de rappels par e-mail -------------------------------

/// Seed la config dunning (3 niveaux, grâce 5) via le seed lazy repo, puis pose les frais
/// 0/20/40 d'avant la Story 90-3 (#1876), dont les niveaux d'origine sont sans frais :
/// donnée posée directement, comme un administrateur les aurait fixées.
async fn seed_dunning(pool: &MySqlPool, company_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    sqlx::query(
        "UPDATE dunning_levels SET fee_amount = CASE level_number WHEN 2 THEN 20 WHEN 3 THEN 40 \
         ELSE fee_amount END WHERE company_id = ?",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn reminder_count(pool: &MySqlPool, invoice_id: i64) -> i64 {
    let (n,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM invoice_reminders WHERE invoice_id = ?")
            .bind(invoice_id)
            .fetch_one(pool)
            .await
            .unwrap();
    n
}

/// Preview d'un rappel niveau 2 : rendu serveur, destinataire verrouillé, frais mentionnés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reminder_preview_renders_level(pool: MySqlPool) {
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/invoices/{invoice_id}/reminder-preview?level=2"
        )))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["level"], 2);
    assert_eq!(body["to"], "pia@example.ch");
    assert!(!body["subject"].as_str().unwrap().is_empty());
    // Le corps du niveau 2 mentionne les frais de rappel (20.00).
    assert!(
        body["body"].as_str().unwrap().contains("20.00"),
        "corps niveau 2 mentionne reminderFee : {}",
        body["body"]
    );

    // level absent → 400 ; level inexistant → 422.
    let no_level = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{invoice_id}/reminder-preview")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(no_level.status(), 400, "level requis");
    let bad_level = app
        .client
        .get(app.url(&format!(
            "/api/v1/invoices/{invoice_id}/reminder-preview?level=99"
        )))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(bad_level.status(), 422);
}

/// Envoi unitaire happy path : e-mail capturé (PDF joint, destinataire verrouillé),
/// ligne invoice_reminders channel='email', audit invoice.reminder_sent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_happy_path(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel de paiement", "body": "Corps du rappel." }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["levelNumber"], 1);
    assert_eq!(body["channel"], "email");

    // E-mail capturé : destinataire verrouillé + PDF joint.
    let sent = mock.sent_emails();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].to, "pia@example.ch");
    assert!(
        sent[0]
            .attachment_filename
            .as_deref()
            .unwrap()
            .ends_with(".pdf")
    );

    // Ligne invoice_reminders + audit.
    assert_eq!(reminder_count(&pool, invoice_id).await, 1);
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'invoice.reminder_sent' AND entity_id = ?",
    )
    .bind(invoice_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
}

/// Story 118-5 (#2052) — l'instant d'un rappel envoyé par e-mail est celui de l'horloge de
/// l'application, non l'heure réelle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_is_dated_by_the_app_clock(pool: MySqlPool) {
    let instant: DateTime<Utc> = "2026-03-10T23:30:00Z".parse().unwrap();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let mailer = Arc::new(MockMailer::new());
    let app = spawn_app_a(pool.clone(), mailer, true, 20, Some(instant)).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let (s, r) = post_send(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 1, "subject": "R", "body": "B" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let sent_at: NaiveDateTime =
        sqlx::query_scalar("SELECT sent_at FROM invoice_reminders WHERE invoice_id = ?")
            .bind(invoice_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sent_at, instant.naive_utc());
}

/// Gardes unitaire : facture suspendue → 422 DUNNING_PAUSED, AUCUN e-mail parti (C1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_paused_rejected_before_smtp(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    sqlx::query("UPDATE invoices SET dunning_paused_at = UTC_TIMESTAMP(6) WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "DUNNING_PAUSED"
    );
    assert_eq!(
        mock.sent_emails().len(),
        0,
        "aucun e-mail parti (garde avant SMTP)"
    );
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// Garde unitaire : facture payée → 422 INVOICE_ALREADY_PAID, rien n'est parti (C1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_paid_invoice_rejected_before_smtp(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    sqlx::query("UPDATE invoices SET paid_at = UTC_TIMESTAMP(6) WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "INVOICE_ALREADY_PAID"
    );
    assert_eq!(mock.sent_emails().len(), 0, "aucun e-mail parti");
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// Garde unitaire : contact sans e-mail → CONTACT_EMAIL_MISSING, rien n'est parti.
///
/// **400** et non 422 : la variante `AppError::ContactEmailMissing` est partagée
/// avec l'envoi de facture Epic 20 (`errors.rs`, cf. `contact_without_email_returns_400`).
/// AC 15 annonce « 422 » — imprécision de la spec, le code fait foi (cf. Change Log).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_contact_without_email_rejected(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        None, // pas d'e-mail
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    seed_dunning(&pool, company_id).await;
    let invoice_id = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "CONTACT_EMAIL_MISSING"
    );
    assert_eq!(mock.sent_emails().len(), 0, "aucun e-mail parti");
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// Garde unitaire : subject/body vides (après trim) → 422, rien n'est parti.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_empty_content_returns_422(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "   ", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 422);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "INVOICE_EMAIL_EMPTY_CONTENT"
    );
    assert_eq!(mock.sent_emails().len(), 0, "aucun e-mail parti");
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// D18 : saut de niveau (> prochain) → 409 LEVEL_ALREADY_SENT avant SMTP ;
/// ré-envoi d'un niveau ≤ prochain autorisé (ré-émission volontaire).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_level_skip_rejected_but_resend_allowed(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    // Aucun rappel encore envoyé → prochain = 1. Viser 3 est un saut.
    let skip = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 3, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(skip.status(), 409, "saut de niveau refusé");
    assert_eq!(
        skip.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "LEVEL_ALREADY_SENT"
    );
    assert_eq!(mock.sent_emails().len(), 0, "saut → rien n'est parti");

    // Niveau 1 → OK, puis re-niveau 1 (≤ prochain) → autorisé (D18).
    for attempt in 1..=2 {
        let resp = app
            .client
            .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
            .bearer_auth(&token)
            .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps." }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 201, "envoi niveau 1, tentative {attempt}");
    }
    assert_eq!(
        mock.sent_emails().len(),
        2,
        "ré-émission niveau 1 autorisée"
    );
    assert_eq!(reminder_count(&pool, invoice_id).await, 2);
}

/// SMTP down → 500 et **rien n'est enregistré** : c'est la garantie que le patch
/// CRITICAL C1 devait apporter (ordre « SMTP puis enregistrer »).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_smtp_down_returns_500_and_records_nothing(pool: MySqlPool) {
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), MockMailer::failing(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 500);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "SMTP_SEND_FAILED"
    );
    assert_eq!(
        reminder_count(&pool, invoice_id).await,
        0,
        "e-mail pas parti → aucune trace de rappel"
    );
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'invoice.reminder_sent' AND entity_id = ?",
    )
    .bind(invoice_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "aucun audit d'envoi");
}

/// SMTP non configuré → 412, garde avant tout envoi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_smtp_not_configured_returns_412(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), false, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 412);
    assert_eq!(
        resp.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "SMTP_NOT_CONFIGURED"
    );
    assert_eq!(mock.sent_emails().len(), 0, "rien n'est parti");
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);

    // Le lot applique la même garde globale.
    let batch = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(batch.status(), 412, "lot : SMTP non configuré → 412 global");
    assert_eq!(mock.sent_emails().len(), 0);
}

/// Anti-IDOR : facture d'une autre company → 404 (unitaire), `INVOICE_NOT_FOUND`
/// per-facture (lot) — même code que « absente », pas de fuite d'existence.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_cross_tenant_is_invisible(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;

    // 2e company + son admin (pattern IDOR des e2e existants).
    let other_company = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Other Co', 'X 1\n1000 L', 'Pme', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    seed_dunning(&pool, other_company).await;
    let phc = hash_password("password-admin2-e2e").expect("hash");
    users::create(
        &pool,
        NewUser {
            username: "admin2".into(),
            password_hash: phc,
            role: Role::Admin,
            active: true,
            company_id: other_company,
            email: None,
        },
    )
    .await
    .unwrap();

    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin2", "password-admin2-e2e").await;
    echues_il_y_a_30_jours(&pool).await;

    // Unitaire → 404.
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "facture d'une autre company invisible");

    // Lot → failed[] INVOICE_NOT_FOUND, HTTP 200 (succès partiel = succès HTTP).
    let batch = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(batch.status(), 200);
    let body: serde_json::Value = batch.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["invoiceId"], invoice_id);
    assert_eq!(
        failed[0]["errorCode"], "INVOICE_NOT_FOUND",
        "cross-tenant indiscernable d'une facture absente"
    );
    assert_eq!(mock.sent_emails().len(), 0, "aucun e-mail cross-tenant");
}

/// RBAC : Consultation → 403 sur les 3 routes rappels (comptable_routes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_consultation_role_returns_403(pool: MySqlPool) {
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let phc = hash_password("password-consult-e2e").expect("hash");
    users::create(
        &pool,
        NewUser {
            username: "consult".into(),
            password_hash: phc,
            role: Role::Consultation,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap();

    let app = spawn_app(pool.clone(), MockMailer::new(), true, 20).await;
    let token = login(&app, "consult", "password-consult-e2e").await;
    echues_il_y_a_30_jours(&pool).await;

    let preview = app
        .client
        .get(app.url(&format!(
            "/api/v1/invoices/{invoice_id}/reminder-preview?level=1"
        )))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(preview.status(), 403, "preview Comptable+");

    let unit = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(unit.status(), 403, "envoi unitaire Comptable+");

    let batch = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(batch.status(), 403, "envoi lot Comptable+");
}

/// Contenu trop long → 400 AVANT le SMTP, rien n'est parti (review Pass 3).
///
/// Sans cette garde, `invoice_reminders.subject`/`body` (colonnes TEXT) rejetaient
/// l'INSERT en MariaDB 1406 **après** l'envoi : l'e-mail partait chez le débiteur,
/// aucune trace n'était écrite, et chaque re-essai le renvoyait à l'identique.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_oversized_content_rejected_before_smtp(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    // Corps > 10 000 caractères.
    let huge_body = "a".repeat(10_001);
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": huge_body }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "corps trop long refusé");

    // Objet > 500 caractères.
    let huge_subject = "s".repeat(501);
    let subj = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": huge_subject, "body": "Corps." }))
        .send()
        .await
        .unwrap();
    assert_eq!(subj.status(), 400, "objet trop long refusé");

    assert_eq!(
        mock.sent_emails().len(),
        0,
        "garde AVANT le SMTP — aucun e-mail parti"
    );
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);

    // La borne haute reste acceptée (pas de régression sur un contenu légitime).
    let ok = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "b".repeat(10_000) }))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), 201, "10 000 caractères pile → accepté");
    assert_eq!(reminder_count(&pool, invoice_id).await, 1);
}

/// Lot : panne SMTP → `SMTP_SEND_FAILED` per-facture dans un HTTP 200, sans tuer
/// le lot ni escalader (review Pass 4 — ce chemin, ajouté en Pass 3 avec son log
/// `error!`, n'avait aucun test).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_smtp_failure_is_per_invoice(pool: MySqlPool) {
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    seed_dunning(&pool, company_id).await;
    let a = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let b = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;

    let app = spawn_app(pool.clone(), MockMailer::failing(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [a, b] }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "panne SMTP → per-facture, pas d'escalade"
    );
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "les 2 factures échouent individuellement");
    for f in failed {
        assert_eq!(f["errorCode"], "SMTP_SEND_FAILED");
    }
    // Aucun e-mail parti → aucune trace, cohérent avec l'unitaire.
    assert_eq!(reminder_count(&pool, a).await, 0);
    assert_eq!(reminder_count(&pool, b).await, 0);
}

/// Lot : template surdimensionné → `REMINDER_CONTENT_TOO_LONG` per-facture AVANT le
/// SMTP (review Pass 4 — chemin ajouté en Pass 3 sans test). Atteignable car
/// `email_templates` ne borne pas la longueur à l'enregistrement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_oversized_template_rejected_before_smtp(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;

    // Override de template niveau 1 avec un corps > REMINDER_BODY_MAX (10 000).
    email_templates::upsert_override(
        &pool,
        company_id,
        EmailTemplateType::InvoiceReminder,
        Language::Fr,
        1,
        None,
        admin_id,
        None,
        "Rappel".to_string(),
        "x".repeat(10_001),
    )
    .await
    .expect("upsert override");

    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["errorCode"], "REMINDER_CONTENT_TOO_LONG");
    assert_eq!(
        failed[0]["details"]["bodyMax"], 10_000,
        "details porte la borne dépassée"
    );
    assert_eq!(
        mock.sent_emails().len(),
        0,
        "garde AVANT le SMTP — rien n'est parti"
    );
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// Lot plus grand que le quota d'envoi → 422 (et non un 429 perpétuel) : aucune
/// attente ne peut le rendre acceptable (review Pass 3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_over_send_quota_returns_422(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    seed_dunning(&pool, company_id).await;
    let a = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let b = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let c = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;

    // Quota d'envoi = 2, lot de 3 → impossible par construction, fenêtre vierge.
    let app = spawn_app(pool.clone(), mock.clone(), true, 2).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [a, b, c] }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        422,
        "lot > quota → 422, pas un 429 perpétuel"
    );
    let corps = resp.json::<serde_json::Value>().await.unwrap();
    assert_eq!(corps["error"]["code"], "BATCH_EXCEEDS_SEND_QUOTA");
    // #1348 (story v0200-corrections-mineures, AC2) — le message dit le quota : ni la
    // clé brute (clé absente du catalogue, avant le correctif), ni `{$max}` (clé
    // présente mais appelée par `t`, sans arguments : M18). Il égale le texte fr-CH
    // (`config.locale`) rendu avec 2, marques d'isolation retirées comme le fait
    // `t_args`.
    let message = corps["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains('2'),
        "le quota manque au message : « {message} »"
    );
    assert!(
        !message.contains("$max"),
        "variable non rendue : « {message} »"
    );
    assert_ne!(
        message, "error-batch-exceeds-send-quota",
        "clé brute rendue"
    );
    let bundle = kesh_i18n::I18nBundle::load(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("kesh-i18n/locales")
            .as_path(),
    )
    .unwrap();
    let mut args = kesh_i18n::FluentArgs::new();
    args.set("max", 2);
    let attendu = bundle
        .format(
            &kesh_i18n::Locale::FrCh,
            "error-batch-exceeds-send-quota",
            Some(&args),
        )
        .replace(['\u{2068}', '\u{2069}'], "");
    assert_eq!(message, attendu);
    assert_eq!(mock.sent_emails().len(), 0, "aucun e-mail parti");
}

/// Contact archivé APRÈS création de la facture (la création, elle, refuse un
/// contact archivé — cf. `invoices.rs`) : le rappel est refusé sur les 2 surfaces.
///
/// Le lot renvoie `CONTACT_ARCHIVED` et **non** `CONTACT_EMAIL_MISSING` (review
/// Pass 2) : le contact a bien un e-mail, il est seulement archivé — annoncer
/// « e-mail manquant » enverrait l'utilisateur corriger le mauvais problème.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_archived_contact_reports_archived_not_missing_email(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    // Le contact a un e-mail (seed_sendable) — on l'archive seulement.
    sqlx::query("UPDATE contacts SET active = FALSE WHERE company_id = ?")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    // Unitaire → 400 CONTACT_ARCHIVED (variante partagée Epic 20).
    let unit = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "x", "body": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(unit.status(), 400);
    assert_eq!(
        unit.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "CONTACT_ARCHIVED"
    );

    // Lot → failed[] CONTACT_ARCHIVED, HTTP 200.
    let batch = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(batch.status(), 200);
    let body: serde_json::Value = batch.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"], "CONTACT_ARCHIVED",
        "le contact a un e-mail — le code doit dire ARCHIVED, pas EMAIL_MISSING"
    );

    assert_eq!(mock.sent_emails().len(), 0, "aucun e-mail parti");
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// Pré-check de capacité du lot : lot > slots restants → 429 global AVANT le
/// 1er SMTP (aucun e-mail parti — pas de blocage à mi-course). Vérifie aussi que
/// `Retry-After` reflète la fenêtre réelle et non un `1` codé en dur (review Pass 1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_capacity_precheck_returns_429(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    seed_dunning(&pool, company_id).await;
    let inv_a = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let inv_b = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;

    // Seuil 2 : un envoi unitaire consomme 1 slot → il en reste 1, insuffisant pour un lot de 2.
    let app = spawn_app(pool.clone(), mock.clone(), true, 2).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let warmup = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{inv_a}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps." }))
        .send()
        .await
        .unwrap();
    assert_eq!(warmup.status(), 201, "1er envoi consomme un slot");
    assert_eq!(mock.sent_emails().len(), 1);

    let batch = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [inv_a, inv_b] }))
        .send()
        .await
        .unwrap();
    assert_eq!(batch.status(), 429, "lot de 2 > 1 slot restant");
    let retry_after: u64 = batch
        .headers()
        .get("retry-after")
        .expect("header Retry-After présent")
        .to_str()
        .unwrap()
        .parse()
        .expect("Retry-After entier");
    assert!(
        retry_after > 1,
        "Retry-After doit refléter la fenêtre réelle (~900 s), pas un 1 codé en dur — obtenu {retry_after}"
    );
    assert_eq!(
        mock.sent_emails().len(),
        1,
        "pré-check global → aucun e-mail supplémentaire (pas de blocage mi-course)"
    );
}

/// Envoi par lot : succès partiel { accepted, failed } + cap dur.
///
/// AC 16 : 1 OK + 1 payée + 1 sans e-mail → 1 accepted, 2 failed avec les bons codes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_partial_success(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id) = seed_base(&pool).await;
    let contact_id = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    // 2e contact sans e-mail → CONTACT_EMAIL_MISSING per-facture.
    let mute_contact = seed_contact(
        &pool,
        company_id,
        admin_id,
        None,
        None,
        Salutation::Madame,
        Some("Muet"),
    )
    .await;
    seed_primary_bank(&pool, company_id).await;
    seed_dunning(&pool, company_id).await;
    let ok_invoice = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let paid_invoice = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let mute_invoice = seed_validated_invoice(&pool, company_id, mute_contact, admin_id).await;
    sqlx::query("UPDATE invoices SET paid_at = UTC_TIMESTAMP(6) WHERE id = ?")
        .bind(paid_invoice)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [ok_invoice, paid_invoice, mute_invoice] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "succès partiel = succès HTTP");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1);
    assert_eq!(body["accepted"][0]["invoiceId"], ok_invoice);
    assert_eq!(body["accepted"][0]["levelNumber"], 1);

    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "2 échecs per-facture");
    let code_for = |id: i64| -> String {
        failed
            .iter()
            .find(|f| f["invoiceId"] == id)
            .unwrap_or_else(|| panic!("facture {id} absente de failed[]"))["errorCode"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(code_for(paid_invoice), "INVOICE_ALREADY_PAID");
    assert_eq!(code_for(mute_invoice), "CONTACT_EMAIL_MISSING");
    // `details` fait partie de la signature canonique FailedProposal (Epic 8).
    for f in failed {
        assert!(
            f.get("details").is_some(),
            "champ details présent (null admis) : {f}"
        );
    }
    assert_eq!(
        mock.sent_emails().len(),
        1,
        "un seul e-mail effectivement parti"
    );

    // Cap dur 20 : un lot de 21 → 422.
    let too_many: Vec<i64> = (1..=21).collect();
    let cap = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": too_many }))
        .send()
        .await
        .unwrap();
    assert_eq!(cap.status(), 422);
    assert_eq!(
        cap.json::<serde_json::Value>().await.unwrap()["error"]["code"],
        "BATCH_TOO_LARGE"
    );
}

// ─── Story 25-4-b2 (#416) — le rappel réclame le reste dû ─────────────────────

/// Règle `amount` sur la facture par compte interne (caisse 1000), à une date
/// postérieure à la facture du montage (14.04.2026).
async fn settle(
    pool: &MySqlPool,
    admin_id: i64,
    company_id: i64,
    invoice_id: i64,
    amount: rust_decimal::Decimal,
) {
    let (cash,): (i64,) =
        sqlx::query_as("SELECT id FROM accounts WHERE company_id = ? AND number = '1000'")
            .bind(company_id)
            .fetch_one(pool)
            .await
            .unwrap();
    common::settle_at_current_version(
        pool,
        admin_id,
        company_id,
        invoice_id,
        kesh_db::entities::SettlementChoice::InternalAccount { account_id: cash },
        amount,
        NaiveDate::from_ymd_opt(2026, 5, 20).unwrap(),
    )
    .await
    .expect("règlement");
}

/// AC 1, 2, 10 — l'aperçu d'un rappel sur une facture RÉGLÉE EN PARTIE réclame
/// le reste dû plus les frais : 108.10 réglée de 40 → reste 68.10 ; niveau 2
/// (frais 20.00) → `{totalDue}` = 88.10, et non 128.10 (TTC + frais). Niveau 1
/// (frais nuls) : 68.10, et aucune phrase de frais.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reminder_preview_claims_the_amount_due(pool: MySqlPool) {
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    settle(&pool, admin_id, company_id, invoice_id, dec!(40.00)).await;
    let app = spawn_app(pool.clone(), MockMailer::new(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let preview = |level: i16| {
        app.client
            .get(app.url(&format!(
                "/api/v1/invoices/{invoice_id}/reminder-preview?level={level}"
            )))
            .bearer_auth(&token)
            .send()
    };
    let body: serde_json::Value = preview(2).await.unwrap().json().await.unwrap();
    let text = body["body"].as_str().unwrap();
    assert!(text.contains("88.10"), "reste 68.10 + frais 20.00 : {text}");
    assert!(!text.contains("128.10"), "plus le TTC + frais : {text}");
    assert!(
        text.contains("108.10"),
        "{{amount}} reste le TTC de la facture : {text}"
    );
    assert!(
        text.contains("frais de rappel de 20.00"),
        "{{feeNotice}} dit les frais : {text}"
    );

    let body: serde_json::Value = preview(1).await.unwrap().json().await.unwrap();
    let text = body["body"].as_str().unwrap();
    assert!(
        text.contains("68.10"),
        "niveau 1 sans frais : le reste seul : {text}"
    );
    assert!(
        !text.to_lowercase().contains("frais"),
        "à zéro, rien ne s'affiche : {text}"
    );
}

/// AC 5 — l'envoi unitaire joint un RAPPEL, nommé comme tel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_attaches_a_reminder_pdf(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    settle(&pool, admin_id, company_id, invoice_id, dec!(40.00)).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps." }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let sent = mock.sent_emails();
    let name = sent[0].attachment_filename.as_deref().unwrap();
    assert!(
        name.starts_with("rappel-") && name.ends_with(".pdf"),
        "la pièce jointe est un rappel : {name}"
    );
}

/// AC 9 — reste dû nul sur une facture validée sans `paid_at` (état hérité,
/// fabriqué en SQL) : refus NOMMÉ `REMINDER_NOTHING_DUE` à l'aperçu, à l'envoi
/// unitaire — avant le SMTP — et, en lot, en échec PAR FACTURE, pas en
/// `DATABASE_ERROR`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reminder_with_nothing_due_is_refused_by_name(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    settle(&pool, admin_id, company_id, invoice_id, dec!(108.10)).await;
    sqlx::query("UPDATE invoices SET paid_at = NULL WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let preview = app
        .client
        .get(app.url(&format!(
            "/api/v1/invoices/{invoice_id}/reminder-preview?level=1"
        )))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(preview.status(), 422);
    let body: serde_json::Value = preview.json().await.unwrap();
    assert_eq!(body["error"]["code"], "REMINDER_NOTHING_DUE", "{body}");

    let unit = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps." }))
        .send()
        .await
        .unwrap();
    assert_eq!(unit.status(), 422);
    assert_eq!(mock.sent_emails().len(), 0, "refusé AVANT le SMTP");

    let batch = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(batch.status(), 200);
    let body: serde_json::Value = batch.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(
        failed[0]["errorCode"], "REMINDER_NOTHING_DUE",
        "pas DATABASE_ERROR"
    );
    assert_eq!(mock.sent_emails().len(), 0);
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

/// Revue de code 25-4-b2, P1 (HIGH) — ⛔ un règlement arrivé entre l'aperçu et
/// l'envoi unitaire : le texte validé annonce l'ancien reste, la QR recalculée le
/// nouveau. L'envoi qui renvoie les montants de l'aperçu est REFUSÉ (409), rien
/// ne part ; un nouvel aperçu permet l'envoi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_refuses_amounts_changed_since_preview(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let preview = || async {
        let v: serde_json::Value = app
            .client
            .get(app.url(&format!(
                "/api/v1/invoices/{invoice_id}/reminder-preview?level=1"
            )))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        v
    };
    let send = |p: serde_json::Value| {
        app.client
            .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
            .bearer_auth(&token)
            .json(&json!({
                "levelNumber": 1,
                "subject": p["subject"],
                "body": p["body"],
                "expectedAmountDue": p["amountDue"],
                "expectedFees": p["fees"],
            }))
            .send()
    };

    let avant = preview().await;
    assert_eq!(
        avant["amountDue"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap(),
        dec!(108.10),
        "l'aperçu dit le reste sur lequel il a rendu le texte : {avant}"
    );
    // Un règlement arrive pendant que l'aperçu est ouvert.
    settle(&pool, admin_id, company_id, invoice_id, dec!(40.00)).await;

    let refus = send(avant).await.unwrap();
    assert_eq!(refus.status(), 409);
    let body: serde_json::Value = refus.json().await.unwrap();
    assert_eq!(body["error"]["code"], "REMINDER_AMOUNTS_CHANGED", "{body}");
    assert_eq!(mock.sent_emails().len(), 0, "rien n'est parti");
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);

    // Un nouvel aperçu : le texte et la QR disent le même reste.
    let apres = preview().await;
    assert!(apres["body"].as_str().unwrap().contains("68.10"), "{apres}");
    assert_eq!(send(apres).await.unwrap().status(), 201);
    assert_eq!(mock.sent_emails().len(), 1);
}

// ─── Story 35-2a (#955, AC11) — le refus du PDF nomme le champ ───────────

/// Une facture prête à l'envoi dont le client habite `Ve→vey` (flèche,
/// refusée par la QR-facture) ; la facture n'est jamais figée.
/// Rend `(admin_id, company_id, invoice_id)`, comme `seed_sendable` (Story
/// 35-2b : le lot a besoin d'`admin_id` pour semer une seconde facture).
async fn seed_sendable_ve_vey(pool: &MySqlPool) -> (i64, i64, i64) {
    let (admin_id, company_id, invoice_id) = seed_sendable(pool).await;
    sqlx::query(
        "UPDATE contacts SET address_city = ? \
         WHERE id = (SELECT contact_id FROM invoices WHERE id = ?)",
    )
    .bind("Ve\u{2192}vey")
    .bind(invoice_id)
    .execute(pool)
    .await
    .unwrap();
    (admin_id, company_id, invoice_id)
}

/// Le 400 `INVOICE_NOT_PDF_READY`, dont le message nomme la localité du client
/// et le point de code ; rien n'est parti.
async fn assert_refus_nomme_la_localite(resp: reqwest::Response, mock: &MockMailer) {
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVOICE_NOT_PDF_READY", "{body}");
    let m = body["error"]["message"].as_str().unwrap();
    assert!(m.contains("localité du client"), "{m}");
    assert!(m.contains("U+2192"), "{m}");
    assert_eq!(mock.sent_emails().len(), 0, "rien n'est parti");
}

/// L'envoi de la facture par e-mail.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_email_refus_pdf_nomme_le_champ(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, _, invoice_id) = seed_sendable_ve_vey(&pool).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(&token)
        .json(&json!({ "subject": "Facture", "body": "Corps." }))
        .send()
        .await
        .unwrap();
    assert_refus_nomme_la_localite(resp, &mock).await;
}

/// Le rappel seul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_refus_pdf_nomme_le_champ(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, company_id, invoice_id) = seed_sendable_ve_vey(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps du rappel." }))
        .send()
        .await
        .unwrap();
    assert_refus_nomme_la_localite(resp, &mock).await;
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);
}

// ─── Story 35-2b (#955, AC1) — le lot de rappels dit pourquoi le PDF est refusé ───

/// La valeur fr-CH d'une clé, lue au catalogue réel (celui que `spawn_app`
/// charge), variables Fluent données par `args`, marques d'isolation retirées —
/// non un littéral recopié.
fn phrase_fr(cle: &str, args: Option<&kesh_i18n::FluentArgs<'_>>) -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("kesh-i18n/locales");
    let bundle = kesh_i18n::I18nBundle::load(&dir).expect("catalogue");
    let valeur = bundle
        .format(&kesh_i18n::Locale::FrCh, cle, args)
        .replace(['\u{2068}', '\u{2069}'], "");
    assert_ne!(valeur, cle, "{cle} absente du catalogue fr-CH");
    valeur
}

/// Un lot de deux factures dont le PDF est refusé pour deux causes : la localité
/// `Ve→vey` du premier client, l'adresse absente du second. Chaque échec porte
/// `details = { message }`, la phrase de la route unitaire ; rien n'est parti.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_refus_pdf_porte_le_message(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, ve_vey_invoice) = seed_sendable_ve_vey(&pool).await;
    // Second contact, distinct, avec e-mail (sinon CONTACT_EMAIL_MISSING passe
    // avant le rendu), puis sans aucune des quatre colonnes de l'adresse.
    let sans_adresse = seed_contact(
        &pool,
        company_id,
        admin_id,
        Some("sans-adresse@example.ch"),
        None,
        Salutation::Monsieur,
        Some("Sansadresse"),
    )
    .await;
    let sans_adresse_invoice =
        seed_validated_invoice(&pool, company_id, sans_adresse, admin_id).await;
    sqlx::query(
        "UPDATE contacts SET address_street = NULL, address_building = NULL, \
         address_postal_code = NULL, address_city = NULL WHERE id = ?",
    )
    .bind(sans_adresse)
    .execute(&pool)
    .await
    .unwrap();
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [ve_vey_invoice, sans_adresse_invoice] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "succès partiel = succès HTTP");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0, "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "{body}");
    let message_de = |id: i64| -> String {
        let f = failed
            .iter()
            .find(|f| f["invoiceId"] == id)
            .unwrap_or_else(|| panic!("facture {id} absente de failed[] : {body}"));
        assert_eq!(f["errorCode"], "INVOICE_NOT_PDF_READY", "{f}");
        let details = &f["details"];
        assert_eq!(
            details
                .as_object()
                .unwrap_or_else(|| panic!("details n'est pas un objet : {f}"))
                .keys()
                .collect::<Vec<_>>(),
            ["message"],
            "message est le seul champ de details : {f}"
        );
        details["message"].as_str().unwrap().to_string()
    };

    let m = message_de(ve_vey_invoice);
    assert!(m.contains("localité du client"), "{m}");
    assert!(m.contains("U+2192"), "{m}");

    assert_eq!(
        message_de(sans_adresse_invoice),
        phrase_fr("invoice-pdf-error-client-address-required", None)
    );

    assert_eq!(mock.sent_emails().len(), 0, "rien n'est parti");
    assert_eq!(reminder_count(&pool, ve_vey_invoice).await, 0);
    assert_eq!(reminder_count(&pool, sans_adresse_invoice).await, 0);
}

/// Story 35-2b (angle mort de la fiche) — l'en-tête qui déborde, sous catalogue
/// réel : au lot, le refus porte la phrase de la route unitaire
/// `INVOICE_PDF_HEADER_OVERFLOW`, sous le code du lot. Montage repris de
/// `invoice_pdf_e2e::pdf_header_overflow_returns_400_with_its_own_code`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_entete_qui_deborde_porte_le_message(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_, company_id, invoice_id) = seed_sendable(&pool).await;
    sqlx::query(
        "UPDATE companies SET address = ?, phone = ?, email = ?, website = ? WHERE id = ?",
    )
    .bind("Ligne 1\nLigne 2\nLigne 3\nLigne 4\nLigne 5\nLigne 6\nLigne 7\nLigne 8\nLigne 9\nLigne 10")
    .bind("+41 21 123 45 67")
    .bind("contact@demo.ch")
    .bind("https://demo.ch")
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE contacts SET address = ? \
         WHERE id = (SELECT contact_id FROM invoices WHERE id = ?)",
    )
    .bind("Dest 1\nDest 2\nDest 3\nDest 4\nDest 5\nDest 6\nDest 7\nDest 8\nDest 9\nDest 10")
    .bind(invoice_id)
    .execute(&pool)
    .await
    .unwrap();
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["errorCode"], "INVOICE_NOT_PDF_READY", "{body}");

    let attendu = phrase_fr("error-invoice-pdf-header-overflow", None);
    assert_eq!(
        failed[0]["details"],
        json!({ "message": attendu }),
        "{body}"
    );
    assert_eq!(mock.sent_emails().len(), 0, "rien n'est parti");
}

/// Story 35-2b (revue P1 E2, E3) — un lot **mixte**, sous catalogue réel : une
/// facture dont une ligne est plus haute qu'une page (fix-1374, D9 : le seul refus du
/// rendu), une facture envoyable et une facture payée. Le refus porte la phrase neutre
/// de `error-invoice-too-many-lines-for-pdf`, sans argument ni marque d'isolation, en
/// `details = { message }` seul (D11) ; l'envoi réussi reste dans `accepted` ; l'autre
/// échec garde `details` nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn send_reminder_batch_mixte_trop_de_lignes_porte_le_message(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, ok_invoice) = seed_sendable(&pool).await;
    let contact_id: i64 = sqlx::query_scalar("SELECT contact_id FROM invoices WHERE id = ?")
        .bind(ok_invoice)
        .fetch_one(&pool)
        .await
        .unwrap();
    let longue = seed_validated_invoice_lines(&pool, company_id, contact_id, admin_id, true).await;
    let payee = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    sqlx::query("UPDATE invoices SET paid_at = UTC_TIMESTAMP(6) WHERE id = ?")
        .bind(payee)
        .execute(&pool)
        .await
        .unwrap();
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [longue, ok_invoice, payee] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "succès partiel = succès HTTP");
    let body: serde_json::Value = resp.json().await.unwrap();
    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1, "{body}");
    assert_eq!(accepted[0]["invoiceId"], ok_invoice, "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "{body}");
    let echec = |id: i64| {
        failed
            .iter()
            .find(|f| f["invoiceId"] == id)
            .unwrap_or_else(|| panic!("facture {id} absente de failed[] : {body}"))
    };

    let attendu = phrase_fr("error-invoice-too-many-lines-for-pdf", None);
    assert!(
        !attendu.chars().any(|c| c.is_ascii_digit()),
        "phrase neutre : {attendu}"
    );
    let refus = echec(longue);
    assert_eq!(refus["errorCode"], "INVOICE_NOT_PDF_READY", "{refus}");
    assert_eq!(refus["details"], json!({ "message": attendu }), "{refus}");
    let message = refus["details"]["message"].as_str().unwrap();
    assert!(
        !message.contains(['\u{2068}', '\u{2069}']),
        "marques d'isolation dans le message : {message:?}"
    );

    let paye = echec(payee);
    assert_eq!(paye["errorCode"], "INVOICE_ALREADY_PAID", "{paye}");
    assert!(paye["details"].is_null(), "{paye}");
    assert_eq!(
        mock.sent_emails().len(),
        1,
        "seul l'envoi accepté est parti"
    );
}

// ─── Story 71-1a (#1784, D3) — le lot face à un serveur muet ou lent ──────────

/// Un `SmtpMailer` réel contre le faux serveur `port`, avec les échéances injectées.
fn smtp_mailer_de_test(port: u16, echeances: kesh_api::mail::Echeances) -> Arc<dyn Mailer> {
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("locales"),
    );
    Arc::new(
        kesh_api::mail::SmtpMailer::pour_test(
            "127.0.0.1",
            port,
            false,
            "kesh-essai",
            "Secret-De-Test-71",
            "noreply@kesh.test".parse().unwrap(),
            i18n,
            30,
            echeances,
        )
        .expect("mailer de test"),
    )
}

/// Trois factures validées d'un même contact, dunning seedé, prêtes pour un lot.
async fn seed_lot_de_trois(pool: &MySqlPool) -> Vec<i64> {
    let (admin_id, company_id) = seed_base(pool).await;
    let contact_id = seed_contact(
        pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(pool, company_id).await;
    seed_dunning(pool, company_id).await;
    let mut ids = Vec::new();
    for _ in 0..3 {
        ids.push(seed_validated_invoice(pool, company_id, contact_id, admin_id).await);
    }
    ids
}

async fn lot(app: &TestApp, token: &str, ids: &[i64]) -> serde_json::Value {
    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(token)
        .json(&json!({ "invoiceIds": ids }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "un lot partiel reste un 200");
    resp.json().await.unwrap()
}

/// Les `failed[]` du lot : (identifiant, code, `details.skipped`).
fn echecs(body: &serde_json::Value) -> Vec<(i64, String, bool)> {
    body["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["invoiceId"].as_i64().unwrap(),
                f["errorCode"].as_str().unwrap().to_string(),
                f["details"]["skipped"].as_bool().unwrap_or(false),
            )
        })
        .collect()
}

/// (a) Serveur muet : une tentative, qui atteint l'échéance de Kesh ; les deux autres
/// factures ne sont pas tentées (`skipped`), sans jeton de quota.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_serveur_muet_une_tentative_puis_les_autres_non_tentees(pool: MySqlPool) {
    use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script};
    let ids = seed_lot_de_trois(&pool).await;
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        banniere: Reponse::Silence,
        ..Script::default()
    }])
    .await;
    let mailer = smtp_mailer_de_test(
        serveur.port(),
        kesh_api::mail::Echeances {
            envoi_complet: Duration::from_millis(300),
            ..Default::default()
        },
    );
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 3).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let debut = std::time::Instant::now();
    let body = lot(&app, &token, &ids).await;
    assert!(
        debut.elapsed() < Duration::from_secs(20),
        "le lot ne dure pas trois échéances de production"
    );
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    let e = echecs(&body);
    assert_eq!(e.len(), 3, "les trois factures sont en failed[] : {body}");
    assert!(e.iter().all(|(_, code, _)| code == "SMTP_SEND_FAILED"));
    assert_eq!(
        e.iter().filter(|(_, _, skipped)| *skipped).count(),
        2,
        "deux factures non tentées (details.skipped) : {body}"
    );
    assert!(
        !e[0].2,
        "la première (la tentée) n'est pas `skipped` : {body}"
    );
    // Une seule connexion au serveur : les deux autres factures n'ont rien tenté.
    assert_eq!(serveur.connexions().len(), 1, "une seule tentative d'envoi");
    for id in &ids {
        assert_eq!(reminder_count(&pool, *id).await, 0);
    }
    // Quota 3, un seul jeton consommé (la tentative faite) : un second lot de deux
    // factures passe le pré-check de capacité ; avec trois jetons pris, il rendrait 429.
    let second = lot(&app, &token, &ids[..2]).await;
    assert_eq!(second["failed"].as_array().unwrap().len(), 2, "{second}");
}

/// Budget de lot injecté aux tests (b) et (b'), et durée de l'envoi du faux serveur : la
/// première facture part bien sous le budget (marge de 1,5 s pour sa transaction et son
/// rendu, même sous la charge de nextest), puis son envoi dépasse le budget (2 s > 1,5 s).
const BUDGET_LOT_TEST: Duration = Duration::from_millis(1500);
const ENVOI_LENT_TEST: Duration = Duration::from_millis(2000);

/// (b) Serveur lent mais répondant (chaque envoi 2 s), budget de lot injecté à 1,5 s :
/// les factures suivantes, commencées après le budget, sont écartées sans envoi ; aucune
/// n'est tentée après lui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_serveur_lent_les_factures_au_dela_du_budget_sont_non_tentees(pool: MySqlPool) {
    use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script};
    let ids = seed_lot_de_trois(&pool).await;
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        data_fin: Reponse::Apres(
            ENVOI_LENT_TEST,
            Box::new(Reponse::ligne("250 2.0.0 Queued")),
        ),
        ..Script::default()
    }])
    .await;
    let mailer = smtp_mailer_de_test(
        serveur.port(),
        kesh_api::mail::Echeances {
            lot: BUDGET_LOT_TEST,
            ..Default::default()
        },
    );
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let body = lot(&app, &token, &ids).await;
    let acceptees = body["accepted"].as_array().unwrap().len();
    let e = echecs(&body);
    assert_eq!(acceptees + e.len(), 3, "toute facture est rendue : {body}");
    assert!(acceptees >= 1, "la première, sous le budget, part : {body}");
    assert!(
        !e.is_empty()
            && e.iter()
                .all(|(_, code, skipped)| code == "SMTP_SEND_FAILED" && *skipped),
        "les factures au-delà du budget sont non tentées : {body}"
    );
    assert_eq!(
        serveur.donnees().len(),
        acceptees,
        "aucun envoi après le budget"
    );
}

/// (b') M1 de la P6 : une facture commencée après le budget est écartée **en tête**, avant
/// son verrou `FOR UPDATE` et son rendu. Preuve : le test tient lui-même le verrou de la
/// deuxième et de la troisième facture. Si le lot les verrouillait avant de les écarter, il
/// attendrait la fin de ce verrou (timeout de MariaDB, bien au-delà de la borne ci-dessous)
/// et ne rendrait pas `skipped` ; le rendu du PDF, lui, vient après ce verrou.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_les_factures_ecartees_ne_sont_ni_verrouillees_ni_rendues(pool: MySqlPool) {
    use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script};
    let ids = seed_lot_de_trois(&pool).await;
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        data_fin: Reponse::Apres(
            ENVOI_LENT_TEST,
            Box::new(Reponse::ligne("250 2.0.0 Queued")),
        ),
        ..Script::default()
    }])
    .await;
    let mailer = smtp_mailer_de_test(
        serveur.port(),
        kesh_api::mail::Echeances {
            lot: BUDGET_LOT_TEST,
            ..Default::default()
        },
    );
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    // Le test tient le verrou de ligne des deux factures qui seront écartées.
    let mut verrou = pool.begin().await.unwrap();
    // Une requête par clé primaire : un verrou de ligne seul, sans verrou d'intervalle (un
    // `IN (…)` verrouillerait aussi l'écart qui précède la première facture).
    for id in &ids[1..] {
        sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
            .bind(id)
            .fetch_all(&mut *verrou)
            .await
            .unwrap();
    }

    let debut = std::time::Instant::now();
    let body = lot(&app, &token, &ids).await;
    let duree = debut.elapsed();
    verrou.rollback().await.unwrap();

    assert!(
        duree < Duration::from_secs(15),
        "le lot a attendu le verrou d'une facture écartée ({duree:?}) : {body}"
    );
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
    let e = echecs(&body);
    assert_eq!(e.len(), 2, "{body}");
    assert!(
        e.iter()
            .all(|(_, code, skipped)| code == "SMTP_SEND_FAILED" && *skipped),
        "les deux factures écartées sont `skipped` : {body}"
    );
}

/// (c) Un lot sain reste inchangé : trois acceptées, trois enregistrements.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_sain_inchange_avec_un_vrai_smtp(pool: MySqlPool) {
    use common::faux_serveur_smtp::{FauxServeurSmtp, Script};
    let ids = seed_lot_de_trois(&pool).await;
    let serveur = FauxServeurSmtp::demarrer(vec![Script::default()]).await;
    let mailer = smtp_mailer_de_test(serveur.port(), Default::default());
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    let body = lot(&app, &token, &ids).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 3, "{body}");
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(serveur.donnees().len(), 3);
    for id in &ids {
        assert_eq!(reminder_count(&pool, *id).await, 1);
    }
}

// --- Story 67-1a (#401) : frais de rappel ------------------------------------

async fn journal_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn version_of(pool: &MySqlPool, invoice_id: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn unpaid_of(pool: &MySqlPool, company_id: i64, invoice_id: i64) -> rust_decimal::Decimal {
    kesh_db::repositories::invoice_reminders::unpaid_fees(pool, company_id, invoice_id)
        .await
        .unwrap()
}

/// Les frais (`fee_amount`) du dernier rappel enregistré de la facture.
async fn last_fee(pool: &MySqlPool, invoice_id: i64) -> rust_decimal::Decimal {
    sqlx::query_scalar(
        "SELECT fee_amount FROM invoice_reminders WHERE invoice_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Les détails du dernier audit `invoice.reminder_sent` de la facture.
async fn last_reminder_audit(pool: &MySqlPool, invoice_id: i64) -> serde_json::Value {
    sqlx::query_scalar(
        "SELECT details_json FROM audit_log \
         WHERE action = 'invoice.reminder_sent' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn post_manual(
    app: &TestApp,
    token: &str,
    invoice_id: i64,
    body: serde_json::Value,
) -> (u16, serde_json::Value) {
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/manual")))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(serde_json::Value::Null))
}

async fn post_send(
    app: &TestApp,
    token: &str,
    invoice_id: i64,
    body: serde_json::Value,
) -> (u16, serde_json::Value) {
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(serde_json::Value::Null))
}

async fn get_preview(
    app: &TestApp,
    token: &str,
    invoice_id: i64,
    query: &str,
) -> (u16, serde_json::Value) {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/invoices/{invoice_id}/reminder-preview?{query}"
        )))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(serde_json::Value::Null))
}

fn today_sent_at() -> String {
    kesh_api::horloge::horloge_de_test()
        .maintenant()
        .naive_utc()
        .format("%Y-%m-%dT%H:%M:%S")
        .to_string()
}

/// AC 1, 2 (a–g), 15 (b), 16 — aucun chemin d'envoi n'écrit au journal (sans
/// compte de produit désigné, rappel papier daté d'un exercice absent compris) ;
/// le champ `feeAmount` des rappels unitaires (aperçu, envoi, manuel) : absent →
/// frais du niveau, présent → l'instantané, hors bornes → 400 sans rien envoyer
/// ni enregistrer ; le lot garde les frais du niveau ; les audits portent
/// `feeAmount` et `levelFee`. Mutation (m3) : champ ignoré → rouge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s671_reminders_write_nothing_and_snapshot_their_fees(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    sqlx::query(
        "UPDATE dunning_levels SET fee_amount = 10.00 WHERE company_id = ? AND level_number = 1",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    let contact_id: i64 = sqlx::query_scalar("SELECT contact_id FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let batch_invoice = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;
    let ecritures = journal_count(&pool).await;

    // Aperçu : frais saisis, bornes servies par le serveur.
    let (s, p) = get_preview(&app, &token, invoice_id, "level=2&feeAmount=5.00").await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["levelFee"], "20.00", "{p}");
    assert_eq!(p["feeAmount"], "5.00", "{p}");
    assert_eq!(p["fees"], "5.00", "{p}");
    assert!(p["body"].as_str().unwrap().contains("5.00"), "{p}");
    for bad in ["25.00", "5.001", "-1"] {
        let (s, p) = get_preview(
            &app,
            &token,
            invoice_id,
            &format!("level=2&feeAmount={bad}"),
        )
        .await;
        assert_eq!(s, 400, "{bad} : {p}");
        assert_eq!(p["error"]["code"], "REMINDER_FEE_AMOUNT_INVALID", "{bad}");
        assert_eq!(p["error"]["details"]["levelFee"], "20.00");
    }
    let (s, _) = get_preview(&app, &token, invoice_id, "level=2&feeAmount=abc").await;
    assert_eq!(s, 400, "non décimal : refus générique du désérialiseur");

    // Envoi : hors bornes → rien n'est envoyé ni enregistré.
    for bad in [json!("25.00"), json!("-1"), json!("5.001")] {
        let (s, p) = post_send(
            &app,
            &token,
            invoice_id,
            json!({ "levelNumber": 2, "subject": "R", "body": "B", "feeAmount": bad }),
        )
        .await;
        assert_eq!(s, 400, "{bad} : {p}");
        assert_eq!(p["error"]["code"], "REMINDER_FEE_AMOUNT_INVALID");
    }
    assert_eq!(mock.sent_emails().len(), 0);
    assert_eq!(reminder_count(&pool, invoice_id).await, 0);

    // Le niveau 1 d'abord (l'envoi unitaire n'admet pas de saut de niveau), par un
    // rappel papier : frais du niveau, 10.
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 1, "sentAt": "2015-03-01T12:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["feeAmount"], "10.00");

    // (b) 0 < f ≤ frais du niveau, aperçu et envoi d'accord : les frais non
    // encaissés après l'envoi valent 10 (niveau 1) + 5.
    let (s, p) = get_preview(&app, &token, invoice_id, "level=2&feeAmount=5.00").await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["fees"], "15.00", "{p}");
    let (s, r) = post_send(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "subject": "R", "body": "B", "feeAmount": "5.00",
                "expectedFees": "15.00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["feeAmount"], "5.00");
    let audit = last_reminder_audit(&pool, invoice_id).await;
    assert_eq!(audit["feeAmount"], "5.00", "{audit}");
    assert_eq!(audit["levelFee"], "20.00", "{audit}");
    // (c) f = 0.
    let (s, r) = post_send(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "subject": "R", "body": "B", "feeAmount": "0" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(last_fee(&pool, invoice_id).await, dec!(0));
    // (a) absent → frais du niveau ; rappel papier daté hors de tout exercice.
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 3, "sentAt": "2015-03-02T12:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["feeAmount"], "40.00");
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 3, "sentAt": today_sent_at(), "feeAmount": "7.50" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["feeAmount"], "7.50");
    let audit = last_reminder_audit(&pool, invoice_id).await;
    assert_eq!(audit["feeAmount"], "7.50", "{audit}");
    assert_eq!(audit["levelFee"], "40.00", "{audit}");
    let avant = reminder_count(&pool, invoice_id).await;
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 3, "sentAt": today_sent_at(), "feeAmount": "40.01" }),
    )
    .await;
    assert_eq!(s, 400, "{r}");
    assert_eq!(r["error"]["code"], "REMINDER_FEE_AMOUNT_INVALID");
    assert_eq!(reminder_count(&pool, invoice_id).await, avant);

    // (e) Le lot : frais du niveau, aucun champ.
    let resp = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [batch_invoice] }))
        .send()
        .await
        .unwrap();
    let lot: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(lot["accepted"].as_array().unwrap().len(), 1, "{lot}");
    assert_eq!(last_fee(&pool, batch_invoice).await, dec!(10.00));
    let audit = last_reminder_audit(&pool, batch_invoice).await;
    assert_eq!(audit["feeAmount"], "10.00", "{audit}");
    assert_eq!(audit["levelFee"], "10.00", "{audit}");

    // (g) AC 1 : aucun chemin n'a écrit au journal (aucun compte de produit
    // désigné, aucun exercice en 2015).
    assert_eq!(journal_count(&pool).await, ecritures);
}

/// AC 2 (h), 10, 15 (a) — D28 : niveau 2 émis à 20 puis réémis à 10 → `F = 10`,
/// l'aperçu (texte et total) dit 10 et la QR `A + 10`, la version monte ; une
/// réémission unitaire aux frais du niveau rétablit 20 sans monter la version ; le
/// lot après une réémission réduite envoie le niveau suivant et laisse le niveau 2
/// à 10. Mutation (m13) : `UPDATE` de version retiré → rouge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s671_a_reissue_at_lower_fees_replaces_the_level(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (_admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    echues_il_y_a_30_jours(&pool).await;

    // Le niveau 1 (frais 0) d'abord : l'envoi unitaire n'admet pas de saut.
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 1, "sentAt": "2026-01-05T12:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = post_send(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "subject": "R", "body": "B" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(unpaid_of(&pool, company_id, invoice_id).await, dec!(20.00));
    let v1 = version_of(&pool, invoice_id).await;

    // L'aperçu de la réémission à 10 : texte, frais et total disent 10.
    let (s, p) = get_preview(&app, &token, invoice_id, "level=2&feeAmount=10.00").await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["fees"], "10.00", "{p}");
    assert_eq!(p["amountDue"], "108.10", "{p}");
    assert!(
        p["body"].as_str().unwrap().contains("118.10"),
        "total : {p}"
    );
    let (s, r) = post_send(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "subject": "R", "body": "B", "feeAmount": "10.00",
                "expectedAmountDue": "108.10", "expectedFees": "10.00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(unpaid_of(&pool, company_id, invoice_id).await, dec!(10.00));
    assert_eq!(
        version_of(&pool, invoice_id).await,
        v1 + 1,
        "la baisse monte la version"
    );
    // Le détail de la facture expose la même valeur.
    let inv: serde_json::Value = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{invoice_id}")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(inv["unpaidReminderFees"], "10.00", "{inv}");

    // Réémission unitaire aux frais du niveau (manuel, sans le champ) : 20, version
    // inchangée.
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "sentAt": today_sent_at() }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(unpaid_of(&pool, company_id, invoice_id).await, dec!(20.00));
    assert_eq!(
        version_of(&pool, invoice_id).await,
        v1 + 1,
        "une hausse ne monte pas"
    );

    // De nouveau 10, puis le lot : il envoie le niveau 3 et laisse le niveau 2 à 10.
    // Délai du niveau 3 à zéro : le lot suit aussitôt le rappel du niveau 2 (Story 118-8, #2272).
    sqlx::query(
        "UPDATE dunning_levels SET delay_days = 0 WHERE company_id = ? AND level_number = 3",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (s, _) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "sentAt": today_sent_at(), "feeAmount": "10.00" }),
    )
    .await;
    assert_eq!(s, 201);
    let lot: serde_json::Value = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": [invoice_id] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(lot["accepted"][0]["levelNumber"], 3, "{lot}");
    assert_eq!(unpaid_of(&pool, company_id, invoice_id).await, dec!(50.00));
}

/// Pose un rappel par le dépôt, `sent_at` fixé (la route e-mail pose l'instant de
/// l'horloge de l'application).
async fn reminder_at(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    level: i16,
    sent_at: &str,
    cancelled: bool,
) {
    sqlx::query(
        "INSERT INTO invoice_reminders \
         (company_id, invoice_id, level_number, fee_amount, sent_at, channel, subject, body, \
          cancelled_at) \
         VALUES (?, ?, ?, 0, ?, 'email', 'R', 'B', IF(?, UTC_TIMESTAMP(6), NULL))",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(level)
    .bind(sent_at)
    .bind(cancelled)
    .execute(pool)
    .await
    .unwrap();
}

/// AC 17 (D29) — un rappel manuel ne se date pas d'avant le dernier rappel non
/// annulé de son niveau, au jour de Zurich ; dates d'un hiver révolu (janvier
/// 2026, `+01:00`). Mutations : (m14) garde retirée ou sur tous les niveaux →
/// « le 9 » ou « niveau 2 le 9 » rouge ; (m14b) comparaison à l'instant → « même
/// jour, heures inverses » rouge ; (m14c) annulés lus → « le 10 annulé » rouge ;
/// (m14d) jour UTC → « minuit » rouge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s671_a_manual_reminder_is_never_dated_before_the_last_of_its_level(pool: MySqlPool) {
    let mock = MockMailer::new();
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let contact_id: i64 = sqlx::query_scalar("SELECT contact_id FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone(), mock.clone(), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let audits = |inv: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'invoice' AND entity_id = ?",
            )
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };

    // Le niveau 1 enregistré le 10 à 15 h UTC (e-mail, posé par le dépôt).
    reminder_at(
        &pool,
        company_id,
        invoice_id,
        1,
        "2026-01-10 15:00:00",
        false,
    )
    .await;
    let (n0, v0, a0) = (
        reminder_count(&pool, invoice_id).await,
        version_of(&pool, invoice_id).await,
        audits(invoice_id).await,
    );
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 1, "sentAt": "2026-01-09T12:00:00" }),
    )
    .await;
    assert_eq!(s, 422, "{r}");
    assert_eq!(r["error"]["code"], "REMINDER_SENT_BEFORE_LAST");
    assert_eq!(r["error"]["details"]["levelNumber"], 1);
    assert_eq!(r["error"]["details"]["lastSentAt"], "2026-01-10T15:00:00");
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("10.01.2026"),
        "{r}"
    );
    assert_eq!(
        reminder_count(&pool, invoice_id).await,
        n0,
        "rien d'enregistré"
    );
    assert_eq!(version_of(&pool, invoice_id).await, v0);
    assert_eq!(audits(invoice_id).await, a0);
    // Même jour, heures inverses (midi, la forme d'une date passée), puis le 11.
    for jour in ["2026-01-10T12:00:00", "2026-01-11T12:00:00"] {
        let (s, r) = post_manual(
            &app,
            &token,
            invoice_id,
            json!({ "levelNumber": 1, "sentAt": jour }),
        )
        .await;
        assert_eq!(s, 201, "{jour} : {r}");
    }
    // Autre niveau : aucune borne.
    let (s, r) = post_manual(
        &app,
        &token,
        invoice_id,
        json!({ "levelNumber": 2, "sentAt": "2026-01-09T12:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "niveau 2 : {r}");

    // Le rappel du 10 annulé : n'entre pas en compte.
    let annule = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    reminder_at(&pool, company_id, annule, 1, "2026-01-10 15:00:00", true).await;
    let (s, r) = post_manual(
        &app,
        &token,
        annule,
        json!({ "levelNumber": 1, "sentAt": "2026-01-09T12:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "annulé : {r}");

    // Minuit : le dernier stocké le 9 à 23 h 30 UTC est le 10 à Zurich.
    let minuit = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    reminder_at(&pool, company_id, minuit, 1, "2026-01-09 23:30:00", false).await;
    let (s, r) = post_manual(
        &app,
        &token,
        minuit,
        json!({ "levelNumber": 1, "sentAt": "2026-01-09T12:00:00" }),
    )
    .await;
    assert_eq!(s, 422, "minuit : {r}");
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("10.01.2026"),
        "le jour de Zurich : {r}"
    );

    // Un e-mail du niveau 1 après un rappel manuel du jour : la garde n'est pas
    // appelée aux chemins e-mail.
    let courriel = seed_validated_invoice(&pool, company_id, contact_id, admin_id).await;
    let (s, _) = post_manual(
        &app,
        &token,
        courriel,
        json!({ "levelNumber": 1, "sentAt": today_sent_at() }),
    )
    .await;
    assert_eq!(s, 201);
    let (s, r) = post_send(
        &app,
        &token,
        courriel,
        json!({ "levelNumber": 1, "subject": "R", "body": "B" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");

    // Le message, dans les quatre locales.
    let bundle = kesh_i18n::I18nBundle::load(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales"),
    )
    .unwrap();
    for locale in [
        kesh_i18n::Locale::FrCh,
        kesh_i18n::Locale::DeCh,
        kesh_i18n::Locale::ItCh,
        kesh_i18n::Locale::EnCh,
    ] {
        let mut args = kesh_i18n::FluentArgs::new();
        args.set("level", 1);
        args.set("date", "10.01.2026");
        let m = bundle.format(&locale, "error-reminder-sent-before-last", Some(&args));
        assert!(m.contains("10.01.2026"), "{locale:?} : {m}");
        let mut args = kesh_i18n::FluentArgs::new();
        args.set("max", "20.00");
        let m = bundle.format(&locale, "error-reminder-fee-amount-invalid", Some(&args));
        assert!(m.contains("20.00"), "{locale:?} : {m}");
    }
}

// ─── Story 118-8 (#2272) — un lot respecte le délai du niveau ─────────────────
//
// Une seule horloge par test : celle de l'état, arrêtée sur l'instant du cas ; les rappels
// antérieurs sont datés par `reminder_at` ou par la route manuelle. Décor : échéance au
// 14.05.2026, grâce de 5 jours, délais des niveaux 10, 7 et 3 (différents exprès).

/// Le décor de la story : niveaux semés, délais 10, 7 et 3, et `n` factures validées,
/// échues le 14.05.2026. Rend `(company_id, factures)`.
async fn decor_118_8(pool: &MySqlPool, n: usize) -> (i64, Vec<i64>) {
    let (admin_id, company_id) = seed_base(pool).await;
    let contact_id = seed_contact(
        pool,
        company_id,
        admin_id,
        Some("pia@example.ch"),
        None,
        Salutation::Madame,
        Some("Rutschmann"),
    )
    .await;
    seed_primary_bank(pool, company_id).await;
    seed_dunning(pool, company_id).await;
    sqlx::query(
        "UPDATE dunning_levels SET delay_days = CASE level_number WHEN 1 THEN 10 WHEN 2 THEN 7 \
         ELSE 3 END WHERE company_id = ?",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    let mut ids = Vec::new();
    for _ in 0..n {
        ids.push(seed_validated_invoice(pool, company_id, contact_id, admin_id).await);
    }
    (company_id, ids)
}

/// L'application, son horloge arrêtée sur `instant`, et un jeton d'administrateur.
async fn app_le(
    pool: &MySqlPool,
    mock: &MockMailer,
    quota: u32,
    instant: &str,
) -> (TestApp, String) {
    let instant: DateTime<Utc> = instant.parse().unwrap();
    let app = spawn_app_a(
        pool.clone(),
        Arc::new(mock.clone()),
        true,
        quota,
        Some(instant),
    )
    .await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    (app, token)
}

/// Le refus `REMINDER_NOT_DUE_YET` attendu pour une facture.
fn trop_tot(invoice_id: i64, next_level: i16, due_on: &str) -> serde_json::Value {
    json!({
        "invoiceId": invoice_id,
        "errorCode": "REMINDER_NOT_DUE_YET",
        "details": { "nextLevel": next_level, "dueOn": due_on },
    })
}

/// Un lot d'une seule facture à `instant` : refusé pour délai, sans e-mail ni rappel.
async fn assert_refuse_le(pool: &MySqlPool, id: i64, instant: &str, niveau: i16, due_on: &str) {
    let mock = MockMailer::new();
    let avant = reminder_count(pool, id).await;
    let (app, token) = app_le(pool, &mock, 20, instant).await;
    let body = lot(&app, &token, &[id]).await;
    assert_eq!(body["accepted"], json!([]), "{instant} : {body}");
    assert_eq!(
        body["failed"],
        json!([trop_tot(id, niveau, due_on)]),
        "{instant}"
    );
    assert_eq!(mock.sent_emails().len(), 0, "{instant} : aucun e-mail");
    assert_eq!(
        reminder_count(pool, id).await,
        avant,
        "{instant} : aucun rappel"
    );
}

/// Un lot d'une seule facture à `instant` : accepté au niveau `niveau`.
async fn assert_accepte_le(pool: &MySqlPool, id: i64, instant: &str, niveau: i16) {
    let mock = MockMailer::new();
    let (app, token) = app_le(pool, &mock, 20, instant).await;
    let body = lot(&app, &token, &[id]).await;
    assert_eq!(body["failed"], json!([]), "{instant} : {body}");
    assert_eq!(
        body["accepted"][0]["levelNumber"], niveau,
        "{instant} : {body}"
    );
    assert_eq!(mock.sent_emails().len(), 1, "{instant}");
}

/// AC1 — deux lots de suite : le second est refusé, avec le niveau et la date, et sans
/// jeton de quota (quota de 2 : la seconde facture part encore). Mutations M1, M9.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_deux_lots_de_suite_le_second_est_refuse(pool: MySqlPool) {
    let (_company_id, ids) = decor_118_8(&pool, 2).await;
    let mock = MockMailer::new();
    let (app, token) = app_le(&pool, &mock, 2, "2026-06-09T10:00:00Z").await;

    let premier = lot(&app, &token, &[ids[0]]).await;
    assert_eq!(premier["accepted"][0]["levelNumber"], 1, "{premier}");
    let second = lot(&app, &token, &[ids[0]]).await;
    assert_eq!(second["accepted"], json!([]), "{second}");
    assert_eq!(second["failed"], json!([trop_tot(ids[0], 2, "2026-06-16")]));
    assert_eq!(mock.sent_emails().len(), 1, "un seul e-mail");
    assert_eq!(reminder_count(&pool, ids[0]).await, 1);

    let autre = lot(&app, &token, &[ids[1]]).await;
    assert_eq!(autre["accepted"].as_array().unwrap().len(), 1, "{autre}");
}

/// AC2, AC3 — premier rappel : facture non échue, puis la veille de la date et le jour même, au
/// jour de Zurich (l'instant du jour même est encore la veille en UTC). Mutations M2, M3, M4.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_premier_rappel_avant_l_heure_puis_le_jour_meme(pool: MySqlPool) {
    let (_company_id, ids) = decor_118_8(&pool, 1).await;
    assert_refuse_le(&pool, ids[0], "2026-05-13T10:00:00Z", 1, "2026-05-29").await;
    assert_refuse_le(&pool, ids[0], "2026-05-28T21:30:00Z", 1, "2026-05-29").await;
    assert_accepte_le(&pool, ids[0], "2026-05-28T22:30:00Z", 1).await;
}

/// AC3 — niveau 2 : dernier rappel le 1er juin à 22 h 30 UTC, donc le 2 à Zurich ; le délai est
/// celui du niveau suivant (7), non celui du courant (10). Mutations M4, M5, M6.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_niveau_2_la_veille_puis_le_jour_meme(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 1).await;
    reminder_at(&pool, company_id, ids[0], 1, "2026-06-01 22:30:00", false).await;
    assert_refuse_le(&pool, ids[0], "2026-06-08T10:00:00Z", 2, "2026-06-09").await;
    assert_accepte_le(&pool, ids[0], "2026-06-09T10:00:00Z", 2).await;
}

/// Les factures que la liste donne dues (niveau suivant connu).
async fn factures_dues(app: &TestApp, token: &str) -> std::collections::BTreeSet<i64> {
    let resp = app
        .client
        .get(app.url("/api/v1/dunning/reminders"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    body["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["invoices"].as_array().unwrap())
        .filter(|i| !i["nextLevel"].is_null())
        .map(|i| i["invoiceId"].as_i64().unwrap())
        .collect()
}

/// AC4 — au même instant, le lot accepte exactement les factures que la liste donne dues.
/// Mutations M3, M6.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_le_lot_juge_comme_la_liste(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 4).await;
    let [a, b, c, d] = ids[..] else {
        unreachable!()
    };
    reminder_at(&pool, company_id, b, 1, "2026-06-01 22:30:00", false).await;
    reminder_at(&pool, company_id, c, 1, "2026-06-03 10:00:00", false).await;
    sqlx::query("UPDATE invoices SET due_date = '2026-05-26' WHERE id = ?")
        .bind(d)
        .execute(&pool)
        .await
        .unwrap();
    let mock = MockMailer::new();
    let (app, token) = app_le(&pool, &mock, 20, "2026-06-09T10:00:00Z").await;

    let dues = factures_dues(&app, &token).await;
    let body = lot(&app, &token, &ids).await;
    let acceptees: std::collections::BTreeSet<i64> = body["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["invoiceId"].as_i64().unwrap())
        .collect();
    assert_eq!(acceptees, dues, "{body}");
    assert_eq!(acceptees, [a, b].into(), "{body}");
    assert_eq!(
        body["failed"],
        json!([trop_tot(c, 2, "2026-06-10"), trop_tot(d, 1, "2026-06-10")])
    );
}

/// AC5 — un rappel manuel compte comme dernier rappel ; un rappel annulé, non. Mutations M7, M8.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_rappel_manuel_compte_rappel_annule_ignore(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 2).await;
    let mock = MockMailer::new();
    let (app, token) = app_le(&pool, &mock, 20, "2026-06-02T10:00:00Z").await;
    let (s, r) = post_manual(
        &app,
        &token,
        ids[0],
        json!({ "levelNumber": 1, "sentAt": "2026-06-01T12:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_refuse_le(&pool, ids[0], "2026-06-02T10:00:00Z", 2, "2026-06-08").await;

    reminder_at(&pool, company_id, ids[1], 1, "2026-05-30 10:00:00", false).await;
    reminder_at(&pool, company_id, ids[1], 2, "2026-06-05 10:00:00", true).await;
    assert_accepte_le(&pool, ids[1], "2026-06-06T10:00:00Z", 2).await;
}

/// AC6 — délai de zéro jour : le niveau suivant part le jour même. Mutation M4.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_delai_zero_le_jour_meme(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 1).await;
    sqlx::query(
        "UPDATE dunning_levels SET delay_days = 0 WHERE company_id = ? AND level_number = 2",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();
    reminder_at(&pool, company_id, ids[0], 1, "2026-06-02 08:00:00", false).await;
    assert_accepte_le(&pool, ids[0], "2026-06-02T10:00:00Z", 2).await;
}

/// AC1, AC7 — lot mixte : la facture due part, l'autre est refusée, et n'a pris aucun jeton du
/// quota (quota de 2 : une troisième facture part encore). Mutation M9.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_lot_mixte_quota_intact(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 3).await;
    reminder_at(&pool, company_id, ids[1], 1, "2026-06-03 10:00:00", false).await;
    let mock = MockMailer::new();
    let (app, token) = app_le(&pool, &mock, 2, "2026-06-09T10:00:00Z").await;

    let body = lot(&app, &token, &ids[..2]).await;
    assert_eq!(body["accepted"][0]["invoiceId"], ids[0], "{body}");
    assert_eq!(body["failed"], json!([trop_tot(ids[1], 2, "2026-06-10")]));
    let suivant = lot(&app, &token, &ids[2..]).await;
    assert_eq!(
        suivant["accepted"].as_array().unwrap().len(),
        1,
        "{suivant}"
    );
    assert_eq!(mock.sent_emails().len(), 2);
}

/// AC8 — payée, suspendue, dernier niveau atteint : ces refus l'emportent sur le délai.
/// Mutation M10.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_payee_suspendue_dernier_niveau_l_emportent(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 3).await;
    for (id, colonne) in [(ids[0], "paid_at"), (ids[1], "dunning_paused_at")] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE invoices SET {colonne} = '2026-05-12 10:00:00' WHERE id = ?"
        )))
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    }
    reminder_at(&pool, company_id, ids[2], 3, "2026-05-12 10:00:00", false).await;
    let mock = MockMailer::new();
    let (app, token) = app_le(&pool, &mock, 20, "2026-05-13T10:00:00Z").await;
    let codes: Vec<String> = echecs(&lot(&app, &token, &ids).await)
        .into_iter()
        .map(|(_, code, _)| code)
        .collect();
    assert_eq!(
        codes,
        ["INVOICE_ALREADY_PAID", "DUNNING_PAUSED", "NO_NEXT_LEVEL"]
    );
}

/// AC9 — l'envoi d'un seul rappel et le rappel manuel n'imposent pas le délai. Mutation M11.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_l_envoi_seul_et_le_manuel_passent_avant_l_heure(pool: MySqlPool) {
    let (_company_id, ids) = decor_118_8(&pool, 2).await;
    let mock = MockMailer::new();
    let (app, token) = app_le(&pool, &mock, 20, "2026-05-13T10:00:00Z").await;
    let (s, r) = post_send(
        &app,
        &token,
        ids[0],
        json!({ "levelNumber": 1, "subject": "R", "body": "B" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = post_manual(
        &app,
        &token,
        ids[1],
        json!({ "levelNumber": 1, "sentAt": "2026-05-13T08:00:00" }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
}

/// AC2 (D5) — sans ligne de réglages, la grâce vaut 5 jours, comme pour la liste, et le lot n'écrit
/// pas la ligne. Mutation M13.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_reglages_absents_grace_de_cinq_jours_rien_n_est_ecrit(pool: MySqlPool) {
    let (company_id, ids) = decor_118_8(&pool, 1).await;
    sqlx::query("DELETE FROM company_dunning_settings WHERE company_id = ?")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_refuse_le(&pool, ids[0], "2026-05-28T21:30:00Z", 1, "2026-05-29").await;
    let lignes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM company_dunning_settings WHERE company_id = ?")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lignes, 0, "la ligne n'est pas recréée");
}

/// D3 — une facture sans échéance n'a pas de date : `dueOn` est `null`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1188_facture_sans_echeance_due_on_null(pool: MySqlPool) {
    let (_company_id, ids) = decor_118_8(&pool, 1).await;
    sqlx::query("UPDATE invoices SET due_date = NULL WHERE id = ?")
        .bind(ids[0])
        .execute(&pool)
        .await
        .unwrap();
    let (app, token) = app_le(&pool, &MockMailer::new(), 20, "2026-06-09T10:00:00Z").await;
    let body = lot(&app, &token, &ids).await;
    assert_eq!(
        body["failed"][0]["errorCode"], "REMINDER_NOT_DUE_YET",
        "{body}"
    );
    assert_eq!(
        body["failed"][0]["details"],
        json!({ "nextLevel": 1, "dueOn": null })
    );
}

// ─── Story 120-2 (#2273) — un envoi reçu va à son terme, même si le client est parti ───

/// Un faux serveur SMTP qui reçoit le message, puis tarde 1,5 s avant de répondre `fin`, et
/// un vrai mailer branché dessus. Pendant ce délai, l'e-mail est remis et Kesh l'ignore
/// encore : c'est la fenêtre où un client qui partait laissait un envoi sans trace.
async fn serveur_lent(fin: &str) -> (common::faux_serveur_smtp::FauxServeurSmtp, Arc<dyn Mailer>) {
    use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script};
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        data_fin: Reponse::Apres(Duration::from_millis(1500), Box::new(Reponse::ligne(fin))),
        ..Script::default()
    }])
    .await;
    let mailer = smtp_mailer_de_test(serveur.port(), kesh_api::mail::Echeances::default());
    (serveur, mailer)
}

/// Lance `requete`, attend que `serveur` ait reçu `messages` messages, puis coupe la
/// connexion comme un navigateur qu'on ferme : la réponse SMTP du dernier n'est pas partie.
async fn couper_apres_remise(
    requete: reqwest::RequestBuilder,
    serveur: &common::faux_serveur_smtp::FauxServeurSmtp,
    messages: usize,
) {
    let tache = tokio::spawn(requete.send());
    for _ in 0..1500 {
        if serveur.donnees().len() >= messages {
            break;
        }
        assert!(!tache.is_finished(), "réponse reçue avant la coupure");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(serveur.donnees().len(), messages, "message(s) remis");
    tache.abort();
    assert!(
        tache.await.is_err_and(|e| e.is_cancelled()),
        "la requête est coupée avant sa réponse"
    );
}

/// Une ligne d'audit : son auteur, sa clé d'API éventuelle et ses détails.
#[derive(Debug, sqlx::FromRow)]
struct LigneAudit {
    user_id: i64,
    actor_api_key_id: Option<i64>,
    details_json: Option<serde_json::Value>,
}

/// **Toutes** les lignes d'audit `action` d'une facture : la longueur prouve « exactement une ».
async fn audits_de(pool: &MySqlPool, action: &str, invoice_id: i64) -> Vec<LigneAudit> {
    sqlx::query_as(
        "SELECT user_id, actor_api_key_id, details_json FROM audit_log \
         WHERE action = ? AND entity_type = 'invoice' AND entity_id = ? ORDER BY id",
    )
    .bind(action)
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Comme [`audits_de`], en laissant 10 s à l'enregistrement pour paraître. L'audit est écrit
/// dans la transaction du marquage : quand il est là, le marquage l'est aussi.
async fn attendre_audits(pool: &MySqlPool, action: &str, invoice_id: i64) -> Vec<LigneAudit> {
    for _ in 0..100 {
        let lignes = audits_de(pool, action, invoice_id).await;
        if !lignes.is_empty() {
            return lignes;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Vec::new()
}

fn requete_envoi(app: &TestApp, jeton: &str, invoice_id: i64) -> reqwest::RequestBuilder {
    app.client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/send-email")))
        .bearer_auth(jeton)
        .json(&json!({ "subject": "Facture", "body": "Voici la facture." }))
}

/// AC-1 — la facture porte sa date d'envoi, son destinataire et une ligne d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1202_facture_client_parti_l_envoi_est_enregistre(pool: MySqlPool) {
    let (admin_id, _, invoice_id) = seed_sendable(&pool).await;
    let (serveur, mailer) = serveur_lent("250 2.0.0 Queued").await;
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    couper_apres_remise(requete_envoi(&app, &token, invoice_id), &serveur, 1).await;
    assert_eq!(
        fetch_emailed(&pool, invoice_id).await,
        (None, None),
        "sonde : la réponse SMTP tardait encore à la coupure"
    );

    let audits = attendre_audits(&pool, "invoice.emailed", invoice_id).await;
    assert_eq!(audits.len(), 1, "une ligne d'audit : {audits:?}");
    assert_eq!(audits[0].user_id, admin_id);
    assert_eq!(audits[0].actor_api_key_id, None);
    let (quand, a_qui) = fetch_emailed(&pool, invoice_id).await;
    assert!(quand.is_some(), "date d'envoi");
    assert_eq!(a_qui.as_deref(), Some("pia@example.ch"));
    assert_eq!(serveur.donnees().len(), 1, "un seul message");
}

/// AC-8 — l'auteur d'un appel par clé d'API, coupé, reste la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1202_facture_par_cle_client_parti_l_audit_nomme_la_cle(pool: MySqlPool) {
    let (admin_id, _, invoice_id) = seed_sendable(&pool).await;
    let (serveur, mailer) = serveur_lent("250 2.0.0 Queued").await;
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let (cle, secret) = common::audit_traces::create_key_via_http(
        &app.client,
        &app.base_url,
        &token,
        "envoi",
        "read-write",
    )
    .await;

    couper_apres_remise(requete_envoi(&app, &secret, invoice_id), &serveur, 1).await;

    let audits = attendre_audits(&pool, "invoice.emailed", invoice_id).await;
    assert_eq!(audits.len(), 1, "une ligne d'audit : {audits:?}");
    assert_eq!(audits[0].user_id, admin_id);
    assert_eq!(audits[0].actor_api_key_id, Some(cle));
}

/// AC-2 — un rappel seul : le rappel et une ligne d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1202_rappel_client_parti_le_rappel_est_enregistre(pool: MySqlPool) {
    let (admin_id, company_id, invoice_id) = seed_sendable(&pool).await;
    seed_dunning(&pool, company_id).await;
    let (serveur, mailer) = serveur_lent("250 2.0.0 Queued").await;
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let requete = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{invoice_id}/reminders/send")))
        .bearer_auth(&token)
        .json(&json!({ "levelNumber": 1, "subject": "Rappel", "body": "Corps." }));
    couper_apres_remise(requete, &serveur, 1).await;
    assert_eq!(
        reminder_count(&pool, invoice_id).await,
        0,
        "sonde : la réponse SMTP tardait encore à la coupure"
    );

    let audits = attendre_audits(&pool, "invoice.reminder_sent", invoice_id).await;
    assert_eq!(audits.len(), 1, "une ligne d'audit : {audits:?}");
    assert_eq!(audits[0].user_id, admin_id);
    let details = audits[0].details_json.as_ref().unwrap();
    assert!(details["recordFailed"].is_null(), "{details}");
    assert_eq!(reminder_count(&pool, invoice_id).await, 1);
    assert_eq!(serveur.donnees().len(), 1, "un seul message");
}

/// AC-3 — un lot de trois coupé pendant l'envoi de la deuxième : la première et la deuxième
/// sont enregistrées, la troisième ne part pas. Le lot relancé n'envoie que la troisième.
///
/// Quota de 5 : deux jetons pris par le premier lot, il en reste trois, juste assez pour le
/// second. Si la troisième facture avait consommé le sien, il rendrait `429`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1202_lot_client_parti_la_facture_en_vol_est_enregistree_les_suivantes_non(
    pool: MySqlPool,
) {
    let ids = seed_lot_de_trois(&pool).await;
    echues_il_y_a_30_jours(&pool).await;
    let (serveur, mailer) = serveur_lent("250 2.0.0 Queued").await;
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 5).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let requete = app
        .client
        .post(app.url("/api/v1/dunning/reminders/send-batch"))
        .bearer_auth(&token)
        .json(&json!({ "invoiceIds": ids }));
    couper_apres_remise(requete, &serveur, 2).await;
    assert_eq!(
        reminder_count(&pool, ids[1]).await,
        0,
        "sonde : la réponse SMTP tardait encore à la coupure"
    );

    let audits = attendre_audits(&pool, "invoice.reminder_sent", ids[1]).await;
    assert_eq!(audits.len(), 1, "la facture en vol : {audits:?}");
    // Le temps qu'aurait eu la troisième de partir.
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(serveur.donnees().len(), 2, "la troisième n'est pas partie");
    for (id, attendu) in [(ids[0], 1), (ids[1], 1), (ids[2], 0)] {
        assert_eq!(reminder_count(&pool, id).await, attendu, "rappels de {id}");
        let audits = audits_de(&pool, "invoice.reminder_sent", id).await;
        assert_eq!(audits.len() as i64, attendu, "audits de {id} : {audits:?}");
    }

    let second = lot(&app, &token, &ids).await;
    let acceptees = second["accepted"].as_array().unwrap();
    assert_eq!(acceptees.len(), 1, "{second}");
    assert_eq!(acceptees[0]["invoiceId"], ids[2], "{second}");
    assert_eq!(
        echecs(&second),
        [
            (ids[0], "REMINDER_NOT_DUE_YET".to_string(), false),
            (ids[1], "REMINDER_NOT_DUE_YET".to_string(), false),
        ]
    );
    assert_eq!(serveur.donnees().len(), 3, "un message par facture");
    for id in &ids {
        assert_eq!(reminder_count(&pool, *id).await, 1, "un rappel par facture");
    }
}

/// AC-5 — le serveur d'envoi refuse après le départ du client : rien n'est marqué, et le
/// journal nomme le geste et l'erreur, que plus aucune réponse HTTP ne porte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1202_client_parti_l_echec_smtp_est_au_journal(pool: MySqlPool) {
    let capture = common::capture_trace::CaptureTrace::installer();
    let (_, _, invoice_id) = seed_sendable(&pool).await;
    let (serveur, mailer) = serveur_lent("550 5.7.1 Refus").await;
    let app = spawn_app_avec_mailer(pool.clone(), mailer, true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    couper_apres_remise(requete_envoi(&app, &token, invoice_id), &serveur, 1).await;

    let attendus = [
        "ERROR",
        "geste=envoi d'une facture par e-mail",
        "Échec envoi email SMTP",
    ];
    for _ in 0..100 {
        if capture
            .evenements()
            .iter()
            .any(|e| attendus.iter().all(|f| e.contains(f)))
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    capture.exiger_ensemble(&attendus);
    assert_eq!(fetch_emailed(&pool, invoice_id).await, (None, None));
    assert_eq!(count_audit_emailed(&pool, invoice_id).await, 0);
}

/// Un mailer dont l'envoi panique.
struct MailerQuiPanique;

impl Mailer for MailerQuiPanique {
    fn send_password_reset<'a>(
        &'a self,
        _to: &'a str,
        _reset_url: &'a str,
        _locale: kesh_i18n::Locale,
    ) -> kesh_api::mail::MailFuture<'a> {
        Box::pin(async { Ok(()) })
    }

    fn send_email<'a>(
        &'a self,
        _email: &'a kesh_api::mail::OutgoingEmail,
    ) -> kesh_api::mail::MailFuture<'a> {
        Box::pin(async { panic!("panique d'essai") })
    }

    fn send_test_email<'a>(
        &'a self,
        _email: &'a kesh_api::mail::OutgoingEmail,
    ) -> kesh_api::mail::SmtpTestFuture<'a> {
        Box::pin(async { Ok(Ok(())) })
    }
}

/// AC-6 (D5) — une panique pendant l'envoi ferme la connexion **sans réponse** : l'écran y
/// voit une issue inconnue. Un `500` y passerait pour un refus certain. Le serveur continue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1202_panique_la_connexion_se_ferme_sans_reponse_et_le_serveur_continue(pool: MySqlPool) {
    let capture = common::capture_trace::CaptureTrace::installer();
    let ids = seed_lot_de_trois(&pool).await;
    echues_il_y_a_30_jours(&pool).await;
    let app = spawn_app_avec_mailer(pool.clone(), Arc::new(MailerQuiPanique), true, 20).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let gestes = [
        (
            requete_envoi(&app, &token, ids[0]),
            "geste=envoi d'une facture par e-mail",
        ),
        (
            app.client
                .post(app.url(&format!("/api/v1/invoices/{}/reminders/send", ids[0])))
                .bearer_auth(&token)
                .json(&json!({ "levelNumber": 1, "subject": "R", "body": "B" })),
            "geste=envoi d'un rappel par e-mail",
        ),
        (
            app.client
                .post(app.url("/api/v1/dunning/reminders/send-batch"))
                .bearer_auth(&token)
                .json(&json!({ "invoiceIds": ids })),
            "geste=envoi d'un rappel d'un lot",
        ),
    ];
    for (requete, geste) in gestes {
        let issue = requete.send().await;
        assert!(issue.is_err(), "{geste} : aucune réponse, {issue:?}");
        capture.exiger_ensemble(&["ERROR", geste, "panique d'essai"]);
    }
    for id in &ids {
        assert_eq!(reminder_count(&pool, *id).await, 0);
    }
    login(&app, "admin", TEST_ADMIN_PASSWORD).await;
}

// Le helper lui-même (`kesh_api::tache_detachee::mener_a_terme`).

/// Un geste qui attend `feu`, puis marque `fini` et rend `issue`.
async fn geste_d_essai(
    feu: tokio::sync::oneshot::Receiver<()>,
    fini: Arc<AtomicBool>,
    issue: Result<u8, String>,
) -> Result<u8, String> {
    let _ = feu.await;
    fini.store(true, std::sync::atomic::Ordering::SeqCst);
    issue
}

/// Laisse tourner les tâches prêtes du fil du test.
async fn laisser_tourner() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn mener_a_terme_rend_l_issue_a_l_appelant_present() {
    use kesh_api::tache_detachee::mener_a_terme;
    let capture = common::capture_trace::CaptureTrace::installer();
    assert_eq!(
        mener_a_terme("essai", async { Ok::<_, String>(7) }).await,
        Ok(7)
    );
    assert_eq!(
        mener_a_terme("essai", async { Err::<u8, _>("raté".to_string()) }).await,
        Err("raté".to_string())
    );
    // L'appelant a reçu l'erreur : c'est à lui de la journaliser.
    laisser_tourner().await;
    capture.exiger_absent("geste=essai");
}

#[tokio::test]
async fn mener_a_terme_va_au_bout_sans_appelant_et_journalise_l_erreur() {
    use kesh_api::tache_detachee::mener_a_terme;
    let capture = common::capture_trace::CaptureTrace::installer();
    for issue in [Ok(1), Err("raté".to_string())] {
        let (allumer, feu) = tokio::sync::oneshot::channel();
        let fini = Arc::new(AtomicBool::new(false));
        let reussi = issue.is_ok();
        let appel = tokio::spawn(mener_a_terme(
            "essai",
            geste_d_essai(feu, fini.clone(), issue),
        ));
        laisser_tourner().await;
        appel.abort();
        assert!(appel.await.unwrap_err().is_cancelled());
        assert!(!fini.load(std::sync::atomic::Ordering::SeqCst));
        allumer.send(()).expect("le geste attend encore");
        laisser_tourner().await;
        assert!(fini.load(std::sync::atomic::Ordering::SeqCst), "au bout");
        if reussi {
            capture.exiger_absent("geste=essai");
        } else {
            capture.exiger_ensemble(&["ERROR", "geste=essai", "raté"]);
        }
    }
}

#[tokio::test]
async fn mener_a_terme_relance_la_panique_chez_l_appelant_et_la_journalise() {
    use kesh_api::tache_detachee::mener_a_terme;
    let capture = common::capture_trace::CaptureTrace::installer();
    let appel = tokio::spawn(mener_a_terme("essai", async {
        if true {
            panic!("panique d'essai");
        }
        Ok::<u8, String>(0)
    }));
    let panique = appel.await.unwrap_err().into_panic();
    assert_eq!(panique.downcast_ref::<&str>(), Some(&"panique d'essai"));
    capture.exiger_ensemble(&["ERROR", "geste=essai", "panique d'essai"]);
}

#[tokio::test]
async fn mener_a_terme_journalise_la_panique_sans_appelant() {
    use kesh_api::tache_detachee::mener_a_terme;
    let capture = common::capture_trace::CaptureTrace::installer();
    let (allumer, feu) = tokio::sync::oneshot::channel::<()>();
    let appel = tokio::spawn(mener_a_terme("essai", async move {
        if feu.await.is_ok() {
            panic!("panique d'essai");
        }
        Ok::<u8, String>(0)
    }));
    laisser_tourner().await;
    appel.abort();
    assert!(appel.await.unwrap_err().is_cancelled());
    allumer.send(()).expect("le geste attend encore");
    laisser_tourner().await;
    capture.exiger_ensemble(&["ERROR", "geste=essai", "panique d'essai"]);
}
