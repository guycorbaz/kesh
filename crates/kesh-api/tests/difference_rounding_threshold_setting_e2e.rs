//! Story 101-9a (#2050) — le **seuil du compte d'arrondi**, réglé par
//! l'administrateur : `GET`/`PUT /company/invoice-settings`
//! (`differenceRoundingThreshold`). Patron : `group_settlement_max_setting_e2e.rs`
//! (Story 43-7).
//!
//! - **AC1** : `GET` le rend en chaîne à deux décimales (`"0.05"` sur une société
//!   neuve, valeur née du seul `DEFAULT` de la migration ; une valeur à quatre
//!   décimales posée par SQL s'affiche arrondie au centime) ; bornes 0 et 1.00
//!   incluses, au centime ; hors bornes ou trois décimales → `400
//!   VALIDATION_ERROR` qui nomme le champ ; absent ou `null` : préservé ; une
//!   chaîne non numérique est refusée par la désérialisation ;
//! - **AC2** : Administrateur seul (Comptable, Consultation, clé d'API refusés,
//!   rien d'écrit) ; le `GET` reste ouvert à un Comptable ;
//! - **AC3** : un `PUT` qui ne change que le seuil l'écrit et l'inscrit à l'audit
//!   (`before`, `after`, acteur) — le test qui rougit si le champ manque à
//!   `is_no_op_change` ;
//! - **AC4** : changer le seuil ne touche aucune écriture passée — **garde de
//!   non-régression** : verte tant que rien ne lit le seuil au chemin du
//!   règlement, elle ne prouve pas l'absence de lecteur (invariant de conception,
//!   vérifié en revue de code).
//!
//! Pré-requis : MariaDB démarré localement. Décor synthétique.

use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction, NewJournalEntry,
    NewJournalEntryLine, NewUser, Role,
};
use kesh_db::repositories::{bank_accounts, bank_imports, journal_entries, users};
use kesh_db::test_fixtures::{
    SeededCompany, designate_rounding_account, mark_onboarding_complete, seed_accounting_company,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";
const SETTINGS: &str = "/api/v1/company/invoice-settings";
const FIELD: &str = "differenceRoundingThreshold";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    token: String,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn get_as(&self, token: &str, path: &str) -> (u16, Value) {
        let resp = self
            .client
            .get(self.url(path))
            .bearer_auth(token)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn get(&self, path: &str) -> Value {
        let (status, body) = self.get_as(&self.token, path).await;
        assert_eq!(status, 200, "GET {path} : {body}");
        body
    }

    async fn send_as(
        &self,
        token: &str,
        method: reqwest::Method,
        path: &str,
        body: Value,
    ) -> (u16, Value) {
        let resp = self
            .client
            .request(method, self.url(path))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap();
        (
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        )
    }

    /// Le corps d'un `PUT` des réglages tel que les lit `GET`, sans les champs
    /// facultatifs ; l'appelant y ajoute ce qu'il change.
    async fn settings_body(&self) -> Value {
        let s = self.get(SETTINGS).await;
        json!({
            "invoiceNumberFormat": s["invoiceNumberFormat"],
            "defaultReceivableAccountId": s["defaultReceivableAccountId"],
            "defaultRevenueAccountId": s["defaultRevenueAccountId"],
            "defaultVatPayableAccountId": s["defaultVatPayableAccountId"],
            "defaultVatRecoverableAccountId": s["defaultVatRecoverableAccountId"],
            "defaultVatDecompteAccountId": s["defaultVatDecompteAccountId"],
            "defaultSalesJournal": s["defaultSalesJournal"],
            "journalEntryDescriptionTemplate": s["journalEntryDescriptionTemplate"],
            "defaultPayableAccountId": s["defaultPayableAccountId"],
            "version": s["version"],
        })
    }

    async fn put_settings(&self, body: Value) -> (u16, Value) {
        self.send_as(&self.token, reqwest::Method::PUT, SETTINGS, body)
            .await
    }

    /// Le corps des réglages avec le seul seuil changé.
    async fn threshold_body(&self, value: Value) -> Value {
        let mut body = self.settings_body().await;
        body[FIELD] = value;
        body
    }
}

async fn login(base_url: &str, client: &reqwest::Client, user: &str, password: &str) -> String {
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": user, "password": password }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    body["accessToken"]
        .as_str()
        .unwrap_or_else(|| panic!("login {user} : {body}"))
        .to_string()
}

async fn spawn_app(pool: &MySqlPool) -> TestApp {
    let config = Config::from_fields_for_test(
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
    );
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
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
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
    let base_url = format!("http://{addr}");
    let client = reqwest::Client::new();
    let token = login(&base_url, &client, "admin", ADMIN_PASSWORD).await;
    TestApp {
        base_url,
        client,
        token,
    }
}

/// Le montage `seed_accounting_company` et les réglages créés (ligne posée par
/// ses seuls `DEFAULT`).
async fn setup(pool: &MySqlPool) -> (TestApp, SeededCompany) {
    let seeded = seed_accounting_company(pool).await.unwrap();
    kesh_db::repositories::company_invoice_settings::get_or_create_default(pool, seeded.company_id)
        .await
        .unwrap();
    (spawn_app(pool).await, seeded)
}

/// Le seuil et la version, lus en base.
async fn stored(pool: &MySqlPool, company_id: i64) -> (Decimal, i32) {
    sqlx::query_as(
        "SELECT difference_rounding_threshold, version FROM company_invoice_settings \
         WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn set_by_sql(pool: &MySqlPool, company_id: i64, value: &str) {
    sqlx::query(
        "UPDATE company_invoice_settings SET difference_rounding_threshold = ? \
         WHERE company_id = ?",
    )
    .bind(dec(value))
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn settings_audit_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'company_invoice_settings.updated'",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn d(s: &str) -> NaiveDate {
    NaiveDate::from_str(s).unwrap()
}

// ---------------------------------------------------------------------------
// AC1 — le réglage, à l'API
// ---------------------------------------------------------------------------

/// AC1 et AC7 — le défaut d'une société neuve vient du seul `DEFAULT` de la
/// colonne (aucune constante Rust ne le double) ; une valeur à quatre décimales
/// posée par SQL s'affiche au centime, le demi-centime arrondi en s'éloignant de
/// zéro (patron de `group_max_for_display`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_renders_the_threshold_at_two_decimals(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    assert_eq!(app.get(SETTINGS).await[FIELD], "0.05", "défaut");
    assert_eq!(stored(&pool, seeded.company_id).await.0, dec("0.05"));

    set_by_sql(&pool, seeded.company_id, "0.2549").await;
    assert_eq!(app.get(SETTINGS).await[FIELD], "0.25");
    set_by_sql(&pool, seeded.company_id, "0.0050").await;
    assert_eq!(app.get(SETTINGS).await[FIELD], "0.01");
}

/// AC1 — bornes incluses, au centime ; les refus nomment le champ et les bornes,
/// et n'écrivent rien (valeur et version relues).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_threshold_bounds(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    for ok in ["0", "0.00", "0.01", "0.05", "1", "1.00", "0.5"] {
        let (status, resp) = app.put_settings(app.threshold_body(json!(ok)).await).await;
        assert_eq!(status, 200, "{ok} : {resp}");
        assert_eq!(stored(&pool, seeded.company_id).await.0, dec(ok), "{ok}");
    }
    let before = stored(&pool, seeded.company_id).await;
    for bad in ["1.01", "-0.01", "0.005", "1.0001", "100"] {
        let (status, resp) = app.put_settings(app.threshold_body(json!(bad)).await).await;
        assert_eq!(status, 400, "{bad} : {resp}");
        assert_eq!(resp["error"]["code"], "VALIDATION_ERROR", "{bad}");
        let message = resp["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("Seuil du compte d'arrondi") && message.contains("entre 0 et 1.00"),
            "{bad} : le refus nomme le champ et les bornes : {resp}"
        );
    }
    assert_eq!(stored(&pool, seeded.company_id).await, before, "rien écrit");
}

/// AC1 — absent : préservé ; `null` : préservé (comme le plafond), même une
/// valeur à quatre décimales posée par SQL.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_absent_or_null_threshold_leaves_the_value_intact(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    set_by_sql(&pool, seeded.company_id, "0.0360").await;
    // Absent : un autre réglage change, le seuil reste 0.0360.
    let mut body = app.settings_body().await;
    body["journalEntryDescriptionTemplate"] = json!("{INVOICE_NUMBER}");
    let (status, resp) = app.put_settings(body).await;
    assert_eq!(status, 200, "{resp}");
    assert_eq!(resp[FIELD], "0.04", "affichage");
    assert_eq!(stored(&pool, seeded.company_id).await.0, dec("0.0360"));
    // `null` : préservé.
    let mut body = app.threshold_body(Value::Null).await;
    body["journalEntryDescriptionTemplate"] = json!("{YEAR}-{INVOICE_NUMBER}");
    let (status, resp) = app.put_settings(body).await;
    assert_eq!(status, 200, "{resp}");
    assert_eq!(stored(&pool, seeded.company_id).await.0, dec("0.0360"));
}

/// AC1 — `"abc"` : la route lit un `Json` nu d'axum ; la désérialisation refuse
/// le corps, **`422`, sans code d'erreur applicatif** (statut constaté au
/// développement de la 101-9a, écrit au Dev Agent Record). Rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_non_numeric_threshold_is_refused_by_deserialization(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    let before = stored(&pool, seeded.company_id).await;
    let (status, resp) = app
        .put_settings(app.threshold_body(json!("abc")).await)
        .await;
    assert_eq!(status, 422, "{resp}");
    assert_eq!(stored(&pool, seeded.company_id).await, before, "rien écrit");
}

// ---------------------------------------------------------------------------
// AC3 — audit du changement
// ---------------------------------------------------------------------------

/// AC3 — un `PUT` qui ne change QUE le seuil l'écrit (version + 1) et l'inscrit
/// à l'audit avec l'acteur ; renvoyer la même valeur n'écrit rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_put_that_changes_only_the_threshold_writes_and_audits_it(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    let body = app.threshold_body(json!("0.25")).await;
    let version = body["version"].as_i64().unwrap();
    let (status, resp) = app.put_settings(body).await;
    assert_eq!(status, 200, "{resp}");
    assert_eq!(resp[FIELD], "0.25");
    assert_eq!(resp["version"].as_i64().unwrap(), version + 1);
    let (value, db_version) = stored(&pool, seeded.company_id).await;
    assert_eq!(value, dec("0.25"));
    assert_eq!(i64::from(db_version), version + 1);

    let (actor_type, user_id, details): (String, i64, Value) = sqlx::query_as(
        "SELECT actor_type, user_id, details_json FROM audit_log \
         WHERE action = 'company_invoice_settings.updated' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actor_type, "user");
    assert_eq!(user_id, seeded.admin_user_id);
    assert_eq!(
        dec(details["before"][FIELD].as_str().unwrap()),
        dec("0.05"),
        "{details}"
    );
    assert_eq!(
        dec(details["after"][FIELD].as_str().unwrap()),
        dec("0.25"),
        "{details}"
    );

    // Renvoyer la même valeur : « sans changement », ni version ni audit.
    let audits = settings_audit_count(&pool).await;
    let (status, resp) = app
        .put_settings(app.threshold_body(json!("0.25")).await)
        .await;
    assert_eq!(status, 200, "{resp}");
    assert_eq!(stored(&pool, seeded.company_id).await.1, db_version);
    assert_eq!(settings_audit_count(&pool).await, audits);
}

// ---------------------------------------------------------------------------
// AC2 — Administrateur seul
// ---------------------------------------------------------------------------

async fn user_token(app: &TestApp, pool: &MySqlPool, company_id: i64, role: Role) -> String {
    let (name, password) = match role {
        Role::Comptable => ("comptable", "comptable123"),
        Role::Consultation => ("consultation", "consultation123"),
        Role::Admin => unreachable!("l'administrateur est celui du montage"),
    };
    users::create(
        pool,
        NewUser {
            username: name.into(),
            password_hash: hash_password(password).unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap();
    login(&app.base_url, &app.client, name, password).await
}

/// AC2 — Comptable, Consultation et clé d'API (créée par l'administrateur, en
/// écriture) sont refusés, rien n'est écrit ; un Comptable lit le seuil ;
/// l'administrateur l'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn only_an_administrator_sets_the_threshold(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    let comptable = user_token(&app, &pool, seeded.company_id, Role::Comptable).await;
    let consultation = user_token(&app, &pool, seeded.company_id, Role::Consultation).await;
    let (status, created) = app
        .send_as(
            &app.token,
            reqwest::Method::POST,
            "/api/v1/settings/api-keys",
            json!({ "name": "ci-pat", "scope": "read-write" }),
        )
        .await;
    assert_eq!(status, 201, "création de la clé : {created}");
    let key = created["key"].as_str().unwrap().to_string();

    let before = stored(&pool, seeded.company_id).await;
    let body = app.threshold_body(json!("0.30")).await;
    for (who, token) in [("comptable", &comptable), ("consultation", &consultation)] {
        let (status, resp) = app
            .send_as(token, reqwest::Method::PUT, SETTINGS, body.clone())
            .await;
        assert_eq!(status, 403, "{who} : {resp}");
        assert_eq!(stored(&pool, seeded.company_id).await, before, "{who}");
    }
    let (status, resp) = app
        .send_as(&key, reqwest::Method::PUT, SETTINGS, body.clone())
        .await;
    assert_eq!(status, 403, "clé d'API : {resp}");
    assert_eq!(resp["error"]["code"], "API_KEY_ADMIN_FORBIDDEN", "{resp}");
    assert_eq!(stored(&pool, seeded.company_id).await, before, "clé d'API");

    // Le GET reste ouvert : le Comptable lira le seuil dans la fenêtre du règlement.
    let (status, resp) = app.get_as(&comptable, SETTINGS).await;
    assert_eq!(status, 200, "{resp}");
    assert_eq!(resp[FIELD], "0.05");

    let (status, resp) = app.put_settings(body).await;
    assert_eq!(status, 200, "administrateur : {resp}");
    assert_eq!(stored(&pool, seeded.company_id).await.0, dec("0.30"));
}

// ---------------------------------------------------------------------------
// AC4 — les écritures passées ne sont jamais touchées
// ---------------------------------------------------------------------------

/// Une facture fournisseur validée avec son écriture d'achat `D 4000 / C 2000`
/// (patron de `reconciliation_group_e2e.rs`, `facture_achat`).
async fn purchase_invoice(
    pool: &MySqlPool,
    s: &SeededCompany,
    internal: &str,
    amount: &str,
) -> i64 {
    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', ?, FALSE, TRUE) RETURNING id",
    )
    .bind(s.company_id)
    .bind(format!("Fournisseur {internal}"))
    .fetch_one(pool)
    .await
    .unwrap();
    let amount = dec(amount);
    let je = journal_entries::create_with_policy(
        pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: d("2026-06-01"),
            journal: Journal::Achats,
            description: format!("Achat {internal}"),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: s.accounts["4000"],
                    debit: amount,
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: s.accounts["2000"],
                    debit: Decimal::ZERO,
                    credit: amount,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
        kesh_db::repositories::duplicate_policy::DuplicatePolicy::Confirmed,
    )
    .await
    .expect("écriture d'achat");
    sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, internal_number, status, \
         invoice_date, due_date, total_amount, purchase_journal_entry_id) \
         VALUES (?, ?, ?, 'open', ?, ?, ?, ?)",
    )
    .bind(s.company_id)
    .bind(contact_id)
    .bind(internal)
    .bind(d("2026-06-01"))
    .bind(d("2026-06-01"))
    .bind(amount)
    .bind(je.entry.id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Un compte bancaire lié au compte 1020 et une transaction `pending` de `amount`.
async fn bank_transaction(pool: &MySqlPool, s: &SeededCompany, amount: &str) -> (i64, i64) {
    let ledger: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let bank = bank_accounts::create(
        pool,
        NewBankAccount {
            company_id: s.company_id,
            bank_name: "Banque d'essai".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .unwrap()
    .id;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ledger)
        .bind(bank)
        .execute(pool)
        .await
        .unwrap();
    let day = d("2026-06-20");
    let key = format!("s1019a-{}", Utc::now().timestamp_nanos_opt().unwrap());
    let mut tx = pool.begin().await.unwrap();
    let (_, txs) = bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: s.company_id,
            bank_account_id: bank,
            filename: "releve.xml".into(),
            file_hash: format!("{:0>64}", key.len()),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some(key),
            period_from: day,
            period_to: day,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: s.admin_user_id,
        },
        vec![NewBankTransaction {
            company_id: s.company_id,
            bank_account_id: bank,
            booking_date: day,
            value_date: Some(day),
            amount: dec(amount),
            currency: "CHF".into(),
            reference: None,
            details: "Virement groupé".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: Some("Fournisseurs".into()),
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .expect("import");
    tx.commit().await.unwrap();
    (bank, txs[0].id)
}

/// L'empreinte, lue en SQL, de ce que le règlement a écrit : l'écriture et ses
/// lignes (comptes, montants), les factures réglées, la transaction et l'audit
/// hors réglages.
async fn settlement_fingerprint(
    pool: &MySqlPool,
    entry: i64,
    invoices: [i64; 2],
    tx: i64,
) -> Vec<String> {
    let mut out = Vec::new();
    for (sql, id) in [
        (
            "SELECT CONCAT_WS('|', id, entry_number, entry_date, journal, description, version, \
             updated_at) FROM journal_entries WHERE id = ?",
            entry,
        ),
        (
            "SELECT GROUP_CONCAT(CONCAT_WS('|', id, account_id, line_order, debit, credit, \
             IFNULL(lettering_key, '-')) ORDER BY id SEPARATOR ';') \
             FROM journal_entry_lines WHERE entry_id = ?",
            entry,
        ),
        (
            "SELECT CONCAT_WS('|', status, matched_entry_id, version, updated_at) \
             FROM bank_transactions WHERE id = ?",
            tx,
        ),
    ] {
        let v: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap();
        out.push(v.unwrap_or_default());
    }
    let v: Option<String> = sqlx::query_scalar(
        "SELECT GROUP_CONCAT(CONCAT_WS('|', id, status, version, \
         IFNULL(settlement_journal_entry_id, '-'), IFNULL(settlement_journal_entry_line_id, '-'), \
         IFNULL(paid_at, '-'), updated_at) ORDER BY id SEPARATOR ';') \
         FROM supplier_invoices WHERE id IN (?, ?)",
    )
    .bind(invoices[0])
    .bind(invoices[1])
    .fetch_one(pool)
    .await
    .unwrap();
    out.push(v.unwrap_or_default());
    let v: Option<String> = sqlx::query_scalar(
        // `CAST … AS CHAR` : `details_json` fait rendre un `BLOB` à `GROUP_CONCAT`.
        "SELECT CAST(GROUP_CONCAT(CONCAT_WS('|', id, action, entity_type, entity_id, details_json) \
         ORDER BY id SEPARATOR ';') AS CHAR) FROM audit_log \
         WHERE action <> 'company_invoice_settings.updated'",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    out.push(v.unwrap_or_default());
    out
}

/// AC4 — un règlement groupé de deux factures fournisseur à écart 0.05, enregistré
/// par l'API sur le compte d'arrondi ; le seuil passe à 0 ; l'empreinte du
/// règlement et la vue de la transaction sont identiques. **Garde de
/// non-régression** : l'absence de lecteur du seuil est un invariant de
/// conception, vérifié en revue de code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changing_the_threshold_leaves_a_past_settlement_untouched(pool: MySqlPool) {
    let (app, seeded) = setup(&pool).await;
    mark_onboarding_complete(&pool).await.unwrap();
    let rounding = designate_rounding_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let a = purchase_invoice(&pool, &seeded, "FF-1", "120.00").await;
    let b = purchase_invoice(&pool, &seeded, "FF-2", "80.00").await;
    let (bank, tx) = bank_transaction(&pool, &seeded, "-200.05").await;

    let (status, resp) = app
        .send_as(
            &app.token,
            reqwest::Method::POST,
            "/api/v1/reconciliation/accept",
            json!({ "bankAccountId": bank, "proposals": [{
                "type": "supplier_invoice_group", "bankTransactionId": tx,
                "supplierInvoiceIds": [a, b], "differenceAccountId": rounding,
            }] }),
        )
        .await;
    assert_eq!(status, 200, "{resp}");
    let ok = &resp["accepted"][0];
    assert!(resp["failed"].as_array().unwrap().is_empty(), "{resp}");
    assert_eq!(ok["gap"], "0.05", "{resp}");
    assert_eq!(ok["differenceAccountId"], rounding);
    let entry = ok["journalEntryId"].as_i64().unwrap();

    let view_path = format!("/api/v1/reconciliation/transactions/{tx}");
    let before = settlement_fingerprint(&pool, entry, [a, b], tx).await;
    let view_before = app.get(&view_path).await;
    assert_eq!(view_before["differenceAccount"]["id"], rounding);

    let (status, resp) = app.put_settings(app.threshold_body(json!("0")).await).await;
    assert_eq!(status, 200, "{resp}");
    assert_eq!(stored(&pool, seeded.company_id).await.0, Decimal::ZERO);

    assert_eq!(
        settlement_fingerprint(&pool, entry, [a, b], tx).await,
        before,
        "le règlement passé est intact"
    );
    let view_after = app.get(&view_path).await;
    assert_eq!(
        view_after["differenceAccount"],
        view_before["differenceAccount"]
    );
}
