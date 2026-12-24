//! Tests E2E HTTP Story 8-5a-base — réconciliation manuelle (FR45).
//!
//! 11 tests couvrant les ACs #83-#92 + L48 zero_amount :
//!
//! 1. happy path crédit positif (+200 → bank débit / contrepartie crédit)
//! 2. happy path débit négatif (-150 → bank crédit / contrepartie débit)
//! 3. 404 unknown bank_account
//! 4. 412 BANK_ACCOUNT_NOT_CONFIGURED (journal_account_id NULL)
//! 5. 404 unknown counterparty
//! 6. 404 archived counterparty
//! 7. 404 already reconciled tx
//! 8. réversibilise auto rejection (was_previously_rejected=true audit)
//! 9. 409 fiscal year closed pré-flight
//! 10. multi-tenant : tx d'autre company → 404
//! 11. 400 zero_amount transaction (L48 / step 4bis)
//!
//! Pré-requis : MariaDB démarré localement.
#![allow(clippy::too_many_arguments)]

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::account::AccountType;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{
    BankImportSourceFormat, Language, NewAccount, NewBankAccount, NewBankImport,
    NewBankTransaction, NewCompany, NewUser, OrgType, Role,
};
use kesh_db::repositories::{accounts, bank_accounts, bank_imports, companies, users};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

// ============================================================
// Spawn helpers (pattern reconciliation_e2e.rs / bank_accounts_e2e.rs)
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
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    let app = build_router(state.clone(), "nonexistent-static-dir".to_string());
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server not ready in 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{}", addr),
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

// ============================================================
// Domain seed helpers
// ============================================================

async fn create_company(pool: &MySqlPool, name: &str) -> i64 {
    companies::create(
        pool,
        NewCompany {
            name: name.into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Independant,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_user(pool: &MySqlPool, username: &str, role: Role, company_id: i64) -> i64 {
    users::create(
        pool,
        NewUser {
            username: username.into(),
            password_hash: hash_password("password123").unwrap(),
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

async fn create_bank_account(pool: &MySqlPool, company_id: i64, iban: &str) -> i64 {
    bank_accounts::create(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: iban.into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_account(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    number: &str,
    name: &str,
    account_type: AccountType,
) -> i64 {
    accounts::create(
        pool,
        Acteur::utilisateur(user_id),
        NewAccount {
            company_id,
            number: number.into(),
            name: name.into(),
            account_type,
            parent_id: None,
            role: None,
            postable: true,
            currency: None,
            own_fx_accounts: None,
            mirror_account_id: None,
            default_vat_code_id: None,
        },
    )
    .await
    .unwrap()
    .id
}

async fn archive_account(pool: &MySqlPool, account_id: i64, user_id: i64) {
    accounts::archive(pool, account_id, 1, Acteur::utilisateur(user_id))
        .await
        .expect("archive account");
}

/// Crée un projet analytique (Story 19-5) et retourne son id.
async fn create_project(pool: &MySqlPool, company_id: i64, code: &str, archived: bool) -> i64 {
    let result = sqlx::query(
        "INSERT INTO projects (company_id, parent_id, code, name, archived) \
         VALUES (?, NULL, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(code)
    .bind(format!("Projet {code}"))
    .bind(archived)
    .execute(pool)
    .await
    .expect("project insert");
    result.last_insert_id() as i64
}

/// Crée un fiscal_year `Open` couvrant 2026-01-01 → 2026-12-31.
async fn insert_open_fiscal_year(pool: &MySqlPool, company_id: i64) -> i64 {
    let result = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
         created_at, updated_at) \
         VALUES (?, ?, '2026-01-01', '2026-12-31', 'Open', NOW(3), NOW(3))",
    )
    .bind(company_id)
    .bind(format!("FY 2026 c{company_id}"))
    .execute(pool)
    .await
    .expect("fiscal_year insert");
    result.last_insert_id() as i64
}

/// Crée un fiscal_year `Closed` (pour AC #89).
async fn insert_closed_fiscal_year(pool: &MySqlPool, company_id: i64) -> i64 {
    let result = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
         created_at, updated_at) \
         VALUES (?, ?, '2026-01-01', '2026-12-31', 'Closed', NOW(3), NOW(3))",
    )
    .bind(company_id)
    .bind(format!("FY 2026 c{company_id} closed"))
    .execute(pool)
    .await
    .expect("fiscal_year insert closed");
    result.last_insert_id() as i64
}

fn make_new_import(
    company_id: i64,
    bank_account_id: i64,
    user_id: i64,
    file_hash: &str,
    period: NaiveDate,
) -> NewBankImport {
    NewBankImport {
        company_id,
        bank_account_id,
        filename: "stmt.xml".into(),
        file_hash: file_hash.into(),
        source_format: BankImportSourceFormat::Camt053V04,
        statement_id: Some("STMT-001".into()),
        period_from: period,
        period_to: period,
        opening_balance: Some(dec!(1000.00)),
        closing_balance: Some(dec!(1100.00)),
        transaction_count: 1,
        imported_by_user_id: user_id,
    }
}

fn make_new_tx(
    company_id: i64,
    bank_account_id: i64,
    booking_date: NaiveDate,
    amount: Decimal,
    reference: &str,
) -> NewBankTransaction {
    NewBankTransaction {
        company_id,
        bank_account_id,
        booking_date,
        value_date: Some(booking_date),
        amount,
        currency: "CHF".into(),
        reference: Some(reference.into()),
        details: "Test tx".into(),
        end_to_end_id: None,
        transaction_id: None,
        counterparty_iban: None,
        counterparty_name: None,
        counterparty_email: None,
        provider_type: None,
    }
}

async fn seed_bank_transactions(
    pool: &MySqlPool,
    company_id: i64,
    bank_account_id: i64,
    user_id: i64,
    file_hash: &str,
    booking_date: NaiveDate,
    new_txs: Vec<NewBankTransaction>,
) -> Vec<i64> {
    let mut tx = pool.begin().await.unwrap();
    let count = new_txs.len() as i32;
    let mut import = make_new_import(
        company_id,
        bank_account_id,
        user_id,
        file_hash,
        booking_date,
    );
    import.transaction_count = count;
    let (_, inserted) = bank_imports::create_with_transactions(&mut tx, import, new_txs)
        .await
        .expect("create_with_transactions");
    tx.commit().await.unwrap();
    inserted.iter().map(|t| t.id).collect()
}

fn unique_hash(seed: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    let nano = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    nano.hash(&mut h);
    let v = h.finish();
    format!("{:0>64x}", v)
}

/// Lie `bank_account.journal_account_id` → asset 1020 directement
/// (bypass route PATCH /bank-accounts pour simplifier le seed).
async fn link_bank_account_journal(
    pool: &MySqlPool,
    bank_account_id: i64,
    journal_account_id: i64,
) {
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(journal_account_id)
    .bind(bank_account_id)
    .execute(pool)
    .await
    .expect("link bank_account journal");
}

// ============================================================
// Multi-actor setup
// ============================================================

/// Setup complet : company + user + bank_account lié à 1020 + fiscal_year
/// Open + 1 compte de contrepartie 6810 actif.
struct ManualCtx {
    company_id: i64,
    user_id: i64,
    bank_account_id: i64,
    bank_ledger_account_id: i64,
    counterparty_account_id: i64,
    jwt: String,
}

async fn setup_full(pool: &MySqlPool, label: &str, iban: &str, role: Role) -> ManualCtx {
    let company_id = create_company(pool, label).await;
    let username = format!("{label}_user");
    let user_id = create_user(pool, &username, role, company_id).await;
    let bank_account_id = create_bank_account(pool, company_id, iban).await;
    let bank_ledger_account_id = create_account(
        pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let counterparty_account_id = create_account(
        pool,
        company_id,
        user_id,
        "6810",
        "Frais bancaires",
        AccountType::Expense,
    )
    .await;
    link_bank_account_journal(pool, bank_account_id, bank_ledger_account_id).await;
    insert_open_fiscal_year(pool, company_id).await;
    let role_str = match role {
        Role::Admin => "Admin",
        Role::Comptable => "Comptable",
        Role::Consultation => "Consultation",
    };
    let jwt = forge_jwt(user_id, role_str, company_id);
    ManualCtx {
        company_id,
        user_id,
        bank_account_id,
        bank_ledger_account_id,
        counterparty_account_id,
        jwt,
    }
}

// ============================================================
// Tests : POST /api/v1/reconciliation/manual
// ============================================================

/// AC #83 — happy path **débit négatif** (paiement) : tx pending -150
/// CHF + counterpartyAccountId 6810 → 200 OK + journal_entry à 2 lignes
/// (1020 crédit 150 + 6810 débit 150) + tx reconciled.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_creates_journal_entry_and_marks_transaction_reconciled(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("manual_debit"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-150.00),
            "TWINT-FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
            "description": "Frais TWINT mai",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "happy débit doit retourner 200");
    let body: Value = resp.json().await.unwrap();
    let je_id = body["journalEntryId"].as_i64().expect("journalEntryId");
    assert_eq!(body["bankTransactionId"].as_i64().unwrap(), tx_id);

    // Vérifier l'écriture créée : 2 lignes équilibrées.
    let lines: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines \
         WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(je_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lines.len(), 2);
    // Ligne 1 : banque crédit 150.
    assert_eq!(lines[0].0, ctx.bank_ledger_account_id);
    assert_eq!(lines[0].1, dec!(0));
    assert_eq!(lines[0].2, dec!(150.00));
    // Ligne 2 : contrepartie débit 150.
    assert_eq!(lines[1].0, ctx.counterparty_account_id);
    assert_eq!(lines[1].1, dec!(150.00));
    assert_eq!(lines[1].2, dec!(0));

    // Tx reconciled, matched_entry_id, auto_match_rejected_at NULL.
    let (status, matched_entry_id, rej_at): (String, Option<i64>, Option<chrono::NaiveDateTime>) =
        sqlx::query_as(
            "SELECT status, matched_entry_id, auto_match_rejected_at \
             FROM bank_transactions WHERE id = ?",
        )
        .bind(tx_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "reconciled");
    assert_eq!(matched_entry_id, Some(je_id));
    assert!(rej_at.is_none(), "auto_match_rejected_at doit être NULL");
}

/// Story 19-5 — manual match avec `projectId` document-level : les **2
/// lignes** de l'écriture (banque + contrepartie) portent le projet, via la
/// propagation `line.project_id.or(new.project_id)`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_tags_project_on_all_lines(pool: MySqlPool) {
    let ctx = setup_full(&pool, "AcmeProj", "CH4431999123000889013", Role::Comptable).await;
    let project_id = create_project(&pool, ctx.company_id, "RENOV-19-5", false).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("manual_project"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-150.00),
            "TWINT-PROJ",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
            "description": "Frais projet rénovation",
            "projectId": project_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let je_id = body["journalEntryId"].as_i64().expect("journalEntryId");

    let project_ids: Vec<Option<i64>> = sqlx::query_scalar(
        "SELECT project_id FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(je_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(project_ids.len(), 2);
    assert!(
        project_ids.iter().all(|p| *p == Some(project_id)),
        "les 2 lignes doivent porter le projet (propagation document-level), got {project_ids:?}"
    );
}

/// Story 19-5 — manual match avec un `projectId` archivé → 409 (mapping
/// DbError::IllegalStateTransition), pas de 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_rejects_archived_project(pool: MySqlPool) {
    let ctx = setup_full(
        &pool,
        "AcmeProjArch",
        "CH4431999123000889014",
        Role::Comptable,
    )
    .await;
    let project_id = create_project(&pool, ctx.company_id, "OLD-19-5", true).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("manual_project_archived"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-150.00),
            "TWINT-ARCH",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
            "projectId": project_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409, "projet archivé doit retourner 409");
}

/// AC #84 — happy path **crédit positif** (encaissement) : tx pending
/// +200.00 CHF + counterpartyAccountId 7510 (Revenue ici) → 200 OK +
/// journal_entry à 2 lignes (1020 débit 200 + 7510 crédit 200).
///
/// P-M11 Pass 1 code review : nom corrigé (le test seede `dec!(200.00)`
/// donc un crédit positif, pas un négatif — l'ancien nom était inversé).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_creates_journal_entry_for_positive_credit_amount(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    // Compte additionnel 7510 Intérêts (Revenue).
    let revenue_id = create_account(
        &pool,
        ctx.company_id,
        ctx.user_id,
        "7510",
        "Intérêts bancaires",
        AccountType::Revenue,
    )
    .await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("manual_credit"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(200.00),
            "INTEREST-MAY",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": revenue_id,
            "description": "Intérêts mai",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let je_id = body["journalEntryId"].as_i64().unwrap();

    let lines: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines \
         WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(je_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lines.len(), 2);
    // Ligne 1 : banque débit 200 (entrée cash).
    assert_eq!(lines[0].0, ctx.bank_ledger_account_id);
    assert_eq!(lines[0].1, dec!(200.00));
    assert_eq!(lines[0].2, dec!(0));
    // Ligne 2 : revenue crédit 200.
    assert_eq!(lines[1].0, revenue_id);
    assert_eq!(lines[1].1, dec!(0));
    assert_eq!(lines[1].2, dec!(200.00));
}

/// AC #87 (multi-tenant bank_account) — bankAccountId inconnu / d'une
/// autre company → 404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_returns_404_for_unknown_bank_account_id(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    // bank_account_id 99999 n'existe pas.
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": 99999,
            "bankTransactionId": 1,
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND");
}

/// AC #85 — bank_account.journal_account_id IS NULL → 412
/// BANK_ACCOUNT_NOT_CONFIGURED.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_returns_412_for_bank_account_not_configured(pool: MySqlPool) {
    let company_id = create_company(&pool, "Acme").await;
    let user_id = create_user(&pool, "alice", Role::Comptable, company_id).await;
    let bank_account_id = create_bank_account(&pool, company_id, "CH4431999123000889012").await;
    // PAS de link_bank_account_journal — journal_account_id reste NULL.
    let counterparty_id = create_account(
        &pool,
        company_id,
        user_id,
        "6810",
        "Frais bancaires",
        AccountType::Expense,
    )
    .await;
    insert_open_fiscal_year(&pool, company_id).await;
    let jwt = forge_jwt(user_id, "Comptable", company_id);
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        company_id,
        bank_account_id,
        user_id,
        &unique_hash("412_unconfigured"),
        day,
        vec![make_new_tx(
            company_id,
            bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&jwt)
        .json(&json!({
            "bankAccountId": bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": counterparty_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 412, "412 Precondition Failed");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "BANK_ACCOUNT_NOT_CONFIGURED");
    assert_eq!(
        body["error"]["details"]["bankAccountId"].as_i64().unwrap(),
        bank_account_id
    );
    assert!(body["error"]["details"]["hint"].is_string(), "hint présent");
}

/// AC #86 — counterpartyAccountId inconnu / d'une autre company →
/// 404 ACCOUNT_NOT_FOUND (anti-énumération KF-002).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_returns_404_for_unknown_counterparty_account_id(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("404_counterparty"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": 99999,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_FOUND");
}

/// AC #86 (variante) — counterpartyAccountId archivé → 404 ACCOUNT_NOT_FOUND
/// (anti-énumération : pas de leak de l'existence).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_returns_404_for_archived_counterparty_account(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    archive_account(&pool, ctx.counterparty_account_id, ctx.user_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("archived"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_FOUND");
}

/// AC #88 — tx déjà reconciled → 404 RECONCILIATION_TRANSACTION_NOT_PENDING.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_returns_404_for_already_reconciled_transaction(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("already_recon"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];
    // Marque la tx comme reconciled directement.
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(tx_id)
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"],
        "RECONCILIATION_TRANSACTION_NOT_PENDING"
    );
}

/// AC #90 — tx avec `auto_match_rejected_at` non NULL → manual réussit
/// ET reset `auto_match_rejected_at = NULL` ET audit log
/// `was_previously_rejected = true` (lève L23 partiellement, F6''' Pass 3 Opus).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_reverses_auto_rejection_when_auto_match_rejected_at_set(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("reverse_reject"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-75.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];
    // Pose auto_match_rejected_at (simule rejet précédent 8-4).
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
        .bind(tx_id)
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
            "description": "Annulation rejet",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Tx reconciled + auto_match_rejected_at NULL post-update.
    let rej_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT auto_match_rejected_at FROM bank_transactions WHERE id = ?")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        rej_at.is_none(),
        "auto_match_rejected_at doit être NULL après manual reverse"
    );

    // Audit log : details.was_previously_rejected = true (F6''' Pass 3).
    let details_json: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        details_json["was_previously_rejected"],
        serde_json::Value::Bool(true),
        "audit details.was_previously_rejected doit être true"
    );
    // Vérifier shape complète audit details_json snake_case top-level.
    assert!(details_json["bank_transaction_id"].is_i64());
    assert!(details_json["counterparty_account_id"].is_i64());
    assert!(details_json["journal_entry_id"].is_i64());
    assert!(details_json["amount"].is_string());
    assert_eq!(
        details_json["description"], "Annulation rejet",
        "l'audit porte le libellé écrit"
    );
    assert!(details_json["value_date"].is_string());
}

/// AC #89 — fiscal_year `Closed` → 409 RECONCILIATION_FISCAL_YEAR_CLOSED.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_returns_409_for_fiscal_year_closed_pre_flight(pool: MySqlPool) {
    let company_id = create_company(&pool, "Acme").await;
    let user_id = create_user(&pool, "alice", Role::Comptable, company_id).await;
    let bank_account_id = create_bank_account(&pool, company_id, "CH4431999123000889012").await;
    let bank_ledger_id = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let counterparty_id = create_account(
        &pool,
        company_id,
        user_id,
        "6810",
        "Frais bancaires",
        AccountType::Expense,
    )
    .await;
    link_bank_account_journal(&pool, bank_account_id, bank_ledger_id).await;
    // PAS de fiscal_year Open : seul un fiscal_year Closed couvre 2026 →
    // `find_open_covering_date` retourne None → 409.
    insert_closed_fiscal_year(&pool, company_id).await;
    let jwt = forge_jwt(user_id, "Comptable", company_id);

    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        company_id,
        bank_account_id,
        user_id,
        &unique_hash("fy_closed"),
        day,
        vec![make_new_tx(
            company_id,
            bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&jwt)
        .json(&json!({
            "bankAccountId": bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": counterparty_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "RECONCILIATION_FISCAL_YEAR_CLOSED");
}

/// AC #87 — multi-tenant : tx d'une autre company → 404
/// RECONCILIATION_TRANSACTION_NOT_PENDING (anti-leak KF-002, le helper
/// `find_strictly_pending_by_id_for_account` retourne None via filtre
/// `(company_id, bank_account_id, id)`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_does_not_leak_cross_tenant_transaction(pool: MySqlPool) {
    let ctx_a = setup_full(&pool, "AcmeA", "CH4431999123000889012", Role::Comptable).await;
    // Company B avec sa propre bank_account + tx + bank_ledger 1020 +
    // counterparty 6810.
    let company_b = create_company(&pool, "AcmeB").await;
    let user_b = create_user(&pool, "bob", Role::Comptable, company_b).await;
    let bank_b = create_bank_account(&pool, company_b, "CH9300762011623852957").await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_b_ids = seed_bank_transactions(
        &pool,
        company_b,
        bank_b,
        user_b,
        &unique_hash("tenant_b"),
        day,
        vec![make_new_tx(company_b, bank_b, day, dec!(-100.00), "FEES-B")],
    )
    .await;
    let tx_b_id = tx_b_ids[0];

    let app = spawn_app(pool.clone()).await;
    // user_a tente de réconcilier la tx de company_b en passant son
    // propre bank_account_id (qui est valide pour user_a) — la tx_b_id
    // ne lui appartient pas → 404 RECONCILIATION_TRANSACTION_NOT_PENDING
    // (le helper filtre par `(company_a, bank_a, tx_b_id)` → None).
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx_a.jwt)
        .json(&json!({
            "bankAccountId": ctx_a.bank_account_id,
            "bankTransactionId": tx_b_id,
            "counterpartyAccountId": ctx_a.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "anti-leak cross-tenant tx → 404");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"],
        "RECONCILIATION_TRANSACTION_NOT_PENDING"
    );
}

/// L48 (F7''' Pass 3 Opus) — tx avec `amount = 0.00` → 400
/// VALIDATION_ERROR avec marqueur "zero_amount_transaction" dans
/// `error.message` (F5'''' Pass 6 Opus shape réelle de
/// `AppError::Validation`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_rejects_zero_amount_transaction(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("zero_amount"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(0),
            "ZERO",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let message = body["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("zero_amount_transaction"),
        "marqueur zero_amount_transaction attendu dans message, got: {message}"
    );
}

/// P-H2 Pass 1 code review — AC #91 RBAC : un user `Consultation` qui
/// POST /api/v1/reconciliation/manual reçoit 403 (sub-router
/// `comptable_routes`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_requires_comptable_role(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Consultation).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("rbac_consult"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        403,
        "Consultation rôle doit être rejeté 403 sur POST /manual"
    );
}

/// P-M1 Pass 1 code review — AC #91 audit log canonique : un POST
/// /manual happy path doit émettre 2 entrées dans `audit_log` :
/// 1. `(action='reconciliation.manual_matched', entity_type='bank_transaction')`
///    avec `details_json` snake_case top-level complet.
/// 2. `(action='journal_entry.created', entity_type='journal_entry')`
///    émis automatiquement par `journal_entries::create_in_tx` (héritage
///    Story 3-2).
/// Couvre la pair canonique non testée explicitement par les autres
/// tests (le test #8 reverse rejection ne vérifie pas la pair complète).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_emits_audit_log_pair(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("audit_pair"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-100.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
            "description": "Test audit pair",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let je_id = body["journalEntryId"].as_i64().expect("journalEntryId");

    // Audit log entry #1 : reconciliation.manual_matched scope tx.
    let recon_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' \
           AND entity_type = 'bank_transaction' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        recon_count.0, 1,
        "1 audit log reconciliation.manual_matched pour la tx"
    );

    // Audit log entry #2 : journal_entry.created scope JE (émis par
    // journal_entries::create_in_tx). AC #91 second item.
    let je_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log \
         WHERE action = 'journal_entry.created' \
           AND entity_type = 'journal_entry' AND entity_id = ?",
    )
    .bind(je_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        je_count.0, 1,
        "1 audit log journal_entry.created pour la JE créée par create_in_tx"
    );

    // Vérifier shape complète details_json snake_case top-level (cohérent
    // F4'' Pass 3, F6''' Pass 3 Opus).
    let details_json: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        details_json["bank_transaction_id"].is_i64(),
        "bank_transaction_id snake_case top-level"
    );
    assert!(details_json["counterparty_account_id"].is_i64());
    assert!(details_json["journal_entry_id"].is_i64());
    assert_eq!(
        details_json["was_previously_rejected"],
        serde_json::Value::Bool(false),
        "happy path : was_previously_rejected = false"
    );
    assert!(
        details_json["amount"].is_string(),
        "amount = String Decimal"
    );
    assert_eq!(
        details_json["description"], "Test audit pair",
        "l'audit porte le libellé écrit"
    );
    assert!(details_json["value_date"].is_string());
}

/// AC1 (Story 35-8a2, refs #431) — un rapprochement manuel par une clé
/// `read-write` du Comptable : `journal_entry.created` porte la clé, comme
/// `reconciliation.manual_matched` ; `user_id` reste le créateur de la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_by_an_api_key_attributes_the_entry_to_the_key(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("audit_cle_8a2"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-100.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({ "name": "cle-8a2-rapprochement", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "création de la clé");
    let cle: Value = resp.json().await.unwrap();
    let cle_id = cle["id"].as_i64().unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(cle["key"].as_str().unwrap())
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
            "description": "Rapprochement par clé",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let je_id = body["journalEntryId"].as_i64().expect("journalEntryId");

    let attendu = ("api_key".to_string(), Some(cle_id), ctx.user_id);
    for (action, entity_type, id) in [
        ("reconciliation.manual_matched", "bank_transaction", tx_id),
        ("journal_entry.created", "journal_entry", je_id),
    ] {
        // Unicité assertée (revue P1, B6 = A6 = E5) : ce binaire n'a pas le
        // module `common`, d'où la forme en ligne d'`audit_actor_unique`.
        let acteurs: Vec<(String, Option<i64>, i64)> = sqlx::query_as(
            "SELECT actor_type, actor_api_key_id, user_id FROM audit_log \
             WHERE action = ? AND entity_type = ? AND entity_id = ?",
        )
        .bind(action)
        .bind(entity_type)
        .bind(id)
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(acteurs, vec![attendu.clone()], "{action}");
    }
}

// ============================================================
// Story 15-5b (AC1, AC16, #427) — compte de contrepartie non imputable
// ============================================================

/// Rend un compte **non imputable** sans le désactiver — l'état exact d'un
/// compte scindé en sous-comptes (règle 14-3a). Patron de
/// `products_revenue_account_e2e.rs::set_account_not_postable` : `UPDATE`
/// direct, `version + 1`. Le compte ne diffère d'un compte accepté que par
/// `postable` (même société, actif, même type).
async fn set_account_not_postable(pool: &MySqlPool, account_id: i64) {
    sqlx::query("UPDATE accounts SET postable = FALSE, version = version + 1 WHERE id = ?")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("set account not postable");
}

/// Story 15-5b (AC1) — un compte de contrepartie actif mais **non imputable**
/// est refusé en 400 `ACCOUNT_NOT_POSTABLE`, le détail nomme le compte, et
/// **rien n'est écrit** : aucune écriture, transaction toujours `pending`,
/// aucun audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_rejects_non_postable_counterparty(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    set_account_not_postable(&pool, ctx.counterparty_account_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("not_postable"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_POSTABLE");
    assert_eq!(
        body["error"]["details"]["rejected"],
        json!([{ "accountId": ctx.counterparty_account_id, "accountNumber": "6810" }])
    );

    let je_count: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
            .bind(ctx.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(je_count.0, 0, "aucune écriture créée");
    let status: (String,) = sqlx::query_as("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status.0, "pending", "transaction toujours pending");
    let audit_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit_count.0, 0, "aucun audit");
}

/// Story 15-5b (AC1, priorité) — un compte **archivé ET non imputable** reste
/// un 404 `ACCOUNT_NOT_FOUND` : l'anti-énumération prime sur le refus de
/// postabilité.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_archived_non_postable_counterparty_is_404_first(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    set_account_not_postable(&pool, ctx.counterparty_account_id).await;
    sqlx::query("UPDATE accounts SET active = FALSE, version = version + 1 WHERE id = ?")
        .bind(ctx.counterparty_account_id)
        .execute(&pool)
        .await
        .unwrap();
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("archived_not_postable"),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await;

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_ids[0],
            "counterpartyAccountId": ctx.counterparty_account_id,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_FOUND");
}

// ============================================================
// Story 15-6d (AC1, #524) — la contrepartie n'est pas le compte de la banque
// ============================================================

/// Pose une transaction bancaire `pending` de -50.00 sur le compte du
/// contexte et rend son id.
async fn seed_pending_tx_15_6d(pool: &MySqlPool, ctx: &ManualCtx, tag: &str) -> i64 {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(tag),
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            dec!(-50.00),
            "FEES",
        )],
    )
    .await[0]
}

/// `POST /reconciliation/manual` avec le compte de la banque pour contrepartie.
async fn post_manual_on_bank_ledger(pool: &MySqlPool, ctx: &ManualCtx, tx_id: i64) -> Value {
    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": ctx.bank_ledger_account_id,
            // Une description non vide : sans elle, l'écriture serait refusée
            // par `chk_journal_entries_description_nonempty`, et le test
            // passerait sans la garde (constaté au rouge du T3).
            "description": "Virement interne",
        }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 400, "{body}");
    body
}

/// Rien n'est écrit : aucune écriture, aucun audit de rapprochement manuel
/// pour la transaction, dont le statut est rendu pour l'appelant.
async fn assert_nothing_written_15_6d(pool: &MySqlPool, ctx: &ManualCtx, tx_id: i64) -> String {
    let je_count: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
            .bind(ctx.company_id)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(je_count.0, 0, "aucune écriture créée");
    let audit_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(audit_count.0, 0, "aucun audit");
    sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 15-6d (AC1, test 1) — la contrepartie est le compte comptable du
/// compte bancaire : 400 `VALIDATION_ERROR` (forme du flux ventilé), rien
/// n'est écrit, la transaction reste `pending`. Seul le **code** est asserté :
/// le message est en français en dur (AC3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_rejects_bank_ledger_as_counterparty(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_pending_tx_15_6d(&pool, &ctx, "bank_ledger_cp").await;
    let body = post_manual_on_bank_ledger(&pool, &ctx, tx_id).await;
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{body}");
    let status = assert_nothing_written_15_6d(&pool, &ctx, tx_id).await;
    assert_eq!(status, "pending", "transaction toujours pending");
}

/// Story 15-6d (AC1, test 2) — **ordre** : le compte de banque rendu **non
/// imputable** (toujours actif) et pris pour contrepartie rend ce refus
/// (`VALIDATION_ERROR`), pas `ACCOUNT_NOT_POSTABLE` — même place que le flux
/// ventilé (choix C-15-6-23).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_bank_ledger_counterparty_precedes_not_postable(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    set_account_not_postable(&pool, ctx.bank_ledger_account_id).await;
    let tx_id = seed_pending_tx_15_6d(&pool, &ctx, "bank_ledger_np").await;
    let body = post_manual_on_bank_ledger(&pool, &ctx, tx_id).await;
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{body}");
    let status = assert_nothing_written_15_6d(&pool, &ctx, tx_id).await;
    assert_eq!(status, "pending");
}

/// Story 15-6d (AC1, test 3) — transaction **déjà rapprochée** et
/// contrepartie = compte de banque : 400 `VALIDATION_ERROR`, pas 404
/// `RECONCILIATION_TRANSACTION_NOT_PENDING` (le défaut de la requête prime
/// l'état de la transaction).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_bank_ledger_counterparty_precedes_not_pending(pool: MySqlPool) {
    let ctx = setup_full(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_pending_tx_15_6d(&pool, &ctx, "bank_ledger_done").await;
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(tx_id)
        .execute(&pool)
        .await
        .unwrap();
    let body = post_manual_on_bank_ledger(&pool, &ctx, tx_id).await;
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{body}");
    let status = assert_nothing_written_15_6d(&pool, &ctx, tx_id).await;
    assert_eq!(status, "reconciled", "statut inchangé");
}

// ============================================================
// Story 110-6 (refs #935) — libellé par défaut d'une écriture manuelle
// ============================================================

/// Transaction `pending` de 50 CHF dont `details` (le texte du relevé) est donné.
async fn seed_tx_with_details(pool: &MySqlPool, ctx: &ManualCtx, tag: &str, details: &str) -> i64 {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let mut tx = make_new_tx(
        ctx.company_id,
        ctx.bank_account_id,
        day,
        dec!(-50.00),
        "REF-110-6",
    );
    tx.details = details.to_string();
    seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(tag),
        day,
        vec![tx],
    )
    .await[0]
}

/// Passe l'écriture manuelle avec `description` (`None` : champ omis) et rend
/// `(statut HTTP, libellé de l'écriture, description de l'audit)` ; les deux
/// libellés valent `None` si rien n'a été écrit.
async fn post_manual_description(
    pool: &MySqlPool,
    ctx: &ManualCtx,
    tx_id: i64,
    description: Option<Value>,
) -> (u16, Option<String>, Option<String>) {
    let app = spawn_app(pool.clone()).await;
    let mut body = json!({
        "bankAccountId": ctx.bank_account_id,
        "bankTransactionId": tx_id,
        "counterpartyAccountId": ctx.counterparty_account_id,
    });
    if let Some(d) = description {
        body["description"] = d;
    }
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let rep: Value = resp.json().await.unwrap();
    let Some(je_id) = rep["journalEntryId"].as_i64() else {
        return (status, None, None);
    };
    let libelle: String =
        sqlx::query_scalar("SELECT description FROM journal_entries WHERE id = ?")
            .bind(je_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let audit: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let audit_desc = audit["description"].as_str().map(str::to_string);
    (status, Some(libelle), audit_desc)
}

async fn ctx_110_6(pool: &MySqlPool) -> ManualCtx {
    setup_full(pool, "Acme", "CH4431999123000889012", Role::Comptable).await
}

/// AC1 et AC2 — description omise, `null`, vide, de blancs (dont 201) : le
/// libellé est le texte de la transaction, à l'écriture comme à l'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_without_description_uses_the_transaction_text(pool: MySqlPool) {
    let ctx = ctx_110_6(&pool).await;
    let cas: Vec<(&str, Option<Value>)> = vec![
        ("omise", None),
        ("null", Some(Value::Null)),
        ("vide", Some(json!(""))),
        ("blancs", Some(json!("   "))),
        ("201 blancs", Some(json!(" ".repeat(201)))),
    ];
    for (nom, d) in cas {
        let tx_id =
            seed_tx_with_details(&pool, &ctx, nom, &format!("Frais de tenue de compte {nom}"))
                .await;
        let attendu = format!("Frais de tenue de compte {nom}");
        let (st, je, audit) = post_manual_description(&pool, &ctx, tx_id, d).await;
        assert_eq!(st, 200, "{nom}");
        assert_eq!(je.as_deref(), Some(attendu.as_str()), "écriture, {nom}");
        assert_eq!(audit.as_deref(), Some(attendu.as_str()), "audit, {nom}");
        let status: String =
            sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
                .bind(tx_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(status, "reconciled", "{nom}");
    }
}

/// AC3 — transaction sans texte : « Rapprochement manuel ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_without_description_nor_text_uses_the_constant(pool: MySqlPool) {
    let ctx = ctx_110_6(&pool).await;
    for (i, details) in ["", "   \n "].iter().enumerate() {
        let tx_id = seed_tx_with_details(&pool, &ctx, &format!("vide{i}"), details).await;
        let (st, je, audit) = post_manual_description(&pool, &ctx, tx_id, None).await;
        assert_eq!(st, 200);
        assert_eq!(je.as_deref(), Some("Rapprochement manuel"));
        assert_eq!(audit.as_deref(), Some("Rapprochement manuel"));
    }
}

/// AC4 — texte long : borné à 200 caractères (règle de `bounded_label`),
/// jamais coupé au milieu d'un caractère ; les retours à la ligne sont gardés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_default_label_is_bounded_in_characters(pool: MySqlPool) {
    let ctx = ctx_110_6(&pool).await;
    let long = "é".repeat(600);
    let tx_id = seed_tx_with_details(&pool, &ctx, "long", &long).await;
    let (st, je, audit) = post_manual_description(&pool, &ctx, tx_id, None).await;
    assert_eq!(st, 200);
    let attendu = kesh_reconciliation::stripe::bounded_label(
        &long,
        kesh_reconciliation::provider_review::ENTRY_DESCRIPTION_MAX_CHARS,
    );
    assert_eq!(attendu.chars().count(), 200);
    assert_eq!(je.as_deref(), Some(attendu.as_str()));
    assert_eq!(audit.as_deref(), Some(attendu.as_str()));

    let tx_id = seed_tx_with_details(&pool, &ctx, "lignes", "  Ligne 1\nLigne 2  ").await;
    let (_, je, audit) = post_manual_description(&pool, &ctx, tx_id, None).await;
    assert_eq!(je.as_deref(), Some("Ligne 1\nLigne 2"));
    assert_eq!(audit.as_deref(), Some("Ligne 1\nLigne 2"));
}

/// AC5 — description saisie : écrite sans ses blancs de tête et de fin ;
/// plafond de 200 caractères contrôlé après ce retrait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_manual_typed_description_is_trimmed_then_capped(pool: MySqlPool) {
    let ctx = ctx_110_6(&pool).await;
    let tx_id = seed_tx_with_details(&pool, &ctx, "saisie", "Texte du relevé").await;
    let (st, je, audit) =
        post_manual_description(&pool, &ctx, tx_id, Some(json!("  Loyer  "))).await;
    assert_eq!(st, 200);
    assert_eq!(je.as_deref(), Some("Loyer"));
    assert_eq!(audit.as_deref(), Some("Loyer"));

    // 200 caractères entourés de blancs : acceptés, écrits sans les blancs.
    let tx_id = seed_tx_with_details(&pool, &ctx, "200", "Texte du relevé").await;
    let deux_cents = "a".repeat(200);
    let (st, je, _) =
        post_manual_description(&pool, &ctx, tx_id, Some(json!(format!("  {deux_cents}  ")))).await;
    assert_eq!(st, 200);
    assert_eq!(je.as_deref(), Some(deux_cents.as_str()));

    // 201 caractères après retrait des blancs : refus inchangé.
    let tx_id = seed_tx_with_details(&pool, &ctx, "201", "Texte du relevé").await;
    let (st, je, _) =
        post_manual_description(&pool, &ctx, tx_id, Some(json!("a".repeat(201)))).await;
    assert_eq!(st, 400);
    assert!(je.is_none());
}
