//! Story 74-4a — `GET /api/v1/accounts/{id}/summary` : le résumé d'un compte
//! pour la bulle d'information « i », à la frontière HTTP.
//!
//! Montage : deux exercices **décalés** (1er avril → 31 mars), pour qu'une
//! période prise à l'année civile au lieu de l'exercice se voie. Décor
//! synthétique. Chaque test nomme la mutation qu'il attrape.
#![allow(clippy::too_many_arguments)]

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{Months, NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::account::AccountType;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    ApiKeyScope, ForeignAmount, Language, NewAccount, NewApiKey, NewCompany, NewFiscalYear,
    NewJournalEntry, NewJournalEntryLine, NewUser, OrgType, RateProvenance, Role,
};
use kesh_db::repositories::{accounts, api_keys, companies, fiscal_years, journal_entries, users};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

// ============================================================
// Serveur
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// La réponse brute (statut et corps) du résumé.
    async fn raw(&self, token: &str, account: i64, date: Option<&str>) -> (u16, Value) {
        let path = match date {
            Some(d) => format!("/api/v1/accounts/{account}/summary?date={d}"),
            None => format!("/api/v1/accounts/{account}/summary"),
        };
        let resp = self
            .client
            .get(self.url(&path))
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        let body = resp.json().await.unwrap_or(Value::Null);
        (status, body)
    }

    /// Le résumé, `200` exigé.
    async fn summary(&self, token: &str, account: i64, date: Option<&str>) -> Value {
        let (status, body) = self.raw(token, account, date).await;
        assert_eq!(status, 200, "résumé du compte {account} : {body}");
        body
    }
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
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
// Lecture de la réponse
// ============================================================

fn dec_of(v: &Value) -> Decimal {
    v.as_str()
        .unwrap_or_else(|| panic!("montant attendu en chaîne, reçu {v}"))
        .parse()
        .unwrap_or_else(|e| panic!("{v} n'est pas un décimal : {e}"))
}

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

/// Les montants signés des derniers mouvements, dans l'ordre rendu.
fn amounts(body: &Value) -> Vec<Decimal> {
    body["lastMovements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| dec_of(&m["amount"]))
        .collect()
}

fn descriptions(body: &Value) -> Vec<String> {
    body["lastMovements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["description"].as_str().unwrap().to_string())
        .collect()
}

// ============================================================
// Montage
// ============================================================

struct Ctx {
    company_id: i64,
    user_id: i64,
    /// 2025-04-01 → 2026-03-31.
    fy1: i64,
    /// 2026-04-01 → 2027-03-31.
    fy2: i64,
    bank: i64,
    capital: i64,
    revenue: i64,
    jwt: String,
}

async fn new_company(pool: &MySqlPool, label: &str) -> i64 {
    companies::create(
        pool,
        NewCompany {
            name: label.into(),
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

async fn new_user(pool: &MySqlPool, label: &str, role: Role, company_id: i64) -> i64 {
    users::create(
        pool,
        NewUser {
            username: label.into(),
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

async fn new_fy(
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

async fn new_account(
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

/// Une écriture à deux lignes : `amount` au débit de `debit`, au crédit de
/// `credit`.
async fn post(
    pool: &MySqlPool,
    c: &Ctx,
    fy: i64,
    date: &str,
    description: &str,
    debit: i64,
    credit: i64,
    amount: Decimal,
) -> i64 {
    journal_entries::create(
        pool,
        fy,
        kesh_db::entities::audit_log::Acteur::utilisateur(c.user_id),
        NewJournalEntry {
            company_id: c.company_id,
            entry_date: d(date),
            journal: Journal::OD,
            description: description.into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: debit,
                    debit: amount,
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: credit,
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
    .unwrap()
    .entry
    .id
}

/// Une société, un administrateur, deux exercices décalés, trois comptes.
async fn setup(pool: &MySqlPool, label: &str) -> Ctx {
    let company_id = new_company(pool, label).await;
    let user_id = new_user(pool, &format!("{label}_admin"), Role::Admin, company_id).await;
    let fy1 = new_fy(
        pool,
        user_id,
        company_id,
        "2025/26",
        d("2025-04-01"),
        d("2026-03-31"),
    )
    .await;
    let fy2 = new_fy(
        pool,
        user_id,
        company_id,
        "2026/27",
        d("2026-04-01"),
        d("2027-03-31"),
    )
    .await;
    let bank = new_account(
        pool,
        user_id,
        company_id,
        "1020",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let capital = new_account(
        pool,
        user_id,
        company_id,
        "2800",
        "Capital",
        AccountType::Liability,
    )
    .await;
    let revenue = new_account(
        pool,
        user_id,
        company_id,
        "3200",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    Ctx {
        company_id,
        user_id,
        fy1,
        fy2,
        bank,
        capital,
        revenue,
        jwt: forge_jwt(user_id, "Admin", company_id),
    }
}

// ============================================================
// AC-1 — la période et les soldes
// ============================================================

/// Mutations : `from` au 1er janvier de l'année civile (le compte de produits
/// ouvrirait à 100) ; borne `<=` de la date en `<` (le mouvement du 30 juin
/// manquerait).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac1_periode_de_l_exercice_et_soldes(pool: MySqlPool) {
    let c = setup(&pool, "periode").await;
    post(
        &pool,
        &c,
        c.fy1,
        "2025-06-01",
        "Vente N-1",
        c.bank,
        c.revenue,
        dec!(100),
    )
    .await;
    post(
        &pool,
        &c,
        c.fy1,
        "2026-02-15",
        "Vente février",
        c.bank,
        c.revenue,
        dec!(20),
    )
    .await;
    post(
        &pool,
        &c,
        c.fy2,
        "2026-05-01",
        "Vente mai",
        c.bank,
        c.revenue,
        dec!(40),
    )
    .await;
    post(
        &pool,
        &c,
        c.fy2,
        "2026-06-30",
        "Vente juin",
        c.bank,
        c.revenue,
        dec!(10),
    )
    .await;
    post(
        &pool,
        &c,
        c.fy2,
        "2026-07-01",
        "Vente juillet",
        c.bank,
        c.revenue,
        dec!(7),
    )
    .await;
    let app = spawn_app(pool).await;

    let bank = app.summary(&c.jwt, c.bank, Some("2026-06-30")).await;
    assert_eq!(bank["accountId"], c.bank);
    assert_eq!(bank["number"], "1020");
    assert_eq!(bank["name"], "Banque");
    assert_eq!(bank["date"], "2026-06-30");
    assert_eq!(bank["from"], "2026-04-01", "{bank}");
    assert_eq!(bank["fiscalYear"]["id"], c.fy2);
    assert_eq!(bank["fiscalYear"]["name"], "2026/27");
    assert_eq!(bank["fiscalYear"]["startDate"], "2026-04-01");
    assert_eq!(bank["fiscalYear"]["endDate"], "2027-03-31");
    assert_eq!(bank["balanceSide"], "debit");
    assert_eq!(dec_of(&bank["opening"]), dec!(120), "bilan : cumul de N-1");
    assert_eq!(dec_of(&bank["balance"]), dec!(170), "{bank}");
    // Le guide de l'API promet quatre décimales, comme le grand livre.
    assert_eq!(bank["balance"], "170.0000", "{bank}");
    assert_eq!(bank["lastMovements"][0]["amount"], "10.0000", "{bank}");
    assert_eq!(bank["movementCount"], 2);
    // L'écriture du jour même est la plus récente des mouvements ; celle du
    // lendemain n'y est pas (borne `<=` de la date).
    assert_eq!(
        descriptions(&bank),
        vec!["Vente juin".to_string(), "Vente mai".to_string()],
        "{bank}"
    );

    let rev = app.summary(&c.jwt, c.revenue, Some("2026-06-30")).await;
    assert_eq!(rev["balanceSide"], "credit");
    assert_eq!(
        dec_of(&rev["opening"]),
        dec!(0),
        "résultat : repart de zéro"
    );
    assert_eq!(dec_of(&rev["balance"]), dec!(50), "{rev}");
}

// ============================================================
// AC-2 — les cinq derniers
// ============================================================

/// Mutations : les cinq premières lignes au lieu des cinq dernières (ordre
/// croissant gardé par `fetch_last_lines`) ; `amount` = débit − crédit sur un
/// compte de produits.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac2_les_cinq_derniers_du_plus_recent(pool: MySqlPool) {
    let c = setup(&pool, "cinq").await;
    for (i, date) in [
        "2026-04-02",
        "2026-04-03",
        "2026-04-04",
        "2026-04-05",
        "2026-04-06",
    ]
    .iter()
    .enumerate()
    {
        post(
            &pool,
            &c,
            c.fy2,
            date,
            &format!("M{}", i + 1),
            c.bank,
            c.revenue,
            Decimal::from(i as i64 + 1),
        )
        .await;
    }
    // Deux écritures du même jour : l'ordre du grand livre (numéro) les sépare.
    post(
        &pool,
        &c,
        c.fy2,
        "2026-04-07",
        "M6",
        c.bank,
        c.revenue,
        dec!(6),
    )
    .await;
    // Un retrait : un crédit sur la banque.
    post(
        &pool,
        &c,
        c.fy2,
        "2026-04-07",
        "M7",
        c.capital,
        c.bank,
        dec!(7),
    )
    .await;
    let app = spawn_app(pool).await;

    let bank = app.summary(&c.jwt, c.bank, Some("2026-04-30")).await;
    assert_eq!(bank["movementCount"], 7, "{bank}");
    assert_eq!(
        descriptions(&bank),
        ["M7", "M6", "M5", "M4", "M3"],
        "{bank}"
    );
    assert_eq!(
        amounts(&bank),
        [dec!(-7), dec!(6), dec!(5), dec!(4), dec!(3)],
        "un crédit sur l'actif est négatif"
    );
    let m7 = &bank["lastMovements"][0];
    assert_eq!(m7["entryDate"], "2026-04-07");
    assert_eq!(dec_of(&m7["debit"]), dec!(0));
    assert_eq!(dec_of(&m7["credit"]), dec!(7));
    assert_eq!(m7["fiscalYearName"], "2026/27");
    assert!(m7["entryId"].as_i64().unwrap() > 0);
    assert!(m7["lineId"].as_i64().unwrap() > 0);
    assert!(m7["entryNumber"].as_i64().unwrap() > 0);

    // Trois lignes seulement : les trois (`LIMIT 5` sur trois lignes).
    let trois = app.summary(&c.jwt, c.bank, Some("2026-04-04")).await;
    assert_eq!(trois["movementCount"], 3, "{trois}");
    assert_eq!(descriptions(&trois), ["M3", "M2", "M1"]);

    let rev = app.summary(&c.jwt, c.revenue, Some("2026-04-30")).await;
    assert_eq!(rev["movementCount"], 6);
    assert_eq!(
        amounts(&rev),
        [dec!(6), dec!(5), dec!(4), dec!(3), dec!(2)],
        "un crédit sur un compte de produits est positif"
    );
}

/// Une écriture à lignes libres `(compte, débit, crédit)`, dans l'ordre donné :
/// `journal_entries::create` pose `line_order` = rang de la ligne.
async fn post_lines(
    pool: &MySqlPool,
    c: &Ctx,
    fy: i64,
    date: &str,
    description: &str,
    lines: &[(i64, Decimal, Decimal)],
) {
    journal_entries::create(
        pool,
        fy,
        kesh_db::entities::audit_log::Acteur::utilisateur(c.user_id),
        NewJournalEntry {
            company_id: c.company_id,
            entry_date: d(date),
            journal: Journal::OD,
            description: description.into(),
            project_id: None,
            lines: lines
                .iter()
                .map(|&(account_id, debit, credit)| NewJournalEntryLine {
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
    .unwrap();
}

/// Story 74-6, AC-2 — l'ordre et les égalités des cinq derniers, comparés au
/// grand livre. Ordre croissant de la banque : F, A, P(1), P(5), C, D, E, G ; les
/// cinq derniers coupent à l'intérieur de P. Mutations de l'`ORDER BY` de
/// `fetch_last_lines` (la constante bougerait avec le grand livre) : date seule
/// en `DESC` → `[50, 40, 20, 30, 1]` ; `entry_number` retiré → `[50, 40, 20, 30,
/// 5]` ; ordre croissant gardé → `[99, 10, 1, 5, 20]` ; numéro avant la date →
/// `[50, 99, 40, 30, 20]`. Angles morts : `line_order` et `jel.id` croissent
/// ensemble ; la période tient dans un exercice (`fiscal_year_id` inobservable).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac2_ordre_et_egalites_comme_le_grand_livre(pool: MySqlPool) {
    let c = setup(&pool, "egalites").await;
    let (b, v) = (c.bank, c.revenue);
    let z = Decimal::ZERO;
    let deux = |m: Decimal| [(b, m, z), (v, z, m)];
    post_lines(&pool, &c, c.fy2, "2026-04-02", "A", &deux(dec!(10))).await;
    post_lines(
        &pool,
        &c,
        c.fy2,
        "2026-04-05",
        "P",
        &[(b, dec!(1), z), (v, z, dec!(6)), (b, dec!(5), z)],
    )
    .await;
    // Même jour, numéros 3 et 4 : la banque en deuxième ligne de C, en première de D.
    post_lines(
        &pool,
        &c,
        c.fy2,
        "2026-04-06",
        "C",
        &[(v, z, dec!(20)), (b, dec!(20), z)],
    )
    .await;
    post_lines(&pool, &c, c.fy2, "2026-04-06", "D", &deux(dec!(30))).await;
    post_lines(&pool, &c, c.fy2, "2026-04-07", "E", &deux(dec!(40))).await;
    // Créée après E (numéro plus grand), datée la première.
    post_lines(&pool, &c, c.fy2, "2026-04-01", "F", &deux(dec!(99))).await;
    post_lines(&pool, &c, c.fy2, "2026-04-08", "G", &deux(dec!(50))).await;
    let app = spawn_app(pool).await;

    let bank = app.summary(&c.jwt, b, Some("2026-04-30")).await;
    assert_eq!(bank["movementCount"], 8, "{bank}");
    assert_eq!(
        amounts(&bank),
        [dec!(50), dec!(40), dec!(30), dec!(20), dec!(5)],
        "{bank}"
    );

    let ledger: Value = app
        .client
        .get(app.url(&format!(
            "/api/v1/reports/general-ledger?accountIds={b}&from=2026-04-01&to=2026-04-30"
        )))
        .bearer_auth(&c.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let lignes: Vec<i64> = ledger["sections"][0]["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("grand livre : {ledger}"))
        .iter()
        .map(|l| l["lineId"].as_i64().unwrap())
        .collect();
    assert_eq!(lignes.len(), 8, "{ledger}");
    let attendus: Vec<i64> = lignes[3..].iter().rev().copied().collect();
    let rendus: Vec<i64> = bank["lastMovements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["lineId"].as_i64().unwrap())
        .collect();
    assert_eq!(
        rendus, attendus,
        "les cinq derniers du grand livre, renversés"
    );
}

// ============================================================
// AC-3 — date absente, après le dernier exercice, avant le premier
// ============================================================

/// Mutation : `fiscal_year_containing` au lieu de `fiscal_year_current_at` → le
/// cas « après la fin du dernier exercice » n'aurait plus d'exercice.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_date_hors_exercice(pool: MySqlPool) {
    let c = setup(&pool, "hors").await;
    post(
        &pool,
        &c,
        c.fy2,
        "2026-05-01",
        "Vente",
        c.bank,
        c.revenue,
        dec!(40),
    )
    .await;
    let app = spawn_app(pool).await;

    let apres = app.summary(&c.jwt, c.bank, Some("2027-06-30")).await;
    assert_eq!(apres["fiscalYear"]["id"], c.fy2, "{apres}");
    assert_eq!(apres["from"], "2026-04-01");
    assert_eq!(dec_of(&apres["balance"]), dec!(40));
    assert_eq!(apres["movementCount"], 1);

    let avant = app.summary(&c.jwt, c.bank, Some("2024-01-15")).await;
    assert!(avant["fiscalYear"].is_null(), "{avant}");
    assert_eq!(avant["from"], "2024-01-15");
    assert_eq!(avant["movementCount"], 0);
    assert_eq!(avant["lastMovements"].as_array().unwrap().len(), 0);
    assert_eq!(dec_of(&avant["balance"]), dec!(0));
}

/// Sans `date` : la date du jour de l'horloge de test.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_date_absente_est_le_jour(pool: MySqlPool) {
    // Une société à elle : son seul exercice couvre le jour de l'horloge de test.
    let company_id = new_company(&pool, "jour").await;
    let user_id = new_user(&pool, "jour_admin", Role::Admin, company_id).await;
    let today = common::jour::aujourd_hui_test();
    let start = today.checked_sub_months(Months::new(1)).unwrap();
    let end = today.checked_add_months(Months::new(6)).unwrap();
    let fy = new_fy(&pool, user_id, company_id, "Courant", start, end).await;
    let bank = new_account(
        &pool,
        user_id,
        company_id,
        "1020",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let revenue = new_account(
        &pool,
        user_id,
        company_id,
        "3200",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    let c = Ctx {
        company_id,
        user_id,
        fy1: fy,
        fy2: fy,
        bank,
        capital: bank,
        revenue,
        jwt: forge_jwt(user_id, "Admin", company_id),
    };
    post(
        &pool,
        &c,
        fy,
        &today.format("%Y-%m-%d").to_string(),
        "Aujourd'hui",
        c.bank,
        c.revenue,
        dec!(9),
    )
    .await;
    let app = spawn_app(pool).await;

    let b = app.summary(&c.jwt, c.bank, None).await;
    assert_eq!(b["date"], today.format("%Y-%m-%d").to_string(), "{b}");
    assert_eq!(b["fiscalYear"]["id"], fy);
    assert_eq!(b["movementCount"], 1);
}

// ============================================================
// AC-4 — compte en devise
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_compte_en_devise(pool: MySqlPool) {
    let c = setup(&pool, "devise").await;
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(c.company_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE fiscal_years SET multi_currency = TRUE WHERE company_id = ?")
        .bind(c.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let usd = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, currency) \
         VALUES (?, '1025', 'Banque USD', 'Asset', 'USD')",
    )
    .bind(c.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    for (fy, date, chf, usd_amount) in [
        (c.fy1, "2026-01-10", dec!(91.00), dec!(100)),
        (c.fy2, "2026-05-10", dec!(45.50), dec!(50)),
    ] {
        journal_entries::create(
            &pool,
            fy,
            kesh_db::entities::audit_log::Acteur::utilisateur(c.user_id),
            NewJournalEntry {
                company_id: c.company_id,
                entry_date: d(date),
                journal: Journal::OD,
                description: "Encaissement USD".into(),
                project_id: None,
                lines: vec![
                    NewJournalEntryLine {
                        account_id: usd,
                        debit: chf,
                        credit: Decimal::ZERO,
                        project_id: None,
                        vat: None,
                        foreign: Some(ForeignAmount {
                            declared_currency: None,
                            amount: usd_amount,
                            rate: dec!(0.91),
                            source: Some(RateProvenance::Manual),
                            rate_derived: false,
                        }),
                    },
                    NewJournalEntryLine {
                        account_id: c.revenue,
                        debit: Decimal::ZERO,
                        credit: chf,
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
    let app = spawn_app(pool).await;

    let b = app.summary(&c.jwt, usd, Some("2026-06-30")).await;
    assert_eq!(b["currency"], "USD", "{b}");
    assert_eq!(dec_of(&b["opening"]), dec!(91.00));
    assert_eq!(dec_of(&b["balance"]), dec!(136.50));
    assert_eq!(dec_of(&b["openingCurrency"]), dec!(100));
    assert_eq!(dec_of(&b["balanceCurrency"]), dec!(150));

    let chf = app.summary(&c.jwt, c.bank, Some("2026-06-30")).await;
    for k in ["currency", "openingCurrency", "balanceCurrency"] {
        assert!(chf.get(k).is_none(), "{k} omis pour un compte CHF : {chf}");
    }
}

// ============================================================
// AC-5 — droits, société, sans trace
// ============================================================

async fn audit_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Mutations : une trace écrite par le service (le compte d'audit bouge) ;
/// filtre `company_id` retiré de la lecture du compte (l'autre société lirait
/// le compte).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac5_droits_societe_et_aucune_trace(pool: MySqlPool) {
    let c = setup(&pool, "droits").await;
    post(
        &pool,
        &c,
        c.fy2,
        "2026-05-01",
        "Vente",
        c.bank,
        c.revenue,
        dec!(40),
    )
    .await;
    let consult = new_user(&pool, "droits_consult", Role::Consultation, c.company_id).await;
    let compta = new_user(&pool, "droits_compta", Role::Comptable, c.company_id).await;
    let other = setup(&pool, "autre").await;
    let (token, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    api_keys::create_in_tx(
        &mut tx,
        NewApiKey {
            company_id: c.company_id,
            created_by_user_id: c.user_id,
            name: "lecture".into(),
            key_hash,
            scope: ApiKeyScope::Read,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let app = spawn_app(pool.clone()).await;

    let anonymous = app
        .client
        .get(app.url(&format!("/api/v1/accounts/{}/summary", c.bank)))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), 401);

    let avant = audit_count(&pool).await;
    for jwt in [
        forge_jwt(consult, "Consultation", c.company_id),
        forge_jwt(compta, "Comptable", c.company_id),
        c.jwt.clone(),
        token.clone(),
    ] {
        for _ in 0..3 {
            let b = app.summary(&jwt, c.bank, Some("2026-06-30")).await;
            assert_eq!(dec_of(&b["balance"]), dec!(40), "{b}");
        }
    }
    assert_eq!(audit_count(&pool).await, avant, "aucune trace d'audit");

    let (s, b) = app.raw(&other.jwt, c.bank, Some("2026-06-30")).await;
    assert_eq!(s, 404, "compte d'une autre société : {b}");
    assert_eq!(b["error"]["code"], "NOT_FOUND", "{b}");
    let (s, inconnu) = app.raw(&c.jwt, 999_999_999, Some("2026-06-30")).await;
    assert_eq!(s, 404, "compte inconnu");
    // Pas d'oracle : un compte d'une autre société répond comme un inconnu.
    assert_eq!(b, inconnu, "même corps pour l'autre société et l'inconnu");
    let (s, _) = app.raw(&c.jwt, c.bank, Some("2026-13-01")).await;
    assert_eq!(s, 400, "date illisible");
    let (s, b) = app.raw(&c.jwt, c.bank, Some("0999-12-31")).await;
    assert_eq!(s, 400, "date hors plage");
    assert_eq!(b["error"]["code"], "VALIDATION_ERROR", "{b}");
}

/// Limite C-744-18 : l'écriture des soldes de départ, datée du premier jour du
/// premier exercice, est un mouvement ; l'ouverture y vaut 0, comme au grand livre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac1_soldes_de_depart_du_premier_exercice(pool: MySqlPool) {
    let c = setup(&pool, "depart").await;
    post(
        &pool,
        &c,
        c.fy1,
        "2025-04-01",
        "Soldes de départ",
        c.bank,
        c.capital,
        dec!(500),
    )
    .await;
    let app = spawn_app(pool).await;

    let b = app.summary(&c.jwt, c.bank, Some("2025-06-30")).await;
    assert_eq!(b["fiscalYear"]["id"], c.fy1);
    assert_eq!(dec_of(&b["opening"]), dec!(0), "{b}");
    assert_eq!(dec_of(&b["balance"]), dec!(500));
    assert_eq!(descriptions(&b), ["Soldes de départ"]);
    // L'exercice suivant l'ouvre, lui.
    let n = app.summary(&c.jwt, c.bank, Some("2026-04-30")).await;
    assert_eq!(dec_of(&n["opening"]), dec!(500), "{n}");
}
