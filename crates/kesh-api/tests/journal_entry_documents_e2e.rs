//! Story 55-3a (#1607) — `GET /api/v1/journal-entries/{id}/documents` : la liste
//! des justificatifs d'une écriture, par la route, avec l'état du PDF d'une
//! facture (`pdfStatus`), ses droits (tout rôle, clés d'API en lecture) et son
//! `404` hors société.
//!
//! La matrice des rattachements (six branches, négatifs posés en SQL direct,
//! sociétés) est éprouvée sur la fonction que le service appelle,
//! `kesh_report::documents::documents_of_entry`, dans
//! `crates/kesh-report/tests/documents.rs` ; ici, des données écrites par
//! l'application (validation, gel par `GET /pdf`, avoir ; Story tva4b-2 : dépôt,
//! pièce et comptabilisation d'un décompte de TVA, montage `common::decompte_tva`).
//!
//! Harnais recopié de `invoice_frozen_pdf_e2e.rs` (un `KESH_DOCUMENTS_DIR` par
//! test : le gel écrit un fichier).

mod common;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use chrono::{NaiveDate, TimeDelta};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::mail::MockMailer;
use kesh_api::middleware::rate_limit::RateLimiter;
use kesh_api::{AppState, build_router};
use kesh_db::entities::Language;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::credit_note::NewCreditNote;
use kesh_db::entities::invoice::{NewInvoice, NewInvoiceLine};
use kesh_db::entities::journal_entry::{Journal, NewJournalEntry, NewJournalEntryLine};
use kesh_db::entities::user::{NewUser, Role};
use kesh_db::repositories::{
    bank_accounts, contacts, credit_notes, invoices, journal_entries, users,
};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";
const ROLE_PASSWORD: &str = "role-test-password";

// ============================================================
// Harness
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    #[allow(dead_code)]
    documents: PathBuf,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn unique_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kesh-{prefix}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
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

/// `documents` : le `KESH_DOCUMENTS_DIR` de ce test — un chemin de FICHIER
/// le rend non inscriptible.
async fn spawn_app(pool: MySqlPool, mailer: MockMailer, documents: PathBuf) -> TestApp {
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
    config.documents_dir = documents.to_string_lossy().to_string();
    let rate_limiter = RateLimiter::new(&config);
    let i18n = load_i18n();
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
            100,
            Duration::from_secs(15 * 60),
            Duration::from_secs(15 * 60),
        )),
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        i18n,
        users_exist: Arc::new(AtomicBool::new(true)),
        mailer: Arc::new(mailer),
        smtp_ready: true,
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

    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
        documents,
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

struct Seeded {
    company_id: i64,
    admin_id: i64,
    contact_id: i64,
}

/// Société comptable + banque principale + contact PDF-ready, dans la langue
/// donnée (`None` : celle de l'installation, FR).
async fn seed(pool: &MySqlPool, language: Option<Language>) -> Seeded {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id: seeded.company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let contact = contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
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
            language,
            salutation: Salutation::Neutre,
        },
    )
    .await
    .unwrap();
    Seeded {
        company_id: seeded.company_id,
        admin_id: seeded.admin_user_id,
        contact_id: contact.id,
    }
}

async fn seed_invoice(pool: &MySqlPool, s: &Seeded, n_lines: usize) -> i64 {
    let lines = (0..n_lines)
        .map(|i| NewInvoiceLine {
            vat_code_id: None,
            price_type: Default::default(),
            revenue_account_id: None,
            line_type: kesh_db::entities::LineType::Priced,
            description: format!("Ligne {}", i + 1),
            quantity: dec!(1),
            unit_price: dec!(100.00),
            vat_rate: dec!(8.10),
        })
        .collect();
    let (invoice, _) = invoices::create(
        pool,
        Acteur::utilisateur(s.admin_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: s.company_id,
            contact_id: s.contact_id,
            date: NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(),
            due_date: Some(NaiveDate::from_ymd_opt(2026, 5, 14).unwrap()),
            payment_terms: Some("30 jours net".into()),
            lines,
            project_id: None,
        },
    )
    .await
    .unwrap();
    invoices::validate_invoice(
        pool,
        s.company_id,
        invoice.id,
        Acteur::utilisateur(s.admin_id),
    )
    .await
    .expect("validation");
    invoice.id
}

async fn seed_user(pool: &MySqlPool, username: &str, role: Role, company_id: i64) -> i64 {
    users::create(
        pool,
        NewUser {
            username: username.to_string(),
            password_hash: hash_password(ROLE_PASSWORD).unwrap(),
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

/// L'écriture de vente d'une facture validée.
async fn ecriture_de_la_facture(pool: &MySqlPool, invoice_id: i64) -> i64 {
    sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn version_de_la_facture(pool: &MySqlPool, facture: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(facture)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn documents(app: &TestApp, token: Option<&str>, entry_id: i64) -> reqwest::Response {
    let mut req = app
        .client
        .get(app.url(&format!("/api/v1/journal-entries/{entry_id}/documents")));
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    req.send().await.unwrap()
}

async fn documents_json(app: &TestApp, token: &str, entry_id: i64) -> Value {
    let resp = documents(app, Some(token), entry_id).await;
    assert_eq!(resp.status(), 200, "liste de l'écriture {entry_id}");
    resp.json().await.unwrap()
}

/// Story 115-3a (AC2) — une facture émise hors de Kesh, sans son original :
/// `missing`, et sa lecture refuse sans rien figer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_externe_sans_original_est_missing(pool: MySqlPool) {
    let s = seed(&pool, None).await;
    let facture = seed_invoice(&pool, &s, 1).await;
    sqlx::query("UPDATE invoices SET pdf_origin = 'external' WHERE id = ?")
        .bind(facture)
        .execute(&pool)
        .await
        .unwrap();
    let ecriture = ecriture_de_la_facture(&pool, facture).await;
    let app = spawn_app(pool.clone(), MockMailer::new(), unique_dir("documents")).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    let liste = documents_json(&app, &token, ecriture).await;
    assert_eq!(liste[0]["pdfStatus"], "missing", "{liste}");
    for query in ["", "?freeze=false"] {
        let resp = app
            .client
            .get(app.url(&format!("/api/v1/invoices/{facture}/pdf{query}")))
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 409);
        let corps: Value = resp.json().await.unwrap();
        assert_eq!(corps["error"]["code"], "INVOICE_ORIGINAL_PDF_MISSING");
    }
    let liste = documents_json(&app, &token, ecriture).await;
    assert_eq!(liste[0]["pdfStatus"], "missing", "rien n'est figé");
}

/// AC-3, AC-10 — une facture validée non figée : `notFrozen` ; après un
/// `GET /pdf`, la même écriture rend `frozen`. La liste ne fige rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_facture_validee_passe_de_not_frozen_a_frozen_apres_le_pdf(pool: MySqlPool) {
    let s = seed(&pool, None).await;
    let facture = seed_invoice(&pool, &s, 1).await;
    let ecriture = ecriture_de_la_facture(&pool, facture).await;
    let app = spawn_app(pool.clone(), MockMailer::new(), unique_dir("documents")).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;
    // Story 94-6 (#1737) — état avant toute lecture : `version` de la facture et dernier
    // identifiant d'audit (relevé APRÈS `login` et `seed`, qui écrivent des traces).
    let version_avant = version_de_la_facture(&pool, facture).await;
    let audit_avant = common::audit_traces::max_audit_id(&pool).await;

    let liste = documents_json(&app, &token, ecriture).await;
    let numero: Option<String> =
        sqlx::query_scalar("SELECT invoice_number FROM invoices WHERE id = ?")
            .bind(facture)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        liste,
        json!([{ "kind": "invoice", "id": facture, "number": numero, "pdfStatus": "notFrozen" }]),
        "facture validée non figée, sans `fileName`"
    );
    // Lire la liste deux fois ne fige pas la facture.
    documents_json(&app, &token, ecriture).await;
    let chemin: Option<String> =
        sqlx::query_scalar("SELECT pdf_storage_path FROM invoices WHERE id = ?")
            .bind(facture)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(chemin, None, "la liste ne fige rien");
    assert_eq!(
        version_de_la_facture(&pool, facture).await,
        version_avant,
        "la liste ne touche pas `invoices.version`"
    );
    assert!(
        common::audit_traces::audit_depuis(&pool, audit_avant)
            .await
            .is_empty(),
        "la liste n'écrit aucune trace d'audit"
    );

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{facture}/pdf")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "le PDF fige la facture");
    // Contrôle positif de la sonde d'audit : le gel, lui, écrit exactement `invoice.pdf_frozen`.
    let traces = common::audit_traces::audit_depuis(&pool, audit_avant).await;
    let actions: Vec<&str> = traces.iter().map(|t| t.0.as_str()).collect();
    assert_eq!(actions, ["invoice.pdf_frozen"], "le gel écrit sa trace");
    let audit_apres_gel = common::audit_traces::max_audit_id(&pool).await;
    let liste = documents_json(&app, &token, ecriture).await;
    assert_eq!(liste[0]["pdfStatus"], "frozen");
    assert_eq!(
        common::audit_traces::max_audit_id(&pool).await,
        audit_apres_gel,
        "la liste d'une facture figée n'écrit rien non plus"
    );
    // `freeze_pdf` ne touche pas `version` : la mesure est purement négative pour le gel ;
    // le contrôle positif est l'avoir ci-dessous, qui la hausse.
    assert_eq!(version_de_la_facture(&pool, facture).await, version_avant);

    // Un avoir annule la facture figée : l'écriture de vente garde la facture
    // (annulée figée), celle de l'avoir porte l'avoir, sans `pdfStatus`.
    credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: facture,
            date: NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        },
        Acteur::utilisateur(s.admin_id),
    )
    .await
    .unwrap();
    assert!(
        version_de_la_facture(&pool, facture).await > version_avant,
        "contrôle positif : l'avoir hausse `invoices.version`, la mesure la voit"
    );
    let (avoir, ecriture_avoir): (i64, i64) =
        sqlx::query_as("SELECT id, journal_entry_id FROM credit_notes WHERE invoice_id = ?")
            .bind(facture)
            .fetch_one(&pool)
            .await
            .unwrap();
    let liste = documents_json(&app, &token, ecriture).await;
    assert_eq!(liste[0]["id"], facture);
    assert_eq!(liste[0]["pdfStatus"], "frozen", "annulée figée");
    let liste = documents_json(&app, &token, ecriture_avoir).await;
    assert_eq!(liste.as_array().unwrap().len(), 1, "{liste}");
    assert_eq!(liste[0]["kind"], "creditNote");
    assert_eq!(liste[0]["id"], avoir);
    assert!(liste[0].get("pdfStatus").is_none() && liste[0].get("fileName").is_none());

    // Le journal dit la même chose que la liste (même constructeur).
    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ?")
        .bind(s.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let journal: Value = app
        .client
        .get(app.url(&format!("/api/v1/reports/journals?fiscalYearId={fy}")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut vues = 0;
    for e in journal["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap())
    {
        let id = e["entryId"].as_i64().unwrap();
        let non_vide = !documents_json(&app, &token, id)
            .await
            .as_array()
            .unwrap()
            .is_empty();
        assert_eq!(e["hasDocuments"] == true, non_vide, "écriture {id}");
        vues += 1;
    }
    assert_eq!(vues, 2, "la vente et l'avoir");
}

/// AC-3 — droits : Consultation `200` ; clé d'API en lecture `200` ; écriture
/// d'une autre société et écriture inconnue `404` (corps d'`AppError`) ; sans
/// session `401`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_de_la_route(pool: MySqlPool) {
    let s = seed(&pool, None).await;
    let facture = seed_invoice(&pool, &s, 1).await;
    let ecriture = ecriture_de_la_facture(&pool, facture).await;
    seed_user(&pool, "lecteur", Role::Consultation, s.company_id).await;

    // Société B et son administrateur.
    let b: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société B', 'Rue B 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    seed_user(&pool, "admin_b", Role::Admin, b).await;

    let app = spawn_app(pool.clone(), MockMailer::new(), unique_dir("documents")).await;
    let admin = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    let lecteur = login(&app, "lecteur", ROLE_PASSWORD).await;
    let liste = documents_json(&app, &lecteur, ecriture).await;
    assert_eq!(liste[0]["id"], facture, "Consultation : {liste}");

    let (_, cle) =
        common::audit_traces::create_key_via_http(&app.client, &app.base_url, &admin, "ro", "read")
            .await;
    let liste = documents_json(&app, &cle, ecriture).await;
    assert_eq!(liste[0]["id"], facture, "clé en lecture : {liste}");

    let admin_b = login(&app, "admin_b", ROLE_PASSWORD).await;
    for (qui, token, id) in [
        ("autre société", admin_b.as_str(), ecriture),
        ("écriture inconnue", admin.as_str(), 9_999_999),
    ] {
        let resp = documents(&app, Some(token), id).await;
        assert_eq!(resp.status(), 404, "{qui}");
        let corps: Value = resp.json().await.expect("corps JSON d'AppError");
        assert_eq!(corps["error"]["code"], "NOT_FOUND", "{qui} : {corps}");
    }

    assert_eq!(documents(&app, None, ecriture).await.status(), 401);
}

/// Story 94-6 (#1737) — les négatifs de la matrice des rattachements, lus **par la route** :
/// une écriture manuelle sans pièce, et l'écriture d'achat dont le document est `discarded`
/// rendent `200` et `[]`, et le journal n'écrit pas `hasDocuments` pour les deux (champ absent
/// quand il est faux). Contrôle
/// positif : la vente d'une facture validée rend sa facture, `hasDocuments: true`. La matrice
/// complète reste éprouvée dans `kesh-report/tests/documents.rs` (`ac4_…`).
///
/// Montage en SQL, réécrit en version minimale (les assistants de `kesh-report` dépendent d'un
/// `Ctx` d'un autre crate). Pas de mutation propre : le cas `discarded` rougit sous M16
/// (`isi.status` admet `discarded`, partagé avec `ac4_…`), le cas manuel sous M15
/// (`has_documents` toujours vrai, partagé avec `ac3_…`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_ecritures_sans_justificatif_rendent_une_liste_vide(pool: MySqlPool) {
    let s = seed(&pool, None).await;
    let facture = seed_invoice(&pool, &s, 1).await;
    let vente = ecriture_de_la_facture(&pool, facture).await;
    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ?")
        .bind(s.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let compte = |numero: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT id FROM accounts WHERE company_id = ? AND number = ?",
            )
            .bind(s.company_id)
            .bind(numero)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    let (banque, charges) = (compte("1100").await, compte("4000").await);
    let nouvelle = async |libelle: &str| -> i64 {
        journal_entries::create(
            &pool,
            fy,
            Acteur::utilisateur(s.admin_id),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
                journal: Journal::Achats,
                description: libelle.into(),
                project_id: None,
                lines: vec![
                    NewJournalEntryLine {
                        account_id: charges,
                        debit: dec!(10),
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: banque,
                        debit: dec!(0),
                        credit: dec!(10),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            },
        )
        .await
        .expect("écriture")
        .entry
        .id
    };
    let manuelle = nouvelle("écriture manuelle sans pièce").await;
    let achat = nouvelle("achat dont le document est écarté").await;

    let si: i64 = sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, \
             internal_number, status, invoice_date, purchase_journal_entry_id) \
         VALUES (?, ?, 'EXT-1', 'FF-1', 'open', '2026-04-01', ?)",
    )
    .bind(s.company_id)
    .bind(s.contact_id)
    .bind(achat)
    .execute(&pool)
    .await
    .expect("facture fournisseur")
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO imported_supplier_invoices (company_id, status, supplier_invoice_id, \
             file_hash, storage_path, original_filename, mime_type, byte_size) \
         VALUES (?, 'discarded', ?, ?, 'inbox/doc-1.pdf', 'doc-1.pdf', 'application/pdf', 1)",
    )
    .bind(s.company_id)
    .bind(si)
    .bind(format!("{:064}", 1))
    .execute(&pool)
    .await
    .expect("document écarté");

    let app = spawn_app(pool.clone(), MockMailer::new(), unique_dir("documents")).await;
    let token = login(&app, "admin", TEST_ADMIN_PASSWORD).await;

    // Montage : les deux écritures négatives et la vente se lisent au journal, une fois.
    let journal: Value = app
        .client
        .get(app.url(&format!("/api/v1/reports/journals?fiscalYearId={fy}")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let lignes: Vec<&Value> = journal["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap())
        .collect();
    // Le journal n'écrit `hasDocuments` que s'il est vrai (champ absent sinon).
    let a_justificatif = |id: i64| -> bool {
        let vues: Vec<_> = lignes.iter().filter(|e| e["entryId"] == id).collect();
        assert_eq!(vues.len(), 1, "montage : l'écriture {id} se lit au journal");
        vues[0]["hasDocuments"] == true
    };

    for (qui, id) in [
        ("écriture manuelle sans pièce", manuelle),
        ("achat dont le document est écarté", achat),
    ] {
        let liste = documents_json(&app, &token, id).await;
        assert_eq!(liste, json!([]), "{qui} : aucun justificatif");
        assert!(!a_justificatif(id), "{qui} : journal");
    }
    // Contrôle positif : la vente de la facture validée a son justificatif.
    let liste = documents_json(&app, &token, vente).await;
    assert_eq!(liste.as_array().unwrap().len(), 1, "{liste}");
    assert!(a_justificatif(vente), "vente : journal");
}

// ============================================================
// Story tva4b-2 — les pièces du dépôt, justificatifs de l'écriture de décompte
// (test 21 de la fiche)
// ============================================================

/// Données écrites par l'application : dépôt (84-3a), pièce (84-6a),
/// comptabilisation (tva4b-1). Montage : `common::decompte_tva`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_de_decompte_montre_les_pieces_du_depot(pool: MySqlPool) {
    use common::decompte_tva::{
        INSTANT, comptabiliser, deposer_initial, monter_sur, vente_et_achat,
    };
    use common::tva::{forge_jwt, get, get_avec, instant, setup_avec_documents};

    let docs = unique_dir("tva4b-2-docs");
    let c = setup_avec_documents(&pool, instant(INSTANT), &docs).await;
    let m = monter_sur(&pool, c).await;
    let c = &m.c;
    let cid = c.seeded.company_id;
    vente_et_achat(&m, ("2025-02-03", "2025-02-05")).await;
    let id = deposer_initial(c, 1).await;
    let pdf = b"%PDF-1.4\n% confirmation de depot fictive tva4b-2\n%%EOF\n".to_vec();
    let resp = c
        .client
        .post(format!("{}/api/v1/vat-returns/{id}/documents", c.base_url))
        .bearer_auth(&c.admin)
        .multipart(
            reqwest::multipart::Form::new()
                .text("kind", "portal_pdf")
                .part(
                    "file",
                    reqwest::multipart::Part::bytes(pdf.clone()).file_name("confirmation.pdf"),
                ),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let piece: Value = resp.json().await.unwrap();
    let piece_id = piece["document"]["id"].as_i64().unwrap();
    let e = comptabiliser(c, id, "2025-03-31").await;

    // La liste des justificatifs de l'écriture de décompte.
    let (s, liste) = get(c, &format!("/api/v1/journal-entries/{e}/documents")).await;
    assert_eq!(s, 200, "{liste}");
    assert_eq!(
        liste,
        json!([{
            "kind": "vatReturnDocument", "id": piece_id, "number": null,
            "fileName": "confirmation.pdf", "vatReturnId": id, "documentKind": "portal_pdf"
        }])
    );
    // La pièce se lit par la route de 84-6a, octets identiques.
    let resp = c
        .client
        .get(format!(
            "{}/api/v1/vat-returns/{id}/documents/{piece_id}",
            c.base_url
        ))
        .bearer_auth(&c.admin)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.bytes().await.unwrap().to_vec(), pdf);
    // Rôle Consultation et clé en lecture.
    let consultation = seed_user(&pool, "consultation-tva4b2", Role::Consultation, cid).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let (s, b) = get_avec(
        c,
        &c.base_url,
        &jwt,
        &format!("/api/v1/journal-entries/{e}/documents"),
    )
    .await;
    assert_eq!((s, &b), (200, &liste));
    let (_, cle) = common::audit_traces::create_key_via_http(
        &c.client,
        &c.base_url,
        &c.admin,
        "Lecture",
        "read",
    )
    .await;
    let (s, b) = get_avec(
        c,
        &c.base_url,
        &cle,
        &format!("/api/v1/journal-entries/{e}/documents"),
    )
    .await;
    assert_eq!((s, &b), (200, &liste));

    // `hasDocuments` au journal et au grand livre.
    let fy = c.seeded.fiscal_year_id;
    let (s, journal) = get(
        c,
        &format!(
            "/api/v1/reports/journals?fiscalYearId={fy}&periodStart=2025-01-01&periodEnd=2025-12-31"
        ),
    )
    .await;
    assert_eq!(s, 200, "{journal}");
    let lignes: Vec<&Value> = journal["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap())
        .filter(|r| r["entryId"] == e)
        .collect();
    assert_eq!(lignes.len(), 1, "{journal}");
    assert_eq!(lignes[0]["hasDocuments"], true);
    let (s, grand_livre) = get(
        c,
        "/api/v1/reports/general-ledger?from=2025-01-01&to=2025-12-31",
    )
    .await;
    assert_eq!(s, 200, "{grand_livre}");
    let lignes: Vec<&Value> = grand_livre["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["lines"].as_array().unwrap())
        .filter(|l| l["entryId"] == e)
        .collect();
    assert!(!lignes.is_empty(), "{grand_livre}");
    assert!(lignes.iter().all(|l| l["hasDocuments"] == true));
    let _ = std::fs::remove_dir_all(&docs);
}
