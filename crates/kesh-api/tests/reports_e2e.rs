//! Tests E2E HTTP Story 9-1 — Rapports comptables.
//!
//! Couvre les ACs #1-#34 :
//! - GET /api/v1/reports/balance-sheet
//! - GET /api/v1/reports/income-statement
//! - GET /api/v1/reports/trial-balance
//! - GET /api/v1/reports/journals
//!
//! Pré-requis : MariaDB démarré (sqlx::test crée une DB éphémère par test).
//! Pattern hérité de `bank_accounts_e2e.rs` (8-5a-zero).
#![allow(clippy::too_many_arguments)]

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
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    AccountUpdate, CurrencyChange, Language, MirrorChange, NewAccount, NewCompany, NewFiscalYear,
    NewJournalEntry, NewJournalEntryLine, NewUser, OrgType, ParentChange, Role,
};
use kesh_db::repositories::{accounts, companies, fiscal_years, journal_entries, users};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;
use sqlx::MySqlPool;

#[path = "support/jeu_pme.rs"]
mod commun_pme;
use commun_pme::JeuPme;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

// ============================================================
// Spawn helpers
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

fn role_str(role: Role) -> &'static str {
    match role {
        Role::Admin => "Admin",
        Role::Comptable => "Comptable",
        Role::Consultation => "Consultation",
    }
}

// ============================================================
// Seed helpers (Pass 3 BH3-11 : Equity en Liability, jamais 'Equity' type)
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

async fn create_fy(
    pool: &MySqlPool,
    user_id: i64,
    company_id: i64,
    name: &str,
    start: NaiveDate,
    end: NaiveDate,
) -> i64 {
    fiscal_years::create(
        pool,
        Acteur::utilisateur(user_id),
        NewFiscalYear {
            company_id,
            name: name.into(),
            start_date: start,
            end_date: end,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_acc(
    pool: &MySqlPool,
    user_id: i64,
    company_id: i64,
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

async fn archive_acc(pool: &MySqlPool, account_id: i64, user_id: i64) {
    accounts::archive(pool, account_id, 1, Acteur::utilisateur(user_id))
        .await
        .unwrap();
}

async fn post_entry(
    pool: &MySqlPool,
    user_id: i64,
    fiscal_year_id: i64,
    company_id: i64,
    date: NaiveDate,
    journal: Journal,
    description: &str,
    debit_account: i64,
    credit_account: i64,
    amount: Decimal,
) {
    journal_entries::create(
        pool,
        fiscal_year_id,
        Acteur::utilisateur(user_id),
        NewJournalEntry {
            company_id,
            entry_date: date,
            journal,
            description: description.into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: debit_account,
                    debit: amount,
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: credit_account,
                    debit: Decimal::ZERO,
                    credit: amount,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .unwrap();
}

// ============================================================
// Full seed context (Pass 3 BH3-11 + Pass 2 AA2-12 — seed structure obligatoire)
// ============================================================

struct Ctx {
    company_id: i64,
    user_id: i64,
    fy_id: i64,
    acc_1000_asset: i64,
    #[allow(dead_code)]
    acc_2000_liab: i64,
    acc_3000_capital: i64,
    acc_4000_revenue: i64,
    acc_5000_expense: i64,
    acc_1090_archived: i64,
    jwt: String,
}

/// Seed minimal Pass 3 BH3-11 :
/// - 5 comptes : 1000 (Asset), 2000 (Liability), 3000 (Liability — fonds propres),
///   4000 (Revenue), 5000 (Expense). PAS de type Equity (CHECK constraint).
/// - 1 compte archivé 1090 (Asset, active=false) avec écriture.
/// - 3 écritures équilibrées dans des journaux différents (Achats, Banque, OD).
async fn setup_full(pool: &MySqlPool, label: &str, role: Role) -> Ctx {
    let company_id = create_company(pool, label).await;
    let user_id = create_user(pool, &format!("{label}_user"), role, company_id).await;
    let fy_id = create_fy(
        pool,
        user_id,
        company_id,
        "FY2026",
        NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
        NaiveDate::from_ymd_opt(2027, 6, 30).unwrap(),
    )
    .await;

    let acc_1000_asset = create_acc(
        pool,
        user_id,
        company_id,
        "1000",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let acc_2000_liab = create_acc(
        pool,
        user_id,
        company_id,
        "2000",
        "Fournisseurs",
        AccountType::Liability,
    )
    .await;
    let acc_3000_capital = create_acc(
        pool,
        user_id,
        company_id,
        "3000",
        "Capital social",
        AccountType::Liability,
    )
    .await;
    let acc_4000_revenue = create_acc(
        pool,
        user_id,
        company_id,
        "4000",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    let acc_5000_expense = create_acc(
        pool,
        user_id,
        company_id,
        "5000",
        "Achats",
        AccountType::Expense,
    )
    .await;
    let acc_1090_archived = create_acc(
        pool,
        user_id,
        company_id,
        "1090",
        "Stock obsolète",
        AccountType::Asset,
    )
    .await;

    // 3 écritures équilibrées multi-journaux (Pass 3 BH3-11 énumération explicite)
    // E1 Achats 2026-09-15 : débit 5000=1000, crédit 2000=1000
    post_entry(
        pool,
        user_id,
        fy_id,
        company_id,
        NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(),
        Journal::Achats,
        "Facture fournisseur",
        acc_5000_expense,
        acc_2000_liab,
        dec!(1000.00),
    )
    .await;
    // E2 Banque 2026-12-31 : débit 1000=500, crédit 4000=500
    post_entry(
        pool,
        user_id,
        fy_id,
        company_id,
        NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        Journal::Banque,
        "Encaissement vente",
        acc_1000_asset,
        acc_4000_revenue,
        dec!(500.00),
    )
    .await;
    // E3 OD 2027-03-15 : débit 1090=250 (sur compte qu'on va archiver), crédit 2000=250
    post_entry(
        pool,
        user_id,
        fy_id,
        company_id,
        NaiveDate::from_ymd_opt(2027, 3, 15).unwrap(),
        Journal::OD,
        "Régularisation OD",
        acc_1090_archived,
        acc_2000_liab,
        dec!(250.00),
    )
    .await;

    // Archive compte 1090 APRÈS écriture
    archive_acc(pool, acc_1090_archived, user_id).await;

    let jwt = forge_jwt(user_id, role_str(role), company_id);

    Ctx {
        company_id,
        user_id,
        fy_id,
        acc_1000_asset,
        acc_2000_liab,
        acc_3000_capital,
        acc_4000_revenue,
        acc_5000_expense,
        acc_1090_archived,
        jwt,
    }
}

// ============================================================
// AC #1 — Balance sheet equation holds
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn balance_sheet_returns_balanced_assets_liabilities(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_a", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["equationHolds"], true);

    // Code review Pass 1 patch P14 — asserts numériques exacts au lieu de juste
    // déléguer la correction au flag `equationHolds`. Seed setup_full (Pass 3 BH3-11) :
    //   Assets : 1000 (E2 débit 500) + 1090 archivé (E3 débit 250) = 750
    //   Liabilities : 2000 (E1 crédit 1000 + E3 crédit 250) = 1250 (3000 sans écriture, exclu via HAVING != 0)
    //   equity_result = total_revenues 500 − total_expenses 1000 = -500
    //   Équation : 750 == 1250 + (-500) = 750 ✓
    let total_assets: Decimal = body["totalAssets"].as_str().unwrap().parse().unwrap();
    let total_liabilities: Decimal = body["totalLiabilities"].as_str().unwrap().parse().unwrap();
    let equity_result: Decimal = body["equityResult"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        total_assets,
        dec!(750),
        "totalAssets attendu = 1000:500 + 1090:250 = 750"
    );
    assert_eq!(
        total_liabilities,
        dec!(1250),
        "totalLiabilities attendu = 2000:1250 (3000 exclu HAVING)"
    );
    assert_eq!(
        equity_result,
        dec!(-500),
        "equity_result attendu = 500 − 1000 = -500"
    );
    assert_eq!(
        total_assets,
        total_liabilities + equity_result,
        "équation manuelle indépendante du flag serveur"
    );
}

// ============================================================
// AC #2 — Balance sheet ordering by account_number
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn balance_sheet_orders_accounts_by_number(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_b", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let assets = body["assets"].as_array().unwrap();
    // Code review Pass 1 patch P12 — `assert!` (au lieu du `if` qui skippait
    // silencieusement) : seed setup_full produit 1000:500 + 1090:250 = 2 assets,
    // donc l'assertion d'ordering EST exécutable et doit l'être.
    assert!(
        assets.len() >= 2,
        "seed setup_full doit produire au moins 2 assets (1000 + 1090 archivé avec écriture); \
         si la précondition change, le test ordering devient vacuous → corriger le seed"
    );
    let nums: Vec<&str> = assets
        .iter()
        .map(|a| a["accountNumber"].as_str().unwrap())
        .collect();
    let mut sorted = nums.clone();
    sorted.sort();
    assert_eq!(nums, sorted, "assets should be sorted by accountNumber ASC");
}

// ============================================================
// AC #3 — Income statement net_result + ordering
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn income_statement_computes_net_result_and_orders(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_c", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/income-statement?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let total_revenues: Decimal = body["totalRevenues"].as_str().unwrap().parse().unwrap();
    let total_expenses: Decimal = body["totalExpenses"].as_str().unwrap().parse().unwrap();
    let net_result: Decimal = body["netResult"].as_str().unwrap().parse().unwrap();
    // Code review Pass 1 patch P13 — asserts numériques exacts (au lieu de la
    // tautologie `net == rev - exp` qui passe pour 0=0-0). Seed setup_full :
    //   E2 Banque 2026-12-31 : crédit 4000 (Revenue) = 500
    //   E1 Achats 2026-09-15 : débit  5000 (Expense) = 1000
    //   → netResult = 500 - 1000 = -500
    assert_eq!(
        total_revenues,
        dec!(500),
        "totalRevenues attendu = 4000:500"
    );
    assert_eq!(
        total_expenses,
        dec!(1000),
        "totalExpenses attendu = 5000:1000"
    );
    assert_eq!(
        net_result,
        dec!(-500),
        "netResult attendu = 500 - 1000 = -500"
    );
    assert_eq!(net_result, total_revenues - total_expenses);
}

// ============================================================
// AC #4 — Trial balance debit == credit
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trial_balance_total_debit_equals_total_credit(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_d", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/trial-balance?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["balanced"], true);
    // Story 25-5-b — les champs neufs traversent la frontière HTTP.
    assert_eq!(body["openingBalanced"], true);
    assert!(body["retainedEarnings"].is_string(), "{body}");
    let first = &body["rows"].as_array().expect("rows")[0];
    for key in ["openingBalance", "closingBalance", "balance"] {
        assert!(first[key].is_string(), "{key} absent : {first}");
    }
}

// ============================================================
// AC #5 — Archived account with entries appears
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trial_balance_includes_archived_with_entries(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_e", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/trial-balance?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let rows = body["rows"].as_array().unwrap();
    let archived = rows
        .iter()
        .find(|r| r["accountId"].as_i64() == Some(ctx.acc_1090_archived));
    assert!(archived.is_some(), "compte 1090 archivé doit apparaître");
    assert_eq!(archived.unwrap()["active"], false);
}

// ============================================================
// AC #7 — Journals returns 5 sections in fixed order
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn journals_returns_five_sections_in_fixed_order(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_f", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/journals?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let journals = body["journals"].as_array().unwrap();
    assert_eq!(journals.len(), 5);
    let names: Vec<&str> = journals
        .iter()
        .map(|j| j["journal"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Achats", "Ventes", "Banque", "Caisse", "OD"]);
    // Ventes et Caisse sont vides dans ce seed
    let ventes = journals.iter().find(|j| j["journal"] == "Ventes").unwrap();
    assert_eq!(ventes["entries"].as_array().unwrap().len(), 0);
}

// ============================================================
// AC #8 — Journal filter Achats returns one section
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn journals_filter_achats_returns_one_section(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_g", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/journals?fiscalYearId={}&journal=Achats",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let journals = body["journals"].as_array().unwrap();
    assert_eq!(journals.len(), 1);
    assert_eq!(journals[0]["journal"], "Achats");
}

// ============================================================
// AC #11 + #31 — Default period = full fiscal year, period in response
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn default_period_uses_fiscal_year_full_range_all_endpoints(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_h", Role::Comptable).await;
    let app = spawn_app(pool).await;

    for endpoint in &[
        "balance-sheet",
        "income-statement",
        "trial-balance",
        "journals",
    ] {
        let resp = app
            .client
            .get(app.url(&format!(
                "/api/v1/reports/{endpoint}?fiscalYearId={}",
                ctx.fy_id
            )))
            .bearer_auth(&ctx.jwt)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "endpoint: {endpoint}");
        let body: Value = resp.json().await.unwrap();
        assert_eq!(
            body["period"]["fiscalYearId"], ctx.fy_id,
            "endpoint: {endpoint}"
        );
        assert_eq!(
            body["period"]["startDate"], "2026-07-01",
            "endpoint: {endpoint}"
        );
        assert_eq!(
            body["period"]["endDate"], "2027-06-30",
            "endpoint: {endpoint}"
        );
    }
}

// ============================================================
// AC #12 — Partial period excludes outside entries
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn partial_period_excludes_outside_entries(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_i", Role::Comptable).await;
    let app = spawn_app(pool).await;

    // Période 2026-08-01 → 2026-12-31 : exclut E3 (2027-03-15)
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/journals?fiscalYearId={}&periodStart=2026-08-01&periodEnd=2026-12-31",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let od = body["journals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["journal"] == "OD")
        .unwrap();
    assert_eq!(
        od["entries"].as_array().unwrap().len(),
        0,
        "E3 OD 2027-03-15 doit être exclu de la période [2026-08-01;2026-12-31]"
    );
}

// ============================================================
// AC #13 — Period out of FY returns 400 with 4 fields details
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn period_end_out_of_fy_returns_400_with_four_details_fields(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_j", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}&periodEnd=2028-01-15",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "REPORT_PERIOD_OUT_OF_FISCAL_YEAR");
    let details = &body["error"]["details"];
    assert!(details["fyStart"].is_string());
    assert!(details["fyEnd"].is_string());
    assert!(details["requestedStart"].is_string());
    assert!(details["requestedEnd"].is_string());
    assert_eq!(details["requestedEnd"], "2028-01-15");
}

// ============================================================
// AC #15 — Multi-fiscal-years isolation
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_fiscal_years_isolation(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_k", Role::Comptable).await;

    // Créer fy2 calendrier 2025
    let fy2_id = create_fy(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "FY2025",
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        NaiveDate::from_ymd_opt(2025, 6, 30).unwrap(),
    )
    .await;

    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/trial-balance?fiscalYearId={fy2_id}"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    // fy2 sans écritures → balanced=true et toutes les rows ont balance=0
    assert_eq!(body["balanced"], true);
    let rows = body["rows"].as_array().unwrap();
    for r in rows {
        let bal: Decimal = r["balance"].as_str().unwrap().parse().unwrap();
        assert_eq!(
            bal,
            Decimal::ZERO,
            "fy2 row {} doit avoir balance=0",
            r["accountNumber"]
        );
    }
}

// ============================================================
// AC #16 — Cross-tenant fiscal year returns 404
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cross_tenant_fiscal_year_returns_404(pool: MySqlPool) {
    let ctx_a = setup_full(&pool, "co_l_a", Role::Comptable).await;
    let ctx_b = setup_full(&pool, "co_l_b", Role::Comptable).await;
    let app = spawn_app(pool).await;

    // User A tente d'accéder à fy de B
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx_b.fy_id
        )))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "FISCAL_YEAR_NOT_FOUND");
}

// ============================================================
// AC #19 — fiscalYearId missing returns 400
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_id_missing_returns_400(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_m", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/balance-sheet"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    // Pass 3 BH3-12 : Axum Query rejection default = text/plain 400
    assert_eq!(resp.status(), 400);
}

// ============================================================
// AC #20-bis — fiscalYearId <= 0 returns 400 JSON VALIDATION_ERROR
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_id_zero_or_negative_returns_400(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_n", Role::Comptable).await;
    let app = spawn_app(pool).await;

    for value in &["0", "-1"] {
        let resp = app
            .client
            .get(app.url(&format!(
                "/api/v1/reports/balance-sheet?fiscalYearId={value}"
            )))
            .bearer_auth(&ctx.jwt)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400, "value: {value}");
        let body: Value = resp.json().await.unwrap();
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "value: {value}");
    }
}

// ============================================================
// AC #23 + #32 — Consultation role can read reports
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn consultation_role_can_read_reports(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_o", Role::Consultation).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
}

// ============================================================
// AC #24 — Unauthenticated returns 401
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unauthenticated_returns_401(pool: MySqlPool) {
    let _ctx = setup_full(&pool, "co_p", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/balance-sheet?fiscalYearId=1"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// ============================================================
// AC #25 — Audit emitted on success with sentinel entity_id
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn report_generated_audit_emitted_on_success(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_q", Role::Comptable).await;
    let pool_clone = pool.clone();
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Vérifier audit row + details_json content (Pass 1 code review patch P15 —
    // AC #25 exige `details_json = { report_type, fiscal_year_id, period_start,
    // period_end, journal_filter }`. Auparavant seuls user/action/entity_* étaient
    // assertés → faux-vert si une régression renommait les clés JSON.)
    //
    // **Migration Story 9-5-2 (Epic 9.5)** : clés JSON migrées camelCase →
    // snake_case (cohérent convention §audit_log JSON keys documentée au-dessus
    // de `emit_report_audit` dans `crates/kesh-api/src/routes/reports.rs`).
    //
    // Colonne `details_json` est de type `JSON` côté MariaDB (stockée comme blob
    // binaire) → fetch en `Vec<u8>` puis parse UTF-8 + JSON.
    let row: (i64, String, String, i64, Option<Vec<u8>>) = sqlx::query_as(
        "SELECT user_id, action, entity_type, entity_id, details_json FROM audit_log \
         WHERE user_id = ? AND action = 'report.generated' \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(ctx.user_id)
    .fetch_one(&pool_clone)
    .await
    .unwrap();
    assert_eq!(row.0, ctx.user_id);
    assert_eq!(row.1, "report.generated");
    assert_eq!(row.2, "report");
    assert_eq!(row.3, 0, "entity_id doit être AUDIT_ENTITY_ID_NONE (0)");

    let details_bytes = row.4.expect("details_json doit être non-NULL");
    let details: Value =
        serde_json::from_slice(&details_bytes).expect("details_json doit être JSON valide");
    assert_eq!(
        details["report_type"], "balance-sheet",
        "AC #25 report_type"
    );
    assert_eq!(
        details["fiscal_year_id"], ctx.fy_id,
        "AC #25 fiscal_year_id"
    );
    assert!(
        details.get("period_start").is_some(),
        "AC #25 period_start présent (peut être null)"
    );
    assert!(
        details.get("period_end").is_some(),
        "AC #25 period_end présent (peut être null)"
    );
    assert!(
        details.get("journal_filter").is_some(),
        "AC #25 journal_filter présent (peut être null)"
    );
}

// ============================================================
// AC #26 — No audit on 400/404
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn report_generated_audit_not_emitted_on_400(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_r", Role::Comptable).await;
    let pool_clone = pool.clone();
    let app = spawn_app(pool).await;

    // Période hors fy → 400
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}&periodEnd=2099-01-01",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE user_id = ? AND action = 'report.generated'",
    )
    .bind(ctx.user_id)
    .fetch_one(&pool_clone)
    .await
    .unwrap();
    assert_eq!(count, 0, "Aucun audit ne doit être émis sur 400");
}

// ============================================================
// AC #18 — Audit scoped via JOIN users
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_log_scoped_to_company_via_user_join(pool: MySqlPool) {
    let ctx_a = setup_full(&pool, "co_s_a", Role::Comptable).await;
    let ctx_b = setup_full(&pool, "co_s_b", Role::Comptable).await;
    let pool_clone = pool.clone();
    let app = spawn_app(pool).await;

    // User A consulte rapport
    app.client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx_a.fy_id
        )))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();

    // Query JOIN users sur company A
    let count_a: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log al \
         JOIN users u ON al.user_id = u.id \
         WHERE al.action = 'report.generated' AND u.company_id = ?",
    )
    .bind(ctx_a.company_id)
    .fetch_one(&pool_clone)
    .await
    .unwrap();
    assert!(count_a >= 1);

    // Query JOIN users sur company B = 0
    let count_b: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log al \
         JOIN users u ON al.user_id = u.id \
         WHERE al.action = 'report.generated' AND u.company_id = ?",
    )
    .bind(ctx_b.company_id)
    .fetch_one(&pool_clone)
    .await
    .unwrap();
    assert_eq!(count_b, 0, "Audit ne doit pas être visible cross-tenant");
}

// ============================================================
// AC #14 — Period inversed returns 400 VALIDATION_ERROR
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn period_inversed_returns_400_validation_code(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_t", Role::Comptable).await;
    let app = spawn_app(pool).await;

    // Hack : pour avoir start > end sans tomber dans le check out-of-fy d'abord,
    // il faut que les 2 dates soient dans le fy mais inversées.
    // FY = 2026-07-01 → 2027-06-30. Test : start=2027-03-01, end=2026-09-01.
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}&periodStart=2027-03-01&periodEnd=2026-09-01",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

// ============================================================
// Cross-tenant aggregation filter (AC #17 implicite)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cross_tenant_aggregation_filtered_by_company(pool: MySqlPool) {
    let ctx_a = setup_full(&pool, "co_u_a", Role::Comptable).await;
    let _ctx_b = setup_full(&pool, "co_u_b", Role::Comptable).await;
    let app = spawn_app(pool).await;

    // User A obtient trial_balance pour son fy
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/trial-balance?fiscalYearId={}",
            ctx_a.fy_id
        )))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let rows = body["rows"].as_array().unwrap();
    // Aucun row ne doit avoir un accountId qui n'existe pas chez ctx_a
    let expected_account_ids = [
        ctx_a.acc_1000_asset,
        ctx_a.acc_2000_liab,
        ctx_a.acc_3000_capital,
        ctx_a.acc_4000_revenue,
        ctx_a.acc_5000_expense,
        ctx_a.acc_1090_archived,
    ];
    for r in rows {
        let aid = r["accountId"].as_i64().unwrap();
        assert!(
            expected_account_ids.contains(&aid),
            "Found cross-tenant account id: {aid}"
        );
    }
}

// ============================================================
// AC #6 — Archived account WITHOUT entries excluded
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trial_balance_excludes_archived_without_entries(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_w", Role::Comptable).await;
    // Créer un compte archivé sans écriture
    let archived_no_entries = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "1099",
        "Compte archivé sans entrée",
        AccountType::Asset,
    )
    .await;
    archive_acc(&pool, archived_no_entries, ctx.user_id).await;

    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/trial-balance?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let rows = body["rows"].as_array().unwrap();
    let found = rows
        .iter()
        .any(|r| r["accountId"].as_i64() == Some(archived_no_entries));
    assert!(!found, "compte 1099 archivé sans écriture doit être exclu");
}

// ============================================================
// AC #9 — Journals orders entries chronologically
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn journals_orders_entries_chronologically(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_x", Role::Comptable).await;
    // Ajouter 2 écritures Achats avec dates inverses
    post_entry(
        &pool,
        ctx.user_id,
        ctx.fy_id,
        ctx.company_id,
        NaiveDate::from_ymd_opt(2026, 11, 20).unwrap(),
        Journal::Achats,
        "Achat tardif",
        ctx.acc_5000_expense,
        ctx.acc_2000_liab,
        dec!(100.00),
    )
    .await;
    post_entry(
        &pool,
        ctx.user_id,
        ctx.fy_id,
        ctx.company_id,
        NaiveDate::from_ymd_opt(2026, 8, 1).unwrap(),
        Journal::Achats,
        "Achat précoce",
        ctx.acc_5000_expense,
        ctx.acc_2000_liab,
        dec!(200.00),
    )
    .await;

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/journals?fiscalYearId={}&journal=Achats",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let achats = &body["journals"][0];
    let entries = achats["entries"].as_array().unwrap();
    let dates: Vec<&str> = entries
        .iter()
        .map(|e| e["entryDate"].as_str().unwrap())
        .collect();
    let mut sorted = dates.clone();
    sorted.sort();
    assert_eq!(
        dates, sorted,
        "Achats entries doivent être triés ASC par date"
    );
}

// ============================================================
// AC #20 — fiscalYearId malformé (parse error) returns 400
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_id_malformed_returns_400(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_y", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/balance-sheet?fiscalYearId=abc"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    // Pass 3 BH3-12 : Axum Query rejection = text/plain 400
    assert_eq!(resp.status(), 400);
}

// ============================================================
// AC #21 — Date malformée returns 400
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn date_malformed_returns_400(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_z", Role::Comptable).await;
    let app = spawn_app(pool).await;

    for date in &["2026/01/15", "2026-02-30"] {
        let resp = app
            .client
            .get(app.url(&format!(
                "/api/v1/reports/balance-sheet?fiscalYearId={}&periodStart={date}",
                ctx.fy_id
            )))
            .bearer_auth(&ctx.jwt)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400, "date: {date}");
    }
}

// ============================================================
// AC #22 — Journal enum invalide returns 400
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn journal_enum_invalid_returns_400(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_aa", Role::Comptable).await;
    let app = spawn_app(pool).await;

    for journal in &["Salaires", "achats"] {
        let resp = app
            .client
            .get(app.url(&format!(
                "/api/v1/reports/journals?fiscalYearId={}&journal={journal}",
                ctx.fy_id
            )))
            .bearer_auth(&ctx.jwt)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400, "journal: {journal}");
    }
}

// ============================================================
// Story 14-1 — Bilan cumulatif : periodStart SANS EFFET + équation tient
// (supersède l'ancien `balance_sheet_empty_period_returns_zero_totals_equation_holds`,
//  dont la prémisse « fenêtre intra-exercice → totaux nuls » contredit le report
//  à-nouveau virtuel — cf. AC-A / AC-I)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn balance_sheet_cumulative_ignores_period_start_equation_holds(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_bb", Role::Comptable).await;
    let app = spawn_app(pool).await;

    // Date d'arrêté 2026-10-01 : seule E1 (2026-09-15, charge 5000 / dette 2000 = 1000)
    // est <= arrêté. E2 (2026-12-31) et E3 (2027-03-15) sont après. Cumulatif attendu :
    // - actifs : aucun (E1 ne touche pas d'actif) → 0
    // - passifs : 2000 crédit 1000 → total_liabilities 1000
    // - retained_earnings : aucun exercice antérieur (fy_start 2026-07-01) → 0
    // - equity_result : P&L [2026-07-01, 2026-10-01] = 0 produits - 1000 charges = -1000
    // - équation : 0 == 1000 + 0 + (-1000) ✓
    let fetch = |period_start: Option<&str>| {
        let ctx = &ctx;
        let app = &app;
        let qs = match period_start {
            Some(s) => format!(
                "fiscalYearId={}&periodStart={s}&periodEnd=2026-10-01",
                ctx.fy_id
            ),
            None => format!("fiscalYearId={}&periodEnd=2026-10-01", ctx.fy_id),
        };
        async move {
            let resp = app
                .client
                .get(app.url(&format!("/api/v1/reports/balance-sheet?{qs}")))
                .bearer_auth(&ctx.jwt)
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status(), 200);
            resp.json::<Value>().await.unwrap()
        }
    };

    // (a) sans periodStart (défaut = fy_start)
    let body = fetch(None).await;
    let assets = body["assets"].as_array().unwrap();
    let liabilities = body["liabilities"].as_array().unwrap();
    assert_eq!(assets.len(), 0, "aucun actif <= 2026-10-01");
    assert_eq!(liabilities.len(), 1, "passif 2000 cumulé");
    assert_eq!(body["equationHolds"], true);
    let total_assets: Decimal = body["totalAssets"].as_str().unwrap().parse().unwrap();
    let total_liab: Decimal = body["totalLiabilities"].as_str().unwrap().parse().unwrap();
    let retained: Decimal = body["retainedEarnings"].as_str().unwrap().parse().unwrap();
    let equity_result: Decimal = body["equityResult"].as_str().unwrap().parse().unwrap();
    assert_eq!(total_assets, Decimal::ZERO);
    assert_eq!(total_liab, dec!(1000));
    assert_eq!(retained, Decimal::ZERO);
    assert_eq!(equity_result, dec!(-1000));

    // (b) periodStart mi-exercice → corps IDENTIQUE (period_start sans effet, AC-A)
    let body_mid = fetch(Some("2026-08-01")).await;
    assert_eq!(
        body_mid["totalAssets"], body["totalAssets"],
        "periodStart ne doit pas déplacer les totaux"
    );
    assert_eq!(body_mid["totalLiabilities"], body["totalLiabilities"]);
    assert_eq!(body_mid["retainedEarnings"], body["retainedEarnings"]);
    assert_eq!(body_mid["equityResult"], body["equityResult"]);
}

// ============================================================
// Story 14-1 — E2E : 2 exercices (N avec activité, N+1 vide) → bilan N+1
// non nul + équilibré (report à-nouveau virtuel, AC-C/E)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn balance_sheet_next_year_reflects_prior_closing_balances(pool: MySqlPool) {
    let company_id = create_company(&pool, "co_cf").await;
    let user_id = create_user(&pool, "co_cf_user", Role::Comptable, company_id).await;
    let fy2025 = create_fy(
        &pool,
        user_id,
        company_id,
        "FY2025",
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
    )
    .await;
    let fy2026 = create_fy(
        &pool,
        user_id,
        company_id,
        "FY2026",
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
    )
    .await;
    let asset = create_acc(
        &pool,
        user_id,
        company_id,
        "1000",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let liab = create_acc(
        &pool,
        user_id,
        company_id,
        "2000",
        "Dettes",
        AccountType::Liability,
    )
    .await;
    let revenue = create_acc(
        &pool,
        user_id,
        company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
    )
    .await;

    // FY2025 : actif 10 000 / dette 10 000
    post_entry(
        &pool,
        user_id,
        fy2025,
        company_id,
        NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(),
        Journal::OD,
        "Dette initiale",
        asset,
        liab,
        dec!(10000.00),
    )
    .await;
    // FY2025 : résultat 4 000 (actif +4 000 / produit)
    post_entry(
        &pool,
        user_id,
        fy2025,
        company_id,
        NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
        Journal::Ventes,
        "Vente",
        asset,
        revenue,
        dec!(4000.00),
    )
    .await;

    let jwt = forge_jwt(user_id, role_str(Role::Comptable), company_id);
    let app = spawn_app(pool).await;

    // Bilan FY2026 SANS aucune écriture 2026 → non nul + équilibré, reflète clôture N
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={fy2026}"
        )))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();

    let assets = body["assets"].as_array().unwrap();
    assert!(!assets.is_empty(), "bilan N+1 non nul (soldes reportés)");
    let total_assets: Decimal = body["totalAssets"].as_str().unwrap().parse().unwrap();
    let total_liab: Decimal = body["totalLiabilities"].as_str().unwrap().parse().unwrap();
    let retained: Decimal = body["retainedEarnings"].as_str().unwrap().parse().unwrap();
    let equity_result: Decimal = body["equityResult"].as_str().unwrap().parse().unwrap();
    assert_eq!(total_assets, dec!(14000), "10000 + 4000 cumulés");
    assert_eq!(total_liab, dec!(10000));
    assert_eq!(retained, dec!(4000), "résultat reporté de FY2025");
    assert_eq!(equity_result, Decimal::ZERO, "aucune activité 2026");
    assert_eq!(body["equationHolds"], true, "14000 == 10000 + 4000 + 0");

    // Correctif fix-bilan-resultat-reporte : report calculé NON nul → la ligne calculée
    // reste dans l'export CSV (elle signale un report à passer). Export **à plat**
    // (`detailLevel=flat`) : la ligne attendue est celle du CSV à plat, que l'export par
    // l'API ne rend plus sans paramètre (présentation de l'écran par défaut).
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet/export?format=csv&detailLevel=flat&fiscalYearId={fy2026}"
        )))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let csv = resp.text().await.unwrap();
    assert!(
        csv.contains("CapitauxPropres;;Résultat reporté (calculé);4000.00"),
        "{csv}"
    );
}

// ============================================================
// AC #10 — Journal line ordering preserved
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn journals_preserves_line_order(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_v", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/journals?fiscalYearId={}&journal=Achats",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let achats = &body["journals"][0];
    let entries = achats["entries"].as_array().unwrap();
    if !entries.is_empty() {
        let lines = entries[0]["lines"].as_array().unwrap();
        let orders: Vec<i64> = lines
            .iter()
            .map(|l| l["lineOrder"].as_i64().unwrap())
            .collect();
        let mut sorted = orders.clone();
        sorted.sort();
        assert_eq!(orders, sorted);
    }
}

// ============================================================
// Story 21-7 — Balance âgée débiteurs (aged receivables)
// RBAC : vue tous rôles (D-7b) ; export CSV Comptable+ (D24) ; scoping.
// ============================================================

/// Configure les réglages facturation (comptes par défaut) puis crée et VALIDE
/// une facture cliente échue (poste ouvert). Retourne le nom du contact.
async fn seed_open_invoice_for(pool: &MySqlPool, ctx: &Ctx, contact_name: &str) -> String {
    use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
    use kesh_db::entities::{NewInvoice, NewInvoiceLine};
    use kesh_db::repositories::{contacts, invoices};

    sqlx::query(
        "INSERT INTO company_invoice_settings \
         (company_id, default_receivable_account_id, default_revenue_account_id, \
          default_vat_payable_account_id, default_vat_recoverable_account_id, default_sales_journal) \
         VALUES (?, ?, ?, ?, ?, 'Ventes')",
    )
    .bind(ctx.company_id)
    .bind(ctx.acc_1000_asset)
    .bind(ctx.acc_4000_revenue)
    .bind(ctx.acc_2000_liab)
    .bind(ctx.acc_1000_asset)
    .execute(pool)
    .await
    .unwrap();
    // Story tva1-2a (#395) : la validation contrôle les taux à la date ; une
    // société montée à la main reçoit les quatre taux 2024, comme à l'onboarding.
    kesh_db::repositories::vat_rates::seed_default_swiss_rates(pool, ctx.company_id)
        .await
        .unwrap();

    let contact_id = contacts::create(
        pool,
        Acteur::utilisateur(ctx.user_id),
        NewContact {
            vat_number: None,
            company_id: ctx.company_id,
            contact_type: ContactType::Entreprise,
            name: contact_name.into(),
            first_name: None,
            last_name: None,
            is_client: true,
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
        },
    )
    .await
    .unwrap()
    .id;

    // Échéance dans la FY (2026-07-01..2027-06-30), échue avant aujourd'hui.
    let date = NaiveDate::from_ymd_opt(2026, 7, 5).unwrap();
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(ctx.user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: ctx.company_id,
            contact_id,
            date,
            due_date: Some(date),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(500),
                vat_rate: Decimal::ZERO,
            }],
        },
    )
    .await
    .unwrap();
    invoices::validate_invoice(
        pool,
        ctx.company_id,
        inv.id,
        Acteur::utilisateur(ctx.user_id),
    )
    .await
    .unwrap();

    contact_name.to_string()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_receivables_view_allowed_for_consultation(pool: MySqlPool) {
    // Vue tous rôles (D-7b) : un Consultation peut consulter la balance âgée.
    let ctx = setup_full(&pool, "aged_consult", Role::Consultation).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "vue balance âgée = tous rôles");
    let body: Value = resp.json().await.unwrap();
    assert!(body["rows"].is_array());
    assert!(body["totals"]["total"].is_string());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_receivables_export_forbidden_for_consultation(pool: MySqlPool) {
    // Export CSV = Comptable+ (D24) : un Consultation reçoit 403.
    let ctx = setup_full(&pool, "aged_exp_403", Role::Consultation).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables/export?format=csv"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403, "export réservé Comptable+");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_receivables_export_ok_for_comptable(pool: MySqlPool) {
    let ctx = setup_full(&pool, "aged_exp_ok", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables/export?format=csv"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let ct = resp
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        ct.starts_with("text/csv"),
        "content-type text/csv, got {ct}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_receivables_export_ok_for_admin(pool: MySqlPool) {
    // D24 : l'export est Comptable+ → Admin (rôle supérieur) l'obtient aussi.
    let ctx = setup_full(&pool, "aged_exp_admin", Role::Admin).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables/export?format=csv"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let ct = resp
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        ct.starts_with("text/csv"),
        "content-type text/csv, got {ct}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_receivables_export_rejects_pdf(pool: MySqlPool) {
    // 21-7 : CSV only. Un format pdf/autre → 400.
    let ctx = setup_full(&pool, "aged_pdf", Role::Comptable).await;
    let app = spawn_app(pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables/export?format=pdf"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "seul csv est supporté");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_receivables_scoped_per_company(pool: MySqlPool) {
    // Isolation cross-tenant : le poste ouvert de A n'apparaît pas dans le
    // rapport de B (company_id vient du JWT — AC19). Réponse 200 + rows scopées.
    let ctx_a = setup_full(&pool, "aged_co_a", Role::Comptable).await;
    let ctx_b = setup_full(&pool, "aged_co_b", Role::Comptable).await;
    let contact_a = seed_open_invoice_for(&pool, &ctx_a, "Client A SA").await;
    let app = spawn_app(pool).await;

    // Rapport de A : contient Client A SA.
    let resp_a = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables"))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp_a.status(), 200);
    let body_a: Value = resp_a.json().await.unwrap();
    let rows_a = body_a["rows"].as_array().unwrap();
    assert_eq!(rows_a.len(), 1);
    assert_eq!(rows_a[0]["contactName"], contact_a);

    // Rapport de B : vide (ne voit pas le poste ouvert de A).
    let resp_b = app
        .client
        .get(app.url("/api/v1/reports/aged-receivables"))
        .bearer_auth(&ctx_b.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp_b.status(), 200);
    let body_b: Value = resp_b.json().await.unwrap();
    assert!(
        body_b["rows"].as_array().unwrap().is_empty(),
        "B ne doit pas voir les postes ouverts de A"
    );
}

// ============================================================
// Story 24-5 (#375) — les comptes de clôture n'accueillent plus d'écriture
// ============================================================

/// **Les DEUX surfaces du défaut**, et c'est le point que l'issue ne nomme qu'à
/// moitié.
///
/// Un solde sur un compte de la classe 9 — typé `Expense` et resté imputable —
/// entre à la fois dans le **compte de résultat** (`income_statement`, qui
/// sélectionne sur `account_type`) et dans le **report à nouveau du bilan**
/// (`fetch_retained_earnings`, qui filtre `account_type IN ('Revenue','Expense')`).
///
/// ⚠️ Ce test ne monte pas la migration — les tests montent le squash — il
/// **démontre la surface** que la migration ferme en amont, côté plan livré.
/// C'est ce qui justifie l'AC 12 : *un test écrit contre le seul compte de
/// résultat laisserait la seconde surface non vérifiée*, et c'est elle qui touche
/// l'état qu'un réviseur ouvre en premier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn closing_account_balance_reaches_both_report_surfaces(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_24_5_surfaces", Role::Comptable).await;

    // Un compte de clôture tel que le plan le livrait AVANT cette story :
    // feuille, sans rôle, typé Expense — donc imputable.
    let acc_9000 = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "9000",
        "Bilan d'ouverture",
        AccountType::Expense,
    )
    .await;

    // L'à-nouveau que passe un migrant : 9000 au débit.
    post_entry(
        &pool,
        ctx.user_id,
        ctx.fy_id,
        ctx.company_id,
        NaiveDate::from_ymd_opt(2026, 9, 15).unwrap(),
        Journal::OD,
        "A-nouveau passe par le 9000",
        acc_9000,
        ctx.acc_2000_liab,
        dec!(40000),
    )
    .await;

    let app = spawn_app(pool).await;

    // Surface 1 — le compte de résultat.
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/income-statement?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let expenses = body["expenses"].as_array().expect("expenses");
    let ligne_9000 = expenses
        .iter()
        .find(|a| a["accountNumber"] == "9000")
        .expect(
            "le 9000 DOIT apparaitre en charges — c'est le defaut que la story ferme ; \
             s'il n'y est pas, ce test ne demontre plus rien",
        );
    let solde_9000: Decimal = ligne_9000["balance"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        solde_9000,
        dec!(40000),
        "comparaison en Decimal et non en chaine : le serveur rend 40000.0000, \
         et une egalite textuelle casserait au premier changement d'echelle"
    );

    // Surface 2 — le report à nouveau du bilan, celle que l'issue ne nomme pas.
    // `fetch_retained_earnings` est privée : elle ne s'observe qu'au travers du
    // rapport rendu.
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let equity_result: Decimal = body["equityResult"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        equity_result,
        dec!(-40500),
        "equityResult = produits 500 - charges (1000 + 40000) : les 40 000 du 9000 \
         faussent AUSSI le bilan, pas seulement le compte de resultat"
    );
}

/// **La garde qui ferme le chemin**, et elle existe déjà (Story 14-3b).
///
/// Une fois le compte non imputable — ce que le plan livré et le backfill
/// produisent —, la création d'écriture est refusée. Le code de ce refus a
/// changé **délibérément** à la Story 15-5a (#429, choix C3) :
/// `ACCOUNT_NOT_POSTABLE`, qui nomme le compte, au lieu de
/// `INACTIVE_OR_INVALID_ACCOUNTS`, « archivés ou invalides », faux pour ce motif.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn posting_to_a_closed_closing_account_is_refused(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_24_5_refus", Role::Comptable).await;

    let acc_9000 = accounts::create(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        NewAccount {
            company_id: ctx.company_id,
            number: "9000".into(),
            name: "Bilan d'ouverture".into(),
            account_type: AccountType::Expense,
            parent_id: None,
            role: None,
            postable: false, // l'etat que produit le plan livre + le backfill
            currency: None,
            own_fx_accounts: None,
            mirror_account_id: None,
            default_vat_code_id: None,
        },
    )
    .await
    .unwrap()
    .id;

    let app = spawn_app(pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/journal-entries"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "entryDate": "2026-09-15",
            "journal": "OD",
            "description": "A-nouveau refuse",
            "lines": [
                { "accountId": acc_9000, "debit": "40000.00", "credit": "0.00" },
                { "accountId": ctx.acc_2000_liab, "debit": "0.00", "credit": "40000.00" },
            ],
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(
        resp.status(),
        400,
        "poster sur un compte de cloture doit etre refuse par la garde de la 14-3b"
    );

    // Le code d'erreur est asserté AUTANT que le statut : sans cette assertion,
    // un refus survenant pour une AUTRE raison — toujours en 400 — passerait pour
    // la garde qu'on croit mesurer.
    //
    // ⚠️ Le MESSAGE n'est délibérément pas asserté ici : il change avec la
    // locale, et ce montage n'initialise pas l'i18n des erreurs. C'est le patron
    // du fichier ; le message (singulier, pluriel) est éprouvé de bout en bout
    // par `opening_balances_e2e.rs`, qui l'initialise (Story 15-5a).
    //
    // Story 15-5a (#429) — réécrit à dessein : le code neuf est délibéré (C3) ;
    // le détail nomme le compte refusé.
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "ACCOUNT_NOT_POSTABLE",
        "le refus de la garde 14-3b porte son vrai nom depuis la Story 15-5a"
    );
    assert_eq!(
        body["error"]["details"]["rejected"],
        serde_json::json!([{ "accountId": acc_9000, "accountNumber": "9000" }])
    );
}

/// **AC 11 — la moitié « réparable » de la décision D6.**
///
/// L'utilisateur peut rouvrir d'un `PUT` un compte que le backfill a fermé :
/// `effective_postable` ne force `false` que pour un parent ou le rôle
/// `CurrentYearResult`, jamais pour un numéro.
///
/// ⛔ **Sans ce test, le seul geste qui rend l'exemption de D6 acceptable ne
/// serait exercé par rien** — et D6 pourrait devenir faux sans que rien ne
/// rougisse. C'est le mode d'échec du test muet appliqué à la justification d'un
/// arbitrage.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_closed_closing_account_can_be_reopened_by_its_owner(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_24_5_reouverture", Role::Comptable).await;

    let compte = accounts::create(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        NewAccount {
            company_id: ctx.company_id,
            number: "9000".into(),
            name: "Bilan d'ouverture".into(),
            account_type: AccountType::Expense,
            parent_id: None,
            role: None,
            postable: false,
            currency: None,
            own_fx_accounts: None,
            mirror_account_id: None,
            default_vat_code_id: None,
        },
    )
    .await
    .unwrap();

    let app = spawn_app(pool).await;

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/accounts/{}", compte.id)))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "name": "Bilan d'ouverture",
            "accountType": "Expense",
            "role": null,
            "postable": true,
            "version": compte.version,
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200, "la reouverture doit aboutir");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["postable"], true,
        "le compte doit etre effectivement rouvert — c'est ce qui rend l'ecrasement \
         de D6 reparable, et donc la decision defendable"
    );
}

// ============================================================
// Story 46-1 — rapports par groupes de comptes (arbre `parent_id`)
// ============================================================

/// Le jeu PME de la Story 46-1 (`support/jeu_pme.rs`) : société, utilisateur
/// Comptable et exercices 2025 et 2026 créés ici, puis peuplés par le module
/// partagé avec `reports_export_e2e.rs` (Story 46-3).
async fn jeu_pme(pool: &MySqlPool) -> JeuPme {
    let company_id = create_company(pool, "Société PME 46-1").await;
    let user_id = create_user(pool, "pme_46_1", Role::Comptable, company_id).await;
    let d = |a, m, j| NaiveDate::from_ymd_opt(a, m, j).unwrap();
    let fy_2025 = create_fy(
        pool,
        user_id,
        company_id,
        "2025",
        d(2025, 1, 1),
        d(2025, 12, 31),
    )
    .await;
    let fy_2026 = create_fy(
        pool,
        user_id,
        company_id,
        "2026",
        d(2026, 1, 1),
        d(2026, 12, 31),
    )
    .await;
    let jwt = forge_jwt(user_id, role_str(Role::Comptable), company_id);
    commun_pme::peupler(pool, company_id, user_id, fy_2025, fy_2026, jwt).await
}

/// Chemin d'une fixture JSON de la Story 46-1.
fn fixture_46_1(nom: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/rapports-groupes")
        .join(nom)
}

/// AC-8 (NFR-46-1) — sans `detailLevel`, le corps JSON du bilan et du compte
/// de résultat est **identique à l'octet** à celui du commit de base de la
/// Story 46-1 (`4c498494`), écrit dans `tests/fixtures/rapports-groupes/`
/// avant toute modification du code. `KESH_ECRIRE_FIXTURES_46_1=1` les
/// réécrit — à ne faire qu'au commit de base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rapports_sans_parametre_identiques_a_la_fixture_de_base(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let ecrire = std::env::var("KESH_ECRIRE_FIXTURES_46_1").as_deref() == Ok("1");
    for (route, nom) in [("balance-sheet", "bilan"), ("income-statement", "resultat")] {
        for (fy, annee) in [(jeu.fy_2025, 2025), (jeu.fy_2026, 2026)] {
            let resp = app
                .client
                .get(app.url(&format!("/api/v1/reports/{route}?fiscalYearId={fy}")))
                .bearer_auth(&jeu.jwt)
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status(), 200, "{route} {annee}");
            let corps = resp.text().await.unwrap();
            let chemin = fixture_46_1(&format!("{nom}-{annee}.json"));
            if ecrire {
                std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
                std::fs::write(&chemin, &corps).unwrap();
            }
            let attendu = std::fs::read_to_string(&chemin)
                .unwrap_or_else(|e| panic!("fixture {} illisible : {e}", chemin.display()));
            assert_eq!(
                corps, attendu,
                "{route} {annee} sans paramètre : le JSON a changé (NFR-46-1)"
            );
            assert!(!corps.contains("grouping") && !corps.contains("groupedRows"));
        }
    }
}

/// Story 46-6a, AC-5 (NFR-46-1) — sans `detailLevel`, le corps JSON de la
/// balance est **identique à l'octet** à celui du commit de base de la Story
/// 46-6a, écrit dans `tests/fixtures/rapports-groupes/balance-{année}.json`
/// avant toute modification du code (jeu PME : un compte en dollars, deux
/// exercices). `KESH_ECRIRE_FIXTURES_46_6A=1` les réécrit — à ne faire qu'au
/// commit de base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn balance_sans_parametre_identique_a_la_fixture_de_base(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let ecrire = std::env::var("KESH_ECRIRE_FIXTURES_46_6A").as_deref() == Ok("1");
    for (fy, annee) in [(jeu.fy_2025, 2025), (jeu.fy_2026, 2026)] {
        let resp = get_pme(&app, &jeu, "trial-balance", fy, "").await;
        assert_eq!(resp.status(), 200, "balance {annee}");
        let corps = resp.text().await.unwrap();
        let chemin = fixture_46_1(&format!("balance-{annee}.json"));
        if ecrire {
            std::fs::write(&chemin, &corps).unwrap();
        }
        let attendu = std::fs::read_to_string(&chemin)
            .unwrap_or_else(|e| panic!("fixture {} illisible : {e}", chemin.display()));
        assert_eq!(
            corps, attendu,
            "balance {annee} sans paramètre : le JSON a changé (NFR-46-1)"
        );
        assert!(!corps.contains("grouping") && !corps.contains("groupedRows"));
    }
}

/// Story 46-8, AC-3 (revue P1, LOW-6) — `detailLevel=flat` aux **routes
/// JSON** : le corps du bilan, du compte de résultat et de la balance est
/// identique à l'octet aux fixtures de base (celles du rendu sans paramètre,
/// tests ci-dessus), sans `grouping` ni `groupedRows`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn routes_json_a_plat_identiques_a_la_fixture_de_base(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    for (route, nom) in [
        ("balance-sheet", "bilan"),
        ("income-statement", "resultat"),
        ("trial-balance", "balance"),
    ] {
        for (fy, annee) in [(jeu.fy_2025, 2025), (jeu.fy_2026, 2026)] {
            let resp = get_pme(&app, &jeu, route, fy, "&detailLevel=flat").await;
            assert_eq!(resp.status(), 200, "{route} {annee}");
            let corps = resp.text().await.unwrap();
            let chemin = fixture_46_1(&format!("{nom}-{annee}.json"));
            let attendu = std::fs::read_to_string(&chemin)
                .unwrap_or_else(|e| panic!("fixture {} illisible : {e}", chemin.display()));
            assert_eq!(
                corps, attendu,
                "{route} {annee} avec detailLevel=flat : le JSON diffère de celui sans paramètre"
            );
            assert!(!corps.contains("grouping") && !corps.contains("groupedRows"));
        }
    }
}

/// GET d'un rapport du jeu PME, avec la requête `suite` après `fiscalYearId`.
async fn get_pme(
    app: &TestApp,
    jeu: &JeuPme,
    route: &str,
    fy: i64,
    suite: &str,
) -> reqwest::Response {
    app.client
        .get(app.url(&format!("/api/v1/reports/{route}?fiscalYearId={fy}{suite}")))
        .bearer_auth(&jeu.jwt)
        .send()
        .await
        .unwrap()
}

/// AC-8 — chaque refus du contrat, sur les deux routes, et sur la balance
/// (Story 46-6a, AC-5) : `400 VALIDATION_ERROR`, message qui nomme le
/// paramètre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn groupes_refus_du_contrat(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let trop: String = (1..=501)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let refus: Vec<(String, &str)> = vec![
        ("&detailLevel=0".into(), "detailLevel"),
        ("&detailLevel=-1".into(), "detailLevel"),
        ("&detailLevel=21".into(), "detailLevel"),
        ("&detailLevel=2.5".into(), "detailLevel"),
        ("&detailLevel=ALL".into(), "detailLevel"),
        ("&detailLevel=".into(), "detailLevel"),
        ("&subtotalPosition=header".into(), "subtotalPosition"),
        ("&open=1".into(), "open"),
        ("&closed=1".into(), "closed"),
        (
            "&detailLevel=2&subtotalPosition=middle".into(),
            "subtotalPosition",
        ),
        ("&detailLevel=2&open=1,a".into(), "open"),
        ("&detailLevel=2&closed=".into(), "closed"),
        ("&detailLevel=2&open=7&closed=3,7".into(), "closed"),
        (format!("&detailLevel=2&open={trop}"), "open"),
        (format!("&detailLevel=all&closed={trop}"), "closed"),
    ];
    for route in ["balance-sheet", "income-statement", "trial-balance"] {
        for (suite, parametre) in &refus {
            let resp = get_pme(&app, &jeu, route, jeu.fy_2025, suite).await;
            assert_eq!(resp.status(), 400, "{route}{suite}");
            let body: Value = resp.json().await.unwrap();
            assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{route}{suite}");
            let message = body["error"]["message"].as_str().unwrap_or_default();
            assert!(
                message.contains(parametre),
                "{route}{suite} : « {message} »"
            );
        }
    }
}

/// Les lignes `groupedRows.<section>` d'une réponse.
fn lignes_groupees<'a>(corps: &'a Value, section: &str) -> &'a Vec<Value> {
    corps["groupedRows"][section]
        .as_array()
        .unwrap_or_else(|| panic!("groupedRows.{section} absent : {corps}"))
}

/// Somme des `balance` des lignes de profondeur 1, sous-totaux exclus (AC-2).
fn somme_profondeur_1(lignes: &[Value]) -> Decimal {
    lignes
        .iter()
        .filter(|l| l["depth"] == 1 && l["kind"] != "subtotal")
        .map(|l| l["balance"].as_str().unwrap().parse::<Decimal>().unwrap())
        .sum()
}

/// `(kind, numéro, profondeur)` de chaque ligne, pour comparer une section.
fn forme(lignes: &[Value]) -> Vec<(String, String, i64)> {
    lignes
        .iter()
        .map(|l| {
            (
                l["kind"].as_str().unwrap().to_string(),
                l["accountNumber"].as_str().unwrap().to_string(),
                l["depth"].as_i64().unwrap(),
            )
        })
        .collect()
}

fn f(kind: &str, numero: &str, profondeur: i64) -> (String, String, i64) {
    (kind.into(), numero.into(), profondeur)
}

/// Vérifie qu'une réponse groupée garde les champs d'aujourd'hui (identiques à
/// la fixture), que les totaux de section se retrouvent en profondeur 1, et
/// qu'aucun groupe n'apparaît dans deux sections.
fn controler_groupee(corps: &Value, fixture: &str, sections: &[(&str, &str)]) {
    let mut plat = corps.clone();
    let objet = plat.as_object_mut().unwrap();
    objet.remove("grouping");
    objet.remove("groupedRows");
    let attendu: Value =
        serde_json::from_str(&std::fs::read_to_string(fixture_46_1(fixture)).unwrap()).unwrap();
    assert_eq!(
        plat, attendu,
        "les champs d'aujourd'hui doivent rester identiques"
    );
    let mut groupes_vus = std::collections::BTreeSet::new();
    for (section, total) in sections {
        let lignes = lignes_groupees(corps, section);
        let total: Decimal = corps[*total].as_str().unwrap().parse().unwrap();
        assert_eq!(somme_profondeur_1(lignes), total, "section {section}");
        for l in lignes.iter().filter(|l| l["kind"] == "group") {
            assert!(
                groupes_vus.insert(l["accountId"].as_i64().unwrap()),
                "groupe {} dans deux sections",
                l["accountNumber"]
            );
            assert!(l["open"].is_boolean());
        }
    }
}

/// AC-3, AC-4, AC-6, AC-8 — bilan du plan PME au niveau 2 et à `all`, sur deux
/// exercices : `2 Passifs` dissous, `20`/`24` aux dettes, `28` aux fonds
/// propres ; le compte en dollars garde sa devise, son groupe `10` (mêlé de
/// CHF) n'en porte pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bilan_groupe_niveau_2_et_tous(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let sections = [
        ("assets", "totalAssets"),
        ("liabilities", "totalLiabilities"),
        ("equity", "totalEquity"),
    ];
    for (fy, annee) in [(jeu.fy_2025, 2025), (jeu.fy_2026, 2026)] {
        let resp = get_pme(&app, &jeu, "balance-sheet", fy, "&detailLevel=2").await;
        assert_eq!(resp.status(), 200);
        let corps: Value = resp.json().await.unwrap();
        controler_groupee(&corps, &format!("bilan-{annee}.json"), &sections);
        assert_eq!(corps["grouping"]["detailLevel"], 2);
        assert_eq!(corps["grouping"]["subtotalPosition"], "header");
        assert_eq!(corps["grouping"]["maxDepth"], 3);
        assert_eq!(corps["grouping"]["open"], serde_json::json!([]));
        assert_eq!(
            forme(lignes_groupees(&corps, "assets")),
            [f("group", "1", 1), f("group", "10", 2), f("group", "14", 2)]
        );
        assert_eq!(
            forme(lignes_groupees(&corps, "liabilities")),
            [
                f("group", "20", 1),
                f("account", "2000", 2),
                f("group", "24", 1),
                f("account", "2400", 2)
            ]
        );
        // `2 Passifs` dissous : `20`, `24`, `28` sont de profondeur 1, donc
        // ouverts au niveau 2 (C-46-1-1).
        assert_eq!(
            forme(lignes_groupees(&corps, "equity")),
            [f("group", "28", 1), f("account", "2800", 2)]
        );
        let dix = &lignes_groupees(&corps, "assets")[1];
        assert_eq!(dix["open"], false);
        assert!(dix.get("currency").is_none() && dix.get("balanceCurrency").is_none());
        // Les lignes calculées restent hors des groupes (D4).
        assert!(corps["retainedEarnings"].is_string());

        let resp = get_pme(&app, &jeu, "balance-sheet", fy, "&detailLevel=all").await;
        let corps: Value = resp.json().await.unwrap();
        controler_groupee(&corps, &format!("bilan-{annee}.json"), &sections);
        assert_eq!(corps["grouping"]["detailLevel"], "all");
        assert_eq!(corps["grouping"]["maxDepth"], 3);
        let actifs = lignes_groupees(&corps, "assets");
        let usd = actifs
            .iter()
            .find(|l| l["accountNumber"] == "1025")
            .unwrap();
        assert_eq!(usd["kind"], "account");
        assert_eq!(usd["depth"], 3);
        assert_eq!(usd["currency"], "USD");
        assert!(usd["active"].as_bool().unwrap());
        assert!(usd.as_object().unwrap().contains_key("role"));
        let fonds = forme(lignes_groupees(&corps, "equity"));
        assert_eq!(fonds[0], f("group", "28", 1));
        assert_eq!(fonds[1], f("account", "2800", 2));
    }
}

/// AC-4, AC-8 — compte de résultat au niveau 2 et à `all` : `6`, `7`, `70`,
/// `8`, `80` dissous dès que produits et charges y portent un solde.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_resultat_groupe_niveau_2_et_tous(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let sections = [("revenues", "totalRevenues"), ("expenses", "totalExpenses")];
    for (fy, annee) in [(jeu.fy_2025, 2025), (jeu.fy_2026, 2026)] {
        for niveau in ["2", "all"] {
            let resp = get_pme(
                &app,
                &jeu,
                "income-statement",
                fy,
                &format!("&detailLevel={niveau}"),
            )
            .await;
            assert_eq!(resp.status(), 200);
            let corps: Value = resp.json().await.unwrap();
            controler_groupee(&corps, &format!("resultat-{annee}.json"), &sections);
            let groupes: Vec<String> = ["revenues", "expenses"]
                .iter()
                .flat_map(|s| lignes_groupees(&corps, s).clone())
                .filter(|l| l["kind"] == "group")
                .map(|l| l["accountNumber"].as_str().unwrap().to_string())
                .collect();
            if annee == 2025 {
                // 6000 et 6950, 7000 et 7010 : `6`, `7`, `70` dissous.
                for d in ["6", "7", "70"] {
                    assert!(!groupes.contains(&d.to_string()), "{d} dissous ({niveau})");
                }
            } else {
                // 8000 et 8010 : `8`, `80` dissous.
                for d in ["8", "80"] {
                    assert!(!groupes.contains(&d.to_string()), "{d} dissous ({niveau})");
                }
            }
            assert!(groupes.contains(&"3".to_string()) || groupes.contains(&"5".to_string()));
        }
    }
}

/// Règle d'ouverture, identifiants ignorés et écho, position `footer`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bilan_groupe_ouverture_manuelle_et_pied(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let (un, dix, deux) = (jeu.id("1"), jeu.id("10"), jeu.id("2"));
    let app = spawn_app(pool).await;
    // `open=10` ouvre `10` au niveau 2 ; un identifiant inconnu et `2` (dissous)
    // sont ignorés et retirés de l'écho.
    let suite = format!("&detailLevel=2&open=999999,{dix}&closed={deux}");
    let corps: Value = get_pme(&app, &jeu, "balance-sheet", jeu.fy_2025, &suite)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(corps["grouping"]["open"], serde_json::json!([dix]));
    assert_eq!(corps["grouping"]["closed"], serde_json::json!([]));
    let actifs = forme(lignes_groupees(&corps, "assets"));
    assert_eq!(actifs[1], f("group", "10", 2));
    assert!(actifs.contains(&f("account", "1020", 3)));
    assert!(actifs.contains(&f("account", "1025", 3)));
    // `closed=1` ferme `1` et cache `10`, même ouvert.
    let suite = format!("&detailLevel=2&open={dix}&closed={un}");
    let corps: Value = get_pme(&app, &jeu, "balance-sheet", jeu.fy_2025, &suite)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(
        forme(lignes_groupees(&corps, "assets")),
        [f("group", "1", 1)]
    );
    assert_eq!(corps["grouping"]["closed"], serde_json::json!([un]));
    // `footer` : une ligne `subtotal` après la descendance d'un groupe ouvert.
    let corps: Value = get_pme(
        &app,
        &jeu,
        "balance-sheet",
        jeu.fy_2025,
        "&detailLevel=2&subtotalPosition=footer",
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(
        forme(lignes_groupees(&corps, "assets")),
        [
            f("group", "1", 1),
            f("group", "10", 2),
            f("group", "14", 2),
            f("subtotal", "1", 1)
        ]
    );
    controler_groupee(
        &corps,
        "bilan-2025.json",
        &[
            ("assets", "totalAssets"),
            ("liabilities", "totalLiabilities"),
            ("equity", "totalEquity"),
        ],
    );
}

/// AC-15 — l'exemple JSON de `docs/api-external.md` (bilan PME au niveau 2)
/// est la réponse réelle du jeu de test, à l'identique : il ne peut dériver.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn exemple_du_guide_d_api_est_la_reponse_reelle(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let guide = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/api-external.md"),
    )
    .unwrap();
    let debut = guide
        .find("Exemple — bilan du plan PME au niveau 2")
        .expect("exemple du guide");
    let bloc = &guide[debut..];
    let bloc = &bloc[bloc.find("```json").unwrap() + 7..];
    let bloc = &bloc[..bloc.find("```").unwrap()];
    let attendu: Value = serde_json::from_str(&format!("{{{bloc}}}")).unwrap();
    assert!(guide[debut..].contains(&format!("fiscalYearId={}&detailLevel=2", jeu.fy_2025)));
    let corps: Value = get_pme(&app, &jeu, "balance-sheet", jeu.fy_2025, "&detailLevel=2")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(corps["grouping"], attendu["grouping"]);
    assert_eq!(corps["groupedRows"], attendu["groupedRows"]);
}

/// Les `groupedRows` de la balance (un tableau, Story 46-6a).
fn lignes_balance(corps: &Value) -> &Vec<Value> {
    corps["groupedRows"]
        .as_array()
        .unwrap_or_else(|| panic!("groupedRows de la balance absent ou non tableau : {corps}"))
}

/// Les numéros des lignes `group` d'une balance groupée.
fn groupes_de_la_balance(corps: &Value) -> std::collections::BTreeSet<String> {
    lignes_balance(corps)
        .iter()
        .filter(|l| l["kind"] == "group")
        .map(|l| l["accountNumber"].as_str().unwrap().to_string())
        .collect()
}

/// Story 46-6a, AC-2 à AC-5 — la balance du jeu PME par groupes, au niveau 2
/// et à `all`, sur les deux exercices : les champs d'aujourd'hui inchangés
/// (fixture), `groupedRows` en tableau, la somme des débits (crédits) de
/// profondeur 1 (sous-totaux exclus) égale aux totaux ; **la nature pour
/// partition** — en 2025, `6` (6000 en charge, 6950 en produit), `7` et `70`
/// (7010, 7000) sont dissous et 6950 remonte en profondeur 1, `8` et `80`,
/// sans montant, restent des groupes ; en 2026, l'inverse (8000, 8010
/// mouvementés ; les comptes de résultat de `6` et `7` à zéro ne dissolvent
/// rien, C-46-6a-3) ; `2 Passifs` reste un groupe ; aucune ligne `own` (les
/// lignes propres nulles des groupes, AC-3 (d)). Sonde négative de la
/// dissolution par nature : sans elle, `6` resterait un groupe en 2025.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn balance_groupee_niveau_2_et_tous(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    let somme = |lignes: &[Value], champ: &str| -> Decimal {
        lignes
            .iter()
            .filter(|l| l["depth"] == 1 && l["kind"] != "subtotal")
            .map(|l| l[champ].as_str().unwrap().parse::<Decimal>().unwrap())
            .sum()
    };
    for (fy, annee) in [(jeu.fy_2025, 2025), (jeu.fy_2026, 2026)] {
        for suite in ["&detailLevel=2", "&detailLevel=all&subtotalPosition=footer"] {
            let resp = get_pme(&app, &jeu, "trial-balance", fy, suite).await;
            assert_eq!(resp.status(), 200, "{annee}{suite}");
            let corps: Value = resp.json().await.unwrap();
            let mut plat = corps.clone();
            let objet = plat.as_object_mut().unwrap();
            objet.remove("grouping");
            objet.remove("groupedRows");
            let attendu: Value = serde_json::from_str(
                &std::fs::read_to_string(fixture_46_1(&format!("balance-{annee}.json"))).unwrap(),
            )
            .unwrap();
            assert_eq!(
                plat, attendu,
                "{annee}{suite} : champs d'aujourd'hui inchangés"
            );
            let lignes = lignes_balance(&corps);
            for (champ, total) in [("totalDebit", "totalDebit"), ("totalCredit", "totalCredit")] {
                let t: Decimal = corps[total].as_str().unwrap().parse().unwrap();
                assert_eq!(somme(lignes, champ), t, "{annee}{suite} : {champ}");
            }
            assert!(!lignes.iter().any(|l| l["kind"] == "own"), "{annee}{suite}");
            assert!(lignes.iter().all(|l| l.get("role").is_none()));
            assert_eq!(corps["grouping"]["open"], serde_json::json!([]));
        }
        let corps: Value = get_pme(&app, &jeu, "trial-balance", fy, "&detailLevel=all")
            .await
            .json()
            .await
            .unwrap();
        assert_eq!(corps["grouping"]["detailLevel"], "all");
        let groupes = groupes_de_la_balance(&corps);
        for garde in ["1", "10", "2", "20", "28", "60"] {
            assert!(
                groupes.contains(garde),
                "{annee} : {garde} affiché ({groupes:?})"
            );
        }
        let (dissous, gardes) = if annee == 2025 {
            (["6", "7", "70"], ["8", "80", "8"])
        } else {
            (["8", "80", "8"], ["6", "7", "70"])
        };
        for d in dissous {
            assert!(!groupes.contains(d), "{annee} : {d} dissous ({groupes:?})");
        }
        for g in gardes {
            assert!(groupes.contains(g), "{annee} : {g} gardé ({groupes:?})");
        }
        if annee == 2025 {
            let produit = lignes_balance(&corps)
                .iter()
                .find(|l| l["accountNumber"] == "6950")
                .unwrap();
            assert_eq!(produit["kind"], "account", "{produit}");
            assert_eq!(produit["depth"], 1, "{produit}");
        }
        let usd = lignes_balance(&corps)
            .iter()
            .find(|l| l["accountNumber"] == "1025")
            .unwrap();
        assert_eq!(usd["currency"], "USD", "{usd}");
        assert!(
            usd["closingCurrency"].is_string() && usd["active"] == true,
            "{usd}"
        );
        // Le compte en dollars ne donne pas sa devise à `10` (comptes CHF non
        // nuls).
        let dix = lignes_balance(&corps)
            .iter()
            .find(|l| l["accountNumber"] == "10")
            .unwrap();
        assert!(dix.get("currency").is_none(), "{dix}");
    }
}

/// Revue P1, L-4 — un paramètre de groupes répété : refus clair sur les
/// rapports groupés (400 `VALIDATION_ERROR` qui le nomme). (Le cas de l'ancien
/// rapport par taux, qui l'ignorait, est retiré avec lui par la Story 83-6.)
/// Story 46-6a : la balance, qui
/// l'ignorait, le refuse désormais comme le bilan (adapté, Change Log). Story
/// 46-6b : son export aussi (bascule déclarée au Change Log ; les refus de
/// l'export sont dans `reports_export_e2e::export_groupes_refus_du_contrat`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn groupes_parametre_repete(pool: MySqlPool) {
    let jeu = jeu_pme(&pool).await;
    let app = spawn_app(pool).await;
    for route in ["balance-sheet", "income-statement", "trial-balance"] {
        for (suite, parametre) in [
            ("&detailLevel=2&open=1&open=2", "open"),
            ("&detailLevel=2&detailLevel=3", "detailLevel"),
        ] {
            let resp = get_pme(&app, &jeu, route, jeu.fy_2025, suite).await;
            assert_eq!(resp.status(), 400, "{route}{suite}");
            let body: Value = resp.json().await.unwrap();
            assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{route}{suite}");
            let message = body["error"]["message"].as_str().unwrap_or_default();
            assert!(
                message.contains(parametre),
                "{route}{suite} : « {message} »"
            );
        }
    }
    let resp = get_pme(
        &app,
        &jeu,
        "trial-balance/export",
        jeu.fy_2025,
        "&format=csv&open=1&open=2&detailLevel=x&detailLevel=y",
    )
    .await;
    assert_eq!(
        resp.status(),
        400,
        "l'export de la balance lit les groupes (46-6b)"
    );
}

// ============================================================
// Story 55-3a (#1607) — `hasDocuments` du journal et du grand livre
// ============================================================

/// L'identifiant de l'écriture de libellé `description` de la société.
async fn ecriture_de(pool: &MySqlPool, company_id: i64, description: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM journal_entries WHERE company_id = ? AND description = ?")
        .bind(company_id)
        .bind(description)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-1, AC-2 (55-3a) — par la route : l'écriture qui porte une facture validée
/// a `hasDocuments: true` au journal et sur ses deux lignes du grand livre ;
/// les autres n'ont pas le champ (JSON d'avant).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s55_3a_has_documents_au_journal_et_au_grand_livre(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_55_3a", Role::Consultation).await;
    let justifiee = ecriture_de(&pool, ctx.company_id, "Encaissement vente").await;
    let contact: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Entreprise', 'Client')",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, \
             journal_entry_id) VALUES (?, ?, 'F-1', 'validated', '2026-12-31', ?)",
    )
    .bind(ctx.company_id)
    .bind(contact)
    .bind(justifiee)
    .execute(&pool)
    .await
    .unwrap();
    let app = spawn_app(pool).await;

    let body: Value = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/journals?fiscalYearId={}",
            ctx.fy_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut vues = 0;
    for e in body["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap())
    {
        vues += 1;
        if e["entryId"] == justifiee {
            assert_eq!(e["hasDocuments"], true, "{e}");
        } else {
            assert!(e.get("hasDocuments").is_none(), "champ omis : {e}");
        }
    }
    assert_eq!(vues, 3, "les trois écritures du jeu");

    let body: Value = app
        .client
        .get(app.url("/api/v1/reports/general-ledger?from=2026-07-01&to=2027-06-30"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut sections_justifiees = 0;
    for s in body["sections"].as_array().unwrap() {
        for l in s["lines"].as_array().unwrap() {
            if l["entryId"] == justifiee {
                assert_eq!(l["hasDocuments"], true, "{l}");
                sections_justifiees += 1;
            } else {
                assert!(l.get("hasDocuments").is_none(), "champ omis : {l}");
            }
        }
    }
    assert_eq!(
        sections_justifiees, 2,
        "l'écriture porte le booléen dans ses deux sections (1000 et 4000)"
    );
}

/// Story 41-4b — par la route : une pièce jointe est à elle seule un
/// justificatif, dans la liste de l'écriture et dans `hasDocuments` des deux
/// rapports.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s41_4b_une_piece_jointe_est_un_justificatif(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_41_4b", Role::Consultation).await;
    let jointe = ecriture_de(&pool, ctx.company_id, "Encaissement vente").await;
    let piece = sqlx::query(
        "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
             original_filename, size_bytes, sha256, uploaded_by) \
         SELECT ?, ?, 'p.docx', 'contrat.docx', 1, REPEAT('a', 64), id FROM users LIMIT 1",
    )
    .bind(ctx.company_id)
    .bind(jointe)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let app = spawn_app(pool).await;
    let lire = async |chemin: String| -> Value {
        app.client
            .get(app.url(&chemin))
            .bearer_auth(&ctx.jwt)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    };

    let liste = lire(format!("/api/v1/journal-entries/{jointe}/documents")).await;
    assert_eq!(
        liste,
        serde_json::json!([
            {"kind": "entryDocument", "id": piece, "number": null, "fileName": "contrat.docx"}
        ])
    );

    let body = lire(format!(
        "/api/v1/reports/journals?fiscalYearId={}",
        ctx.fy_id
    ))
    .await;
    let marquees: Vec<i64> = body["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap())
        .filter(|e| e["hasDocuments"] == true)
        .map(|e| e["entryId"].as_i64().unwrap())
        .collect();
    assert_eq!(marquees, vec![jointe]);

    let body =
        lire("/api/v1/reports/general-ledger?from=2026-07-01&to=2027-06-30".to_string()).await;
    let marquees: Vec<i64> = body["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["lines"].as_array().unwrap())
        .filter(|l| l["hasDocuments"] == true)
        .map(|l| l["entryId"].as_i64().unwrap())
        .collect();
    assert_eq!(marquees, vec![jointe, jointe]);
}

// ============================================================
// Story 56-1 (D11) — la fenêtre autour d'une écriture : `focusEntryId`
// ============================================================

/// Lignes du compte de frais du jeu de la fenêtre (R-3 de la 56-1 : au moins 650
/// pour que l'écriture du rang 400 rende une page pleine de 500 lignes).
const FENETRE_ECRITURES: usize = 700;

/// Le jeu de la fenêtre : `setup_full`, plus un compte de frais 6000 portant
/// [`FENETRE_ECRITURES`] écritures d'une ligne de 1.00 au débit, et UNE écriture
/// à deux lignes sur 6000 (1.00 + 1.00), au milieu de l'exercice.
///
/// ⚠️ Les écritures sont créées dans l'ordre **inverse** de leur date : l'ordre
/// des identifiants (`jel.id`) contredit ainsi l'ordre du grand livre, et un rang
/// lu dans un autre ordre que celui de `fetch_lines` donnerait un autre décalage.
/// Rend le contexte, l'identifiant du compte et celui de l'écriture à deux lignes.
async fn setup_fenetre(pool: &MySqlPool) -> (Ctx, i64, i64) {
    let ctx = setup_full(pool, "co_fenetre", Role::Comptable).await;
    let frais = create_acc(
        pool,
        ctx.user_id,
        ctx.company_id,
        "6000",
        "Frais",
        AccountType::Expense,
    )
    .await;
    let debut = NaiveDate::from_ymd_opt(2026, 7, 1).unwrap();
    // Deux écritures par jour : 350 jours, dans l'exercice (365).
    for k in (0..FENETRE_ECRITURES).rev() {
        post_entry(
            pool,
            ctx.user_id,
            ctx.fy_id,
            ctx.company_id,
            debut + chrono::Days::new((k / 2) as u64),
            Journal::OD,
            &format!("Frais {k}"),
            frais,
            ctx.acc_1000_asset,
            dec!(1.00),
        )
        .await;
    }
    let double = journal_entries::create(
        pool,
        ctx.fy_id,
        Acteur::utilisateur(ctx.user_id),
        NewJournalEntry {
            company_id: ctx.company_id,
            entry_date: NaiveDate::from_ymd_opt(2027, 2, 15).unwrap(),
            journal: Journal::OD,
            description: "Frais en deux lignes".into(),
            project_id: None,
            lines: [
                (frais, dec!(1.00), Decimal::ZERO),
                (frais, dec!(1.00), Decimal::ZERO),
            ]
            .into_iter()
            .chain([(ctx.acc_1000_asset, Decimal::ZERO, dec!(2.00))])
            .map(|(account_id, debit, credit)| NewJournalEntryLine {
                account_id,
                debit,
                credit,
                project_id: None,
                foreign: None,
                vat: None,
            })
            .collect(),
        },
    )
    .await
    .unwrap()
    .entry
    .id;
    (ctx, frais, double)
}

/// `GET /api/v1/reports/general-ledger` de l'exercice du jeu, avec `extra`.
async fn grand_livre_json(app: &TestApp, ctx: &Ctx, extra: &str) -> Value {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/general-ledger?from=2026-07-01&to=2027-06-30{extra}"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "{extra}");
    resp.json().await.unwrap()
}

/// Les identifiants d'écriture des lignes du compte, dans l'ordre du grand livre,
/// lus par deux pages d'affichage (`offset` 0 et 500) : la vérité de l'ordre,
/// indépendante de la requête de rang.
async fn ordre_du_compte(app: &TestApp, ctx: &Ctx, compte: i64) -> Vec<i64> {
    let mut ids = Vec::new();
    for offset in [0, 500] {
        let body =
            grand_livre_json(app, ctx, &format!("&accountIds={compte}&offset={offset}")).await;
        for l in body["sections"][0]["lines"].as_array().unwrap() {
            ids.push(l["entryId"].as_i64().unwrap());
        }
    }
    ids
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn general_ledger_focus_window_starts_250_lines_before_entry(pool: MySqlPool) {
    let (ctx, frais, _) = setup_fenetre(&pool).await;
    let app = spawn_app(pool).await;
    let ordre = ordre_du_compte(&app, &ctx, frais).await;
    assert_eq!(
        ordre.len(),
        FENETRE_ECRITURES + 2,
        "toutes les lignes de 6000"
    );

    // Rang 400 : décalage 150, page pleine de 500 lignes (R-3).
    let cible = ordre[400];
    assert_ne!(ordre[399], cible, "l'écriture visée n'a qu'une ligne");
    let body = grand_livre_json(
        &app,
        &ctx,
        &format!("&accountIds={frais}&focusEntryId={cible}"),
    )
    .await;
    let s = &body["sections"][0];
    assert_eq!(s["offset"], 150, "décalage = rang 400 − 250");
    let lignes = s["lines"].as_array().unwrap();
    assert_eq!(lignes.len(), 500, "page pleine");
    assert_eq!(
        lignes[0]["entryId"].as_i64().unwrap(),
        ordre[150],
        "première ligne au rang 150"
    );
    assert_eq!(
        lignes[250]["entryId"].as_i64().unwrap(),
        cible,
        "l'écriture au rang 250 de la page"
    );
    // AC-S4 : le solde progressif part de l'ouverture (0) plus les 150 lignes
    // sautées, toutes de 1.00 (l'écriture à deux lignes est au-delà du rang 150).
    let solde: Decimal = lignes[0]["runningBalance"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(solde, dec!(151.00), "ouverture + 150 sautées + la ligne");
    assert_eq!(
        s["lineCount"],
        (FENETRE_ECRITURES + 2) as i64,
        "lineCount inchangé"
    );
    // Les mêmes chiffres qu'avec `offset=150` demandé à la main.
    let manuel = grand_livre_json(&app, &ctx, &format!("&accountIds={frais}&offset=150")).await;
    assert_eq!(body, manuel, "la fenêtre ne fait que choisir l'offset");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn general_ledger_focus_window_near_start_and_two_lines(pool: MySqlPool) {
    let (ctx, frais, double) = setup_fenetre(&pool).await;
    let app = spawn_app(pool).await;
    let ordre = ordre_du_compte(&app, &ctx, frais).await;

    // Rang 100 : le décalage ne descend pas sous 0.
    let body = grand_livre_json(
        &app,
        &ctx,
        &format!("&accountIds={frais}&focusEntryId={}", ordre[100]),
    )
    .await;
    assert_eq!(body["sections"][0]["offset"], 0, "rang 100 → offset 0");

    // L'écriture à deux lignes : le rang de sa PREMIÈRE ligne.
    let p = ordre.iter().position(|e| *e == double).unwrap() as i64;
    assert_eq!(ordre[p as usize + 1], double, "deux lignes consécutives");
    assert!(p > 251, "assez loin du début pour que le rang compte ({p})");
    let body = grand_livre_json(
        &app,
        &ctx,
        &format!("&accountIds={frais}&focusEntryId={double}"),
    )
    .await;
    assert_eq!(
        body["sections"][0]["offset"],
        p - 250,
        "rang de la première ligne − 250"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn general_ledger_focus_ignored_when_not_applicable(pool: MySqlPool) {
    let ctx = setup_full(&pool, "co_focus_ignore", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let compte = ctx.acc_2000_liab;
    // Les deux écritures de 2000 (E1, E3) ; E2 n'a pas de ligne sur 2000.
    let base = grand_livre_json(&app, &ctx, &format!("&accountIds={compte}")).await;
    let lignes = base["sections"][0]["lines"].as_array().unwrap();
    assert_eq!(lignes.len(), 2);
    let e3 = lignes[1]["entryId"].as_i64().unwrap();
    let toutes = grand_livre_json(&app, &ctx, "").await;
    let e2 = toutes["sections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["accountId"] == ctx.acc_4000_revenue)
        .unwrap()["lines"][0]["entryId"]
        .as_i64()
        .unwrap();

    // Écriture absente du compte : l'offset demandé s'applique.
    let b = grand_livre_json(
        &app,
        &ctx,
        &format!("&accountIds={compte}&focusEntryId={e2}&offset=1"),
    )
    .await;
    assert_eq!(b["sections"][0]["offset"], 1, "absente : offset demandé");
    assert_eq!(b["sections"][0]["lines"].as_array().unwrap().len(), 1);

    // Deux comptes demandés : ignoré.
    let b = grand_livre_json(
        &app,
        &ctx,
        &format!(
            "&accountIds={compte},{}&focusEntryId={e3}&offset=1",
            ctx.acc_1090_archived
        ),
    )
    .await;
    for s in b["sections"].as_array().unwrap() {
        assert_eq!(s["offset"], 1, "deux comptes : offset demandé, {s}");
    }

    // `focusEntryId=0` (et négatif) : ignoré.
    for v in ["0", "-4"] {
        let b = grand_livre_json(
            &app,
            &ctx,
            &format!("&accountIds={compte}&focusEntryId={v}&offset=1"),
        )
        .await;
        assert_eq!(b["sections"][0]["offset"], 1, "focusEntryId={v} ignoré");
    }

    // Sans focus : chaque section porte `offset`, 0 par défaut.
    for s in toutes["sections"].as_array().unwrap() {
        assert_eq!(s["offset"], 0, "{s}");
    }
    // Avec un focus présent (E3 rang 1 → max(0, 1 − 250) = 0) : 0.
    let b = grand_livre_json(
        &app,
        &ctx,
        &format!("&accountIds={compte}&focusEntryId={e3}&offset=1"),
    )
    .await;
    assert_eq!(
        b["sections"][0]["offset"], 0,
        "présente : la fenêtre remplace l'offset demandé"
    );

    // L'export ignore `focusEntryId` : CSV identique.
    let csv = |q: String| {
        let app = &app;
        let jwt = ctx.jwt.clone();
        async move {
            app.client
                .get(app.url(&format!(
                    "/api/v1/reports/general-ledger/export?format=csv&from=2026-07-01&to=2027-06-30{q}"
                )))
                .bearer_auth(jwt)
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap()
        }
    };
    let sans = csv(format!("&accountIds={compte}")).await;
    let avec = csv(format!("&accountIds={compte}&focusEntryId={e3}")).await;
    assert!(!sans.is_empty());
    assert_eq!(sans, avec, "export inchangé");
}

// ============================================================
// Story 47-3, AC-10 et AC-11 — l'exemple chiffré des comptes miroirs
// ============================================================

// exemple-presentation:debut
/// Les montants de l'exemple chiffré du fichier d'epic (sans signe ni apostrophe),
/// que le manuel reprend : la garde G27 de la 47-4 les lit entre ces marqueurs.
const EXEMPLE_PRESENTATION: [&str; 14] = [
    "13700.00", "11700.00", "3800.00", "1800.00", "9900.00", "8200.00", "1200.00", "800.00",
    "2000.00", "1750.00", "300.00", "250.00", "50.00", "1700.00",
];
// exemple-presentation:fin

async fn get_json(app: &TestApp, jwt: &str, path: &str, fy_id: i64) -> Value {
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/reports/{path}?fiscalYearId={fy_id}")))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "{path}");
    resp.json().await.unwrap()
}

fn dec_of(v: &Value) -> Decimal {
    v.as_str()
        .unwrap_or_else(|| panic!("montant absent : {v}"))
        .parse()
        .unwrap()
}

/// `(numéro, solde)` des lignes d'une section, dans l'ordre rendu.
fn lignes_de(section: &Value) -> Vec<(String, Decimal)> {
    section
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["accountNumber"].as_str().unwrap().to_string(),
                dec_of(&l["balance"]),
            )
        })
        .collect()
}

/// Le solde de la ligne `numero` d'un côté de la balance.
fn solde_de(rows: &Value, numero: &str) -> Decimal {
    let r = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["accountNumber"] == numero)
        .unwrap_or_else(|| panic!("{numero} absent de la balance"));
    dec_of(&r["closingBalance"])
}

/// L'exemple chiffré monté (Story 47-3, AC-10) : société, exercice, plan PME
/// livré, comptes de l'exemple **sans parent**, miroirs posés, écritures.
struct ExempleMiroir {
    user_id: i64,
    company_id: i64,
    fy_id: i64,
    /// Identifiant d'un compte par son numéro (plan livré et comptes créés).
    ids: std::collections::HashMap<String, i64>,
}

impl ExempleMiroir {
    fn id(&self, numero: &str) -> i64 {
        self.ids[numero]
    }
}

async fn monter_exemple_miroir(pool: &MySqlPool) -> ExempleMiroir {
    let pool = pool.clone();
    let company_id = create_company(&pool, "co_miroir").await;
    let user_id = create_user(&pool, "miroir_user", Role::Comptable, company_id).await;
    let fy_id = create_fy(
        &pool,
        user_id,
        company_id,
        "FY2026",
        NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
        NaiveDate::from_ymd_opt(2027, 6, 30).unwrap(),
    )
    .await;
    // Le plan PME livré ; les comptes de l'exemple se créent, sans compte parent.
    let chart = kesh_core::chart_of_accounts::load_chart("pme").unwrap();
    let created = accounts::bulk_create_from_chart(&pool, company_id, &chart, "fr")
        .await
        .unwrap();
    let id_of = |n: &str| created.iter().find(|a| a.number == n).unwrap().id;
    let nouveau = |number: &str, name: &str, t: AccountType, postable: bool, mirror| {
        let pool = pool.clone();
        let (number, name) = (number.to_string(), name.to_string());
        async move {
            accounts::create(
                &pool,
                Acteur::utilisateur(user_id),
                NewAccount {
                    company_id,
                    number,
                    name,
                    account_type: t,
                    parent_id: None,
                    role: None,
                    postable,
                    currency: None,
                    own_fx_accounts: None,
                    mirror_account_id: mirror,
                    default_vat_code_id: None,
                },
            )
            .await
            .unwrap()
            .id
        }
    };
    let m6900 = nouveau(
        "6900.1",
        "Pertes de change",
        AccountType::Expense,
        false,
        None,
    )
    .await;
    let m1040 = nouveau(
        "1040.1",
        "Créances AVS/AI/APG",
        AccountType::Asset,
        false,
        None,
    )
    .await;
    let m2100 = nouveau(
        "2100.1",
        "Découvert bancaire",
        AccountType::Liability,
        false,
        None,
    )
    .await;
    let a6950 = nouveau(
        "6950.1",
        "Gains de change",
        AccountType::Revenue,
        true,
        Some(m6900),
    )
    .await;
    for (source, mirror) in [(id_of("1020"), m2100), (id_of("2270"), m1040)] {
        let a = accounts::find_by_id(&pool, source).await.unwrap().unwrap();
        let changes = AccountUpdate {
            name: a.name.clone(),
            account_type: a.account_type,
            role: a.role,
            postable: a.postable,
            currency: CurrencyChange::Unchanged,
            own_fx_accounts: Default::default(),
            mirror: MirrorChange::Set(mirror),
            default_vat_code: Default::default(),
            parent: Default::default(),
        };
        accounts::update(
            &pool,
            source,
            a.version,
            Acteur::utilisateur(user_id),
            changes,
            true,
        )
        .await
        .unwrap();
    }

    // Écritures, chacune contre 2800 « Capital social ».
    let capital = id_of("2800");
    let date = NaiveDate::from_ymd_opt(2026, 9, 15).unwrap();
    // (compte, au débit ?, montant)
    let ecritures: [(i64, bool, Decimal); 8] = [
        (id_of("1000"), true, dec!(500.00)),
        (id_of("1010"), true, dec!(12000.00)),
        (id_of("1020"), false, dec!(800.00)),
        (id_of("2000"), false, dec!(3000.00)),
        (id_of("2270"), true, dec!(1200.00)),
        (id_of("3200"), false, dec!(2000.00)),
        (id_of("6900"), true, dec!(50.00)),
        (a6950, true, dec!(250.00)),
    ];
    for (compte, au_debit, montant) in ecritures {
        let (d, c) = if au_debit {
            (compte, capital)
        } else {
            (capital, compte)
        };
        post_entry(
            &pool,
            user_id,
            fy_id,
            company_id,
            date,
            Journal::OD,
            "Exemple",
            d,
            c,
            montant,
        )
        .await;
    }
    let mut ids: std::collections::HashMap<String, i64> =
        created.iter().map(|a| (a.number.clone(), a.id)).collect();
    for (n, id) in [
        ("6900.1", m6900),
        ("1040.1", m1040),
        ("2100.1", m2100),
        ("6950.1", a6950),
    ] {
        ids.insert(n.to_string(), id);
    }
    ExempleMiroir {
        user_id,
        company_id,
        fy_id,
        ids,
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mirror_example_is_replayed_by_the_reports(pool: MySqlPool) {
    let ex = monter_exemple_miroir(&pool).await;
    let (user_id, company_id, fy_id) = (ex.user_id, ex.company_id, ex.fy_id);

    let jwt = forge_jwt(user_id, role_str(Role::Comptable), company_id);
    let app = spawn_app(pool.clone()).await;
    let ecritures_avant: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM journal_entries), (SELECT COUNT(*) FROM journal_entry_lines)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // AC-11 — balance et grand livre lus AVANT les rapports présentés, relus après.
    let grand_livre = |app: &TestApp, jwt: &str| {
        let url = app.url("/api/v1/reports/general-ledger?from=2026-07-01&to=2027-06-30");
        let (client, jwt) = (app.client.clone(), jwt.to_string());
        async move {
            let r = client.get(url).bearer_auth(jwt).send().await.unwrap();
            assert_eq!(r.status(), 200, "general-ledger");
            r.json::<Value>().await.unwrap()
        }
    };
    let balance_avant = get_json(&app, &jwt, "trial-balance", fy_id).await;
    let livre_avant = grand_livre(&app, &jwt).await;

    let bilan = get_json(&app, &jwt, "balance-sheet", fy_id).await;
    let resultat = get_json(&app, &jwt, "income-statement", fy_id).await;
    let balance = get_json(&app, &jwt, "trial-balance", fy_id).await;

    // Balance : les soldes réels, inchangés (côté naturel du compte).
    assert_eq!(solde_de(&balance["rows"], "1020"), dec!(-800.00));
    assert_eq!(solde_de(&balance["rows"], "2270"), dec!(-1200.00));
    assert_eq!(solde_de(&balance["rows"], "6950.1"), dec!(-250.00));
    assert!(
        balance["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.get("mirrorOf").is_none()),
        "la balance ne porte aucun champ de miroir"
    );

    // Bilan présenté.
    let actif = lignes_de(&bilan["assets"]);
    let passif = lignes_de(&bilan["liabilities"]);
    assert_eq!(
        actif,
        [
            ("1000".to_string(), dec!(500.00)),
            ("1010".to_string(), dec!(12000.00)),
            ("1040.1".to_string(), dec!(1200.00)),
        ]
    );
    assert_eq!(
        passif,
        [
            ("2000".to_string(), dec!(3000.00)),
            ("2100.1".to_string(), dec!(800.00))
        ]
    );
    assert_eq!(dec_of(&bilan["totalAssets"]), dec!(13700.00));
    assert_eq!(dec_of(&bilan["totalLiabilities"]), dec!(3800.00));
    assert_eq!(dec_of(&bilan["totalEquity"]), dec!(8200.00));
    assert_eq!(dec_of(&bilan["equityResult"]), dec!(1700.00));
    assert_eq!(
        dec_of(&bilan["totalEquity"]) + dec_of(&bilan["equityResult"]),
        dec!(9900.00)
    );
    assert_eq!(bilan["equationHolds"], true);
    let miroir_actif = &bilan["assets"][2];
    assert_eq!(miroir_actif["mirrorOf"][0]["accountNumber"], "2270");
    assert_eq!(
        dec_of(&miroir_actif["mirrorOf"][0]["balance"]),
        dec!(-1200.00)
    );
    assert!(
        miroir_actif.get("currency").is_none()
            && miroir_actif.get("role").is_none_or(Value::is_null)
    );
    let miroir_passif = &bilan["liabilities"][1];
    assert_eq!(miroir_passif["mirrorOf"][0]["accountNumber"], "1020");
    assert_eq!(
        dec_of(&miroir_passif["mirrorOf"][0]["balance"]),
        dec!(-800.00)
    );
    assert!(
        bilan["assets"][0].get("mirrorOf").is_none(),
        "omis hors miroir"
    );

    // Les totaux bruts, recomposés depuis la balance (soldes réels).
    let brut_actif: Decimal = balance["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["accountType"] == "Asset")
        .map(|r| dec_of(&r["closingBalance"]))
        .sum();
    assert_eq!(brut_actif, dec!(11700.00));
    let brut_passif: Decimal = ["2000", "2270"]
        .iter()
        .map(|n| solde_de(&balance["rows"], n))
        .sum();
    assert_eq!(brut_passif, dec!(1800.00));

    // Compte de résultat présenté.
    assert_eq!(dec_of(&resultat["totalRevenues"]), dec!(2000.00));
    assert_eq!(dec_of(&resultat["totalExpenses"]), dec!(300.00));
    assert_eq!(dec_of(&resultat["netResult"]), dec!(1700.00));
    assert_eq!(
        lignes_de(&resultat["revenues"]),
        [("3200".to_string(), dec!(2000.00))]
    );
    assert_eq!(
        lignes_de(&resultat["expenses"]),
        [
            ("6900".to_string(), dec!(50.00)),
            ("6900.1".to_string(), dec!(250.00))
        ]
    );
    assert_eq!(
        resultat["expenses"][1]["mirrorOf"][0]["accountNumber"],
        "6950.1"
    );
    assert_eq!(
        dec_of(&resultat["expenses"][1]["mirrorOf"][0]["balance"]),
        dec!(-250.00)
    );
    // Produits et charges bruts : 2000 − 250 et 50.
    let brut_produits = dec_of(&resultat["totalRevenues"]) + solde_de(&balance["rows"], "6950.1");
    assert_eq!(brut_produits, dec!(1750.00));
    assert_eq!(dec_of(&resultat["expenses"][0]["balance"]), dec!(50.00));

    // Les quatorze montants de l'exemple, chacun rendu par un des calculs ci-dessus.
    let mut tous: Vec<Decimal> = vec![
        dec_of(&bilan["totalAssets"]),
        brut_actif,
        dec_of(&bilan["totalLiabilities"]),
        brut_passif,
        dec_of(&bilan["totalEquity"]) + dec_of(&bilan["equityResult"]),
        dec_of(&bilan["totalEquity"]),
        actif[2].1,
        passif[1].1,
        dec_of(&resultat["totalRevenues"]),
        brut_produits,
        dec_of(&resultat["totalExpenses"]),
        solde_de(&balance["rows"], "6950.1").abs(),
        dec_of(&resultat["expenses"][0]["balance"]),
        dec_of(&bilan["equityResult"]),
    ];
    tous.sort();
    let mut attendus: Vec<Decimal> = EXEMPLE_PRESENTATION
        .iter()
        .map(|m| m.parse().unwrap())
        .collect();
    attendus.sort();
    assert_eq!(tous, attendus, "les quatorze montants de l'exemple");

    // AC-11 — générer les rapports n'a rien écrit.
    let ecritures_apres: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM journal_entries), (SELECT COUNT(*) FROM journal_entry_lines)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ecritures_avant, ecritures_apres);
    assert_eq!(balance_avant, balance, "balance identique avant et après");
    let balance2 = get_json(&app, &jwt, "trial-balance", fy_id).await;
    let livre_apres = grand_livre(&app, &jwt).await;
    assert_eq!(balance_avant, balance2, "balance identique avant et après");
    assert_eq!(
        livre_avant, livre_apres,
        "grand livre identique avant et après"
    );

    // Sonde négative : une écriture modifiée (équilibrée) entre deux lectures doit se voir aux deux rapports.
    sqlx::query(
        "UPDATE journal_entry_lines SET debit = IF(debit > 0, debit + 1, debit), credit = IF(credit > 0, credit + 1, credit) \
         WHERE entry_id = (SELECT MIN(id) FROM journal_entries)",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_ne!(
        balance_avant,
        get_json(&app, &jwt, "trial-balance", fy_id).await,
        "la sonde doit voir la ligne modifiée (balance)"
    );
    assert_ne!(
        livre_avant,
        grand_livre(&app, &jwt).await,
        "la sonde doit voir la ligne modifiée (grand livre)"
    );
}

// ============================================================
// Revue d'intégration P1 de l'Epic 47 (M-2) — le recâblage avec l'Epic 46
// (fiche 47-3, § Recâblage, point 5 ; fichier d'epic 47, point e)
// ============================================================

/// GET d'un rapport de l'exemple, avec la requête `suite` après `fiscalYearId`.
async fn get_exemple(app: &TestApp, jwt: &str, path: &str, fy_id: i64, suite: &str) -> Value {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/{path}?fiscalYearId={fy_id}{suite}"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "{path}{suite}");
    resp.json().await.unwrap()
}

/// Les sections du bilan et du compte de résultat, avec leur total.
const SECTIONS_BILAN: [(&str, &str); 3] = [
    ("assets", "totalAssets"),
    ("liabilities", "totalLiabilities"),
    ("equity", "totalEquity"),
];
const SECTIONS_RESULTAT: [(&str, &str); 2] =
    [("revenues", "totalRevenues"), ("expenses", "totalExpenses")];

/// Contrôles d'une réponse groupée d'un rapport à miroirs, contre la même
/// réponse sans paramètre (`plat`) :
///
/// - le rapport à plat est inchangé (NFR-46-1 : présentation identique) ;
/// - NFR-46-2 **en présenté** : dans chaque section, la somme des lignes de
///   profondeur 1 (sous-totaux exclus) égale le total de section ;
/// - aucune ligne groupée pour une source (`sources`) : son solde est sous son
///   miroir ;
/// - chaque miroir de `miroirs` (`(miroir, source, montant)`, racines dans
///   l'exemple, donc visibles à tout niveau) a **une** ligne `account` qui porte
///   son montant présenté et `mirrorOf` vers sa source ; aucune autre ligne ne
///   porte `mirrorOf` (H-1).
fn controler_miroirs_groupes(
    corps: &Value,
    plat: &Value,
    sections: &[(&str, &str)],
    sources: &[&str],
    miroirs: &[(&str, &str, Decimal)],
    cas: &str,
) {
    let mut sans_groupes = corps.clone();
    let objet = sans_groupes.as_object_mut().unwrap();
    objet.remove("grouping");
    objet.remove("groupedRows");
    assert_eq!(&sans_groupes, plat, "{cas} : rapport à plat inchangé");
    let mut avec_mention = Vec::new();
    for (section, total) in sections {
        let lignes = lignes_groupees(corps, section);
        assert_eq!(
            somme_profondeur_1(lignes),
            dec_of(&corps[*total]),
            "{cas} : NFR-46-2, section {section}"
        );
        for l in lignes {
            let numero = l["accountNumber"].as_str().unwrap();
            assert!(
                !sources.contains(&numero),
                "{cas} : la source {numero} a une ligne en {section}"
            );
            if l.get("mirrorOf").is_some() {
                avec_mention.push((numero.to_string(), l.clone()));
            }
        }
    }
    assert_eq!(
        avec_mention.len(),
        miroirs.len(),
        "{cas} : lignes à `mirrorOf` {avec_mention:?}"
    );
    for (miroir, source, montant) in miroirs {
        let (_, l) = avec_mention
            .iter()
            .find(|(n, _)| n == miroir)
            .unwrap_or_else(|| panic!("{cas} : {miroir} sans `mirrorOf`"));
        assert_eq!(l["kind"], "account", "{cas} : {l}");
        assert_eq!(dec_of(&l["balance"]), *montant, "{cas} : {l}");
        assert_eq!(l["mirrorOf"][0]["accountNumber"], *source, "{cas} : {l}");
        assert_eq!(l["mirrorOf"].as_array().unwrap().len(), 1, "{cas} : {l}");
    }
}

/// Fiche 47-3, § Recâblage, point 5 — l'exemple chiffré se rejoue à chaque
/// niveau de détail et aux deux places du sous-total, sur le bilan et le compte
/// de résultat : rapport à plat identique, NFR-46-2 en présenté, sources
/// absentes des groupes, `mirrorOf` sur la ligne groupée du miroir (H-1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mirror_example_is_replayed_at_every_detail_level(pool: MySqlPool) {
    let ex = monter_exemple_miroir(&pool).await;
    let jwt = forge_jwt(ex.user_id, role_str(Role::Comptable), ex.company_id);
    let app = spawn_app(pool.clone()).await;
    let bilan = get_exemple(&app, &jwt, "balance-sheet", ex.fy_id, "").await;
    let resultat = get_exemple(&app, &jwt, "income-statement", ex.fy_id, "").await;
    assert_eq!(dec_of(&bilan["totalAssets"]), dec!(13700.00));
    assert_eq!(dec_of(&bilan["totalLiabilities"]), dec!(3800.00));
    assert_eq!(dec_of(&resultat["totalExpenses"]), dec!(300.00));
    let mut vus = 0;
    for niveau in ["1", "2", "all"] {
        for position in ["header", "footer"] {
            let suite = format!("&detailLevel={niveau}&subtotalPosition={position}");
            let corps = get_exemple(&app, &jwt, "balance-sheet", ex.fy_id, &suite).await;
            controler_miroirs_groupes(
                &corps,
                &bilan,
                &SECTIONS_BILAN,
                &["1020", "2270"],
                &[
                    ("1040.1", "2270", dec!(1200.00)),
                    ("2100.1", "1020", dec!(800.00)),
                ],
                &format!("bilan {suite}"),
            );
            let corps = get_exemple(&app, &jwt, "income-statement", ex.fy_id, &suite).await;
            controler_miroirs_groupes(
                &corps,
                &resultat,
                &SECTIONS_RESULTAT,
                &["6950.1"],
                &[("6900.1", "6950.1", dec!(250.00))],
                &format!("résultat {suite}"),
            );
            vus += 1;
        }
    }
    assert_eq!(vus, 6, "trois niveaux × deux places");
}

/// Fichier d'epic 47, point e — un miroir rangé sous un groupe d'un **autre
/// type** est admis ; à la fusion avec l'Epic 46, le groupe reçoit des
/// descendants dans deux sections et se dissout avec ses ancêtres (46-1, AC-4),
/// totaux justes. Sonde : avant le rangement, `1` et `10` sont des groupes de
/// l'actif.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_mirror_under_a_group_of_another_type_dissolves_it_and_its_ancestors(pool: MySqlPool) {
    let ex = monter_exemple_miroir(&pool).await;
    let jwt = forge_jwt(ex.user_id, role_str(Role::Comptable), ex.company_id);
    let app = spawn_app(pool.clone()).await;
    let groupes_actif = |corps: &Value| -> Vec<String> {
        lignes_groupees(corps, "assets")
            .iter()
            .filter(|l| l["kind"] == "group")
            .map(|l| l["accountNumber"].as_str().unwrap().to_string())
            .collect()
    };
    let suite = "&detailLevel=all";
    let avant = get_exemple(&app, &jwt, "balance-sheet", ex.fy_id, suite).await;
    let g = groupes_actif(&avant);
    assert!(
        g.contains(&"1".to_string()) && g.contains(&"10".to_string()),
        "sonde : {g:?}"
    );

    // 2100.1 (passif, miroir de 1020) rangé sous `10 Actifs circulants`.
    let m = accounts::find_by_id(&pool, ex.id("2100.1"))
        .await
        .unwrap()
        .unwrap();
    accounts::update(
        &pool,
        m.id,
        m.version,
        Acteur::utilisateur(ex.user_id),
        AccountUpdate {
            name: m.name.clone(),
            account_type: m.account_type,
            role: m.role,
            postable: m.postable,
            currency: CurrencyChange::Unchanged,
            own_fx_accounts: Default::default(),
            mirror: MirrorChange::Unchanged,
            default_vat_code: Default::default(),
            parent: ParentChange::Under(ex.id("10")),
        },
        true,
    )
    .await
    .expect("un miroir se range sous un groupe d'un autre type");

    let plat = get_exemple(&app, &jwt, "balance-sheet", ex.fy_id, "").await;
    assert_eq!(dec_of(&plat["totalAssets"]), dec!(13700.00));
    assert_eq!(dec_of(&plat["totalLiabilities"]), dec!(3800.00));
    for suite in ["&detailLevel=all", "&detailLevel=1&subtotalPosition=footer"] {
        let corps = get_exemple(&app, &jwt, "balance-sheet", ex.fy_id, suite).await;
        let g = groupes_actif(&corps);
        assert!(
            !g.contains(&"1".to_string()) && !g.contains(&"10".to_string()),
            "{suite} : `10` et son ancêtre `1` dissous : {g:?}"
        );
        controler_miroirs_groupes(
            &corps,
            &plat,
            &SECTIONS_BILAN,
            &["1020", "2270"],
            &[
                ("1040.1", "2270", dec!(1200.00)),
                ("2100.1", "1020", dec!(800.00)),
            ],
            &format!("dissolution {suite}"),
        );
        // Les comptes de `10` remontent en racines de l'actif.
        let actif = forme(lignes_groupees(&corps, "assets"));
        for n in ["1000", "1010"] {
            assert!(actif.contains(&f("account", n, 1)), "{suite} : {actif:?}");
        }
        assert!(
            forme(lignes_groupees(&corps, "liabilities")).contains(&f("account", "2100.1", 1)),
            "{suite}"
        );
    }
}
