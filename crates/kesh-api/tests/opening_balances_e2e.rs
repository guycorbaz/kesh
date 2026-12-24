//! Tests E2E API — Story 14-4 Bilan d'ouverture (soldes de départ).
//!
//! Couvre AC-A/B/D/H : happy path (OD datée `fy_start`, présente au bilan,
//! description en langue comptable de la company), report d'ouverture négatif
//! (perte reportée), toutes les gardes (déséquilibre, < 2 lignes, montant
//! négatif, 0 ligne, compte de résultat, company non-vierge, exercice absent,
//! premier exercice clos, cross-tenant), RBAC POST + GET, les 4 `reason` du
//! `GET /status`, et la course concurrente (P1-M3-BH, deux POST simultanés).
//!
//! Contrat d'assertion (P1-H1-BH) : sur `ALREADY_HAS_ENTRIES` et
//! `non-balance-account`, les tests assertent le **`error.message`** distinct
//! (le `error.code` est partagé — `ILLEGAL_STATE_TRANSITION` /
//! `VALIDATION_ERROR`).

mod common;

use kesh_db::entities::Acteur;
use std::sync::Arc;

use chrono::{Datelike, NaiveDate, TimeDelta};
use common::create_test_company;
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::account::AccountType;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    AccountRole, NewAccount, NewFiscalYear, NewJournalEntry, NewJournalEntryLine,
};
use kesh_db::repositories::{accounts, fiscal_years, journal_entries};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;
use std::net::SocketAddr;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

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
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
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

async fn login(app: &TestApp) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

fn auth(token: &str) -> String {
    format!("Bearer {token}")
}

/// Setup minimal : company + admin user + login → token Comptable+ (Admin).
async fn bootstrap_admin(pool: &MySqlPool) -> (TestApp, String) {
    let app = spawn_app(pool.clone()).await;
    create_test_company(pool).await;
    ensure_admin_user(pool, &test_config()).await.unwrap();
    let token = login(&app).await;
    (app, token)
}

/// Crée un user `Consultation` et retourne son token (tests RBAC).
async fn create_consultation_user_and_login(app: &TestApp, pool: &MySqlPool) -> String {
    use kesh_db::entities::{NewUser, Role};

    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();

    let password_plain = "consultation-test-pw-12345";
    let hash = kesh_api::auth::password::hash_password(password_plain).expect("hash");

    kesh_db::repositories::users::create(
        pool,
        NewUser {
            username: "consultation".into(),
            password_hash: hash,
            role: Role::Consultation,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("create consultation user");

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "consultation", "password": password_plain }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "consultation login should succeed");
    let body: Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

// ---------------------------------------------------------------------------
// Fixtures DB (via repos, miroir reports_e2e.rs)
// ---------------------------------------------------------------------------

async fn admin_ids(pool: &MySqlPool) -> (i64, i64) {
    let (user_id, company_id): (i64, i64) =
        sqlx::query_as("SELECT id, company_id FROM users WHERE username = 'admin'")
            .fetch_one(pool)
            .await
            .unwrap();
    (user_id, company_id)
}

async fn create_fy(pool: &MySqlPool, user_id: i64, company_id: i64, year: i32) -> i64 {
    fiscal_years::create(
        pool,
        Acteur::utilisateur(user_id),
        NewFiscalYear {
            company_id,
            name: format!("Exercice {year}"),
            start_date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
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
    role: Option<AccountRole>,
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
            role,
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

/// Seed standard : FY 2026 Open + 1000 (Asset) + 2970 (Liability,
/// RetainedEarnings) + 2000 (Liability sans rôle).
struct Seed {
    user_id: i64,
    company_id: i64,
    fy_id: i64,
    asset: i64,
    retained: i64,
    liability: i64,
}

async fn seed_ready(pool: &MySqlPool) -> Seed {
    let (user_id, company_id) = admin_ids(pool).await;
    let fy_id = create_fy(pool, user_id, company_id, 2026).await;
    let asset = create_acc(
        pool,
        user_id,
        company_id,
        "1000",
        "Banque",
        AccountType::Asset,
        None,
    )
    .await;
    let retained = create_acc(
        pool,
        user_id,
        company_id,
        "2970",
        "Report à nouveau",
        AccountType::Liability,
        Some(AccountRole::RetainedEarnings),
    )
    .await;
    let liability = create_acc(
        pool,
        user_id,
        company_id,
        "2000",
        "Dettes",
        AccountType::Liability,
        None,
    )
    .await;
    Seed {
        user_id,
        company_id,
        fy_id,
        asset,
        retained,
        liability,
    }
}

/// Poste une écriture normale équilibrée via le repo (pour rendre la company
/// non-vierge).
async fn post_normal_entry(pool: &MySqlPool, seed: &Seed, fy_id: i64, date: NaiveDate) {
    journal_entries::create(
        pool,
        fy_id,
        kesh_db::entities::audit_log::Acteur::utilisateur(seed.user_id),
        NewJournalEntry {
            company_id: seed.company_id,
            entry_date: date,
            journal: Journal::OD,
            description: "Écriture normale".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: seed.asset,
                    debit: dec!(50),
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: seed.liability,
                    debit: Decimal::ZERO,
                    credit: dec!(50),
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

fn line(account_id: i64, debit: &str, credit: &str) -> Value {
    json!({ "accountId": account_id, "debit": debit, "credit": credit })
}

// ===========================================================================
// POST — happy paths
// ===========================================================================

/// AC-A : 201, écriture OD datée `fy_start`, description dans la langue
/// comptable de la company (fr-CH), présente au bilan (compte physique 2970
/// itemisé dans equity, ligne calculée `retainedEarnings` = 0 au JSON, omise du CSV).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_happy_path_od_at_fy_start_appears_in_balance_sheet(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(seed.retained, "0", "1000.00"),
        ]}))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["journal"], "OD", "journal forcé serveur");
    assert_eq!(
        body["entryDate"], "2026-01-01",
        "entry_date = fy_start forcée serveur"
    );
    assert_eq!(body["fiscalYearId"].as_i64(), Some(seed.fy_id));
    // Description rendue en fr-CH (accounting_language de Test Company) —
    // P1-H1 : champ persistant dans la langue comptable de la company.
    assert_eq!(
        body["description"], "Bilan d’ouverture — soldes de départ",
        "description dans la langue comptable de la company"
    );
    assert_eq!(body["lines"].as_array().unwrap().len(), 2);

    // Présence immédiate au bilan (calcul cumulatif, aucune modif balance_sheet).
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            seed.fy_id
        )))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let bs: Value = resp.json().await.unwrap();
    let total_assets: Decimal = bs["totalAssets"].as_str().unwrap().parse().unwrap();
    assert_eq!(total_assets, dec!(1000));
    // Compte physique 2970 itemisé dans la section Capitaux propres (14-3c D1).
    let equity = bs["equity"].as_array().unwrap();
    let physical = equity
        .iter()
        .find(|a| a["accountNumber"] == "2970")
        .expect("compte physique 2970 dans equity");
    let physical_balance: Decimal = physical["balance"].as_str().unwrap().parse().unwrap();
    assert_eq!(physical_balance, dec!(1000));
    // Ligne CALCULÉE « Résultat reporté » = 0 (aucun exercice Kesh antérieur ;
    // l'OD datée = fy_start n'alimente jamais `entry_date < fy_start`).
    let retained_calc: Decimal = bs["retainedEarnings"].as_str().unwrap().parse().unwrap();
    assert_eq!(retained_calc, Decimal::ZERO);
    assert_eq!(bs["equationHolds"], true);

    // Correctif fix-bilan-resultat-reporte : le JSON garde `retainedEarnings` (champ
    // stable, ci-dessus), mais l'export CSV omet la ligne calculée nulle — seul le
    // compte physique 2970 porte le report, et le total des capitaux propres est juste.
    // Export **à plat** (`detailLevel=flat`) : les lignes attendues sont celles du CSV à
    // plat ; depuis que l'export par l'API rend par défaut la présentation de l'écran
    // (groupée, colonnes `Niveau;TypeLigne`), ce rendu se demande explicitement.
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet/export?format=csv&detailLevel=flat&fiscalYearId={}",
            seed.fy_id
        )))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let csv = resp.text().await.unwrap();
    assert!(csv.contains("CapitauxPropres;2970;"), "{csv}");
    assert!(!csv.contains("Résultat reporté"), "{csv}");
    assert!(csv.contains("Total capitaux propres;;;1000.00"), "{csv}");
    assert!(
        csv.contains("Total passifs + capitaux propres;;;1000.00"),
        "{csv}"
    );

    // Revue P1 de la 46-8, LOW-6 : l'export **sans paramètre**, celui de tout client
    // depuis la 46-8, rend le CSV groupé de l'écran ; la ligne calculée nulle y est
    // omise de même (`shows_retained_earnings_line`, partagé par les deux rendus).
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet/export?format=csv&fiscalYearId={}",
            seed.fy_id
        )))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let csv = resp.text().await.unwrap();
    assert!(
        csv.contains("Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde"),
        "{csv}"
    );
    assert!(csv.contains(";2970;"), "{csv}");
    assert!(!csv.contains("Résultat reporté"), "{csv}");
}

/// AC-A happy path bis (P3-BH3-5) : report d'ouverture NÉGATIF (perte
/// reportée) = **débit** sur le compte de rôle RetainedEarnings. L'équilibre
/// tient (100 débit actifs + 20 débit report = 50 crédit dettes + 70 crédit
/// capital) et l'equity affiche un solde débiteur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_happy_path_negative_retained_loss(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let capital = create_acc(
        &pool,
        seed.user_id,
        seed.company_id,
        "2800",
        "Capital",
        AccountType::Liability,
        Some(AccountRole::EquityCapital),
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "100.00", "0"),
            line(seed.retained, "20.00", "0"),
            line(seed.liability, "0", "50.00"),
            line(capital, "0", "70.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/balance-sheet?fiscalYearId={}",
            seed.fy_id
        )))
        .header("Authorization", auth(&token))
        .send()
        .await
        .unwrap();
    let bs: Value = resp.json().await.unwrap();
    let equity = bs["equity"].as_array().unwrap();
    let physical = equity
        .iter()
        .find(|a| a["accountNumber"] == "2970")
        .expect("compte 2970 dans equity");
    let physical_balance: Decimal = physical["balance"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        physical_balance,
        dec!(-20),
        "solde equity débiteur (perte reportée)"
    );
    assert_eq!(bs["equationHolds"], true);
}

// ===========================================================================
// POST — gardes de validation (AC-B)
// ===========================================================================

/// Body déséquilibré → 400 `ENTRY_UNBALANCED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_unbalanced_400_entry_unbalanced(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(seed.retained, "0", "900.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ENTRY_UNBALANCED");
}

/// Exactement 1 ligne → 400 `VALIDATION_ERROR` `EntryNeedsTwoLines`
/// (P3-ECH-LOW-3 : UNE ligne, pas 2 dont une vide qui donnerait
/// `EntryLineDebitCreditExclusive`). Assert du **message** distinct.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_single_line_400_needs_two_lines(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [ line(seed.asset, "100.00", "0") ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("deux lignes"),
        "message EntryNeedsTwoLines attendu, obtenu: {msg}"
    );
}

/// Montant négatif → 400 `VALIDATION_ERROR` `EntryNegativeAmount` (assert message).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_negative_amount_400(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "-100.00", "0"),
            line(seed.retained, "0", "-100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("négatif"),
        "message EntryNegativeAmount attendu, obtenu: {msg}"
    );
}

/// `{ lines: [] }` → 400 `VALIDATION_ERROR`, PAS 500 (garde `ids.is_empty()`
/// dans `lock_types_by_ids_in_tx`, P3-ECH-LOW-1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_empty_lines_400_not_500(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let _seed = seed_ready(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// Ligne sur un compte Revenue → 400 `VALIDATION_ERROR` avec le **message**
/// `error-opening-balances-non-balance-account` (garde D4 — le code reste
/// `VALIDATION_ERROR`, P3-AA-1/BH3-6).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_revenue_account_400_non_balance_account(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let revenue = create_acc(
        &pool,
        seed.user_id,
        seed.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
        None,
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "100.00", "0"),
            line(revenue, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("comptes de bilan"),
        "message non-balance-account attendu, obtenu: {msg}"
    );
}

/// Jumeau `Expense` de `post_revenue_account_400_non_balance_account` (Story
/// 53-3, AC-2) : même verdict, même message, aucune écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_expense_account_400_non_balance_account(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let expense = create_acc(
        &pool,
        seed.user_id,
        seed.company_id,
        "4000",
        "Charges",
        AccountType::Expense,
        None,
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(expense, "100.00", "0"),
            line(seed.retained, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("comptes de bilan"),
        "message non-balance-account attendu, obtenu: {msg}"
    );
    assert_eq!(
        journal_entries::count_by_company(&pool, seed.company_id)
            .await
            .unwrap(),
        0,
        "aucune écriture d'ouverture"
    );
}

/// Story 53-3, AC-5 (e) — **D3** : le contrôle du type se fait sous verrou,
/// donc **après** `accounting::validate`. Une requête qui cumule un compte de
/// résultat et un refus de `validate` rend le refus de `validate`, avec son
/// code machine (statut 400 inchangé). Épingle la décision Q1 du 2026-11-25.
async fn post_revenue_plus(
    pool: &MySqlPool,
    lignes: impl FnOnce(&Seed, i64) -> Vec<Value>,
) -> Value {
    let (app, token) = bootstrap_admin(pool).await;
    let seed = seed_ready(pool).await;
    let revenue = create_acc(
        pool,
        seed.user_id,
        seed.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
        None,
    )
    .await;
    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": lignes(&seed, revenue) }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    resp.json().await.unwrap()
}

/// (1) compte de résultat + déséquilibre → `ENTRY_UNBALANCED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn d3_revenue_et_desequilibre_rend_entry_unbalanced(pool: MySqlPool) {
    let body = post_revenue_plus(&pool, |seed, revenue| {
        vec![line(seed.asset, "100.00", "0"), line(revenue, "0", "50.00")]
    })
    .await;
    assert_eq!(body["error"]["code"], "ENTRY_UNBALANCED", "{body}");
}

/// (2) compte de résultat + partie en devise jugée par `validate` (cours **et**
/// débit fournis, montant en devise négatif) → `FX_VALUE_OUT_OF_RANGE`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn d3_revenue_et_partie_en_devise_invalide_rend_fx(pool: MySqlPool) {
    let body = post_revenue_plus(&pool, |seed, revenue| {
        vec![
            json!({ "accountId": seed.asset, "debit": "4.40", "credit": "0",
                    "foreign": { "amount": "-5", "rate": "0.88" } }),
            line(revenue, "0", "4.40"),
        ]
    })
    .await;
    assert_eq!(body["error"]["code"], "FX_VALUE_OUT_OF_RANGE", "{body}");
}

/// (3) compte de résultat + une seule ligne → message de `validate`, non
/// « comptes de bilan » ; le code reste `VALIDATION_ERROR`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn d3_revenue_et_une_seule_ligne_rend_le_message_de_validate(pool: MySqlPool) {
    let body = post_revenue_plus(&pool, |_seed, revenue| vec![line(revenue, "0", "100.00")]).await;
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR", "{body}");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        !msg.contains("comptes de bilan"),
        "le message doit être celui de validate, obtenu: {msg}"
    );
}

/// Company avec ≥1 écriture (posée dans un exercice POSTÉRIEUR, pas le
/// premier — garde company-wide P3-BH3-1) → 409 avec le **message** distinct
/// `already-has-entries` (le code `ILLEGAL_STATE_TRANSITION` est partagé,
/// P1-H1-BH — c'est le message qu'on asserte).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_already_has_entries_409_distinct_message(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let fy_later = create_fy(&pool, seed.user_id, seed.company_id, 2027).await;
    post_normal_entry(
        &pool,
        &seed,
        fy_later,
        NaiveDate::from_ymd_opt(2027, 3, 1).unwrap(),
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(seed.retained, "0", "1000.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("contient déjà des écritures"),
        "message distinct already-has-entries attendu, obtenu: {msg}"
    );
}

/// Aucun exercice → 400 `VALIDATION_ERROR` (assert message no-fiscal-year).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_no_fiscal_year_400(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let (user_id, company_id) = admin_ids(&pool).await;
    // Comptes mais AUCUN exercice.
    let asset = create_acc(
        &pool,
        user_id,
        company_id,
        "1000",
        "Banque",
        AccountType::Asset,
        None,
    )
    .await;
    let liab = create_acc(
        &pool,
        user_id,
        company_id,
        "2000",
        "Dettes",
        AccountType::Liability,
        None,
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(asset, "100.00", "0"),
            line(liab, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("Aucun exercice"),
        "message no-fiscal-year attendu, obtenu: {msg}"
    );
}

/// Premier exercice Closed → 400 avec le message distinct 14-4
/// `first-year-closed` — code `VALIDATION_ERROR`, PAS `FISCAL_YEAR_CLOSED`
/// (P3-AA-2 : pré-check handler et re-check sous-lock épinglés au même outcome).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_first_year_closed_400_distinct_message(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    fiscal_years::close(
        &pool,
        Acteur::utilisateur(seed.user_id),
        seed.company_id,
        seed.fy_id,
    )
    .await
    .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "100.00", "0"),
            line(seed.retained, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "VALIDATION_ERROR",
        "code VALIDATION_ERROR (pas FISCAL_YEAR_CLOSED), P3-AA-2"
    );
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("premier exercice est clôturé"),
        "message distinct first-year-closed attendu, obtenu: {msg}"
    );
}

/// Cross-tenant : une ligne référence un compte d'une AUTRE company →
/// l'id absent du résultat de la garde de type retombe dans `create_in_tx` →
/// 400 `INACTIVE_OR_INVALID_ACCOUNTS` (PAS `non-balance-account`, P3-AA-1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_cross_tenant_account_inactive_or_invalid(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    // Compte Asset d'une autre company (passe la garde de type par absence).
    let other_company = kesh_db::repositories::companies::create(
        &pool,
        kesh_db::entities::NewCompany {
            name: "Autre SA".into(),
            first_name: None,
            last_name: None,
            address_structured: kesh_db::entities::address::StructuredAddress {
                street: "X".into(),
                building: String::new(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: kesh_db::entities::OrgType::Independant,
            accounting_language: kesh_db::entities::Language::Fr,
            instance_language: kesh_db::entities::Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;
    let other_user = kesh_db::repositories::users::create(
        &pool,
        kesh_db::entities::NewUser {
            username: "other-admin".into(),
            password_hash: "$argon2id$v=19$m=19456,t=2,p=1$YWFhYWFhYWFhYWFhYWFhYQ$0000000000000000000000000000000000000000000".into(),
            role: kesh_db::entities::Role::Admin,
            active: true,
            company_id: other_company,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let foreign_asset = create_acc(
        &pool,
        other_user,
        other_company,
        "1000",
        "Banque étrangère",
        AccountType::Asset,
        None,
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "100.00", "0"),
            line(foreign_asset, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INACTIVE_OR_INVALID_ACCOUNTS");
}

/// Story 15-5a — un compte de bilan de la société, actif, mais NON imputable.
/// Il ne diffère d'un compte accepté que par `postable`.
async fn create_non_postable_acc(
    pool: &MySqlPool,
    seed: &Seed,
    number: &str,
    account_type: AccountType,
) -> i64 {
    accounts::create(
        pool,
        Acteur::utilisateur(seed.user_id),
        NewAccount {
            company_id: seed.company_id,
            number: number.into(),
            name: "Regroupement".into(),
            account_type,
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
    .unwrap()
    .id
}

/// Story 15-5a (AC5, T6, finding P3 F-1) — UNE ligne d'ouverture sur un compte
/// non imputable : 400 `ACCOUNT_NOT_POSTABLE`, le détail nomme le compte, et le
/// message — résolu par le sélecteur Fluent, ce montage appelant
/// `init_error_i18n` — est au SINGULIER, sans « archivé » ni « invalide ».
///
/// ⚠️ C'est le seul test qui éprouve le pont `count`/`numbers` du bras API :
/// `count` passé en chaîne ou omis ferait retomber le sélecteur sur `*[other]`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_non_postable_account_is_named_singular(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let group = create_non_postable_acc(&pool, &seed, "2100", AccountType::Liability).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "100.00", "0"),
            line(group, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_POSTABLE");
    assert_eq!(
        body["error"]["details"]["rejected"],
        json!([{ "accountId": group, "accountNumber": "2100" }])
    );
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(msg.starts_with("Le compte "), "singulier attendu : {msg}");
    assert!(msg.contains("2100"), "le numéro doit être nommé : {msg}");
    assert!(
        !msg.contains("archiv") && !msg.contains("invalide"),
        "le message ne doit dire ni archivé ni invalide : {msg}"
    );
}

/// Story 15-5a (AC5, T6) — DEUX comptes non imputables : le message est au
/// PLURIEL et nomme les deux numéros dans l'ordre lexicographique (C31) ; le
/// détail les porte dans le même ordre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_two_non_postable_accounts_are_named_plural(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let liab_group = create_non_postable_acc(&pool, &seed, "2100", AccountType::Liability).await;
    let asset_group = create_non_postable_acc(&pool, &seed, "10000", AccountType::Asset).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(liab_group, "0", "100.00"),
            line(asset_group, "100.00", "0"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_POSTABLE");
    assert_eq!(
        body["error"]["details"]["rejected"],
        json!([
            { "accountId": asset_group, "accountNumber": "10000" },
            { "accountId": liab_group, "accountNumber": "2100" },
        ])
    );
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(msg.starts_with("Les comptes "), "pluriel attendu : {msg}");
    assert!(
        msg.contains("10000, 2100"),
        "numéros dans l'ordre C31 : {msg}"
    );
}

// ===========================================================================
// POST — RBAC
// ===========================================================================

/// Consultation → 403 ; non-auth → 401.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_rbac_consultation_403_unauth_401(pool: MySqlPool) {
    let (app, _token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let consultation_token = create_consultation_user_and_login(&app, &pool).await;

    let body = json!({ "lines": [
        line(seed.asset, "100.00", "0"),
        line(seed.retained, "0", "100.00"),
    ]});

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&consultation_token))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403, "Consultation → 403");

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "non-auth → 401");
}

// ===========================================================================
// GET /status — les 4 reasons + RBAC (P1-M1-AA / P1-L-4)
// ===========================================================================

async fn get_status(app: &TestApp, token: &str) -> Value {
    let resp = app
        .client
        .get(app.url("/api/v1/opening-balances/status"))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

/// `NO_FISCAL_YEAR` : aucun exercice.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_no_fiscal_year(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let body = get_status(&app, &token).await;
    assert_eq!(body["reason"], "NO_FISCAL_YEAR");
    assert_eq!(body["canEnter"], false);
    assert!(body["fiscalYear"].is_null());
}

/// `READY` : premier exercice Open + company vierge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_ready(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let body = get_status(&app, &token).await;
    assert_eq!(body["reason"], "READY");
    assert_eq!(body["canEnter"], true);
    assert_eq!(body["fiscalYear"]["id"].as_i64(), Some(seed.fy_id));
    assert_eq!(body["fiscalYear"]["startDate"], "2026-01-01");
    assert_eq!(body["fiscalYear"]["status"], "Open");
}

/// `FIRST_YEAR_CLOSED` : premier exercice clos (prioritaire sur
/// ALREADY_HAS_ENTRIES dans l'ordre d'évaluation).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_first_year_closed(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    fiscal_years::close(
        &pool,
        Acteur::utilisateur(seed.user_id),
        seed.company_id,
        seed.fy_id,
    )
    .await
    .unwrap();
    let body = get_status(&app, &token).await;
    assert_eq!(body["reason"], "FIRST_YEAR_CLOSED");
    assert_eq!(body["canEnter"], false);
    assert_eq!(body["fiscalYear"]["status"], "Closed");
}

/// `ALREADY_HAS_ENTRIES` : une écriture dans un exercice QUELCONQUE (ici un
/// exercice postérieur, pas le premier — garde company-wide P3-BH3-1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_already_has_entries_any_fiscal_year(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let fy_later = create_fy(&pool, seed.user_id, seed.company_id, 2027).await;
    post_normal_entry(
        &pool,
        &seed,
        fy_later,
        NaiveDate::from_ymd_opt(2027, 3, 1).unwrap(),
    )
    .await;

    let body = get_status(&app, &token).await;
    assert_eq!(body["reason"], "ALREADY_HAS_ENTRIES");
    assert_eq!(body["canEnter"], false);
    // Le premier exercice (2026) reste rapporté — c'est lui qui daterait
    // l'écriture, l'écran affiche l'état verrouillé.
    assert_eq!(body["fiscalYear"]["id"].as_i64(), Some(seed.fy_id));
}

/// RBAC `GET /status` (P1-L-4) : Consultation → 403 ; non-auth → 401.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_rbac_consultation_403_unauth_401(pool: MySqlPool) {
    let (app, _token) = bootstrap_admin(&pool).await;
    let _seed = seed_ready(&pool).await;
    let consultation_token = create_consultation_user_and_login(&app, &pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/opening-balances/status"))
        .header("Authorization", auth(&consultation_token))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403, "Consultation → 403");

    let resp = app
        .client
        .get(app.url("/api/v1/opening-balances/status"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "non-auth → 401");
}

// ===========================================================================
// Course concurrente (P1-M3-BH) — deux POST simultanés
// ===========================================================================

/// Deux générations HTTP simultanées sur la même company vierge : exactement
/// une réussit (201), l'autre reçoit 409 `ALREADY_HAS_ENTRIES` — état final =
/// UNE écriture (sérialisation par `fiscal_years FOR UPDATE`, miroir de
/// l'ancien `reopen_close_concurrent_is_serialized` de 14-2, course libre
/// remplacée par la Story 15-12a — test 13 a de `fiscal_years_repository.rs`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_concurrent_generation_only_one_succeeds(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let body = json!({ "lines": [
        line(seed.asset, "1000.00", "0"),
        line(seed.retained, "0", "1000.00"),
    ]});

    let req1 = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&body)
        .send();
    let req2 = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&body)
        .send();

    let (r1, r2) = tokio::join!(req1, req2);
    let r1 = r1.unwrap();
    let r2 = r2.unwrap();
    let statuses = [r1.status().as_u16(), r2.status().as_u16()];

    assert_eq!(
        statuses.iter().filter(|s| **s == 201).count(),
        1,
        "exactement un 201, obtenu {statuses:?}"
    );
    assert_eq!(
        statuses.iter().filter(|s| **s == 409).count(),
        1,
        "exactement un 409, obtenu {statuses:?}"
    );

    // État final : UNE seule écriture, pas de doublon.
    let count = journal_entries::count_by_company(&pool, seed.company_id)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

// ===========================================================================
// Pass 3 code review — tests ajoutés
// ===========================================================================

/// Amendement D6 (ECH3-2) : premier exercice CLOS **et** company avec
/// écritures → `ALREADY_HAS_ENTRIES` (pas `FIRST_YEAR_CLOSED`) — rouvrir
/// l'exercice (opération Admin réglementaire) ne débloquerait pas l'écran, le
/// message `first-year-closed` serait un mauvais conseil. Verrouille la
/// précédence `ALREADY_HAS_ENTRIES` > `FIRST_YEAR_CLOSED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_closed_with_entries_reports_already_has_entries(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    post_normal_entry(
        &pool,
        &seed,
        seed.fy_id,
        NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
    )
    .await;
    fiscal_years::close(
        &pool,
        Acteur::utilisateur(seed.user_id),
        seed.company_id,
        seed.fy_id,
    )
    .await
    .unwrap();

    let body = get_status(&app, &token).await;
    assert_eq!(
        body["reason"], "ALREADY_HAS_ENTRIES",
        "clos + écritures → ALREADY_HAS_ENTRIES prime (amendement D6, ECH3-2)"
    );
    assert_eq!(body["canEnter"], false);
    assert_eq!(body["fiscalYear"]["status"], "Closed");
}

/// P1-H1 discriminant (BH3-2) : une company de langue comptable ALLEMANDE
/// reçoit une description en de-CH — PAS la locale serveur globale (fr-CH en
/// test). Toutes les autres fixtures étant `Language::Fr` (identique à la
/// locale serveur), seul ce test distingue `Locale::from(accounting_language)`
/// d'un fallback silencieux sur la locale serveur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_description_uses_company_accounting_language(pool: MySqlPool) {
    use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};

    let app = spawn_app(pool.clone()).await;

    // Company ALLEMANDE + comptable dédié (login réel).
    let de_company = kesh_db::repositories::companies::create(
        &pool,
        NewCompany {
            name: "Deutsche AG".into(),
            first_name: None,
            last_name: None,
            address_structured: kesh_db::entities::address::StructuredAddress {
                street: "X".into(),
                building: String::new(),
                postal_code: "8000".into(),
                city: "Zürich".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::De,
            instance_language: Language::De,
        },
    )
    .await
    .unwrap()
    .id;

    let password_plain = "de-comptable-pw-12345";
    let hash = kesh_api::auth::password::hash_password(password_plain).expect("hash");
    let de_user = kesh_db::repositories::users::create(
        &pool,
        NewUser {
            username: "de-comptable".into(),
            password_hash: hash,
            role: Role::Comptable,
            active: true,
            company_id: de_company,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;

    let _fy = create_fy(&pool, de_user, de_company, 2026).await;
    let asset = create_acc(
        &pool,
        de_user,
        de_company,
        "1000",
        "Bank",
        AccountType::Asset,
        None,
    )
    .await;
    let retained = create_acc(
        &pool,
        de_user,
        de_company,
        "2970",
        "Gewinnvortrag",
        AccountType::Liability,
        Some(AccountRole::RetainedEarnings),
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "de-comptable", "password": password_plain }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let token = body["accessToken"].as_str().unwrap().to_string();

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(asset, "1000.00", "0"),
            line(retained, "0", "1000.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["description"], "Eröffnungsbilanz — Anfangssaldi",
        "description en de-CH (langue comptable de la company), pas fr-CH (locale serveur)"
    );

    // Story 25-7 (revue de code P4, F4-1) : le COMPLÉMENT aussi prend la langue
    // comptable de la société, pas la locale du serveur.
    let forgotten = create_acc(
        &pool,
        de_user,
        de_company,
        "1020",
        "Post",
        AccountType::Asset,
        None,
    )
    .await;
    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances/complete"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [line(forgotten, "40.00", "0")] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["description"], "Ergänzung der Anfangssaldi");
}

/// Pass 4 (BH4/ECH4 convergés) : le POST rend le MÊME verdict que
/// `GET /status` sur « premier exercice clos + écritures » — 409
/// `ALREADY_HAS_ENTRIES` (message distinct), PAS le 400 `first-year-closed`
/// dont le conseil « rouvrez » ne débloquerait rien. Verrouille la priorité
/// amendée ECH3-2 sur le chemin d'écriture (pré-check handler ET repo).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_closed_with_entries_409_already_has_entries(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    post_normal_entry(
        &pool,
        &seed,
        seed.fy_id,
        NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
    )
    .await;
    fiscal_years::close(
        &pool,
        Acteur::utilisateur(seed.user_id),
        seed.company_id,
        seed.fy_id,
    )
    .await
    .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "100.00", "0"),
            line(seed.retained, "0", "100.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        409,
        "ALREADY_HAS_ENTRIES prime sur first-year-closed"
    );
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        msg.contains("contient déjà des écritures"),
        "message already-has-entries attendu (pas « rouvrez »), obtenu: {msg}"
    );
}

// ===========================================================================
// Story 25-7 (#445) — compléter un compte oublié
// ===========================================================================

/// Génère l'ouverture 1000 / 2970 par l'API : la société n'est plus vierge,
/// 2000 reste jamais mouvementé.
async fn generate_opening(app: &TestApp, token: &str, seed: &Seed) {
    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(seed.retained, "0", "1000.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
}

async fn post_complete(app: &TestApp, token: &str, body: Value) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances/complete"))
        .header("Authorization", auth(token))
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// 201 : le passif oublié, contrepartie au débit du report, date de
/// l'ouverture (branche a), libellé dans la langue comptable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_happy_path_counterpart_on_retained_earnings(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    generate_opening(&app, &token, &seed).await;

    let (status, body) = post_complete(
        &app,
        &token,
        json!({ "lines": [{ "accountId": seed.liability, "credit": "30.00" }] }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["journal"], "OD");
    assert_eq!(body["entryDate"], "2026-01-01");
    assert_eq!(body["description"], "Complément des soldes de départ");
    let lines = body["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 2);
    let on = |id: i64| lines.iter().find(|l| l["accountId"] == id).unwrap();
    assert_eq!(
        Decimal::from_str_exact(on(seed.liability)["credit"].as_str().unwrap()).unwrap(),
        dec!(30)
    );
    assert_eq!(
        Decimal::from_str_exact(on(seed.retained)["debit"].as_str().unwrap()).unwrap(),
        dec!(30)
    );
}

/// Chaque code de l'AC 5, avec son statut HTTP.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_each_refusal_has_its_code(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    // Société vierge.
    let (s, b) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "1")] }),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str().unwrap()),
        (409, "OPENING_COMPLEMENT_NO_ENTRIES")
    );

    generate_opening(&app, &token, &seed).await;
    let revenue = create_acc(
        &pool,
        seed.user_id,
        seed.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
        None,
    )
    .await;

    let cases: Vec<(Value, u16, &str)> = vec![
        (json!({ "lines": [] }), 400, "OPENING_COMPLEMENT_NO_LINES"),
        (
            json!({ "lines": (0..500).map(|i| line(i, "1", "0")).collect::<Vec<_>>() }),
            400,
            "OPENING_COMPLEMENT_TOO_MANY_LINES",
        ),
        (
            json!({ "lines": [line(seed.liability, "1", "1")] }),
            400,
            "OPENING_COMPLEMENT_INVALID_AMOUNT",
        ),
        (
            json!({ "lines": [line(seed.liability, "0.00001", "0")] }),
            400,
            "OPENING_COMPLEMENT_INVALID_AMOUNT",
        ),
        (
            json!({ "lines": [line(seed.liability, "1", "0"), line(seed.liability, "0", "1")] }),
            400,
            "OPENING_COMPLEMENT_DUPLICATE_ACCOUNT",
        ),
        (
            json!({ "lines": [line(seed.asset, "1", "0")] }),
            409,
            "OPENING_COMPLEMENT_ACCOUNT_MOVED",
        ),
        (
            json!({ "lines": [line(revenue, "1", "0")] }),
            400,
            "OPENING_COMPLEMENT_NOT_BALANCE_ACCOUNT",
        ),
        (
            json!({ "lines": [line(999_999, "1", "0")] }),
            400,
            "OPENING_COMPLEMENT_ACCOUNT_INVALID",
        ),
        (
            json!({ "lines": [line(seed.retained, "0", "1")] }),
            400,
            "OPENING_COMPLEMENT_RETAINED_EARNINGS_LINE",
        ),
    ];
    for (body, status, code) in cases {
        let (s, b) = post_complete(&app, &token, body).await;
        assert_eq!(
            (s, b["error"]["code"].as_str().unwrap_or("?")),
            (status, code),
            "{b}"
        );
    }

    // Le compte fautif est NOMMÉ par son numéro.
    let (_, b) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.asset, "1", "0")] }),
    )
    .await;
    assert!(
        b["error"]["message"].as_str().unwrap().contains("1000"),
        "{b}"
    );

    // Compte de report non imputable, puis sans rôle.
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(seed.retained)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "1")] }),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str().unwrap()),
        (409, "OPENING_COMPLEMENT_RETAINED_EARNINGS_NOT_POSTABLE")
    );
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(seed.retained)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "1")] }),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str().unwrap()),
        (409, "OPENING_COMPLEMENT_NO_RETAINED_EARNINGS")
    );

    // Date : aujourd'hui verrouillé (cas défensif, posé directement), puis
    // aucun exercice ouvert. ⛔ Indépendant de l'horloge (revue de code P2,
    // F-1) : un exercice couvre TOUJOURS le jour réel — sans lui, à partir du
    // 2027-01-01, l'exercice 2026 du montage ne couvrirait plus `today` et la
    // route rendrait `NO_OPEN_FISCAL_YEAR` avant `DATE_LOCKED`.
    // Story 35-5a — le jour du serveur (horloge de test, jour suisse), que la
    // route juge : au jour UTC, la nuit, la borne tombait la veille.
    let today = crate::common::jour::aujourd_hui_test();
    if today.year() != 2026 {
        create_fy(&pool, seed.user_id, seed.company_id, today.year()).await;
    }
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(today)
        .bind(seed.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "1")] }),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str().unwrap()),
        (409, "OPENING_COMPLEMENT_DATE_LOCKED")
    );
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE company_id = ?")
        .bind(seed.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "1")] }),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str().unwrap()),
        (409, "OPENING_COMPLEMENT_NO_OPEN_FISCAL_YEAR")
    );
}

/// Isolation : le compte d'une autre société est refusé comme inconnu, sans
/// en révéler le numéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_foreign_account_is_invalid(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    generate_opening(&app, &token, &seed).await;
    let other: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let foreign: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1999', 'Étranger', 'Asset')",
    )
    .bind(other)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let (s, b) = post_complete(&app, &token, json!({ "lines": [line(foreign, "1", "0")] })).await;
    assert_eq!(
        (s, b["error"]["code"].as_str().unwrap()),
        (400, "OPENING_COMPLEMENT_ACCOUNT_INVALID")
    );
    let message = b["error"]["message"].as_str().unwrap();
    assert!(!message.contains("1999"), "{b}");
    // Le refus nomme l'identifiant que le client a envoyé (revue de code P2, R-L4b).
    assert!(message.contains(&format!("#{foreign}")), "{b}");
}

/// Consultation → 403 ; non-auth → 401.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_rbac_consultation_403_unauth_401(pool: MySqlPool) {
    let (app, _token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let consultation = create_consultation_user_and_login(&app, &pool).await;
    let body = json!({ "lines": [line(seed.liability, "0", "1")] });
    let (s, _) = post_complete(&app, &consultation, body.clone()).await;
    assert_eq!(s, 403);
    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances/complete"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

/// Le status annonce le mode « compléter » sans toucher aux champs existants.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn status_announces_complement(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let body = get_status(&app, &token).await;
    assert_eq!(
        (body["reason"].as_str(), body["canEnter"].as_bool()),
        (Some("READY"), Some(true))
    );
    assert_eq!(body["canComplete"], false);
    assert_eq!(body["completeReason"], "NO_ENTRIES");

    generate_opening(&app, &token, &seed).await;
    let body = get_status(&app, &token).await;
    assert_eq!(body["reason"], "ALREADY_HAS_ENTRIES");
    assert_eq!(body["canComplete"], true);
    assert_eq!(body["completeReason"], "READY");
    assert_eq!(body["complementDate"], "2026-01-01");
    assert_eq!(body["complementDateKind"], "OPENING_DAY");
    assert_eq!(body["retainedEarningsAccount"]["number"], "2970");
    let numbers: Vec<&str> = body["completableAccounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["number"].as_str().unwrap())
        .collect();
    assert_eq!(numbers, vec!["2000"]);

    let (s, _) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "1")] }),
    )
    .await;
    assert_eq!(s, 201);
    let body = get_status(&app, &token).await;
    assert_eq!(body["canComplete"], false);
    assert_eq!(body["completeReason"], "NO_COMPLETABLE_ACCOUNT");
}

// ===========================================================================
// Story 15-8a (#532) — l'écriture d'ouverture et le complément se MODIFIENT
// ===========================================================================

/// `PUT /journal-entries/{id}` avec un corps JSON, rend (statut, corps).
async fn put_entry(app: &TestApp, token: &str, id: i64, body: &Value) -> (u16, Value) {
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/journal-entries/{id}")))
        .header("Authorization", auth(token))
        .json(body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// Corps de `PUT` bâti depuis une réponse d'écriture (forme du `POST`).
fn put_body(entry: &Value, lines: Vec<Value>) -> Value {
    json!({
        "entryDate": entry["entryDate"],
        "journal": entry["journal"],
        "description": entry["description"],
        "version": entry["version"],
        "lines": lines,
    })
}

/// AC 2 · AC 11 · D6 — **le cas déclencheur de #532** : l'écriture d'ouverture
/// générée par `POST /opening-balances` se corrige par `PUT` en INVERSANT débit
/// et crédit. L'écran reste en mode « compléter » (`ALREADY_HAS_ENTRIES`) ; une
/// modification qui RETIRE la ligne d'un compte le rend de nouveau complétable ;
/// le complément se modifie comme l'ouverture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_opening_entry_is_corrected_by_modification(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(seed.liability, "0", "400.00"),
            line(seed.retained, "0", "600.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let ouverture: Value = resp.json().await.unwrap();
    let id = ouverture["id"].as_i64().unwrap();

    // (AC 2) Débit et crédit inversés sur les trois lignes.
    let inverse = put_body(
        &ouverture,
        vec![
            line(seed.asset, "0", "1000.00"),
            line(seed.liability, "400.00", "0"),
            line(seed.retained, "600.00", "0"),
        ],
    );
    let (status, body) = put_entry(&app, &token, id, &inverse).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["id"], ouverture["id"]);
    assert_eq!(body["entryNumber"], ouverture["entryNumber"]);
    assert_eq!(body["fiscalYearId"], ouverture["fiscalYearId"]);
    assert_eq!(body["createdAt"], ouverture["createdAt"]);
    assert_eq!(
        body["version"].as_i64(),
        Some(ouverture["version"].as_i64().unwrap() + 1)
    );
    assert_eq!(body["lines"][0]["credit"], "1000.0000");
    assert_eq!(body["lines"][1]["debit"], "400.0000");

    // (AC 11) L'écran reste en mode « compléter ».
    let status_body = get_status(&app, &token).await;
    assert_eq!(status_body["reason"], "ALREADY_HAS_ENTRIES");

    // (AC 11) Retirer la ligne du passif 2000 le rend de nouveau complétable.
    let sans_passif = put_body(
        &body,
        vec![
            line(seed.asset, "600.00", "0"),
            line(seed.retained, "0", "600.00"),
        ],
    );
    let (status, apres) = put_entry(&app, &token, id, &sans_passif).await;
    assert_eq!(status, 200, "{apres}");
    let status_body = get_status(&app, &token).await;
    let numbers: Vec<&str> = status_body["completableAccounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["number"].as_str().unwrap())
        .collect();
    assert!(
        numbers.contains(&"2000"),
        "2000 redevient complétable : {numbers:?}"
    );

    // (AC 11) Le complément se modifie comme l'ouverture.
    let (s, complement) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(seed.liability, "0", "400.00")] }),
    )
    .await;
    assert_eq!(s, 201, "{complement}");
    let complement_id = complement["id"].as_i64().unwrap();
    let lignes: Vec<Value> = complement["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            json!({
                "accountId": l["accountId"],
                "debit": if l["debit"] == "0.0000" { "0".to_string() } else { "450.00".to_string() },
                "credit": if l["credit"] == "0.0000" { "0".to_string() } else { "450.00".to_string() },
            })
        })
        .collect();
    let (status, body) =
        put_entry(&app, &token, complement_id, &put_body(&complement, lignes)).await;
    assert_eq!(status, 200, "{body}");
}

// ===========================================================================
// Story 15-8b (#532) — l'écriture d'ouverture et le complément se SUPPRIMENT
// ===========================================================================

/// `DELETE /journal-entries/{id}`, rend (statut, corps).
async fn delete_entry(app: &TestApp, token: &str, id: i64) -> (u16, Value) {
    let resp = app
        .client
        .delete(app.url(&format!("/api/v1/journal-entries/{id}")))
        .header("Authorization", auth(token))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// `POST /opening-balances` 1000 / 2970, rend l'écriture créée.
async fn generate_opening_entry(app: &TestApp, token: &str, seed: &Seed) -> Value {
    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(seed.retained, "0", "1000.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    resp.json().await.unwrap()
}

/// AC 7 · D3 — **l'ouverture, seule écriture de la société, se supprime** : la
/// société redevient vierge, la génération est de nouveau proposée (`READY`)
/// et réussit — sous le **numéro 2** : le compteur de la 25-2-c ne réattribue
/// jamais un numéro (C-15-8-12, assumé).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deleting_the_only_opening_entry_reopens_the_generation_under_number_2(pool: MySqlPool) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;

    let ouverture = generate_opening_entry(&app, &token, &seed).await;
    assert_eq!(ouverture["entryNumber"].as_i64(), Some(1));
    assert_eq!(
        get_status(&app, &token).await["reason"],
        "ALREADY_HAS_ENTRIES"
    );

    let (status, body) = delete_entry(&app, &token, ouverture["id"].as_i64().unwrap()).await;
    assert_eq!(status, 204, "{body}");

    let status_body = get_status(&app, &token).await;
    assert_eq!(status_body["reason"], "READY");
    assert_eq!(status_body["canEnter"], true);

    let seconde = generate_opening_entry(&app, &token, &seed).await;
    assert_eq!(
        seconde["entryNumber"].as_i64(),
        Some(2),
        "le numéro 1 n'est jamais réattribué : {seconde}"
    );
}

/// AC 7 · D3 · finding F10 — **l'ouverture supprimée parmi d'autres
/// écritures** : la génération reste refusée ; un compte de l'ouverture **sans
/// autre mouvement** redevient complétable, un compte **mouvementé ailleurs**
/// (la banque) ne l'est pas — il se ressaisit par une OD. Le complément se
/// supprime (204) comme l'ouverture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deleting_the_opening_among_other_entries_makes_its_unmoved_accounts_completable(
    pool: MySqlPool,
) {
    let (app, token) = bootstrap_admin(&pool).await;
    let seed = seed_ready(&pool).await;
    let provision = create_acc(
        &pool,
        seed.user_id,
        seed.company_id,
        "2100",
        "Provision",
        AccountType::Liability,
        None,
    )
    .await;

    let resp = app
        .client
        .post(app.url("/api/v1/opening-balances"))
        .header("Authorization", auth(&token))
        .json(&json!({ "lines": [
            line(seed.asset, "1000.00", "0"),
            line(provision, "0", "400.00"),
            line(seed.retained, "0", "600.00"),
        ]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let ouverture: Value = resp.json().await.unwrap();
    // Une autre écriture mouvemente la banque (1000) et les dettes (2000).
    post_normal_entry(
        &pool,
        &seed,
        seed.fy_id,
        NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
    )
    .await;

    let (status, body) = delete_entry(&app, &token, ouverture["id"].as_i64().unwrap()).await;
    assert_eq!(status, 204, "{body}");

    let status_body = get_status(&app, &token).await;
    assert_eq!(
        status_body["reason"], "ALREADY_HAS_ENTRIES",
        "la génération reste refusée"
    );
    let numbers: Vec<&str> = status_body["completableAccounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["number"].as_str().unwrap())
        .collect();
    assert!(
        numbers.contains(&"2100"),
        "2100, sans autre mouvement, redevient complétable : {numbers:?}"
    );
    assert!(
        !numbers.contains(&"1000"),
        "1000, mouvementé ailleurs, ne redevient pas complétable : {numbers:?}"
    );

    // Le complément se supprime comme l'ouverture.
    let (s, complement) = post_complete(
        &app,
        &token,
        json!({ "lines": [line(provision, "0", "400.00")] }),
    )
    .await;
    assert_eq!(s, 201, "{complement}");
    let (status, body) = delete_entry(&app, &token, complement["id"].as_i64().unwrap()).await;
    assert_eq!(status, 204, "{body}");
}
