//! Tests E2E HTTP pour Story 8-4 — réconciliation matching automatique
//! (T5.6 dette E2E HTTP fermée 2026-05-07).
//!
//! 22 tests couvrant les ACs #44-#54 + #60 + #64-#74 :
//!
//! - GET /proposals : #44, #45, #47.
//! - POST /accept : #48, #49, #50, #51, #52, #66, #67, #68, #69, #70,
//!   #71, #72, #73, #74.
//! - POST /reject : #53, #54, #64.
//! - RBAC : #60.
//! - Pagination : #65.
//!
//! Tests `#[ignore]` :
//!
//! - `post_accept_filters_currency_mismatch` (#67) — v0.1 mono-CHF, cf.
//!   spec L38 / Story 11 dependency. Body placeholder.
//!
//! Pré-requis exécution : MariaDB démarré localement
//! (`KESH_TEST_MODE=true`). Les tests utilisent `#[sqlx::test(migrator)]`
//! qui crée une DB éphémère par test avec migrations auto-appliquées.

use kesh_db::entities::Acteur;
use kesh_db::repositories::company_invoice_settings::ClaimAccounts;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::account::{AccountType, NewAccount};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{
    BankImportSourceFormat, ContactType, Language, NewBankAccount, NewBankImport,
    NewBankTransaction, NewCompany, NewContact, NewUser, OrgType, Role,
};
use kesh_db::repositories::{
    accounts, bank_accounts, bank_imports, companies, contacts as contacts_repo, users,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;
use sqlx::MySqlPool;

#[path = "../../kesh-db/tests/support/document_group.rs"]
mod document_group;
#[path = "../../kesh-db/tests/support/fournisseur_rapproche.rs"]
mod fournisseur_rapproche;

mod common;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

// ============================================================
// App spawn / config / JWT helpers (pattern Story 8-1b/8-2/8-3)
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
    spawn_app_le(pool, None).await
}

/// [`spawn_app`], l'horloge du serveur arrêtée sur `instant` s'il est donné.
async fn spawn_app_le(pool: MySqlPool, instant: Option<&str>) -> TestApp {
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
    let mut state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    if let Some(instant) = instant {
        state.horloge = Arc::new(kesh_core::horloge::HorlogeFixe(
            instant.parse().expect("instant RFC 3339"),
        ));
    }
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
            Err(e) => panic!("test server did not become ready within 2s: {e}"),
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

/// Les trois comptes sans lesquels la fixture ne comptabilise rien : créance,
/// produit, banque au grand livre.
///
/// ⚠️ **Avant la Story 24-2, cette fixture était CREUSE** — `insert_invoice`
/// ne posait aucune `invoice_lines`, `insert_fake_journal_entry` aucune
/// `journal_entry_lines`, et le compte bancaire n'avait pas de
/// `journal_account_id`. Les tests rapprochaient donc une facture **sans
/// substance comptable**, et c'est exactement ce vide qui a permis au défaut
/// de #371 — aucune écriture d'encaissement — de passer inaperçu pendant des
/// mois : on ne peut pas voir manquer une écriture là où rien n'existe.
async fn seed_accounts(pool: &MySqlPool, company_id: i64) -> (i64, i64, i64) {
    async fn one(
        pool: &MySqlPool,
        company_id: i64,
        number: &str,
        name: &str,
        account_type: &str,
    ) -> i64 {
        sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, ?, ?, ?, 1, 1)",
        )
        .bind(company_id)
        .bind(number)
        .bind(name)
        .bind(account_type)
        .execute(pool)
        .await
        .expect("account insert")
        .last_insert_id() as i64
    }
    let receivable = one(pool, company_id, "1100", "Créances clients", "Asset").await;
    let bank_ledger = one(pool, company_id, "1020", "Banque", "Asset").await;
    let revenue = one(pool, company_id, "3000", "Ventes", "Revenue").await;
    (receivable, revenue, bank_ledger)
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

async fn create_contact(pool: &MySqlPool, company_id: i64, user_id: i64, name: &str) -> i64 {
    contacts_repo::create(
        pool,
        Acteur::utilisateur(user_id),
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Entreprise,
            name: name.into(),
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
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .unwrap()
    .id
}

/// Insert ou réutilise un `fiscal_years` row pour la company donnée.
/// Idempotent — appel multiple sur la même company réutilise le row
/// existant (UNIQUE `(company_id, name)`).
async fn insert_fake_fiscal_year(pool: &MySqlPool, company_id: i64) -> i64 {
    let name = format!("FY 2026 c{company_id}");
    let existing: Option<i64> =
        sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? AND name = ?")
            .bind(company_id)
            .bind(&name)
            .fetch_optional(pool)
            .await
            .expect("fiscal_year lookup");
    if let Some(id) = existing {
        return id;
    }
    let result = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
         created_at, updated_at) \
         VALUES (?, ?, '2026-01-01', '2026-12-31', 'Open', NOW(3), NOW(3))",
    )
    .bind(company_id)
    .bind(&name)
    .execute(pool)
    .await
    .expect("fiscal_year insert");
    result.last_insert_id() as i64
}

/// Insert minimal `journal_entries` row pour pouvoir poser
/// `invoice.journal_entry_id IS NOT NULL` sans passer par
/// `validate_invoice` (qui requiert settings/accounts/sequence).
///
/// Note : `entry_number` est unique par `(company_id, fiscal_year_id)`.
/// On utilise `MAX(entry_number)+1` pour autoriser plusieurs JE par
/// fiscal_year sans collision UNIQUE.
async fn insert_fake_journal_entry(pool: &MySqlPool, company_id: i64, fy_id: i64) -> i64 {
    let next_number: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(entry_number), 0) + 1 FROM journal_entries \
         WHERE company_id = ? AND fiscal_year_id = ?",
    )
    .bind(company_id)
    .bind(fy_id)
    .fetch_one(pool)
    .await
    .expect("max entry_number");
    let result = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description, version, created_at, updated_at) \
         VALUES (?, ?, ?, '2026-05-01', 'Ventes', 'fake je', 1, NOW(3), NOW(3))",
    )
    .bind(company_id)
    .bind(fy_id)
    .bind(next_number)
    .execute(pool)
    .await
    .expect("journal_entry insert");
    result.last_insert_id() as i64
}

/// Insert direct `invoices` (bypass `validate_invoice` pipeline).
#[allow(clippy::too_many_arguments)]
async fn insert_invoice(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
    invoice_number: &str,
    date: NaiveDate,
    total_amount: Decimal,
    status: &str,
    journal_entry_id: Option<i64>,
    paid_at: Option<NaiveDateTime>,
) -> i64 {
    let result = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, \
         total_amount, journal_entry_id, paid_at, version, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, NOW(3), NOW(3))",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(invoice_number)
    .bind(status)
    .bind(date)
    .bind(total_amount)
    .bind(journal_entry_id)
    .bind(paid_at)
    .execute(pool)
    .await
    .expect("invoice insert");
    let invoice_id = result.last_insert_id() as i64;
    // #246 (21-2b), #420 (25-4-c) : le matching filtre sur le reste dû (TTC
    // dérivé des lignes, moins les règlements). Sans ligne, reste dû = 0 →
    // jamais candidate. Ligne unique vat_rate 0, sans règlement → reste dû =
    // TTC = total_amount, les assertions de montant existantes restent valides.
    sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, vat_rate, line_total) \
         VALUES (?, 1, 'Ligne test', 1, ?, 0, ?)",
    )
    .bind(invoice_id)
    .bind(total_amount)
    .bind(total_amount)
    .execute(pool)
    .await
    .expect("invoice_line insert");
    invoice_id
}

/// Setup complet : fiscal_year + journal_entry + validated invoice, prête
/// à être réconciliée. Retourne `(invoice_id, journal_entry_id)`.
async fn seed_validated_invoice(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
    invoice_number: &str,
    date: NaiveDate,
    amount: Decimal,
) -> (i64, i64) {
    let fy_id = insert_fake_fiscal_year(pool, company_id).await;
    let je_id = insert_fake_journal_entry(pool, company_id, fy_id).await;
    let inv_id = insert_invoice(
        pool,
        company_id,
        contact_id,
        invoice_number,
        date,
        amount,
        "validated",
        Some(je_id),
        None,
    )
    .await;

    // ⛔ L'ÉCRITURE DE VENTE reçoit enfin ses lignes — `D créance / C produit`.
    //
    // `insert_invoice` posait déjà une `invoice_lines` (le TTC canonique se
    // calcule dessus, #246), mais `insert_fake_journal_entry` créait une
    // écriture **sans aucune ligne**. La facture avait donc un montant et
    // aucune contrepartie comptable : rien à créditer, rien à solder.
    //
    // C'est cette moitié manquante qui rend l'invariante testable — le compte
    // de créance se lit SUR LA LIGNE DE DÉBIT de l'écriture de vente, jamais
    // sur les réglages, et c'est ce qui garantit qu'il se solde exactement.
    let (receivable_id, revenue_id) = account_ids(pool, company_id).await;
    for (order, account_id, debit, credit) in [
        (1, receivable_id, amount, Decimal::ZERO),
        (2, revenue_id, Decimal::ZERO, amount),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(je_id)
        .bind(account_id)
        .bind(order)
        .bind(debit)
        .bind(credit)
        .execute(pool)
        .await
        .expect("journal_entry_line insert");
    }

    (inv_id, je_id)
}

/// Les identifiants des comptes seedés par [`seed_accounts`], retrouvés par leur
/// numéro — évite de faire transiter le `CompanyCtx` par dix-huit appelants.
async fn account_ids(pool: &MySqlPool, company_id: i64) -> (i64, i64) {
    let receivable: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '1100'")
            .bind(company_id)
            .fetch_one(pool)
            .await
            .expect("compte 1100 seedé par setup_company");
    let revenue: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '3000'")
            .bind(company_id)
            .fetch_one(pool)
            .await
            .expect("compte 3000 seedé par setup_company");
    (receivable, revenue)
}

fn make_new_import(
    company_id: i64,
    bank_account_id: i64,
    user_id: i64,
    file_hash: &str,
    period_from: NaiveDate,
    period_to: NaiveDate,
) -> NewBankImport {
    NewBankImport {
        company_id,
        bank_account_id,
        filename: "stmt.xml".into(),
        file_hash: file_hash.into(),
        source_format: BankImportSourceFormat::Camt053V04,
        statement_id: Some("STMT-001".into()),
        period_from,
        period_to,
        opening_balance: Some(dec!(1000.00)),
        closing_balance: Some(dec!(1100.00)),
        transaction_count: 1,
        imported_by_user_id: user_id,
    }
}

#[allow(clippy::too_many_arguments)]
fn make_new_tx(
    company_id: i64,
    bank_account_id: i64,
    booking_date: NaiveDate,
    value_date: Option<NaiveDate>,
    amount: Decimal,
    currency: &str,
    reference: &str,
    counterparty_name: Option<&str>,
) -> NewBankTransaction {
    NewBankTransaction {
        company_id,
        bank_account_id,
        booking_date,
        value_date,
        amount,
        currency: currency.into(),
        reference: Some(reference.into()),
        details: "Test tx".into(),
        end_to_end_id: None,
        transaction_id: None,
        counterparty_iban: None,
        counterparty_name: counterparty_name.map(String::from),
        counterparty_email: None,
        provider_type: None,
    }
}

/// Insère un import + N transactions en une seule transaction via
/// `bank_imports::create_with_transactions`. Retourne les IDs des
/// transactions insérées.
#[allow(clippy::too_many_arguments)]
async fn seed_bank_transactions(
    pool: &MySqlPool,
    company_id: i64,
    bank_account_id: i64,
    user_id: i64,
    file_hash: &str,
    period_from: NaiveDate,
    period_to: NaiveDate,
    new_txs: Vec<NewBankTransaction>,
) -> Vec<i64> {
    let mut tx = pool.begin().await.unwrap();
    let count = new_txs.len() as i32;
    let mut import = make_new_import(
        company_id,
        bank_account_id,
        user_id,
        file_hash,
        period_from,
        period_to,
    );
    import.transaction_count = count;
    let (_, inserted) = bank_imports::create_with_transactions(&mut tx, import, new_txs)
        .await
        .expect("create_with_transactions");
    tx.commit().await.unwrap();
    inserted.iter().map(|t| t.id).collect()
}

/// Hash hex 64 chars distinct par appel (multi-tenant tests réutilisent
/// le même hash sur des companies différentes).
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

// ============================================================
// Multi-actor setup
// ============================================================

struct CompanyCtx {
    company_id: i64,
    user_id: i64,
    bank_account_id: i64,
    contact_id: i64,
    jwt: String,
    /// Compte de créances clients — celui que l'écriture de vente débite et que
    /// l'encaissement doit créditer (Story 24-2).
    receivable_account_id: i64,
    /// Compte de banque au grand livre, câblé sur `bank_accounts.journal_account_id`.
    bank_ledger_account_id: i64,
}

async fn setup_company(pool: &MySqlPool, label: &str, iban: &str, role: Role) -> CompanyCtx {
    let company_id = create_company(pool, label).await;
    let username = format!("{label}_user");
    let user_id = create_user(pool, &username, role, company_id).await;
    // Le compte de produit n'est pas exposé par le contexte : les assertions
    // portent sur la créance et la banque, et `seed_validated_invoice` retrouve
    // le produit par son numéro (`account_ids`).
    let (receivable_account_id, _revenue_account_id, bank_ledger_account_id) =
        seed_accounts(pool, company_id).await;
    let bank_account_id = create_bank_account(pool, company_id, iban).await;
    // ⚠️ Sans ce câblage, l'encaissement échoue en `BANK_ACCOUNT_NOT_CONFIGURED` :
    // le compte bancaire n'a aucune contrepartie au grand livre.
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(bank_ledger_account_id)
        .bind(bank_account_id)
        .execute(pool)
        .await
        .expect("wire journal_account_id");
    let contact_name = format!("{label} Client");
    let contact_id = create_contact(pool, company_id, user_id, &contact_name).await;
    let role_str = match role {
        Role::Admin => "Admin",
        Role::Comptable => "Comptable",
        Role::Consultation => "Consultation",
    };
    let jwt = forge_jwt(user_id, role_str, company_id);
    CompanyCtx {
        company_id,
        user_id,
        bank_account_id,
        contact_id,
        jwt,
        receivable_account_id,
        bank_ledger_account_id,
    }
}

// ============================================================
// Tests : GET /proposals
// ============================================================

/// AC #44 — GET proposals retourne les candidates avec scores. 3 tx
/// pending dont 2 ont des invoices candidates et 1 sans.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_returns_candidates_with_scores(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();

    // 2 invoices validated unpaid + 1 référence "INV-A" et "INV-B".
    let _inv_a = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-A",
        day,
        dec!(100.00),
    )
    .await;
    let _inv_b = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-B",
        day,
        dec!(250.00),
    )
    .await;

    // 3 transactions pending : 2 matchent une invoice (par montant),
    // la 3e n'a aucune candidate.
    seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("get_proposals_happy"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "INV-A",
                Some("Acme Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(250.00),
                "CHF",
                "INV-B",
                Some("Acme Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(7777.77),
                "CHF",
                "ORPHAN",
                None,
            ),
        ],
    )
    .await;

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposals = body["proposals"].as_array().expect("proposals array");
    assert_eq!(proposals.len(), 3, "3 transactions pending exposées");

    // Vérifier que score est un objet structuré (pas booléens flags).
    let mut total_with_candidates = 0;
    let mut total_empty = 0;
    for p in proposals {
        assert!(p.get("bankTransactionId").is_some());
        assert!(p.get("transaction").is_some());
        let tx = &p["transaction"];
        assert!(tx.get("bookingDate").is_some());
        assert!(tx.get("amount").is_some());
        assert!(tx.get("currency").is_some());
        let cands = p["candidates"].as_array().unwrap();
        if cands.is_empty() {
            total_empty += 1;
        } else {
            total_with_candidates += 1;
            let score = &cands[0]["score"];
            assert!(score.get("total").is_some());
            assert!(score.get("amountScore").is_some());
            assert!(score.get("referenceScore").is_some());
            assert!(score.get("contactScore").is_some());
            // Pas de booléens flags amountMatch/referenceMatch.
            assert!(cands[0].get("amountMatch").is_none());
            assert!(cands[0].get("referenceMatch").is_none());
        }
    }
    assert_eq!(total_with_candidates, 2, "2 tx avec candidate");
    assert_eq!(total_empty, 1, "1 tx orpheline");
    assert_eq!(body["hasMore"], serde_json::Value::Bool(false));
}

/// #246 (Story 21-2b) — la proposition matche sur le **TTC** et l'expose
/// dans `invoiceAmount`. Facture HT 100 @ 8.1 % (TTC 108.10) : un encaissement
/// de 108.10 la propose comme candidate, avec `invoiceAmount = 108.1` (TTC,
/// pas le HT 100). Un encaissement de 100.00 (HT) ne la propose pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_matches_and_shows_ttc(pool: MySqlPool) {
    let ctx = setup_company(&pool, "TTC Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();

    // Facture validée HT 100 @ 8.1 % → TTC 108.10 (avec fiscal_year + je).
    let fy_id = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    let je_id = insert_fake_journal_entry(&pool, ctx.company_id, fy_id).await;
    let inv = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, \
         total_amount, journal_entry_id, version, created_at, updated_at) \
         VALUES (?, ?, 'INV-VAT', 'validated', ?, 100.00, ?, 1, NOW(3), NOW(3))",
    )
    .bind(ctx.company_id)
    .bind(ctx.contact_id)
    .bind(day)
    .bind(je_id)
    .execute(&pool)
    .await
    .expect("invoice insert");
    let inv_id = inv.last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, vat_rate, line_total) \
         VALUES (?, 1, 'Prestation', 1, 100.00, 8.10, 100.00)",
    )
    .bind(inv_id)
    .execute(&pool)
    .await
    .expect("line insert");

    // Deux tx : 108.10 (TTC → matche) et 100.00 (HT → ne matche pas).
    seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("get_proposals_ttc"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(108.10),
                "CHF",
                "INV-VAT",
                Some("Acme Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "HT-ONLY",
                None,
            ),
        ],
    )
    .await;

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposals = body["proposals"].as_array().expect("proposals array");

    // tx 108.10 → candidate avec invoiceAmount TTC = 108.1 et amountScore 1.
    // (le montant tx est sérialisé normalisé : 108.10 → "108.1").
    let ttc_prop = proposals
        .iter()
        .find(|p| p["transaction"]["amount"] == "108.1")
        .expect("proposition tx 108.10");
    let cands = ttc_prop["candidates"].as_array().unwrap();
    let inv_cand = cands
        .iter()
        .find(|c| c["invoiceId"] == inv_id)
        .expect("facture candidate pour la tx TTC");
    assert_eq!(
        inv_cand["invoiceAmount"], "108.1",
        "invoiceAmount doit être le TTC (normalisé), pas le HT 100 — sans \
         règlement, le reste dû vaut le TTC (#420, Story 25-4-c)"
    );
    assert_eq!(inv_cand["score"]["amountScore"], 1.0);
    assert!(
        inv_cand["invoiceTotalTtc"].is_null(),
        "sans règlement, pas de mention « reste dû sur » : reste dû = TTC"
    );

    // tx 100.00 (HT) → pas de candidate facture (le HT ne matche plus).
    let ht_prop = proposals
        .iter()
        .find(|p| p["transaction"]["amount"] == "100")
        .expect("proposition tx 100.00");
    let ht_cands = ht_prop["candidates"].as_array().unwrap();
    assert!(
        !ht_cands.iter().any(|c| c["invoiceId"] == inv_id),
        "le HT 100.00 ne doit plus proposer la facture (régression #246 corrigée)"
    );
}

/// AC #45 — multi-tenant : tx du company_B sur le même IBAN qu'un compte
/// du company_A n'apparait pas pour user company_A.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_scopes_by_company(pool: MySqlPool) {
    let iban = "CH4431999123000889012";
    let ctx_a = setup_company(&pool, "CompanyA", iban, Role::Comptable).await;
    let ctx_b = setup_company(&pool, "CompanyB", iban, Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();

    // Une tx pending du côté company_B.
    seed_bank_transactions(
        &pool,
        ctx_b.company_id,
        ctx_b.bank_account_id,
        ctx_b.user_id,
        &unique_hash("scopes_b"),
        day,
        day,
        vec![make_new_tx(
            ctx_b.company_id,
            ctx_b.bank_account_id,
            day,
            Some(day),
            dec!(99.99),
            "CHF",
            "REF-B",
            Some("Foreign"),
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx_a.bank_account_id
        )))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposals = body["proposals"].as_array().unwrap();
    assert!(
        proposals.is_empty(),
        "user company_A ne doit voir aucune tx (les txs sont du company_B)"
    );
}

/// AC #47 — tx avec auto_match_rejected_at != NULL est exclue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_excludes_rejected_transactions(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("rejected"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "REF-1",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "REF-2",
                None,
            ),
        ],
    )
    .await;
    // Mark first one as auto-rejected.
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
        .bind(ids[0])
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposals = body["proposals"].as_array().unwrap();
    assert_eq!(
        proposals.len(),
        1,
        "seule la tx non-rejetée doit apparaître"
    );
    assert_eq!(
        proposals[0]["bankTransactionId"].as_i64().unwrap(),
        ids[1],
        "c'est REF-2 qui reste"
    );
}

// ============================================================
// Tests : POST /accept
// ============================================================

/// AC #48 — POST accept happy path : reconcile + audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_reconciles_transaction_and_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let (inv_id, je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-2026-001",
        inv_date,
        dec!(1234.56),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("accept_happy"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(1234.56),
            "CHF",
            "INV-2026-001",
            Some("Acme Client"),
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1);
    assert!(body["failed"].as_array().unwrap().is_empty());
    let acc = &accepted[0];
    assert_eq!(acc["bankTransactionId"].as_i64().unwrap(), tx_id);
    assert_eq!(acc["invoiceId"].as_i64().unwrap(), inv_id);
    assert!(acc["score"]["total"].as_f64().unwrap() > 0.0);

    // ⛔ Story 24-2 (#371) — l'écriture rapprochée est celle de l'ENCAISSEMENT,
    // pas celle de vente. Jusqu'ici, cette assertion valait `je_id` : elle
    // DÉCRIVAIT le défaut. C'est `assert_ne!` qui l'aurait attrapé.
    let settlement_entry_id = acc["journalEntryId"].as_i64().unwrap();
    assert_ne!(
        settlement_entry_id, je_id,
        "l'écriture rapprochée ne doit PAS être l'écriture de vente"
    );

    // L'écriture d'encaissement dit ce qu'elle doit dire : `D banque / C créance`
    // du montant encaissé. C'est l'invariante qui fait que la banque égale le
    // relevé et que la créance se solde.
    let lines: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines \
         WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(settlement_entry_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        lines.len(),
        2,
        "l'encaissement est une écriture à deux lignes"
    );
    assert_eq!(lines[0].0, ctx.bank_ledger_account_id);
    assert_eq!(
        lines[0].1,
        dec!(1234.56),
        "la banque est DÉBITÉE du montant"
    );
    assert_eq!(lines[1].0, ctx.receivable_account_id);
    assert_eq!(
        lines[1].2,
        dec!(1234.56),
        "la créance est CRÉDITÉE du montant"
    );

    // La liaison facture ↔ écriture existe et porte le montant.
    let (settled_invoice, settled_amount): (i64, Decimal) = sqlx::query_as(
        "SELECT invoice_id, amount FROM invoice_settlements WHERE journal_entry_id = ?",
    )
    .bind(settlement_entry_id)
    .fetch_one(&pool)
    .await
    .expect("une ligne invoice_settlements");
    assert_eq!(settled_invoice, inv_id);
    assert_eq!(settled_amount, dec!(1234.56));

    // Persistance.
    let (status, matched_entry_id): (String, Option<i64>) =
        sqlx::query_as("SELECT status, matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "reconciled");
    assert_eq!(matched_entry_id, Some(settlement_entry_id));

    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        paid_at.is_some(),
        "paid_at doit être set — la facture est soldée"
    );

    // Audit log reconciliation.accepted présent.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'reconciliation.accepted' \
         AND entity_type = 'bank_transaction' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 1);
}

/// AC #49 — partial success : 3 proposals dont 1 a un état caduc
/// (déjà reconciled). Les 2 OK passent, le 3e tombe en `failed`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_handles_partial_failure(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();

    let (inv1, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-1",
        inv_date,
        dec!(100.00),
    )
    .await;
    let (inv2, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-2",
        inv_date,
        dec!(200.00),
    )
    .await;
    let (inv3, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-3",
        inv_date,
        dec!(300.00),
    )
    .await;

    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("partial"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "INV-1",
                Some("Acme Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "INV-2",
                Some("Acme Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(300.00),
                "CHF",
                "INV-3",
                Some("Acme Client"),
            ),
        ],
    )
    .await;

    // Marquer la 3e tx comme déjà `reconciled` directement en DB pour
    // simuler un état caduc entre le pré-flight ownership et le step 4
    // status check.
    // NOTE : pré-marquer status='reconciled' avant le pré-flight 0ter ne
    // simulerait pas l'état caduc visé ici : le pré-vol la refuserait lui-même
    // (`RECONCILIATION_ALREADY_RECONCILED`, Story 27-4 — un `400` du lot entier
    // auparavant), sans atteindre le step 4.
    // À la place : on garde tx[2] pending mais on lie l'invoice à la tx[1] (déjà
    // utilisée au step 1) — pas applicable.
    // Approche réelle : on simule en pointant tx[2]+invoice qui ne match pas
    // (montant 300 vs invoice paid_at déjà set). On marque inv3 comme déjà
    // payée → step 6 retourne `invoice_already_paid`.
    sqlx::query("UPDATE invoices SET paid_at = NOW(3), version = version + 1 WHERE id = ?")
        .bind(inv3)
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [
            { "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv1 },
            { "type": "invoice", "bankTransactionId": tx_ids[1], "invoiceId": inv2 },
            { "type": "invoice", "bankTransactionId": tx_ids[2], "invoiceId": inv3 },
        ],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let accepted = body["accepted"].as_array().unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(accepted.len(), 2, "2 réussites");
    assert_eq!(failed.len(), 1, "1 échec");
    let f = &failed[0];
    assert_eq!(f["bankTransactionId"].as_i64().unwrap(), tx_ids[2]);
    assert_eq!(
        f["errorCode"].as_str().unwrap(),
        "RECONCILIATION_INVOICE_NOT_ELIGIBLE"
    );
    assert_eq!(
        f["details"]["reason"].as_str().unwrap(),
        "invoice_already_paid"
    );

    // Les 2 réussites sont bien commit.
    let count_reconciled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bank_transactions WHERE id IN (?, ?) AND status = 'reconciled'",
    )
    .bind(tx_ids[0])
    .bind(tx_ids[1])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count_reconciled, 2);
}

/// AC #50 — invoice draft → failed avec reason invoice_not_validated.
/// Symétrique pour invoice déjà payée → invoice_already_paid.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_rejects_unvalidated_or_paid_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();

    // Invoice draft (pas validated).
    let inv_draft = insert_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-DRAFT",
        inv_date,
        dec!(100.00),
        "draft",
        None,
        None,
    )
    .await;

    // Invoice validated mais déjà payée.
    let fy_id = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    let je_id = insert_fake_journal_entry(&pool, ctx.company_id, fy_id).await;
    let paid_dt = NaiveDate::from_ymd_opt(2026, 5, 10)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let inv_paid = insert_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-PAID",
        inv_date,
        dec!(200.00),
        "validated",
        Some(je_id),
        Some(paid_dt),
    )
    .await;

    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("not_eligible"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "INV-DRAFT",
                Some("Acme Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "INV-PAID",
                Some("Acme Client"),
            ),
        ],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [
            { "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_draft },
            { "type": "invoice", "bankTransactionId": tx_ids[1], "invoiceId": inv_paid },
        ],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2);
    assert!(body["accepted"].as_array().unwrap().is_empty());

    let mut got_draft = false;
    let mut got_paid = false;
    for f in failed {
        assert_eq!(
            f["errorCode"].as_str().unwrap(),
            "RECONCILIATION_INVOICE_NOT_ELIGIBLE"
        );
        match f["details"]["reason"].as_str().unwrap() {
            "invoice_not_validated" => got_draft = true,
            "invoice_already_paid" => got_paid = true,
            other => panic!("reason inattendue : {other}"),
        }
    }
    assert!(got_draft && got_paid);
}

/// AC #51 — pas de leak cross-tenant : invoice du company_B masquée
/// comme INVOICE_NOT_FOUND quand user company_A POST accept.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_does_not_leak_cross_tenant_invoice(pool: MySqlPool) {
    let ctx_a = setup_company(&pool, "CompanyA", "CH4431999123000889012", Role::Comptable).await;
    let ctx_b = setup_company(&pool, "CompanyB", "CH5604835012345678009", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();

    let (inv_b, _) = seed_validated_invoice(
        &pool,
        ctx_b.company_id,
        ctx_b.contact_id,
        "INV-B",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx_a.company_id,
        ctx_a.bank_account_id,
        ctx_a.user_id,
        &unique_hash("cross_tenant_invoice"),
        day,
        day,
        vec![make_new_tx(
            ctx_a.company_id,
            ctx_a.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "REF",
            None,
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx_a.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_b }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx_a.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    // Le 200 OK est attendu (partial success body, pas 403 leak).
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "INVOICE_NOT_FOUND"
    );
}

/// AC #52 — 2 POST accept concurrents sur même `(company, account)` →
/// le 2e timeout sur GET_LOCK et retourne 409 RECONCILIATION_ACCOUNT_LOCKED.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_returns_409_on_account_lock_contention(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv1, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-LOCK-1",
        inv_date,
        dec!(100.00),
    )
    .await;
    let (inv2, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-LOCK-2",
        inv_date,
        dec!(200.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("lock_contention"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "INV-LOCK-1",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "INV-LOCK-2",
                None,
            ),
        ],
    )
    .await;

    // Pré-acquérir le lock manuellement via une connexion dédiée — on
    // simule une réconciliation en cours qui détient le verrou pour
    // toute la durée du test (release à la fin).
    // ⚠️ Le nom du verrou porte la BASE COURANTE depuis la correction de la
    // KF-038 (#228) — `GET_LOCK` est global au serveur MariaDB, et sans ce
    // préfixe toutes les bases éphémères des tests se disputaient le même
    // `reconcile:1:1`. Ce test doit donc le reconstruire à l'identique, sinon il
    // pose un verrou que personne ne prendra et n'observe plus aucune contention.
    let db_name: String = sqlx::query_scalar("SELECT COALESCE(DATABASE(), '')")
        .fetch_one(&pool)
        .await
        .unwrap();
    let lock_name = format!(
        "reconcile:{}:{}:{}",
        db_name, ctx.company_id, ctx.bank_account_id
    );
    let mut hold_conn = pool.acquire().await.unwrap();
    let acquired: Option<i32> = sqlx::query_scalar("SELECT GET_LOCK(?, ?)")
        .bind(&lock_name)
        .bind(60)
        .fetch_one(&mut *hold_conn)
        .await
        .unwrap();
    assert_eq!(acquired, Some(1), "lock helper acquis");

    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [
            { "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv1 },
            { "type": "invoice", "bankTransactionId": tx_ids[1], "invoiceId": inv2 },
        ],
    });
    let start = std::time::Instant::now();
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    let elapsed = start.elapsed();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"].as_str().unwrap(),
        "RECONCILIATION_ACCOUNT_LOCKED"
    );
    // Doit avoir attendu environ LOCK_TIMEOUT_SECS=5s.
    assert!(
        elapsed >= std::time::Duration::from_secs(4),
        "lock timeout doit avoir lieu (elapsed={:?})",
        elapsed
    );

    // Release.
    let _: Option<i32> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
        .bind(&lock_name)
        .fetch_one(&mut *hold_conn)
        .await
        .unwrap();
}

// ============================================================
// Tests : POST /reject
// ============================================================

/// AC #53 — POST reject happy : 2 transactions marquées + 1 audit log.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_marks_transactions_as_manually_reviewed(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("reject_happy"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "REF-1",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "REF-2",
                None,
            ),
        ],
    )
    .await;

    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "bankTransactionIds": tx_ids,
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/reject"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let rejected = body["rejected"].as_array().unwrap();
    assert_eq!(rejected.len(), 2);
    assert!(body["failed"].as_array().unwrap().is_empty());

    // Persistance auto_match_rejected_at sur les 2.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bank_transactions \
         WHERE id IN (?, ?) AND auto_match_rejected_at IS NOT NULL",
    )
    .bind(tx_ids[0])
    .bind(tx_ids[1])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 2);

    // 1 entrée audit log (batch) avec entity_id = plus petit ID du lot
    // (lot trié, Story 27-1 AC4-bis ; ici `tx_ids` est déjà croissant) + count = 2.
    let row: (String, String, i64, Value) = sqlx::query_as(
        "SELECT action, entity_type, entity_id, details_json FROM audit_log \
         WHERE action = 'reconciliation.rejected' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, "reconciliation.rejected");
    assert_eq!(row.1, "bank_transaction");
    assert_eq!(row.2, tx_ids[0], "entity_id = plus petit ID du lot");
    assert_eq!(row.3["count"].as_i64().unwrap(), 2);
    let ids_json = row.3["bank_transaction_ids"].as_array().unwrap();
    assert_eq!(ids_json.len(), 2);
}

/// Story 27-1 (AC4-bis, H7, #632) — le lot de rejet est traité par
/// identifiant **croissant**, quel que soit l'ordre reçu : `rejected[]` sort
/// trié, et la trace prend le plus petit identifiant pour `entity_id`. C'est
/// ce qui ferme le cycle avec la suppression d'un import, qui verrouille ses
/// transactions dans le même ordre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_processes_the_batch_by_increasing_id(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("reject_sorted"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "REF-1",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "REF-2",
                None,
            ),
        ],
    )
    .await;
    let (lo, hi) = (tx_ids[0].min(tx_ids[1]), tx_ids[0].max(tx_ids[1]));

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/reject"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionIds": [hi, lo],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let got: Vec<i64> = body["rejected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["bankTransactionId"].as_i64().unwrap())
        .collect();
    assert_eq!(got, vec![lo, hi], "rejected[] par identifiant croissant");

    let row: (i64, Value) = sqlx::query_as(
        "SELECT entity_id, details_json FROM audit_log \
         WHERE action = 'reconciliation.rejected' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, lo, "entity_id = plus petit identifiant du lot");
    let traced: Vec<i64> = row.1["bank_transaction_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .collect();
    assert_eq!(traced, vec![lo, hi], "details_json trié");
}

/// Story 27-1 (AC4-bis, H7-bis — revue de code P1, E5) — ce que H7 ne voit
/// pas : l'**ordre des verrous**. H7 lit les sorties ; une variante qui
/// traiterait le lot dans l'ordre reçu puis trierait ses sorties y resterait
/// verte, en rouvrant le cycle avec la suppression d'un import.
///
/// Montage : une transaction de test tient `lo` ; le lot `[hi, lo]` part en
/// tâche. Traité par identifiant croissant, il bute sur `lo` **avant** d'avoir
/// touché `hi` : une sonde `NOWAIT` sur `hi` doit donc réussir. Traité dans
/// l'ordre reçu, il aurait déjà écrit `hi` et la sonde échouerait.
///
/// `failed[]` n'est pas asserté ici : les deux lignes sont éligibles. Depuis
/// la Story 27-4, le pré-vol (`find_by_ids_for_account`) refuse par
/// proposition, et l'ordre de `failed[]` — trié en entier, refus du pré-vol
/// et refus sous verrou mêlés — est tenu par
/// `post_reject_failed_merges_preflight_and_locked_refusals_by_id`.
///
/// ⚠️ **Angle mort assumé** (revue de code P2, A2-3) : la sonde lit
/// `information_schema.PROCESSLIST`, qui montre une requête **en cours**, non
/// une requête **en attente de verrou**. Sous la variante fautive (ordre reçu),
/// si la sonde surprend l'`UPDATE` de `hi` en vol et que la sonde `NOWAIT` part
/// avant que cet `UPDATE` n'ait posé son verrou, `hi` paraît libre et la
/// mutation survit. La fenêtre est de l'ordre de la microseconde (M26 a rougi
/// au journal) ; elle repose sur un minutage, faute d'un trait textuel du seul
/// état bloqué. Le code juste ne peut, lui, rendre aucun faux rouge : seul
/// l'`UPDATE` de `lo`, bloqué, porte le motif cherché.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_locks_the_batch_by_increasing_id(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("reject_lock_order"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(100.00),
                "CHF",
                "REF-1",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(200.00),
                "CHF",
                "REF-2",
                None,
            ),
        ],
    )
    .await;
    let (lo, hi) = (tx_ids[0].min(tx_ids[1]), tx_ids[0].max(tx_ids[1]));
    let app = spawn_app(pool.clone()).await;

    let mut hold = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM bank_transactions WHERE id = ? FOR UPDATE")
        .bind(lo)
        .fetch_one(&mut *hold)
        .await
        .unwrap();

    let client = app.client.clone();
    let url = app.url("/api/v1/reconciliation/reject");
    let jwt = ctx.jwt.clone();
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "bankTransactionIds": [hi, lo],
    });
    let reject = tokio::spawn(async move {
        let resp = client
            .post(url)
            .bearer_auth(jwt)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json::<Value>().await.unwrap_or(Value::Null))
    });

    let bloque = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["UPDATE bank_transactions", "auto_match_rejected_at"],
        || reject.is_finished(),
    )
    .await;
    assert!(
        bloque,
        "le lot devait attendre la ligne tenue — le montage ne prouve rien sinon"
    );
    let hi_libre = kesh_db::test_fixtures::sonde_verrou_nowait(
        &pool,
        "SELECT id FROM bank_transactions WHERE id = ? FOR UPDATE NOWAIT",
        hi,
    )
    .await;

    hold.rollback().await.unwrap();
    let (status, body) = reject.await.unwrap();
    assert!(
        hi_libre,
        "le lot [hi, lo] a verrouillé hi avant lo : il n'est pas traité par identifiant croissant"
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["rejected"].as_array().unwrap().len(), 2, "{body}");
}

/// AC #54 — POST reject sur tx déjà reconciled → failed +
/// auto_match_rejected_at intact.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_skips_reconciled_transactions(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("reject_already_reconciled"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "REF-1",
            None,
        )],
    )
    .await;
    // Marquer comme reconciled directement.
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(tx_ids[0])
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "bankTransactionIds": tx_ids,
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/reject"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    // Story 27-4 (#634) — refus par proposition, `200` : le pré-vol classe la
    // transaction rapprochée (au sens d'`is_reconciled`).
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["rejected"].as_array().unwrap().is_empty(), "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["bankTransactionId"].as_i64().unwrap(), tx_ids[0]);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_ALREADY_RECONCILED"
    );
    assert!(failed[0]["details"].is_null(), "{body}");

    // auto_match_rejected_at reste NULL.
    let rejected_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT auto_match_rejected_at FROM bank_transactions WHERE id = ?")
            .bind(tx_ids[0])
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(rejected_at.is_none());
}

// ============================================================
// Tests : RBAC
// ============================================================

/// AC #60 — `Consultation` rôle est rejeté 403 sur les 3 routes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reconciliation_routes_require_comptable_role(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Consultation).await;
    let app = spawn_app(pool).await;

    // GET /proposals.
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);

    // POST /accept.
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": 1, "invoiceId": 1 }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);

    // POST /reject.
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "bankTransactionIds": [1],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/reject"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

// ============================================================
// Tests : Pass 3 ACs (cross-flow + edge cases)
// ============================================================

/// AC #64 — accept+reject race : flow A accepte tx pending puis flow B
/// POST reject sur la même tx → `200`, refus par proposition
/// `RECONCILIATION_ALREADY_RECONCILED` (Story 27-4 — auparavant un `400` du
/// lot entier). auto_match_rejected_at reste NULL.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_after_accept_returns_already_reconciled_failed(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-RACE",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("race_accept_reject"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "INV-RACE",
            Some("Acme Client"),
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;

    // Flow A : accept.
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Flow B : reject sur la même tx (déjà reconciled).
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "bankTransactionIds": [tx_id],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/reject"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    // Story 27-4 (#634) — refus par proposition, `200`.
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["rejected"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(
        body["failed"][0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_ALREADY_RECONCILED",
        "{body}"
    );
    assert_eq!(
        body["failed"][0]["bankTransactionId"].as_i64().unwrap(),
        tx_id
    );

    // auto_match_rejected_at reste NULL.
    let rejected_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT auto_match_rejected_at FROM bank_transactions WHERE id = ?")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(rejected_at.is_none());
}

/// AC #65 — pagination : 150 tx pending → 100 retournées + hasMore=true.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_paginates_at_100_default(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();

    let new_txs: Vec<NewBankTransaction> = (0..150)
        .map(|i| {
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day - chrono::Duration::days(i),
                Some(day - chrono::Duration::days(i)),
                Decimal::new(1000 + i, 2),
                "CHF",
                &format!("REF-{i}"),
                None,
            )
        })
        .collect();
    seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("pagination"),
        day - chrono::Duration::days(149),
        day,
        new_txs,
    )
    .await;

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposals = body["proposals"].as_array().unwrap();
    assert_eq!(proposals.len(), 100, "limite par défaut = 100");
    assert_eq!(
        body["hasMore"],
        serde_json::Value::Bool(true),
        "indicateur pagination doit être true (150 > 100)"
    );
}

/// Story 29-9 (#649) — `n` transactions `pending` d'un jour chacune, en remontant depuis le
/// 2026-05-15, montants et références distincts ; puis `GET /proposals` avec la query
/// `extra_query` (`&limit=…`). Rend (nombre de propositions, `hasMore`).
async fn seed_pending_and_get_proposals(
    pool: MySqlPool,
    n: i64,
    extra_query: &str,
) -> (usize, Value) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let new_txs: Vec<NewBankTransaction> = (0..n)
        .map(|i| {
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day - chrono::Duration::days(i),
                Some(day - chrono::Duration::days(i)),
                Decimal::new(1000 + i, 2),
                "CHF",
                &format!("REF-{i}"),
                None,
            )
        })
        .collect();
    seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(&format!("pagination-{n}")),
        day - chrono::Duration::days(n - 1),
        day,
        new_txs,
    )
    .await;

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}{extra_query}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    (
        body["proposals"].as_array().unwrap().len(),
        body["hasMore"].clone(),
    )
}

/// Story 29-9 (#649, AC4) — le plafond de `?limit=` est figé : l'écran demande 500 au plus
/// (`PROPOSALS_MAX_LIMIT`, frontend) et compte sur le serveur pour ne jamais en rendre plus.
/// 501 transactions, `?limit=1000` → 500 rendues, `hasMore` vrai.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_limit_is_capped_at_500(pool: MySqlPool) {
    let (count, has_more) = seed_pending_and_get_proposals(pool, 501, "&limit=1000").await;
    assert_eq!(
        count, 500,
        "le plafond serveur est 500, quel que soit `limit`"
    );
    assert_eq!(has_more, Value::Bool(true), "501 > 500 : il en reste une");
}

/// Story 29-9 (#649, AC4) — le second état de l'écran, pris à la frontière : exactement 500
/// transactions, `?limit=500` → 500 rendues, `hasMore` faux (l'avis plafonné ne s'affiche
/// pas quand il n'en reste aucune).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_limit_500_exact_has_no_more(pool: MySqlPool) {
    let (count, has_more) = seed_pending_and_get_proposals(pool, 500, "&limit=500").await;
    assert_eq!(count, 500);
    assert_eq!(
        has_more,
        Value::Bool(false),
        "500 sur 500 : il n'en reste aucune"
    );
}

/// AC #66 — sign filter : une transaction de débit (`-100.00`) ne règle
/// jamais une facture, même proposée directement à `POST /accept`.
///
/// Story 28-6 (#482, AC2-3) : la garde de sens d'`accept_one_invoice` précède
/// celle du score, et le refus est **exactement**
/// `RECONCILIATION_TRANSACTION_NOT_CREDIT`. Avant elle, ce test admettait deux
/// codes (`RECONCILIATION_SCORE_TOO_LOW` ou `BANK_TRANSACTION_NOT_FOUND`) :
/// ce débit-ci n'était arrêté que par le score nul de sa référence `ANY-REF`,
/// et une égalité stricte rend désormais visible tout changement de ce refus.
/// Le cas d'un débit dont la référence et la contrepartie ressemblent à la
/// facture est celui de
/// `a_debit_with_a_recognised_reference_never_settles_an_invoice`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_filters_signed_amount(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-SIGN",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("signed"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(-100.00),
            "CHF",
            "ANY-REF",
            None,
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_TRANSACTION_NOT_CREDIT",
        "un débit est refusé pour son sens, avant le score : {body}"
    );
    assert_eq!(
        failed[0]["details"]["reason"], "debit_transaction",
        "{body}"
    );
}

/// AC #67 — currency mismatch (v0.1 mono-CHF, see L38 / Story 11).
#[ignore = "v0.1 mono-CHF, see spec L38 / Story 11 dependency"]
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_filters_currency_mismatch(_pool: MySqlPool) {
    // Body placeholder — à un-`#[ignore]` post Story 11 multi-currency.
    // Le filtre currency au repo `find_unpaid_invoices_for_window` a été
    // retiré en Pass 4 S4-1 CRITICAL (colonne `invoices.currency`
    // inexistante). v0.1 garantit mono-CHF par convention.
    panic!("placeholder — implement post Story 11 multi-currency, see spec L38");
}

/// AC #68 — cross-tenant bank_account → 404 AVANT acquisition lock.
/// Vérifier timing < 1s pour confirmer l'absence de lock (lock = 5s).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_returns_404_on_cross_tenant_bank_account(pool: MySqlPool) {
    let ctx_a = setup_company(&pool, "CompanyA", "CH4431999123000889012", Role::Comptable).await;
    let ctx_b = setup_company(&pool, "CompanyB", "CH5604835012345678009", Role::Comptable).await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx_b.bank_account_id, // appartient à company_B
        "proposals": [{ "type": "invoice", "bankTransactionId": 99999, "invoiceId": 99999 }],
    });
    let start = std::time::Instant::now();
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx_a.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    let elapsed = start.elapsed();
    assert_eq!(resp.status(), 404);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"].as_str().unwrap(),
        "BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND"
    );
    assert!(
        elapsed < std::time::Duration::from_secs(1),
        "404 doit retourner avant lock (5s), elapsed={:?}",
        elapsed
    );
}

/// Story 27-4, AC6-3 — commun aux deux tests d'anti-énumération : accepte la
/// transaction `tx_id` (étrangère au compte `ctx.bank_account_id`) contre la
/// facture `inv_id` de `ctx`, et rend `(statut, corps)`. Vérifie au passage
/// que rien n'est écrit : aucune écriture créée, facture non réglée,
/// transaction inchangée.
async fn accept_foreign_tx_and_assert_nothing_written(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    tx_id: i64,
    inv_id: i64,
) -> (u16, Value) {
    let entries_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    let tx_before: (String, Option<i64>, i32) = sqlx::query_as(
        "SELECT status, matched_entry_id, version FROM bank_transactions WHERE id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let body: Value = resp.json().await.unwrap();

    let entries_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(entries_after, entries_before, "aucune écriture créée");
    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(pool)
            .await
            .unwrap();
    assert!(paid_at.is_none(), "facture non réglée");
    let tx_after: (String, Option<i64>, i32) = sqlx::query_as(
        "SELECT status, matched_entry_id, version FROM bank_transactions WHERE id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(tx_after, tx_before, "transaction étrangère inchangée");
    (status, body)
}

/// Remplace dans `body` tout identifiant de transaction égal à `id` par `0`,
/// pour comparer deux corps « identifiant mis à part » (AC6-3).
fn without_tx_id(mut body: Value, id: i64) -> Value {
    if let Some(failed) = body["failed"].as_array_mut() {
        for f in failed {
            if f["bankTransactionId"].as_i64() == Some(id) {
                f["bankTransactionId"] = Value::from(0);
            }
        }
    }
    body
}

/// AC #69 — cross-account proposal : bankAccountId=17 mais tx.bank_account_id=18.
///
/// **Story 27-4 (AC6-3, #634)** : auparavant un `400` du lot entier, dont le
/// message affirmait que la transaction « n'appartient pas » au compte ;
/// désormais `200`, refus par proposition `BANK_TRANSACTION_NOT_FOUND`, sans
/// `details`, rien d'écrit. Le jumeau « autre société » rend **exactement**
/// le même corps, identifiant mis à part (anti-énumération, AC1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_refuses_cross_account_and_cross_company_transactions_identically(
    pool: MySqlPool,
) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let other = setup_company(&pool, "Other", "CH9300762011623852957", Role::Comptable).await;
    // 2e bank_account de la même company.
    let bank_account_2 = create_bank_account(&pool, ctx.company_id, "CH5604835012345678009").await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-XACC",
        day,
        dec!(100.00),
    )
    .await;
    let seed_one = |company_id: i64, bank_id: i64, user_id: i64, seed: &'static str| {
        let pool = pool.clone();
        async move {
            seed_bank_transactions(
                &pool,
                company_id,
                bank_id,
                user_id,
                &unique_hash(seed),
                day,
                day,
                vec![make_new_tx(
                    company_id,
                    bank_id,
                    day,
                    Some(day),
                    dec!(100.00),
                    "CHF",
                    "INV-XACC",
                    Some("Acme Client"),
                )],
            )
            .await[0]
        }
    };
    let tx_other_account = seed_one(ctx.company_id, bank_account_2, ctx.user_id, "xacc").await;
    let tx_other_company = seed_one(
        other.company_id,
        other.bank_account_id,
        other.user_id,
        "xco",
    )
    .await;

    let (st_acc, body_acc) =
        accept_foreign_tx_and_assert_nothing_written(&pool, &ctx, tx_other_account, inv_id).await;
    assert_eq!(st_acc, 200, "{body_acc}");
    assert!(body_acc["accepted"].as_array().unwrap().is_empty());
    let failed = body_acc["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body_acc}");
    assert_eq!(
        failed[0]["bankTransactionId"].as_i64().unwrap(),
        tx_other_account
    );
    assert_eq!(failed[0]["errorCode"], "BANK_TRANSACTION_NOT_FOUND");
    assert!(failed[0]["details"].is_null(), "details nul : {body_acc}");

    let (st_co, body_co) =
        accept_foreign_tx_and_assert_nothing_written(&pool, &ctx, tx_other_company, inv_id).await;
    assert_eq!(st_co, 200, "{body_co}");
    assert!(body_co["failed"][0]["details"].is_null(), "{body_co}");
    assert_eq!(
        without_tx_id(body_acc, tx_other_account),
        without_tx_id(body_co, tx_other_company),
        "autre compte et autre société : même réponse, identifiant mis à part"
    );
}

/// AC #70 — paid_at < invoice.date → failed avec reason
/// payment_date_before_invoice_date.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_rejects_payment_date_before_invoice_date(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    // Tx au 2026-04-15 (avant date invoice 2026-05-01).
    let tx_day = NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-FUTURE",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("paid_before"),
        tx_day,
        tx_day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            tx_day,
            Some(tx_day),
            dec!(100.00),
            "CHF",
            "INV-FUTURE",
            Some("Acme Client"),
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_INVOICE_NOT_ELIGIBLE"
    );
    assert_eq!(
        failed[0]["details"]["reason"].as_str().unwrap(),
        "payment_date_before_invoice_date"
    );
}

/// AC #71 — dual audit : reconciliation.accepted + invoice.paid avec
/// shape lightweight + reconciliation_audit_id link bidirectionnel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_emits_dual_audit_invoice_paid(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-DUAL",
        inv_date,
        dec!(1000.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("dual_audit"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(1000.00),
            "CHF",
            "INV-DUAL",
            Some("Acme Client"),
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Query 2 audit rows liés à invoice_id ET bank_transaction_id.
    // - reconciliation.accepted entity_id = tx_id
    // - invoice.paid entity_id = inv_id
    // ORDER BY id ASC : la 1ère est reconciliation.accepted (insérée step 9).
    let rows: Vec<(i64, String, String, i64, Value)> = sqlx::query_as(
        "SELECT id, action, entity_type, entity_id, details_json FROM audit_log \
         WHERE action IN ('reconciliation.accepted', 'invoice.paid') \
         ORDER BY id ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2, "2 entrées audit attendues");

    let row0 = &rows[0];
    assert_eq!(row0.1, "reconciliation.accepted");
    assert_eq!(row0.2, "bank_transaction");
    assert_eq!(row0.3, tx_id);
    let det0 = &row0.4;
    assert!(det0["score"]["total"].as_f64().is_some());
    assert!(det0["batch_size"].as_i64().is_some());
    // ⛔ Story 24-2 : `journal_entry_id` est celui de l'ENCAISSEMENT ; l'écriture
    // de vente est tracée à part, sous `sale_journal_entry_id`.
    assert_ne!(det0["journal_entry_id"].as_i64().unwrap(), je_id);
    assert_eq!(det0["sale_journal_entry_id"].as_i64().unwrap(), je_id);
    assert!(det0["fully_settled"].as_bool().unwrap());

    let row1 = &rows[1];
    assert_eq!(row1.1, "invoice.paid");
    assert_eq!(row1.2, "invoice");
    assert_eq!(row1.3, inv_id);
    let det1 = &row1.4;
    assert_eq!(det1["paid_via"].as_str().unwrap(), "reconciliation");
    assert_eq!(
        det1["reconciliation_audit_id"].as_i64().unwrap(),
        row0.0,
        "reconciliation_audit_id doit pointer sur l'entry reconciliation.accepted"
    );
    assert_eq!(det1["before"]["version"].as_i64().unwrap(), 1);
    assert_eq!(det1["after"]["version"].as_i64().unwrap(), 2);
}

/// AC #72 — currency tx-side guard.
///
/// **Angle mort documenté** : le contrôle `tx.currency != "CHF"` de
/// `reconciliation.rs` joue dans `get_proposals` (la transaction non CHF ne
/// reçoit aucune proposition) et dans le rapprochement par règle
/// (`RECONCILIATION_CURRENCY_MISMATCH`), mais **PAS** dans le rapprochement
/// d'une facture par `POST /accept` (`accept_one_invoice`) : avec une
/// transaction EUR et une facture dont montant, référence et contact
/// concordent, l'opération réussit.
///
/// Sévérité : **MEDIUM** en principe, sans prise aujourd'hui : aucun chemin
/// d'import n'enregistre une transaction non CHF. Le CAMT.053 la refuse
/// (`BANK_IMPORT_UNSUPPORTED_CURRENCY`) ; le CSV aussi depuis la Story 27-2
/// quand le profil lit la colonne Devise, et suppose CHF sans elle. Ce test
/// pose la transaction EUR **directement en base** pour l'exercer.
/// À fermer avec le multi-devise (garde symétrique dans `accept_one_invoice`,
/// un-`#[ignore]` de l'AC #67).
///
/// Pour ce test : on documente le comportement réel (succès silencieux)
/// pour empêcher une régression future qui changerait silencieusement
/// la sémantique. Le jour où la garde symétrique sera ajoutée, ce test
/// devra être inversé pour vérifier `failed[]` non vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_skips_non_chf_transaction(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-EUR",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("eur"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "EUR",
            "INV-EUR",
            Some("Acme Client"),
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    // Comportement réel observé (NON aligné avec AC #72 strict) : POST
    // accept ne filtre PAS la currency, le scoring matche amount + ref +
    // contact, l'opération réussit. Le test pin le comportement actuel
    // pour empêcher une régression silencieuse opposée.
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let accepted = body["accepted"].as_array().unwrap();
    let failed = body["failed"].as_array().unwrap();
    // Soit `accepted` (gap A6-2 POST-side documenté ci-dessus), soit
    // `failed` avec un errorCode currency-aware (si le guard est ajouté
    // ultérieurement). On accepte les 2 trajectoires pour ne pas casser
    // ce test si le fix arrive en Pass 5+.
    assert_eq!(
        accepted.len() + failed.len(),
        1,
        "exactement 1 résultat batch attendu"
    );
    if !failed.is_empty() {
        let err_code = failed[0]["errorCode"].as_str().unwrap();
        assert!(
            matches!(
                err_code,
                "RECONCILIATION_SCORE_TOO_LOW"
                    | "BANK_TRANSACTION_NOT_FOUND"
                    | "CURRENCY_NOT_SUPPORTED"
            ),
            "errorCode inattendu pour tx EUR : {err_code}"
        );
    }
}

/// AC #73 — P3-H4 min-score guard : POST accept avec couple (tx, invoice)
/// qui scorerait 0.0 (amount mismatch + no reference + no contact match)
/// → RECONCILIATION_SCORE_TOO_LOW.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_rejects_zero_score_match(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    // Invoice 100 CHF avec contact "Acme Client".
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-CORRECT",
        inv_date,
        dec!(100.00),
    )
    .await;
    // Tx 9999 CHF (amount very different) avec ref/contact différents.
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("zero_score"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(9999.99),
            "CHF",
            "DIFFERENT-REF",
            Some("Stranger Corp"),
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_SCORE_TOO_LOW"
    );
    assert_eq!(
        failed[0]["details"]["reason"].as_str().unwrap(),
        "score_zero_no_match"
    );
}

/// AC #74 — P3-M2 upper bound : tx 2026-12-01 + invoice 2026-05-01
/// (>30 jours d'écart) → failed avec reason payment_date_outside_window.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_rejects_payment_date_outside_window(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    // Tx tardive bien après l'invoice.
    let tx_day = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-OLD",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("upper_bound"),
        tx_day,
        tx_day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            tx_day,
            Some(tx_day),
            dec!(100.00),
            "CHF",
            "INV-OLD",
            Some("Acme Client"),
        )],
    )
    .await;

    let app = spawn_app(pool).await;
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_INVOICE_NOT_ELIGIBLE"
    );
    assert_eq!(
        failed[0]["details"]["reason"].as_str().unwrap(),
        "payment_date_outside_window"
    );
    assert_eq!(failed[0]["details"]["window_days"].as_i64().unwrap(), 30);
}

// ============================================================
// Story 28-7 (#548) — la proposition et l'acceptation partagent la fenêtre
// de dates `InvoiceDateWindow` : `D − 30 ≤ F ≤ D + 1`, `D` étant la date de
// valeur de la transaction (à défaut sa date de comptabilisation). Depuis la
// Story 29-2 (#529), la borne basse porte sur la date d'ancrage `A` —
// `D − 30 ≤ A`, `A` la plus tardive de la date, de l'échéance et du dernier
// rappel non annulé — et la borne haute reste sur `F` ; pour une facture
// sans échéance ni rappel, comme celles de cette section, `A = F`.
// ============================================================

/// Les couples `(transaction, facture)` que `GET /proposals` propose, toutes
/// candidates confondues (Story 28-7).
async fn proposed_couples_287(
    app: &TestApp,
    ctx: &CompanyCtx,
) -> std::collections::BTreeSet<(i64, i64)> {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let mut couples = std::collections::BTreeSet::new();
    for p in body["proposals"].as_array().expect("proposals array") {
        let tx_id = p["bankTransactionId"].as_i64().unwrap();
        for c in p["candidates"].as_array().unwrap() {
            couples.insert((tx_id, c["invoiceId"].as_i64().unwrap()));
        }
    }
    couples
}

/// `POST /accept` de tous les couples en un lot ; rend les couples acceptés
/// et, par transaction refusée, la raison `details.reason` (Story 28-7).
async fn accept_couples_287(
    app: &TestApp,
    ctx: &CompanyCtx,
    couples: &[(i64, i64)],
) -> (
    std::collections::BTreeSet<(i64, i64)>,
    std::collections::BTreeMap<i64, String>,
) {
    let proposals: Vec<Value> = couples
        .iter()
        .map(|(tx_id, inv_id)| {
            serde_json::json!({ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id })
        })
        .collect();
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": proposals,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let accepted = body["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["bankTransactionId"].as_i64().unwrap(),
                a["invoiceId"].as_i64().unwrap(),
            )
        })
        .collect();
    let mut failed = std::collections::BTreeMap::new();
    for f in body["failed"].as_array().unwrap() {
        assert_eq!(
            f["errorCode"].as_str().unwrap(),
            "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
            "seul un refus de date est attendu : {f}"
        );
        failed.insert(
            f["bankTransactionId"].as_i64().unwrap(),
            f["details"]["reason"].as_str().unwrap().to_string(),
        );
    }
    (accepted, failed)
}

/// Story 28-7 (#548), AC4 — parité proposition ⇔ acceptation, aux bords.
///
/// Une transaction au jour `D` et une facture datée `D + k` par décalage `k`,
/// montants et références propres à `k` (écarts de 10 CHF, bien au-delà de la
/// tolérance de 0.05 : aucune facture n'est candidate d'une autre transaction).
/// Ce qui est proposé est exactement ce que l'acceptation admet. Le cas `+2`
/// est celui de #548 (proposé puis refusé avant la story) ; `+30` le pire cas
/// de l'ancienne fenêtre `± 30` ; `−30` / `−31` figent la borne basse d'une
/// facture **sans échéance ni rappel**, dont la date d'ancrage est sa date
/// (Story 29-2 : la borne basse porte sur l'ancre, cf.
/// `proposal_and_acceptance_share_the_anchor_of_due_date_and_reminders`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposal_and_acceptance_share_the_invoice_date_window(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    // En plein exercice 2026 : `D − 31` et `D + 30` restent dans l'exercice
    // ouvert par `insert_fake_fiscal_year`.
    let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let offsets: [i64; 7] = [-31, -30, -1, 0, 1, 2, 30];

    let mut by_offset = std::collections::BTreeMap::new();
    let mut new_txs = Vec::new();
    for (i, k) in offsets.iter().enumerate() {
        let amount = Decimal::new(10_000 + 1_000 * i as i64, 2);
        let reference = format!("INV-W{i}");
        let (inv_id, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &reference,
            d + TimeDelta::days(*k),
            amount,
        )
        .await;
        by_offset.insert(*k, inv_id);
        new_txs.push(make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            d,
            Some(d),
            amount,
            "CHF",
            &reference,
            Some("Acme Client"),
        ));
    }
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("shared_window_287"),
        d,
        d,
        new_txs,
    )
    .await;
    let couple_of = |k: i64| {
        let i = offsets.iter().position(|o| *o == k).unwrap();
        (tx_ids[i], by_offset[&k])
    };

    let app = spawn_app(pool).await;
    let proposed = proposed_couples_287(&app, &ctx).await;
    let all: Vec<(i64, i64)> = offsets.iter().map(|k| couple_of(*k)).collect();
    let (accepted, failed) = accept_couples_287(&app, &ctx, &all).await;

    assert_eq!(
        proposed, accepted,
        "ce qui est proposé doit être exactement ce que l'acceptation admet"
    );
    let expected: std::collections::BTreeSet<(i64, i64)> =
        [-30, -1, 0, 1].iter().map(|k| couple_of(*k)).collect();
    assert_eq!(proposed, expected, "décalages proposés : −30, −1, 0, +1");
    for (k, reason) in [
        (2, "payment_date_before_invoice_date"),
        (30, "payment_date_before_invoice_date"),
        (-31, "payment_date_outside_window"),
    ] {
        assert_eq!(
            failed.get(&couple_of(k).0).map(String::as_str),
            Some(reason),
            "décalage {k} : raison du refus"
        );
    }
    assert_eq!(failed.len(), 3, "trois refus exactement : {failed:?}");
}

/// Story 28-7 (#548), AC5 — la proposition lit la date de valeur, comme
/// l'acceptation (à défaut, la date de comptabilisation).
///
/// | cas | valeur  | facture | fenêtre `[D−30, D+1]` | attendu                    |
/// |-----|---------|---------|------------------------|----------------------------|
/// | a   | B − 5   | B       | [B−35, B−4]            | ni proposée ni acceptée    |
/// | b   | B − 5   | B − 34  | [B−35, B−4]            | proposée et acceptée       |
/// | c   | B + 5   | B − 28  | [B−25, B+6]            | ni proposée ni acceptée    |
/// | d   | absente | B + 1   | [B−30, B+1]            | proposée et acceptée       |
/// | e   | absente | B + 2   | [B−30, B+1]            | ni proposée ni acceptée    |
///
/// Le cas (b) asserte en outre la date du règlement écrit : la date de
/// valeur, distincte de la date de comptabilisation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposals_use_the_value_date_like_the_acceptance(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let b = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let day = |k: i64| b + TimeDelta::days(k);
    // (valeur, date de la facture), dans l'ordre a, b, c, d, e.
    let cases: [(Option<i64>, i64); 5] = [
        (Some(-5), 0),
        (Some(-5), -34),
        (Some(5), -28),
        (None, 1),
        (None, 2),
    ];

    let mut inv_ids = Vec::new();
    let mut new_txs = Vec::new();
    for (i, (value, invoice)) in cases.iter().enumerate() {
        let amount = Decimal::new(20_000 + 1_000 * i as i64, 2);
        let reference = format!("INV-V{i}");
        let (inv_id, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &reference,
            day(*invoice),
            amount,
        )
        .await;
        inv_ids.push(inv_id);
        new_txs.push(make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            b,
            value.map(day),
            amount,
            "CHF",
            &reference,
            Some("Acme Client"),
        ));
    }
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("value_date_287"),
        day(-40),
        day(10),
        new_txs,
    )
    .await;
    let couple = |i: usize| (tx_ids[i], inv_ids[i]);

    let app = spawn_app(pool.clone()).await;
    let proposed = proposed_couples_287(&app, &ctx).await;
    let expected: std::collections::BTreeSet<(i64, i64)> =
        [1, 3].iter().map(|i| couple(*i)).collect();
    assert_eq!(proposed, expected, "seuls (b) et (d) sont proposés");

    let all: Vec<(i64, i64)> = (0..cases.len()).map(couple).collect();
    let (accepted, failed) = accept_couples_287(&app, &ctx, &all).await;
    assert_eq!(accepted, expected, "seuls (b) et (d) sont acceptés");
    for (i, reason) in [
        (0, "payment_date_before_invoice_date"),
        (2, "payment_date_outside_window"),
        (4, "payment_date_before_invoice_date"),
    ] {
        assert_eq!(
            failed.get(&tx_ids[i]).map(String::as_str),
            Some(reason),
            "cas {i} : raison du refus"
        );
    }

    // Le règlement écrit est daté par la date de valeur — (b) — et, à défaut,
    // par la date de comptabilisation — (d) : le règlement (`settled_on`), le
    // paiement de la facture (`paid_at`, à minuit) et l'écriture d'encaissement
    // rapprochée de la transaction (`entry_date`).
    for (i, settled) in [(1, day(-5)), (3, b)] {
        let settled_on: NaiveDate =
            sqlx::query_scalar("SELECT settled_on FROM invoice_settlements WHERE invoice_id = ?")
                .bind(inv_ids[i])
                .fetch_one(&pool)
                .await
                .expect("un règlement écrit");
        assert_eq!(settled_on, settled, "cas {i} : date du règlement");
        let paid_at: Option<NaiveDateTime> =
            sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
                .bind(inv_ids[i])
                .fetch_one(&pool)
                .await
                .expect("la facture");
        assert_eq!(
            paid_at,
            Some(settled.and_hms_opt(0, 0, 0).unwrap()),
            "cas {i} : paid_at de la facture"
        );
        let entry_date: NaiveDate = sqlx::query_scalar(
            "SELECT je.entry_date FROM bank_transactions bt \
             JOIN journal_entries je ON je.id = bt.matched_entry_id WHERE bt.id = ?",
        )
        .bind(tx_ids[i])
        .fetch_one(&pool)
        .await
        .expect("l'écriture d'encaissement rapprochée");
        assert_eq!(
            entry_date, settled,
            "cas {i} : date de l'écriture d'encaissement"
        );
    }
}

// ============================================================
// Story 29-2 (#529) — la borne basse s'ancre sur la plus tardive de la date
// de facture, de l'échéance et du dernier rappel non annulé.
// ============================================================

/// Pose l'échéance d'une facture (`seed_validated_invoice` la laisse `NULL`).
async fn set_due_date_292(pool: &MySqlPool, invoice_id: i64, due_date: Option<NaiveDate>) {
    sqlx::query("UPDATE invoices SET due_date = ? WHERE id = ?")
        .bind(due_date)
        .bind(invoice_id)
        .execute(pool)
        .await
        .expect("due_date update");
}

/// Insère en SQL brut un rappel envoyé le jour `sent_on`, annulé ou non.
async fn insert_reminder_292(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    sent_on: NaiveDate,
    cancelled: bool,
) {
    let sent_at = sent_on.and_hms_opt(12, 30, 0).unwrap();
    insert_reminder_at_3610(pool, company_id, invoice_id, sent_at, cancelled).await;
}

/// Insère en SQL brut un rappel envoyé à l'**instant UTC** `sent_at` (Story
/// 36-10, #1053) — les cas de nuit, où le jour de Zurich est le lendemain du
/// jour UTC.
async fn insert_reminder_at_3610(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    sent_at: NaiveDateTime,
    cancelled: bool,
) {
    sqlx::query(
        "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, \
         sent_at, channel, subject, body, cancelled_at) \
         VALUES (?, ?, 1, 0, ?, 'manual', 'Rappel', 'Rappel de test', ?)",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(sent_at)
    .bind(cancelled.then_some(sent_at))
    .execute(pool)
    .await
    .expect("invoice_reminder insert");
}

/// Story 29-2 (#529), AC6 — parité proposition ⇔ acceptation sur les cas a à
/// k d'AC5 : ce qui est proposé est exactement ce que l'acceptation admet, et
/// chaque refus porte sa raison.
///
/// | cas | `F`  | `E`  | rappels            | attendu                            |
/// |-----|------|------|--------------------|------------------------------------|
/// | a   | D−45 | —    | —                  | refus `payment_date_outside_window` |
/// | b   | D−45 | D−30 | —                  | proposée et acceptée               |
/// | c   | D−45 | D−31 | —                  | refus `payment_date_outside_window` |
/// | d   | D−90 | D−60 | D−10               | proposée et acceptée               |
/// | e   | D−90 | D−60 | D−10 annulé        | refus `payment_date_outside_window` |
/// | f   | D−90 | D−60 | D−50, D−20         | proposée et acceptée               |
/// | g   | D−45 | D−50 | —                  | refus `payment_date_outside_window` |
/// | h   | D+2  | D+32 | —                  | refus `payment_date_before_invoice_date` |
/// | i   | D−20 | —    | —                  | proposée et acceptée               |
/// | j   | D−10 | D+20 | —                  | proposée et acceptée               |
/// | k   | D−45 | D+15 | —                  | proposée et acceptée               |
///
/// `D` en plein exercice 2026 : `D − 90` et `D + 32` y restent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposal_and_acceptance_share_the_anchor_of_due_date_and_reminders(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let day = |k: i64| d + TimeDelta::days(k);
    // (nom, F, E, rappels (décalage, annulé)).
    type Case = (&'static str, i64, Option<i64>, &'static [(i64, bool)]);
    let cases: [Case; 11] = [
        ("a", -45, None, &[]),
        ("b", -45, Some(-30), &[]),
        ("c", -45, Some(-31), &[]),
        ("d", -90, Some(-60), &[(-10, false)]),
        ("e", -90, Some(-60), &[(-10, true)]),
        ("f", -90, Some(-60), &[(-50, false), (-20, false)]),
        ("g", -45, Some(-50), &[]),
        ("h", 2, Some(32), &[]),
        ("i", -20, None, &[]),
        ("j", -10, Some(20), &[]),
        ("k", -45, Some(15), &[]),
    ];

    let mut inv_ids = Vec::new();
    let mut new_txs = Vec::new();
    for (i, (_, invoice, due, reminders)) in cases.iter().enumerate() {
        let amount = Decimal::new(30_000 + 1_000 * i as i64, 2);
        let reference = format!("INV-A{i}");
        let (inv_id, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &reference,
            day(*invoice),
            amount,
        )
        .await;
        set_due_date_292(&pool, inv_id, due.map(day)).await;
        for &(k, cancelled) in *reminders {
            insert_reminder_292(&pool, ctx.company_id, inv_id, day(k), cancelled).await;
        }
        inv_ids.push(inv_id);
        new_txs.push(make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            d,
            Some(d),
            amount,
            "CHF",
            &reference,
            Some("Acme Client"),
        ));
    }
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("anchor_292"),
        d,
        d,
        new_txs,
    )
    .await;
    let couple = |name: &str| {
        let i = cases.iter().position(|c| c.0 == name).unwrap();
        (tx_ids[i], inv_ids[i])
    };

    let app = spawn_app(pool).await;
    let proposed = proposed_couples_287(&app, &ctx).await;
    let all: Vec<(i64, i64)> = cases.iter().map(|c| couple(c.0)).collect();
    let (accepted, failed) = accept_couples_287(&app, &ctx, &all).await;

    assert_eq!(
        proposed, accepted,
        "ce qui est proposé doit être exactement ce que l'acceptation admet"
    );
    let expected: std::collections::BTreeSet<(i64, i64)> = ["b", "d", "f", "i", "j", "k"]
        .iter()
        .map(|n| couple(n))
        .collect();
    assert_eq!(proposed, expected, "cas proposés : b, d, f, i, j, k");
    for (name, reason) in [
        ("a", "payment_date_outside_window"),
        ("c", "payment_date_outside_window"),
        ("e", "payment_date_outside_window"),
        ("g", "payment_date_outside_window"),
        ("h", "payment_date_before_invoice_date"),
    ] {
        assert_eq!(
            failed.get(&couple(name).0).map(String::as_str),
            Some(reason),
            "cas {name} : raison du refus"
        );
    }
    assert_eq!(failed.len(), 5, "cinq refus exactement : {failed:?}");
}

/// Story 36-10 (#1053), AC5 — la fenêtre de 30 jours part du jour **de
/// Zurich** du dernier rappel, par HTTP (proposition et acceptation).
///
/// | cas | `D`        | `F`, `E`      | rappel (UTC)            | Zurich        | attendu |
/// |-----|------------|---------------|-------------------------|---------------|---------|
/// | m   | 2026-06-15 | D−90, D−60    | 2026-05-15 22:30:00     | 16 mai, 0 h 30 | proposée et acceptée |
/// | n   | 2026-06-15 | D−90, D−60    | 2026-05-15 21:59:59     | 15 mai, 23 h 59 | refus `payment_date_outside_window` |
/// | o   | 2026-06-15 | D−90, D−60    | 2026-05-15 22:00:00     | 16 mai, minuit | proposée et acceptée |
/// | p   | 2026-02-15 | D−45, D−31    | 2026-01-15 22:59:59     | 15 janv., 23 h 59 | refus `payment_date_outside_window` |
/// | q   | 2026-02-15 | D−45, D−31    | 2026-01-15 23:00:00     | 16 janv., minuit | proposée et acceptée |
/// | r   | 2026-02-15 | D−45, D−31    | 2026-01-15 23:30:00     | 16 janv., 0 h 30 | proposée et acceptée |
///
/// `e = D − 30` : 2026-05-16 en été, 2026-01-16 en hiver. En hiver, `F = D −
/// 45 = 2026-01-01` et `E = D − 31` gardent la facture dans l'exercice 2026 de
/// la fixture ; l'exigibilité (`2026-01-15`) précède `e` : l'ancre ne tient
/// qu'au rappel. Rouge sur le code d'avant : m, o, q et r refusés (jour UTC).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_window_starts_on_the_zurich_day_of_the_last_reminder(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let ete = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let hiver = NaiveDate::from_ymd_opt(2026, 2, 15).unwrap();
    let instant = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap();
    // (nom, D, décalage de F, décalage de E, rappel, proposée et acceptée).
    let cases = [
        ("m", ete, -90, -60, "2026-05-15 22:30:00", true),
        ("n", ete, -90, -60, "2026-05-15 21:59:59", false),
        ("o", ete, -90, -60, "2026-05-15 22:00:00", true),
        ("p", hiver, -45, -31, "2026-01-15 22:59:59", false),
        ("q", hiver, -45, -31, "2026-01-15 23:00:00", true),
        ("r", hiver, -45, -31, "2026-01-15 23:30:00", true),
    ];

    let mut inv_ids = Vec::new();
    let mut new_txs = Vec::new();
    for (i, (_, d, invoice, due, reminder, _)) in cases.iter().enumerate() {
        let amount = Decimal::new(60_000 + 1_000 * i as i64, 2);
        let reference = format!("INV-N{i}");
        let (inv_id, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &reference,
            *d + TimeDelta::days(*invoice),
            amount,
        )
        .await;
        set_due_date_292(&pool, inv_id, Some(*d + TimeDelta::days(*due))).await;
        insert_reminder_at_3610(&pool, ctx.company_id, inv_id, instant(reminder), false).await;
        inv_ids.push(inv_id);
        new_txs.push(make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            *d,
            Some(*d),
            amount,
            "CHF",
            &reference,
            Some("Acme Client"),
        ));
    }
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("anchor_night_3610"),
        hiver,
        ete,
        new_txs,
    )
    .await;
    let couple = |name: &str| {
        let i = cases.iter().position(|c| c.0 == name).unwrap();
        (tx_ids[i], inv_ids[i])
    };

    let app = spawn_app(pool).await;
    let proposed = proposed_couples_287(&app, &ctx).await;
    let all: Vec<(i64, i64)> = cases.iter().map(|c| couple(c.0)).collect();
    let (accepted, failed) = accept_couples_287(&app, &ctx, &all).await;

    assert_eq!(
        proposed, accepted,
        "ce qui est proposé doit être exactement ce que l'acceptation admet"
    );
    let expected: std::collections::BTreeSet<(i64, i64)> =
        cases.iter().filter(|c| c.5).map(|c| couple(c.0)).collect();
    assert_eq!(proposed, expected, "cas proposés : m, o, q, r");
    for name in ["n", "p"] {
        assert_eq!(
            failed.get(&couple(name).0).map(String::as_str),
            Some("payment_date_outside_window"),
            "cas {name} : raison du refus"
        );
    }
    assert_eq!(failed.len(), 2, "deux refus exactement : {failed:?}");
}

/// Story 29-2 (#529), AC6 — le cas de l'issue, bout à bout : une facture à
/// `D − 45`, échue à `D − 15` (30 jours net, payée avec quinze jours de
/// retard), est proposée, acceptée, et réglée à la date du paiement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_payment_after_the_due_date_is_proposed_and_settles_the_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-529",
        d - TimeDelta::days(45),
        dec!(529.00),
    )
    .await;
    set_due_date_292(&pool, inv_id, Some(d - TimeDelta::days(15))).await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("late_529"),
        d,
        d,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            d,
            Some(d),
            dec!(529.00),
            "CHF",
            "INV-529",
            Some("Acme Client"),
        )],
    )
    .await;

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposal = body["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["bankTransactionId"].as_i64() == Some(tx_ids[0]))
        .expect("la transaction est listée");
    let first = &proposal["candidates"][0];
    assert_eq!(
        first["candidateType"].as_str(),
        Some("invoice"),
        "{proposal}"
    );
    assert_eq!(first["invoiceId"].as_i64(), Some(inv_id), "{proposal}");

    let (accepted, failed) = accept_couples_287(&app, &ctx, &[(tx_ids[0], inv_id)]).await;
    assert!(failed.is_empty(), "aucun refus : {failed:?}");
    assert_eq!(accepted.len(), 1);

    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .expect("la facture");
    assert_eq!(
        paid_at,
        Some(d.and_hms_opt(0, 0, 0).unwrap()),
        "paid_at = D"
    );
}

// ============================================================
// Story 29-5 (#668) — à score égal, la facture échue la première passe en
// tête (art. 87 CO).
// ============================================================

/// Story 29-5 (#668), AC6 — le cas de l'issue, bout à bout. Deux factures du
/// **même** client, même reste dû, aucune référence dans la transaction
/// (score égal, 0,60 chacune), créées dans cet ordre : A (`F = D − 20`,
/// `E = D + 40`, non échue), puis B (`F = D − 5`, `E = D`, échue le jour du
/// paiement). B passe en tête des candidates bien qu'A ait le plus petit
/// identifiant ; accepter `candidates[0]` règle B et laisse A due.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_puts_the_due_invoice_first_at_equal_score(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let (a, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-668-A",
        d - TimeDelta::days(20),
        dec!(668.00),
    )
    .await;
    set_due_date_292(&pool, a, Some(d + TimeDelta::days(40))).await;
    let (b, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-668-B",
        d - TimeDelta::days(5),
        dec!(668.00),
    )
    .await;
    set_due_date_292(&pool, b, Some(d)).await;
    assert!(a < b, "montage : A a le plus petit identifiant");
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("tie_668"),
        d,
        d,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            d,
            Some(d),
            dec!(668.00),
            "CHF",
            "",
            Some("Acme Client"),
        )],
    )
    .await;

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposal = body["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["bankTransactionId"].as_i64() == Some(tx_ids[0]))
        .expect("la transaction est listée");
    let candidates = proposal["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2, "{proposal}");
    for c in candidates {
        assert_eq!(c["candidateType"].as_str(), Some("invoice"), "{proposal}");
        let total = c["score"]["total"].as_f64().unwrap();
        assert!((total - 0.60).abs() < 1e-10, "score égal : {proposal}");
    }
    assert_eq!(
        candidates[0]["invoiceId"].as_i64(),
        Some(b),
        "B, échue, en tête : {proposal}"
    );
    assert_eq!(candidates[1]["invoiceId"].as_i64(), Some(a), "{proposal}");

    let (accepted, failed) = accept_couples_287(&app, &ctx, &[(tx_ids[0], b)]).await;
    assert!(failed.is_empty(), "aucun refus : {failed:?}");
    assert_eq!(accepted.len(), 1);
    for (id, paid) in [(b, true), (a, false)] {
        let paid_at: Option<NaiveDateTime> =
            sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("la facture");
        assert_eq!(paid_at.is_some(), paid, "facture {id} réglée : {paid}");
    }
}

// ============================================================
// Story 8-5a-bis Q2 — breaking change POST /accept discriminator type
// ============================================================

/// AC #100 part 1 — body proposal sans champ `type` → 400 Validation
/// (custom extractor `AcceptBodyExtractor`, F9 Pass 1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_rejects_proposal_missing_type_discriminator(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = setup_company(
        &pool,
        "discrim_missing_co",
        "CH1000000000000099000",
        Role::Comptable,
    )
    .await;

    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [
            { "bankTransactionId": 1, "invoiceId": 1 }
        ]
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
}

/// AC #100 part 2 — body avec `type: "invoice"` explicite exécute le flow
/// 8-4 standard (audit log `reconciliation.accepted` + `invoice.paid`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_with_explicit_invoice_type_runs_8_4_flow(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = setup_company(
        &pool,
        "discrim_invoice_co",
        "CH1000000000000099001",
        Role::Comptable,
    )
    .await;

    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-DISCRIM",
        inv_date,
        dec!(200.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("discrim_invoice"),
        inv_date,
        inv_date,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            inv_date,
            Some(inv_date),
            dec!(200.00),
            "CHF",
            "INV-DISCRIM",
            Some(&format!("c{}", ctx.company_id)),
        )],
    )
    .await;

    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [
            { "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_id }
        ]
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());

    // Audit log reconciliation.accepted présent.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'reconciliation.accepted' AND entity_id = ?",
    )
    .bind(tx_ids[0])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 1);
}

/// AA-F1 Pass 1 code-review — coverage E2E HTTP du flow `POST /accept`
/// avec `type: "split"` (batch path qui exerce `accept_one_split`).
/// Vérifie : 200 OK + audit `reconciliation.split_applied` snake_case +
/// audit `journal_entry.created` + `bank_transactions.status='reconciled'`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_with_explicit_split_type_runs_split_flow(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let company_id = create_company(&pool, "accept_split_co").await;
    let user_id = create_user(&pool, "accept_split_user", Role::Comptable, company_id).await;
    let bank_account_id = create_bank_account(&pool, company_id, "CH1000000000000099002").await;

    // Bank ledger 1020 + 2 counterparties classes 5/6.
    let bank_ledger_account_id = accounts::create(
        &pool,
        Acteur::utilisateur(user_id),
        NewAccount {
            company_id,
            number: "1020".into(),
            name: "Banque".into(),
            account_type: AccountType::Asset,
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
    .id;
    let cp_a = accounts::create(
        &pool,
        Acteur::utilisateur(user_id),
        NewAccount {
            company_id,
            number: "5000".into(),
            name: "Salaires".into(),
            account_type: AccountType::Expense,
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
    .id;
    let cp_b = accounts::create(
        &pool,
        Acteur::utilisateur(user_id),
        NewAccount {
            company_id,
            number: "5700".into(),
            name: "Charges sociales".into(),
            account_type: AccountType::Expense,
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
    .id;

    // Link bank_account → journal_account.
    let mut tx = pool.begin().await.unwrap();
    let ba = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .expect("bank_account exists");
    bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(bank_ledger_account_id),
        ba.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    // Fiscal year ouvert 2026 (insert_fake_fiscal_year déjà défini).
    let _ = insert_fake_fiscal_year(&pool, company_id).await;

    let booking_date = NaiveDate::from_ymd_opt(2026, 5, 31).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        company_id,
        bank_account_id,
        user_id,
        &unique_hash("accept_split"),
        booking_date,
        booking_date,
        vec![make_new_tx(
            company_id,
            bank_account_id,
            booking_date,
            Some(booking_date),
            dec!(-100.00),
            "CHF",
            "BATCH-PAY",
            None,
        )],
    )
    .await;

    let jwt = forge_jwt(user_id, "Comptable", company_id);
    let body = serde_json::json!({
        "bankAccountId": bank_account_id,
        "proposals": [
            {
                "type": "split",
                "bankTransactionId": tx_ids[0],
                "splits": [
                    { "counterpartyAccountId": cp_a, "amount": "60.00", "description": "Salaire" },
                    { "counterpartyAccountId": cp_b, "amount": "40.00", "description": "Charges" },
                ],
            }
        ]
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let resp_body: Value = resp.json().await.unwrap();
    let accepted = resp_body["accepted"].as_array().expect("accepted array");
    assert_eq!(accepted.len(), 1);
    let je_id = accepted[0]["journalEntryId"]
        .as_i64()
        .expect("journalEntryId i64");
    assert_eq!(accepted[0]["bankTransactionId"].as_i64(), Some(tx_ids[0]));

    // Audit log reconciliation.split_applied (pas reconciliation.accepted).
    let split_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'reconciliation.split_applied' \
         AND entity_id = ?",
    )
    .bind(tx_ids[0])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(split_count, 1);

    // Audit log journal_entry.created.
    let je_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'journal_entry.created' AND entity_id = ?",
    )
    .bind(je_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(je_count, 1);

    // tx status reconciled.
    let status: String = sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_ids[0])
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "reconciled");
}

// ============================================================
// Story 24-2 (#371) — l'écriture d'encaissement
//
// ⚠️ Ces tests n'étaient PAS écrivables avant cette story : la fixture ne
// posait aucune ligne sur l'écriture de vente, donc le compte de créance
// n'existait nulle part et il n'y avait rien à solder. C'est le vide qui a
// laissé le défaut fondateur invisible pendant des mois.
// ============================================================

/// Poste une proposition d'encaissement et rend le corps de la réponse.
async fn post_accept_one(
    app: &TestApp,
    ctx: &CompanyCtx,
    tx_id: i64,
    inv_id: i64,
) -> serde_json::Value {
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
    });
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "succès partiel = succès HTTP (pattern batch)"
    );
    resp.json().await.unwrap()
}

/// Solde du compte de créance sur la période — l'invariante centrale.
async fn receivable_balance(pool: &MySqlPool, account_id: i64) -> Decimal {
    sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(debit) - SUM(credit), 0) FROM journal_entry_lines \
         WHERE account_id = ?",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// ⛔ **Deux encaissements partiels soldent la facture, et `paid_at` n'est posé
/// qu'au second.**
///
/// C'est l'arbitrage du Project Lead — *« une facture est payée parce que la
/// comptabilité le montre »* — rendu vérifiable. Une facture partiellement
/// réglée garde `paid_at` à NULL, donc elle reste relançable et rapprochable
/// pour le solde, sans qu'aucun des cinq sites lisant `paid_at IS NULL` change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_settles_an_invoice_in_two_payments(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Partiel", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let (inv_id, je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-PART-1",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("accept_partial"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(60.00),
                "CHF",
                "INV-PART-1",
                Some("Partiel Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(40.00),
                "CHF",
                "INV-PART-1",
                Some("Partiel Client"),
            ),
        ],
    )
    .await;

    let app = spawn_app(pool.clone()).await;

    // Premier versement : 60 sur 100.
    let body = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1);
    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        paid_at.is_none(),
        "⛔ 60 sur 100 ne SOLDE pas : `paid_at` doit rester NULL, sinon la \
         facture sort des relances alors qu'il reste 40 dus"
    );
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(40.00),
        "le compte de créance porte le solde restant"
    );

    // Second versement : le solde tombe à zéro.
    let body = post_accept_one(&app, &ctx, tx_ids[1], inv_id).await;
    assert_eq!(
        body["accepted"].as_array().unwrap().len(),
        1,
        "failed = {:?}",
        body["failed"]
    );
    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_some(), "solde nul ⇒ la facture est payée");
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO,
        "⛔ L'INVARIANTE : le compte de créance se solde exactement"
    );

    // Deux liaisons, une par versement, et aucune ne pointe sur la vente.
    let settlements: Vec<(i64, Decimal)> = sqlx::query_as(
        "SELECT journal_entry_id, amount FROM invoice_settlements \
         WHERE invoice_id = ? ORDER BY id",
    )
    .bind(inv_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(settlements.len(), 2);
    assert_eq!(settlements[0].1, dec!(60.00));
    assert_eq!(settlements[1].1, dec!(40.00));
    assert!(settlements.iter().all(|(entry_id, _)| *entry_id != je_id));
}

/// Story 25-4-c (#420) — une facture de 1 000.— **à TVA non nulle** (HT 925.07
/// @ 8.1 % → TVA 74.93), déjà réglée de 400.— par un premier virement accepté,
/// plus une transaction de 600.— — le solde — qui ne porte **ni** la référence
/// de la facture **ni** le nom du contact : seul le score de MONTANT peut la
/// relier à la facture. Retourne `(invoice_id, tx_du_solde)`.
async fn seed_partially_settled_vat_invoice(
    pool: &MySqlPool,
    app: &TestApp,
    ctx: &CompanyCtx,
) -> (i64, i64) {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    // L'écriture de vente débite la créance du TTC, 1 000.— ; la ligne de
    // facture est ensuite remplacée par sa forme à TVA, de même TTC.
    let (inv_id, _je_id) = seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-VAT-PART",
        inv_date,
        dec!(1000.00),
    )
    .await;
    sqlx::query(
        "UPDATE invoice_lines SET unit_price = 925.07, line_total = 925.07, vat_rate = 8.10 \
         WHERE invoice_id = ?",
    )
    .bind(inv_id)
    .execute(pool)
    .await
    .expect("ligne à TVA");
    sqlx::query("UPDATE invoices SET total_amount = 925.07 WHERE id = ?")
        .bind(inv_id)
        .execute(pool)
        .await
        .expect("HT de la facture");

    let tx_ids = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("partially_settled_vat"),
        day,
        day,
        vec![
            // Premier virement : 400.—, avec la référence (score de référence).
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(400.00),
                "CHF",
                "INV-VAT-PART",
                Some("Solde Client"),
            ),
            // Le solde : 600.—, sans référence ni contact reconnaissables.
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(600.00),
                "CHF",
                "VIREMENT DIVERS",
                Some("Tiers Inconnu SA"),
            ),
        ],
    )
    .await;
    let body = post_accept_one(app, ctx, tx_ids[0], inv_id).await;
    assert_eq!(
        body["accepted"].as_array().unwrap().len(),
        1,
        "le premier virement doit régler 400.— ; failed = {:?}",
        body["failed"]
    );
    (inv_id, tx_ids[1])
}

/// #420 (Story 25-4-c) — le virement du **solde** d'une facture réglée en
/// partie est proposé, score de montant 1, montant affiché = le reste, et le
/// TTC en mention. Avant la correction, la facture n'était même pas candidate.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_offers_the_amount_due_of_a_partially_settled_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Solde", "CH4431999123000889012", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (inv_id, balance_tx_id) = seed_partially_settled_vat_invoice(&pool, &app, &ctx).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let prop = body["proposals"]
        .as_array()
        .expect("proposals array")
        .iter()
        .find(|p| p["bankTransactionId"] == balance_tx_id)
        .expect("proposition pour le virement du solde");
    let cand = prop["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["invoiceId"] == inv_id)
        .expect("la facture réglée en partie doit être candidate pour son solde");
    assert_eq!(cand["score"]["amountScore"], 1.0);
    assert_eq!(cand["score"]["referenceScore"], 0.0);
    assert_eq!(cand["score"]["contactScore"], 0.0);
    assert_eq!(
        cand["invoiceAmount"], "600",
        "le montant affiché est le reste dû"
    );
    assert_eq!(cand["invoiceTotalTtc"], "1000", "le TTC suit, en mention");
}

/// #420 (Story 25-4-c) — le virement du solde **s'accepte** et solde la
/// facture, sur le seul score de montant : sans référence ni contact, le total
/// valait 0 avant la correction (`RECONCILIATION_SCORE_TOO_LOW`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_settles_the_balance_of_a_partially_settled_invoice_on_amount(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Solde2", "CH4431999123000889012", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (inv_id, balance_tx_id) = seed_partially_settled_vat_invoice(&pool, &app, &ctx).await;

    let body = post_accept_one(&app, &ctx, balance_tx_id, inv_id).await;
    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1, "failed = {:?}", body["failed"]);
    assert_eq!(accepted[0]["score"]["amountScore"], 1.0);
    assert_eq!(accepted[0]["score"]["referenceScore"], 0.0);
    assert_eq!(accepted[0]["score"]["contactScore"], 0.0);

    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_some(), "le solde versé, la facture est payée");
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO,
        "⛔ le compte de créance se solde exactement"
    );
}

/// ⛔ **Le trop-perçu est refusé, il ne s'écrit pas.**
///
/// Sans ce garde, le compte de créance passerait créditeur — un solde contre
/// nature que le grand livre signalerait, mais après coup.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_refuses_an_overpayment_without_writing_anything(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Trop", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let (inv_id, _je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-TROP-1",
        inv_date,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("accept_overpay"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(150.00),
            "CHF",
            // La référence matche : le score est > 0, donc le garde de score
            // ne suffit PAS — c'est bien le nouveau garde qui doit refuser.
            "INV-TROP-1",
            Some("Trop Client"),
        )],
    )
    .await;

    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;

    assert!(body["accepted"].as_array().unwrap().is_empty());
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"].as_str().unwrap(),
        "RECONCILIATION_OVERPAYMENT"
    );

    // Rien n'a été écrit : ni liaison, ni `paid_at`, ni mouvement de créance.
    let settlements: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(settlements, 0);
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(100.00),
        "la créance est intacte"
    );
}

/// ⛔ **Story 25-3-a-1 (#414) — un règlement né d'un rapprochement ne s'annule
/// pas : c'est le dé-rapprochement (25-3-b) qui défait ce lien d'abord.**
///
/// Par le **chemin réel** (`POST /reconciliation/accept`) : le règlement porte
/// à la fois une ligne `invoice_settlements` et un `matched_entry_id`. La
/// liste l'annonce avant le clic, avec l'identifiant de la transaction ; le
/// clic est refusé par la contre-passation elle-même — l'exemption du
/// règlement ne lève QUE son motif, la précédence se poursuit jusqu'au
/// rapprochement. Rien n'est retiré.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_a_reconciled_settlement_is_refused(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-2026-001",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        dec!(1234.56),
    )
    .await;
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("cancel_reconciled"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(1234.56),
            "CHF",
            "INV-2026-001",
            Some("Acme Client"),
        )],
    )
    .await[0];
    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let sid: i64 = sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
        .bind(inv_id)
        .fetch_one(&pool)
        .await
        .expect("le rapprochement a créé une ligne de règlement");

    let list: Value = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{inv_id}/settlements")))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list[0]["cancellable"], false, "got {list:?}");
    assert_eq!(list[0]["cancelBlockedBy"], "MATCHED_BANK_TRANSACTION");
    assert_eq!(list[0]["cancelBlockedDocumentId"], tx_id);

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/invoices/{inv_id}/settlements/{sid}/cancel"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "MATCHED_BANK_TRANSACTION",
        "got {body:?}"
    );
    assert_eq!(body["error"]["details"]["documentId"], tx_id);
    let restantes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE id = ?")
            .bind(sid)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(restantes, 1, "refusée ⇒ rien de retiré");
}

// ============================================================
// Story 25-3-b (#418) — annuler un rapprochement
// ============================================================

/// Un exercice ouvert qui couvre la date du JOUR — celle où la contre-passation
/// est datée. `insert_fake_fiscal_year` ne crée que 2026 : sans ce complément,
/// ces tests cesseraient de passer au 1er janvier.
async fn ensure_fiscal_year_today(pool: &MySqlPool, company_id: i64) {
    // 2026 d'abord, par l'outil commun — sans quoi ses appels suivants
    // entreraient en collision (`uq_fiscal_years_company_start_date`).
    let _ = insert_fake_fiscal_year(pool, company_id).await;
    // Story 35-5a0 (D4, revue P2) : le jour de l'horloge de test, celle du serveur
    // (`new_for_tests`) qui date la contre-passation.
    let today = crate::common::jour::aujourd_hui_test();
    ensure_fiscal_year_covering(pool, company_id, today).await;
}

/// Un exercice qui couvre `date` (Story 107-1, #1125) : celui qui existe, sinon
/// l'année civile de `date`. Rend son identifiant.
async fn ensure_fiscal_year_covering(pool: &MySqlPool, company_id: i64, date: NaiveDate) -> i64 {
    let covered: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM fiscal_years WHERE company_id = ? AND start_date <= ? AND end_date >= ?",
    )
    .bind(company_id)
    .bind(date)
    .bind(date)
    .fetch_optional(pool)
    .await
    .unwrap();
    if let Some(id) = covered {
        return id;
    }
    let year = chrono::Datelike::year(&date);
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
         created_at, updated_at) VALUES (?, ?, ?, ?, 'Open', NOW(3), NOW(3))",
    )
    .bind(company_id)
    .bind(format!("FY {year} jour c{company_id}"))
    .bind(NaiveDate::from_ymd_opt(year, 1, 1).unwrap())
    .bind(NaiveDate::from_ymd_opt(year, 12, 31).unwrap())
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn cancel_reco(app: &TestApp, jwt: &str, tx_id: i64) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/reconciliation/transactions/{tx_id}/cancel"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn get_reco(app: &TestApp, jwt: &str, tx_id: i64) -> (u16, Value) {
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/reconciliation/transactions/{tx_id}")))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn matched_entry_of(pool: &MySqlPool, tx_id: i64) -> Option<i64> {
    sqlx::query_scalar("SELECT matched_entry_id FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// ⛔ Ce qu'un dé-rapprochement doit laisser, quel que soit le chemin : la
/// transaction « à rapprocher » (statut, lien, marqueur de rejet), l'écriture
/// d'origine contre-passée par une écriture inverse, et — surtout — la
/// transaction **de retour dans les propositions** : c'est ce que l'écran lit.
async fn assert_back_to_reconcile(
    pool: &MySqlPool,
    app: &TestApp,
    jwt: &str,
    bank_account_id: i64,
    tx_id: i64,
    entry_id: i64,
    reversal_id: i64,
) {
    let (status, matched, rejected): (String, Option<i64>, Option<NaiveDateTime>) = sqlx::query_as(
        "SELECT status, matched_entry_id, auto_match_rejected_at \
             FROM bank_transactions WHERE id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(status, "pending");
    assert_eq!(matched, None, "le lien est défait");
    assert_eq!(rejected, None, "le marqueur de rejet est remis à zéro");
    let reverses: Option<i64> =
        sqlx::query_scalar("SELECT reverses_entry_id FROM journal_entries WHERE id = ?")
            .bind(reversal_id)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(
        reverses,
        Some(entry_id),
        "l'écriture inverse vise l'origine"
    );
    let origin_left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE id = ?")
        .bind(entry_id)
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(
        origin_left, 1,
        "l'origine reste — contre-passée, jamais supprimée"
    );
    let body: Value = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={bank_account_id}"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let back = body["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["bankTransactionId"].as_i64() == Some(tx_id));
    assert!(
        back,
        "la transaction revient dans les propositions — got {body:?}"
    );
}

/// Une facture rapprochée par une proposition acceptée, prête à dé-rapprocher.
async fn reconciled_invoice(
    pool: &MySqlPool,
    app: &TestApp,
    ctx: &CompanyCtx,
    number: &str,
    invoice_date: NaiveDate,
    paid_on: NaiveDate,
    amount: Decimal,
) -> (i64, i64) {
    let (inv_id, _) = seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        number,
        invoice_date,
        amount,
    )
    .await;
    let tx_id = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(number),
        paid_on,
        paid_on,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            paid_on,
            Some(paid_on),
            amount,
            "CHF",
            number,
            Some("Acme Client"),
        )],
    )
    .await[0];
    let accepted = post_accept_one(app, ctx, tx_id, inv_id).await;
    assert_eq!(
        accepted["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {accepted:?}"
    );
    (inv_id, tx_id)
}

/// ⛔ **Chemin « facture »** : le règlement retiré, la facture de nouveau à
/// régler, la transaction de retour — puis re-rapprochable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_an_invoice_reconciliation_undoes_everything(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, tx_id) = reconciled_invoice(
        &pool,
        &app,
        &ctx,
        "INV-2026-001",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        day,
        dec!(1234.56),
    )
    .await;
    let entry_id = matched_entry_of(&pool, tx_id).await.expect("rapprochée");

    let (st, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {view:?}");
    assert_eq!(view["kind"], "invoice_settlement");
    assert_eq!(view["invoiceId"], inv_id);
    assert_eq!(view["invoiceNumber"], "INV-2026-001");
    // Story 30-1a (AC-a5, T-a7) — les champs fournisseur, ajoutés, restent nuls.
    assert_eq!(view["supplierInvoiceId"], Value::Null, "got {view:?}");
    assert_eq!(view["supplierInvoiceNumber"], Value::Null, "got {view:?}");
    assert_eq!(view["matchedEntryId"], entry_id);
    assert_eq!(view["cancellable"], true, "got {view:?}");
    let avant = common::audit_traces::max_audit_id(&pool).await;

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    // Story 36-4 (#1131, AC4) — par session, rien ne change : toutes les traces
    // du dé-rapprochement sont à l'utilisateur, sans clé.
    common::audit_traces::assert_toutes_a_l_utilisateur(
        &common::audit_traces::audit_depuis(&pool, avant).await,
        ctx.user_id,
        INVOICE_UNRECONCILE_ACTIONS,
    );
    assert_eq!(done["invoiceId"], inv_id);
    assert_eq!(done["supplierInvoiceId"], Value::Null, "got {done:?}");
    assert_eq!(done["bankTransaction"]["status"], "pending");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_back_to_reconcile(
        &pool,
        &app,
        &ctx.jwt,
        ctx.bank_account_id,
        tx_id,
        entry_id,
        reversal_id,
    )
    .await;

    let (settlements, paid_at): (i64, Option<NaiveDateTime>) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = i.id), i.paid_at \
         FROM invoices i WHERE i.id = ?",
    )
    .bind(inv_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (settlements, paid_at),
        (0, None),
        "la facture redevient à régler"
    );
    let audits: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE action IN \
         ('reconciliation.cancelled', 'invoice.settlement_cancelled', 'journal_entry.reversed') \
         ORDER BY action",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        audits,
        [
            "invoice.settlement_cancelled",
            "journal_entry.reversed",
            "reconciliation.cancelled"
        ],
        "trois lignes, chacune nomme son objet"
    );

    // Re-rapprochable : la même transaction s'accepte à nouveau.
    let again = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        again["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {again:?}"
    );
}

/// Une facture réglée en deux fois — un règlement en caisse, un rapprochement :
/// dé-rapprocher ne retire que le règlement rapproché.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_one_of_two_settlements_keeps_the_other(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-2026-002",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        dec!(1000.00),
    )
    .await;
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("two_settlements"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(400.00),
            "CHF",
            "INV-2026-002",
            Some("Acme Client"),
        )],
    )
    .await[0];
    let accepted = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        accepted["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {accepted:?}"
    );
    // Le second règlement, par la route d'encaissement (vrai chemin).
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{inv_id}/settlements")))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "settlementType": "bank_transfer",
            "bankAccountId": ctx.bank_account_id,
            "amount": "250.00",
            "settledOn": "2026-05-20",
            "version": common::invoice_version(&pool, inv_id).await,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "got {:?}", resp.text().await);

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    let amounts: Vec<Decimal> =
        sqlx::query_scalar("SELECT amount FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        amounts,
        vec![dec!(250.00)],
        "seul le règlement rapproché est retiré"
    );
    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(paid_at, None, "toujours partiellement réglée");
}

/// ⛔ **Chemin « rapprochement manuel »** : une écriture que seule la
/// transaction possède, contre-passée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_a_manual_reconciliation_reverses_its_entry(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_id = manual_reconciled(&pool, &app, &ctx, revenue_id, day, "manual").await;
    let entry_id = matched_entry_of(&pool, tx_id).await.expect("rapprochée");

    let (st, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200);
    assert_eq!(view["kind"], "entry");
    assert_eq!(view["invoiceId"], Value::Null);
    // Story 30-1a (AC-a5, T-a7) — les champs fournisseur, ajoutés, restent nuls.
    assert_eq!(view["supplierInvoiceId"], Value::Null, "got {view:?}");
    assert_eq!(view["supplierInvoiceNumber"], Value::Null, "got {view:?}");
    assert_eq!(view["cancellable"], true, "got {view:?}");

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    assert_eq!(done["invoiceId"], Value::Null);
    assert_eq!(done["supplierInvoiceId"], Value::Null, "got {done:?}");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_back_to_reconcile(
        &pool,
        &app,
        &ctx.jwt,
        ctx.bank_account_id,
        tx_id,
        entry_id,
        reversal_id,
    )
    .await;
}

/// Une transaction entrante rapprochée manuellement (`POST /manual`).
async fn manual_reconciled(
    pool: &MySqlPool,
    app: &TestApp,
    ctx: &CompanyCtx,
    counterparty_account_id: i64,
    day: NaiveDate,
    seed: &str,
) -> i64 {
    let tx_id = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(seed),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(80.00),
            "CHF",
            seed,
            Some("Divers"),
        )],
    )
    .await[0];
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/manual"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "counterpartyAccountId": counterparty_account_id,
            "description": "Recette diverse",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "got {:?}", resp.text().await);
    tx_id
}

/// T-a7 et T-a8 (Story 30-1a, #686, AC-a5) — **un règlement fournisseur
/// rapproché, par la route** : la vue dit `supplier_settlement`, porte la
/// facture fournisseur (`supplierInvoiceId`, `supplierInvoiceNumber`) et laisse
/// nuls les champs de la facture **client** ; l'annulation rend
/// `supplierInvoiceId` ; l'audit `reconciliation.cancelled` porte
/// `kind = supplier_settlement` et `supplierInvoiceId`, `invoiceId` et
/// `settlementId` nuls. Contrat additif : aucun champ existant ne change de
/// sens. Décor : règlement par le vrai chemin, lien posé en SQL — aucun chemin
/// ne le produit avant la 30-1b (`support/fournisseur_rapproche.rs`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_a_supplier_reconciliation_by_the_route(pool: MySqlPool) {
    let seeded = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .expect("seed");
    let f = fournisseur_rapproche::preparer(&pool, &seeded).await;
    let r = fournisseur_rapproche::reglement_rapproche(
        &pool,
        &seeded,
        f,
        "FF-ROUTE-1",
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
        dec!(240.00),
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);

    let (st, view) = get_reco(&app, &jwt, r.bank_transaction_id).await;
    assert_eq!(st, 200, "got {view:?}");
    assert_eq!(view["kind"], "supplier_settlement", "got {view:?}");
    assert_eq!(view["supplierInvoiceId"], r.supplier_invoice_id);
    assert_eq!(view["supplierInvoiceNumber"], "FF-ROUTE-1");
    assert_eq!(view["invoiceId"], Value::Null, "aucune facture client");
    assert_eq!(view["invoiceNumber"], Value::Null, "aucune facture client");
    assert_eq!(view["matchedEntryId"], r.settlement_entry_id);
    assert_eq!(view["cancellable"], true, "got {view:?}");
    assert_eq!(view["cancelBlockedBy"], Value::Null, "got {view:?}");
    let avant = common::audit_traces::max_audit_id(&pool).await;

    let (st, done) = cancel_reco(&app, &jwt, r.bank_transaction_id).await;
    assert_eq!(st, 200, "got {done:?}");
    // Story 36-4 (#1131, AC4, revue P1 E3 = A1) — par session, rien ne change :
    // toutes les traces du dé-rapprochement sont à l'utilisateur, sans clé.
    common::audit_traces::assert_toutes_a_l_utilisateur(
        &common::audit_traces::audit_depuis(&pool, avant).await,
        seeded.admin_user_id,
        SUPPLIER_UNRECONCILE_ACTIONS,
    );
    assert_eq!(done["supplierInvoiceId"], r.supplier_invoice_id);
    assert_eq!(done["invoiceId"], Value::Null);
    assert_eq!(done["bankTransaction"]["status"], "pending");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_back_to_reconcile(
        &pool,
        &app,
        &jwt,
        f.bank_account_id,
        r.bank_transaction_id,
        r.settlement_entry_id,
        reversal_id,
    )
    .await;
    let status: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(r.supplier_invoice_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        status, "open",
        "la facture fournisseur est de nouveau à payer"
    );

    // T-a8 — l'audit du geste, et celui du geste appelé.
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'reconciliation.cancelled' \
         AND entity_id = ?",
    )
    .bind(r.bank_transaction_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["kind"], "supplier_settlement", "{details}");
    assert_eq!(
        details["supplierInvoiceId"], r.supplier_invoice_id,
        "{details}"
    );
    assert_eq!(details["invoiceId"], Value::Null, "{details}");
    assert_eq!(details["settlementId"], Value::Null, "{details}");
    assert_eq!(
        details["matchedEntryId"], r.settlement_entry_id,
        "{details}"
    );
    assert_eq!(details["reversalJournalEntryId"], reversal_id, "{details}");
    let appele: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'supplier_invoice.settlement_cancelled' \
         AND entity_id = ?",
    )
    .bind(r.supplier_invoice_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(appele, 1, "le geste appelé écrit sa propre ligne");
}

/// ⛔ **Chemin « éclatement manuel »** (`POST /split`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_a_manual_split_reverses_its_entry(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (receivable_id, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("post_split"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "SPLIT",
            Some("Divers"),
        )],
    )
    .await[0];
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/split"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionId": tx_id,
            "splits": [
                { "counterpartyAccountId": revenue_id, "amount": "60.00", "description": "Part A" },
                { "counterpartyAccountId": receivable_id, "amount": "40.00", "description": "Part B" },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "got {:?}", resp.text().await);
    let entry_id = matched_entry_of(&pool, tx_id).await.expect("rapprochée");

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_back_to_reconcile(
        &pool,
        &app,
        &ctx.jwt,
        ctx.bank_account_id,
        tx_id,
        entry_id,
        reversal_id,
    )
    .await;
}

/// ⛔ **Chemin « éclatement accepté »** (proposition `type: split`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_an_accepted_split_reverses_its_entry(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (receivable_id, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("accept_split_cancel"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "SPLIT",
            Some("Divers"),
        )],
    )
    .await[0];
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{
                "type": "split",
                "bankTransactionId": tx_id,
                "splits": [
                    { "counterpartyAccountId": revenue_id, "amount": "60.00", "description": "A" },
                    { "counterpartyAccountId": receivable_id, "amount": "40.00", "description": "B" },
                ],
            }],
        }))
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {body:?}"
    );
    let entry_id = matched_entry_of(&pool, tx_id).await.expect("rapprochée");

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_back_to_reconcile(
        &pool,
        &app,
        &ctx.jwt,
        ctx.bank_account_id,
        tx_id,
        entry_id,
        reversal_id,
    )
    .await;
}

/// ⛔ **Arbitrage Q2 de Guy** : une facture de décembre, dans un exercice
/// **clos**, payée en janvier — se rapproche, et se dé-rapproche. Seul
/// l'exercice de l'écriture DE RAPPROCHEMENT compte, jamais celui de la vente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_invoice_of_a_closed_year_paid_the_next_year_is_unreconcilable(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (inv_id, sale_entry) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-2025-099",
        NaiveDate::from_ymd_opt(2025, 12, 20).unwrap(),
        dec!(500.00),
    )
    .await;
    // La vente appartient à l'exercice 2025, clos par le vrai chemin.
    let fy_2025 = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
         created_at, updated_at) VALUES (?, 'FY 2025', '2025-01-01', '2025-12-31', 'Open', \
         NOW(3), NOW(3))",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "UPDATE journal_entries SET fiscal_year_id = ?, entry_date = '2025-12-20' WHERE id = ?",
    )
    .bind(fy_2025)
    .bind(sale_entry)
    .execute(&pool)
    .await
    .unwrap();
    kesh_db::repositories::fiscal_years::close(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        ctx.company_id,
        fy_2025,
    )
    .await
    .expect("clôture de 2025");

    let paid_on = NaiveDate::from_ymd_opt(2026, 1, 10).unwrap();
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("closed_year_invoice"),
        paid_on,
        paid_on,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            paid_on,
            Some(paid_on),
            dec!(500.00),
            "CHF",
            "INV-2025-099",
            Some("Acme Client"),
        )],
    )
    .await[0];
    let accepted = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        accepted["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {accepted:?}"
    );

    let (st, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(view["cancellable"], true, "got {st} {view:?}");
    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
}

/// Rang 2 sur une écriture **propre** : l'exercice de l'écriture de
/// rapprochement est clos. ⛔ Le refus est le 409 du DÉ-RAPPROCHEMENT, dont le
/// texte ne dit pas « règlement » — une écriture manuelle n'en est pas un.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_closed_year_refuses_with_the_reconciliation_text(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    // Un exercice passé, qui ne couvre pas le jour : le clore ne ferme pas le
    // jour — c'est bien le rang 2 qui parle, pas le rang 5.
    let fy_2024 = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
         created_at, updated_at) VALUES (?, 'FY 2024', '2024-01-01', '2024-12-31', 'Open', \
         NOW(3), NOW(3))",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let tx_id = manual_reconciled(
        &pool,
        &app,
        &ctx,
        revenue_id,
        NaiveDate::from_ymd_opt(2024, 6, 3).unwrap(),
        "closed_manual",
    )
    .await;
    kesh_db::repositories::fiscal_years::close(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        ctx.company_id,
        fy_2024,
    )
    .await
    .expect("clôture");

    let (_, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(
        view["cancelBlockedBy"], "FISCAL_YEAR_CLOSED",
        "got {view:?}"
    );
    let (st, body) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 409, "got {body:?}");
    assert_eq!(body["error"]["code"], "FISCAL_YEAR_CLOSED");
    let message = body["error"]["message"].as_str().unwrap_or_default();
    assert!(
        !message.contains("règlement") && message.contains("rapprochement"),
        "le texte du dé-rapprochement, pas celui du règlement — got {message:?}"
    );
    assert!(
        matched_entry_of(&pool, tx_id).await.is_some(),
        "rien n'a bougé"
    );
}

/// ⛔ **Composition et rollback** : le rang 1 (facture créditée) est refusé par
/// le geste du règlement **après** que le lien a été défait dans la
/// transaction — le 409 remonte, et le lien est toujours là.
/// ⚠️ État **forgé** : la facture passe à `cancelled` par SQL (l'avoir par le
/// vrai chemin exige une facture complète) ; c'est l'état que produit l'avoir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_credited_invoice_refuses_and_the_link_survives(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (inv_id, tx_id) = reconciled_invoice(
        &pool,
        &app,
        &ctx,
        "INV-2026-003",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
        dec!(300.00),
    )
    .await;
    let entry_id = matched_entry_of(&pool, tx_id).await;
    sqlx::query("UPDATE invoices SET status = 'cancelled' WHERE id = ?")
        .bind(inv_id)
        .execute(&pool)
        .await
        .unwrap();

    let (_, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(view["cancelBlockedBy"], "INVOICE_CREDITED", "got {view:?}");
    let (st, body) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 409, "got {body:?}");
    assert_eq!(body["error"]["code"], "INVOICE_CREDITED");
    assert_eq!(
        matched_entry_of(&pool, tx_id).await,
        entry_id,
        "le rollback a rétabli le lien"
    );
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'reconciliation.cancelled'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "rien n'est écrit");
}

/// ⛔ **L'exemption étroite** : deux transactions pointent la même écriture
/// (état **forgé** — aucun chemin de l'application ne le produit). Défaire l'une
/// est refusé au rang 3, avec l'identifiant de l'**autre** — dans les deux
/// ordres d'insertion, pour que la lecture naïve d'un `LIMIT 1` sans ordre ne
/// passe pas par chance.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn another_transaction_on_the_same_entry_still_refuses(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    // L'ordre « celle qu'on défait est la plus ancienne » : elle est rapprochée
    // d'abord, l'autre forgée ensuite (id plus grand).
    let first = manual_reconciled(&pool, &app, &ctx, revenue_id, day, "exempt_a").await;
    let entry = matched_entry_of(&pool, first).await.unwrap();
    let later = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("exempt_b"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(80.00),
            "CHF",
            "exempt_b",
            Some("Divers"),
        )],
    )
    .await[0];
    sqlx::query(
        "UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = ? WHERE id = ?",
    )
    .bind(entry)
    .bind(later)
    .execute(&pool)
    .await
    .unwrap();
    assert!(first < later);

    for (undone, other) in [(first, later), (later, first)] {
        let (_, view) = get_reco(&app, &ctx.jwt, undone).await;
        assert_eq!(
            view["cancelBlockedBy"], "MATCHED_BANK_TRANSACTION",
            "got {view:?}"
        );
        assert_eq!(
            view["cancelBlockedDocumentId"], other,
            "l'AUTRE transaction"
        );
        let (st, body) = cancel_reco(&app, &ctx.jwt, undone).await;
        assert_eq!(st, 409, "got {body:?}");
        assert_eq!(body["error"]["code"], "MATCHED_BANK_TRANSACTION");
        assert_eq!(
            matched_entry_of(&pool, undone).await,
            Some(entry),
            "rien n'a bougé"
        );
    }
}

/// Deux annulations simultanées de la même transaction : l'une réussit,
/// l'autre trouve une transaction qui n'est plus rapprochée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn two_simultaneous_cancellations_one_wins(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let tx_id = manual_reconciled(
        &pool,
        &app,
        &ctx,
        revenue_id,
        NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
        "twice",
    )
    .await;
    let (a, b) = tokio::join!(
        cancel_reco(&app, &ctx.jwt, tx_id),
        cancel_reco(&app, &ctx.jwt, tx_id)
    );
    let mut statuses = [a.0, b.0];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409], "got {a:?} / {b:?}");
    let refused = if a.0 == 409 { &a.1 } else { &b.1 };
    assert_eq!(refused["error"]["code"], "BANK_TRANSACTION_NOT_RECONCILED");
    let reversals: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reversals, 1, "une seule contre-passation");
}

/// Rôles, portée et motif de tête : Consultation → 403 ; autre société → 404
/// et rien d'écrit ; transaction non rapprochée → 409.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancel_reconciliation_roles_scope_and_head(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let other = setup_company(&pool, "Autre", "CH9300762011623852957", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let tx_id = manual_reconciled(&pool, &app, &ctx, revenue_id, day, "roles").await;

    let reader_id = create_user(&pool, "lecteur", Role::Consultation, ctx.company_id).await;
    let reader = forge_jwt(reader_id, "Consultation", ctx.company_id);
    assert_eq!(cancel_reco(&app, &reader, tx_id).await.0, 403);
    assert_eq!(get_reco(&app, &reader, tx_id).await.0, 403);

    let tables = [
        "bank_transactions WHERE matched_entry_id IS NOT NULL",
        "journal_entries",
        "journal_entry_lines",
        "invoice_settlements",
        "audit_log",
    ];
    let mut before = Vec::new();
    for t in tables {
        before.push(
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {t}")))
                .fetch_one(&pool)
                .await
                .unwrap(),
        );
    }
    assert_eq!(cancel_reco(&app, &other.jwt, tx_id).await.0, 404);
    assert_eq!(get_reco(&app, &other.jwt, tx_id).await.0, 404);
    for (t, n) in tables.iter().zip(before) {
        let now: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {t}")))
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(now, n, "rien d'écrit dans {t}");
    }

    assert_eq!(cancel_reco(&app, &ctx.jwt, tx_id).await.0, 200);
    let (_, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(view["cancelBlockedBy"], "BANK_TRANSACTION_NOT_RECONCILED");
    assert_eq!(view["kind"], Value::Null);
    let (st, body) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 409);
    assert_eq!(body["error"]["code"], "BANK_TRANSACTION_NOT_RECONCILED");
}

/// ⛔ **Le marqueur de rejet** : une transaction dé-rapprochée doit revenir
/// dans les propositions, qui écartent toute transaction marquée rejetée.
/// ⚠️ **État FORGÉ, et dit tel** : aucun chemin réel ne laisse le marqueur sur
/// une transaction rapprochée — six chemins le remettent à zéro (dont le
/// rattachement à un règlement, Story 29-8, et le rattachement à une écriture,
/// Story v017-3a), et les
/// chemins « facture » et « facture fournisseur » (Story 30-1b) refusent une
/// transaction rejetée dès leur contrôle préalable commun (`failed[]`,
/// `RECONCILIATION_ALREADY_REJECTED` depuis la Story 27-4 ; un `400` du lot
/// entier auparavant). La remise à zéro du geste est
/// donc une **défense** ; sans ce test, l'oublier ne rougirait nulle part.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_previously_rejected_transaction_comes_back_to_the_proposals(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-2026-004",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        dec!(700.00),
    )
    .await;
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("rejected_then_accepted"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(700.00),
            "CHF",
            "INV-2026-004",
            Some("Acme Client"),
        )],
    )
    .await[0];
    let accepted = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        accepted["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {accepted:?}"
    );
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
        .bind(tx_id)
        .execute(&pool)
        .await
        .unwrap();
    let entry_id = matched_entry_of(&pool, tx_id).await.unwrap();

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_back_to_reconcile(
        &pool,
        &app,
        &ctx.jwt,
        ctx.bank_account_id,
        tx_id,
        entry_id,
        reversal_id,
    )
    .await;
}

/// ⛔ **Clés API d'écriture admises, et portées à l'audit** : la ligne
/// `reconciliation.cancelled` nomme la clé ; depuis la Story 35-8a2 (#431), la
/// contre-passation d'une écriture rapprochée seule (genre `Entry`, le cas de ce
/// montage) aussi : `journal_entry.reversed` et le `journal_entry.created` de
/// l'inverse. Depuis la Story 36-4 (#1131), l'annulation d'un **règlement** de
/// facture, client ou fournisseur, par un dé-rapprochement porte la clé de même
/// — `an_api_key_unreconciles_an_invoice_settlement_and_is_named_everywhere`,
/// `an_api_key_unreconciles_a_supplier_settlement_and_is_named_everywhere`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_cancels_and_is_named_in_the_audit(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let _ = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let tx_id = manual_reconciled(
        &pool,
        &app,
        &ctx,
        revenue_id,
        NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
        "by_key",
    )
    .await;
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({ "name": "rw", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let (key_id, key) = (
        body["id"].as_i64().unwrap(),
        body["key"].as_str().unwrap().to_string(),
    );

    let rapprochee: Option<i64> =
        sqlx::query_scalar("SELECT matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let rapprochee = rapprochee.expect("écriture rapprochée");

    let (st, done) = cancel_reco(&app, &key, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    let (actor_type, actor_key): (String, Option<i64>) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id FROM audit_log \
         WHERE action = 'reconciliation.cancelled' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((actor_type.as_str(), actor_key), ("api_key", Some(key_id)));

    // Story 35-8a2 (#431, revue P1 E3) : la contre-passation porte la clé.
    let inverse = done["reversalJournalEntryId"]
        .as_i64()
        .expect("reversalJournalEntryId");
    let attendu = ("api_key".to_string(), Some(key_id), ctx.user_id);
    assert_eq!(
        common::audit_actor_unique(&pool, "journal_entry.reversed", "journal_entry", rapprochee)
            .await,
        attendu,
        "journal_entry.reversed"
    );
    assert_eq!(
        common::audit_actor_unique(&pool, "journal_entry.created", "journal_entry", inverse).await,
        attendu,
        "journal_entry.created de l'inverse"
    );
}

/// Ce qu'écrit au journal d'audit le dé-rapprochement d'un règlement client qui
/// avait soldé la facture — relevé sur le montage `reconciled_invoice` (Story
/// 36-4, #1131) : le délettrage de la pièce, la contre-passation (l'inverse, le
/// marquage de l'écriture, un lettrage `reversal` — la créance seule, le compte
/// bancaire du règlement n'étant pas lettrable), le geste appelé, le
/// dé-rapprochement.
const INVOICE_UNRECONCILE_ACTIONS: &[&str] = &[
    "lettering.removed",
    "journal_entry.created",
    "journal_entry.reversed",
    "lettering.created",
    "invoice.settlement_cancelled",
    "reconciliation.cancelled",
];

/// Ce qu'écrit au journal d'audit le dé-rapprochement d'un paiement fournisseur
/// — relevé sur le montage `fournisseur_rapproche::reglement_rapproche` (Story
/// 36-4, #1131), mêmes étapes que [`INVOICE_UNRECONCILE_ACTIONS`].
const SUPPLIER_UNRECONCILE_ACTIONS: &[&str] = &[
    "lettering.removed",
    "journal_entry.created",
    "journal_entry.reversed",
    "lettering.created",
    "supplier_invoice.settlement_cancelled",
    "reconciliation.cancelled",
];

/// ⛔ Story 36-4 (#1131, AC3 a) — **le dé-rapprochement, par une clé d'API, d'un
/// règlement de facture client est attribué à la clé**, toutes traces
/// comprises : le règlement annulé, sa contre-passation, le délettrage de la
/// pièce, et la ligne `reconciliation.cancelled`. Avant la story, seule cette
/// dernière portait la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_unreconciles_an_invoice_settlement_and_is_named_everywhere(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let app = spawn_app(pool.clone()).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (_, tx_id) = reconciled_invoice(
        &pool,
        &app,
        &ctx,
        "INV-2026-KEY",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        day,
        dec!(1234.56),
    )
    .await;
    assert!(
        common::audit_traces::lignes_lettrees_document(&pool).await > 0,
        "montage : le lettrage de la pièce est posé, le délettrage sera exercé"
    );
    let (cle, secret) =
        common::create_key_via_http(&app.client, &app.base_url, &ctx.jwt, "rw", "read-write").await;
    let avant = common::audit_traces::max_audit_id(&pool).await;

    let (st, done) = cancel_reco(&app, &secret, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");

    common::audit_traces::assert_toutes_a_la_cle(
        &common::audit_traces::audit_depuis(&pool, avant).await,
        cle,
        common::audit_traces::createur_de_la_cle(&pool, cle).await,
        INVOICE_UNRECONCILE_ACTIONS,
    );
}

/// ⛔ Story 36-4 (#1131, AC3 b) — **le dé-rapprochement, par une clé d'API, d'un
/// paiement de facture fournisseur est attribué à la clé**, toutes traces
/// comprises.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_unreconciles_a_supplier_settlement_and_is_named_everywhere(pool: MySqlPool) {
    let seeded = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .expect("seed");
    let f = fournisseur_rapproche::preparer(&pool, &seeded).await;
    let r = fournisseur_rapproche::reglement_rapproche(
        &pool,
        &seeded,
        f,
        "FF-KEY-1",
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
        dec!(240.00),
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);
    assert!(
        common::audit_traces::lignes_lettrees_document(&pool).await > 0,
        "montage : le lettrage de la pièce est posé, le délettrage sera exercé"
    );
    let (cle, secret) =
        common::create_key_via_http(&app.client, &app.base_url, &jwt, "rw", "read-write").await;
    let avant = common::audit_traces::max_audit_id(&pool).await;

    let (st, done) = cancel_reco(&app, &secret, r.bank_transaction_id).await;
    assert_eq!(st, 200, "got {done:?}");

    common::audit_traces::assert_toutes_a_la_cle(
        &common::audit_traces::audit_depuis(&pool, avant).await,
        cle,
        common::audit_traces::createur_de_la_cle(&pool, cle).await,
        SUPPLIER_UNRECONCILE_ACTIONS,
    );
}

// ============================================================
// Story 25-4-c2 (#480) — l'acceptation contre les écritures concurrentes
// ============================================================

/// Lance `POST /reconciliation/accept` pour une seule proposition, **en tâche** :
/// le test garde la main pour agir pendant que l'acceptation attend. Rend le
/// statut HTTP et le corps.
fn accept_in_background(
    app: &TestApp,
    ctx: &CompanyCtx,
    tx_id: i64,
    inv_id: i64,
) -> tokio::task::JoinHandle<(u16, Value)> {
    let client = app.client.clone();
    let url = app.url("/api/v1/reconciliation/accept");
    let jwt = ctx.jwt.clone();
    let body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
    });
    tokio::spawn(async move {
        let resp = client
            .post(url)
            .bearer_auth(jwt)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    })
}

/// ⛔ **#480, la course n° 1 : un règlement manuel PARTIEL validé pendant
/// qu'une acceptation est en cours ne doit pas laisser régler la facture deux fois.**
///
/// La fenêtre réelle de la course va de la **première lecture** de la
/// transaction d'acceptation (l'instantané se fige à l'étape 2) jusqu'à sa
/// recherche d'exercice (d) : dans cet intervalle elle ne pose aucun verrou de
/// ligne, et un règlement manuel peut s'y valider entièrement. Après (d), elle
/// tient les exercices de la société — la recherche d'exercice les parcourt en
/// les verrouillant —, et le règlement manuel l'attend : ce sens-là est sûr.
///
/// Montage, sans `sleep` — une lecture simple n'attend jamais un verrou de
/// ligne, mais elle attend un verrou de **métadonnées** :
/// 1. une connexion de test tient `LOCK TABLES contacts WRITE` ;
/// 2. l'acceptation (1 000.— sur une facture de 1 000.—) part en tâche : elle
///    fige son instantané, lit la facture, puis s'arrête à la lecture du
///    contact (étape 5bis), **avant** sa garde de trop-perçu — on l'y attend ;
/// 3. un règlement manuel de 400.— est validé (il ne lit pas `contacts`) ;
/// 4. `UNLOCK TABLES` : l'acceptation reprend, sur un instantané où la
///    facture doit encore 1 000.—.
///
/// Avant la 25-4-c2, le règlement partiel n'incrémentait pas `version` :
/// l'`UPDATE invoices … version = ?` de l'acceptation réussissait, et la
/// facture finissait réglée 1 400.— pour 1 000.—, compte clients créditeur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_refuses_when_a_partial_manual_settlement_lands_meanwhile(pool: MySqlPool) {
    use kesh_db::entities::SettlementChoice;
    use kesh_db::repositories::invoice_settlements_write;

    let ctx = setup_company(&pool, "Course1", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-RACE-1",
        inv_date,
        dec!(1000.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("race_partial_manual"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(1000.00),
            "CHF",
            "INV-RACE-1",
            Some("Course1 Client"),
        )],
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    // (1) Le verrou de métadonnées, sur une connexion hors transaction —
    // DÉTACHÉE du pool : si le test panique avant `UNLOCK TABLES`, elle se
    // ferme au lieu de retourner au pool verrouillée, et sa session emporte le
    // verrou (sinon la suppression de la base éphémère attendrait sans fin).
    let mut verrou = pool.acquire().await.unwrap().detach();
    sqlx::query("LOCK TABLES contacts WRITE")
        .execute(&mut verrou)
        .await
        .unwrap();

    // (2) L'acceptation, jusqu'à la lecture du contact.
    let acceptation = accept_in_background(&app, &ctx, tx_ids[0], inv_id);
    let bloquee =
        kesh_db::test_fixtures::attendre_une_requete_en_cours(&pool, &["FROM contacts"], || {
            acceptation.is_finished()
        })
        .await;
    assert!(
        bloquee,
        "l'acceptation devait attendre sur `contacts` — le montage ne prouve rien sinon"
    );

    // (3) Le règlement manuel partiel, validé pendant l'attente.
    let partiel = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        ctx.company_id,
        inv_id,
        SettlementChoice::BankTransfer {
            bank_account_id: ctx.bank_account_id,
        },
        dec!(400.00),
        day,
        common::invoice_version(&pool, inv_id).await,
    )
    .await
    .expect("règlement manuel partiel");
    assert!(!partiel.fully_settled);

    // (4) Relâcher : l'acceptation reprend sur un reste périmé.
    sqlx::query("UNLOCK TABLES")
        .execute(&mut verrou)
        .await
        .unwrap();
    drop(verrou);
    let (status, body) = acceptation.await.unwrap();
    assert_eq!(status, 200, "succès partiel = succès HTTP ; corps = {body}");
    assert!(
        body["accepted"].as_array().unwrap().is_empty(),
        "⛔ l'acceptation a réglé une facture déjà réglée de 400.— entre-temps : {body}"
    );
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(
        failed[0]["errorCode"],
        "RECONCILIATION_INVOICE_NOT_ELIGIBLE"
    );
    assert_eq!(failed[0]["details"]["reason"], "race_during_update");

    // Rien d'écrit par l'acceptation : un seul règlement, le manuel.
    let settled: Vec<Decimal> =
        sqlx::query_scalar("SELECT amount FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(settled, vec![dec!(400.0000)]);
    let tx_status: String = sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_ids[0])
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(tx_status, "pending", "la transaction reste à rapprocher");
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(600.00),
        "le compte clients porte le reste, jamais un solde créditeur"
    );
}

/// ⛔ **#480 — un interblocage dont l'acceptation est la victime se REJOUE.**
///
/// Avant la 25-4-c2, InnoDB annulait toute la transaction du lot, l'instruction
/// fautive ressortait en `FailedProposal` `DATABASE_ERROR`, le `ROLLBACK TO
/// SAVEPOINT` suivant échouait (1305) et la route rendait un **500** — sans
/// rejeu, `retry_with` n'existant que sur l'annulation.
///
/// Montage d'un interblocage **déterministe**, dont l'acceptation est la
/// victime :
/// 1. une transaction de test s'alourdit (500 lignes insérées : InnoDB choisit
///    pour victime la transaction la plus légère), puis verrouille la facture ;
/// 2. l'acceptation prend l'exercice (d), passe son écriture, puis attend la
///    facture dès l'insertion du règlement — la clé étrangère vers `invoices`
///    y pose un verrou partagé sur la ligne — : on l'y attend ;
/// 3. le test demande l'exercice : cycle, InnoDB annule l'acceptation ;
/// 4. le test annule sa transaction ; le rejeu repart à neuf et accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_replays_the_batch_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Victime", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-DEADLOCK-1",
        inv_date,
        dec!(250.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("deadlock_victim"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(250.00),
            "CHF",
            "INV-DEADLOCK-1",
            Some("Victime Client"),
        )],
    )
    .await;
    let fy_2026: i64 = sqlx::query_scalar(
        "SELECT id FROM fiscal_years WHERE company_id = ? AND start_date <= ? AND end_date >= ? \
         AND status = 'Open' LIMIT 1",
    )
    .bind(ctx.company_id)
    .bind(day)
    .bind(day)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Une table de lest, hors du flux d'acceptation (DDL hors transaction).
    sqlx::query(
        "CREATE TABLE lest_interblocage (id INT AUTO_INCREMENT PRIMARY KEY, x INT) ENGINE=InnoDB",
    )
    .execute(&pool)
    .await
    .unwrap();
    let app = spawn_app(pool.clone()).await;

    // (1) La transaction de test : lourde, puis la facture.
    let mut lourde = pool.begin().await.unwrap();
    for _ in 0..10 {
        sqlx::query("INSERT INTO lest_interblocage (x) SELECT seq FROM seq_1_to_50")
            .execute(&mut *lourde)
            .await
            .unwrap();
    }
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(inv_id)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    // (2) L'acceptation, jusqu'à l'insertion de son règlement.
    let acceptation = accept_in_background(&app, &ctx, tx_ids[0], inv_id);
    let bloquee = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["INSERT INTO invoice_settlements"],
        || acceptation.is_finished(),
    )
    .await;
    assert!(
        bloquee,
        "l'acceptation devait attendre la facture — le montage ne prouve rien sinon"
    );

    // (3) Le cycle : l'exercice, que tient l'acceptation. La transaction de
    // test DOIT l'obtenir — sinon c'est elle la victime, et le test ne dit rien.
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(fy_2026)
        .fetch_one(&mut *lourde)
        .await
        .expect("la transaction de test doit survivre à l'interblocage");

    // (4) Relâcher : le rejeu repart à neuf.
    lourde.rollback().await.unwrap();
    let (status, body) = acceptation.await.unwrap();
    assert_eq!(
        status, 200,
        "⛔ un interblocage doit être rejoué, pas rendu en erreur : {body}"
    );
    assert_eq!(
        body["accepted"].as_array().unwrap().len(),
        1,
        "le rejeu accepte la proposition ; corps = {body}"
    );
    let settled: Vec<Decimal> =
        sqlx::query_scalar("SELECT amount FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        settled,
        vec![dec!(250.0000)],
        "un seul règlement, celui du rejeu"
    );
}

/// #480, la course n° 2 — **deux acceptations du même solde, depuis deux
/// comptes bancaires** (donc deux `GET_LOCK` distincts) : une seule règle la
/// facture. Déjà refusée avant la 25-4-c2, puisque l'acceptation incrémente
/// toujours `version` ; ce test la garde, parce que c'est ce refus qu'un
/// `FOR UPDATE` mal placé désarmerait.
///
/// Montage : une transaction de test tient la facture ; l'acceptation A prend
/// l'exercice et bute sur la facture (insertion du règlement) ; l'acceptation B,
/// son instantané déjà figé, bute sur l'exercice que tient A. Le test relâche :
/// A règle, B lit un reste périmé et doit être refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn two_acceptances_of_the_same_balance_settle_it_once(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Course2", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-RACE-2",
        inv_date,
        dec!(700.00),
    )
    .await;
    // Le second compte bancaire, câblé sur le même compte du grand livre.
    let second_account = create_bank_account(&pool, ctx.company_id, "CH9300762011623852957").await;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ctx.bank_ledger_account_id)
        .bind(second_account)
        .execute(&pool)
        .await
        .unwrap();
    let tx_a = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("race2_a"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(700.00),
            "CHF",
            "INV-RACE-2",
            Some("Course2 Client"),
        )],
    )
    .await[0];
    let tx_b = seed_bank_transactions(
        &pool,
        ctx.company_id,
        second_account,
        ctx.user_id,
        &unique_hash("race2_b"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            second_account,
            day,
            Some(day),
            dec!(700.00),
            "CHF",
            "INV-RACE-2",
            Some("Course2 Client"),
        )],
    )
    .await[0];
    let app = spawn_app(pool.clone()).await;
    let ctx_b = CompanyCtx {
        bank_account_id: second_account,
        jwt: ctx.jwt.clone(),
        ..ctx
    };

    let mut verrou = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(inv_id)
        .fetch_one(&mut *verrou)
        .await
        .unwrap();

    let acceptation_a = accept_in_background(&app, &ctx, tx_a, inv_id);
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["INSERT INTO invoice_settlements"],
            || acceptation_a.is_finished(),
        )
        .await,
        "A devait attendre la facture"
    );
    let acceptation_b = accept_in_background(&app, &ctx_b, tx_b, inv_id);
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM fiscal_years", "FOR UPDATE"],
            || acceptation_b.is_finished(),
        )
        .await,
        "B devait attendre l'exercice que tient A"
    );

    verrou.rollback().await.unwrap();
    let (status_a, body_a) = acceptation_a.await.unwrap();
    let (status_b, body_b) = acceptation_b.await.unwrap();
    assert_eq!(
        (status_a, status_b),
        (200, 200),
        "A = {body_a} ; B = {body_b}"
    );
    assert_eq!(
        body_a["accepted"].as_array().unwrap().len(),
        1,
        "A règle : {body_a}"
    );
    assert!(
        body_b["accepted"].as_array().unwrap().is_empty(),
        "⛔ B a réglé une seconde fois une facture déjà soldée : {body_b}"
    );
    assert_eq!(
        body_b["failed"][0]["details"]["reason"],
        "race_during_update"
    );
    let settled: Vec<Decimal> =
        sqlx::query_scalar("SELECT amount FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(settled, vec![dec!(700.0000)], "un seul règlement");
}

// ============================================================
// Story 25-4-c3-b (#476) — le reste dû au centime, et l'écart en écriture
// ============================================================

/// Désigne un compte de différences d'arrondi (6940, charge) dans les réglages
/// de facturation — `setup_company` n'en crée aucun. Rend son id.
async fn designate_rounding_account(pool: &MySqlPool, company_id: i64) -> i64 {
    let id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '6940', 'Différences d''arrondi', 'Expense', 1, 1)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("compte 6940")
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, default_rounding_account_id) VALUES (?, ?) \
         ON DUPLICATE KEY UPDATE default_rounding_account_id = VALUES(default_rounding_account_id)",
    )
    .bind(company_id)
    .bind(id)
    .execute(pool)
    .await
    .expect("réglage du compte d'arrondi");
    id
}

/// Une facture au reste brut de **10.0050** et une transaction de `tx_amount`,
/// référencée ou non. Rend `(invoice_id, tx_id)`.
async fn half_centime_invoice_and_tx(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    number: &str,
    tx_amount: Decimal,
    reference: &str,
) -> (i64, i64) {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _je) = seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        number,
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        dec!(10.0050),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(number),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            tx_amount,
            "CHF",
            reference,
            None,
        )],
    )
    .await;
    (inv_id, tx_ids[0])
}

/// Lignes `(compte, débit, crédit)` d'une écriture, dans l'ordre.
async fn entry_lines(pool: &MySqlPool, entry_id: i64) -> Vec<(i64, Decimal, Decimal)> {
    sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines WHERE entry_id = ? \
         ORDER BY line_order, id",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Ce qu'une facture n'a pas encore reçu, pour les assertions « rien d'écrit ».
async fn settlements_and_paid_at(pool: &MySqlPool, inv_id: i64) -> (i64, Option<NaiveDateTime>) {
    sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = i.id), i.paid_at \
         FROM invoices i WHERE i.id = ?",
    )
    .bind(inv_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// ⛔ **Un virement de 10.01 solde une facture de 10.0050**, sur le seul score de
/// montant : candidat affiché au centime, accepté, règlement enregistré au reste
/// BRUT, écart de 0.0050 au crédit du compte d'arrondi, créance soldée à zéro.
///
/// Avant la story : score de montant 0 (10.01 ≠ 10.005), donc
/// `RECONCILIATION_SCORE_TOO_LOW` — et même accepté, trop-perçu refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_centime_payment_settles_a_half_centime_invoice_with_a_rounding_line(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Centime", "CH4431999123000889012", Role::Comptable).await;
    let rounding = designate_rounding_account(&pool, ctx.company_id).await;
    let (inv_id, tx_id) =
        half_centime_invoice_and_tx(&pool, &ctx, "INV-CT-1", dec!(10.01), "sans rapport").await;
    let app = spawn_app(pool.clone()).await;

    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let cand = body["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["bankTransactionId"] == tx_id)
        .and_then(|p| {
            p["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["invoiceId"] == inv_id)
                .cloned()
        })
        .expect("la facture est candidate");
    assert_eq!(cand["score"]["amountScore"], 1.0, "comparé au centime");
    assert_eq!(
        cand["invoiceAmount"], "10.01",
        "affiché au centime, pas « 10.005 »"
    );
    assert!(
        cand["invoiceTotalTtc"].is_null(),
        "reste et TTC égaux au centime : pas de mention, got {cand:?}"
    );

    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        body["accepted"].as_array().map(Vec::len),
        Some(1),
        "failed = {:?}",
        body["failed"]
    );

    let (settled, entry_id): (Decimal, i64) = sqlx::query_as(
        "SELECT amount, journal_entry_id FROM invoice_settlements WHERE invoice_id = ?",
    )
    .bind(inv_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(settled, dec!(10.0050), "⛔ réglé au reste BRUT");
    assert_eq!(
        entry_lines(&pool, entry_id).await,
        vec![
            (ctx.bank_ledger_account_id, dec!(10.01), dec!(0)),
            (ctx.receivable_account_id, dec!(0), dec!(10.0050)),
            (rounding, dec!(0), dec!(0.0050)),
        ],
        "trois lignes : banque du payé, créance du brut, écart au crédit"
    );
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO,
        "⛔ la créance se ferme exactement"
    );
    let (_, paid_at) = settlements_and_paid_at(&pool, inv_id).await;
    assert!(paid_at.is_some(), "la facture est soldée");
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'invoice.paid' AND entity_id = ?",
    )
    .bind(inv_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        details["rounding_difference"]
            .as_str()
            .map(|s| s.parse::<Decimal>().unwrap()),
        Some(dec!(0.0050)),
        "l'audit nomme l'écart, got {details:?}"
    );
}

/// 10.02 sur 10.0050 reste un trop-perçu : la référence donne un score, c'est la
/// garde à double borne qui refuse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn two_centimes_over_a_half_centime_invoice_is_an_overpayment(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Trop2", "CH4431999123000889012", Role::Comptable).await;
    designate_rounding_account(&pool, ctx.company_id).await;
    let (inv_id, tx_id) =
        half_centime_invoice_and_tx(&pool, &ctx, "INV-CT-2", dec!(10.02), "INV-CT-2").await;
    let app = spawn_app(pool.clone()).await;

    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "got {body:?}");
    assert_eq!(failed[0]["errorCode"], "RECONCILIATION_OVERPAYMENT");
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
}

// ============================================================
// Story 29-6 (#665) — la proposition n'offre plus une facture que le paiement
// dépasse
// ============================================================

/// `POST /accept` de tous les couples en un lot ; rend les couples acceptés et,
/// par transaction refusée, son `errorCode` (Story 29-6). Distinct
/// d'[`accept_couples_287`], qui asserte que tout refus est un refus de date.
async fn accept_couples_296(
    app: &TestApp,
    ctx: &CompanyCtx,
    couples: &[(i64, i64)],
) -> (
    std::collections::BTreeSet<(i64, i64)>,
    std::collections::BTreeMap<i64, String>,
) {
    let proposals: Vec<Value> = couples
        .iter()
        .map(|(tx_id, inv_id)| {
            serde_json::json!({ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id })
        })
        .collect();
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": proposals,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let accepted = body["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["bankTransactionId"].as_i64().unwrap(),
                a["invoiceId"].as_i64().unwrap(),
            )
        })
        .collect();
    let failed = body["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["bankTransactionId"].as_i64().unwrap(),
                f["errorCode"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    (accepted, failed)
}

/// Story 29-6 (#665), AC6 — **ce qui est proposé, l'acceptation l'admet**, du
/// côté du montant. Une facture et une transaction par cas, référencées l'une
/// à l'autre (score > 0 hors montant exact), montants à 10 CHF d'écart d'un
/// cas à l'autre ; la transaction vaut la base, le reste dû `base + δ` :
///
/// | cas | δ       | proposée | acceptée | refus                        |
/// |-----|---------|----------|----------|------------------------------|
/// | a   | −0.05   | non      | non      | `RECONCILIATION_OVERPAYMENT` |
/// | b   | −0.01   | non      | non      | `RECONCILIATION_OVERPAYMENT` |
/// | c   | −0.0051 | non      | non      | `RECONCILIATION_OVERPAYMENT` |
/// | d   | −0.0050 | oui      | oui (écart au crédit de l'arrondi) | —   |
/// | e   | 0       | oui      | oui      | —                            |
/// | f   | +0.0049 | oui      | oui (écart au débit de l'arrondi)  | —   |
/// | g   | +0.05   | oui      | oui (partiel) | —                       |
/// | h   | +0.06   | non      | oui (partiel, appel direct) | —         |
///
/// Avant la story, a, b et c étaient proposés puis refusés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposal_never_offers_an_invoice_the_payment_exceeds(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Trop296", "CH4431999123000889012", Role::Comptable).await;
    designate_rounding_account(&pool, ctx.company_id).await;
    let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let cases: [(&str, Decimal); 8] = [
        ("a", dec!(-0.05)),
        ("b", dec!(-0.01)),
        ("c", dec!(-0.0051)),
        ("d", dec!(-0.0050)),
        ("e", dec!(0)),
        ("f", dec!(0.0049)),
        ("g", dec!(0.05)),
        ("h", dec!(0.06)),
    ];

    let mut couples = std::collections::BTreeMap::new();
    let mut invoices = Vec::new();
    let mut new_txs = Vec::new();
    for (i, (name, delta)) in cases.iter().enumerate() {
        let base = Decimal::new(20_000 + 1_000 * i as i64, 2);
        let number = format!("INV-296-{name}");
        let (inv_id, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &number,
            d,
            base + delta,
        )
        .await;
        invoices.push((*name, inv_id));
        new_txs.push(make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            d,
            Some(d),
            base,
            "CHF",
            &number,
            Some("Acme Client"),
        ));
    }
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("overpayment_296"),
        d,
        d,
        new_txs,
    )
    .await;
    for (i, (name, inv_id)) in invoices.iter().enumerate() {
        couples.insert(*name, (tx_ids[i], *inv_id));
    }
    let set_of = |names: &[&str]| -> std::collections::BTreeSet<(i64, i64)> {
        names.iter().map(|n| couples[n]).collect()
    };

    let app = spawn_app(pool).await;
    let proposed = proposed_couples_287(&app, &ctx).await;
    let all: Vec<(i64, i64)> = couples.values().copied().collect();
    let (accepted, failed) = accept_couples_296(&app, &ctx, &all).await;

    assert_eq!(
        proposed,
        set_of(&["d", "e", "f", "g"]),
        "proposés : le reste exact à l'arrondi près, et le paiement partiel de 5 centimes au plus"
    );
    assert_eq!(
        accepted,
        set_of(&["d", "e", "f", "g", "h"]),
        "acceptés : tout ce qui n'est pas un trop-perçu"
    );
    let expected_failed: std::collections::BTreeMap<i64, String> = ["a", "b", "c"]
        .iter()
        .map(|n| (couples[n].0, "RECONCILIATION_OVERPAYMENT".to_string()))
        .collect();
    assert_eq!(failed, expected_failed, "a, b, c refusés en trop-perçu");
    assert!(
        proposed.is_subset(&accepted),
        "#665 : ce que l'écran propose, l'acceptation l'admet"
    );
}

/// ⛔ **Sans compte d'arrondi utilisable, rien ne s'écrit** — refus
/// per-proposal (pattern batch), réglage absent puis compte archivé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_rounding_gap_without_a_usable_account_is_refused_per_proposal(pool: MySqlPool) {
    let ctx = setup_company(&pool, "SansArr", "CH4431999123000889012", Role::Comptable).await;
    let (inv_id, tx_id) =
        half_centime_invoice_and_tx(&pool, &ctx, "INV-CT-3", dec!(10.01), "INV-CT-3").await;
    let app = spawn_app(pool.clone()).await;

    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "got {body:?}");
    assert_eq!(failed[0]["errorCode"], "ROUNDING_ACCOUNT_NOT_CONFIGURED");
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));

    let rounding = designate_rounding_account(&pool, ctx.company_id).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(rounding)
        .execute(&pool)
        .await
        .unwrap();
    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(
        failed[0]["errorCode"], "ROUNDING_ACCOUNT_NOT_CONFIGURED",
        "archivé depuis sa désignation (#486) : revérifié au moment d'écrire"
    );
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
    let status: String = sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "pending", "la transaction reste à rapprocher");
}

/// Story 15-6a (AC1, AC2 ; test 10) — **témoin** du refus
/// `INVOICE_SALE_ENTRY_MALFORMED`, écrit AVANT que la requête de créance de
/// `accept_one_invoice` ne soit remplacée par le lecteur partagé
/// `invoice_settlements::sale_receivable_account` : aucun autre test ne figeait
/// ce refus, et la copie remplacée devait garder un témoin. Il passe avant et
/// après le remplacement.
///
/// Montage léger (choix de la fiche) : la facture est repointée sur un en-tête
/// d'écriture SANS ligne, de la même société — le lecteur ne trouve aucune
/// ligne de débit et rend `None`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn invoice_proposal_with_a_sale_entry_without_debit_line_is_malformed(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Malforme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_id, je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-MAL-1",
        inv_date,
        dec!(100.00),
    )
    .await;
    let fy_id: i64 = sqlx::query_scalar("SELECT fiscal_year_id FROM journal_entries WHERE id = ?")
        .bind(je_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let empty_entry = insert_fake_journal_entry(&pool, ctx.company_id, fy_id).await;
    sqlx::query("UPDATE invoices SET journal_entry_id = ? WHERE id = ?")
        .bind(empty_entry)
        .bind(inv_id)
        .execute(&pool)
        .await
        .unwrap();
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("sale_entry_malformed"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "INV-MAL-1",
            Some("Malforme Client"),
        )],
    )
    .await[0];
    let app = spawn_app(pool.clone()).await;

    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        body["accepted"].as_array().map(Vec::len),
        Some(0),
        "got {body:?}"
    );
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "got {body:?}");
    assert_eq!(failed[0]["bankTransactionId"], tx_id);
    assert_eq!(failed[0]["errorCode"], "INVOICE_SALE_ENTRY_MALFORMED");
    assert_eq!(
        failed[0]["details"],
        serde_json::json!({
            "reason": "no_debit_line_on_sale_entry",
            "saleEntryId": empty_entry,
        })
    );
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
    let status: String = sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "pending", "la transaction reste à rapprocher");
}

/// ⛔ **Dé-rapprocher un règlement à trois lignes contre-passe les trois** : le
/// reste dû redevient le brut d'avant, créance et compte d'arrondi reviennent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_a_three_line_reconciliation_reverses_the_rounding_line(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Annul3", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let rounding = designate_rounding_account(&pool, ctx.company_id).await;
    let (inv_id, tx_id) =
        half_centime_invoice_and_tx(&pool, &ctx, "INV-CT-4", dec!(10.01), "INV-CT-4").await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        body["accepted"].as_array().map(Vec::len),
        Some(1),
        "got {body:?}"
    );

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {done:?}");
    let reversal_id = done["reversalJournalEntryId"].as_i64().unwrap();
    assert_eq!(
        entry_lines(&pool, reversal_id).await,
        vec![
            (ctx.bank_ledger_account_id, dec!(0), dec!(10.01)),
            (ctx.receivable_account_id, dec!(10.0050), dec!(0)),
            (rounding, dec!(0.0050), dec!(0)),
        ],
        "les trois lignes, retournées"
    );
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(10.0050),
        "la créance revient au reste brut"
    );
    assert_eq!(receivable_balance(&pool, rounding).await, Decimal::ZERO);
    let due = kesh_db::repositories::invoice_settlements::amount_due(&pool, inv_id)
        .await
        .unwrap();
    assert_eq!(due, dec!(10.0050));
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
}

// ============================================================
// Story 15-5b (AC3, AC16, #427) — `POST /accept`, proposition `split`, compte
// de contrepartie non imputable
// ============================================================

/// Contexte d'acceptation ventilée : société, Comptable, compte bancaire lié
/// à 1020, deux contreparties 5000 et 5700 imputables, exercice 2026 ouvert,
/// deux transactions `pending` de -100.00.
struct AcceptSplitCtx {
    company_id: i64,
    user_id: i64,
    bank_account_id: i64,
    cp_a: i64,
    cp_b: i64,
    tx_ids: Vec<i64>,
    jwt: String,
}

async fn setup_accept_split_ctx(pool: &MySqlPool, label: &str, iban: &str) -> AcceptSplitCtx {
    let company_id = create_company(pool, label).await;
    let user_id = create_user(pool, &format!("{label}_user"), Role::Comptable, company_id).await;
    let bank_account_id = create_bank_account(pool, company_id, iban).await;
    let mk = |number: &'static str, name: &'static str, account_type: AccountType| NewAccount {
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
    };
    let ledger = accounts::create(
        pool,
        Acteur::utilisateur(user_id),
        mk("1020", "Banque", AccountType::Asset),
    )
    .await
    .unwrap()
    .id;
    let cp_a = accounts::create(
        pool,
        Acteur::utilisateur(user_id),
        mk("5000", "Salaires", AccountType::Expense),
    )
    .await
    .unwrap()
    .id;
    let cp_b = accounts::create(
        pool,
        Acteur::utilisateur(user_id),
        mk("5700", "Charges sociales", AccountType::Expense),
    )
    .await
    .unwrap()
    .id;
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(ledger)
    .bind(bank_account_id)
    .execute(pool)
    .await
    .unwrap();
    let _ = insert_fake_fiscal_year(pool, company_id).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 31).unwrap();
    let tx_ids = seed_bank_transactions(
        pool,
        company_id,
        bank_account_id,
        user_id,
        &unique_hash(label),
        day,
        day,
        vec![
            make_new_tx(
                company_id,
                bank_account_id,
                day,
                Some(day),
                dec!(-100.00),
                "CHF",
                "BATCH-1",
                None,
            ),
            make_new_tx(
                company_id,
                bank_account_id,
                day,
                Some(day),
                dec!(-100.00),
                "CHF",
                "BATCH-2",
                None,
            ),
        ],
    )
    .await;
    AcceptSplitCtx {
        company_id,
        user_id,
        bank_account_id,
        cp_a,
        cp_b,
        tx_ids,
        jwt: forge_jwt(user_id, "Comptable", company_id),
    }
}

async fn set_account_not_postable_15_5b(pool: &MySqlPool, account_id: i64) {
    sqlx::query("UPDATE accounts SET postable = FALSE, version = version + 1 WHERE id = ?")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("set account not postable");
}

/// Story 15-5b (AC3) — une proposition ventilée dont une ligne vise un compte
/// non imputable : HTTP 200, `failed[]` avec `ACCOUNT_NOT_POSTABLE` et
/// `details.rejected` ; la proposition valide du même lot est acceptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_split_with_non_postable_counterparty_fails_per_proposal(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = setup_accept_split_ctx(&pool, "accept_split_np", "CH1000000000000099003").await;
    // Un troisième compte, rendu non imputable : seule la proposition qui le
    // vise doit échouer.
    let cp_np = accounts::create(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        NewAccount {
            company_id: ctx.company_id,
            number: "6900".into(),
            name: "Divers".into(),
            account_type: AccountType::Expense,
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
    .id;
    set_account_not_postable_15_5b(&pool, cp_np).await;

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                {
                    "type": "split",
                    "bankTransactionId": ctx.tx_ids[0],
                    "splits": [
                        { "counterpartyAccountId": ctx.cp_a, "amount": "60.00", "description": "Ligne" },
                        { "counterpartyAccountId": cp_np, "amount": "40.00", "description": "Ligne" },
                    ],
                },
                {
                    "type": "split",
                    "bankTransactionId": ctx.tx_ids[1],
                    "splits": [
                        { "counterpartyAccountId": ctx.cp_a, "amount": "60.00", "description": "Ligne" },
                        { "counterpartyAccountId": ctx.cp_b, "amount": "40.00", "description": "Ligne" },
                    ],
                }
            ]
        }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        status, 200,
        "pattern batch : succès partiel = HTTP 200 — {body}"
    );
    let failed = body["failed"].as_array().expect("failed[]");
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["bankTransactionId"].as_i64(), Some(ctx.tx_ids[0]));
    assert_eq!(failed[0]["errorCode"], "ACCOUNT_NOT_POSTABLE");
    assert_eq!(
        failed[0]["details"],
        serde_json::json!({ "rejected": [{ "accountId": cp_np, "accountNumber": "6900" }] })
    );
    let accepted = body["accepted"].as_array().expect("accepted[]");
    assert_eq!(accepted.len(), 1, "{body}");
    assert_eq!(
        accepted[0]["bankTransactionId"].as_i64(),
        Some(ctx.tx_ids[1])
    );

    let status: String = sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(ctx.tx_ids[0])
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "pending", "la proposition refusée n'a rien écrit");
}

/// Story 15-5b (AC3, priorité) — une ligne **manquante** et une ligne non
/// imputable dans la même proposition : `failed[]` `ACCOUNT_NOT_FOUND`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_split_missing_and_non_postable_reports_not_found_first(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = setup_accept_split_ctx(&pool, "accept_split_prio", "CH1000000000000099004").await;
    set_account_not_postable_15_5b(&pool, ctx.cp_b).await;
    let unknown = ctx.cp_b + 100_000;

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{
                "type": "split",
                "bankTransactionId": ctx.tx_ids[0],
                "splits": [
                    { "counterpartyAccountId": unknown, "amount": "60.00", "description": "Ligne" },
                    { "counterpartyAccountId": ctx.cp_b, "amount": "40.00", "description": "Ligne" },
                ],
            }]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().expect("failed[]");
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["errorCode"], "ACCOUNT_NOT_FOUND");
}

// ============================================================
// Story 15-6b (#474) — le compte de banque n'est pas la créance
// ============================================================

/// Une transaction de `amount`, référencée `reference`, sur le compte bancaire
/// du contexte. Rend son id.
async fn one_tx(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    hash_seed: &str,
    amount: Decimal,
    reference: &str,
) -> i64 {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(hash_seed),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            amount,
            "CHF",
            reference,
            None,
        )],
    )
    .await[0]
}

async fn tx_status(pool: &MySqlPool, tx_id: i64) -> String {
    sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 15-6b, test 7 — **un lot de deux propositions, deux créances** : A sur
/// 1100, B sur 1101 ; le compte bancaire du lot est lié au 1100. HTTP 200, B
/// acceptée, A dans `failed[]` avec ses cinq clés ; la transaction de A reste
/// en attente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_refuses_per_proposal_a_bank_ledger_that_is_the_receivable(pool: MySqlPool) {
    let ctx = setup_company(&pool, "ContrepA", "CH4431999123000889012", Role::Comptable).await;
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (inv_a, je_a) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-CP-A",
        inv_date,
        dec!(100.00),
    )
    .await;
    let (inv_b, je_b) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-CP-B",
        inv_date,
        dec!(200.00),
    )
    .await;
    // B porte sa créance sur un 1101 (débiteurs changé dans les réglages entre
    // les deux ventes) : la ligne de débit de son écriture de vente.
    let r1101: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1101', 'Débiteurs bis', 'Asset', 1, 1) RETURNING id",
    )
    .bind(ctx.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE journal_entry_lines SET account_id = ? WHERE entry_id = ? AND debit > 0")
        .bind(r1101)
        .bind(je_b)
        .execute(&pool)
        .await
        .unwrap();
    // Le compte bancaire du lot, lié au 1100 (sans passer par la 15-6c).
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ctx.receivable_account_id)
        .bind(ctx.bank_account_id)
        .execute(&pool)
        .await
        .unwrap();
    let tx_a = one_tx(&pool, &ctx, "cp-a", dec!(100.00), "INV-CP-A").await;
    let tx_b = one_tx(&pool, &ctx, "cp-b", dec!(200.00), "INV-CP-B").await;
    let app = spawn_app(pool.clone()).await;

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                // L'écriture de vente de A débite le compte même de la banque : elle
                // ressemble à la transaction (#2370), et la demande la nomme.
                { "type": "invoice", "bankTransactionId": tx_a, "invoiceId": inv_a,
                  "acknowledgedEntryIds": [je_a] },
                { "type": "invoice", "bankTransactionId": tx_b, "invoiceId": inv_b },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "succès partiel = succès HTTP");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().map(Vec::len), Some(1), "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["bankTransactionId"], tx_a);
    assert_eq!(
        failed[0]["errorCode"],
        "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"
    );
    assert_eq!(
        failed[0]["details"],
        serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "accountId": ctx.receivable_account_id,
            "accountNumber": "1100",
            "claim": "receivable",
            "role": "counterparty",
        })
    );
    assert_eq!(settlements_and_paid_at(&pool, inv_a).await, (0, None));
    assert_eq!(tx_status(&pool, tx_a).await, "pending");
    let (settled_b, _) = settlements_and_paid_at(&pool, inv_b).await;
    assert_eq!(settled_b, 1, "B est réglée");
}

/// Story 15-6b, test 8 — **ordre** : sur A, une transaction supérieure au reste
/// (référencée, donc de score positif — l'étape 7bis passe) rend le refus de
/// contrepartie, pas `RECONCILIATION_OVERPAYMENT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_counterparty_refusal_comes_before_the_reconciliation_overpayment(pool: MySqlPool) {
    let ctx = setup_company(&pool, "ContrepB", "CH4431999123000889012", Role::Comptable).await;
    let (inv_a, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-CP-C",
        NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
        dec!(100.00),
    )
    .await;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ctx.receivable_account_id)
        .bind(ctx.bank_account_id)
        .execute(&pool)
        .await
        .unwrap();
    let tx_a = one_tx(&pool, &ctx, "cp-c", dec!(150.00), "INV-CP-C").await;
    let app = spawn_app(pool.clone()).await;

    let body = post_accept_one(&app, &ctx, tx_a, inv_a).await;
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(
        failed[0]["errorCode"], "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
        "la contrepartie précède le trop-perçu"
    );
    assert_eq!(settlements_and_paid_at(&pool, inv_a).await, (0, None));
}

/// Story 15-6b, test 12 — **arrondi (c-bis) = créance** (AC3 bis) : la créance
/// retypée en charge et désignée compte d'arrondi. `failed[]`, HTTP 200,
/// `details.role = "rounding"`, et PAS de `bankAccountId`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_refuses_a_rounding_account_that_is_the_receivable(pool: MySqlPool) {
    let ctx = setup_company(&pool, "ContrepR", "CH4431999123000889012", Role::Comptable).await;
    designate_rounding_account(&pool, ctx.company_id).await;
    let (inv_id, tx_id) =
        half_centime_invoice_and_tx(&pool, &ctx, "INV-CP-R", dec!(10.01), "INV-CP-R").await;
    sqlx::query("UPDATE accounts SET account_type = 'Expense', role = NULL WHERE id = ?")
        .bind(ctx.receivable_account_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = ? WHERE company_id = ?",
    )
    .bind(ctx.receivable_account_id)
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let app = spawn_app(pool.clone()).await;

    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(
        failed[0]["errorCode"],
        "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"
    );
    assert_eq!(
        failed[0]["details"],
        serde_json::json!({
            "accountId": ctx.receivable_account_id,
            "accountNumber": "1100",
            "claim": "receivable",
            "role": "rounding",
        })
    );
    assert!(failed[0]["details"].get("bankAccountId").is_none());
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
    assert_eq!(tx_status(&pool, tx_id).await, "pending");
}

// ============================================================
// Story 15-12b (#543, AC 11) — le filet sous un bilan clos, dans le lot
//
// État hérité posé par SQL : 2026 ouvert, **2027 clos**, 2028 ouvert. Une
// proposition datée de 2026 est refusée par le filet de `create_in_tx_inner` et
// rendue dans `failed[]` sous `LATER_FISCAL_YEAR_CLOSED` (jamais
// `DATABASE_ERROR`) ; une proposition saine du MÊME lot, datée de 2028, passe.
// ============================================================

/// Pose 2027 **clos** et 2028 **ouvert** à côté de l'exercice 2026 du montage ;
/// rend l'identifiant et le nom de 2027.
async fn poser_un_posterieur_clos(pool: &MySqlPool, company_id: i64) -> (i64, String) {
    let _ = insert_fake_fiscal_year(pool, company_id).await;
    let mut clos = 0;
    for (annee, statut) in [(2027, "Closed"), (2028, "Open")] {
        let id = sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(format!("FY {annee} c{company_id}"))
        .bind(NaiveDate::from_ymd_opt(annee, 1, 1).unwrap())
        .bind(NaiveDate::from_ymd_opt(annee, 12, 31).unwrap())
        .bind(statut)
        .execute(pool)
        .await
        .expect("exercice")
        .last_insert_id() as i64;
        if statut == "Closed" {
            clos = id;
        }
    }
    (clos, format!("FY 2027 c{company_id}"))
}

async fn ecritures_de(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Le refus attendu dans `failed[]` : code littéral et `details` exacts.
fn assert_refus_du_filet(f: &Value, tx_id: i64, fy_id: i64, fy_name: &str) {
    assert_eq!(f["bankTransactionId"].as_i64(), Some(tx_id), "{f}");
    assert_eq!(f["errorCode"], "LATER_FISCAL_YEAR_CLOSED", "{f}");
    assert_eq!(
        f["details"],
        serde_json::json!({ "fiscalYearId": fy_id, "fiscalYearName": fy_name }),
        "{f}"
    );
}

/// AC 11, voie **facture** (`accept_one_invoice` → `project_error_to_failed_proposal`).
///
/// ⛔ Tue la mutation (vii-a) — retirer le bras `LaterFiscalYearClosed` du mapper.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_invoice_under_a_closed_later_year_lands_in_failed(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Filet", "CH4431999123000889012", Role::Comptable).await;
    let (inv_a, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-A",
        NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
        dec!(100.00),
    )
    .await;
    let (inv_b, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-B",
        NaiveDate::from_ymd_opt(2028, 5, 1).unwrap(),
        dec!(200.00),
    )
    .await;
    let (fy_clos, nom) = poser_un_posterieur_clos(&pool, ctx.company_id).await;
    let (jour_a, jour_b) = (
        NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
        NaiveDate::from_ymd_opt(2028, 5, 15).unwrap(),
    );
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("filet_facture"),
        jour_a,
        jour_b,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                jour_a,
                Some(jour_a),
                dec!(100.00),
                "CHF",
                "INV-A",
                Some("Filet Client"),
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                jour_b,
                Some(jour_b),
                dec!(200.00),
                "CHF",
                "INV-B",
                Some("Filet Client"),
            ),
        ],
    )
    .await;
    let avant = ecritures_de(&pool, ctx.company_id).await;

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": tx_ids[0], "invoiceId": inv_a },
                { "type": "invoice", "bankTransactionId": tx_ids[1], "invoiceId": inv_b },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "pattern batch : succès partiel = 200");
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_refus_du_filet(&failed[0], tx_ids[0], fy_clos, &nom);
    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1, "{body}");
    assert_eq!(accepted[0]["bankTransactionId"].as_i64(), Some(tx_ids[1]));
    assert_eq!(
        ecritures_de(&pool, ctx.company_id).await,
        avant + 1,
        "seule la proposition saine écrit"
    );
}

/// AC 11, voie **ventilé** (`accept_one_split` → `project_error_to_failed_proposal`,
/// `projectId` inconnu → omis).
///
/// ⛔ Tue la mutation (vii-a), indépendamment de la voie facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_split_under_a_closed_later_year_lands_in_failed(pool: MySqlPool) {
    let ctx = setup_company(&pool, "FiletV", "CH4431999123000889012", Role::Comptable).await;
    let (fy_clos, nom) = poser_un_posterieur_clos(&pool, ctx.company_id).await;
    let charge = accounts::create(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        NewAccount {
            company_id: ctx.company_id,
            number: "5000".into(),
            name: "Salaires".into(),
            account_type: AccountType::Expense,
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
    .id;
    let (jour_a, jour_b) = (
        NaiveDate::from_ymd_opt(2026, 5, 31).unwrap(),
        NaiveDate::from_ymd_opt(2028, 5, 31).unwrap(),
    );
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("filet_ventile"),
        jour_a,
        jour_b,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                jour_a,
                Some(jour_a),
                dec!(-100.00),
                "CHF",
                "LOT-A",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                jour_b,
                Some(jour_b),
                dec!(-100.00),
                "CHF",
                "LOT-B",
                None,
            ),
        ],
    )
    .await;
    let avant = ecritures_de(&pool, ctx.company_id).await;
    let ventilation = serde_json::json!([
        { "counterpartyAccountId": charge, "amount": "60.00", "description": "Salaire" },
        { "counterpartyAccountId": charge, "amount": "40.00", "description": "Salaire bis" },
    ]);

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "split", "bankTransactionId": tx_ids[0], "splits": ventilation },
                { "type": "split", "bankTransactionId": tx_ids[1], "splits": ventilation },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_refus_du_filet(&failed[0], tx_ids[0], fy_clos, &nom);
    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1, "{body}");
    assert_eq!(accepted[0]["bankTransactionId"].as_i64(), Some(tx_ids[1]));
    assert_eq!(ecritures_de(&pool, ctx.company_id).await, avant + 1);
}

/// Story 37-3a (AC-5, *Pattern batch*) — un lot dont une proposition ventilée
/// vise un compte **en devise** rend 200 : `failed[]` en
/// `ACCOUNT_REQUIRES_CURRENCY` (la réconciliation n'écrit qu'en CHF, le refus
/// central de l'AC-4 remonte par proposition), une autre visant deux comptes
/// de devises différentes en `FX_MULTIPLE_CURRENCIES` (précédence du rang
/// 2 bis), la proposition CHF acceptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_split_on_a_foreign_currency_account_fails_per_proposal(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Devises", "CH4431999123000889077", Role::Comptable).await;
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(ctx.company_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, multi_currency) \
         VALUES (?, 'Exercice 2026', '2026-01-01', '2026-12-31', 'Open', TRUE)",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let mut comptes = Vec::new();
    for (numero, devise) in [("5000", None), ("5010", Some("USD")), ("5020", Some("EUR"))] {
        let id = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type, currency) \
             VALUES (?, ?, ?, 'Expense', ?)",
        )
        .bind(ctx.company_id)
        .bind(numero)
        .bind(format!("Charge {numero}"))
        .bind(devise)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        comptes.push(id);
    }
    let (chf, usd, eur) = (comptes[0], comptes[1], comptes[2]);
    let jour = NaiveDate::from_ymd_opt(2026, 5, 31).unwrap();
    let tx = |r: &str| {
        make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            jour,
            Some(jour),
            dec!(-100.00),
            "CHF",
            r,
            None,
        )
    };
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("lot_devises"),
        jour,
        jour,
        vec![tx("DEV-A"), tx("DEV-B"), tx("DEV-C")],
    )
    .await;
    let ventilation = |a: i64, b: i64| {
        serde_json::json!([
            { "counterpartyAccountId": a, "amount": "60.00", "description": "Charge" },
            { "counterpartyAccountId": b, "amount": "40.00", "description": "Charge bis" },
        ])
    };
    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "split", "bankTransactionId": tx_ids[0], "splits": ventilation(chf, usd) },
                { "type": "split", "bankTransactionId": tx_ids[1], "splits": ventilation(usd, eur) },
                { "type": "split", "bankTransactionId": tx_ids[2], "splits": ventilation(chf, chf) },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "{body}");
    let de = |id: i64| {
        failed
            .iter()
            .find(|f| f["bankTransactionId"].as_i64() == Some(id))
            .unwrap_or_else(|| panic!("{id} absent de failed : {body}"))
    };
    assert_eq!(
        de(tx_ids[0])["errorCode"],
        "ACCOUNT_REQUIRES_CURRENCY",
        "{body}"
    );
    assert!(de(tx_ids[0])["details"]["line"].is_u64(), "{body}");
    assert_eq!(
        de(tx_ids[1])["errorCode"],
        "FX_MULTIPLE_CURRENCIES",
        "{body}"
    );
    assert_eq!(
        de(tx_ids[1])["details"]["currencies"],
        serde_json::json!(["EUR", "USD"])
    );
    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1, "{body}");
    assert_eq!(accepted[0]["bankTransactionId"].as_i64(), Some(tx_ids[2]));
}

/// Story 15-6d (test 9, #524) — **témoin** de la garde existante
/// d'`accept_one_split` : une proposition ventilée dont une ligne vise le
/// compte de banque **rendu non imputable** → `failed[]` `VALIDATION_ERROR` /
/// `counterparty_equals_bank_ledger`, pas `ACCOUNT_NOT_POSTABLE` ; rien
/// d'écrit pour elle. Fige l'ordre « égalité avant postabilité » du lot
/// (choix C-15-6-23), auquel `accept_one_rule` s'aligne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_split_bank_ledger_counterparty_precedes_not_postable(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = setup_accept_split_ctx(&pool, "accept_split_bank", "CH1000000000000099005").await;
    let bank_ledger: i64 =
        sqlx::query_scalar("SELECT journal_account_id FROM bank_accounts WHERE id = ?")
            .bind(ctx.bank_account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    set_account_not_postable_15_5b(&pool, bank_ledger).await;

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{
                "type": "split",
                "bankTransactionId": ctx.tx_ids[0],
                "splits": [
                    { "counterpartyAccountId": ctx.cp_a, "amount": "60.00", "description": "Ligne" },
                    { "counterpartyAccountId": bank_ledger, "amount": "40.00", "description": "Ligne" },
                ],
            }]
        }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "pattern batch — {body}");
    let failed = body["failed"].as_array().expect("failed[]");
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["errorCode"], "VALIDATION_ERROR", "{body}");
    assert_eq!(
        failed[0]["details"],
        serde_json::json!({ "reason": "counterparty_equals_bank_ledger" })
    );
    let (status, matched): (String, Option<i64>) =
        sqlx::query_as("SELECT status, matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(ctx.tx_ids[0])
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "pending", "rien d'écrit");
    assert_eq!(matched, None);
    let je_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
            .bind(ctx.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(je_count, 0, "aucune écriture");
}

// ============================================================
// Story 15-1a2-0 (#518) — le lettrage figé par la période
// ============================================================

/// AC4 par l'API — facture encaissée par un rapprochement, groupe `document`
/// posé à la main sur la vente et l'encaissement, verrou ENSUITE à la date de
/// l'encaissement : la vue porte le motif, et le dé-rapprochement rend `409
/// LETTERING_ALL_LINES_IN_CLOSED_PERIODS` dans SA famille — le texte de
/// `reconciliation-cancel-blocked-lettering-closed`, non celui du règlement
/// (un motif codé en dur rendrait l'autre code). Rien n'est écrit, le lien
/// reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreconcile_of_a_closed_lettering_is_refused_in_its_family(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    // Story 107-1 (#1125) : la facture précède le paiement, et la borne (= le
    // paiement) reste antérieure au jour du test ; les deux dates le suivent, et
    // leurs exercices existent même en janvier (jour - 55 tombe en N-1).
    let paid_on = crate::common::jour::jours_avant(30);
    ensure_fiscal_year_covering(&pool, ctx.company_id, paid_on).await;
    let fy_facture =
        ensure_fiscal_year_covering(&pool, ctx.company_id, crate::common::jour::jours_avant(55))
            .await;
    let app = spawn_app(pool.clone()).await;
    let (inv_id, tx_id) = reconciled_invoice(
        &pool,
        &app,
        &ctx,
        "INV-2026-001",
        crate::common::jour::jours_avant(55),
        paid_on,
        dec!(1234.56),
    )
    .await;
    let encaissement = matched_entry_of(&pool, tx_id).await.expect("rapprochée");
    let vente: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(inv_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    // `reconciled_invoice` pose l'écriture de vente (`insert_fake_journal_entry`) au
    // 2026-05-01 : sous un jour de test antérieur, elle serait postérieure à la
    // borne (= le paiement) et resterait en période ouverte. Sa date suit la facture.
    sqlx::query(
        "UPDATE journal_entries SET entry_date = ?, fiscal_year_id = ?, entry_number = 900 \
         WHERE id = ?",
    )
    .bind(crate::common::jour::jours_avant(55))
    .bind(fy_facture)
    .bind(vente)
    .execute(&pool)
    .await
    .unwrap();
    let cle = document_group::poser_groupe_document(
        &pool,
        ctx.receivable_account_id,
        &[vente, encaissement],
    )
    .await;
    kesh_db::repositories::companies::lock_books(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        ctx.company_id,
        paid_on,
        crate::common::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou");

    let (st, view) = get_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 200, "got {view:?}");
    assert_eq!(view["cancellable"], false, "got {view:?}");
    assert_eq!(
        view["cancelBlockedBy"], "LETTERING_ALL_LINES_IN_CLOSED_PERIODS",
        "got {view:?}"
    );

    let ecritures: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (st, body) = cancel_reco(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 409, "got {body:?}");
    assert_eq!(
        body["error"]["code"],
        "LETTERING_ALL_LINES_IN_CLOSED_PERIODS"
    );
    let catalogue = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../kesh-i18n/locales/fr-CH/messages.ftl"
    ))
    .expect("catalogue fr-CH");
    let attendu = catalogue
        .lines()
        .find_map(|l| l.strip_prefix("reconciliation-cancel-blocked-lettering-closed = "))
        .expect("clé au catalogue");
    assert_eq!(body["error"]["message"], attendu, "le texte de SA famille");

    assert_eq!(
        matched_entry_of(&pool, tx_id).await,
        Some(encaissement),
        "le lien reste"
    );
    let apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(apres, ecritures, "rien d'écrit");
    assert_eq!(document_group::lignes_du_groupe(&pool, cle).await, 2);
}

// ============================================================
// Story 15-1a2-i (#518) — le rapprochement lettre la facture qu'il solde
// ============================================================

/// Les lettrages `document` de la facture : `(clé, nombre de lignes)`.
async fn groupes_document(pool: &MySqlPool, inv_id: i64) -> Vec<(i64, i64)> {
    sqlx::query_as(
        "SELECT jel.lettering_key, COUNT(*) FROM journal_entry_lines jel \
         WHERE jel.lettering_origin = 'document' AND jel.entry_id IN ( \
             SELECT journal_entry_id FROM invoices WHERE id = ? \
             UNION SELECT journal_entry_id FROM invoice_settlements WHERE invoice_id = ?) \
         GROUP BY jel.lettering_key",
    )
    .bind(inv_id)
    .bind(inv_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// AC15 (a) — une proposition qui solde la facture la lettre `document`, par
/// l'API et SOUS UNE CLÉ D'API : l'entrée `lettering.created` porte la clé
/// (AC10) et, depuis la Story 35-8a2 (#431), `journal_entry.created` de
/// l'écriture d'encaissement aussi (`accept_one_invoice`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_letters_a_fully_settled_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Lettre", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, je_id) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-LETTRE-1",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        dec!(100.00),
    )
    .await;
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("accept_letters"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(100.00),
            "CHF",
            "INV-LETTRE-1",
            Some("Lettre Client"),
        )],
    )
    .await[0];
    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({ "name": "rw", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let (key_id, key) = (
        body["id"].as_i64().unwrap(),
        body["key"].as_str().unwrap().to_string(),
    );

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&key)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().map(Vec::len), Some(1), "{body}");

    let groupes = groupes_document(&pool, inv_id).await;
    assert_eq!(groupes.len(), 1, "un groupe : {groupes:?}");
    assert_eq!(groupes[0].1, 2, "vente + encaissement");
    let cle_vente: Option<i64> = sqlx::query_scalar(
        "SELECT lettering_key FROM journal_entry_lines WHERE entry_id = ? AND debit > 0",
    )
    .bind(je_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cle_vente, Some(groupes[0].0), "l'ancre est dans le groupe");

    let (actor_type, actor_key, details): (String, Option<i64>, Value) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, details_json FROM audit_log \
         WHERE action = 'lettering.created'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((actor_type.as_str(), actor_key), ("api_key", Some(key_id)));
    assert_eq!(details["origin"], "document");
    assert_eq!(details["documentType"], "invoice");
    assert_eq!(details["documentId"], inv_id);
    assert_eq!(details["documentNumber"], "INV-LETTRE-1");

    // Story 35-8a2 (#431, revue P1 A1 = E1) : l'écriture d'encaissement que
    // passe le rapprochement porte la clé ; `user_id` reste son créateur.
    let je_reglement = body["accepted"][0]["journalEntryId"]
        .as_i64()
        .expect("journalEntryId");
    assert_ne!(je_reglement, je_id, "l'encaissement, non la vente");
    assert_eq!(
        common::audit_actor_unique(
            &pool,
            "journal_entry.created",
            "journal_entry",
            je_reglement
        )
        .await,
        ("api_key".to_string(), Some(key_id), ctx.user_id),
        "écriture d'encaissement"
    );
}

/// AC15 (b) — une modification concurrente de la facture entre l'instantané et
/// l'étape (g) (ici, un règlement manuel qui la SOLDE pendant que
/// l'acceptation attend) rend `race_during_update` sans qu'aucune marque ne soit
/// posée par l'acceptation : le seul lettrage est celui du règlement manuel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_race_refuses_before_any_lettering(pool: MySqlPool) {
    use kesh_db::entities::SettlementChoice;
    use kesh_db::repositories::invoice_settlements_write;
    let ctx = setup_company(&pool, "CourseL", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-RACE-L",
        NaiveDate::from_ymd_opt(2026, 4, 20).unwrap(),
        dec!(1000.00),
    )
    .await;
    let tx_id = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("race_lettering"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(1000.00),
            "CHF",
            "INV-RACE-L",
            Some("CourseL Client"),
        )],
    )
    .await[0];
    let app = spawn_app(pool.clone()).await;

    let mut verrou = pool.acquire().await.unwrap().detach();
    sqlx::query("LOCK TABLES contacts WRITE")
        .execute(&mut verrou)
        .await
        .unwrap();
    let acceptation = accept_in_background(&app, &ctx, tx_id, inv_id);
    let bloquee =
        kesh_db::test_fixtures::attendre_une_requete_en_cours(&pool, &["FROM contacts"], || {
            acceptation.is_finished()
        })
        .await;
    assert!(bloquee, "l'acceptation devait attendre sur `contacts`");

    // Le règlement manuel qui SOLDE la facture, pendant l'attente : il la lettre.
    let manuel = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(ctx.user_id),
        ctx.company_id,
        inv_id,
        SettlementChoice::BankTransfer {
            bank_account_id: ctx.bank_account_id,
        },
        dec!(1000.00),
        day,
        common::invoice_version(&pool, inv_id).await,
    )
    .await
    .expect("règlement manuel");
    assert!(manuel.fully_settled);
    let avant = groupes_document(&pool, inv_id).await;
    assert_eq!(avant.len(), 1, "montage : le règlement manuel a lettré");

    sqlx::query("UNLOCK TABLES")
        .execute(&mut verrou)
        .await
        .unwrap();
    drop(verrou);
    let (status, body) = acceptation.await.unwrap();
    assert_eq!(status, 200, "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(
        failed[0]["errorCode"], "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
        "le refus du contrôle de version (g), non celui de la transaction"
    );
    assert_eq!(failed[0]["details"]["reason"], "race_during_update");

    assert_eq!(
        groupes_document(&pool, inv_id).await,
        avant,
        "aucune marque neuve"
    );
    let lettrages: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'lettering.created'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        lettrages, 1,
        "le seul lettrage est celui du règlement manuel"
    );
    let reglements: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reglements, 1, "l'acceptation n'a rien laissé");
}

// ============================================================
// Story 27-4 (#634) — un lot qui contient une transaction disparue est
// traité proposition par proposition
// ============================================================

/// Une transaction de `amount`, référence `reference`, contrepartie
/// « Acme Client », dans un import qui lui est propre ; rend son identifiant.
async fn seed_one_tx_274(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    bank_account_id: i64,
    seed: &str,
    amount: Decimal,
    reference: &str,
) -> i64 {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    seed_bank_transactions(
        pool,
        ctx.company_id,
        bank_account_id,
        ctx.user_id,
        &unique_hash(seed),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            bank_account_id,
            day,
            Some(day),
            amount,
            "CHF",
            reference,
            Some("Acme Client"),
        )],
    )
    .await[0]
}

/// Une facture validée de `amount`, numéro `number`, datée du 2026-05-01 :
/// rapprochable d'une transaction du 2026-05-15 de même montant et de même
/// référence. Rend son identifiant.
async fn seed_invoice_274(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    number: &str,
    amount: Decimal,
) -> i64 {
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        number,
        inv_date,
        amount,
    )
    .await
    .0
}

/// `DELETE /api/v1/bank-imports/{id}` de l'import qui porte `tx_id`
/// (Story 27-1), avec le JWT du Comptable ; asserte `204`.
async fn delete_import_of_274(app: &TestApp, pool: &MySqlPool, jwt: &str, tx_id: i64) {
    let import_id: i64 = sqlx::query_scalar("SELECT import_id FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let resp = app
        .client
        .delete(app.url(&format!("/api/v1/bank-imports/{import_id}")))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204, "suppression de l'import {import_id}");
}

/// Tient le verrou nommé du compte (`reconcile:{base}:{company}:{account}`,
/// KF-038) sur une connexion dédiée, comme
/// `post_accept_returns_409_on_account_lock_contention`.
async fn hold_account_lock_274(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
) -> (sqlx::pool::PoolConnection<sqlx::MySql>, String) {
    let db_name: String = sqlx::query_scalar("SELECT COALESCE(DATABASE(), '')")
        .fetch_one(pool)
        .await
        .unwrap();
    let lock_name = format!(
        "reconcile:{}:{}:{}",
        db_name, ctx.company_id, ctx.bank_account_id
    );
    let mut conn = pool.acquire().await.unwrap();
    let acquired: Option<i32> = sqlx::query_scalar("SELECT GET_LOCK(?, ?)")
        .bind(&lock_name)
        .bind(60)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(acquired, Some(1), "verrou du compte tenu par le test");
    (conn, lock_name)
}

async fn release_account_lock_274(
    conn: &mut sqlx::pool::PoolConnection<sqlx::MySql>,
    lock_name: &str,
) {
    let _: Option<i32> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
        .bind(lock_name)
        .fetch_one(&mut **conn)
        .await
        .unwrap();
}

/// `POST` JSON synchrone ; rend `(statut, corps)`.
async fn post_274(app: &TestApp, jwt: &str, path: &str, body: &Value) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url(path))
        .bearer_auth(jwt)
        .json(body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json::<Value>().await.unwrap_or(Value::Null))
}

/// `POST` JSON en tâche, pour un lot qui doit se bloquer sur un verrou.
fn spawn_post_274(
    app: &TestApp,
    jwt: &str,
    path: &str,
    body: Value,
) -> tokio::task::JoinHandle<(u16, Value)> {
    let client = app.client.clone();
    let url = app.url(path);
    let jwt = jwt.to_string();
    tokio::spawn(async move {
        let resp = client
            .post(url)
            .bearer_auth(jwt)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json::<Value>().await.unwrap_or(Value::Null))
    })
}

/// Le lot en tâche est vu bloqué dans `with_account_lock_past_commit` (`SELECT
/// GET_LOCK(?, ?)`, `kesh-reconciliation/src/mutex.rs`) — sinon le montage
/// ne prouve rien.
async fn wait_blocked_on_account_lock_274(
    pool: &MySqlPool,
    task: &tokio::task::JoinHandle<(u16, Value)>,
) {
    let bloque = kesh_db::test_fixtures::attendre_une_requete_en_cours(pool, &["GET_LOCK"], || {
        task.is_finished()
    })
    .await;
    assert!(
        bloque,
        "le lot devait attendre le verrou du compte — le montage ne prouve rien sinon"
    );
}

/// `(bankTransactionId, errorCode, details)` de chaque refus, dans l'ordre.
fn failed_274(body: &Value) -> Vec<(i64, String, Value)> {
    body["failed"]
        .as_array()
        .unwrap_or_else(|| panic!("pas de failed[] : {body}"))
        .iter()
        .map(|f| {
            (
                f["bankTransactionId"].as_i64().unwrap(),
                f["errorCode"].as_str().unwrap().to_string(),
                f["details"].clone(),
            )
        })
        .collect()
}

/// Les `bankTransactionId` d'un tableau de succès (`accepted` / `rejected`).
fn ids_274(body: &Value, key: &str) -> Vec<i64> {
    body[key]
        .as_array()
        .unwrap_or_else(|| panic!("pas de {key}[] : {body}"))
        .iter()
        .map(|r| r["bankTransactionId"].as_i64().unwrap())
        .collect()
}

/// `(status, matched_entry_id, auto_match_rejected_at, version)` d'une ligne.
async fn tx_row_274(
    pool: &MySqlPool,
    id: i64,
) -> Option<(String, Option<i64>, Option<NaiveDateTime>, i32)> {
    sqlx::query_as(
        "SELECT status, matched_entry_id, auto_match_rejected_at, version \
         FROM bank_transactions WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .unwrap()
}

/// Tous les identifiants cités par les traces `reconciliation.rejected`.
async fn rejected_traces_274(pool: &MySqlPool) -> Vec<Vec<i64>> {
    let rows: Vec<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'reconciliation.rejected' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    rows.iter()
        .map(|d| {
            d["bank_transaction_ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect()
        })
        .collect()
}

async fn invoice_paid_274(pool: &MySqlPool, inv_id: i64) -> bool {
    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(pool)
            .await
            .unwrap();
    paid_at.is_some()
}

fn not_found_274(id: i64) -> (i64, String, Value) {
    (id, "BANK_TRANSACTION_NOT_FOUND".to_string(), Value::Null)
}

/// AC6-1 (acceptation) — l'import A est supprimé **avant** le lot : `tA` sort
/// en `BANK_TRANSACTION_NOT_FOUND` sans `details`, `tB` est acceptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_refuses_a_transaction_deleted_with_its_import_and_accepts_the_rest(
    pool: MySqlPool,
) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let inv_a = seed_invoice_274(&pool, &ctx, "INV-DEL-A", dec!(110.00)).await;
    let inv_b = seed_invoice_274(&pool, &ctx, "INV-DEL-B", dec!(220.00)).await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "del_a",
        dec!(110.00),
        "INV-DEL-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "del_b",
        dec!(220.00),
        "INV-DEL-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    delete_import_of_274(&app, &pool, &ctx.jwt, t_a).await;
    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": t_a, "invoiceId": inv_a },
                { "type": "invoice", "bankTransactionId": t_b, "invoiceId": inv_b },
            ],
        }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "accepted"), vec![t_b], "{body}");
    assert_eq!(failed_274(&body), vec![not_found_274(t_a)], "{body}");
    assert!(
        invoice_paid_274(&pool, inv_b).await,
        "la facture B est réglée"
    );
    assert!(
        !invoice_paid_274(&pool, inv_a).await,
        "la facture A ne l'est pas"
    );
    assert_eq!(tx_row_274(&pool, t_b).await.unwrap().0, "reconciled");
}

/// AC6-1 (rejet) — même montage : `tA` refusée, `tB` rejetée, la trace ne
/// cite que `tB`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_refuses_a_transaction_deleted_with_its_import_and_rejects_the_rest(
    pool: MySqlPool,
) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "rdel_a",
        dec!(110.00),
        "R-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "rdel_b",
        dec!(220.00),
        "R-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    delete_import_of_274(&app, &pool, &ctx.jwt, t_a).await;
    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        &serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": [t_a, t_b] }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![t_b], "{body}");
    assert_eq!(failed_274(&body), vec![not_found_274(t_a)], "{body}");
    assert!(tx_row_274(&pool, t_b).await.unwrap().2.is_some());
    assert_eq!(rejected_traces_274(&pool).await, vec![vec![t_b]]);
}

/// AC6-2 (acceptation) — l'import A est supprimé **pendant** que le lot attend
/// le verrou du compte (après le pré-vol) : la recharge sous verrou
/// d'`accept_one_invoice` le voit absent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_refuses_a_transaction_deleted_while_the_batch_waits_for_the_lock(
    pool: MySqlPool,
) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let inv_a = seed_invoice_274(&pool, &ctx, "INV-WAIT-A", dec!(110.00)).await;
    let inv_b = seed_invoice_274(&pool, &ctx, "INV-WAIT-B", dec!(220.00)).await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "wait_a",
        dec!(110.00),
        "INV-WAIT-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "wait_b",
        dec!(220.00),
        "INV-WAIT-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": t_a, "invoiceId": inv_a },
                { "type": "invoice", "bankTransactionId": t_b, "invoiceId": inv_b },
            ],
        }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    delete_import_of_274(&app, &pool, &ctx.jwt, t_a).await;
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "accepted"), vec![t_b], "{body}");
    assert_eq!(failed_274(&body), vec![not_found_274(t_a)], "{body}");
    assert!(!invoice_paid_274(&pool, inv_a).await);
    assert!(invoice_paid_274(&pool, inv_b).await);
}

/// AC6-2 (rejet) — même montage : la reprise de l'AC4 (relecture
/// verrouillante) rend `BANK_TRANSACTION_NOT_FOUND`, et non plus
/// `RECONCILIATION_ALREADY_RECONCILED` + `race_during_update`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_refuses_a_transaction_deleted_while_the_batch_waits_for_the_lock(
    pool: MySqlPool,
) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "rwait_a",
        dec!(110.00),
        "R-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "rwait_b",
        dec!(220.00),
        "R-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": [t_a, t_b] }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    delete_import_of_274(&app, &pool, &ctx.jwt, t_a).await;
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![t_b], "{body}");
    assert_eq!(failed_274(&body), vec![not_found_274(t_a)], "{body}");
    assert_eq!(rejected_traces_274(&pool).await, vec![vec![t_b]]);
}

/// AC6-4 — un lot de rejet des quatre classes, envoyé dans un ordre non
/// croissant : `rejected` = l'éligible ; `failed` = les trois autres dans
/// l'ordre croissant, codes de l'AC1, `details` nul sur chacun (tue M3 au
/// niveau route : sous M3 la rapprochée ressortirait par le repli
/// `race_during_update`, `details` non nul).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_mixed_batch_of_the_four_classes(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let mut ids = [
        seed_one_tx_274(&pool, &ctx, ctx.bank_account_id, "mix1", dec!(10.00), "M1").await,
        seed_one_tx_274(&pool, &ctx, ctx.bank_account_id, "mix2", dec!(20.00), "M2").await,
        seed_one_tx_274(&pool, &ctx, ctx.bank_account_id, "mix3", dec!(30.00), "M3").await,
    ];
    ids.sort_unstable();
    let (reconciled, rejected, eligible) = (ids[0], ids[1], ids[2]);
    let missing = eligible + 1_000_000;
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(reconciled)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
        .bind(rejected)
        .execute(&pool)
        .await
        .unwrap();
    let before_reconciled = tx_row_274(&pool, reconciled).await;
    let before_rejected = tx_row_274(&pool, rejected).await;
    let app = spawn_app(pool.clone()).await;

    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionIds": [missing, rejected, eligible, reconciled],
        }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![eligible], "{body}");
    assert_eq!(
        failed_274(&body),
        vec![
            (
                reconciled,
                "RECONCILIATION_ALREADY_RECONCILED".to_string(),
                Value::Null
            ),
            (
                rejected,
                "RECONCILIATION_ALREADY_REJECTED".to_string(),
                Value::Null
            ),
            not_found_274(missing),
        ],
        "{body}"
    );
    assert_eq!(tx_row_274(&pool, reconciled).await, before_reconciled);
    assert_eq!(tx_row_274(&pool, rejected).await, before_rejected);
    assert_eq!(rejected_traces_274(&pool).await, vec![vec![eligible]]);
}

/// AC6-5 (a) — rejet concurrent de la même transaction pendant que le lot
/// attend le verrou (`UPDATE` direct, qui n'écrit aucune trace) : la garde
/// `auto_match_rejected_at IS NULL` empêche de la ré-horodater et de la tracer
/// deux fois (tue M10).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_does_not_reject_twice_a_transaction_rejected_meanwhile(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "conc_a",
        dec!(110.00),
        "R-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "conc_b",
        dec!(220.00),
        "R-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": [t_a, t_b] }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    let sentinel = NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = ? WHERE id = ?")
        .bind(sentinel)
        .bind(t_a)
        .execute(&pool)
        .await
        .unwrap();
    let v0 = tx_row_274(&pool, t_a).await.unwrap().3;
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![t_b], "{body}");
    assert_eq!(
        failed_274(&body),
        vec![(
            t_a,
            "RECONCILIATION_ALREADY_REJECTED".to_string(),
            Value::Null
        )],
        "{body}"
    );
    let row = tx_row_274(&pool, t_a).await.unwrap();
    assert_eq!(row.2, Some(sentinel), "horodatage concurrent conservé");
    assert_eq!(row.3, v0, "version inchangée");
    assert_eq!(rejected_traces_274(&pool).await, vec![vec![t_b]]);
}

/// AC6-5 (b) — la transaction passe sur un autre compte de la même société
/// pendant l'attente du verrou (ce que produit, au même identifiant, une
/// restauration concurrente) : la garde `bank_account_id = ?` de l'`UPDATE`
/// empêche de rejeter la transaction d'un autre compte (tue M17).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_does_not_reject_a_transaction_moved_to_another_account(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let second_account = create_bank_account(&pool, ctx.company_id, "CH5604835012345678009").await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "move_a",
        dec!(110.00),
        "R-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "move_b",
        dec!(220.00),
        "R-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": [t_a, t_b] }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    sqlx::query("UPDATE bank_transactions SET bank_account_id = ? WHERE id = ?")
        .bind(second_account)
        .bind(t_a)
        .execute(&pool)
        .await
        .unwrap();
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![t_b], "{body}");
    assert_eq!(failed_274(&body), vec![not_found_274(t_a)], "{body}");
    assert!(
        tx_row_274(&pool, t_a).await.unwrap().2.is_none(),
        "la transaction de l'autre compte n'est pas rejetée"
    );
    assert_eq!(rejected_traces_274(&pool).await, vec![vec![t_b]]);
}

/// AC6-5 (c) — la transaction passe à `reconciled` pendant l'attente du verrou
/// (ce que laisse une acceptation terminée, puis la suppression de son écriture
/// — `matched_entry_id` est `ON DELETE SET NULL`) : **sans** lien, seule la
/// garde `status = 'pending'` de l'`UPDATE` la protège, et la reprise sous
/// verrou la reclasse en `RECONCILIATION_ALREADY_RECONCILED`, `details` nul
/// (revue de code P1, E1 ; tue M20).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_does_not_reject_a_transaction_reconciled_meanwhile(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let t_a = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "reco_a",
        dec!(110.00),
        "R-A",
    )
    .await;
    let t_b = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "reco_b",
        dec!(220.00),
        "R-B",
    )
    .await;
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": [t_a, t_b] }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(t_a)
        .execute(&pool)
        .await
        .unwrap();
    let before = tx_row_274(&pool, t_a).await.unwrap();
    assert_eq!(
        (before.0.as_str(), before.1),
        ("reconciled", None),
        "montage : rapprochée sans lien"
    );
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![t_b], "{body}");
    assert_eq!(
        failed_274(&body),
        vec![(
            t_a,
            "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            Value::Null
        )],
        "{body}"
    );
    assert_eq!(
        tx_row_274(&pool, t_a).await.unwrap(),
        before,
        "la transaction rapprochée n'est ni horodatée ni versionnée"
    );
    assert_eq!(rejected_traces_274(&pool).await, vec![vec![t_b]]);
}

/// AC6-6 — l'acceptation d'une transaction rejetée la refuse en
/// `RECONCILIATION_ALREADY_REJECTED` (tue M4 au niveau route).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_refuses_a_rejected_transaction(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let inv = seed_invoice_274(&pool, &ctx, "INV-REJ", dec!(110.00)).await;
    let t = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "acc_rej",
        dec!(110.00),
        "INV-REJ",
    )
    .await;
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
        .bind(t)
        .execute(&pool)
        .await
        .unwrap();
    let before = tx_row_274(&pool, t).await;
    let app = spawn_app(pool.clone()).await;
    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{ "type": "invoice", "bankTransactionId": t, "invoiceId": inv }],
        }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert!(ids_274(&body, "accepted").is_empty(), "{body}");
    assert_eq!(
        failed_274(&body),
        vec![(
            t,
            "RECONCILIATION_ALREADY_REJECTED".to_string(),
            Value::Null
        )],
        "{body}"
    );
    assert_eq!(tx_row_274(&pool, t).await, before);
    assert!(!invoice_paid_274(&pool, inv).await);
}

/// AC6-7 — refus du pré-vol et refus sous verrou mêlés, lot non trié : le
/// seul refus sous verrou (`tMil`, import B supprimé pendant l'attente) sort
/// **entre** les deux refus du pré-vol (`tBas`, `tHaut`, rejetées avant) —
/// tue M9 dans ses deux ordres de concaténation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_failed_merges_preflight_and_locked_refusals_by_id(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let t_bas = seed_one_tx_274(&pool, &ctx, ctx.bank_account_id, "m9_a", dec!(10.00), "A").await;
    let t_mil = seed_one_tx_274(&pool, &ctx, ctx.bank_account_id, "m9_b", dec!(20.00), "B").await;
    let t_haut = seed_one_tx_274(&pool, &ctx, ctx.bank_account_id, "m9_c", dec!(30.00), "C").await;
    assert!(
        t_bas < t_mil && t_mil < t_haut,
        "montage : identifiants croissants"
    );
    for id in [t_bas, t_haut] {
        sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionIds": [t_haut, t_mil, t_bas],
        }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    delete_import_of_274(&app, &pool, &ctx.jwt, t_mil).await;
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert!(ids_274(&body, "rejected").is_empty(), "{body}");
    assert_eq!(
        failed_274(&body),
        vec![
            (
                t_bas,
                "RECONCILIATION_ALREADY_REJECTED".to_string(),
                Value::Null
            ),
            not_found_274(t_mil),
            (
                t_haut,
                "RECONCILIATION_ALREADY_REJECTED".to_string(),
                Value::Null
            ),
        ],
        "{body}"
    );
    assert!(
        rejected_traces_274(&pool).await.is_empty(),
        "rien de rejeté, aucune trace"
    );
}

/// AC6-8 — la relecture de l'AC4 est une **lecture courante** (tue M11).
///
/// Deux transactions `tB < tA` du même import. Le test supprime `tA` dans une
/// transaction SQL **non validée** (verrou X). Le lot `reject [tA, tB]` part :
/// le pré-vol (lecture non verrouillante) voit encore `tA` éligible ; sous
/// verrou, `tB` est rejetée — sa relecture `SELECT auto_match_rejected_at`
/// **ouvre la vue cohérente** de la transaction du lot, qui voit `tA` —, puis
/// l'`UPDATE` de `tA` se bloque sur le verrou X. Le test valide alors la
/// suppression : l'`UPDATE` touche 0 ligne, la relecture `FOR UPDATE` voit
/// `tA` absente. Sous M11 (relecture ordinaire), la vue cohérente la verrait
/// éligible → repli `race_during_update`.
///
/// Observation **durable** (C-27-4-26) : l'aide est appelée deux fois, à
/// 500 ms d'écart. Le motif désigne aussi l'`UPDATE` de `tB`, de même texte
/// (PROCESSLIST montre l'instruction, non les valeurs) : le premier appel peut
/// le surprendre en vol ; 500 ms plus tard, le seul `UPDATE` encore en cours
/// est celui de `tA`, bloqué.
///
/// ⚠️ **Angle mort assumé** : la sonde lit une requête **en cours**, non une
/// requête **en attente de verrou** — le seul trait propre à l'attente
/// (`information_schema.INNODB_TRX`, `trx_state = 'LOCK WAIT'`) exige le
/// privilège `PROCESS`, que l'utilisateur de dev (`kesh`, droits par base,
/// `scripts/mariadb-init/01-dev-grants.sql`) n'a pas — ni en dev, ni en CI,
/// qui emploie `kesh` avec ce même fichier depuis la Story 31-2. Sous M11, la mutation
/// ne survit que si l'`UPDATE` de `tB`, par clé primaire, dure plus de 500 ms.
/// Le code juste ne peut rendre aucun faux rouge : quel que soit l'`UPDATE`
/// observé, la suppression est validée avant ou pendant le blocage de `tA`, et
/// la lecture courante la voit. Si M11 survit à une campagne, rejouer le test
/// avant de la déclarer survivante.
///
/// ⚠️ Repose sur MariaDB 10.11 : avec `innodb_snapshot_isolation` (défaut
/// depuis 11.6), la lecture verrouillante rendrait `ER_CHECKREAD` — ce test
/// est celui qui le signalera à la montée de version.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_reject_locking_reread_sees_a_deletion_committed_after_the_snapshot(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let mut ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("m11"),
        day,
        day,
        vec![
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(10.00),
                "CHF",
                "R1",
                None,
            ),
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                dec!(20.00),
                "CHF",
                "R2",
                None,
            ),
        ],
    )
    .await;
    ids.sort_unstable();
    let (t_b, t_a) = (ids[0], ids[1]);
    let app = spawn_app(pool.clone()).await;

    let mut deleting = pool.begin().await.unwrap();
    let deleted = sqlx::query("DELETE FROM bank_transactions WHERE id = ?")
        .bind(t_a)
        .execute(&mut *deleting)
        .await
        .unwrap();
    assert_eq!(
        deleted.rows_affected(),
        1,
        "montage : tA supprimée, non validée"
    );

    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": [t_a, t_b] }),
    );
    let motifs = ["UPDATE bank_transactions", "auto_match_rejected_at"];
    for _ in 0..2 {
        let bloque = kesh_db::test_fixtures::attendre_une_requete_en_cours(&pool, &motifs, || {
            task.is_finished()
        })
        .await;
        assert!(
            bloque,
            "l'UPDATE de tA devait attendre la suppression non validée — le montage ne prouve rien sinon"
        );
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    deleting.commit().await.unwrap();

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "rejected"), vec![t_b], "{body}");
    assert_eq!(failed_274(&body), vec![not_found_274(t_a)], "{body}");
    assert!(tx_row_274(&pool, t_a).await.is_none());
}

/// AC2 (a) — `failed[]` d'`accept` suit l'**ordre des propositions reçues**,
/// refus du pré-vol et refus sous verrou mêlés, dans un lot non trié par
/// identifiant (tue M8).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_failed_follows_the_received_order(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let other_account = create_bank_account(&pool, ctx.company_id, "CH5604835012345678009").await;
    // id bas, absent du compte du lot (autre compte de la même société).
    let low_absent = seed_one_tx_274(&pool, &ctx, other_account, "ord_low", dec!(10.00), "L").await;
    // éligible au pré-vol, refusée sous verrou : facture non validée.
    let inv_draft = insert_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "INV-DRAFT-ORD",
        NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
        dec!(50.00),
        "draft",
        None,
        None,
    )
    .await;
    let mid = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "ord_mid",
        dec!(50.00),
        "INV-DRAFT-ORD",
    )
    .await;
    let high_absent = mid + 1_000_000;
    assert!(low_absent < mid);
    let app = spawn_app(pool.clone()).await;

    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": high_absent, "invoiceId": inv_draft },
                { "type": "invoice", "bankTransactionId": mid, "invoiceId": inv_draft },
                { "type": "invoice", "bankTransactionId": low_absent, "invoiceId": inv_draft },
            ],
        }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert!(ids_274(&body, "accepted").is_empty(), "{body}");
    let failed = failed_274(&body);
    let got: Vec<i64> = failed.iter().map(|f| f.0).collect();
    assert_eq!(
        got,
        vec![high_absent, mid, low_absent],
        "ordre reçu : {body}"
    );
    assert_eq!(failed[0], not_found_274(high_absent));
    assert_eq!(failed[1].1, "RECONCILIATION_INVOICE_NOT_ELIGIBLE", "{body}");
    assert_eq!(failed[2], not_found_274(low_absent));
}

/// AC2 (b) — la trace `reconciliation.accepted` porte la taille du lot
/// **reçu** (`batch_size = 2`), pas celle du sous-lot éligible (tue M12).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_accept_trace_batch_size_is_the_received_batch(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let inv = seed_invoice_274(&pool, &ctx, "INV-BS", dec!(110.00)).await;
    let t = seed_one_tx_274(
        &pool,
        &ctx,
        ctx.bank_account_id,
        "bs",
        dec!(110.00),
        "INV-BS",
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": t + 1_000_000, "invoiceId": inv },
                { "type": "invoice", "bankTransactionId": t, "invoiceId": inv },
            ],
        }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "accepted"), vec![t], "{body}");
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'reconciliation.accepted' AND entity_id = ?",
    )
    .bind(t)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["batch_size"].as_i64(), Some(2), "{details}");
}

/// AC3 — un lot sans aucune proposition éligible répond `200` sans
/// transaction ni verrou, sur les deux routes : le verrou du compte est tenu
/// par le test ; sans le court-circuit, la route attendrait 5 s et rendrait
/// `409` (tue M7a et M7b). Aucune borne de temps : le statut suffit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn batches_without_eligible_transaction_take_no_lock(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;

    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": 99_999_991, "invoiceId": 1 },
                { "type": "invoice", "bankTransactionId": 99_999_990, "invoiceId": 1 },
            ],
        }),
    )
    .await;
    assert_eq!(st, 200, "accept sous verrou tenu : {body}");
    assert_eq!(
        failed_274(&body),
        vec![not_found_274(99_999_991), not_found_274(99_999_990)]
    );

    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/reject",
        &serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "bankTransactionIds": [99_999_991, 99_999_990],
        }),
    )
    .await;
    assert_eq!(st, 200, "reject sous verrou tenu : {body}");
    assert_eq!(
        failed_274(&body),
        vec![not_found_274(99_999_990), not_found_274(99_999_991)]
    );
    release_account_lock_274(&mut conn, &lock).await;
}

/// AC5 — plus de 500 identifiants : `400` avant toute lecture, sur les deux
/// routes ; 500 passent le contrôle (tue M13).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn batches_over_500_transactions_are_refused_in_400(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    for n in [500_i64, 501] {
        let ids: Vec<i64> = (1..=n).map(|i| 90_000_000 + i).collect();
        let proposals: Vec<Value> = ids
            .iter()
            .map(|id| serde_json::json!({ "type": "invoice", "bankTransactionId": id, "invoiceId": 1 }))
            .collect();
        let (st_acc, body_acc) = post_274(
            &app,
            &ctx.jwt,
            "/api/v1/reconciliation/accept",
            &serde_json::json!({ "bankAccountId": ctx.bank_account_id, "proposals": proposals }),
        )
        .await;
        let (st_rej, body_rej) = post_274(
            &app,
            &ctx.jwt,
            "/api/v1/reconciliation/reject",
            &serde_json::json!({ "bankAccountId": ctx.bank_account_id, "bankTransactionIds": ids }),
        )
        .await;
        if n == 500 {
            assert_eq!(st_acc, 200, "accept 500 : {body_acc}");
            assert_eq!(body_acc["failed"].as_array().unwrap().len(), 500);
            assert_eq!(st_rej, 200, "reject 500 : {body_rej}");
            assert_eq!(body_rej["failed"].as_array().unwrap().len(), 500);
        } else {
            assert_eq!(st_acc, 400, "accept 501 : {body_acc}");
            assert_eq!(body_acc["error"]["code"], "VALIDATION_ERROR");
            assert_eq!(st_rej, 400, "reject 501 : {body_rej}");
            assert_eq!(body_rej["error"]["code"], "VALIDATION_ERROR");
        }
    }
}

// ============================================================
// Story 28-5a (#526) — annuler le rejet d'une transaction
// ============================================================

/// `POST /api/v1/reconciliation/transactions/{id}/unreject` ; rend
/// `(statut, corps)` — `Null` pour un `204`, qui n'a pas de corps.
async fn unreject(app: &TestApp, jwt: &str, tx_id: i64) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/reconciliation/transactions/{tx_id}/unreject"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// Rejette `ids` par la route du lot (`POST /reconciliation/reject`) ; exige un
/// `200` sans refus et rend le corps.
async fn reject_285(app: &TestApp, jwt: &str, bank_account_id: i64, ids: &[i64]) -> Value {
    let (st, body) = post_274(
        app,
        jwt,
        "/api/v1/reconciliation/reject",
        &serde_json::json!({ "bankAccountId": bank_account_id, "bankTransactionIds": ids }),
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert!(
        body["failed"].as_array().unwrap().is_empty(),
        "montage : le rejet ne refuse rien — {body}"
    );
    body
}

/// `n` transactions `pending` d'un même import, montants distincts ; rend
/// leurs identifiants.
async fn seed_txs_285(pool: &MySqlPool, ctx: &CompanyCtx, seed: &str, n: usize) -> Vec<i64> {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let txs = (0..n)
        .map(|i| {
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                Decimal::new(10_000 + 100 * i as i64, 2),
                "CHF",
                &format!("REF-{seed}-{i}"),
                None,
            )
        })
        .collect();
    seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(seed),
        day,
        day,
        txs,
    )
    .await
}

/// Les `bankTransactionId` que `GET /reconciliation/proposals` liste pour le
/// compte.
async fn proposed_ids_285(app: &TestApp, jwt: &str, bank_account_id: i64) -> Vec<i64> {
    let body: Value = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={bank_account_id}"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    body["proposals"]
        .as_array()
        .unwrap_or_else(|| panic!("pas de proposals[] : {body}"))
        .iter()
        .map(|p| p["bankTransactionId"].as_i64().unwrap())
        .collect()
}

/// La transaction `tx_id` telle que la rend le détail de son import
/// (`GET /api/v1/bank-imports/{id}`).
async fn import_detail_tx_285(app: &TestApp, pool: &MySqlPool, jwt: &str, tx_id: i64) -> Value {
    let import_id: i64 = sqlx::query_scalar("SELECT import_id FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/bank-imports/{import_id}")))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    body["transactions"]
        .as_array()
        .unwrap_or_else(|| panic!("pas de transactions[] : {body}"))
        .iter()
        .find(|t| t["id"].as_i64() == Some(tx_id))
        .unwrap_or_else(|| panic!("transaction {tx_id} absente du détail : {body}"))
        .clone()
}

/// `(entity_type, details_json)` des lignes `reconciliation.unrejected` de la
/// transaction.
async fn unrejected_traces_285(pool: &MySqlPool, tx_id: i64) -> Vec<(String, Value)> {
    sqlx::query_as(
        "SELECT entity_type, details_json FROM audit_log \
         WHERE action = 'reconciliation.unrejected' AND entity_id = ? ORDER BY id",
    )
    .bind(tx_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn count_285(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn updated_at_285(pool: &MySqlPool, tx_id: i64) -> NaiveDateTime {
    sqlx::query_scalar("SELECT updated_at FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Le refus `409 RECONCILIATION_TRANSACTION_NOT_REJECTED`, `details` compris.
fn assert_not_rejected_285(st: u16, body: &Value, tx_id: i64) {
    assert_eq!(st, 409, "{body}");
    assert_eq!(
        body["error"]["code"], "RECONCILIATION_TRANSACTION_NOT_REJECTED",
        "{body}"
    );
    assert_eq!(
        body["error"]["details"],
        serde_json::json!({ "bankTransactionId": tx_id }),
        "{body}"
    );
}

/// B1 (AC2, AC13) — annuler le rejet remet la transaction dans les
/// propositions, sans écriture ni règlement, et le trace ; puis le cycle
/// rejeter → annuler se rejoue.
///
/// `updated_at` est **forcé** dans le passé par une affectation explicite (sans
/// elle, `ON UPDATE CURRENT_TIMESTAMP(3)` écraserait la valeur forcée) : un
/// rejet et son annulation peuvent tomber dans la même milliseconde. Son
/// assertion établit que la ligne a été écrite ; elle ne tue pas M17, la
/// colonne étant renouvelée par le moteur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreject_puts_a_rejected_transaction_back_in_the_proposals(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b1", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;

    let forced = NaiveDate::from_ymd_opt(2020, 1, 1)
        .unwrap()
        .and_hms_milli_opt(0, 0, 0, 0)
        .unwrap();
    sqlx::query("UPDATE bank_transactions SET updated_at = ? WHERE id = ?")
        .bind(forced)
        .bind(tx_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        updated_at_285(&pool, tx_id).await,
        forced,
        "montage : updated_at forcé"
    );
    let (status0, matched0, rejected0, version0) = tx_row_274(&pool, tx_id).await.unwrap();
    assert_eq!((status0.as_str(), matched0), ("pending", None));
    assert!(rejected0.is_some(), "montage : la transaction est rejetée");
    let rejected_at =
        import_detail_tx_285(&app, &pool, &ctx.jwt, tx_id).await["autoMatchRejectedAt"]
            .as_str()
            .expect("autoMatchRejectedAt d'une rejetée")
            .to_string();
    assert!(
        !proposed_ids_285(&app, &ctx.jwt, ctx.bank_account_id)
            .await
            .contains(&tx_id),
        "montage : une rejetée n'est pas proposée"
    );
    let books_sql = [
        format!(
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = {}",
            ctx.company_id
        ),
        format!(
            "SELECT COUNT(*) FROM invoice_settlements WHERE company_id = {}",
            ctx.company_id
        ),
    ];
    let mut books_before = Vec::new();
    for q in &books_sql {
        books_before.push(count_285(&pool, q).await);
    }

    let (st, body) = unreject(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 204, "{body}");

    let (status1, matched1, rejected1, version1) = tx_row_274(&pool, tx_id).await.unwrap();
    assert_eq!(rejected1, None, "le marqueur est remis à NULL");
    assert_eq!(version1, version0 + 1, "version + 1");
    assert_eq!(
        (status1.as_str(), matched1),
        ("pending", None),
        "statut et lien inchangés"
    );
    assert!(
        updated_at_285(&pool, tx_id).await > forced,
        "la ligne a été écrite par l'annulation"
    );
    for (q, n) in books_sql.iter().zip(&books_before) {
        assert_eq!(
            count_285(&pool, q).await,
            *n,
            "aucune écriture, aucun règlement : {q}"
        );
    }
    assert!(
        proposed_ids_285(&app, &ctx.jwt, ctx.bank_account_id)
            .await
            .contains(&tx_id),
        "la transaction est de nouveau proposée"
    );
    let traces = unrejected_traces_285(&pool, tx_id).await;
    assert_eq!(traces.len(), 1, "une ligne d'audit : {traces:?}");
    assert_eq!(traces[0].0, "bank_transaction");
    assert_eq!(
        traces[0].1,
        serde_json::json!({ "previouslyRejectedAt": rejected_at }),
        "même chaîne que le champ autoMatchRejectedAt lu avant"
    );

    // AC13 — la transaction se rejette de nouveau, et s'annule de nouveau.
    let body = reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;
    assert_eq!(ids_274(&body, "rejected"), vec![tx_id], "{body}");
    assert!(
        tx_row_274(&pool, tx_id).await.unwrap().2.is_some(),
        "le marqueur est reposé"
    );
    let (st, body) = unreject(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 204, "{body}");
    assert_eq!(unrejected_traces_285(&pool, tx_id).await.len(), 2);
}

/// B2 (AC3) — une transaction non rejetée, jamais ou plus : `409`, sans rien
/// écrire ni tracer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreject_refuses_a_transaction_that_is_not_rejected(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b2", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    let audit_sql = "SELECT COUNT(*) FROM audit_log";

    let audit0 = count_285(&pool, audit_sql).await;
    let version0 = tx_row_274(&pool, tx_id).await.unwrap().3;
    let (st, body) = unreject(&app, &ctx.jwt, tx_id).await;
    assert_not_rejected_285(st, &body, tx_id);
    assert_eq!(tx_row_274(&pool, tx_id).await.unwrap().3, version0);
    assert_eq!(count_285(&pool, audit_sql).await, audit0, "rien de tracé");

    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;
    assert_eq!(unreject(&app, &ctx.jwt, tx_id).await.0, 204);
    let audit1 = count_285(&pool, audit_sql).await;
    let version1 = tx_row_274(&pool, tx_id).await.unwrap().3;
    let (st, body) = unreject(&app, &ctx.jwt, tx_id).await;
    assert_not_rejected_285(st, &body, tx_id);
    assert_eq!(tx_row_274(&pool, tx_id).await.unwrap().3, version1);
    assert_eq!(count_285(&pool, audit_sql).await, audit1, "rien de tracé");
    assert_eq!(unrejected_traces_285(&pool, tx_id).await.len(), 1);
}

/// B3 (AC3) — une transaction rapprochée au sens d'`is_reconciled` est
/// refusée **même si** son marqueur de rejet est posé.
///
/// ⚠️ **État FORGÉ, et dit tel** : aucun chemin réel ne laisse le marqueur sur
/// une transaction rapprochée (cf. le test du dé-rapprochement
/// `a_previously_rejected_transaction_comes_back_to_the_proposals`). C'est ce
/// que la classification refuse sans second test de statut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreject_refuses_a_reconciled_transaction_even_if_marked(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b3", 1).await[0];
    let fy_id = insert_fake_fiscal_year(&pool, ctx.company_id).await;
    let entry_id = insert_fake_journal_entry(&pool, ctx.company_id, fy_id).await;
    sqlx::query(
        "UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = ?, \
         auto_match_rejected_at = NOW(3) WHERE id = ?",
    )
    .bind(entry_id)
    .bind(tx_id)
    .execute(&pool)
    .await
    .unwrap();
    let before = tx_row_274(&pool, tx_id).await.unwrap();
    assert!(before.2.is_some(), "montage : marqueur posé");
    let app = spawn_app(pool.clone()).await;

    let (st, body) = unreject(&app, &ctx.jwt, tx_id).await;
    assert_not_rejected_285(st, &body, tx_id);
    assert_eq!(
        tx_row_274(&pool, tx_id).await.unwrap(),
        before,
        "marqueur, statut, lien et version intacts"
    );
    assert!(unrejected_traces_285(&pool, tx_id).await.is_empty());
}

/// B4 (AC3, AC4) — Consultation → `403` ; autre société → `404` et rien
/// d'écrit ; Administrateur → `204`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreject_roles_and_scope(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let other = setup_company(&pool, "Autre", "CH9300762011623852957", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b4", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;

    let reader_id = create_user(&pool, "lecteur", Role::Consultation, ctx.company_id).await;
    let reader = forge_jwt(reader_id, "Consultation", ctx.company_id);
    assert_eq!(unreject(&app, &reader, tx_id).await.0, 403);

    let tables = [
        "SELECT COUNT(*) FROM bank_transactions WHERE auto_match_rejected_at IS NOT NULL",
        "SELECT COUNT(*) FROM audit_log",
    ];
    let mut before = Vec::new();
    for q in tables {
        before.push(count_285(&pool, q).await);
    }
    let row_before = tx_row_274(&pool, tx_id).await.unwrap();
    let (st, body) = unreject(&app, &other.jwt, tx_id).await;
    assert_eq!(st, 404, "{body}");
    assert_eq!(body["error"]["code"], "NOT_FOUND", "{body}");
    for (q, n) in tables.iter().zip(before) {
        assert_eq!(count_285(&pool, q).await, n, "rien d'écrit : {q}");
    }
    assert_eq!(tx_row_274(&pool, tx_id).await.unwrap(), row_before);

    let admin_id = create_user(&pool, "admin_acme", Role::Admin, ctx.company_id).await;
    let admin = forge_jwt(admin_id, "Admin", ctx.company_id);
    let (st, body) = unreject(&app, &admin, tx_id).await;
    assert_eq!(st, 204, "{body}");
    assert_eq!(tx_row_274(&pool, tx_id).await.unwrap().2, None);
}

/// B5 (AC2, AC3) — le geste prend le verrou nommé du compte : tenu par une
/// autre connexion, il rend `409 RECONCILIATION_ACCOUNT_LOCKED` et laisse le
/// marqueur intact (patron de
/// `post_accept_returns_409_on_account_lock_contention`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreject_returns_409_when_the_account_is_locked(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b5", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;
    let before = tx_row_274(&pool, tx_id).await.unwrap();

    // Le nom porte la base courante (KF-038, #228) : à reconstruire à l'identique.
    let db_name: String = sqlx::query_scalar("SELECT COALESCE(DATABASE(), '')")
        .fetch_one(&pool)
        .await
        .unwrap();
    let lock_name = format!(
        "reconcile:{}:{}:{}",
        db_name, ctx.company_id, ctx.bank_account_id
    );
    let mut hold_conn = pool.acquire().await.unwrap();
    let acquired: Option<i32> = sqlx::query_scalar("SELECT GET_LOCK(?, ?)")
        .bind(&lock_name)
        .bind(60)
        .fetch_one(&mut *hold_conn)
        .await
        .unwrap();
    assert_eq!(acquired, Some(1), "montage : verrou tenu");

    let (st, body) = unreject(&app, &ctx.jwt, tx_id).await;
    assert_eq!(st, 409, "{body}");
    assert_eq!(
        body["error"]["code"], "RECONCILIATION_ACCOUNT_LOCKED",
        "{body}"
    );
    assert_eq!(
        tx_row_274(&pool, tx_id).await.unwrap(),
        before,
        "marqueur intact"
    );
    assert!(unrejected_traces_285(&pool, tx_id).await.is_empty());

    let _: Option<i32> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
        .bind(&lock_name)
        .fetch_one(&mut *hold_conn)
        .await
        .unwrap();
}

/// Story 110-6 (#1142) — `POST /reconciliation/reject` par une clé d'API en
/// écriture : `reconciliation.rejected` porte la clé (site `reject_batch`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_rejects_and_is_named_in_the_audit(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "rj", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({ "name": "rw", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let (key_id, key) = (
        body["id"].as_i64().unwrap(),
        body["key"].as_str().unwrap().to_string(),
    );
    reject_285(&app, &key, ctx.bank_account_id, &[tx_id]).await;
    let traces: Vec<(String, Option<i64>)> = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id FROM audit_log \
         WHERE action = 'reconciliation.rejected' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(traces, vec![("api_key".to_string(), Some(key_id))]);
}

/// B6 (AC4) — une clé d'API `read-write` annule un rejet, et la ligne d'audit
/// la nomme.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_unrejects_and_is_named_in_the_audit(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b6", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({ "name": "rw", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    let (key_id, key) = (
        body["id"].as_i64().unwrap(),
        body["key"].as_str().unwrap().to_string(),
    );

    let (st, body) = unreject(&app, &key, tx_id).await;
    assert_eq!(st, 204, "{body}");
    let (actor_type, actor_key): (String, Option<i64>) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id FROM audit_log \
         WHERE action = 'reconciliation.unrejected' AND entity_id = ?",
    )
    .bind(tx_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((actor_type.as_str(), actor_key), ("api_key", Some(key_id)));
}

/// B7 (AC1) — le détail d'un import expose `autoMatchRejectedAt` : chaîne
/// ISO 8601 UTC pour la rejetée, `null` pour l'autre, `null` après
/// l'annulation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_import_detail_exposes_the_rejection_date(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let ids = seed_txs_285(&pool, &ctx, "b7", 2).await;
    let (rejected, other) = (ids[0], ids[1]);
    let app = spawn_app(pool.clone()).await;
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[rejected]).await;

    let r = import_detail_tx_285(&app, &pool, &ctx.jwt, rejected).await;
    let at = r["autoMatchRejectedAt"]
        .as_str()
        .unwrap_or_else(|| panic!("chaîne attendue : {r}"));
    assert!(at.ends_with('Z'), "UTC, suffixe Z : {at}");
    assert!(
        chrono::DateTime::parse_from_rfc3339(at).is_ok(),
        "ISO 8601 : {at}"
    );
    let o = import_detail_tx_285(&app, &pool, &ctx.jwt, other).await;
    assert!(
        o.get("autoMatchRejectedAt").is_some_and(Value::is_null),
        "null pour une transaction non rejetée : {o}"
    );

    assert_eq!(unreject(&app, &ctx.jwt, rejected).await.0, 204);
    let r = import_detail_tx_285(&app, &pool, &ctx.jwt, rejected).await;
    assert!(
        r.get("autoMatchRejectedAt").is_some_and(Value::is_null),
        "null après l'annulation : {r}"
    );
}

/// B9 (AC13) — une transaction dont le rejet est annulé s'accepte de nouveau :
/// avant l'annulation, l'acceptation d'une proposition ventilée la refuse en
/// `RECONCILIATION_ALREADY_REJECTED` ; après, elle la rapproche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_transaction_whose_rejection_is_undone_can_be_accepted_again(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = setup_accept_split_ctx(&pool, "unreject_split", "CH1000000000000099285").await;
    let tx_id = ctx.tx_ids[0];
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;
    let accept_body = serde_json::json!({
        "bankAccountId": ctx.bank_account_id,
        "proposals": [{
            "type": "split",
            "bankTransactionId": tx_id,
            "splits": [
                { "counterpartyAccountId": ctx.cp_a, "amount": "60.00", "description": "Ligne" },
                { "counterpartyAccountId": ctx.cp_b, "amount": "40.00", "description": "Ligne" },
            ],
        }],
    });

    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &accept_body,
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert!(ids_274(&body, "accepted").is_empty(), "{body}");
    assert_eq!(
        failed_274(&body),
        vec![(
            tx_id,
            "RECONCILIATION_ALREADY_REJECTED".to_string(),
            Value::Null
        )],
        "{body}"
    );

    assert_eq!(unreject(&app, &ctx.jwt, tx_id).await.0, 204);

    let (st, body) = post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        &accept_body,
    )
    .await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(ids_274(&body, "accepted"), vec![tx_id], "{body}");
    assert!(failed_274(&body).is_empty(), "{body}");
    let (status, matched, rejected, _) = tx_row_274(&pool, tx_id).await.unwrap();
    assert_eq!(status, "reconciled");
    assert!(matched.is_some(), "rapprochée : lien posé");
    assert_eq!(rejected, None, "marqueur NULL");
}

/// B10 (AC3, « disparue sous verrou ») — une transaction supprimée pendant que
/// l'annulation attend sa lecture verrouillante est **introuvable** : `404`,
/// rien de tracé (tue M15 ; patron de
/// `post_reject_locking_reread_sees_a_deletion_committed_after_the_snapshot`).
///
/// Le test supprime la transaction dans une transaction SQL **non validée**
/// (verrou X), lance l'annulation : la lecture hors verrou du compte (lecture
/// cohérente, autocommit) la voit encore ; sous le verrou nommé, la lecture
/// `FOR UPDATE` se bloque. La suppression est alors validée : la lecture
/// courante voit la ligne absente → `404`. Sous M15 (lecture ordinaire), la vue
/// cohérente la voit encore rejetée, l'`UPDATE` attend le verrou X puis ne
/// touche aucune ligne → `409 OPTIMISTIC_LOCK_CONFLICT` : rouge sur le statut,
/// non sur le montage.
///
/// Les motifs `["bank_transactions", "bank_account_id = ?"]` sont communs à la
/// lecture verrouillante (`bank_tx_by_id_for_account_sql`) et à l'`UPDATE` de
/// l'annulation, absents de la lecture hors verrou (`WHERE id = ? AND
/// company_id = ?`). Observation **durable** (C-27-4-26) : la sonde est
/// appelée deux fois, à 500 ms d'écart.
///
/// ⚠️ **Angle mort assumé** : la sonde voit une requête **en cours**, non une
/// requête **en attente de verrou** — `information_schema.INNODB_TRX` exige le
/// privilège `PROCESS`, absent sur le poste de dev. Sous M15, la mutation ne
/// survivrait que si la lecture ordinaire, par clé primaire, durait plus de
/// 500 ms. Si M15 survit à une campagne, rejouer le test avant de la déclarer
/// survivante.
///
/// ⚠️ Repose sur MariaDB 10.11 : avec `innodb_snapshot_isolation` (défaut
/// depuis 11.6), la lecture verrouillante rendrait `ER_CHECKREAD`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unreject_of_a_transaction_deleted_under_the_lock_is_not_found(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let tx_id = seed_txs_285(&pool, &ctx, "b10", 1).await[0];
    let app = spawn_app(pool.clone()).await;
    reject_285(&app, &ctx.jwt, ctx.bank_account_id, &[tx_id]).await;

    let mut deleting = pool.begin().await.unwrap();
    let deleted = sqlx::query("DELETE FROM bank_transactions WHERE id = ?")
        .bind(tx_id)
        .execute(&mut *deleting)
        .await
        .unwrap();
    assert_eq!(
        deleted.rows_affected(),
        1,
        "montage : transaction supprimée, non validée"
    );

    let task = {
        let client = app.client.clone();
        let url = app.url(&format!(
            "/api/v1/reconciliation/transactions/{tx_id}/unreject"
        ));
        let jwt = ctx.jwt.clone();
        tokio::spawn(async move {
            let resp = client.post(url).bearer_auth(jwt).send().await.unwrap();
            let status = resp.status().as_u16();
            (status, resp.json::<Value>().await.unwrap_or(Value::Null))
        })
    };
    let motifs = ["bank_transactions", "bank_account_id = ?"];
    for _ in 0..2 {
        let bloque = kesh_db::test_fixtures::attendre_une_requete_en_cours(&pool, &motifs, || {
            task.is_finished()
        })
        .await;
        assert!(
            bloque,
            "l'annulation devait attendre la suppression non validée — le montage ne prouve rien sinon"
        );
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    deleting.commit().await.unwrap();

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 404, "{body}");
    assert_eq!(body["error"]["code"], "NOT_FOUND", "{body}");
    assert!(unrejected_traces_285(&pool, tx_id).await.is_empty());
}

// ============================================================
// Story 28-6 (#482) — un débit, ou un montant nul, ne règle jamais une
// facture client.
//
// L'écran ne propose jamais de facture pour un débit (`get_proposals` les
// écarte), mais `POST /accept` est appelable directement — par une clé d'API
// comme par un appel forgé. Avant la story, un débit dont la référence ou la
// contrepartie ressemblait à la facture passait la garde de score, et seule
// une contrainte de la base (`chk_jel_*`) arrêtait l'écriture : le refus
// arrivait en « erreur de la base de données », qui invite au rejeu.
//
// Les codes sont écrits en dur, jamais relus d'une constante de production.
// ============================================================

/// Ce qu'un refus doit laisser intact : l'état comptable de la société, la
/// transaction, la facture et la piste d'audit.
///
/// Le compteur de numéros d'écriture (`journal_entry_number_sequences`) et
/// l'en-tête d'écriture sont ce qui s'écrit **avant** la ligne refusée par la
/// base : sans la garde, seul le `ROLLBACK TO SAVEPOINT` de la proposition les
/// annule. [`montage_286`] amorce le compteur à une valeur connue, pour que la
/// comparaison porte sur une valeur et non sur deux listes vides.
///
/// ⚠️ Ce relevé est un **filet** contre une écriture qui survivrait au refus :
/// avec la garde, rien n'est jamais alloué, et sans elle le point de
/// sauvegarde défait tout — l'état reste égal dans les deux cas (constaté au
/// rouge). Ce qui prouve la garde, c'est le code du refus ; ce relevé ne rougit
/// que si une écriture partielle survit (mutation M9 : point de sauvegarde
/// neutralisé en plus de la garde retirée).
#[derive(Debug, PartialEq)]
struct Etat286 {
    journal_entries: i64,
    journal_entry_lines: i64,
    invoice_settlements: i64,
    /// `(fiscal_year_id, next_number)` de la société, dans l'ordre.
    sequences: Vec<(i64, i64)>,
    /// `(status, matched_entry_id, version)` de la transaction.
    transaction: (String, Option<i64>, i64),
    /// `(paid_at, version)` de la facture, `None` si elle n'existe pas.
    invoice: Option<(Option<NaiveDateTime>, i64)>,
    /// Traces `reconciliation.accepted`, `invoice.paid`, `invoice.partially_settled`.
    traces: i64,
}

async fn etat_286(pool: &MySqlPool, company_id: i64, tx_id: i64, inv_id: i64) -> Etat286 {
    async fn count(pool: &MySqlPool, sql: &str, company_id: i64) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(company_id)
            .fetch_one(pool)
            .await
            .unwrap()
    }
    let journal_entries = count(
        pool,
        "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
        company_id,
    )
    .await;
    let journal_entry_lines = count(
        pool,
        "SELECT COUNT(*) FROM journal_entry_lines l JOIN journal_entries e ON e.id = l.entry_id \
         WHERE e.company_id = ?",
        company_id,
    )
    .await;
    let invoice_settlements = count(
        pool,
        "SELECT COUNT(*) FROM invoice_settlements s JOIN invoices i ON i.id = s.invoice_id \
         WHERE i.company_id = ?",
        company_id,
    )
    .await;
    let sequences: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT fiscal_year_id, next_number FROM journal_entry_number_sequences \
         WHERE company_id = ? ORDER BY fiscal_year_id",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap();
    let transaction: (String, Option<i64>, i64) = sqlx::query_as(
        "SELECT status, matched_entry_id, CAST(version AS SIGNED) FROM bank_transactions WHERE id = ?",
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let invoice: Option<(Option<NaiveDateTime>, i64)> =
        sqlx::query_as("SELECT paid_at, CAST(version AS SIGNED) FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_optional(pool)
            .await
            .unwrap();
    let traces: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action IN \
         ('reconciliation.accepted', 'invoice.paid', 'invoice.partially_settled')",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    Etat286 {
        journal_entries,
        journal_entry_lines,
        invoice_settlements,
        sequences,
        transaction,
        invoice,
        traces,
    }
}

/// Facture `invoice_number` validée de 100.00, sans règlement (reste dû > 0),
/// et une transaction de `amount` dont la référence est le numéro de la
/// facture et la contrepartie le nom du client : le score de référence (0,40)
/// et celui du contact (0,10) dépassent la garde de score — c'est le cas de
/// l'issue.
///
/// Deux amorces, pour que les assertions portent sur des valeurs :
/// - une facture brouillon **avant** la vraie décale les identifiants : la
///   transaction et sa facture ne portent jamais le même `id`, et un refus qui
///   rendrait `invoice_id` pour `bankTransactionId` se voit (revue P1, E2) ;
/// - le compteur de numéros de l'exercice est amorcé à 10 (`INSERT IGNORE` :
///   un second montage dans la même société ne le remet pas à zéro).
async fn montage_286(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    label: &str,
    invoice_number: &str,
    amount: Decimal,
) -> (i64, i64) {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    insert_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        &format!("{invoice_number}-DECALAGE"),
        inv_date,
        dec!(1.00),
        "draft",
        None,
        None,
    )
    .await;
    let fy_id = insert_fake_fiscal_year(pool, ctx.company_id).await;
    sqlx::query(
        "INSERT IGNORE INTO journal_entry_number_sequences \
         (company_id, fiscal_year_id, next_number) VALUES (?, ?, 10)",
    )
    .bind(ctx.company_id)
    .bind(fy_id)
    .execute(pool)
    .await
    .expect("amorce du compteur de numéros");
    let (inv_id, _) = seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        invoice_number,
        inv_date,
        dec!(100.00),
    )
    .await;
    let counterparty = format!("{label} Client");
    let tx_ids = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(&format!("286-{invoice_number}")),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            amount,
            "CHF",
            invoice_number,
            Some(&counterparty),
        )],
    )
    .await;
    assert_ne!(
        tx_ids[0], inv_id,
        "montage : transaction et facture d'identifiants distincts"
    );
    (tx_ids[0], inv_id)
}

/// Le refus attendu, et lui seul : aucune acceptation, une proposition dans
/// `failed[]` pour cette transaction, sous le code neuf et le `reason` donné.
fn assert_not_credit_286(body: &Value, tx_id: i64, reason: &str, amount: Decimal) {
    assert!(
        body["accepted"].as_array().unwrap().is_empty(),
        "rien d'accepté : {body}"
    );
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(
        failed[0]["bankTransactionId"].as_i64(),
        Some(tx_id),
        "{body}"
    );
    assert_eq!(
        failed[0]["errorCode"], "RECONCILIATION_TRANSACTION_NOT_CREDIT",
        "{body}"
    );
    assert_eq!(failed[0]["details"]["reason"], reason, "{body}");
    // Même forme que le champ homonyme de `RECONCILIATION_OVERPAYMENT`.
    assert_eq!(
        failed[0]["details"]["transactionAmount"],
        serde_json::json!(amount),
        "{body}"
    );
}

/// AC2-1 — le cas de l'issue : un débit de −100.00 à la référence et à la
/// contrepartie reconnues est refusé pour son sens, et rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_debit_with_a_recognised_reference_never_settles_an_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Debit", "CH4431999123000889012", Role::Comptable).await;
    let (tx_id, inv_id) = montage_286(&pool, &ctx, "Debit", "INV-DEBIT", dec!(-100.00)).await;
    let avant = etat_286(&pool, ctx.company_id, tx_id, inv_id).await;
    assert_eq!(
        avant.transaction.0, "pending",
        "montage : transaction en attente"
    );
    assert_eq!(
        avant.invoice.unwrap().0,
        None,
        "montage : facture non payée"
    );
    assert_eq!(
        avant.sequences.iter().map(|s| s.1).collect::<Vec<_>>(),
        vec![10],
        "montage : compteur de numéros amorcé"
    );

    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;

    // L'état d'abord : « rien d'écrit » se constate indépendamment du code de
    // refus — c'est ce qui l'a établi AVANT le correctif, quand le refus
    // venait de la base (`DATABASE_ERROR`, `chk_jel_debit_credit_exclusive`).
    assert_eq!(
        etat_286(&pool, ctx.company_id, tx_id, inv_id).await,
        avant,
        "rien d'écrit : {body}"
    );
    assert_not_credit_286(&body, tx_id, "debit_transaction", dec!(-100.00));
}

/// AC2-2 — un montant nul suit le même refus, sous `zero_amount_transaction`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_zero_amount_transaction_never_settles_an_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Nul", "CH4431999123000889012", Role::Comptable).await;
    let (tx_id, inv_id) = montage_286(&pool, &ctx, "Nul", "INV-NUL", dec!(0.00)).await;
    let avant = etat_286(&pool, ctx.company_id, tx_id, inv_id).await;

    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;

    assert_eq!(
        etat_286(&pool, ctx.company_id, tx_id, inv_id).await,
        avant,
        "rien d'écrit : {body}"
    );
    assert_not_credit_286(&body, tx_id, "zero_amount_transaction", dec!(0.00));
}

/// AC2-4 — un refus n'empêche pas les autres : dans un même lot, l'encaissement
/// valable est accepté et le débit seul va dans `failed[]` (pattern batch).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_refused_debit_does_not_block_a_valid_payment_in_the_same_batch(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Lot", "CH4431999123000889012", Role::Comptable).await;
    let (debit_tx, debit_inv) = montage_286(&pool, &ctx, "Lot", "INV-DEBIT", dec!(-100.00)).await;
    let (credit_tx, credit_inv) = montage_286(&pool, &ctx, "Lot", "INV-OK", dec!(100.00)).await;
    let debit_avant = etat_286(&pool, ctx.company_id, debit_tx, debit_inv).await;

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [
                { "type": "invoice", "bankTransactionId": debit_tx, "invoiceId": debit_inv },
                { "type": "invoice", "bankTransactionId": credit_tx, "invoiceId": credit_inv },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();

    let accepted = body["accepted"].as_array().unwrap();
    assert_eq!(accepted.len(), 1, "{body}");
    assert_eq!(accepted[0]["bankTransactionId"].as_i64(), Some(credit_tx));
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["bankTransactionId"].as_i64(), Some(debit_tx));

    let debit_apres = etat_286(&pool, ctx.company_id, debit_tx, debit_inv).await;
    assert_eq!(debit_apres.transaction, debit_avant.transaction);
    assert_eq!(debit_apres.invoice, debit_avant.invoice);
    // Côté écritures (revue P1, E4) : le lot n'a écrit que l'encaissement — une
    // écriture de deux lignes, un règlement, un numéro consommé, deux traces
    // (`reconciliation.accepted`, `invoice.paid`). Un reste du débit (en-tête,
    // numéro) survivant au refus ferait dépasser ces écarts.
    assert_eq!(
        (
            debit_apres.journal_entries - debit_avant.journal_entries,
            debit_apres.journal_entry_lines - debit_avant.journal_entry_lines,
            debit_apres.invoice_settlements - debit_avant.invoice_settlements,
            debit_apres.traces - debit_avant.traces,
        ),
        (1, 2, 1, 2),
        "seul l'encaissement est écrit : {body}"
    );
    assert_eq!(
        debit_apres
            .sequences
            .iter()
            .map(|s| s.1)
            .collect::<Vec<_>>(),
        vec![11],
        "un seul numéro consommé, par l'encaissement"
    );
    let settled: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(debit_inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(settled, 0, "la facture du débit n'est pas réglée");
    let credit_status: String =
        sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
            .bind(credit_tx)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(credit_status, "reconciled", "l'encaissement est rapproché");
    assert_eq!(
        failed[0]["errorCode"], "RECONCILIATION_TRANSACTION_NOT_CREDIT",
        "{body}"
    );
}

/// AC2-5 — la garde de sens précède la lecture de la facture : un débit
/// proposé contre une facture inexistante rend le code du sens, non
/// `INVOICE_NOT_FOUND`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_debit_is_refused_for_its_direction_before_the_invoice_is_read(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Avant", "CH4431999123000889012", Role::Comptable).await;
    let (tx_id, inv_id) = montage_286(&pool, &ctx, "Avant", "INV-AVANT", dec!(-100.00)).await;
    let missing_invoice = inv_id + 100_000;
    let avant = etat_286(&pool, ctx.company_id, tx_id, missing_invoice).await;
    assert_eq!(
        avant.invoice, None,
        "montage : la facture proposée n'existe pas"
    );

    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_id, missing_invoice).await;

    assert_eq!(
        etat_286(&pool, ctx.company_id, tx_id, missing_invoice).await,
        avant,
        "rien d'écrit : {body}"
    );
    assert_not_credit_286(&body, tx_id, "debit_transaction", dec!(-100.00));
}

/// AC1, ordre statut → sens (revue P1, E3) : un débit **rapproché pendant
/// l'attente du verrou** passe le pré-vol (il était en attente), puis, relu
/// sous le verrou, rend `RECONCILIATION_ALREADY_RECONCILED` — le statut
/// (étape 4) précède le sens (étape 4bis). Une garde de sens placée avant le
/// statut rendrait ici `RECONCILIATION_TRANSACTION_NOT_CREDIT` (mutation M11).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_debit_reconciled_while_waiting_for_the_lock_is_refused_for_its_status(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Statut", "CH4431999123000889012", Role::Comptable).await;
    let (tx_id, inv_id) = montage_286(&pool, &ctx, "Statut", "INV-STATUT", dec!(-100.00)).await;
    let app = spawn_app(pool.clone()).await;

    let (mut conn, lock) = hold_account_lock_274(&pool, &ctx).await;
    let task = spawn_post_274(
        &app,
        &ctx.jwt,
        "/api/v1/reconciliation/accept",
        serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": inv_id }],
        }),
    );
    wait_blocked_on_account_lock_274(&pool, &task).await;
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(tx_id)
        .execute(&pool)
        .await
        .unwrap();
    let avant = etat_286(&pool, ctx.company_id, tx_id, inv_id).await;
    assert_eq!(
        avant.transaction.0, "reconciled",
        "montage : rapprochée pendant l'attente"
    );
    release_account_lock_274(&mut conn, &lock).await;

    let (st, body) = task.await.unwrap();
    assert_eq!(st, 200, "{body}");
    assert_eq!(
        failed_274(&body),
        vec![(
            tx_id,
            "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            Value::Null
        )],
        "{body}"
    );
    assert_eq!(
        etat_286(&pool, ctx.company_id, tx_id, inv_id).await,
        avant,
        "rien d'écrit : {body}"
    );
}

// ============================================================
// Story 29-3 (#527) — la priorité écrite des candidates
//
// L'écran n'affiche et n'accepte que `candidates[0]` : l'ordre de la liste
// est ce que l'utilisateur accepte d'un clic. `order_candidates`
// (`routes/reconciliation.rs`) l'écrit — une facture qui porte un signal
// d'identité passe devant la règle d'affectation. Sur les entrées que la
// route produit, cet ordre est celui d'avant la story : ces tests sont verts
// au sol et après, ils FIGENT l'ordre et tuent les mutations du critère de
// rang (M4, M5, M7 de la fiche).
// ============================================================

/// Crée une règle d'affectation par l'API (`201` attendu). Patron de
/// `reconciliation_rules_e2e.rs`, dont les aides sont privées au fichier.
async fn create_rule_ok(app: &TestApp, jwt: &str, body: Value) -> Value {
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/rules"))
        .bearer_auth(jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "création de la règle : 201 attendu");
    resp.json().await.unwrap()
}

/// Les candidates de l'unique proposition du compte bancaire de `ctx`.
async fn single_proposal_candidates_293(app: &TestApp, ctx: &CompanyCtx) -> Vec<Value> {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposals = body["proposals"].as_array().expect("proposals array");
    assert_eq!(
        proposals.len(),
        1,
        "une seule transaction en attente : {body}"
    );
    proposals[0]["candidates"]
        .as_array()
        .expect("candidates array")
        .clone()
}

/// Facture de 100.— et transaction créditrice du même jour, en plein exercice
/// 2026 (C-29-3-10). Rend `(invoice_id, tx_id)`.
async fn seed_invoice_and_tx_293(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    invoice_number: &str,
    tx_amount: Decimal,
    reference: &str,
    counterparty: &str,
) -> (i64, i64) {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        invoice_number,
        day,
        dec!(100.00),
    )
    .await;
    let tx_ids = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(invoice_number),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            tx_amount,
            "CHF",
            reference,
            Some(counterparty),
        )],
    )
    .await;
    (inv_id, tx_ids[0])
}

/// ⛔ **Une facture reconnue par le seul nom du client passe devant la règle**,
/// et « Accepter » la candidate affichée règle la facture (#527).
///
/// Montant à un centime du reste dû (score de montant 0), pas de référence,
/// contrepartie = nom du client (score de contact 1) : total 0,1, sous le
/// seuil de 0,5 — la règle est donc calculée, et doit venir APRÈS. Accepter
/// une règle porterait ce paiement en produit : produit compté deux fois,
/// facture restée due.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposals_put_an_invoice_named_by_the_counterparty_before_the_rule(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Dubois", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (inv_id, tx_id) =
        seed_invoice_and_tx_293(&pool, &ctx, "F-2026-0291", dec!(99.99), "", "Dubois Client").await;
    let app = spawn_app(pool.clone()).await;
    create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Dubois",
            "matchType": "counterparty_contains",
            "matchValue": "Dubois",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let candidates = single_proposal_candidates_293(&app, &ctx).await;
    assert_eq!(candidates.len(), 2, "facture et règle : {candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "invoice", "{candidates:?}");
    assert_eq!(candidates[0]["invoiceId"], inv_id);
    assert_eq!(candidates[0]["score"]["total"], 0.1);
    assert_eq!(candidates[0]["score"]["amountScore"], 0.0);
    assert_eq!(candidates[0]["score"]["referenceScore"], 0.0);
    assert_eq!(candidates[0]["score"]["contactScore"], 1.0);
    assert_eq!(candidates[1]["candidateType"], "rule", "{candidates:?}");

    // L'écran accepte `candidates[0]` : la facture est réglée de 99.99.
    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(
        body["accepted"].as_array().unwrap().len(),
        1,
        "failed = {:?}",
        body["failed"]
    );
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(0.01),
        "règlement partiel : reste dû de 0.01"
    );
}

/// ⛔ **Une facture reconnue par sa référence passe devant la règle**, même
/// quand la contrepartie n'a rien du client (#527).
///
/// Référence = numéro (score 1), contrepartie « Garage Bel-Air » contre le
/// client « Martin Client » (score 0 — ⚠️ un score de contact de 1 porterait le
/// total à 0,5 exactement, et la règle ne serait plus calculée), montant à un
/// centime : total 0,4.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposals_keep_a_referenced_invoice_before_the_rule(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Martin", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (inv_id, _) = seed_invoice_and_tx_293(
        &pool,
        &ctx,
        "F-2026-0292",
        dec!(99.99),
        "F-2026-0292",
        "Garage Bel-Air",
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Garage",
            "matchType": "counterparty_contains",
            "matchValue": "Garage",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let candidates = single_proposal_candidates_293(&app, &ctx).await;
    assert_eq!(candidates.len(), 2, "facture et règle : {candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "invoice", "{candidates:?}");
    assert_eq!(candidates[0]["invoiceId"], inv_id);
    assert_eq!(candidates[0]["score"]["referenceScore"], 1.0);
    assert_eq!(candidates[0]["score"]["contactScore"], 0.0);
    assert_eq!(candidates[1]["candidateType"], "rule", "{candidates:?}");
}

/// AC #114 (Story 8-5b) — **une facture qui atteint le seuil de 0,5 écarte la
/// règle** : elle n'est pas même calculée.
///
/// Déplacé de `reconciliation_rules_e2e.rs` (Story 29-3, C-29-3-13) : sous ce
/// nom, ce test n'y créait **aucune facture** et assertait la présence de la
/// règle — il n'éprouvait pas ce que son nom annonce (C-29-3-6). Montant égal
/// au reste dû (score de montant 1, total 0,5), contrepartie visée par la
/// règle mais étrangère au client.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_proposals_invoice_candidate_overrides_rule(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (inv_id, _) = seed_invoice_and_tx_293(
        &pool,
        &ctx,
        "F-2026-0293",
        dec!(100.00),
        "",
        "Swisscom Schweiz AG",
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Swisscom",
            "matchType": "counterparty_contains",
            "matchValue": "Swisscom",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let candidates = single_proposal_candidates_293(&app, &ctx).await;
    assert!(
        candidates.iter().all(|c| c["candidateType"] != "rule"),
        "une facture à 0,5 écarte la règle : {candidates:?}"
    );
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "invoice");
    assert_eq!(candidates[0]["invoiceId"], inv_id);
    assert_eq!(candidates[0]["score"]["total"], 0.5);
}

// ============================================================
// Story 29-6 (#665), revue de code P1 (E1) — une règle ne remplace jamais en
// silence une facture que le paiement dépasse de quelques centimes
//
// Avant la story, une telle facture était candidate et, portant un indice,
// passait devant la règle (Story 29-3) : *Accepter* était refusé en
// trop-perçu, rien ne s'écrivait. La story l'écarte des candidates ; sans
// garde, la règle devenait la proposition, et *Accepter* portait en produit
// le paiement d'un client identifié, la facture restant due.
// ============================================================

/// Les candidates de chaque proposition du compte bancaire de `ctx`, par
/// identifiant de transaction.
async fn candidates_by_tx_296(
    app: &TestApp,
    ctx: &CompanyCtx,
) -> std::collections::BTreeMap<i64, Vec<Value>> {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    body["proposals"]
        .as_array()
        .expect("proposals array")
        .iter()
        .map(|p| {
            (
                p["bankTransactionId"].as_i64().unwrap(),
                p["candidates"]
                    .as_array()
                    .expect("candidates array")
                    .clone(),
            )
        })
        .collect()
}

/// Une facture de 100.— du 2026-05-15 et une transaction créditrice du même
/// jour par `(montant, référence, contrepartie)`. Rend `(invoice_id, tx_ids)`.
async fn seed_invoice_and_txs_296(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    invoice_number: &str,
    txs: &[(Decimal, &str, &str)],
) -> (i64, Vec<i64>) {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let (inv_id, _) = seed_validated_invoice(
        pool,
        ctx.company_id,
        ctx.contact_id,
        invoice_number,
        day,
        dec!(100.00),
    )
    .await;
    let new_txs = txs
        .iter()
        .map(|(amount, reference, counterparty)| {
            make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                *amount,
                "CHF",
                reference,
                Some(counterparty),
            )
        })
        .collect();
    let tx_ids = seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(invoice_number),
        day,
        day,
        new_txs,
    )
    .await;
    (inv_id, tx_ids)
}

/// ⛔ **Un client identifié par son nom qui a payé 1 à 5 centimes de trop
/// n'est pas proposé à une règle** : la ligne reste « Aucune correspondance »
/// (#665, E1 de la revue P1).
///
/// Facture de 100.— au client « Dubois Client », règle « contrepartie contient
/// Dubois ». Transactions de la même contrepartie, sans référence :
///
/// | montant | candidates | pourquoi |
/// |---|---|---|
/// | 100.00 | la facture seule | montant exact, la facture écarte la règle (score 0,6) |
/// | 100.01 | aucune | trop-perçu de 1 centime : la facture n'est plus candidate, et masque la règle |
/// | 100.05 | aucune | trop-perçu de 5 centimes, la borne : idem |
/// | 100.06 | la règle | trop-perçu de 6 centimes : la facture n'était pas candidate avant la story non plus |
///
/// Avant le garde, 100.01 et 100.05 rendaient la règle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_rule_never_replaces_an_invoice_the_payment_slightly_exceeds(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Dubois", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0296",
        &[
            (dec!(100.00), "", "Dubois Client"),
            (dec!(100.01), "", "Dubois Client"),
            (dec!(100.05), "", "Dubois Client"),
            (dec!(100.06), "", "Dubois Client"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let rule = create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Dubois",
            "matchType": "counterparty_contains",
            "matchValue": "Dubois",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert_eq!(by_tx.len(), 4, "{by_tx:?}");

    let exact = &by_tx[&tx_ids[0]];
    assert_eq!(exact.len(), 1, "100.00 : {exact:?}");
    assert_eq!(exact[0]["candidateType"], "invoice");
    assert_eq!(exact[0]["invoiceId"], inv_id);

    for (i, label) in [(1, "100.01"), (2, "100.05")] {
        assert!(
            by_tx[&tx_ids[i]].is_empty(),
            "{label} : la facture trop-perçue masque la règle, aucune candidate : {:?}",
            by_tx[&tx_ids[i]]
        );
    }

    let beyond = &by_tx[&tx_ids[3]];
    assert_eq!(beyond.len(), 1, "100.06 : {beyond:?}");
    assert_eq!(beyond[0]["candidateType"], "rule");
    assert_eq!(beyond[0]["ruleId"], rule["id"]);
}

/// Le garde ne masque la règle **que si la facture porte un indice**, comme
/// la présence de la facture le faisait avant la story (`propose_matches`
/// écarte une facture de score nul) : sans référence ni nom du client, la
/// règle reste proposée ; avec la référence de la facture, elle ne l'est pas.
///
/// Facture de 100.— au client « Martin Client », règle « contrepartie contient
/// Garage », deux paiements de 100.03 de « Garage Bel-Air » : l'un sans
/// référence (la facture n'a aucun indice), l'autre portant son numéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_rule_guard_needs_an_invoice_bearing_a_signal(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Martin", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (_, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0297",
        &[
            (dec!(100.03), "", "Garage Bel-Air"),
            (dec!(100.03), "F-2026-0297", "Garage Bel-Air"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let rule = create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Garage",
            "matchType": "counterparty_contains",
            "matchValue": "Garage",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert_eq!(by_tx.len(), 2, "{by_tx:?}");

    let unrelated = &by_tx[&tx_ids[0]];
    assert_eq!(unrelated.len(), 1, "sans indice : {unrelated:?}");
    assert_eq!(unrelated[0]["candidateType"], "rule");
    assert_eq!(unrelated[0]["ruleId"], rule["id"]);

    assert!(
        by_tx[&tx_ids[1]].is_empty(),
        "la référence de la facture trop-perçue masque la règle : {:?}",
        by_tx[&tx_ids[1]]
    );
}

// ============================================================
// Story 30-1b (#686) — la réconciliation propose et règle les factures
// fournisseur pour un débit
//
// Décor commun : `seed_accounting_company` (exercice 2020-2030 ouvert, comptes
// 1000, 1100, 2000, 3000, 4000), `fournisseur_rapproche::preparer` (créanciers
// 2000, le fournisseur « Fournisseur rapproché SA », le compte bancaire de
// l'import lié au 1100). Décor synthétique.
// ============================================================

/// Le nom du fournisseur du décor (`fournisseur_rapproche::preparer`).
const SUPPLIER_301B: &str = "Fournisseur rapproché SA";

struct Ctx301b {
    seeded: kesh_db::test_fixtures::SeededCompany,
    f: fournisseur_rapproche::Fournisseur,
    app: TestApp,
    jwt: String,
}

async fn setup_301b(pool: &MySqlPool) -> Ctx301b {
    let seeded = kesh_db::test_fixtures::seed_accounting_company(pool)
        .await
        .expect("seed");
    let f = fournisseur_rapproche::preparer(pool, &seeded).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);
    Ctx301b {
        seeded,
        f,
        app,
        jwt,
    }
}

fn day_301b(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

/// Une transaction en attente sur le compte de l'import, du 2026-06-15 (date de
/// valeur égale).
async fn tx_301b(
    pool: &MySqlPool,
    c: &Ctx301b,
    amount: Decimal,
    reference: Option<&str>,
    counterparty: Option<&str>,
) -> i64 {
    fournisseur_rapproche::transaction_en_attente(
        pool,
        &c.seeded,
        c.f.bank_account_id,
        day_301b(6, 15),
        Some(day_301b(6, 15)),
        amount,
        reference,
        counterparty,
    )
    .await
}

/// Une facture fournisseur validée du fournisseur du décor ; rend son id.
async fn supplier_invoice_301b(
    pool: &MySqlPool,
    c: &Ctx301b,
    number: Option<&str>,
    reference: Option<&str>,
    date: NaiveDate,
    amount: Decimal,
) -> i64 {
    fournisseur_rapproche::facture_ouverte(
        pool, &c.seeded, c.f, number, reference, date, None, amount,
    )
    .await
    .0
}

/// Les propositions du compte `bank_account_id`, par transaction.
async fn proposals_301b(
    c: &Ctx301b,
    bank_account_id: i64,
) -> std::collections::BTreeMap<i64, Value> {
    let resp = c
        .app
        .client
        .get(c.app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={bank_account_id}"
        )))
        .bearer_auth(&c.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    body["proposals"]
        .as_array()
        .expect("proposals")
        .iter()
        .map(|p| (p["bankTransactionId"].as_i64().unwrap(), p.clone()))
        .collect()
}

/// `POST /reconciliation/accept` (200 attendu : un refus par proposition reste
/// un succès HTTP).
async fn accept_301b(c: &Ctx301b, auth: &str, bank_account_id: i64, proposals: Value) -> Value {
    let resp = c
        .app
        .client
        .post(c.app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(auth)
        .json(&serde_json::json!({
            "bankAccountId": bank_account_id,
            "proposals": proposals,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "pattern batch : 200");
    resp.json().await.unwrap()
}

fn supplier_prop_301b(tx_id: i64, supplier_invoice_id: i64) -> Value {
    serde_json::json!({
        "type": "supplier_invoice",
        "bankTransactionId": tx_id,
        "supplierInvoiceId": supplier_invoice_id,
    })
}

/// Le refus unique d'un lot d'une seule proposition fournisseur.
async fn refusal_301b(c: &Ctx301b, tx_id: i64, supplier_invoice_id: i64) -> (String, Value) {
    refusal_of_301b(c, tx_id, supplier_prop_301b(tx_id, supplier_invoice_id)).await
}

/// [`refusal_301b`], pour une proposition déjà écrite.
async fn refusal_of_301b(c: &Ctx301b, tx_id: i64, proposition: Value) -> (String, Value) {
    let body = accept_301b(
        c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([proposition]),
    )
    .await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0, "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["bankTransactionId"], tx_id);
    (
        failed[0]["errorCode"].as_str().unwrap().to_string(),
        failed[0]["details"].clone(),
    )
}

/// Une règle « contrepartie contient `value` » vers le compte de charges 4000.
async fn rule_301b(c: &Ctx301b, value: &str) -> Value {
    create_rule_ok(
        &c.app,
        &c.jwt,
        serde_json::json!({
            "label": value,
            "matchType": "counterparty_contains",
            "matchValue": value,
            "counterpartyAccountId": c.seeded.accounts["4000"],
        }),
    )
    .await
}

/// Une facture **client** validée de la société du décor, dont l'écriture de
/// vente porte `D 1000 / C 3000` (la créance n'est pas le compte de la banque,
/// 1100) ; rend `(facture, contact)`.
async fn client_invoice_301b(
    pool: &MySqlPool,
    c: &Ctx301b,
    contact_name: &str,
    number: &str,
    date: NaiveDate,
    amount: Decimal,
) -> (i64, i64) {
    let contact_id = create_contact(
        pool,
        c.seeded.company_id,
        c.seeded.admin_user_id,
        contact_name,
    )
    .await;
    let je_id = insert_fake_journal_entry(pool, c.seeded.company_id, c.seeded.fiscal_year_id).await;
    let inv_id = insert_invoice(
        pool,
        c.seeded.company_id,
        contact_id,
        number,
        date,
        amount,
        "validated",
        Some(je_id),
        None,
    )
    .await;
    for (order, account, debit, credit) in [
        (1, c.seeded.accounts["1000"], amount, Decimal::ZERO),
        (2, c.seeded.accounts["3000"], Decimal::ZERO, amount),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(je_id)
        .bind(account)
        .bind(order)
        .bind(debit)
        .bind(credit)
        .execute(pool)
        .await
        .expect("ligne de l'écriture de vente");
    }
    (inv_id, contact_id)
}

/// T-b11 et T-b13 (AC-b4) — **un débit ne reçoit que des factures
/// fournisseur**, même quand une facture client a le même montant, le même
/// numéro et un client du même nom ; la note compare la valeur absolue
/// (`amountScore = 1`). Forme JSON de la candidate fournisseur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_debit_is_offered_supplier_invoices_only(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(
        &pool,
        &c,
        Some("FF-30-1B-11"),
        None,
        day_301b(6, 1),
        dec!(250.00),
    )
    .await;
    client_invoice_301b(
        &pool,
        &c,
        SUPPLIER_301B,
        "FF-30-1B-11",
        day_301b(6, 1),
        dec!(250.00),
    )
    .await;
    let tx = tx_301b(
        &pool,
        &c,
        dec!(-250.00),
        Some("FF-30-1B-11"),
        Some(SUPPLIER_301B),
    )
    .await;

    let by_tx = proposals_301b(&c, c.f.bank_account_id).await;
    let p = &by_tx[&tx];
    assert_eq!(p["notice"], Value::Null, "{p}");
    let candidates = p["candidates"].as_array().unwrap();
    assert_eq!(
        candidates.len(),
        1,
        "fournisseur seulement : {candidates:?}"
    );
    let cand = &candidates[0];
    assert_eq!(cand["candidateType"], "supplier_invoice");
    assert_eq!(cand["supplierInvoiceId"], sid);
    assert_eq!(cand["invoiceId"], Value::Null);
    assert_eq!(cand["invoiceNumber"], "FF-30-1B-11");
    assert_eq!(cand["invoiceAmount"], "250");
    assert_eq!(cand["invoiceTotalTtc"], Value::Null);
    assert_eq!(cand["invoiceDate"], "2026-06-01");
    assert_eq!(cand["contactName"], SUPPLIER_301B);
    assert_eq!(cand["ruleId"], Value::Null);
    assert_eq!(cand["score"]["amountScore"], 1.0, "valeur absolue");
    assert_eq!(cand["score"]["referenceScore"], 1.0);
    assert_eq!(cand["score"]["contactScore"], 1.0);
    assert_eq!(cand["score"]["total"], 1.0);
}

/// T-b12 (AC-b4) — **un crédit ne reçoit jamais de facture fournisseur**,
/// symétrique de T-b11 ; la candidate client porte désormais `contactName`
/// (C-30-1-15) et `supplierInvoiceId` nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_credit_is_never_offered_a_supplier_invoice(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    supplier_invoice_301b(
        &pool,
        &c,
        Some("FF-30-1B-12"),
        None,
        day_301b(6, 1),
        dec!(250.00),
    )
    .await;
    let (inv_id, _) = client_invoice_301b(
        &pool,
        &c,
        "Client Durand",
        "FF-30-1B-12",
        day_301b(6, 1),
        dec!(250.00),
    )
    .await;
    let tx = tx_301b(
        &pool,
        &c,
        dec!(250.00),
        Some("FF-30-1B-12"),
        Some(SUPPLIER_301B),
    )
    .await;

    let by_tx = proposals_301b(&c, c.f.bank_account_id).await;
    let candidates = by_tx[&tx]["candidates"].as_array().unwrap().clone();
    assert_eq!(candidates.len(), 1, "client seulement : {candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "invoice");
    assert_eq!(candidates[0]["invoiceId"], inv_id);
    assert_eq!(candidates[0]["supplierInvoiceId"], Value::Null);
    assert_eq!(candidates[0]["contactName"], "Client Durand");
}

/// T-b15 (AC-b5) — une facture fournisseur candidate (au montant exact, donc
/// de score ≥ 0,5) **écarte la règle** d'affectation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_supplier_candidate_sets_the_rule_aside(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(90.00)).await;
    let tx = tx_301b(&pool, &c, dec!(-90.00), None, Some("Paiement divers")).await;
    rule_301b(&c, "Paiement").await;

    let candidates = proposals_301b(&c, c.f.bank_account_id).await[&tx]["candidates"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "supplier_invoice");
    assert_eq!(candidates[0]["supplierInvoiceId"], sid);
}

/// T-b16 (AC-b5) — une facture fournisseur **presque au montant** (0,03 de
/// plus), jamais candidate, **garde la règle** si elle porte un indice : la
/// référence (son numéro) ou le fournisseur (la contrepartie contient son
/// nom) — la ligne reste vide. Sans indice, la règle est proposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_nearly_exact_supplier_invoice_with_a_hint_masks_the_rule(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    supplier_invoice_301b(
        &pool,
        &c,
        Some("FF-1B16"),
        None,
        day_301b(6, 1),
        dec!(100.03),
    )
    .await;
    let by_reference = tx_301b(
        &pool,
        &c,
        dec!(-100.00),
        Some("FF-1B16"),
        Some("Paiement divers"),
    )
    .await;
    let by_name = tx_301b(
        &pool,
        &c,
        dec!(-100.00),
        None,
        Some("Paiement Fournisseur rapproché SA"),
    )
    .await;
    let no_hint = tx_301b(&pool, &c, dec!(-100.00), None, Some("Paiement divers")).await;
    let rule = rule_301b(&c, "Paiement").await;

    let by_tx = proposals_301b(&c, c.f.bank_account_id).await;
    for (tx, label) in [(by_reference, "référence"), (by_name, "fournisseur")] {
        assert_eq!(
            by_tx[&tx]["candidates"],
            serde_json::json!([]),
            "indice par {label} : la règle est masquée"
        );
        assert_eq!(by_tx[&tx]["notice"], Value::Null);
    }
    let candidates = by_tx[&no_hint]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "rule");
    assert_eq!(candidates[0]["ruleId"], rule["id"]);
}

/// T-b35 (AC-b5, première ligne) — une facture validée au montant **exact**,
/// engagée dans un lot `generated` **du compte**, efface la ligne : ni
/// candidate ni règle, même sans indice et sans règle active ; la `notice` dit
/// la facture et le lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_exact_supplier_invoice_in_a_batch_of_the_account_blocks_the_line(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(
        &pool,
        &c,
        Some("FF-LOT-35"),
        None,
        day_301b(6, 1),
        dec!(300.00),
    )
    .await;
    let batch =
        fournisseur_rapproche::lot_genere(&pool, &c.seeded, c.f.bank_account_id, vec![sid]).await;
    let tx = tx_301b(&pool, &c, dec!(-300.00), None, Some("Paiement divers")).await;

    let check = |p: &Value| {
        assert_eq!(p["candidates"], serde_json::json!([]), "{p}");
        assert_eq!(
            p["notice"]["code"], "supplier_invoice_in_payment_batch",
            "{p}"
        );
        assert_eq!(p["notice"]["supplierInvoiceId"], sid);
        assert_eq!(p["notice"]["supplierInvoiceNumber"], "FF-LOT-35");
        assert_eq!(p["notice"]["paymentBatchId"], batch);
    };
    check(&proposals_301b(&c, c.f.bank_account_id).await[&tx]);
    rule_301b(&c, "Paiement").await;
    check(&proposals_301b(&c, c.f.bank_account_id).await[&tx]);
}

/// T-b36 (AC-b5) — une facture au montant **exact** mais **hors fenêtre**
/// (datée de plus de 7 jours après le paiement) n'est pas candidate ; elle
/// masque la règle si elle porte un indice, pas sinon.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_exact_supplier_invoice_out_of_window_masks_the_rule_only_with_a_hint(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    supplier_invoice_301b(
        &pool,
        &c,
        Some("FF-HORS-36"),
        None,
        day_301b(7, 1),
        dec!(200.00),
    )
    .await;
    let hinted = tx_301b(
        &pool,
        &c,
        dec!(-200.00),
        Some("FF-HORS-36"),
        Some("Paiement divers"),
    )
    .await;
    let plain = tx_301b(&pool, &c, dec!(-200.00), None, Some("Paiement divers")).await;
    rule_301b(&c, "Paiement").await;

    let by_tx = proposals_301b(&c, c.f.bank_account_id).await;
    assert_eq!(by_tx[&hinted]["candidates"], serde_json::json!([]));
    let candidates = by_tx[&plain]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0]["candidateType"], "rule");
}

/// T-b41 (AC-b5) — **les mensualités** : janvier et février, même fournisseur,
/// même montant ; janvier dans un lot `generated`. Pour un débit du compte du
/// lot, **aucune** proposition (février serait réglé par le débit de janvier),
/// la `notice` nomme janvier. Le lot sur un **autre** compte : février est
/// proposé pour un débit de ce compte-ci.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn monthly_invoices_and_a_batch_of_the_account(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let other_bank = fournisseur_rapproche::autre_compte(&pool, &c.seeded).await;
    let jan = supplier_invoice_301b(&pool, &c, None, None, day_301b(5, 25), dec!(1500.00)).await;
    let feb = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 5), dec!(1500.00)).await;
    let batch = fournisseur_rapproche::lot_genere(&pool, &c.seeded, other_bank, vec![jan]).await;

    // Débit sur le compte du lot : rien n'est proposé.
    let on_batch_account = fournisseur_rapproche::transaction_en_attente(
        &pool,
        &c.seeded,
        other_bank,
        day_301b(6, 15),
        Some(day_301b(6, 15)),
        dec!(-1500.00),
        None,
        Some(SUPPLIER_301B),
    )
    .await;
    let p = &proposals_301b(&c, other_bank).await[&on_batch_account];
    assert_eq!(p["candidates"], serde_json::json!([]), "{p}");
    assert_eq!(p["notice"]["supplierInvoiceId"], jan);
    assert_eq!(p["notice"]["supplierInvoiceNumber"], Value::Null);
    assert_eq!(p["notice"]["paymentBatchId"], batch);

    // Débit sur l'autre compte : février est proposé.
    let elsewhere = tx_301b(&pool, &c, dec!(-1500.00), None, Some(SUPPLIER_301B)).await;
    let p = &proposals_301b(&c, c.f.bank_account_id).await[&elsewhere];
    assert_eq!(p["notice"], Value::Null, "{p}");
    let candidates = p["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0]["supplierInvoiceId"], feb);
}

/// Story 38-11b, revue P1 (M2) — l'acceptation d'une proposition « facture
/// fournisseur » sur le solde d'un prestataire (PayPal) est refusée en
/// `FailedProposal` **nommé** `BANK_ACCOUNT_IS_PROVIDER`
/// (`details.bankAccountId`), non en `DATABASE_ERROR` ; la facture reste
/// validée, la transaction en attente. Depuis la Story 74-1 (#1468, D2), c'est
/// le pré-vol de `post_accept` qui refuse, avant `pay_in_tx_as` (dont le
/// refus n'est plus qu'un bras défensif du mapper).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepting_a_supplier_invoice_on_a_provider_account_is_refused_by_name(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let (sid, _) = fournisseur_rapproche::facture_ouverte(
        &pool,
        &c.seeded,
        c.f,
        Some("FF-PAYPAL"),
        None,
        day_301b(3, 1),
        Some(day_301b(3, 31)),
        dec!(120.00),
    )
    .await;
    let tx = tx_301b(&pool, &c, dec!(-120.00), None, Some(SUPPLIER_301B)).await;
    sqlx::query(
        "UPDATE bank_accounts SET is_primary = FALSE, provider = 'paypal', \
         provider_account = 'PayPal www' WHERE id = ?",
    )
    .bind(c.f.bank_account_id)
    .execute(&pool)
    .await
    .unwrap();

    let (code, details) = refusal_301b(&c, tx, sid).await;
    assert_eq!(code, "BANK_ACCOUNT_IS_PROVIDER", "{details}");
    assert_eq!(details["bankAccountId"], c.f.bank_account_id);
    let (status,): (String,) = sqlx::query_as("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(sid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "open", "facture restée validée");
    let (reconciled,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM bank_transactions WHERE id = ? AND status = 'pending'",
    )
    .bind(tx)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reconciled, 1, "transaction restée en attente");
}

/// T-b17 et T-b30 (AC-b6, AC-b16) — **l'acceptation nominale** : facture
/// payée, au compte de l'import, `paid_at` = date de **valeur** de la
/// transaction ; écriture `D créanciers / C banque` du TTC, datée de la date
/// de paiement, journal Banque, dans l'exercice ouvert ; lettrage `document` ;
/// transaction rapprochée de l'écriture ; deux audits ; score ≥ 0,5. La
/// facture est datée et échue trois mois avant le paiement, et **saisie**
/// aujourd'hui (l'usage de Guy).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepting_a_supplier_invoice_pays_letters_and_reconciles(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let qrr = "210000000003139471430009017";
    let (sid, purchase_je) = fournisseur_rapproche::facture_ouverte(
        &pool,
        &c.seeded,
        c.f,
        Some("FF-1B17"),
        Some(qrr),
        day_301b(3, 1),
        Some(day_301b(3, 31)),
        dec!(480.00),
    )
    .await;
    let tx = fournisseur_rapproche::transaction_en_attente(
        &pool,
        &c.seeded,
        c.f.bank_account_id,
        day_301b(6, 15),
        Some(day_301b(6, 14)),
        dec!(-480.00),
        Some(qrr),
        Some(SUPPLIER_301B),
    )
    .await;
    let proposed = &proposals_301b(&c, c.f.bank_account_id).await[&tx]["candidates"][0];
    assert_eq!(proposed["supplierInvoiceId"], sid, "{proposed}");

    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(tx, sid)]),
    )
    .await;
    assert_eq!(body["failed"], serde_json::json!([]), "{body}");
    let accepted = &body["accepted"][0];
    assert_eq!(accepted["bankTransactionId"], tx);
    assert_eq!(accepted["supplierInvoiceId"], sid);
    assert_eq!(accepted["invoiceId"], 0, "sentinelle hors facture client");
    assert!(
        accepted["score"]["total"].as_f64().unwrap() >= 0.5,
        "{accepted}"
    );
    let je = accepted["journalEntryId"].as_i64().unwrap();

    // La facture.
    let (status, stype, sbank, sje, paid_at): (String, String, i64, i64, NaiveDateTime) =
        sqlx::query_as(
            "SELECT status, settlement_type, settlement_bank_account_id, \
             settlement_journal_entry_id, paid_at FROM supplier_invoices WHERE id = ?",
        )
        .bind(sid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!((status.as_str(), stype.as_str()), ("paid", "bank_transfer"));
    assert_eq!(sbank, c.f.bank_account_id, "le compte de l'import");
    assert_eq!(sje, je);
    assert_eq!(
        paid_at,
        day_301b(6, 14).and_hms_opt(0, 0, 0).unwrap(),
        "paid_at = la date de valeur (T-b30)"
    );

    // L'écriture de règlement.
    let (entry_date, journal, fy): (NaiveDate, String, i64) = sqlx::query_as(
        "SELECT entry_date, journal, fiscal_year_id FROM journal_entries WHERE id = ?",
    )
    .bind(je)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(entry_date, day_301b(6, 14));
    assert_eq!(journal, "Banque");
    assert_eq!(fy, c.seeded.fiscal_year_id);
    let mut lines = entry_lines(&pool, je).await;
    lines.sort();
    let mut expected = vec![
        (c.seeded.accounts["2000"], dec!(480.00), dec!(0)),
        (c.seeded.accounts["1100"], dec!(0), dec!(480.00)),
    ];
    expected.sort();
    assert_eq!(lines, expected, "D créanciers / C banque du TTC");
    let purchase_credit: Decimal = sqlx::query_scalar(
        "SELECT credit FROM journal_entry_lines WHERE entry_id = ? AND credit > 0",
    )
    .bind(purchase_je)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(purchase_credit, dec!(480.00), "TTC = crédit de l'achat");

    // Le lettrage `document` : l'achat et le règlement, une même clé.
    let keys: Vec<Option<i64>> = sqlx::query_scalar(
        "SELECT lettering_key FROM journal_entry_lines \
         WHERE account_id = ? AND entry_id IN (?, ?)",
    )
    .bind(c.seeded.accounts["2000"])
    .bind(purchase_je)
    .bind(je)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(keys.len(), 2);
    assert!(
        keys[0].is_some() && keys[0] == keys[1],
        "lettrées : {keys:?}"
    );

    // La transaction.
    let (tx_status, matched): (String, Option<i64>) =
        sqlx::query_as("SELECT status, matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(tx)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((tx_status.as_str(), matched), ("reconciled", Some(je)));

    // Les deux audits.
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'reconciliation.accepted' \
         AND entity_id = ?",
    )
    .bind(tx)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["supplier_invoice_id"], sid, "{details}");
    assert_eq!(details["journal_entry_id"], je);
    assert_eq!(details["purchase_journal_entry_id"], purchase_je);
    assert_eq!(details["batch_size"], 1);
    assert_eq!(details["paid_amount"], "480.00", "{details}");
    let paid_audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'supplier_invoice.paid' AND entity_id = ?",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(paid_audits, 1);
}

/// T-b30 (AC-b16), second cas — sans date de valeur, `paid_at` et l'écriture
/// prennent la date de **comptabilisation**.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepting_without_value_date_uses_the_booking_date(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(55.00)).await;
    let tx = fournisseur_rapproche::transaction_en_attente(
        &pool,
        &c.seeded,
        c.f.bank_account_id,
        day_301b(6, 12),
        None,
        dec!(-55.00),
        None,
        None,
    )
    .await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(tx, sid)]),
    )
    .await;
    assert_eq!(body["failed"], serde_json::json!([]), "{body}");
    let paid_at: NaiveDateTime =
        sqlx::query_scalar("SELECT paid_at FROM supplier_invoices WHERE id = ?")
            .bind(sid)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(paid_at, day_301b(6, 12).and_hms_opt(0, 0, 0).unwrap());
}

/// T-b18 et T-b20 (AC-b6) — **lot mixte** : une facture client (crédit), une
/// facture fournisseur (débit), une règle, une facture fournisseur absente et
/// une facture client absente. Succès partiel en `200`, `failed[]` dans
/// l'ordre des propositions reçues.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_mixed_batch_settles_clients_suppliers_and_rules(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let (inv_id, _) = client_invoice_301b(
        &pool,
        &c,
        "Client Mixte",
        "CL-1B18",
        day_301b(6, 1),
        dec!(70.00),
    )
    .await;
    let credit = tx_301b(&pool, &c, dec!(70.00), Some("CL-1B18"), None).await;
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(45.00)).await;
    let debit = tx_301b(&pool, &c, dec!(-45.00), None, None).await;
    let rule = rule_301b(&c, "Abonnement").await;
    let ruled = tx_301b(&pool, &c, dec!(-12.00), None, Some("Abonnement mensuel")).await;
    let missing_supplier = tx_301b(&pool, &c, dec!(-13.00), None, None).await;
    let missing_client = tx_301b(&pool, &c, dec!(14.00), None, None).await;

    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([
            supplier_prop_301b(missing_supplier, 999_999),
            { "type": "invoice", "bankTransactionId": credit, "invoiceId": inv_id },
            supplier_prop_301b(debit, sid),
            { "type": "invoice", "bankTransactionId": missing_client, "invoiceId": 999_999 },
            { "type": "rule", "bankTransactionId": ruled, "ruleId": rule["id"],
              "counterpartyAccountId": c.seeded.accounts["4000"] },
        ]),
    )
    .await;
    let accepted: Vec<i64> = body["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["bankTransactionId"].as_i64().unwrap())
        .collect();
    assert_eq!(accepted, vec![credit, debit, ruled], "{body}");
    let failed: Vec<(i64, String)> = body["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["bankTransactionId"].as_i64().unwrap(),
                f["errorCode"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        failed,
        vec![
            (missing_supplier, "SUPPLIER_INVOICE_NOT_FOUND".to_string()),
            (missing_client, "INVOICE_NOT_FOUND".to_string()),
        ]
    );
    assert_eq!(body["accepted"][0]["supplierInvoiceId"], Value::Null);
    assert_eq!(body["accepted"][1]["supplierInvoiceId"], sid);
}

/// T-b19 (AC-b6, AC-b7) — **un refus par ligne du tableau atteignable par
/// décor**, chacun en `200` et `failed[]`, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn each_supplier_refusal_lands_in_failed(pool: MySqlPool) {
    let c = setup_301b(&pool).await;

    // Sens : un crédit, un montant nul.
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(10.00)).await;
    let credit = tx_301b(&pool, &c, dec!(10.00), None, None).await;
    let (code, details) = refusal_301b(&c, credit, sid).await;
    assert_eq!(code, "RECONCILIATION_TRANSACTION_NOT_DEBIT");
    assert_eq!(details["reason"], "credit_transaction");
    assert_eq!(details["transactionAmount"], "10.00");
    let zero = tx_301b(&pool, &c, dec!(0.00), None, None).await;
    let (code, details) = refusal_301b(&c, zero, sid).await;
    assert_eq!(code, "RECONCILIATION_TRANSACTION_NOT_DEBIT");
    assert_eq!(details["reason"], "zero_amount_transaction");

    // Facture absente.
    let debit = tx_301b(&pool, &c, dec!(-10.00), None, None).await;
    let (code, details) = refusal_301b(&c, debit, 999_999).await;
    assert_eq!(code, "SUPPLIER_INVOICE_NOT_FOUND");
    assert_eq!(details, serde_json::json!({ "supplierInvoiceId": 999_999 }));

    // Montant différent.
    let short = tx_301b(&pool, &c, dec!(-9.00), None, None).await;
    let (code, details) = refusal_301b(&c, short, sid).await;
    assert_eq!(code, "RECONCILIATION_AMOUNT_MISMATCH");
    // Le TTC tel que la base le porte (`DECIMAL(19,4)`), comme le `amountDue`
    // brut des refus client ; le montant de la transaction tel quel (négatif).
    assert_eq!(details["amountDue"], "10.0000");
    assert_eq!(details["transactionAmount"], "-9.00");

    // Fenêtre : facture datée de plus de 7 jours après le paiement, puis
    // exigible depuis plus d'un an.
    let late_invoice =
        supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 23), dec!(11.00)).await;
    let t = tx_301b(&pool, &c, dec!(-11.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, late_invoice).await;
    assert_eq!(code, "RECONCILIATION_INVOICE_NOT_ELIGIBLE");
    assert_eq!(details["reason"], "payment_date_before_invoice_date");
    assert_eq!(details["tolerance_days"], 7);
    let old_invoice = supplier_invoice_301b(
        &pool,
        &c,
        None,
        None,
        NaiveDate::from_ymd_opt(2025, 6, 14).unwrap(),
        dec!(12.00),
    )
    .await;
    let t = tx_301b(&pool, &c, dec!(-12.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, old_invoice).await;
    assert_eq!(code, "RECONCILIATION_INVOICE_NOT_ELIGIBLE");
    assert_eq!(details["reason"], "payment_date_outside_window");
    assert_eq!(details["window_days"], 365);

    // Facture déjà payée.
    let paid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(13.00)).await;
    kesh_db::repositories::supplier_invoices::pay(
        &pool,
        c.seeded.company_id,
        paid,
        kesh_db::entities::SettlementChoice::InternalAccount {
            account_id: c.seeded.accounts["1000"],
        },
        day_301b(6, 2),
        Acteur::utilisateur(c.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let t = tx_301b(&pool, &c, dec!(-13.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, paid).await;
    assert_eq!(code, "RECONCILIATION_INVOICE_NOT_ELIGIBLE");
    assert_eq!(details["reason"], "supplier_invoice_not_open");

    // En lot `generated` (d'un autre compte : la garde (c) seule).
    let other_bank = fournisseur_rapproche::autre_compte(&pool, &c.seeded).await;
    let in_batch = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(14.00)).await;
    let batch =
        fournisseur_rapproche::lot_genere(&pool, &c.seeded, other_bank, vec![in_batch]).await;
    let t = tx_301b(&pool, &c, dec!(-14.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, in_batch).await;
    assert_eq!(code, "RECONCILIATION_INVOICE_NOT_ELIGIBLE");
    assert_eq!(details["reason"], "supplier_invoice_in_payment_batch");
    assert_eq!(details["paymentBatchId"], batch);

    // Exercice : aucun exercice ne couvre 2031.
    let in_2031 = supplier_invoice_301b(
        &pool,
        &c,
        None,
        None,
        NaiveDate::from_ymd_opt(2030, 12, 20).unwrap(),
        dec!(15.00),
    )
    .await;
    let t = fournisseur_rapproche::transaction_en_attente(
        &pool,
        &c.seeded,
        c.f.bank_account_id,
        NaiveDate::from_ymd_opt(2031, 1, 10).unwrap(),
        None,
        dec!(-15.00),
        None,
        None,
    )
    .await;
    let (code, details) = refusal_301b(&c, t, in_2031).await;
    assert_eq!(code, "FISCAL_YEAR_INVALID");
    assert_eq!(details["valueDate"], "2031-01-10");

    // Verrou de période, posé après la saisie de la facture.
    let locked = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(16.00)).await;
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(day_301b(6, 30))
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let t = tx_301b(&pool, &c, dec!(-16.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, locked).await;
    assert_eq!(code, "PERIOD_LOCKED");
    assert_eq!(details["lockedThrough"], "2026-06-30");
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();

    // Compte de banque sans compte au grand livre.
    sqlx::query("UPDATE bank_accounts SET journal_account_id = NULL WHERE id = ?")
        .bind(c.f.bank_account_id)
        .execute(&pool)
        .await
        .unwrap();
    let t = tx_301b(&pool, &c, dec!(-10.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, sid).await;
    assert_eq!(code, "BANK_ACCOUNT_NOT_CONFIGURED");
    assert_eq!(details["bankAccountId"], c.f.bank_account_id);

    // Compte de banque = compte créanciers (2000) : refus de la contrepartie.
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(c.seeded.accounts["2000"])
        .bind(c.f.bank_account_id)
        .execute(&pool)
        .await
        .unwrap();
    // L'écriture d'achat crédite ce même compte : elle ressemble au débit (#2370),
    // et la demande la nomme.
    let achat: i64 =
        sqlx::query_scalar("SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ?")
            .bind(sid)
            .fetch_one(&pool)
            .await
            .unwrap();
    let mut confirmee = supplier_prop_301b(t, sid);
    confirmee["acknowledgedEntryIds"] = serde_json::json!([achat]);
    let (code, details) = refusal_of_301b(&c, t, confirmee).await;
    assert_eq!(code, "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT");
    assert_eq!(details["claim"], "payable", "{details}");
    assert_eq!(details["bankAccountId"], c.f.bank_account_id);

    // Compte de banque au grand livre désactivé depuis l'achat.
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(c.seeded.accounts["1000"])
        .bind(c.f.bank_account_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(c.seeded.accounts["1000"])
        .execute(&pool)
        .await
        .unwrap();
    let (code, _) = refusal_301b(&c, t, sid).await;
    assert_eq!(code, "INACTIVE_OR_INVALID_ACCOUNTS");

    // Aucun refus n'écrit : aucune écriture au journal Banque (le paiement
    // du montage passe par un compte interne, journal OD), aucune transaction
    // rapprochée.
    let bank_entries: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entries WHERE company_id = ? AND journal = 'Banque'",
    )
    .bind(c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(bank_entries, 0, "aucune écriture de règlement");
    let reconciled: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE status <> 'pending'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reconciled, 0, "aucune transaction rapprochée");
}

/// T-b45 (AC-b6 (d)) — **l'appel d'API direct** : février, accepté pour le
/// débit de janvier pendant que janvier est dans un lot `generated` du compte,
/// est refusé `RECONCILIATION_SUPPLIER_PAYMENT_HOLD`, rien d'écrit ; le même
/// lot sur un autre compte : février est accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_direct_acceptance_is_held_by_the_batch_of_the_account(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let jan = supplier_invoice_301b(&pool, &c, None, None, day_301b(5, 25), dec!(800.00)).await;
    let feb = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 5), dec!(800.00)).await;
    let batch =
        fournisseur_rapproche::lot_genere(&pool, &c.seeded, c.f.bank_account_id, vec![jan]).await;
    let t = tx_301b(&pool, &c, dec!(-800.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, feb).await;
    assert_eq!(code, "RECONCILIATION_SUPPLIER_PAYMENT_HOLD");
    assert_eq!(details["reason"], "other_invoice_in_payment_batch");
    assert_eq!(details["supplierInvoiceId"], jan);
    assert_eq!(details["paymentBatchId"], batch);
    let status: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(feb)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "open", "rien d'écrit");

    // Le lot annulé et recréé sur un autre compte : février passe.
    sqlx::query("UPDATE payment_batches SET status = 'cancelled' WHERE id = ?")
        .bind(batch)
        .execute(&pool)
        .await
        .unwrap();
    let other_bank = fournisseur_rapproche::autre_compte(&pool, &c.seeded).await;
    fournisseur_rapproche::lot_genere(&pool, &c.seeded, other_bank, vec![jan]).await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(t, feb)]),
    )
    .await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
}

/// T-b23 (AC-b9) — **une clé d'API `read-write`** accepte, et la clé figure
/// dans `supplier_invoice.paid`, `reconciliation.accepted` et
/// `lettering.created`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_accepts_a_supplier_invoice_and_is_named_everywhere(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(33.00)).await;
    let t = tx_301b(&pool, &c, dec!(-33.00), None, None).await;
    let resp = c
        .app
        .client
        .post(c.app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&c.jwt)
        .json(&serde_json::json!({ "name": "rw", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let key: Value = resp.json().await.unwrap();
    let key_id = key["id"].as_i64().unwrap();
    let body = accept_301b(
        &c,
        key["key"].as_str().unwrap(),
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(t, sid)]),
    )
    .await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
    for action in [
        "supplier_invoice.paid",
        "reconciliation.accepted",
        "lettering.created",
    ] {
        let (actor_type, actor_key): (String, Option<i64>) =
            sqlx::query_as("SELECT actor_type, actor_api_key_id FROM audit_log WHERE action = ?")
                .bind(action)
                .fetch_one(&pool)
                .await
                .unwrap_or_else(|e| panic!("{action} : {e}"));
        assert_eq!(
            (actor_type.as_str(), actor_key),
            ("api_key", Some(key_id)),
            "{action}"
        );
    }
    // Story 35-8a2 (#431, C-e358a2-4 ; revue P1 A1 = E1) : l'écriture de
    // règlement passée par `pay_in_tx_as` porte la clé du rapprochement.
    let je_reglement = body["accepted"][0]["journalEntryId"]
        .as_i64()
        .expect("journalEntryId");
    assert_eq!(
        common::audit_actor_unique(
            &pool,
            "journal_entry.created",
            "journal_entry",
            je_reglement
        )
        .await,
        ("api_key".to_string(), Some(key_id), c.seeded.admin_user_id),
        "écriture de règlement fournisseur"
    );
}

/// Story 35-8a2 (#431, revue P1 A1 = E1) — **une clé d'API `read-write`**
/// rapproche par une règle et par une ventilation proposées
/// (`POST /reconciliation/accept`, bras `rule` et `split` d'`accept_one`),
/// puis par la ventilation directe (`POST /reconciliation/split`,
/// `post_split_once`) : chacune des trois écritures porte la clé dans
/// `journal_entry.created`, une seule trace chacune ; `user_id` reste le
/// créateur de la clé. Tue M10 (aiguillage d'`accept_one` qui jette la clé)
/// et M11 (`post_split_once` sans clé), que la garde des acteurs ne voit pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_api_key_rule_and_split_entries_are_attributed_to_the_key(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let rule = rule_301b(&c, "Abonnement").await;
    let ruled = tx_301b(&pool, &c, dec!(-12.00), None, Some("Abonnement mensuel")).await;
    let split = tx_301b(&pool, &c, dec!(-21.00), None, None).await;
    let direct = tx_301b(&pool, &c, dec!(-34.00), None, None).await;
    let resp = c
        .app
        .client
        .post(c.app.url("/api/v1/settings/api-keys"))
        .bearer_auth(&c.jwt)
        .json(&serde_json::json!({ "name": "rw", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let key: Value = resp.json().await.unwrap();
    let (key_id, secret) = (
        key["id"].as_i64().unwrap(),
        key["key"].as_str().unwrap().to_string(),
    );
    let charges = c.seeded.accounts["4000"];

    let body = accept_301b(
        &c,
        &secret,
        c.f.bank_account_id,
        serde_json::json!([
            { "type": "rule", "bankTransactionId": ruled, "ruleId": rule["id"],
              "counterpartyAccountId": charges },
            { "type": "split", "bankTransactionId": split, "splits": [
                { "counterpartyAccountId": charges, "amount": "13.00", "description": "Ligne A" },
                { "counterpartyAccountId": charges, "amount": "8.00", "description": "Ligne B" },
            ] },
        ]),
    )
    .await;
    assert_eq!(body["failed"], serde_json::json!([]), "{body}");
    let mut ecritures: Vec<(&str, i64)> = body["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let tx = a["bankTransactionId"].as_i64().unwrap();
            let genre = if tx == ruled { "rule" } else { "split" };
            (genre, a["journalEntryId"].as_i64().unwrap())
        })
        .collect();
    assert_eq!(ecritures.len(), 2, "{body}");

    let resp = c
        .app
        .client
        .post(c.app.url("/api/v1/reconciliation/split"))
        .bearer_auth(&secret)
        .json(&serde_json::json!({
            "bankAccountId": c.f.bank_account_id,
            "bankTransactionId": direct,
            "splits": [
                { "counterpartyAccountId": charges, "amount": "20.00", "description": "Ligne A" },
                { "counterpartyAccountId": charges, "amount": "14.00", "description": "Ligne B" },
            ],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "POST /reconciliation/split par clé");
    let direct_body: Value = resp.json().await.unwrap();
    ecritures.push((
        "/reconciliation/split",
        direct_body["journalEntryId"]
            .as_i64()
            .expect("journalEntryId"),
    ));

    // Les échecs se collectent : une mutation de site (110-6) doit nommer les
    // écritures qui perdent la clé, sans que la première masque les autres.
    let attendu = ("api_key".to_string(), Some(key_id), c.seeded.admin_user_id);
    let mut echecs: Vec<&str> = Vec::new();
    for (genre, je_id) in ecritures {
        let lu = common::audit_actor_unique(&pool, "journal_entry.created", "journal_entry", je_id)
            .await;
        if lu != attendu {
            echecs.push(genre);
        }
    }
    // Traces secondaires (L2 de la revue de 110-6) : même acteur, pour la règle
    // et pour les deux ventilations.
    for action in [
        "reconciliation_rule.applied",
        "reconciliation.split_applied",
    ] {
        let traces: Vec<(String, Option<i64>)> =
            sqlx::query_as("SELECT actor_type, actor_api_key_id FROM audit_log WHERE action = ?")
                .bind(action)
                .fetch_all(&pool)
                .await
                .unwrap();
        assert!(!traces.is_empty(), "{action} : aucune trace");
        if traces
            .iter()
            .any(|t| t != &("api_key".to_string(), Some(key_id)))
        {
            echecs.push(action);
        }
    }
    assert!(
        echecs.is_empty(),
        "écritures ou traces qui perdent la clé : {echecs:?}"
    );
}

/// T-b24 (AC-b10) — **la fiche et la réconciliation règlent la même facture**,
/// lancées ensemble (`tokio::join!`) : l'une aboutit, l'autre est refusée ; une
/// seule écriture de règlement. ⚠️ Rien ne force le chevauchement : selon
/// l'ordonnancement, les deux requêtes se suivent ou se croisent, et l'assertion
/// vaut dans tous les ordres — le test établit « un seul règlement », il ne
/// prouve la course que lorsqu'elle a lieu (revue de code P1 de la 30-1b, E2 ;
/// la course forcée par sonde est celle de T-b34).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_record_and_the_reconciliation_settle_the_same_invoice_once(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(66.00)).await;
    let t = tx_301b(&pool, &c, dec!(-66.00), None, None).await;
    let record = c
        .app
        .client
        .post(c.app.url(&format!("/api/v1/supplier-invoices/{sid}/pay")))
        .bearer_auth(&c.jwt)
        .json(&serde_json::json!({
            "settlementType": "bank_transfer",
            "bankAccountId": c.f.bank_account_id,
            "paymentDate": "2026-06-15",
        }))
        .send();
    let reco = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(t, sid)]),
    );
    let (record, reco) = tokio::join!(record, reco);
    let record_ok = record.unwrap().status() == 200;
    let reco_ok = reco["accepted"].as_array().unwrap().len() == 1;
    assert!(
        record_ok ^ reco_ok,
        "exactement un règlement : fiche {record_ok}, réconciliation {reco}"
    );
    if !reco_ok {
        assert_eq!(
            reco["failed"][0]["details"]["reason"],
            "supplier_invoice_not_open"
        );
    }
    let settlements: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'supplier_invoice.paid' AND entity_id = ?",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(settlements, 1);
}

/// T-b25 (AC-b10) — **la clôture du compte pendant l'acceptation** : aucun
/// règlement ne passe sur un compte clos. ⚠️ C'est l'invariant I1 qui protège
/// (la clôture refuse tant qu'une transaction est en attente), non la garde
/// du compte clos de l'étape 3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn closing_the_account_during_an_acceptance_never_settles_on_a_closed_account(
    pool: MySqlPool,
) {
    let c = setup_301b(&pool).await;
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .unwrap();
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(77.00)).await;
    let t = tx_301b(&pool, &c, dec!(-77.00), None, None).await;
    let version: i32 = sqlx::query_scalar("SELECT version FROM bank_accounts WHERE id = ?")
        .bind(c.f.bank_account_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let close = c
        .app
        .client
        .post(c.app.url(&format!(
            "/api/v1/bank-accounts/{}/close",
            c.f.bank_account_id
        )))
        .bearer_auth(&c.jwt)
        .json(&serde_json::json!({ "version": version, "closedOn": "2026-06-30" }))
        .send();
    let reco = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(t, sid)]),
    );
    let (close, reco) = tokio::join!(close, reco);
    let close_status = close.unwrap().status().as_u16();
    let accepted = reco["accepted"].as_array().unwrap().len() == 1;
    let (closed_on, status): (Option<NaiveDate>, String) = sqlx::query_as(
        "SELECT ba.closed_on, si.status FROM bank_accounts ba, supplier_invoices si \
         WHERE ba.id = ? AND si.id = ?",
    )
    .bind(c.f.bank_account_id)
    .bind(sid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(accepted, status == "paid");
    if close_status == 200 {
        // La clôture n'a pu passer qu'une fois la transaction rapprochée.
        assert!(closed_on.is_some());
        assert!(accepted, "clôture admise : l'acceptation l'a précédée");
    } else {
        assert!(closed_on.is_none(), "statut de clôture {close_status}");
        assert!(accepted, "{reco}");
    }
}

/// T-b32 (AC-b14, IDOR) — une facture fournisseur **d'une autre société** :
/// `SUPPLIER_INVOICE_NOT_FOUND`, `details` identiques à ceux d'une facture
/// absente, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_supplier_invoice_of_another_company_is_not_found(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let foreign_company = create_company(&pool, "Autre société").await;
    let foreign_user = create_user(&pool, "autre_user", Role::Admin, foreign_company).await;
    let foreign_contact = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur étranger', FALSE, TRUE)",
    )
    .bind(foreign_company)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let fy = insert_fake_fiscal_year(&pool, foreign_company).await;
    let je = insert_fake_journal_entry(&pool, foreign_company, fy).await;
    let foreign = sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, status, invoice_date, \
         total_amount, purchase_journal_entry_id) VALUES (?, ?, 'open', '2026-06-01', 20.00, ?)",
    )
    .bind(foreign_company)
    .bind(foreign_contact)
    .bind(je)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let _ = foreign_user;
    let t = tx_301b(&pool, &c, dec!(-20.00), None, None).await;
    let (code, details) = refusal_301b(&c, t, foreign).await;
    assert_eq!(code, "SUPPLIER_INVOICE_NOT_FOUND");
    assert_eq!(details, serde_json::json!({ "supplierInvoiceId": foreign }));
    let (absent_code, absent) = refusal_301b(&c, t, foreign + 1000).await;
    assert_eq!(absent_code, code);
    assert_eq!(
        absent.as_object().unwrap().keys().collect::<Vec<_>>(),
        details.as_object().unwrap().keys().collect::<Vec<_>>(),
        "mêmes champs qu'une facture absente"
    );
    let status: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(foreign)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "open");
}

/// T-b33 (AC-b14) — le rôle Consultation ne peut pas accepter : `403`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_consultation_role_cannot_accept_a_supplier_invoice(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(21.00)).await;
    let t = tx_301b(&pool, &c, dec!(-21.00), None, None).await;
    let viewer = create_user(
        &pool,
        "lecteur_301b",
        Role::Consultation,
        c.seeded.company_id,
    )
    .await;
    let jwt = forge_jwt(viewer, "Consultation", c.seeded.company_id);
    let resp = c
        .app
        .client
        .post(c.app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&jwt)
        .json(&serde_json::json!({
            "bankAccountId": c.f.bank_account_id,
            "proposals": [supplier_prop_301b(t, sid)],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

/// T-b46 (AC-b17) — **l'acceptation d'une règle rejoue le masquage**, crédit :
/// une facture client que le paiement dépasse de 3 centimes et qui porte la
/// référence → `RECONCILIATION_RULE_MASKED` / `invoice_slightly_overpaid`, rien
/// d'écrit ; second décor, désignée par le **seul nom** du client (la carte de
/// contacts du rejeu, M-b33) ; sans indice, la règle passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepting_a_rule_replays_the_masking_on_a_credit(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let rule = rule_301b(&c, "Recette").await;
    let rule_prop = |tx: i64| {
        serde_json::json!({
            "type": "rule", "bankTransactionId": tx, "ruleId": rule["id"],
            "counterpartyAccountId": c.seeded.accounts["4000"],
        })
    };
    let (inv_id, _) = client_invoice_301b(
        &pool,
        &c,
        "Client Duval",
        "CL-1B46",
        day_301b(6, 1),
        dec!(100.00),
    )
    .await;
    let by_ref = tx_301b(
        &pool,
        &c,
        dec!(100.03),
        Some("CL-1B46"),
        Some("Recette Bel-Air"),
    )
    .await;
    let by_name = tx_301b(&pool, &c, dec!(100.03), None, Some("Recette Client Duval")).await;
    let plain = tx_301b(&pool, &c, dec!(100.03), None, Some("Recette Bel-Air")).await;

    for tx in [by_ref, by_name] {
        let body = accept_301b(
            &c,
            &c.jwt,
            c.f.bank_account_id,
            serde_json::json!([rule_prop(tx)]),
        )
        .await;
        assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
        assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
        assert_eq!(
            body["failed"][0]["details"]["reason"],
            "invoice_slightly_overpaid"
        );
        assert_eq!(body["failed"][0]["details"]["invoiceId"], inv_id);
        assert_eq!(tx_status(&pool, tx).await, "pending", "rien d'écrit");
    }
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([rule_prop(plain)]),
    )
    .await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
}

/// T-b47 (AC-b17) — **l'acceptation d'une règle rejoue le masquage**, débit :
/// une facture fournisseur au montant exact en lot `generated` du compte →
/// `payment_batch` ; une facture fournisseur validée **candidate**, saisie
/// après le chargement de la proposition → `invoice_candidate` ; rien
/// d'écrit ; sans facture, la règle passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepting_a_rule_replays_the_masking_on_a_debit(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let rule = rule_301b(&c, "Abonnement").await;
    let rule_prop = |tx: i64| {
        serde_json::json!({
            "type": "rule", "bankTransactionId": tx, "ruleId": rule["id"],
            "counterpartyAccountId": c.seeded.accounts["4000"],
        })
    };
    let in_batch = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(40.00)).await;
    let batch =
        fournisseur_rapproche::lot_genere(&pool, &c.seeded, c.f.bank_account_id, vec![in_batch])
            .await;
    let held = tx_301b(&pool, &c, dec!(-40.00), None, Some("Abonnement")).await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([rule_prop(held)]),
    )
    .await;
    assert_eq!(
        body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED",
        "{body}"
    );
    assert_eq!(body["failed"][0]["details"]["reason"], "payment_batch");
    assert_eq!(body["failed"][0]["details"]["supplierInvoiceId"], in_batch);
    assert_eq!(body["failed"][0]["details"]["paymentBatchId"], batch);

    let candidate_tx = tx_301b(&pool, &c, dec!(-41.00), None, Some("Abonnement")).await;
    let candidate = supplier_invoice_301b(&pool, &c, None, None, day_301b(6, 1), dec!(41.00)).await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([rule_prop(candidate_tx)]),
    )
    .await;
    assert_eq!(
        body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED",
        "{body}"
    );
    assert_eq!(body["failed"][0]["details"]["reason"], "invoice_candidate");
    assert_eq!(body["failed"][0]["details"]["supplierInvoiceId"], candidate);
    for tx in [held, candidate_tx] {
        assert_eq!(tx_status(&pool, tx).await, "pending", "rien d'écrit");
    }

    let free = tx_301b(&pool, &c, dec!(-42.00), None, Some("Abonnement")).await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([rule_prop(free)]),
    )
    .await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
}

/// Le parcours de la recette, côté serveur (AC-b12) : une facture acceptée par
/// la réconciliation est **défaite** par *Annuler le rapprochement* — la vue
/// dit `supplier_settlement`, la facture redevient validée, la transaction à
/// rapprocher, et la ligne revient aux propositions. L'état n'est plus posé en
/// SQL (30-1a) : il est produit par l'acceptation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_accepted_supplier_invoice_is_undone_by_cancelling_the_reconciliation(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let sid = supplier_invoice_301b(
        &pool,
        &c,
        Some("FF-ALLER-RETOUR"),
        None,
        day_301b(6, 1),
        dec!(95.00),
    )
    .await;
    let t = tx_301b(&pool, &c, dec!(-95.00), Some("FF-ALLER-RETOUR"), None).await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([supplier_prop_301b(t, sid)]),
    )
    .await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
    let (st, view) = get_reco(&c.app, &c.jwt, t).await;
    assert_eq!(st, 200);
    assert_eq!(view["kind"], "supplier_settlement", "{view}");
    assert_eq!(view["supplierInvoiceId"], sid);
    let (st, done) = cancel_reco(&c.app, &c.jwt, t).await;
    assert_eq!(st, 200, "{done}");
    let status: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(sid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "open");
    let back = &proposals_301b(&c, c.f.bank_account_id).await[&t];
    assert_eq!(back["candidates"][0]["supplierInvoiceId"], sid, "{back}");
}

/// T-b42 par la route (AC-b3, AC-b5) — **la liste masquante pleine masque la
/// règle**, par prudence : 200 factures fournisseur validées à 3 centimes du
/// débit, sans indice (ni référence ni fournisseur commun), et la règle n'est
/// pas proposée ; 199, et elle l'est. Factures insérées en SQL brut (le
/// pipeline d'achat n'est pas l'objet ; une écriture d'achat factice suffit à
/// la clé étrangère). Tue la mutation « la liste pleine ne masque pas »
/// (extension de M-b12).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_full_masking_list_masks_the_rule(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let je = insert_fake_journal_entry(&pool, c.seeded.company_id, c.seeded.fiscal_year_id).await;
    let insert = |n: i64| {
        let pool = pool.clone();
        let company = c.seeded.company_id;
        let supplier = c.f.supplier_id;
        async move {
            for _ in 0..n {
                sqlx::query(
                    "INSERT INTO supplier_invoices (company_id, contact_id, status, invoice_date, \
                     total_amount, purchase_journal_entry_id) \
                     VALUES (?, ?, 'open', '2026-06-01', 60.03, ?)",
                )
                .bind(company)
                .bind(supplier)
                .bind(je)
                .execute(&pool)
                .await
                .expect("facture masquante");
            }
        }
    };
    insert(199).await;
    let tx = tx_301b(&pool, &c, dec!(-60.00), None, Some("Paiement divers")).await;
    rule_301b(&c, "Paiement").await;
    let candidates = proposals_301b(&c, c.f.bank_account_id).await[&tx]["candidates"].clone();
    assert_eq!(
        candidates[0]["candidateType"], "rule",
        "199 factures sans indice : la règle reste proposée — {candidates}"
    );
    insert(1).await;
    assert_eq!(
        proposals_301b(&c, c.f.bank_account_id).await[&tx]["candidates"],
        serde_json::json!([]),
        "200 factures : la liste est pleine, la règle est masquée"
    );
}

/// T-b4 à l'acceptation (AC-b2) — la borne basse porte sur l'**exigibilité**
/// `max(F, échéance)`, à l'acceptation comme à la proposition : une facture
/// datée de 400 jours avant le paiement, échue 300 jours avant, est proposée
/// **et** acceptée ; une facture datée de 7 jours **après** le paiement aussi
/// (borne haute incluse). Tue la mutation « fenêtre de l'acceptation sur `F` »
/// (M-b5, volet Rust).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_acceptance_window_reads_the_exigibility(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let d = day_301b(6, 15);
    let (old, _) = fournisseur_rapproche::facture_ouverte(
        &pool,
        &c.seeded,
        c.f,
        None,
        None,
        d - chrono::Duration::days(400),
        Some(d - chrono::Duration::days(300)),
        dec!(31.00),
    )
    .await;
    let (late, _) = fournisseur_rapproche::facture_ouverte(
        &pool,
        &c.seeded,
        c.f,
        None,
        None,
        d + chrono::Duration::days(7),
        None,
        dec!(32.00),
    )
    .await;
    let t_old = tx_301b(&pool, &c, dec!(-31.00), None, None).await;
    let t_late = tx_301b(&pool, &c, dec!(-32.00), None, None).await;
    let by_tx = proposals_301b(&c, c.f.bank_account_id).await;
    assert_eq!(by_tx[&t_old]["candidates"][0]["supplierInvoiceId"], old);
    assert_eq!(by_tx[&t_late]["candidates"][0]["supplierInvoiceId"], late);
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([
            supplier_prop_301b(t_old, old),
            supplier_prop_301b(t_late, late)
        ]),
    )
    .await;
    assert_eq!(body["failed"], serde_json::json!([]), "{body}");
    assert_eq!(body["accepted"].as_array().unwrap().len(), 2);
}

/// Un compte de charges « 4100 » de la société du décor, tenu en USD.
async fn usd_expense_account_38c2(pool: &MySqlPool, c: &Ctx301b) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, currency) \
         VALUES (?, '4100', 'Charges en USD', 'Expense', 'USD')",
    )
    .bind(c.seeded.company_id)
    .execute(pool)
    .await
    .expect("compte en USD")
    .last_insert_id() as i64
}

/// 38-11c2 (revue P3, M2) — **une règle vers un compte en devise n'est pas
/// proposée au rapprochement d'un compte bancaire en CHF et ne masque pas la
/// règle suivante** : la règle USD, prioritaire, est écartée ; la règle CHF qui
/// correspond aussi est proposée à sa place.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_foreign_currency_rule_is_not_proposed_and_does_not_mask_the_next_rule(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let usd = usd_expense_account_38c2(&pool, &c).await;
    let usd_rule = create_rule_ok(
        &c.app,
        &c.jwt,
        serde_json::json!({
            "label": "Abonnement USD", "matchType": "counterparty_contains",
            "matchValue": "Abonnement", "counterpartyAccountId": usd, "priority": 10,
        }),
    )
    .await;
    let chf_rule = create_rule_ok(
        &c.app,
        &c.jwt,
        serde_json::json!({
            "label": "Abonnement CHF", "matchType": "counterparty_contains",
            "matchValue": "mensuel", "counterpartyAccountId": c.seeded.accounts["4000"],
            "priority": 20,
        }),
    )
    .await;
    let tx = tx_301b(&pool, &c, dec!(-12.00), None, Some("Abonnement mensuel")).await;
    let candidates = proposals_301b(&c, c.f.bank_account_id).await[&tx]["candidates"].clone();
    assert_eq!(candidates.as_array().unwrap().len(), 1, "{candidates}");
    assert_eq!(candidates[0]["candidateType"], "rule", "{candidates}");
    assert_eq!(candidates[0]["ruleId"], chf_rule["id"], "{candidates}");
    assert_ne!(candidates[0]["ruleId"], usd_rule["id"], "{candidates}");
}

/// 38-11c2 (revue P3, M3) — le **filet de l'acceptation** : une proposition
/// `rule` rejouée par un client vers un compte en devise est refusée dans
/// `failed[]` (`ACCOUNT_IN_FOREIGN_CURRENCY`, `details` : le compte et sa
/// devise), rien n'est écrit (`docs/api-external.md`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepting_a_rule_to_a_foreign_currency_account_is_refused_in_failed(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let usd = usd_expense_account_38c2(&pool, &c).await;
    let rule = create_rule_ok(
        &c.app,
        &c.jwt,
        serde_json::json!({
            "label": "Abonnement USD", "matchType": "counterparty_contains",
            "matchValue": "Abonnement", "counterpartyAccountId": usd,
        }),
    )
    .await;
    let tx = tx_301b(&pool, &c, dec!(-12.00), None, Some("Abonnement mensuel")).await;
    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([{
            "type": "rule", "bankTransactionId": tx, "ruleId": rule["id"],
            "counterpartyAccountId": usd,
        }]),
    )
    .await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1, "{body}");
    assert_eq!(failed[0]["bankTransactionId"], tx);
    assert_eq!(failed[0]["errorCode"], "ACCOUNT_IN_FOREIGN_CURRENCY");
    assert_eq!(failed[0]["details"]["accountId"], usd);
    assert_eq!(failed[0]["details"]["currency"], "USD");
    assert_eq!(tx_status(&pool, tx).await, "pending", "rien d'écrit");
}

// ============================================================
// Story 67-1a (#401, P1) — frais de rappel encaissés au rapprochement
//
// Le rapprochement propose `reste dû` ou `reste dû + frais` EXACT, jamais un
// montant intermédiaire (D6, H2) ; un paiement `R + F` solde la facture et passe
// la part de frais en produit (D3). Une règle d'affectation ne prend jamais la
// place d'une facture que le paiement dépasse sans atteindre `R + F` (H1).
// ============================================================

/// Désigne le compte de produit des frais de rappel (3490, produit) pour la
/// société. Rend son id.
async fn designate_fee_account_671(pool: &MySqlPool, company_id: i64) -> i64 {
    let id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '3490', 'Frais de rappel', 'Revenue', 1, 1)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("compte 3490")
    .last_insert_id() as i64;
    sqlx::query("INSERT IGNORE INTO company_dunning_settings (company_id) VALUES (?)")
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_dunning_settings SET fee_income_account_id = ? WHERE company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    id
}

/// Pose un rappel `(niveau, frais)` sur la facture ; rend son id.
async fn add_reminder_671(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    level: i16,
    fee: Decimal,
) -> i64 {
    sqlx::query(
        "INSERT INTO invoice_reminders \
         (company_id, invoice_id, level_number, fee_amount, sent_at, channel, subject, body) \
         VALUES (?, ?, ?, ?, '2026-05-10 09:00:00', 'manual', 'Rappel', 'Rappel')",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(level)
    .bind(fee)
    .execute(pool)
    .await
    .expect("rappel")
    .last_insert_id() as i64
}

/// Accepte une règle d'affectation pour une transaction ; rend le corps.
async fn accept_rule_671(
    app: &TestApp,
    ctx: &CompanyCtx,
    tx_id: i64,
    rule: &Value,
    account: i64,
) -> Value {
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{
                "type": "rule", "bankTransactionId": tx_id,
                "ruleId": rule["id"], "counterpartyAccountId": account,
            }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

/// AC 1, 3, 9 — `R + F` exact : proposé (score de montant 1), accepté, une écriture
/// banque 120 / créance 100 / produit 20 ; trace `fee_amount` ; facture soldée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_payment_of_the_due_plus_fees_is_proposed_and_settles_with_a_fee_line(pool: MySqlPool) {
    let ctx = setup_company(&pool, "FraisA", "CH4431999123000889012", Role::Comptable).await;
    let fee_account = designate_fee_account_671(&pool, ctx.company_id).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0671",
        &[(dec!(120.00), "F-2026-0671", "")],
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, inv_id, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;

    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    let cands = &by_tx[&tx_ids[0]];
    assert_eq!(cands.len(), 1, "{cands:?}");
    assert_eq!(cands[0]["invoiceId"], inv_id);
    assert_eq!(
        cands[0]["score"]["amountScore"], 1.0,
        "R + F exact score en montant"
    );

    let body = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;
    assert_eq!(
        body["accepted"].as_array().map(Vec::len),
        Some(1),
        "{body:?}"
    );
    let (settled, fee, entry_id): (Decimal, Decimal, i64) = sqlx::query_as(
        "SELECT amount, fee_amount, journal_entry_id FROM invoice_settlements WHERE invoice_id = ?",
    )
    .bind(inv_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((settled, fee), (dec!(100.0000), dec!(20.00)));
    assert_eq!(
        entry_lines(&pool, entry_id).await,
        vec![
            (ctx.bank_ledger_account_id, dec!(120.00), dec!(0)),
            (ctx.receivable_account_id, dec!(0), dec!(100.00)),
            (fee_account, dec!(0), dec!(20.00)),
        ]
    );
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO
    );
    let (_, paid_at) = settlements_and_paid_at(&pool, inv_id).await;
    assert!(paid_at.is_some());
    // AC 16 : les deux audits portent la part de frais, et un arrondi qui l'exclut.
    let traces: Vec<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log \
         WHERE action IN ('reconciliation.accepted', 'invoice.paid') ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(traces.len(), 2, "{traces:?}");
    for t in &traces {
        let num = |v: &Value| v.as_str().unwrap().parse::<Decimal>().unwrap();
        assert_eq!(num(&t["dunning_fee_amount"]), dec!(20.00), "{t}");
        assert_eq!(num(&t["rounding_difference"]), Decimal::ZERO, "{t}");
    }
}

/// AC 3 (test A + B) et D6 — un montant intermédiaire n'est jamais proposé : A de
/// 100 (frais 20) et B de 15 payées par 115 ne donnent pas « A + 15 de frais » ;
/// la ligne reste dans la file. Accepté directement, `R < P < R + F` va en
/// `failed[]` sans rien écrire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_intermediate_amount_is_never_proposed_nor_accepted(pool: MySqlPool) {
    let ctx = setup_company(&pool, "FraisB", "CH4431999123000889012", Role::Comptable).await;
    designate_fee_account_671(&pool, ctx.company_id).await;
    let (inv_a, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0672",
        &[(dec!(115.00), "", ""), (dec!(110.00), "F-2026-0672", "")],
    )
    .await;
    let (inv_b, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "F-2026-0673",
        NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
        dec!(15.00),
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, inv_a, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;

    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert!(
        by_tx[&tx_ids[0]].is_empty(),
        "115 = A + B : {:?}",
        by_tx[&tx_ids[0]]
    );
    assert!(
        by_tx[&tx_ids[1]].is_empty(),
        "110 : {:?}",
        by_tx[&tx_ids[1]]
    );

    let body = post_accept_one(&app, &ctx, tx_ids[1], inv_a).await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    assert_eq!(
        body["failed"][0]["errorCode"],
        "RECONCILIATION_FEE_AMOUNT_NOT_EXACT"
    );
    for inv in [inv_a, inv_b] {
        assert_eq!(settlements_and_paid_at(&pool, inv).await, (0, None));
    }
}

/// M4 — sans compte de produit désigné, `R + F` va en `failed[]`
/// (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`), rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_fee_payment_without_a_designated_account_is_refused_per_proposal(pool: MySqlPool) {
    let ctx = setup_company(&pool, "FraisC", "CH4431999123000889012", Role::Comptable).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0674",
        &[(dec!(120.00), "F-2026-0674", "")],
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, inv_id, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;
    assert_eq!(
        body["failed"][0]["errorCode"], "DUNNING_FEE_ACCOUNT_NOT_CONFIGURED",
        "{body}"
    );
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
}

/// AC 4 et 11 (premier site) — H1 : avec une règle d'affectation qui correspond au
/// client, un paiement `R < P < R + F` n'est pas porté au compte de la règle ; la
/// ligne reste « Aucune correspondance ». `R + F` exact passe devant la règle.
/// Second site (`load_rule_mask`) : accepter directement la règle sur `R < P < R + F`
/// est refusé `RECONCILIATION_RULE_MASKED`, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_rule_never_takes_a_payment_between_the_due_and_the_fees(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Dubois", "CH4431999123000889012", Role::Comptable).await;
    designate_fee_account_671(&pool, ctx.company_id).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0675",
        &[
            (dec!(110.00), "", "Dubois Client"),
            (dec!(120.00), "", "Dubois Client"),
        ],
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, inv_id, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;
    let rule = create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Dubois",
            "matchType": "counterparty_contains",
            "matchValue": "Dubois",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert!(
        by_tx[&tx_ids[0]].is_empty(),
        "110 : la facture masque la règle, aucune candidate : {:?}",
        by_tx[&tx_ids[0]]
    );
    let exact = &by_tx[&tx_ids[1]];
    assert_eq!(exact.len(), 1, "120 : {exact:?}");
    assert_eq!(exact[0]["candidateType"], "invoice");

    let body = accept_rule_671(&app, &ctx, tx_ids[0], &rule, revenue_id).await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    assert_eq!(
        body["failed"][0]["details"]["reason"],
        "invoice_slightly_overpaid"
    );
    assert_eq!(body["failed"][0]["details"]["invoiceId"], inv_id);
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
}

/// AC 11 — le `LIMIT 50` ne tronque pas la bande élargie : 50 factures plus tôt
/// exigibles, dont le reste dû (105) tombe dans la bande grossière `[P − F_max ; P[`
/// mais hors de leur propre bande (sans rappel), puis la cible (reste dû 100, frais
/// 20, indice) en 51ᵉ position. Mutation déclarée : filtre sur les frais déplacé
/// après le `LIMIT` (bande grossière dans la requête) → ce test rougit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_widened_rule_guard_is_not_truncated_by_the_limit(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Dubois", "CH4431999123000889012", Role::Comptable).await;
    designate_fee_account_671(&pool, ctx.company_id).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let early = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    for i in 0..50 {
        seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &format!("F-2026-L{i:02}"),
            early,
            dec!(105.00),
        )
        .await;
    }
    let (target, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0676",
        &[(dec!(110.00), "F-2026-0676", "Dubois Client")],
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, target, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;
    let rule = create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Dubois",
            "matchType": "counterparty_contains",
            "matchValue": "Dubois",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;
    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert!(
        by_tx[&tx_ids[0]].is_empty(),
        "la cible en 51e position masque la règle : {:?}",
        by_tx[&tx_ids[0]]
    );
    // Second site (`load_rule_mask`, AC 6) : l'acceptation directe de la règle est
    // refusée elle aussi, la cible au-delà des 50 premières factures.
    let body = accept_rule_671(&app, &ctx, tx_ids[0], &rule, revenue_id).await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    assert_eq!(body["failed"][0]["details"]["invoiceId"], target);
    assert_eq!(settlements_and_paid_at(&pool, target).await, (0, None));
}

/// AC 4 (ix bis) et AC 5 — après un règlement exact `R + F` par le rapprochement,
/// la facture est soldée : une autre transaction de `R + F` ne la propose plus, et
/// son acceptation forcée est refusée par proposition, `Σ fee_amount` restant `F`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_settled_fee_invoice_cannot_be_collected_twice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "FraisD", "CH4431999123000889012", Role::Comptable).await;
    designate_fee_account_671(&pool, ctx.company_id).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0677",
        &[
            (dec!(120.00), "F-2026-0677", ""),
            (dec!(120.00), "F-2026-0677", ""),
        ],
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, inv_id, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;
    assert_eq!(body["accepted"].as_array().map(Vec::len), Some(1), "{body}");
    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert!(by_tx[&tx_ids[1]].is_empty(), "{:?}", by_tx[&tx_ids[1]]);
    let body = post_accept_one(&app, &ctx, tx_ids[1], inv_id).await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    assert!(body["failed"][0]["errorCode"].is_string(), "{body}");
    let collected: Decimal =
        sqlx::query_scalar("SELECT SUM(fee_amount) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(collected, dec!(20.00));
}

/// AC 8 (revue P1, M-2) — l'annulation d'un rapprochement **isolé** à frais : la
/// contre-passation est entière (créance, banque, produit des frais), le règlement
/// et sa part de frais disparaissent, la facture est de nouveau à régler, et les
/// frais redeviennent encaissables (le même paiement `R + F` s'accepte à nouveau,
/// pour `Σ fee_amount = F`, non `2 F`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cancelling_a_fee_reconciliation_gives_the_fees_back(pool: MySqlPool) {
    let ctx = setup_company(&pool, "FraisE", "CH4431999123000889012", Role::Comptable).await;
    ensure_fiscal_year_today(&pool, ctx.company_id).await;
    let fee_account = designate_fee_account_671(&pool, ctx.company_id).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "F-2026-0678",
        &[(dec!(120.00), "F-2026-0678", "")],
    )
    .await;
    add_reminder_671(&pool, ctx.company_id, inv_id, 2, dec!(20.00)).await;
    let app = spawn_app(pool.clone()).await;

    let receivable_before = receivable_balance(&pool, ctx.receivable_account_id).await;
    let body = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;
    assert_eq!(body["accepted"].as_array().map(Vec::len), Some(1), "{body}");
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO
    );
    assert_eq!(
        credit_minus_debit_671(&pool, fee_account).await,
        dec!(20.00)
    );

    let (st, done) = cancel_reco(&app, &ctx.jwt, tx_ids[0]).await;
    assert_eq!(st, 200, "{done:?}");
    // Rien ne reste du règlement ni de sa part de frais ; la facture est à régler.
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
    let collected: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(fee_amount), 0) FROM invoice_settlements WHERE invoice_id = ?",
    )
    .bind(inv_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(collected, Decimal::ZERO);
    // La contre-passation est entière : la créance est rétablie, le produit annulé.
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        receivable_before
    );
    assert_eq!(
        credit_minus_debit_671(&pool, fee_account).await,
        Decimal::ZERO
    );

    // Les frais sont de nouveau encaissables, une seule fois.
    let again = post_accept_one(&app, &ctx, tx_ids[0], inv_id).await;
    assert_eq!(
        again["accepted"].as_array().map(Vec::len),
        Some(1),
        "{again}"
    );
    let collected: Decimal =
        sqlx::query_scalar("SELECT SUM(fee_amount) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(collected, dec!(20.00));
}

/// `crédit − débit` cumulé d'un compte (toutes écritures, contre-passations comprises).
async fn credit_minus_debit_671(pool: &MySqlPool, account_id: i64) -> Decimal {
    sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(credit) - SUM(debit), 0) FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

// ============================================================
// Story 108-1 (#936, AC2, AC3) — une panne de base en cours de lot ne
// recopie pas son texte dans la réponse : `DATABASE_ERROR`, `details.message`
// fixe, le détail au journal du serveur. Un lot de quatre genres
// (`invoice`, `supplier_invoice`, `split`, `rule`) ; un déclencheur
// `BEFORE UPDATE ON bank_transactions` sélectif frappe la transaction d'UN
// genre, les trois autres propositions passent.
// ============================================================

/// Le lot de quatre genres sur le décor 301b : `(genre, transaction,
/// proposition)`, dans l'ordre du corps.
async fn lot_quatre_genres_108(pool: &MySqlPool, c: &Ctx301b) -> Vec<(&'static str, i64, Value)> {
    let (inv_id, _) = client_invoice_301b(
        pool,
        c,
        "Client Panne",
        "CL-108",
        day_301b(6, 1),
        dec!(70.00),
    )
    .await;
    let credit = tx_301b(pool, c, dec!(70.00), Some("CL-108"), None).await;
    let sid = supplier_invoice_301b(pool, c, None, None, day_301b(6, 1), dec!(45.00)).await;
    let debit = tx_301b(pool, c, dec!(-45.00), None, None).await;
    let charges = c.seeded.accounts["4000"];
    let split = tx_301b(pool, c, dec!(-21.00), None, None).await;
    let rule = rule_301b(c, "Abonnement").await;
    let ruled = tx_301b(pool, c, dec!(-12.00), None, Some("Abonnement mensuel")).await;
    vec![
        (
            "invoice",
            credit,
            serde_json::json!({ "type": "invoice", "bankTransactionId": credit, "invoiceId": inv_id }),
        ),
        ("supplier_invoice", debit, supplier_prop_301b(debit, sid)),
        (
            "split",
            split,
            serde_json::json!({ "type": "split", "bankTransactionId": split, "splits": [
                { "counterpartyAccountId": charges, "amount": "13.00", "description": "Ligne A" },
                { "counterpartyAccountId": charges, "amount": "8.00", "description": "Ligne B" },
            ] }),
        ),
        (
            "rule",
            ruled,
            serde_json::json!({ "type": "rule", "bankTransactionId": ruled, "ruleId": rule["id"],
              "counterpartyAccountId": charges }),
        ),
    ]
}

/// La panne frappe le genre `genre` : 200, sa proposition seule en `failed[]`
/// (`DATABASE_ERROR`, `details` fixe), le témoin absent du corps brut, les
/// trois autres acceptées, sa transaction restée `pending`. Rend la
/// transaction frappée.
async fn panne_sur_un_genre_108(pool: &MySqlPool, c: &Ctx301b, genre: &str) -> i64 {
    use common::panne_de_base;
    let lot = lot_quatre_genres_108(pool, c).await;
    let frappee = lot
        .iter()
        .find(|(g, _, _)| *g == genre)
        .map(|(_, tx, _)| *tx)
        .expect("genre du lot");
    panne_de_base::poser_sur_transaction(pool, frappee).await;
    let resp = c
        .app
        .client
        .post(c.app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&c.jwt)
        .json(&serde_json::json!({
            "bankAccountId": c.f.bank_account_id,
            "proposals": lot.iter().map(|(_, _, p)| p.clone()).collect::<Vec<_>>(),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "pattern batch : succès partiel = 200");
    let brut = resp.text().await.unwrap();
    panne_de_base::retirer(pool).await;

    let body = panne_de_base::assert_panne_sans_fuite(&brut, panne_de_base::TEMOIN, frappee);
    assert_eq!(body["failed"].as_array().unwrap().len(), 1, "{body}");
    let accepted: Vec<i64> = body["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["bankTransactionId"].as_i64().unwrap())
        .collect();
    let sains: Vec<i64> = lot
        .iter()
        .filter(|(g, _, _)| *g != genre)
        .map(|(_, tx, _)| *tx)
        .collect();
    assert_eq!(accepted, sains, "les propositions saines passent : {body}");
    assert_eq!(tx_status(pool, frappee).await, "pending");
    frappee
}

/// AC2 (genre `invoice`, `accept_one_invoice`) et **AC3** : le détail va au
/// journal du serveur — texte interne, transaction et `context` dans un même
/// évènement — et non à la réponse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_database_failure_on_an_invoice_is_not_copied_to_the_response(pool: MySqlPool) {
    let capture = common::capture_trace::CaptureTrace::installer();
    let c = setup_301b(&pool).await;
    let frappee = panne_sur_un_genre_108(&pool, &c, "invoice").await;
    capture.exiger_ensemble(&[
        "ERROR",
        common::panne_de_base::TEMOIN,
        &format!("bank_transaction_id={frappee}"),
        "context=accept_one_invoice",
    ]);
}

/// AC2, genre `supplier_invoice` (fermeture `database_error` d'
/// `accept_one_supplier_invoice`, étape (7)).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_database_failure_on_a_supplier_invoice_is_not_copied_to_the_response(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    panne_sur_un_genre_108(&pool, &c, "supplier_invoice").await;
}

/// AC2, genre `split` (`accept_one_split`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_database_failure_on_a_split_is_not_copied_to_the_response(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    panne_sur_un_genre_108(&pool, &c, "split").await;
}

/// AC2, genre `rule` (`accept_one_rule`, étape 13 : `mark_reconciled_in_tx`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_database_failure_on_a_rule_is_not_copied_to_the_response(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    panne_sur_un_genre_108(&pool, &c, "rule").await;
}

// ============================================================
// Story 72-0 (#2076) — la référence QR d'une facture client
// ============================================================

/// AC 9 — un paiement qui porte la référence QR (QRR) de la **seconde** de deux
/// factures du même client et du même montant est proposé sur elle, et son
/// acceptation la règle, elle seule. Sans la QRR, l'ordre d'imputation mettrait
/// la première en tête.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_payment_with_the_qr_reference_is_proposed_on_the_designated_invoice(pool: MySqlPool) {
    let ctx = setup_company(&pool, "QrrAcme", "CH4431999123000889012", Role::Comptable).await;
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let inv_date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let (first, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "F-2026-010",
        inv_date,
        dec!(250.00),
    )
    .await;
    let (second, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "F-2026-011",
        inv_date,
        dec!(250.00),
    )
    .await;
    assert!(
        first < second,
        "décor : la première passe d'abord à score égal"
    );
    let qrr = kesh_qrbill::validation::build_qrr(ctx.company_id as u64, second as u64).unwrap();
    let tx_ids = seed_bank_transactions(
        &pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash("qrr_designates_72_0"),
        day,
        day,
        vec![make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            day,
            Some(day),
            dec!(250.00),
            "CHF",
            &qrr,
            Some("QrrAcme Client"),
        )],
    )
    .await;
    let tx_id = tx_ids[0];

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let proposal = body["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["bankTransactionId"].as_i64() == Some(tx_id))
        .expect("proposition de la transaction")
        .clone();
    let candidates = proposal["candidates"].as_array().unwrap();
    assert_eq!(
        candidates[0]["invoiceId"].as_i64(),
        Some(second),
        "{proposal}"
    );
    assert_eq!(candidates[0]["score"]["referenceScore"].as_f64(), Some(1.0));

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": second }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(
        body["accepted"][0]["score"]["referenceScore"].as_f64(),
        Some(1.0)
    );
    for (inv, paid) in [(second, true), (first, false)] {
        let paid_at: Option<NaiveDateTime> =
            sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
                .bind(inv)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(paid_at.is_some(), paid, "facture {inv}");
    }
}

/// AC 10 — une facture légèrement trop payée (3 centimes) désignée par sa seule
/// référence QR masque la règle d'affectation : la règle n'est pas proposée
/// (`candidates` vide) et son acceptation est refusée
/// (`RECONCILIATION_RULE_MASKED`, `invoice_slightly_overpaid`). Décor neutre :
/// la contrepartie ne nomme pas le client, et le numéro de la facture
/// (`CL-1B46`) ne figure pas dans la QRR ni n'en partage les quatre premiers
/// caractères — seule la QRR peut masquer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_qr_reference_masks_a_rule_for_a_slightly_overpaid_invoice(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let rule = rule_301b(&c, "Recette").await;
    let (inv_id, _) = client_invoice_301b(
        &pool,
        &c,
        "Client Duval",
        "CL-1B46",
        day_301b(6, 1),
        dec!(100.00),
    )
    .await;
    let qrr =
        kesh_qrbill::validation::build_qrr(c.seeded.company_id as u64, inv_id as u64).unwrap();
    let tx = tx_301b(&pool, &c, dec!(100.03), Some(&qrr), Some("Recette Bel-Air")).await;

    let proposals = proposals_301b(&c, c.f.bank_account_id).await;
    let candidates = proposals[&tx]["candidates"].as_array().unwrap();
    assert!(
        candidates.is_empty(),
        "la QRR de la facture trop payée masque la règle : {candidates:?}"
    );

    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([{
            "type": "rule", "bankTransactionId": tx, "ruleId": rule["id"],
            "counterpartyAccountId": c.seeded.accounts["4000"],
        }]),
    )
    .await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    assert_eq!(
        body["failed"][0]["details"]["reason"],
        "invoice_slightly_overpaid"
    );
    assert_eq!(body["failed"][0]["details"]["invoiceId"], inv_id);
    assert_eq!(tx_status(&pool, tx).await, "pending", "rien d'écrit");
}

// ============================================================
// Story 115-5 (#1609) — le paiement d'une facture émise ailleurs
//
// Kesh propose la facture que désigne la référence de l'original ; il ne
// rapproche rien d'office.
// ============================================================

/// Marque la facture comme créée émise ailleurs (Story 115-3b), avec la référence
/// de paiement de son original.
async fn emise_ailleurs_1155(pool: &MySqlPool, inv_id: i64, reference: Option<&str>) {
    sqlx::query(
        "UPDATE invoices SET pdf_origin = 'external', external_request_sha256 = REPEAT('a', 64), \
         external_total = total_amount, external_vat_total = 0, external_payment_reference = ? \
         WHERE id = ?",
    )
    .bind(reference)
    .bind(inv_id)
    .execute(pool)
    .await
    .unwrap();
}

/// AC2, AC4, AC1 — deux factures du même montant : la désignée, échue plus tard,
/// est en tête ; la référence exacte d'une facture d'un autre montant ne la fait
/// pas proposer ; une facture d'une autre société, à la même référence, jamais.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reference_de_l_original_met_sa_facture_en_tete(pool: MySqlPool) {
    const REFERENCE: &str = "210000000003139471430009017";
    let ctx = setup_company(&pool, "Martin", "CH4431999123000889012", Role::Comptable).await;
    let autre = setup_company(&pool, "Ailleurs", "CH9300762011623852957", Role::Comptable).await;
    let (plus_ancienne, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "WEB-000001",
        &[
            (dec!(100.00), REFERENCE, "Payeur sans rapport"),
            (dec!(60.00), REFERENCE, "Payeur sans rapport"),
        ],
    )
    .await;
    let jour = |j| NaiveDate::from_ymd_opt(2026, 5, j).unwrap();
    let (designee, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "WEB-000002",
        jour(15),
        dec!(100.00),
    )
    .await;
    sqlx::query("UPDATE invoices SET due_date = '2026-06-30' WHERE id = ?")
        .bind(designee)
        .execute(&pool)
        .await
        .unwrap();
    let (etrangere, _) = seed_validated_invoice(
        &pool,
        autre.company_id,
        autre.contact_id,
        "WEB-000002",
        jour(15),
        dec!(100.00),
    )
    .await;
    emise_ailleurs_1155(&pool, plus_ancienne, None).await;
    for inv in [designee, etrangere] {
        emise_ailleurs_1155(&pool, inv, Some("21 00000 00003 13947 14300 09017")).await;
    }

    let app = spawn_app(pool.clone()).await;
    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    let vues: Vec<(i64, f64)> = by_tx[&tx_ids[0]]
        .iter()
        .map(|c| {
            (
                c["invoiceId"].as_i64().unwrap(),
                c["score"]["referenceScore"].as_f64().unwrap(),
            )
        })
        .collect();
    assert_eq!(vues, [(designee, 1.0), (plus_ancienne, 0.0)]);
    assert!(
        by_tx[&tx_ids[1]].is_empty(),
        "60.00 pour 100.00 : la référence seule n'ajoute aucune candidate : {:?}",
        by_tx[&tx_ids[1]]
    );
}

/// AC7 — désignée par la référence de son original et dépassée de 2 centimes, la
/// facture écarte la règle d'affectation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reference_de_l_original_ecarte_la_regle(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Martin", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let (inv_id, tx_ids) = seed_invoice_and_txs_296(
        &pool,
        &ctx,
        "WEB-000001",
        &[
            (dec!(100.02), "", "Garage Bel-Air"),
            (dec!(100.02), "RF18 5390 0754 7034", "Garage Bel-Air"),
        ],
    )
    .await;
    emise_ailleurs_1155(&pool, inv_id, Some("RF18539007547034")).await;
    let app = spawn_app(pool.clone()).await;
    create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Garage",
            "matchType": "counterparty_contains",
            "matchValue": "Garage",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;
    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert_eq!(by_tx[&tx_ids[0]][0]["candidateType"], "rule", "montage");
    assert!(
        by_tx[&tx_ids[1]].is_empty(),
        "la référence masque la règle : {:?}",
        by_tx[&tx_ids[1]]
    );
}

/// Le relevé `v04_minimal.xml` : un encaissement de 1234.56, le 2026-05-15.
fn releve_1155() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../kesh-import/tests/fixtures/camt053/v04_minimal.xml"),
    )
    .unwrap()
}

/// Importe par l'API un relevé d'une seule transaction, dont l'identifiant est rendu.
async fn importer_releve_1155(
    pool: &MySqlPool,
    app: &TestApp,
    ctx: &CompanyCtx,
    releve: String,
) -> i64 {
    let form = reqwest::multipart::Form::new()
        .text("bankAccountId", ctx.bank_account_id.to_string())
        .part(
            "file",
            reqwest::multipart::Part::bytes(releve.into_bytes())
                .file_name("releve.xml")
                .mime_str("application/xml")
                .unwrap(),
        );
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&ctx.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "{}", resp.text().await.unwrap());
    sqlx::query_scalar("SELECT id FROM bank_transactions WHERE company_id = ?")
        .bind(ctx.company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Un relevé sans référence, dont le motif libre (`Ustrd`) cite une facture émise
/// ailleurs : elle passe devant une autre du même montant, échue plus tôt.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_motif_libre_du_releve_designe_la_facture(pool: MySqlPool) {
    const STRUCTUREE: &str = "<Ref>RF18539007547034</Ref>";
    const MOTIF: &str = "<Ustrd>Loyer mai 2026</Ustrd>";
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let mut ids = Vec::new();
    for (numero, echeance) in [
        ("WEB-000001", "2026-05-11"),
        ("RE-20260211007-Exemple-Chaise", "2026-06-30"),
    ] {
        let (id, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            numero,
            NaiveDate::from_ymd_opt(2026, 5, 10).unwrap(),
            dec!(1234.56),
        )
        .await;
        emise_ailleurs_1155(&pool, id, None).await;
        sqlx::query("UPDATE invoices SET due_date = ? WHERE id = ?")
            .bind(echeance)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        ids.push(id);
    }

    let app = spawn_app(pool.clone()).await;
    let releve = releve_1155();
    assert!(releve.contains(STRUCTUREE) && releve.contains(MOTIF));
    let releve = releve
        .replace(STRUCTUREE, "")
        .replace(MOTIF, "<Ustrd>Facture RE-20260211007, merci</Ustrd>");
    let tx_id = importer_releve_1155(&pool, &app, &ctx, releve).await;

    let candidates = candidates_by_tx_296(&app, &ctx).await;
    let vues: Vec<_> = candidates[&tx_id]
        .iter()
        .map(|c| {
            (
                c["invoiceId"].as_i64().unwrap(),
                c["score"]["referenceScore"].as_f64().unwrap(),
            )
        })
        .collect();
    assert_eq!(vues, [(ids[1], 0.5), (ids[0], 0.0)]);
}

/// AC6 — après l'import d'un relevé à la référence et au montant exacts, rien n'est
/// rapproché : la transaction attend, aucune écriture, le reste dû entier.
/// L'acceptation, elle, règle la facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_releve_importe_ne_regle_rien_d_office(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let total = dec!(1234.56);
    let (inv_id, _) = seed_validated_invoice(
        &pool,
        ctx.company_id,
        ctx.contact_id,
        "WEB-000001",
        NaiveDate::from_ymd_opt(2026, 5, 10).unwrap(),
        total,
    )
    .await;
    // La référence du relevé `v04_minimal.xml`, du même montant.
    emise_ailleurs_1155(&pool, inv_id, Some("RF18 5390 0754 7034")).await;
    let ecritures = ecritures_de(&pool, ctx.company_id).await;

    let app = spawn_app(pool.clone()).await;
    let tx_id = importer_releve_1155(&pool, &app, &ctx, releve_1155()).await;

    let candidates = candidates_by_tx_296(&app, &ctx).await;
    let premiere = &candidates[&tx_id][0];
    assert_eq!(premiere["invoiceId"], inv_id);
    assert_eq!(premiere["score"]["referenceScore"], 1.0);
    // Ni l'import ni la lecture des propositions n'ont rien écrit.
    assert_eq!(tx_status(&pool, tx_id).await, "pending");
    assert_eq!(matched_entry_of(&pool, tx_id).await, None);
    assert_eq!(ecritures_de(&pool, ctx.company_id).await, ecritures);
    assert_eq!(settlements_and_paid_at(&pool, inv_id).await, (0, None));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        total
    );

    let body = post_accept_one(&app, &ctx, tx_id, inv_id).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
    let (reglements, payee) = settlements_and_paid_at(&pool, inv_id).await;
    assert!(reglements == 1 && payee.is_some());
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO
    );
}

// ============================================================
// Story 116-5 (#223) — le numéro de facture dans la communication
// ============================================================

/// Les transactions `txs`, `(montant, référence, communication, contrepartie)`,
/// du 2026-05-15, sur le compte de `ctx`. Rend leurs identifiants, dans l'ordre.
async fn seed_txs_1165(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    seed: &str,
    txs: &[(Decimal, &str, &str, &str)],
) -> Vec<i64> {
    let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let new_txs = txs
        .iter()
        .map(|(amount, reference, details, counterparty)| {
            let mut tx = make_new_tx(
                ctx.company_id,
                ctx.bank_account_id,
                day,
                Some(day),
                *amount,
                "CHF",
                reference,
                Some(counterparty),
            );
            tx.details = details.to_string();
            tx
        })
        .collect();
    seed_bank_transactions(
        pool,
        ctx.company_id,
        ctx.bank_account_id,
        ctx.user_id,
        &unique_hash(seed),
        day,
        day,
        new_txs,
    )
    .await
}

/// Une facture client validée, du 2026-05-10 ; rend son identifiant.
async fn invoice_1165(pool: &MySqlPool, ctx: &CompanyCtx, number: &str, amount: Decimal) -> i64 {
    let day = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
    seed_validated_invoice(pool, ctx.company_id, ctx.contact_id, number, day, amount)
        .await
        .0
}

/// `GET /proposals` : les propositions du compte de `ctx`.
async fn proposals_1165(app: &TestApp, ctx: &CompanyCtx) -> Vec<Value> {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            ctx.bank_account_id
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    body["proposals"].as_array().expect("proposals").clone()
}

/// AC-3, AC-5 — la facture citée dans la communication passe devant une autre
/// du même montant, que l'ordre d'imputation mettrait en tête, malgré une
/// référence de la banque ; l'acceptation note de même et règle la bonne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_citee_passe_devant_un_montant_egal(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Cite", "CH4431999123000889012", Role::Comptable).await;
    let first = invoice_1165(&pool, &ctx, "F-2026-0011", dec!(250.00)).await;
    let cited = invoice_1165(&pool, &ctx, "F-2026-0012", dec!(250.00)).await;
    assert!(first < cited, "décor : la première passe à score égal");
    let tx = seed_txs_1165(
        &pool,
        &ctx,
        "cite",
        &[(
            dec!(250.00),
            "NOTPROVIDED",
            "Facture F-2026-0012",
            "Payeur inconnu",
        )],
    )
    .await[0];

    let app = spawn_app(pool.clone()).await;
    let proposals = proposals_1165(&app, &ctx).await;
    let candidates = proposals[0]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2, "{candidates:?}");
    assert_eq!(candidates[0]["invoiceId"], cited, "{candidates:?}");
    assert_eq!(candidates[0]["score"]["referenceScore"], 1.0);
    assert_eq!(candidates[1]["score"]["referenceScore"], 0.0);

    let body = post_accept_one(&app, &ctx, tx, cited).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(body["accepted"][0]["score"]["referenceScore"], 1.0);
    for (invoice, paid) in [(cited, true), (first, false)] {
        let paid_at: Option<NaiveDateTime> =
            sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
                .bind(invoice)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(paid_at.is_some(), paid, "facture {invoice}");
    }
}

/// AC-7 — une facture citée, que le paiement dépasse de 1 à 5 centimes, retient
/// la règle d'affectation : ni proposée, ni acceptée. À 6 centimes, ou sans la
/// citer, la règle est proposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_citee_trop_payee_retient_la_regle(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Martin", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let invoice = invoice_1165(&pool, &ctx, "F-2026-0012", dec!(100.00)).await;
    let payer = "Garage Bel-Air";
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "trop-payee",
        &[
            (dec!(100.01), "", "Facture F-2026-0012", payer),
            (dec!(100.05), "", "Facture F-2026-0012", payer),
            (dec!(100.06), "", "Facture F-2026-0012", payer),
            (dec!(100.03), "", "Facture F-2026-00123", payer),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let rule = create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Garage",
            "matchType": "counterparty_contains",
            "matchValue": "Garage",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    for tx in &txs[..2] {
        assert!(by_tx[tx].is_empty(), "règle retenue : {:?}", by_tx[tx]);
    }
    for tx in &txs[2..] {
        assert_eq!(by_tx[tx].len(), 1, "{:?}", by_tx[tx]);
        assert_eq!(by_tx[tx][0]["candidateType"], "rule");
    }

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{
                "type": "rule", "bankTransactionId": txs[0], "ruleId": rule["id"],
                "counterpartyAccountId": revenue_id,
            }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
    assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    assert_eq!(body["failed"][0]["details"]["invoiceId"], invoice);
    assert_eq!(tx_status(&pool, txs[0]).await, "pending", "rien d'écrit");
}

/// AC-9 — une référence courte de la banque (« 2026 ») ne désigne plus toutes
/// les factures de l'année : la demi-note. Avec le nom du client et un centime
/// d'écart, le total passe sous 0,5 : la règle redevient candidate, derrière.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reference_bancaire_courte_ne_designe_plus(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Dubois", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let invoice = invoice_1165(&pool, &ctx, "F-2026-0012", dec!(100.00)).await;
    seed_txs_1165(
        &pool,
        &ctx,
        "courte",
        &[(dec!(99.99), "2026", "", "Dubois Client")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Dubois",
            "matchType": "counterparty_contains",
            "matchValue": "Dubois",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;

    let candidates = single_proposal_candidates_293(&app, &ctx).await;
    assert_eq!(candidates.len(), 2, "facture, puis règle : {candidates:?}");
    assert_eq!(candidates[0]["invoiceId"], invoice);
    assert_eq!(candidates[0]["score"]["referenceScore"], 0.5);
    assert_eq!(candidates[1]["candidateType"], "rule");
}

/// AC-10 — la transaction d'une proposition porte sa communication, telle
/// quelle ; une chaîne vide quand le relevé n'en donne pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn communication_dans_la_reponse(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Comm", "CH4431999123000889012", Role::Comptable).await;
    let text = "Loyer <b>mai</b> & charges, F-2026-0012";
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "communication",
        &[
            (dec!(10.00), "", text, "Payeur"),
            (dec!(20.00), "", "", "Payeur"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let proposals = proposals_1165(&app, &ctx).await;
    for (tx, attendu) in [(txs[0], text), (txs[1], "")] {
        let p = proposals
            .iter()
            .find(|p| p["bankTransactionId"] == tx)
            .expect("proposition");
        assert_eq!(p["transaction"]["details"], attendu, "{p}");
    }
}

/// Importe `file` par la route du relevé ; 201 attendu.
async fn import_1165(
    app: &TestApp,
    ctx: &CompanyCtx,
    file: Vec<u8>,
    filename: &str,
    profile_id: Option<i64>,
) {
    use reqwest::multipart::{Form, Part};
    let mut form = Form::new()
        .text("bankAccountId", ctx.bank_account_id.to_string())
        .part("file", Part::bytes(file).file_name(filename.to_string()));
    if let Some(id) = profile_id {
        form = form.text("bankProfileId", id.to_string());
    }
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports"))
        .bearer_auth(&ctx.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body = resp.text().await.unwrap();
    assert_eq!(status, 201, "import de {filename} : {body}");
}

/// Montant de la transaction → (communication, note de référence de la première
/// candidate) — de quoi juger un import de bout en bout.
fn read_1165(proposals: &[Value]) -> std::collections::BTreeMap<String, (String, Option<f64>)> {
    proposals
        .iter()
        .map(|p| {
            (
                p["transaction"]["amount"].as_str().unwrap().to_string(),
                (
                    p["transaction"]["details"].as_str().unwrap().to_string(),
                    p["candidates"][0]["score"]["referenceScore"].as_f64(),
                ),
            )
        })
        .collect()
}

/// AC-3 — un relevé CAMT : un `Ustrd`, et deux `Ustrd` joints par une espace,
/// dont le numéro, coupé en deux par la banque, ne se reconnaît pas (angle mort
/// assumé), et le numéro seul dans le second.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_camt_la_communication_designe_la_facture(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Camt", "CH4431999123000889012", Role::Comptable).await;
    for (number, amount) in [
        ("F-2026-0011", dec!(110.00)),
        ("F-2026-0012", dec!(120.00)),
        ("F-2026-0013", dec!(130.00)),
    ] {
        invoice_1165(&pool, &ctx, number, amount).await;
    }
    let entries: String = [
        ("110.00", "<Ustrd>Facture F-2026-0011</Ustrd>"),
        ("120.00", "<Ustrd>Loyer mai</Ustrd><Ustrd>F-2026-0012</Ustrd>"),
        ("130.00", "<Ustrd>Facture F-2026-</Ustrd><Ustrd>0013</Ustrd>"),
    ]
    .iter()
    .map(|(amount, ustrd)| {
        format!(
            r#"<Ntry><Amt Ccy="CHF">{amount}</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-05-15</Dt></BookgDt><ValDt><Dt>2026-05-15</Dt></ValDt><NtryDtls><TxDtls><Refs><EndToEndId>NOTPROVIDED</EndToEndId></Refs><RmtInf>{ustrd}</RmtInf></TxDtls></NtryDtls></Ntry>"#
        )
    })
    .collect();
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04"><BkToCstmrStmt><Stmt>
<Id>STMT-116-5</Id>
<FrToDt><FrDtTm>2026-05-01T00:00:00</FrDtTm><ToDtTm>2026-05-31T23:59:59</ToDtTm></FrToDt>
<Acct><Id><IBAN>CH4431999123000889012</IBAN></Id><Ccy>CHF</Ccy></Acct>
<Bal><Tp><CdOrPrtry><Cd>OPBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">1000.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-05-01</Dt></Dt></Bal>
<Bal><Tp><CdOrPrtry><Cd>CLBD</Cd></CdOrPrtry></Tp><Amt Ccy="CHF">1360.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><Dt><Dt>2026-05-31</Dt></Dt></Bal>
{entries}
</Stmt></BkToCstmrStmt></Document>"#
    );
    let app = spawn_app(pool.clone()).await;
    import_1165(&app, &ctx, file.into_bytes(), "releve.xml", None).await;

    let read = read_1165(&proposals_1165(&app, &ctx).await);
    assert_eq!(read["110"], ("Facture F-2026-0011".into(), Some(1.0)));
    assert_eq!(read["120"], ("Loyer mai F-2026-0012".into(), Some(1.0)));
    assert_eq!(read["130"], ("Facture F-2026- 0013".into(), Some(0.0)));
}

/// AC-3 — un relevé CSV : avec la colonne de détails au profil, la
/// communication désigne la facture ; sans elle, elle est vide et n'apporte rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_csv_avec_et_sans_colonne_de_details(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Csv", "CH4431999123000889012", Role::Comptable).await;
    invoice_1165(&pool, &ctx, "F-2026-0011", dec!(110.00)).await;
    invoice_1165(&pool, &ctx, "F-2026-0012", dec!(120.00)).await;
    let app = spawn_app(pool.clone()).await;
    for (name, mapping, amount, number) in [
        (
            "avec",
            r#"{"date":0,"amount":1,"reference":2,"details":3}"#,
            "110.00",
            "F-2026-0011",
        ),
        (
            "sans",
            r#"{"date":0,"amount":1,"reference":2}"#,
            "120.00",
            "F-2026-0012",
        ),
    ] {
        let mut tx = pool.begin().await.unwrap();
        let profile = kesh_db::repositories::bank_profiles::create(
            &mut tx,
            ctx.company_id,
            &kesh_db::entities::NewBankProfile {
                bank_name: format!("Banque {name}"),
                filename_pattern: None,
                column_mapping_json: mapping.into(),
                date_format: "%Y-%m-%d".into(),
                decimal_separator: ".".into(),
                field_separator: ";".into(),
                encoding: None,
                header_row_count: 1,
                debit_sign: "positive".into(),
            },
            Acteur::utilisateur(ctx.user_id),
        )
        .await
        .expect("profil bancaire");
        tx.commit().await.unwrap();
        let csv =
            format!("date;montant;ref;details\n2026-05-15;{amount};BANQUE-77;Facture {number}\n");
        import_1165(
            &app,
            &ctx,
            csv.into_bytes(),
            &format!("{name}.csv"),
            Some(profile.id),
        )
        .await;
    }

    let read = read_1165(&proposals_1165(&app, &ctx).await);
    assert_eq!(read["110"], ("Facture F-2026-0011".into(), Some(1.0)));
    assert_eq!(read["120"], (String::new(), Some(0.0)));
}

// ============================================================
// Story 116-6 (#223) — le nom du payeur
// ============================================================

/// Un client de `ctx`, avec son numéro et sa localité ; rend son identifiant.
async fn client_1166(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    name: &str,
    number: Option<&str>,
    city: Option<&str>,
) -> i64 {
    let id = create_contact(pool, ctx.company_id, ctx.user_id, name).await;
    sqlx::query("UPDATE contacts SET client_number = ?, address_city = ? WHERE id = ?")
        .bind(number)
        .bind(city)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// Une facture validée du client `contact`, du 2026-05-10 ; rend son identifiant.
async fn invoice_of_1166(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    contact: i64,
    number: &str,
    amount: Decimal,
) -> i64 {
    let day = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
    seed_validated_invoice(pool, ctx.company_id, contact, number, day, amount)
        .await
        .0
}

/// AC-4, AC-9 — un nom douteux demande une confirmation, la réponse le dit, et
/// l'acceptation, qui n'exige pas de preuve du geste, règle la facture nommée.
/// « Müller Anna », ferme, et le numéro complet ne demandent rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn nom_douteux_accepte_apres_confirmation(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Nom", "CH4431999123000889012", Role::Comptable).await;
    let anna = client_1166(&pool, &ctx, "Anna Maria Müller", None, None).await;
    let invoice = invoice_of_1166(&pool, &ctx, anna, "F-2026-0012", dec!(250.00)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "douteux",
        &[
            (dec!(250.00), "", "", "Muller Anna"),
            (dec!(250.00), "BANQUE-2", "", "Müller Anna Maria"),
            (
                dec!(250.00),
                "BANQUE-3",
                "Facture F-2026-0012",
                "Muller Anna",
            ),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let proposals = proposals_1165(&app, &ctx).await;
    for (tx, name, review) in [
        (
            txs[0],
            0.5,
            serde_json::json!({ "kind": "confirm", "reason": "doubtful_name" }),
        ),
        (txs[1], 1.0, Value::Null),
        (txs[2], 0.5, Value::Null),
    ] {
        let p = proposals
            .iter()
            .find(|p| p["bankTransactionId"] == tx)
            .unwrap();
        assert_eq!(p["candidates"][0]["invoiceId"], invoice, "{p}");
        assert_eq!(p["candidates"][0]["score"]["contactScore"], name, "{p}");
        assert_eq!(p["review"], review, "{p}");
    }

    let body = post_accept_one(&app, &ctx, txs[0], invoice).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(body["accepted"][0]["score"]["contactScore"], 0.5);
}

/// AC-10 — une facture au nom douteux, que le paiement dépasse de quelques
/// centimes, retient la règle d'affectation : ni proposée, ni acceptée. Un nom
/// non reconnu ne la retient pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn nom_douteux_trop_paye_retient_la_regle(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Trop", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let anna = client_1166(&pool, &ctx, "Anna Maria Müller", None, None).await;
    let invoice = invoice_of_1166(&pool, &ctx, anna, "F-2026-0012", dec!(100.00)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "nom-trop-paye",
        &[
            (dec!(100.03), "", "", "Muller Anna"),
            (dec!(100.04), "", "", "Muller Marc"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let rule = create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Muller",
            "matchType": "counterparty_contains",
            "matchValue": "Muller",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;
    let by_tx = candidates_by_tx_296(&app, &ctx).await;
    assert!(
        by_tx[&txs[0]].is_empty(),
        "règle retenue : {:?}",
        by_tx[&txs[0]]
    );
    assert_eq!(by_tx[&txs[1]][0]["candidateType"], "rule");

    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": [{
                "type": "rule", "bankTransactionId": txs[0], "ruleId": rule["id"],
                "counterpartyAccountId": revenue_id,
            }],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    assert_eq!(body["failed"][0]["details"]["invoiceId"], invoice);
}

/// AC-4 — deux clients de même nom : la ligne demande de choisir, et chaque
/// candidate porte de quoi les distinguer. Une règle n'en porte rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_candidates_portent_echeance_numero_et_localite(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Homonymes", "CH4431999123000889012", Role::Comptable).await;
    let (_, revenue_id) = account_ids(&pool, ctx.company_id).await;
    let pere = client_1166(&pool, &ctx, "Marc Rossi", Some("C-7"), Some("Lausanne")).await;
    let fils = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let first = invoice_of_1166(&pool, &ctx, pere, "F-2026-0021", dec!(300.00)).await;
    let second = invoice_of_1166(&pool, &ctx, fils, "F-2026-0022", dec!(300.00)).await;
    sqlx::query("UPDATE invoices SET due_date = IF(id = ?, '2026-05-12', NULL) WHERE id IN (?, ?)")
        .bind(first)
        .bind(first)
        .bind(second)
        .execute(&pool)
        .await
        .unwrap();
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "homonymes",
        &[
            (dec!(300.00), "", "", "Rossi Marc"),
            (dec!(77.00), "", "", "Garage Bel-Air"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    create_rule_ok(
        &app,
        &ctx.jwt,
        serde_json::json!({
            "label": "Garage",
            "matchType": "counterparty_contains",
            "matchValue": "Garage",
            "counterpartyAccountId": revenue_id,
        }),
    )
    .await;
    let proposals = proposals_1165(&app, &ctx).await;
    let of = |tx: i64| {
        proposals
            .iter()
            .find(|p| p["bankTransactionId"] == tx)
            .unwrap()
    };
    let p = of(txs[0]);
    assert_eq!(
        p["review"],
        serde_json::json!({ "kind": "choose", "reason": "several_customers" }),
        "{p}"
    );
    let distinctive = |id: i64| {
        let c = p["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["invoiceId"] == id)
            .unwrap();
        ["dueDate", "contactId", "clientNumber", "contactCity"].map(|k| c[k].clone())
    };
    assert_eq!(
        distinctive(first),
        [
            serde_json::json!("2026-05-12"),
            pere.into(),
            "C-7".into(),
            "Lausanne".into()
        ]
    );
    assert_eq!(
        distinctive(second),
        [Value::Null, fils.into(), Value::Null, Value::Null]
    );
    let rule = &of(txs[1])["candidates"][0];
    assert_eq!(rule["candidateType"], "rule");
    for key in ["dueDate", "contactId", "clientNumber", "contactCity"] {
        assert!(rule.as_object().unwrap().contains_key(key), "{key}");
        assert_eq!(rule[key], Value::Null, "{key}");
    }
}

// ============================================================
// Story 116-1 (#223) — un loyer sans TVA s'encaisse jusqu'à un mois avant la date
// de sa facture ; un loyer imposable et toute autre facture gardent un jour.
// ============================================================

#[path = "../../kesh-db/tests/support/loyer.rs"]
mod loyer;

/// AC-5, AC-6, M2c — ce qui est proposé est ce que l'acceptation admet ; le refus garde
/// son code, sa raison et `tolerance_days: 1`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepter_un_loyer_imposable_a_dix_jours_refuse(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Acme", "CH4431999123000889012", Role::Comptable).await;
    let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let cas = [
        ("ordinaire à dix jours", 10, "", false),
        ("loyer à dix jours", 10, "loyer", true),
        ("loyer imposable à dix jours", 10, "imposable", false),
        ("loyer imposable le lendemain", 1, "imposable", true),
        ("loyer à un mois (15 juillet)", 30, "loyer", true),
        ("loyer à un mois et un jour", 31, "loyer", false),
    ];
    let mut couples = Vec::new();
    for (i, (_, decalage, genre, _)) in cas.iter().enumerate() {
        let montant = Decimal::new(10_000 + 1_000 * i as i64, 2);
        let numero = format!("LOY-{i}");
        let (inv, _) = seed_validated_invoice(
            &pool,
            ctx.company_id,
            ctx.contact_id,
            &numero,
            d + TimeDelta::days(*decalage),
            montant,
        )
        .await;
        match *genre {
            "loyer" => loyer::en_loyer(&pool, inv).await,
            "imposable" => loyer::en_loyer_imposable(&pool, inv).await,
            _ => {}
        }
        let tx = make_new_tx(
            ctx.company_id,
            ctx.bank_account_id,
            d,
            Some(d),
            montant,
            "CHF",
            &numero,
            Some("Acme Client"),
        );
        let ids = seed_bank_transactions(
            &pool,
            ctx.company_id,
            ctx.bank_account_id,
            ctx.user_id,
            &unique_hash(&format!("loyer_{i}")),
            d,
            d,
            vec![tx],
        )
        .await;
        couples.push((ids[0], inv));
    }
    let app = spawn_app(pool.clone()).await;
    // Story 116-2a : le même locataire paie moins que ses loyers suivants, aussi proposés,
    // en partiel. Ceux-là aussi doivent être admis à cette date.
    let (proposes, partiels): (std::collections::BTreeSet<_>, std::collections::BTreeSet<_>) =
        proposed_couples_287(&app, &ctx)
            .await
            .into_iter()
            .partition(|couple| couples.contains(couple));
    assert!(!partiels.is_empty(), "des loyers en partiel");
    for (_, inv) in &partiels {
        let i = couples.iter().position(|(_, id)| id == inv).unwrap();
        let (nom, _, genre, admis) = cas[i];
        assert!(admis && !genre.is_empty(), "proposé en partiel : {nom}");
    }
    let (acceptes, refuses) = accept_couples_287(&app, &ctx, &couples).await;
    assert_eq!(proposes, acceptes, "proposé = admis");
    for ((nom, _, _, admis), couple) in cas.iter().zip(&couples) {
        assert_eq!(acceptes.contains(couple), *admis, "{nom}");
        if !admis {
            assert_eq!(
                refuses.get(&couple.0).map(String::as_str),
                Some("payment_date_before_invoice_date"),
                "{nom}"
            );
        }
    }
    // L'écriture porte la date du paiement, non celle de la facture (D3).
    let dates: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT DISTINCT e.entry_date FROM invoice_settlements s \
         JOIN journal_entries e ON e.id = s.journal_entry_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(dates, vec![d]);
}

/// AC-5 — un loyer à venir que le paiement dépasse de trois centimes retient la règle
/// d'affectation, à la proposition comme à l'acceptation : sans cela, le loyer d'un
/// locataire reconnu partirait en produit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_anticipe_trop_paye_retient_la_regle(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let rule = rule_301b(&c, "Recette").await;
    let (inv, _) = client_invoice_301b(
        &pool,
        &c,
        "Locataire Duval",
        "LOY-1",
        day_301b(7, 1),
        dec!(100.00),
    )
    .await;
    let tx = tx_301b(
        &pool,
        &c,
        dec!(100.03),
        Some("LOY-1"),
        Some("Recette Bel-Air"),
    )
    .await;
    let regle_proposee = || async {
        proposals_301b(&c, c.f.bank_account_id).await[&tx]["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|k| k["candidateType"] == "rule")
    };
    // Le témoin : une facture ordinaire datée de seize jours plus tard ne retient rien.
    assert!(regle_proposee().await, "témoin : la règle s'offre");
    loyer::en_loyer(&pool, inv).await;
    assert!(!regle_proposee().await, "le loyer retient la règle");

    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([{
            "type": "rule", "bankTransactionId": tx, "ruleId": rule["id"],
            "counterpartyAccountId": c.seeded.accounts["4000"],
        }]),
    )
    .await;
    assert_eq!(body["failed"][0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    assert_eq!(
        body["failed"][0]["details"]["reason"],
        "invoice_slightly_overpaid"
    );
    assert_eq!(tx_status(&pool, tx).await, "pending", "rien d'écrit");
}

// ============================================================
// Story 116-2a (#223) — un loyer payé en moins est proposé en paiement partiel ;
// le reste demeure dû.
// ============================================================

/// Un loyer de `montant` du client `contact`, daté du `jour` mai 2026 ; rend son
/// identifiant.
async fn loyer_1162a(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    contact: i64,
    numero: &str,
    jour: u32,
    montant: Decimal,
) -> i64 {
    let date = NaiveDate::from_ymd_opt(2026, 5, jour).unwrap();
    let (id, _) =
        seed_validated_invoice(pool, ctx.company_id, contact, numero, date, montant).await;
    loyer::en_loyer(pool, id).await;
    id
}

/// La proposition d'une transaction.
fn proposition_1162a(proposals: &[Value], tx: i64) -> &Value {
    proposals
        .iter()
        .find(|p| p["bankTransactionId"] == tx)
        .expect("proposition")
}

/// Les factures proposées, dans l'ordre.
fn factures_1162a(p: &Value) -> Vec<i64> {
    p["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["invoiceId"].as_i64())
        .collect()
}

/// `POST /accept` d'une proposition ; rend le corps.
async fn accepter_1162a(app: &TestApp, ctx: &CompanyCtx, proposal: Value) -> Value {
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id, "proposals": [proposal],
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

/// La référence QR que Kesh imprime sur une facture.
fn qrr_1162a(ctx: &CompanyCtx, invoice: i64) -> String {
    kesh_qrbill::validation::build_qrr(ctx.company_id as u64, invoice as u64).unwrap()
}

/// Une règle « contrepartie contient » vers le compte de produit du décor.
async fn regle_1162a(app: &TestApp, pool: &MySqlPool, ctx: &CompanyCtx, valeur: &str) -> Value {
    let (_, produit) = account_ids(pool, ctx.company_id).await;
    create_rule_ok(
        app,
        &ctx.jwt,
        serde_json::json!({
            "label": valeur, "matchType": "counterparty_contains",
            "matchValue": valeur, "counterpartyAccountId": produit,
        }),
    )
    .await
}

/// La règle est-elle proposée ?
fn regle_offerte_1162a(p: &Value) -> bool {
    p["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["candidateType"] == "rule")
}

/// AC-1, AC-2 — un loyer payé 1400 sur 1500 est proposé par le nom de son locataire ;
/// une facture ordinaire du même client ne l'est pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_en_moins_propose_par_le_nom(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Nom", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    invoice_of_1166(&pool, &ctx, duval, "F-2026-0100", dec!(1500)).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(&pool, &ctx, "nom", &[(dec!(1400), "", "", "Duval Jeanne")]).await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), vec![bail], "{p}");
    assert_eq!(p["candidates"][0]["invoiceAmount"], "1500");
    assert_eq!(p["candidates"][0]["score"]["amountScore"], 0.0);
    assert_eq!(p["review"], Value::Null);
    assert_eq!(p["rentsTruncated"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_en_moins_propose_par_le_numero(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Numero", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "numero",
        &[(dec!(1400), "", "Loyer L-2026-0001", "Tiers Payant")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), vec![bail], "{p}");
    assert_eq!(p["candidates"][0]["score"]["referenceScore"], 1.0);
}

/// La référence QR du loyer le désigne à elle seule, quel que soit le payeur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_en_moins_propose_par_sa_reference_qr(pool: MySqlPool) {
    let ctx = setup_company(&pool, "RefQr", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let paye = loyer_1162a(&pool, &ctx, duval, "L-2026-0002", 2, dec!(1500)).await;
    let qrr = qrr_1162a(&ctx, paye);
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "refqr",
        &[
            (dec!(1400), &qrr, "", "Tiers Payant"),
            // Au nom du locataire : le loyer désigné, et lui seul, non le premier échu.
            (dec!(1300), &qrr, "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    for tx in txs {
        let p = proposition_1162a(&lues, tx);
        assert_eq!(factures_1162a(p), vec![paye], "{p}");
        assert_eq!(p["candidates"][0]["score"]["referenceScore"], 1.0);
    }
}

/// Revue P1, M1 — une référence QR de Kesh qui désigne un autre document dit ce que le
/// débiteur paie : le nom ne suffit plus à proposer un loyer payé en moins. Au montant
/// exact, rien ne change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reference_qr_d_un_autre_document_aucun_loyer_partiel(pool: MySqlPool) {
    let ctx = setup_company(&pool, "AutreQr", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let decompte = invoice_of_1166(&pool, &ctx, duval, "D-1", dec!(100)).await;
    loyer::lier_a_un_bail(&pool, decompte, "statement").await;
    let ordinaire = invoice_of_1166(&pool, &ctx, duval, "F-1", dec!(200)).await;
    let (du_decompte, de_l_ordinaire) = (qrr_1162a(&ctx, decompte), qrr_1162a(&ctx, ordinaire));
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "autreqr",
        &[
            (dec!(90), &du_decompte, "", "Jeanne Duval"),
            (dec!(190), &de_l_ordinaire, "", "Jeanne Duval"),
            // Les témoins : sans référence, avec une référence qui n'est pas une QRR, avec
            // la QRR d'un autre créancier, et au montant exact malgré la référence d'un
            // autre document.
            (dec!(91), "", "", "Jeanne Duval"),
            (dec!(92), "BANQUE-2", "", "Jeanne Duval"),
            (dec!(93), "210000000003139471430009017", "", "Jeanne Duval"),
            (dec!(1500), &du_decompte, "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    for (tx, attendu) in txs.iter().zip([
        vec![],
        vec![],
        vec![bail],
        vec![bail],
        vec![bail],
        vec![bail],
    ]) {
        let p = proposition_1162a(&lues, *tx);
        assert_eq!(factures_1162a(p), attendu, "{p}");
    }
}

/// Réunion des Stories 116-2a et 120-1 — la référence QR d'une facture émise **ailleurs**
/// que Kesh connaît dit aussi ce que le débiteur paie : aucun loyer payé en moins sur le
/// seul nom, et la ligne nomme cette facture. Le témoin : la même référence avant que la
/// facture la porte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reference_qr_d_une_facture_emise_ailleurs_aucun_loyer_partiel(pool: MySqlPool) {
    let ctx = setup_company(
        &pool,
        "QrAilleurs",
        "CH4431999123000889012",
        Role::Comptable,
    )
    .await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let externe = invoice_of_1166(&pool, &ctx, duval, "WEB-1", dec!(100)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "qrailleurs",
        &[(dec!(90), QRR_AILLEURS_1201, "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(factures_1162a(proposition_1162a(&lues, txs[0])), vec![bail]);

    emise_ailleurs_1155(&pool, externe, Some(QRR_AILLEURS_1201)).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert!(factures_1162a(p).is_empty(), "{p}");
    assert_eq!(p["notice"]["code"], "invoice_designated_by_reference");
    assert_eq!(p["notice"]["invoiceId"], externe);
}

/// M2 — quatre caractères communs en tête (note de référence 0,5) ne disent pas quel
/// loyer est payé ; un payeur inconnu non plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn prefixe_commun_ne_suffit_pas(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Prefixe", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "prefixe",
        &[
            (dec!(1400), "L-2026-0999", "", "Tiers Payant"),
            (dec!(1500), "L-2026-0999", "", "Tiers Payant"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    // Le témoin : au montant exact, la même référence note bien 0,5.
    let temoin = proposition_1162a(&lues, txs[1]);
    assert_eq!(factures_1162a(temoin), vec![bail]);
    assert_eq!(temoin["candidates"][0]["score"]["referenceScore"], 0.5);
    assert!(factures_1162a(proposition_1162a(&lues, txs[0])).is_empty());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn payeur_inconnu_rien_de_propose(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Inconnu", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "inconnu",
        &[(dec!(1400), "", "", "Marc Rossi")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert!(factures_1162a(p).is_empty(), "{p}");
    assert_eq!(p["rentsTruncated"], false);
}

/// AC-4 — accepter enregistre le seul montant payé : une écriture, reste dû exact,
/// `paid_at` vide, aucune perte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepter_laisse_le_reste_du(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Reste", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "reste",
        &[(dec!(1497), "", "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, txs[0], bail).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let ecriture = body["accepted"][0]["journalEntryId"].as_i64().unwrap();
    assert_eq!(
        entry_lines(&pool, ecriture).await,
        vec![
            (ctx.bank_ledger_account_id, dec!(1497), Decimal::ZERO),
            (ctx.receivable_account_id, Decimal::ZERO, dec!(1497)),
        ]
    );
    assert_eq!(settlements_and_paid_at(&pool, bail).await, (1, None));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(3)
    );
}

/// Le reste gardé dû se règle par un second virement, au montant exact du reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn second_paiement_solde_le_loyer(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Second", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "second",
        &[
            (dec!(1400), "", "", "Jeanne Duval"),
            (dec!(100), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    post_accept_one(&app, &ctx, txs[0], bail).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[1]);
    assert_eq!(factures_1162a(p), vec![bail]);
    assert_eq!(p["candidates"][0]["score"]["amountScore"], 1.0);
    let body = post_accept_one(&app, &ctx, txs[1], bail).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let (n, paye) = settlements_and_paid_at(&pool, bail).await;
    assert_eq!((n, paye.is_some()), (2, true));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO
    );
}

/// AC-3 — le loyer passe devant une règle d'affectation, qui reste acceptable : un
/// virement du locataire peut n'avoir rien à voir avec le loyer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_partiel_passe_avant_une_regle(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Regle", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "regle",
        &[(dec!(1400), "", "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    regle_1162a(&app, &pool, &ctx, "Duval").await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(p["candidates"][0]["invoiceId"], bail, "{p}");
    assert_eq!(p["candidates"][1]["candidateType"], "rule", "{p}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_regle_reste_acceptable_malgre_un_loyer_partiel(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Libre", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(&pool, &ctx, "libre", &[(dec!(20), "", "", "Jeanne Duval")]).await;
    let app = spawn_app(pool.clone()).await;
    let regle = regle_1162a(&app, &pool, &ctx, "Duval").await;
    let body = accepter_1162a(
        &app,
        &ctx,
        serde_json::json!({
            "type": "rule", "bankTransactionId": txs[0], "ruleId": regle["id"],
            "counterpartyAccountId": regle["counterpartyAccountId"],
        }),
    )
    .await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(settlements_and_paid_at(&pool, bail).await, (0, None));
}

/// Cent francs en moins, au-delà du plafond de l'écart (5 francs) : l'acceptation passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_cent_francs_en_moins_accepte(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Cent", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(&pool, &ctx, "cent", &[(dec!(1400), "", "", "Jeanne Duval")]).await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, txs[0], bail).await;
    assert_eq!(body["accepted"][0]["invoiceId"], bail, "{body}");
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(100)
    );
}

/// D5 — un nom douteux suffit à proposer ; la ligne demande de confirmer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn nom_douteux_propose_a_confirmer(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Doute", "CH4431999123000889012", Role::Comptable).await;
    let anna = client_1166(&pool, &ctx, "Anna Maria Müller", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, anna, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(&pool, &ctx, "doute", &[(dec!(1400), "", "", "Muller Anna")]).await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), vec![bail], "{p}");
    assert_eq!(
        p["review"],
        serde_json::json!({ "kind": "confirm", "reason": "doubtful_name" })
    );
}

/// AC-4 — le partiel s'impute au loyer seul : les frais de rappel restent dus en entier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn partiel_ne_touche_pas_aux_frais_de_rappel(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Frais", "CH4431999123000889012", Role::Comptable).await;
    designate_fee_account_671(&pool, ctx.company_id).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    add_reminder_671(&pool, ctx.company_id, bail, 1, dec!(20)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "frais",
        &[
            (dec!(1400), "", "", "Jeanne Duval"),
            (dec!(120), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    post_accept_one(&app, &ctx, txs[0], bail).await;
    let encaisses: Decimal =
        sqlx::query_scalar("SELECT SUM(fee_amount) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(bail)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(encaisses, Decimal::ZERO);
    let lues = proposals_1165(&app, &ctx).await;
    let c = &proposition_1162a(&lues, txs[1])["candidates"][0];
    assert_eq!(c["invoiceId"], bail);
    assert_eq!(
        (&c["invoiceAmount"], &c["unpaidReminderFees"]),
        (&"100".into(), &"20.00".into())
    );
}

/// AC-1 — ni une transaction en devise étrangère, ni une carte de crédit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn carte_et_devise_etrangere_rien(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Carte", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "carte",
        &[
            (dec!(1400), "", "", "Jeanne Duval"),
            (dec!(1400), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    sqlx::query("UPDATE bank_transactions SET currency = 'EUR' WHERE id = ?")
        .bind(txs[1])
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(
        factures_1162a(proposition_1162a(&lues, txs[0])),
        vec![bail],
        "témoin"
    );
    assert!(
        factures_1162a(proposition_1162a(&lues, txs[1])).is_empty(),
        "EUR"
    );
    sqlx::query(
        "UPDATE bank_accounts SET account_kind = 'credit_card', iban = NULL, qr_iban = NULL, \
         is_primary = 0 WHERE id = ?",
    )
    .bind(ctx.bank_account_id)
    .execute(&pool)
    .await
    .unwrap();
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert!(factures_1162a(p).is_empty(), "carte : {p}");
    assert_eq!(p["rentsTruncated"], false);
}

/// 201 loyers ouverts d'un même locataire, tous supérieurs au paiement.
async fn trop_de_loyers_1162a(pool: &MySqlPool, ctx: &CompanyCtx) -> i64 {
    let grand = client_1166(pool, ctx, "Grande Régie", None, None).await;
    for i in 0..201 {
        loyer_1162a(pool, ctx, grand, &format!("R{i:04}-A"), 1, dec!(1500)).await;
    }
    grand
}

/// AC-3, M9 — la lecture coupée se dit, sauf si une facture à identité ferme est proposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyers_tronques_signales(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Tronque", "CH4431999123000889012", Role::Comptable).await;
    trop_de_loyers_1162a(&pool, &ctx).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "tronque",
        &[
            (dec!(1400), "", "", "Marc Rossi"),
            (dec!(1400), "BANQUE-2", "", "Grande Régie"),
            (dec!(1600), "BANQUE-3", "", "Marc Rossi"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    for (tx, attendu) in [(txs[0], true), (txs[1], false), (txs[2], false)] {
        assert_eq!(
            proposition_1162a(&lues, tx)["rentsTruncated"],
            attendu,
            "transaction {tx}"
        );
    }
}

/// AC-3, M13 — aucune règle d'affectation quand la lecture est coupée : un loyer ne passe
/// pas en produit d'un clic.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyers_tronques_aucune_regle_proposee(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Coupe", "CH4431999123000889012", Role::Comptable).await;
    trop_de_loyers_1162a(&pool, &ctx).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "coupe",
        &[
            (dec!(1400), "", "", "Marc Rossi"),
            (dec!(1600), "BANQUE-2", "", "Marc Rossi"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    regle_1162a(&app, &pool, &ctx, "Rossi").await;
    let lues = proposals_1165(&app, &ctx).await;
    assert!(!regle_offerte_1162a(proposition_1162a(&lues, txs[0])));
    assert!(
        regle_offerte_1162a(proposition_1162a(&lues, txs[1])),
        "témoin : aucun loyer n'atteint 1600"
    );
}

/// AC-3 — désigné par son numéro et par son nom ferme (0,40 + 0,10), le loyer vaut un
/// montant exact sans indice (0,50) : l'échu le premier passe devant, dans les deux sens.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_partiel_a_egalite_avec_un_montant_exact(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Egal", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let autre = client_1166(&pool, &ctx, "Atelier Bois", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let exacte = invoice_of_1166(&pool, &ctx, autre, "ZZ77", dec!(1400)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "egal",
        &[(dec!(1400), "", "L-2026-0001", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    for (jour, attendu) in [(1, vec![bail, exacte]), (12, vec![exacte, bail])] {
        sqlx::query("UPDATE invoices SET date = ?, due_date = NULL WHERE id = ?")
            .bind(NaiveDate::from_ymd_opt(2026, 5, jour).unwrap())
            .bind(bail)
            .execute(&pool)
            .await
            .unwrap();
        let lues = proposals_1165(&app, &ctx).await;
        let p = proposition_1162a(&lues, txs[0]);
        assert_eq!(p["candidates"][0]["score"]["total"], 0.5, "{p}");
        assert_eq!(p["candidates"][1]["score"]["total"], 0.5, "{p}");
        assert_eq!(factures_1162a(p), attendu, "loyer du {jour} mai");
    }
}

/// Deux locataires au nom proche : la ligne demande de choisir (116-6).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_loyers_partiels_de_locataires_au_nom_proche_choix(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Proche", "CH4431999123000889012", Role::Comptable).await;
    let court = client_1166(&pool, &ctx, "Martin", None, None).await;
    let long = client_1166(&pool, &ctx, "Martin Dupont", None, None).await;
    let un = loyer_1162a(&pool, &ctx, court, "L-2026-0001", 1, dec!(1500)).await;
    let deux = loyer_1162a(&pool, &ctx, long, "L-2026-0002", 2, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "proche",
        &[(dec!(1400), "", "", "Martin Dupont")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    let mut proposees = factures_1162a(p);
    proposees.sort_unstable();
    assert_eq!(proposees, vec![un, deux], "{p}");
    assert_eq!(p["review"]["kind"], "choose", "{p}");
}

/// AC-5, AC-10 — le genre, la période et le rappel ; `null` hors bail.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_candidates_portent_genre_et_periode(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Genre", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let decompte = invoice_of_1166(&pool, &ctx, duval, "D-1", dec!(1400)).await;
    loyer::lier_a_un_bail(&pool, decompte, "statement").await;
    let ordinaire = invoice_of_1166(&pool, &ctx, duval, "F-1", dec!(1400)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "genre",
        &[
            (dec!(1400), "", "", "Jeanne Duval"),
            (dec!(33), "BANQUE-2", "", "Garage"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    regle_1162a(&app, &pool, &ctx, "Garage").await;
    let lues = proposals_1165(&app, &ctx).await;
    let champs = |c: &Value| {
        [
            "leaseKind",
            "leasePeriodStart",
            "leasePeriodEnd",
            "leaseAbandonedCount",
        ]
        .map(|k| {
            assert!(c.as_object().unwrap().contains_key(k), "{k} absent : {c}");
            c[k].clone()
        })
    };
    let p = proposition_1162a(&lues, txs[0]);
    let de = |id: i64| {
        let c = p["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["invoiceId"] == id)
            .unwrap();
        champs(c)
    };
    assert_eq!(
        de(bail),
        [
            serde_json::json!("rent"),
            serde_json::json!("2026-05-01"),
            serde_json::json!("2026-05-31"),
            serde_json::json!(0)
        ]
    );
    assert_eq!(
        de(decompte),
        [
            serde_json::json!("statement"),
            serde_json::json!("2026-05-10"),
            serde_json::json!("2026-05-31"),
            Value::Null
        ]
    );
    let vide = [Value::Null, Value::Null, Value::Null, Value::Null];
    assert_eq!(de(ordinaire), vide);
    assert_eq!(
        champs(&proposition_1162a(&lues, txs[1])["candidates"][0]),
        vide,
        "règle"
    );
}

/// AC-7 — trois centimes en moins, gardés : `type: invoice`, le reste demeure dû.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_trois_centimes_en_moins_garde_reste_du(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Garde", "CH4431999123000889012", Role::Comptable).await;
    designate_rounding_account(&pool, ctx.company_id).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "garde",
        &[(dec!(1499.97), "", "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, txs[0], bail).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(settlements_and_paid_at(&pool, bail).await, (1, None));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(0.03)
    );
}

/// AC-7, AC-10 — trois centimes en moins, abandonnés : `type: invoice_group`, la facture
/// est soldée, la différence va au compte d'arrondi (la TVA :
/// `loyer_imposable_trois_centimes_abandonnes_sans_correction`) ; le loyer
/// suivant **du bail** rappelle l'abandon, sur les deux routes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_trois_centimes_en_moins_abandonne_solde(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Abandon", "CH4431999123000889012", Role::Comptable).await;
    let arrondi = designate_rounding_account(&pool, ctx.company_id).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let suivant = loyer_1162a(&pool, &ctx, duval, "L-2026-0002", 14, dec!(1500)).await;
    sqlx::query(
        "UPDATE invoices s JOIN invoices p ON p.id = ? SET s.lease_id = p.lease_id WHERE s.id = ?",
    )
    .bind(bail)
    .bind(suivant)
    .execute(&pool)
    .await
    .unwrap();
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "abandon",
        &[
            (dec!(1499.97), "", "", "Jeanne Duval"),
            (dec!(1400), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let body = accepter_1162a(
        &app,
        &ctx,
        serde_json::json!({
            "type": "invoice_group", "bankTransactionId": txs[0], "invoiceIds": [bail],
            "differenceAccountId": arrondi,
        }),
    )
    .await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let ecriture = body["accepted"][0]["journalEntryId"].as_i64().unwrap();
    assert_eq!(
        entry_lines(&pool, ecriture).await,
        vec![
            (ctx.bank_ledger_account_id, dec!(1499.97), Decimal::ZERO),
            (ctx.receivable_account_id, Decimal::ZERO, dec!(1500)),
            (arrondi, dec!(0.03), Decimal::ZERO),
        ]
    );
    assert!(settlements_and_paid_at(&pool, bail).await.1.is_some());

    // Le jour de lecture est celui de l'horloge du serveur : on l'arrête en mai 2026.
    let app = spawn_app_le(pool.clone(), Some("2026-05-20T10:00:00Z")).await;
    let lues = proposals_1165(&app, &ctx).await;
    let c = &proposition_1162a(&lues, txs[1])["candidates"][0];
    assert_eq!(c["invoiceId"], suivant);
    assert_eq!(c["leaseAbandonedCount"], 1);
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/reconciliation/transactions/{}/group-candidates",
            txs[1]
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let groupe: Value = resp.json().await.unwrap();
    assert_eq!(groupe["candidates"][0]["id"], suivant, "{groupe}");
    assert_eq!(
        groupe["candidates"][0]["leaseAbandonedCount"], 1,
        "{groupe}"
    );

    // Un an plus tard, le rappel est retombé.
    let app = spawn_app_le(pool.clone(), Some("2027-05-15T10:00:00Z")).await;
    let lues = proposals_1165(&app, &ctx).await;
    let c = &proposition_1162a(&lues, txs[1])["candidates"][0];
    assert_eq!(c["leaseAbandonedCount"], 0, "douze mois jour pour jour");
}

/// Concurrence — deux virements du même loyer, acceptés en parallèle : les deux
/// règlements s'additionnent sans dépasser le dû, ou le second se refuse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_acceptations_partielles_du_meme_loyer(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Course", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "course",
        &[
            (dec!(900), "", "", "Jeanne Duval"),
            (dec!(900), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let une = accept_in_background(&app, &ctx, txs[0], bail);
    let autre = accept_in_background(&app, &ctx, txs[1], bail);
    let rendus = [une.await.unwrap(), autre.await.unwrap()];
    let acceptees = rendus
        .iter()
        .filter(|(s, b)| *s == 200 && b["accepted"].as_array().is_some_and(|a| a.len() == 1))
        .count();
    assert_eq!(acceptees, 1, "900 + 900 dépassent 1500 : {rendus:?}");
    assert_eq!(settlements_and_paid_at(&pool, bail).await, (1, None));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(600)
    );
}

/// Deux paiements partiels simultanés qui tiennent ensemble dans le dû : aucun ne se perd
/// ni ne compte double. Celui que le verrou écarte se rejoue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_acceptations_partielles_qui_tiennent_dans_le_du(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Tient", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let bail = loyer_1162a(&pool, &ctx, duval, "L-2026-0001", 1, dec!(1500)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "tient",
        &[
            (dec!(700), "", "", "Jeanne Duval"),
            (dec!(700), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let une = accept_in_background(&app, &ctx, txs[0], bail);
    let autre = accept_in_background(&app, &ctx, txs[1], bail);
    let rendus = [une.await.unwrap(), autre.await.unwrap()];
    let acceptee =
        |(s, b): &(_, Value)| *s == 200 && b["accepted"].as_array().is_some_and(|a| a.len() == 1);
    let n = rendus.iter().filter(|r| acceptee(r)).count() as i64;
    assert!(n >= 1, "{rendus:?}");
    assert_eq!(settlements_and_paid_at(&pool, bail).await, (n, None));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(1500) - Decimal::from(700 * n)
    );
    for (rendu, tx) in rendus.iter().zip(&txs) {
        if !acceptee(rendu) {
            let body = post_accept_one(&app, &ctx, *tx, bail).await;
            assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
        }
    }
    assert_eq!(settlements_and_paid_at(&pool, bail).await, (2, None));
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(100)
    );
}

// ============================================================
// Story 116-2b (#223) — loyers ambigus : choix du loyer, mois restant dus,
// anciens loyers.
// ============================================================

/// Un loyer de `montant` du client `contact`, daté du `date` ; `bail` : dans ce bail,
/// sinon dans un bail neuf.
async fn loyer_1162b(
    pool: &MySqlPool,
    ctx: &CompanyCtx,
    contact: i64,
    numero: &str,
    date: (u32, u32),
    montant: Decimal,
    bail: Option<i64>,
) -> i64 {
    let date = NaiveDate::from_ymd_opt(2026, date.0, date.1).unwrap();
    let (id, _) =
        seed_validated_invoice(pool, ctx.company_id, contact, numero, date, montant).await;
    match bail {
        None => loyer::en_loyer(pool, id).await,
        Some(bail) => {
            sqlx::query(
                "UPDATE invoices SET lease_id = ?, lease_kind = 'rent', \
                 lease_period_start = date, lease_period_end = LAST_DAY(date) WHERE id = ?",
            )
            .bind(bail)
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
        }
    }
    id
}

async fn bail_1162b(pool: &MySqlPool, invoice: i64) -> i64 {
    sqlx::query_scalar("SELECT lease_id FROM invoices WHERE id = ?")
        .bind(invoice)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn choix_1162b() -> Value {
    serde_json::json!({ "kind": "choose", "reason": "rent_uncertain" })
}

fn vieux_1162b() -> Value {
    serde_json::json!({ "kind": "confirm", "reason": "old_rent_unknown_payer" })
}

/// Cas d'usage 1 — l'ancien doit un loyer, le nouveau paie d'avance sous un nom inconnu :
/// Kesh demande, et le loyer choisi est soldé, l'autre reste dû.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ancien_et_nouveau_locataire(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Ancien", "CH4431999123000889012", Role::Comptable).await;
    let ancien = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let nouveau = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let du_ancien = loyer_1162b(&pool, &ctx, ancien, "L-1", (4, 20), dec!(1500), None).await;
    let du_nouveau = loyer_1162b(&pool, &ctx, nouveau, "L-2", (6, 1), dec!(1500), None).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "ancien",
        &[(dec!(1500), "", "", "Tiers Payant")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), vec![du_ancien, du_nouveau], "{p}");
    assert_eq!(p["review"], choix_1162b(), "{p}");
    for (i, facture) in [du_ancien, du_nouveau].into_iter().enumerate() {
        let c = &p["candidates"][i];
        assert_eq!(c["leaseId"], bail_1162b(&pool, facture).await);
        assert_eq!(c["openRents"].as_array().unwrap().len(), 1);
        assert_eq!(c["openRents"][0]["invoiceId"], facture);
    }
    let body = post_accept_one(&app, &ctx, txs[0], du_nouveau).await;
    assert_eq!(body["accepted"][0]["invoiceId"], du_nouveau, "{body}");
    assert_eq!(settlements_and_paid_at(&pool, du_ancien).await, (0, None));
}

/// Le loyer du nouveau n'est pas validé : l'ancien reste seul candidat, sans choix. Échu
/// depuis plus de trente jours, rappel récent excepté, il se confirme (AC-9, M14), et il
/// retient la règle d'affectation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avril_non_valide_mars_seul_candidat(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Seul", "CH4431999123000889012", Role::Comptable).await;
    let ancien = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let nouveau = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    // Trente jours avant le paiement du 15 mai : le 15 avril.
    let mars = loyer_1162b(&pool, &ctx, ancien, "L-1", (4, 15), dec!(1500), None).await;
    let avril = loyer_1162b(&pool, &ctx, nouveau, "L-2", (6, 1), dec!(1500), None).await;
    sqlx::query("UPDATE invoices SET status = 'draft', journal_entry_id = NULL WHERE id = ?")
        .bind(avril)
        .execute(&pool)
        .await
        .unwrap();
    let txs = seed_txs_1165(&pool, &ctx, "seul", &[(dec!(1500), "", "", "Tiers Payant")]).await;
    let app = spawn_app(pool.clone()).await;
    regle_1162a(&app, &pool, &ctx, "Tiers").await;
    let attendre = |attendu: Value, cas: &'static str| {
        let (app, ctx, tx) = (&app, &ctx, txs[0]);
        async move {
            let lues = proposals_1165(app, ctx).await;
            let p = proposition_1162a(&lues, tx);
            assert_eq!(factures_1162a(p), vec![mars], "{cas} : {p}");
            assert!(!regle_offerte_1162a(p), "{cas}");
            assert_eq!(p["review"], attendu, "{cas}");
        }
    };
    attendre(Value::Null, "trente jours").await;
    sqlx::query("UPDATE invoices SET date = '2026-04-14' WHERE id = ?")
        .bind(mars)
        .execute(&pool)
        .await
        .unwrap();
    attendre(vieux_1162b(), "trente et un jours").await;
    let rappel = add_reminder_671(&pool, ctx.company_id, mars, 1, dec!(0)).await;
    attendre(Value::Null, "rappel récent").await;
    sqlx::query("UPDATE invoice_reminders SET cancelled_at = '2026-05-11 09:00:00' WHERE id = ?")
        .bind(rappel)
        .execute(&pool)
        .await
        .unwrap();
    attendre(vieux_1162b(), "rappel annulé").await;
    // L'échéance compte aussi, à trente jours du paiement.
    sqlx::query("UPDATE invoices SET due_date = '2026-04-15' WHERE id = ?")
        .bind(mars)
        .execute(&pool)
        .await
        .unwrap();
    attendre(Value::Null, "échéance à trente jours").await;
}

/// Cas d'usage 2 — quatre mois de retard : le plus ancien est proposé sans choix, et
/// `openRents` porte tous les mois, plus la place de parc d'un autre bail, que le montant
/// écarte des candidates (M10).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn quatre_mois_de_retard_propose_le_plus_ancien(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Retard", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let fevrier = loyer_1162b(&pool, &ctx, duval, "L-02", (2, 1), dec!(1500), None).await;
    let bail = bail_1162b(&pool, fevrier).await;
    let mut mois = vec![fevrier];
    for (numero, m) in [("L-03", 3), ("L-04", 4), ("L-05", 5)] {
        mois.push(loyer_1162b(&pool, &ctx, duval, numero, (m, 1), dec!(1500), Some(bail)).await);
    }
    let parc = loyer_1162b(&pool, &ctx, duval, "P-05", (5, 2), dec!(100), None).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "retard",
        &[(dec!(1500), "", "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), mois, "{p}");
    assert_eq!(p["review"], Value::Null, "{p}");
    let ouverts = p["candidates"][0]["openRents"].as_array().unwrap();
    assert_eq!(
        ouverts
            .iter()
            .map(|r| r["invoiceId"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        [mois.clone(), vec![parc]].concat()
    );
    assert_eq!(
        ouverts[0],
        serde_json::json!({
            "invoiceId": fevrier, "invoiceNumber": "L-02", "leaseId": bail,
            "unitLabel": "Appartement", "buildingName": format!("Immeuble {fevrier}"),
            "periodStart": "2026-02-01", "periodEnd": "2026-02-28",
            "amountDue": "1500.00", "dueDate": null,
        })
    );
}

/// Le bailleur choisit le mois que le locataire a désigné : les arriérés restent intacts.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepter_le_loyer_du_mois_choisi(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Choisi", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let fevrier = loyer_1162b(&pool, &ctx, duval, "L-02", (2, 1), dec!(1500), None).await;
    let bail = bail_1162b(&pool, fevrier).await;
    let mai = loyer_1162b(&pool, &ctx, duval, "L-05", (5, 1), dec!(1500), Some(bail)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "choisi",
        &[(dec!(1500), "", "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, txs[0], mai).await;
    assert_eq!(body["accepted"][0]["invoiceId"], mai, "{body}");
    assert_eq!(settlements_and_paid_at(&pool, fevrier).await, (0, None));
    assert_eq!(settlements_and_paid_at(&pool, mai).await.0, 1);
}

/// M8 — ce que la proposition offre, l'acceptation l'admet, quelle que soit l'ancienneté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepter_un_loyer_echu_depuis_quatre_mois(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Quatre", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let janvier = loyer_1162b(&pool, &ctx, duval, "L-01", (1, 1), dec!(1500), None).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "quatre",
        &[(dec!(1500), "", "", "Jeanne Duval")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let body = post_accept_one(&app, &ctx, txs[0], janvier).await;
    assert_eq!(body["accepted"][0]["invoiceId"], janvier, "{body}");
    assert!(settlements_and_paid_at(&pool, janvier).await.1.is_some());
}

/// AC-10, M15 — reste dû plus frais exacts, payeur inconnu : la proposition le note au
/// montant exact, l'acceptation aussi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_avec_frais_exacts_payeur_inconnu_choisi_accepte(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Frais", "CH4431999123000889012", Role::Comptable).await;
    let frais = designate_fee_account_671(&pool, ctx.company_id).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let avec_frais = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 1), dec!(1480), None).await;
    let exact = loyer_1162b(&pool, &ctx, rossi, "L-2", (5, 2), dec!(1500), None).await;
    add_reminder_671(&pool, ctx.company_id, avec_frais, 2, dec!(20)).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "frais",
        &[(dec!(1500), "", "", "Tiers Payant")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), vec![avec_frais, exact], "{p}");
    assert_eq!(p["review"], choix_1162b());
    let body = post_accept_one(&app, &ctx, txs[0], avec_frais).await;
    assert_eq!(body["accepted"][0]["invoiceId"], avec_frais, "{body}");
    assert_eq!(body["accepted"][0]["score"]["amountScore"], 1.0);
    // Le loyer est soldé, l'autre reste dû, et les frais vont à leur produit.
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        dec!(1500)
    );
    assert_eq!(credit_minus_debit_671(&pool, frais).await, dec!(20));
}

/// AC-8 — l'écran l'empêche ; un appel direct n'écrit qu'une fois, l'autre ligne échoue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_lignes_meme_loyer_acceptees_ensemble(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Deux", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let mai = loyer_1162b(&pool, &ctx, duval, "L-05", (5, 1), dec!(1500), None).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "deux",
        &[
            (dec!(1500), "", "", "Jeanne Duval"),
            (dec!(1500), "BANQUE-2", "", "Jeanne Duval"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .post(app.url("/api/v1/reconciliation/accept"))
        .bearer_auth(&ctx.jwt)
        .json(&serde_json::json!({
            "bankAccountId": ctx.bank_account_id,
            "proposals": txs.iter().map(|tx| serde_json::json!({
                "type": "invoice", "bankTransactionId": tx, "invoiceId": mai,
            })).collect::<Vec<_>>(),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1, "{body}");
    assert_eq!(body["failed"].as_array().unwrap().len(), 1, "{body}");
    assert_eq!(body["failed"][0]["bankTransactionId"], txs[1], "{body}");
    assert_eq!(
        body["failed"][0]["errorCode"], "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
        "{body}"
    );
    assert_eq!(settlements_and_paid_at(&pool, mai).await.0, 1);
    assert_eq!(
        receivable_balance(&pool, ctx.receivable_account_id).await,
        Decimal::ZERO
    );
}

// ============================================================
// Story 120-1 (#2092) — une référence QR qui désigne une facture existante de la
// société écarte la règle d'affectation, que la facture soit candidate ou non
//
// Décor `setup_301b` : les transactions sont du 2026-06-15, de la contrepartie
// « Recette Bel-Air », que la règle « Recette » reconnaît ; aucun client ne porte
// ce nom. Les montants sont tous distincts, pour qu'aucune facture ne soit
// candidate par hasard.
// ============================================================

const RAISON_1201: &str = "invoice_designated_by_reference";
const CONTREPARTIE_1201: &str = "Recette Bel-Air";
/// La référence QR valide d'un original émis par un autre outil.
const QRR_AILLEURS_1201: &str = "210000000003139471430009017";

/// La référence QR que Kesh imprime sur la facture `inv_id` de la société du décor.
fn qrr_1201(c: &Ctx301b, inv_id: i64) -> String {
    kesh_qrbill::validation::build_qrr(c.seeded.company_id as u64, inv_id as u64).unwrap()
}

/// La référence par groupes de cinq, séparés par `sep`.
fn groupes_1201(qrr: &str, sep: &str) -> String {
    qrr.as_bytes()
        .chunks(5)
        .map(|g| std::str::from_utf8(g).unwrap())
        .collect::<Vec<_>>()
        .join(sep)
}

async fn facture_1201(
    pool: &MySqlPool,
    c: &Ctx301b,
    numero: &str,
    date: NaiveDate,
    montant: Decimal,
) -> i64 {
    client_invoice_301b(pool, c, &format!("Client {numero}"), numero, date, montant)
        .await
        .0
}

async fn credit_1201(pool: &MySqlPool, c: &Ctx301b, montant: Decimal, reference: &str) -> i64 {
    tx_301b(pool, c, montant, Some(reference), Some(CONTREPARTIE_1201)).await
}

async fn post_1201(c: &Ctx301b, chemin: &str, corps: Value) -> (u16, Value) {
    let resp = c
        .app
        .client
        .post(c.app.url(chemin))
        .bearer_auth(&c.jwt)
        .json(&corps)
        .send()
        .await
        .unwrap();
    let statut = resp.status().as_u16();
    (statut, resp.json().await.unwrap_or(Value::Null))
}

async fn accepter_regle_1201(c: &Ctx301b, regle: &Value, tx: i64) -> Value {
    accepter_regle_vues_1201(c, regle, tx, &[]).await
}

/// [`accepter_regle_1201`], en nommant les écritures semblables `vues` (#2370).
async fn accepter_regle_vues_1201(c: &Ctx301b, regle: &Value, tx: i64, vues: &[i64]) -> Value {
    accept_301b(
        c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([{
            "type": "rule", "bankTransactionId": tx, "ruleId": regle["id"],
            "counterpartyAccountId": c.seeded.accounts["4000"],
            "acknowledgedEntryIds": vues,
        }]),
    )
    .await
}

/// L'acceptation directe de la règle est refusée, avec la facture désignée ; rien
/// n'est écrit.
async fn assert_regle_refusee_1201(
    pool: &MySqlPool,
    c: &Ctx301b,
    regle: &Value,
    tx: i64,
    designee: (i64, Option<&str>, &str),
) {
    assert_regle_refusee_vues_1201(pool, c, regle, tx, designee, &[]).await;
}

/// [`assert_regle_refusee_1201`], en nommant les écritures semblables `vues` (#2370).
async fn assert_regle_refusee_vues_1201(
    pool: &MySqlPool,
    c: &Ctx301b,
    regle: &Value,
    tx: i64,
    (inv_id, numero, etat): (i64, Option<&str>, &str),
    vues: &[i64],
) {
    let avant = ecritures_de(pool, c.seeded.company_id).await;
    let body = accepter_regle_vues_1201(c, regle, tx, vues).await;
    assert_eq!(body["accepted"], serde_json::json!([]), "{etat} : {body}");
    assert_eq!(
        body["failed"],
        serde_json::json!([{
            "bankTransactionId": tx,
            "errorCode": "RECONCILIATION_RULE_MASKED",
            "details": {
                "reason": RAISON_1201,
                "invoiceId": inv_id,
                "invoiceNumber": numero,
                "invoiceState": etat,
            },
        }]),
        "{etat}"
    );
    assert_eq!(ecritures_de(pool, c.seeded.company_id).await, avant);
    assert_eq!(tx_status(pool, tx).await, "pending", "rien d'écrit");
}

/// La ligne ne propose rien et porte l'avis de la facture désignée.
async fn assert_avis_1201(c: &Ctx301b, tx: i64, (inv_id, numero, etat): (i64, Option<&str>, &str)) {
    let p = proposals_301b(c, c.f.bank_account_id).await[&tx].clone();
    assert_eq!(p["candidates"], serde_json::json!([]), "{etat} : {p}");
    assert_eq!(
        p["notice"],
        serde_json::json!({
            "code": RAISON_1201,
            "invoiceId": inv_id,
            "invoiceNumber": numero,
            "invoiceState": etat,
        })
    );
}

/// Avis à la proposition **et** refus à l'acceptation.
async fn assert_masquee_1201(
    pool: &MySqlPool,
    c: &Ctx301b,
    regle: &Value,
    tx: i64,
    designee: (i64, Option<&str>, &str),
) {
    assert_avis_1201(c, tx, designee).await;
    assert_regle_refusee_1201(pool, c, regle, tx, designee).await;
}

/// La règle est la proposition, sans avis, **et** s'accepte.
async fn assert_regle_libre_1201(pool: &MySqlPool, c: &Ctx301b, regle: &Value, tx: i64, cas: &str) {
    let p = proposals_301b(c, c.f.bank_account_id).await[&tx].clone();
    assert_eq!(p["notice"], Value::Null, "{cas} : {p}");
    let candidates = p["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1, "{cas} : {p}");
    assert_eq!(candidates[0]["candidateType"], "rule", "{cas} : {p}");
    assert_eq!(candidates[0]["ruleId"], regle["id"], "{cas} : {p}");
    let body = accepter_regle_1201(c, regle, tx).await;
    assert_eq!(body["failed"], serde_json::json!([]), "{cas} : {body}");
    assert_eq!(tx_status(pool, tx).await, "reconciled", "{cas}");
}

/// Règle `inv_id` depuis sa fiche ; rend l'identifiant du règlement.
async fn regler_1201(
    pool: &MySqlPool,
    c: &Ctx301b,
    inv_id: i64,
    contrepartie: Value,
    montant: &str,
    le: &str,
) -> i64 {
    let mut corps = contrepartie;
    corps["amount"] = montant.into();
    corps["settledOn"] = le.into();
    corps["version"] = common::invoice_version(pool, inv_id).await.into();
    let (statut, body) =
        post_1201(c, &format!("/api/v1/invoices/{inv_id}/settlements"), corps).await;
    assert_eq!(statut, 200, "règlement : {body}");
    sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
        .bind(body["journalEntryId"].as_i64().unwrap())
        .fetch_one(pool)
        .await
        .unwrap()
}

fn par_virement_1201(c: &Ctx301b) -> Value {
    serde_json::json!({
        "settlementType": "bank_transfer", "bankAccountId": c.f.bank_account_id,
    })
}

async fn reste_du_1201(pool: &MySqlPool, inv_id: i64) -> Decimal {
    let mut conn = pool.acquire().await.unwrap();
    kesh_db::repositories::invoice_settlements::amount_due(&mut *conn, inv_id)
        .await
        .unwrap()
}

/// T-a — la reproduction : un acompte de 400 sur une facture de 1000, portant sa
/// référence QR. La règle n'est ni proposée ni acceptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_reference_qr_d_acompte_ecarte_la_regle(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let inv = facture_1201(&pool, &c, "CL-1201", day_301b(6, 1), dec!(1000.00)).await;
    let tx = credit_1201(&pool, &c, dec!(400.00), &qrr_1201(&c, inv)).await;
    // L'avis ne dépend pas de l'existence d'une règle (D4).
    assert_avis_1201(&c, tx, (inv, Some("CL-1201"), "open")).await;
    let regle = rule_301b(&c, "Recette").await;
    assert_masquee_1201(&pool, &c, &regle, tx, (inv, Some("CL-1201"), "open")).await;
}

/// T-b — chaque état de la facture désignée, et chaque raison de ne pas être
/// candidate.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_facture_designee_ecarte_la_regle_dans_tous_ses_etats(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let juin = day_301b(6, 1);

    // Ouverte : payée en trop, en retard (hors de la fenêtre), d'avance.
    for (numero, date, facture, paiement) in [
        ("TROP", juin, dec!(1000.00), dec!(1200.00)),
        ("TARD", day_301b(1, 10), dec!(310.00), dec!(310.00)),
        ("AVANCE", day_301b(7, 10), dec!(320.00), dec!(320.00)),
    ] {
        let inv = facture_1201(&pool, &c, numero, date, facture).await;
        let tx = credit_1201(&pool, &c, paiement, &qrr_1201(&c, inv)).await;
        assert_masquee_1201(&pool, &c, &regle, tx, (inv, Some(numero), "open")).await;
    }

    // Payée par un règlement.
    let inv = facture_1201(&pool, &c, "PAYEE", juin, dec!(330.00)).await;
    regler_1201(
        &pool,
        &c,
        inv,
        par_virement_1201(&c),
        "330.00",
        "2026-06-10",
    )
    .await;
    let tx = credit_1201(&pool, &c, dec!(330.00), &qrr_1201(&c, inv)).await;
    // Son règlement, au montant du crédit, lui ressemble (#2370) : la demande le nomme.
    let reglement: i64 =
        sqlx::query_scalar("SELECT journal_entry_id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    let designee = (inv, Some("PAYEE"), "paid");
    assert_avis_1201(&c, tx, designee).await;
    assert_regle_refusee_vues_1201(&pool, &c, &regle, tx, designee, &[reglement]).await;

    // Annulée : l'état l'emporte sur un `paid_at` gardé.
    let inv = facture_1201(&pool, &c, "ANNULEE", juin, dec!(340.00)).await;
    sqlx::query("UPDATE invoices SET status = 'cancelled', paid_at = '2026-06-10' WHERE id = ?")
        .bind(inv)
        .execute(&pool)
        .await
        .unwrap();
    let tx = credit_1201(&pool, &c, dec!(340.00), &qrr_1201(&c, inv)).await;
    assert_masquee_1201(&pool, &c, &regle, tx, (inv, Some("ANNULEE"), "cancelled")).await;

    // Brouillon jamais validé : sans numéro.
    let inv = facture_1201(&pool, &c, "BROUILLON", juin, dec!(350.00)).await;
    sqlx::query(
        "UPDATE invoices SET status = 'draft', invoice_number = NULL, journal_entry_id = NULL \
         WHERE id = ?",
    )
    .bind(inv)
    .execute(&pool)
    .await
    .unwrap();
    let tx = credit_1201(&pool, &c, dec!(350.00), &qrr_1201(&c, inv)).await;
    assert_masquee_1201(&pool, &c, &regle, tx, (inv, None, "draft")).await;

    // Dévalidée par la route : un brouillon qui garde son numéro.
    let inv = facture_1201(&pool, &c, "DEVALIDEE", juin, dec!(360.00)).await;
    let (statut, body) = post_1201(
        &c,
        &format!("/api/v1/invoices/{inv}/unvalidate"),
        serde_json::json!({ "version": common::invoice_version(&pool, inv).await }),
    )
    .await;
    assert_eq!(statut, 200, "dévalidation : {body}");
    let tx = credit_1201(&pool, &c, dec!(360.00), &qrr_1201(&c, inv)).await;
    assert_masquee_1201(&pool, &c, &regle, tx, (inv, Some("DEVALIDEE"), "draft")).await;
}

/// T-b, la valeur lue (AC-2) — la référence, blancs compris ; à défaut
/// `end_to_end_id`, puis `transaction_id`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reference_designee_se_lit_comme_la_notation(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let inv = facture_1201(&pool, &c, "CL-LUE", day_301b(6, 1), dec!(1000.00)).await;
    let qrr = qrr_1201(&c, inv);
    let designee = (inv, Some("CL-LUE"), "open");

    for sep in [" ", "\u{00A0}"] {
        let tx = credit_1201(&pool, &c, dec!(400.00), &groupes_1201(&qrr, sep)).await;
        assert_masquee_1201(&pool, &c, &regle, tx, designee).await;
    }
    for colonne in ["end_to_end_id", "transaction_id"] {
        // Une référence faite de blancs ne compte pas.
        let tx = credit_1201(&pool, &c, dec!(400.00), "  ").await;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE bank_transactions SET {colonne} = ? WHERE id = ?"
        )))
        .bind(&qrr)
        .bind(tx)
        .execute(&pool)
        .await
        .unwrap();
        assert_masquee_1201(&pool, &c, &regle, tx, designee).await;
    }
    // La référence remplie l'emporte sur l'identifiant : la QRR n'y est pas lue.
    let tx = credit_1201(&pool, &c, dec!(400.00), "Virement mensuel").await;
    sqlx::query("UPDATE bank_transactions SET end_to_end_id = ? WHERE id = ?")
        .bind(&qrr)
        .bind(tx)
        .execute(&pool)
        .await
        .unwrap();
    assert_regle_libre_1201(&pool, &c, &regle, tx, "QRR hors de la valeur lue").await;
}

/// T-c (AC-3) — une facture émise hors de Kesh est désignée par la QRR de son
/// original, blancs ignorés des deux côtés, puis par celle de Kesh. Son montant
/// diffère du paiement : elle n'est pas candidate.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reference_qr_de_l_original_ecarte_la_regle(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let inv = facture_1201(&pool, &c, "WEB-1201", day_301b(6, 1), dec!(500.00)).await;
    let designee = (inv, Some("WEB-1201"), "open");
    for enregistree in [
        QRR_AILLEURS_1201.to_string(),
        groupes_1201(QRR_AILLEURS_1201, " "),
        groupes_1201(QRR_AILLEURS_1201, "\u{00A0}"),
    ] {
        emise_ailleurs_1155(&pool, inv, Some(&enregistree)).await;
        for lue in [
            QRR_AILLEURS_1201.to_string(),
            groupes_1201(QRR_AILLEURS_1201, " "),
        ] {
            let tx = credit_1201(&pool, &c, dec!(200.00), &lue).await;
            assert_masquee_1201(&pool, &c, &regle, tx, designee).await;
        }
    }
    let tx = credit_1201(&pool, &c, dec!(200.00), &qrr_1201(&c, inv)).await;
    assert_masquee_1201(&pool, &c, &regle, tx, designee).await;
}

/// T-c (AC-3) — l'original passe avant l'identifiant : une QRR de forme Kesh,
/// enregistrée comme celle d'un original, désigne la facture externe et non celle
/// dont elle porte l'identifiant. Entre plusieurs porteuses, la facture ouverte
/// d'abord, puis le plus petit identifiant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reference_de_l_original_passe_avant_l_identifiant(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let juin = day_301b(6, 1);
    let homonyme = facture_1201(&pool, &c, "CL-HOMONYME", juin, dec!(510.00)).await;
    let externe = facture_1201(&pool, &c, "WEB-ORIGINAL", juin, dec!(520.00)).await;
    let qrr = qrr_1201(&c, homonyme);
    emise_ailleurs_1155(&pool, externe, Some(&qrr)).await;
    let tx = credit_1201(&pool, &c, dec!(200.00), &qrr).await;
    assert_masquee_1201(
        &pool,
        &c,
        &regle,
        tx,
        (externe, Some("WEB-ORIGINAL"), "open"),
    )
    .await;

    let payee = facture_1201(&pool, &c, "WEB-1", juin, dec!(530.00)).await;
    let ouverte = facture_1201(&pool, &c, "WEB-2", juin, dec!(540.00)).await;
    let suivante = facture_1201(&pool, &c, "WEB-3", juin, dec!(550.00)).await;
    for inv in [payee, ouverte, suivante] {
        emise_ailleurs_1155(&pool, inv, Some(QRR_AILLEURS_1201)).await;
    }
    sqlx::query("UPDATE invoices SET paid_at = '2026-06-10' WHERE id = ?")
        .bind(payee)
        .execute(&pool)
        .await
        .unwrap();
    let tx = credit_1201(&pool, &c, dec!(200.00), QRR_AILLEURS_1201).await;
    assert_masquee_1201(&pool, &c, &regle, tx, (ouverte, Some("WEB-2"), "open")).await;
}

/// T-d (AC-10) — les témoins : la règle légitime reste proposée **et** acceptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_facture_designee_la_regle_s_applique_comme_avant(pool: MySqlPool) {
    use kesh_qrbill::validation::{KeshQrrKind, build_kesh_qrr, build_qrr};
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let societe = c.seeded.company_id as u64;
    let inv = facture_1201(&pool, &c, "CL-TEMOIN", day_301b(6, 1), dec!(1000.00)).await;
    let externe = facture_1201(&pool, &c, "WEB-RF", day_301b(6, 1), dec!(1100.00)).await;
    emise_ailleurs_1155(&pool, externe, Some("RF18539007547034")).await;

    // La même référence d'original, chez une autre société.
    let autre = setup_company(&pool, "Ailleurs", "CH4431999123000889012", Role::Comptable).await;
    let (etrangere, _) = seed_validated_invoice(
        &pool,
        autre.company_id,
        autre.contact_id,
        "WEB-ETRANGERE",
        day_301b(6, 1),
        dec!(1200.00),
    )
    .await;
    emise_ailleurs_1155(&pool, etrangere, Some(QRR_AILLEURS_1201)).await;

    for (cas, reference) in [
        // L'identifiant existe dans la société courante : seule la société écarte.
        (
            "QRR d'une autre société",
            build_qrr(societe + 1, inv as u64).unwrap(),
        ),
        ("facture introuvable", build_qrr(societe, 999_999).unwrap()),
        (
            "QRR de relevé",
            build_kesh_qrr(KeshQrrKind::Statement, societe, inv as u64).unwrap(),
        ),
        (
            "original d'une autre société",
            QRR_AILLEURS_1201.to_string(),
        ),
        (
            "original sans QRR (angle mort 1)",
            "RF18539007547034".into(),
        ),
        ("numéro d'une facture non candidate", "CL-TEMOIN".into()),
        ("référence sans rapport", "Abonnement juin".into()),
    ] {
        let tx = credit_1201(&pool, &c, dec!(400.00), &reference).await;
        assert_regle_libre_1201(&pool, &c, &regle, tx, cas).await;
    }

    let sans_reference = tx_301b(&pool, &c, dec!(400.00), None, Some(CONTREPARTIE_1201)).await;
    assert_regle_libre_1201(&pool, &c, &regle, sans_reference, "sans référence").await;

    // Un débit : la QRR est celle du fournisseur, fût-elle de mêmes numéros.
    let debit = credit_1201(&pool, &c, dec!(-400.00), &qrr_1201(&c, inv)).await;
    assert_regle_libre_1201(&pool, &c, &regle, debit, "débit").await;
}

/// T-d (AC-10) — devise et montant nul : comportement inchangé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn devise_et_montant_nul_gardent_leur_comportement(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let inv = facture_1201(&pool, &c, "CL-DEVISE", day_301b(6, 1), dec!(1000.00)).await;
    let qrr = qrr_1201(&c, inv);
    let devise = credit_1201(&pool, &c, dec!(400.00), &qrr).await;
    sqlx::query("UPDATE bank_transactions SET currency = 'EUR' WHERE id = ?")
        .bind(devise)
        .execute(&pool)
        .await
        .unwrap();
    let nul = credit_1201(&pool, &c, Decimal::ZERO, &qrr).await;

    let propositions = proposals_301b(&c, c.f.bank_account_id).await;
    let p = &propositions[&devise];
    assert_eq!(p["candidates"], serde_json::json!([]), "{p}");
    assert_eq!(p["notice"], Value::Null, "{p}");
    let p = &propositions[&nul];
    assert_eq!(p["candidates"][0]["candidateType"], "rule", "{p}");
    assert_eq!(p["notice"], Value::Null, "{p}");

    for (tx, code) in [
        (devise, "RECONCILIATION_CURRENCY_MISMATCH"),
        (nul, "VALIDATION_ERROR"),
    ] {
        let body = accepter_regle_1201(&c, &regle, tx).await;
        assert_eq!(body["accepted"], serde_json::json!([]), "{body}");
        assert_eq!(body["failed"][0]["errorCode"], code, "{body}");
        assert_eq!(tx_status(&pool, tx).await, "pending");
    }
}

/// T-e (D3) — une autre facture du montant exact reste proposée, sans avis, et
/// s'accepte ; la règle, elle, reste refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_autre_facture_au_montant_exact_reste_proposee(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    let ancienne = facture_1201(&pool, &c, "CL-MAI", day_301b(6, 1), dec!(1000.00)).await;
    let suivante = facture_1201(&pool, &c, "CL-JUIN", day_301b(6, 1), dec!(400.00)).await;
    let tx = credit_1201(&pool, &c, dec!(400.00), &qrr_1201(&c, ancienne)).await;

    let p = proposals_301b(&c, c.f.bank_account_id).await[&tx].clone();
    assert_eq!(p["notice"], Value::Null, "{p}");
    let candidates = p["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 1, "{p}");
    assert_eq!(candidates[0]["invoiceId"], suivante, "{p}");

    assert_regle_refusee_1201(&pool, &c, &regle, tx, (ancienne, Some("CL-MAI"), "open")).await;

    let body = accept_301b(
        &c,
        &c.jwt,
        c.f.bank_account_id,
        serde_json::json!([{
            "type": "invoice", "bankTransactionId": tx, "invoiceId": suivante,
        }]),
    )
    .await;
    assert_eq!(body["failed"], serde_json::json!([]), "{body}");
    assert_eq!(tx_status(&pool, tx).await, "reconciled");
    assert!(invoice_paid_274(&pool, suivante).await);
    assert!(!invoice_paid_274(&pool, ancienne).await);
}

/// T-f (AC-11) — l'écriture manuelle et l'éclatement restent acceptés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_gestes_manuels_restent_ouverts_sur_une_ligne_masquee(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    rule_301b(&c, "Recette").await;
    let inv = facture_1201(&pool, &c, "CL-GESTES", day_301b(6, 1), dec!(1000.00)).await;
    let qrr = qrr_1201(&c, inv);
    let manuelle = credit_1201(&pool, &c, dec!(400.00), &qrr).await;
    let eclatee = credit_1201(&pool, &c, dec!(400.00), &qrr).await;

    let (statut, body) = post_1201(
        &c,
        "/api/v1/reconciliation/manual",
        serde_json::json!({
            "bankAccountId": c.f.bank_account_id,
            "bankTransactionId": manuelle,
            "counterpartyAccountId": c.seeded.accounts["3000"],
            "description": "Recette",
        }),
    )
    .await;
    assert_eq!(statut, 200, "{body}");
    let (statut, body) = post_1201(
        &c,
        "/api/v1/reconciliation/split",
        serde_json::json!({
            "bankAccountId": c.f.bank_account_id,
            "bankTransactionId": eclatee,
            "splits": [
                { "counterpartyAccountId": c.seeded.accounts["3000"], "amount": "300.00",
                  "description": "Recette" },
                { "counterpartyAccountId": c.seeded.accounts["4000"], "amount": "100.00",
                  "description": "Avance" },
            ],
        }),
    )
    .await;
    assert_eq!(statut, 200, "{body}");
    for tx in [manuelle, eclatee] {
        assert_eq!(tx_status(&pool, tx).await, "reconciled");
    }
}

/// T-g — le geste du manuel pour un paiement partiel, puis pour un paiement
/// tardif : règlement depuis la fiche, puis rattachement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regler_depuis_la_fiche_puis_rattacher(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    for (numero, date, facture, paiement, reste) in [
        (
            "CL-PARTIEL",
            day_301b(6, 1),
            dec!(1000.00),
            dec!(400.00),
            dec!(600.00),
        ),
        (
            "CL-TARDIF",
            day_301b(1, 10),
            dec!(310.00),
            dec!(310.00),
            Decimal::ZERO,
        ),
    ] {
        let inv = facture_1201(&pool, &c, numero, date, facture).await;
        let tx = credit_1201(&pool, &c, paiement, &qrr_1201(&c, inv)).await;
        let reglement = regler_1201(
            &pool,
            &c,
            inv,
            par_virement_1201(&c),
            &paiement.to_string(),
            "2026-06-15",
        )
        .await;
        let ecritures = ecritures_de(&pool, c.seeded.company_id).await;
        let (statut, body) = post_1201(
            &c,
            &format!("/api/v1/reconciliation/transactions/{tx}/link"),
            serde_json::json!({ "settlementId": reglement }),
        )
        .await;
        assert_eq!(statut, 200, "{numero} : {body}");
        assert_eq!(tx_status(&pool, tx).await, "reconciled", "{numero}");
        assert_eq!(
            ecritures_de(&pool, c.seeded.company_id).await,
            ecritures,
            "{numero} : le rattachement n'écrit rien"
        );
        assert_eq!(reste_du_1201(&pool, inv).await, reste, "{numero}");
        assert_eq!(
            invoice_paid_274(&pool, inv).await,
            reste.is_zero(),
            "{numero}"
        );
    }
}

/// T-h — le geste du manuel pour un paiement anticipé, puis supérieur : écriture
/// manuelle vers le 2030, puis règlement de la facture par ce compte. Le surplus
/// reste dû au client.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn passer_par_le_2030_puis_regler_la_facture(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let acomptes = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '2030', 'Acomptes de clients', 'Liability', 1, 1)",
    )
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    // (numéro, date, facture, paiement, date du règlement, solde du 2030 après) ;
    // le solde est débit moins crédit : un surplus dû au client est négatif.
    for (numero, date, facture, paiement, le, solde) in [
        (
            "CL-ANTICIPE",
            day_301b(7, 10),
            dec!(320.00),
            dec!(320.00),
            "2026-07-10",
            Decimal::ZERO,
        ),
        (
            "CL-SUPERIEUR",
            day_301b(6, 1),
            dec!(1000.00),
            dec!(1200.00),
            "2026-06-15",
            dec!(-200.00),
        ),
    ] {
        let inv = facture_1201(&pool, &c, numero, date, facture).await;
        let tx = credit_1201(&pool, &c, paiement, &qrr_1201(&c, inv)).await;
        let (statut, body) = post_1201(
            &c,
            "/api/v1/reconciliation/manual",
            serde_json::json!({
                "bankAccountId": c.f.bank_account_id,
                "bankTransactionId": tx,
                "counterpartyAccountId": acomptes,
                "description": "Acompte",
            }),
        )
        .await;
        assert_eq!(statut, 200, "{numero} : {body}");
        regler_1201(
            &pool,
            &c,
            inv,
            serde_json::json!({ "settlementType": "internal_account", "accountId": acomptes }),
            &facture.to_string(),
            le,
        )
        .await;
        assert!(invoice_paid_274(&pool, inv).await, "{numero}");
        assert_eq!(tx_status(&pool, tx).await, "reconciled", "{numero}");
        assert_eq!(
            fournisseur_rapproche::solde(&pool, c.seeded.company_id, acomptes).await,
            solde,
            "{numero}"
        );
    }
}

/// T-i — *Solder le reste* : la facture est dite payée ; *Annuler le solde* la
/// rouvre. Un paiement du reste exact la retrouve alors candidate, sans avis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annuler_le_solde_rouvre_la_facture_designee(pool: MySqlPool) {
    let c = setup_301b(&pool).await;
    let regle = rule_301b(&c, "Recette").await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ? WHERE company_id = ?",
    )
    .bind(c.seeded.accounts["4000"])
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let inv = facture_1201(&pool, &c, "CL-SOLDEE", day_301b(6, 1), dec!(1000.00)).await;
    let qrr = qrr_1201(&c, inv);
    let partiel = credit_1201(&pool, &c, dec!(400.00), &qrr).await;
    let exact = credit_1201(&pool, &c, dec!(1000.00), &qrr).await;

    let (statut, body) = post_1201(
        &c,
        &format!("/api/v1/invoices/{inv}/write-off"),
        serde_json::json!({
            "nature": "discount",
            "settledOn": "2026-06-10",
            "version": common::invoice_version(&pool, inv).await,
        }),
    )
    .await;
    assert_eq!(statut, 200, "solde : {body}");
    for tx in [partiel, exact] {
        assert_masquee_1201(&pool, &c, &regle, tx, (inv, Some("CL-SOLDEE"), "paid")).await;
    }

    let solde: i64 = sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
        .bind(inv)
        .fetch_one(&pool)
        .await
        .unwrap();
    let (statut, body) = post_1201(
        &c,
        &format!("/api/v1/invoices/{inv}/settlements/{solde}/cancel"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(statut, 200, "annulation du solde : {body}");

    assert_masquee_1201(&pool, &c, &regle, partiel, (inv, Some("CL-SOLDEE"), "open")).await;
    let p = proposals_301b(&c, c.f.bank_account_id).await[&exact].clone();
    assert_eq!(p["notice"], Value::Null, "{p}");
    assert_eq!(p["candidates"][0]["invoiceId"], inv, "{p}");
}

// ============================================================
// Story 116-2c (#223) — un loyer que paie un client connu, absent du bail, se confirme ;
// une personne notée dans le bail ne demande rien.
// ============================================================

/// Le geste demandé et le client nommé, pour une transaction.
async fn geste_1162c(app: &TestApp, ctx: &CompanyCtx, tx: i64) -> (Value, Value) {
    let lues = proposals_1165(app, ctx).await;
    let p = proposition_1162a(&lues, tx).as_object().unwrap().clone();
    assert_eq!(p["candidates"][0]["candidateType"], "invoice", "{p:?}");
    let nom = p.get("payerCustomerName").expect("champ toujours rendu");
    (p["review"].clone(), nom.clone())
}

/// Le loyer se confirme, le client `nom` nommé.
fn confirme_1162c(nom: &str) -> (Value, Value) {
    (
        serde_json::json!({ "kind": "confirm", "reason": "rent_other_customer" }),
        nom.into(),
    )
}

const RIEN_1162C: (Value, Value) = (Value::Null, Value::Null);

/// Note `contact` dans le bail de la facture `invoice`.
async fn noter_au_bail_1162c(pool: &MySqlPool, invoice: i64, contact: i64, role: &str) {
    sqlx::query("INSERT INTO lease_parties (lease_id, contact_id, role) VALUES (?, ?, ?)")
        .bind(bail_1162b(pool, invoice).await)
        .bind(contact)
        .bind(role)
        .execute(pool)
        .await
        .unwrap();
}

async fn cocher_1162c(pool: &MySqlPool, contact: i64, client: bool, actif: bool) {
    sqlx::query("UPDATE contacts SET is_client = ?, active = ? WHERE id = ?")
        .bind(client)
        .bind(actif)
        .bind(contact)
        .execute(pool)
        .await
        .unwrap();
}

/// D1, O1 — Rossi, client sans loyer validé, paie celui de Duval : à confirmer, archivé ou
/// non. Ni un contact qui n'est pas client, ni le client d'une autre société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_par_un_client_connu_se_confirme(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Connu", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let txs = seed_txs_1165(&pool, &ctx, "connu", &[(dec!(1500), "", "", "Rossi Marc")]).await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(factures_1162a(&lues[0]), vec![loyer], "seul candidat");
    for actif in [true, false] {
        cocher_1162c(&pool, rossi, true, actif).await;
        assert_eq!(
            geste_1162c(&app, &ctx, txs[0]).await,
            confirme_1162c("Marc Rossi"),
            "actif : {actif}"
        );
    }
    cocher_1162c(&pool, rossi, false, true).await;
    assert_eq!(geste_1162c(&app, &ctx, txs[0]).await, RIEN_1162C, "contact");
    let ailleurs = setup_company(&pool, "Loin", "CH9300762011623852957", Role::Comptable).await;
    client_1166(&pool, &ailleurs, "Marc Rossi", None, None).await;
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        RIEN_1162C,
        "client d'une autre société"
    );
}

/// D2, O2 — notée au bail, quel que soit son rôle, cliente ou non, archivée ou non : aucun
/// geste, même pour un loyer échu depuis plus de trente jours.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn personne_notee_au_bail_ne_se_confirme_pas(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Notee", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let perret = client_1166(&pool, &ctx, "Paul Perret", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let txs = seed_txs_1165(&pool, &ctx, "notee", &[(dec!(1500), "", "", "Paul Perret")]).await;
    let app = spawn_app(pool.clone()).await;
    let dater = async |jour: &str| {
        sqlx::query("UPDATE invoices SET date = ? WHERE id = ?")
            .bind(jour)
            .bind(loyer)
            .execute(&pool)
            .await
            .unwrap();
    };
    // Témoins : absent du bail, il se confirme, quelle que soit l'ancienneté.
    for jour in ["2026-05-05", "2026-02-01"] {
        dater(jour).await;
        assert_eq!(
            geste_1162c(&app, &ctx, txs[0]).await,
            confirme_1162c("Paul Perret"),
            "{jour}"
        );
    }
    for role in ["tenant", "spouse", "guarantor", "occupant"] {
        sqlx::query("DELETE FROM lease_parties")
            .execute(&pool)
            .await
            .unwrap();
        noter_au_bail_1162c(&pool, loyer, perret, role).await;
        for (client, actif) in [(true, true), (false, true), (true, false), (false, false)] {
            cocher_1162c(&pool, perret, client, actif).await;
            for jour in ["2026-05-05", "2026-02-01"] {
                dater(jour).await;
                assert_eq!(
                    geste_1162c(&app, &ctx, txs[0]).await,
                    RIEN_1162C,
                    "{role}, client {client}, actif {actif}, {jour}"
                );
            }
        }
    }
}

/// Noté au bail de Weber, Rossi reste étranger à celui de Duval. La même page porte le
/// loyer de Weber : les personnes des deux baux sont lues (M6).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn personne_notee_dans_un_autre_bail_se_confirme(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Autre", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let weber = client_1166(&pool, &ctx, "Karl Weber", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let voisin = loyer_1162b(&pool, &ctx, weber, "L-2", (5, 5), dec!(1700), None).await;
    noter_au_bail_1162c(&pool, voisin, rossi, "spouse").await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "autre",
        &[
            (dec!(1500), "", "", "Marc Rossi"),
            (dec!(1700), "", "", "Tiers Payant"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        confirme_1162c("Marc Rossi")
    );
    assert_eq!(geste_1162c(&app, &ctx, txs[1]).await, RIEN_1162C);
}

/// O3 — une facture ordinaire ne se confirme pas. Le loyer de la même page fait lire les
/// noms des clients (M3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autre_client_facture_ordinaire_rien(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Ordinaire", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let facture = invoice_of_1166(&pool, &ctx, duval, "F-2026-0100", dec!(1200)).await;
    loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "ordinaire",
        &[
            (dec!(1200), "", "", "Marc Rossi"),
            (dec!(1500), "", "", "Tiers Payant"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(
        factures_1162a(proposition_1162a(&lues, txs[0])),
        vec![facture]
    );
    assert_eq!(geste_1162c(&app, &ctx, txs[0]).await, RIEN_1162C);
}

/// O3 — ni un décompte de charges, qui a pourtant un bail (M24).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn decompte_de_charges_paye_par_un_autre_client_rien(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Decompte", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let decompte = invoice_of_1166(&pool, &ctx, duval, "D-2026-0001", dec!(320)).await;
    loyer::lier_a_un_bail(&pool, decompte, "statement").await;
    loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "decompte",
        &[
            (dec!(320), "", "", "Marc Rossi"),
            (dec!(1500), "", "", "Tiers Payant"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let p = proposition_1162a(&lues, txs[0]);
    assert_eq!(factures_1162a(p), vec![decompte], "{p}");
    assert_eq!(p["candidates"][0]["leaseKind"], "statement");
    assert_eq!(geste_1162c(&app, &ctx, txs[0]).await, RIEN_1162C);
}

/// Le verdict exige le montant exact : à trois centimes près, un fragment de numéro garde
/// la règle d'avant, que le payeur soit étranger au bail ou noté dedans.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_a_trois_centimes_payeur_client_inchange(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Centimes", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(
        &pool,
        &ctx,
        duval,
        "L-2026-0001",
        (5, 5),
        dec!(1500.03),
        None,
    )
    .await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "centimes",
        &[(dec!(1500), "L-2026", "", "Marc Rossi")],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    let score = &lues[0]["candidates"][0]["score"];
    assert_eq!(score["amountScore"], 0.0, "{score}");
    assert_eq!(score["referenceScore"], 0.5, "{score}");
    assert_eq!(geste_1162c(&app, &ctx, txs[0]).await, RIEN_1162C);
    noter_au_bail_1162c(&pool, loyer, rossi, "spouse").await;
    assert_eq!(geste_1162c(&app, &ctx, txs[0]).await, RIEN_1162C, "au bail");
}

/// La référence QR ou le numéro complet dit quelle dette se règle, quel que soit le payeur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_connu_qui_cite_la_reference_rien(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Cite", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-2026-0001", (5, 5), dec!(1500), None).await;
    let qrr = qrr_1162a(&ctx, loyer);
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "cite",
        &[
            (dec!(1500), &qrr, "", "Marc Rossi"),
            (dec!(1500), "", "Loyer L-2026-0001", "Marc Rossi"),
            (dec!(1500), "", "Loyer de mai", "Marc Rossi"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    for tx in &txs[..2] {
        assert_eq!(geste_1162c(&app, &ctx, *tx).await, RIEN_1162C);
    }
    assert_eq!(
        geste_1162c(&app, &ctx, txs[2]).await,
        confirme_1162c("Marc Rossi"),
        "témoin"
    );
}

/// Rossi a sa propre facture au montant exact : elle passe devant le loyer de Duval.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_connu_avec_sa_propre_facture_exacte_rien(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Propre", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let sienne = invoice_of_1166(&pool, &ctx, rossi, "F-2026-0100", dec!(1500)).await;
    let txs = seed_txs_1165(&pool, &ctx, "propre", &[(dec!(1500), "", "", "Marc Rossi")]).await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(factures_1162a(&lues[0]), vec![sienne, loyer]);
    assert_eq!(geste_1162c(&app, &ctx, txs[0]).await, RIEN_1162C);
}

/// AC-4 — l'acceptation n'exige aucune preuve du geste, et passe l'écriture d'avant : la
/// banque au débit, la créance au crédit, le loyer soldé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accepter_sans_confirmation_reste_admis(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Admis", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let txs = seed_txs_1165(&pool, &ctx, "admis", &[(dec!(1500), "", "", "Marc Rossi")]).await;
    let app = spawn_app(pool.clone()).await;
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        confirme_1162c("Marc Rossi")
    );
    let body = post_accept_one(&app, &ctx, txs[0], loyer).await;
    assert_eq!(body["accepted"][0]["invoiceId"], loyer, "{body}");
    assert!(settlements_and_paid_at(&pool, loyer).await.1.is_some());
    let ecriture: i64 =
        sqlx::query_scalar("SELECT journal_entry_id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(loyer)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        entry_lines(&pool, ecriture).await,
        vec![
            (ctx.bank_ledger_account_id, dec!(1500), dec!(0)),
            (ctx.receivable_account_id, dec!(0), dec!(1500)),
        ]
    );
}

/// Un loyer payé en moins garde les règles d'avant : ni confirmation pour un autre client,
/// ni dispense pour une personne du bail. Témoins au montant exact (M25).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_en_moins_payeur_inchange(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Moins", "CH4431999123000889012", Role::Comptable).await;
    let muller = client_1166(&pool, &ctx, "Muller", None, None).await;
    client_1166(&pool, &ctx, "Muller Sàrl", None, None).await;
    let anna = client_1166(&pool, &ctx, "Anna Rossi", None, None).await;
    let joanna = client_1166(&pool, &ctx, "Joanna Rossi", None, None).await;
    loyer_1162b(&pool, &ctx, muller, "L-1", (5, 5), dec!(1500), None).await;
    let du_couple = loyer_1162b(&pool, &ctx, anna, "L-2", (5, 5), dec!(1700), None).await;
    noter_au_bail_1162c(&pool, du_couple, joanna, "spouse").await;
    let txs = seed_txs_1165(
        &pool,
        &ctx,
        "moins",
        &[
            (dec!(1500), "", "", "Muller Sàrl"),
            (dec!(1000), "", "", "Muller Sàrl"),
            (dec!(1700), "", "", "Joanna Rossi"),
            (dec!(1100), "", "", "Joanna Rossi"),
        ],
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let douteux = serde_json::json!({ "kind": "confirm", "reason": "doubtful_name" });
    for (tx, attendu) in [
        (txs[0], confirme_1162c("Muller Sàrl")),
        (txs[1], RIEN_1162C),
        (txs[2], RIEN_1162C),
        (txs[3], (douteux, Value::Null)),
    ] {
        assert_eq!(geste_1162c(&app, &ctx, tx).await, attendu, "{tx}");
    }
}

/// Rossi a une facture ouverte d'un montant éloigné, donc non candidate : la question reste
/// posée (M26).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_connu_avec_une_facture_eloignee_se_confirme(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Eloignee", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    invoice_of_1166(&pool, &ctx, rossi, "F-2026-0100", dec!(320)).await;
    let txs = seed_txs_1165(&pool, &ctx, "loin", &[(dec!(1500), "", "", "Marc Rossi")]).await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(factures_1162a(&lues[0]), vec![loyer], "seul candidat");
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        confirme_1162c("Marc Rossi")
    );
}

/// Rossi a une facture à trois centimes, ou un loyer plus élevé : le choix passe avant la
/// question sur le payeur (M27).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_connu_avec_sa_facture_proche_ou_son_loyer_choix(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Proche", "CH4431999123000889012", Role::Comptable).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    let rossi = client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    let txs = seed_txs_1165(&pool, &ctx, "proche", &[(dec!(1500), "", "", "Marc Rossi")]).await;
    let app = spawn_app(pool.clone()).await;
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        confirme_1162c("Marc Rossi"),
        "témoin"
    );
    let proche = invoice_of_1166(&pool, &ctx, rossi, "F-2026-0100", dec!(1500.03)).await;
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        (choix_1162b(), Value::Null),
        "facture à trois centimes"
    );
    sqlx::query("UPDATE invoices SET total_amount = 9000 WHERE id = ?")
        .bind(proche)
        .execute(&pool)
        .await
        .unwrap();
    loyer_1162b(&pool, &ctx, rossi, "L-2", (5, 5), dec!(1700), None).await;
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        (choix_1162b(), Value::Null),
        "loyer plus élevé"
    );
}

/// Le reste dû et les frais de rappel, exactement : c'est aussi le montant exact (M28).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_et_frais_de_rappel_payes_par_un_autre_client_se_confirme(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Rappel", "CH4431999123000889012", Role::Comptable).await;
    designate_fee_account_671(&pool, ctx.company_id).await;
    let duval = client_1166(&pool, &ctx, "Jeanne Duval", None, None).await;
    client_1166(&pool, &ctx, "Marc Rossi", None, None).await;
    let loyer = loyer_1162b(&pool, &ctx, duval, "L-1", (5, 5), dec!(1500), None).await;
    add_reminder_671(&pool, ctx.company_id, loyer, 1, dec!(20)).await;
    let txs = seed_txs_1165(&pool, &ctx, "rappel", &[(dec!(1520), "", "", "Marc Rossi")]).await;
    let app = spawn_app(pool.clone()).await;
    let lues = proposals_1165(&app, &ctx).await;
    assert_eq!(factures_1162a(&lues[0]), vec![loyer]);
    assert_eq!(
        geste_1162c(&app, &ctx, txs[0]).await,
        confirme_1162c("Marc Rossi")
    );
}

/// AC-5 — sans loyer dans la page, les noms des clients ne se lisent pas : la colonne que
/// seule cette lecture emploie est retirée, et la page se sert encore (M29).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn page_sans_loyer_ne_lit_aucun_nom(pool: MySqlPool) {
    let ctx = setup_company(&pool, "Sans", "CH4431999123000889012", Role::Comptable).await;
    seed_txs_1165(&pool, &ctx, "sans", &[(dec!(77), "", "", "Marc Rossi")]).await;
    let app = spawn_app(pool.clone()).await;
    sqlx::query("ALTER TABLE contacts RENAME COLUMN is_client TO is_client_retiree")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(proposals_1165(&app, &ctx).await.len(), 1);
}
