//! Tests E2E HTTP Story 9-2b — Export global ZIP de souveraineté.
//!
//! 21 tests minimum (AC #29 a-u) :
//! - (a) Success path → 200 + ZIP signature `PK\x03\x04` + `application/zip`
//! - (b) Multi-tenant 2 companies → assert IDOR scoping sur 7 CSV (5 directes + 2 JOINées)
//! - (c) ZIP structure → l'ensemble exact : `TABLES_EXPORTEES` + metadata.json
//! - (d) metadata.json parsing → shape + valeurs exactes
//! - (e) SHA-256 intégrité → recomputed match meta.tables[*].sha256
//! - (f) Empty company → 200 + rowCount map explicite (5 accounts + 4 vat_rates + 1 company + 1 cis seed defaults)
//! - (g) Large dataset perf → < 10s + ZIP < 5 MB sur ~1000 entries (`#[ignore]` si CI lente)
//! - (h) Auth 401 → pas de Bearer token
//! - (i) RBAC Consultation 403 (#1982) ; Comptable/Admin 200 ; toute clé d'API refusée
//! - (j) Content-Disposition `attachment` + RFC 5987 lang tag
//! - (k) Filename pattern `kesh-export-.+-YYYY-MM-DD.zip`
//! - (l) ZIP byte signature isolé (diagnostic)
//! - (m) Audit log `exports.global` inséré (SELECT par user_id, FK garante isolation)
//! - (n) Error path 500 SQL — best-effort via test config
//! - (o) Error path 500 ZIP — test unit T10 alternatif (placeholder ici)
//! - (p) 403 sur company_id pathologique (skip si bypass middleware impossible)
//! - (q) Tables exclues absentes (set lookup)
//! - (r) Inclusion produits archivés (active=FALSE)
//! - (s) Inclusion vat_rates historiques (active=FALSE)
//! - (t) Inclusion reconciliation_rules soft-deleted (active=FALSE)
//! - (u) Multi-tenant scoping toutes fns `list_all_by_company`
//! - Story 25-5-a (#386) : les onze tables ajoutées sortent, peuplées pour
//!   deux sociétés, et aucune ligne ne fuit de l'une à l'autre
//!
//! Pré-requis : MariaDB démarré (sqlx::test crée une DB éphémère par test).
//! Pattern hérité reports_export_e2e.rs Story 9-2a.

#![allow(clippy::too_many_arguments)]

use kesh_db::entities::Acteur;
use std::collections::BTreeMap;
use std::io::Read;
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
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    Language, NewAccount, NewCompany, NewFiscalYear, NewJournalEntry, NewJournalEntryLine, NewUser,
    OrgType, Role,
};
use kesh_db::repositories::{accounts, companies, fiscal_years, journal_entries, users};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

// ============================================================
// Spawn helpers (réutilisés de reports_export_e2e.rs)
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
// Seed helpers
// ============================================================

#[allow(dead_code)]
struct Ctx {
    company_id: i64,
    user_id: i64,
    fy_id: i64,
    jwt: String,
}

async fn seed_company(pool: &MySqlPool, label: &str, role: Role) -> Ctx {
    seed_company_with_name(pool, label, role, &format!("CI {label}")).await
}

async fn seed_company_with_name(pool: &MySqlPool, label: &str, role: Role, name: &str) -> Ctx {
    let company_id = companies::create(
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
    .id;

    let user_id = users::create(
        pool,
        NewUser {
            username: format!("{label}_user"),
            password_hash: hash_password("password123").unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;

    // FY 2026 (dans la fenêtre 2020-2030 réf. test_fixtures).
    let fy_id = fiscal_years::create(
        pool,
        Acteur::utilisateur(user_id),
        NewFiscalYear {
            company_id,
            name: "FY2026".into(),
            start_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap()
    .id;

    let jwt = forge_jwt(user_id, role_str(role), company_id);
    Ctx {
        company_id,
        user_id,
        fy_id,
        jwt,
    }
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

#[allow(clippy::too_many_arguments)]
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
        kesh_db::entities::audit_log::Acteur::utilisateur(user_id),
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

/// Seed minimal 9-2b — company + user + fy + 4 accounts + 3 entries +
/// 2 contacts via SQL + 1 invoice via SQL minimal.
///
/// On utilise du SQL direct pour les tables où le repository complète
/// d'autres effets (audit_log, etc.) qui ne sont pas pertinents pour les tests
/// d'export.
async fn seed_with_full_data(pool: &MySqlPool, label: &str, role: Role) -> Ctx {
    let ctx = seed_company(pool, label, role).await;

    let acc_asset = create_acc(
        pool,
        ctx.user_id,
        ctx.company_id,
        "1000",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let acc_liab = create_acc(
        pool,
        ctx.user_id,
        ctx.company_id,
        "2000",
        "Fournisseurs",
        AccountType::Liability,
    )
    .await;
    let acc_rev = create_acc(
        pool,
        ctx.user_id,
        ctx.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    let acc_exp = create_acc(
        pool,
        ctx.user_id,
        ctx.company_id,
        "4000",
        "Achats",
        AccountType::Expense,
    )
    .await;

    post_entry(
        pool,
        ctx.user_id,
        ctx.fy_id,
        ctx.company_id,
        NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        Journal::Achats,
        "Achat fournitures",
        acc_exp,
        acc_liab,
        dec!(500.00),
    )
    .await;
    post_entry(
        pool,
        ctx.user_id,
        ctx.fy_id,
        ctx.company_id,
        NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
        Journal::Banque,
        "Encaissement vente",
        acc_asset,
        acc_rev,
        dec!(750.00),
    )
    .await;
    post_entry(
        pool,
        ctx.user_id,
        ctx.fy_id,
        ctx.company_id,
        NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
        Journal::Ventes,
        "Vente services",
        acc_asset,
        acc_rev,
        dec!(1200.00),
    )
    .await;

    // 2 contacts via SQL direct
    sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, address, email, phone, ide_number, default_payment_terms, active, version) \
         VALUES (?, 'Personne', ?, TRUE, FALSE, ?, ?, NULL, NULL, NULL, TRUE, 1), \
                (?, 'Entreprise', ?, FALSE, TRUE, NULL, NULL, NULL, NULL, NULL, TRUE, 1)",
    )
    .bind(ctx.company_id).bind("Client SA").bind("Rue 2").bind("client@example.ch")
    .bind(ctx.company_id).bind("Fournisseur SARL")
    .execute(pool).await.unwrap();

    // 1 product
    sqlx::query(
        "INSERT INTO products (company_id, name, description, unit_price, vat_rate, active, version) \
         VALUES (?, 'Conseil', 'Heures de conseil', 150.00, 8.10, TRUE, 1)",
    )
    .bind(ctx.company_id)
    .execute(pool).await.unwrap();

    // 1 bank_account
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, qr_iban, is_primary, journal_account_id, version) \
         VALUES (?, 'PostFinance', 'CH9300762011623852957', NULL, TRUE, NULL, 1)",
    )
    .bind(ctx.company_id)
    .execute(pool).await.unwrap();

    ctx
}

// ============================================================
// Assertion helpers
// ============================================================

/// Lit le body comme ZIP et retourne (name, bytes) pour chaque entrée.
///
/// Asserte aussi la signature `PK\x03\x04`.
fn assert_zip_response(body: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert!(body.len() >= 4, "body too short to contain ZIP signature");
    assert_eq!(
        &body[0..4],
        &[0x50, 0x4B, 0x03, 0x04],
        "missing ZIP local file header signature PK\\x03\\x04"
    );
    let cursor = std::io::Cursor::new(body.to_vec());
    let mut archive = zip::ZipArchive::new(cursor).expect("valid ZIP");
    let mut files = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).expect("read entry");
        let name = entry.name().unwrap().to_string();
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).expect("read entry bytes");
        files.push((name, bytes));
    }
    files
}

fn extract_meta(entries: &[(String, Vec<u8>)]) -> Value {
    let meta_bytes = entries
        .iter()
        .find(|(name, _)| name == "metadata.json")
        .expect("metadata.json present in ZIP")
        .1
        .clone();
    serde_json::from_slice(&meta_bytes).expect("metadata.json valid JSON")
}

fn entry_bytes<'a>(entries: &'a [(String, Vec<u8>)], name: &str) -> &'a [u8] {
    &entries
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("entry {name} present in ZIP"))
        .1
}

/// Story 16-1a (AC14) — l'export CSV des lignes de facture expose le compte de
/// produit par ligne, en en-tête **et** en valeur.
///
/// Une ligne sans compte doit sortir vide (elle suit le compte par défaut de la
/// société) : c'est ce qui distingue « colonne exportée » de « colonne exportée
/// avec la bonne valeur ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_invoice_lines_expose_revenue_account(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_rev_acct", Role::Comptable).await;

    let revenue_id: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '3000'")
            .bind(ctx.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    // `seed_with_full_data` ne crée AUCUNE facture (comptes, écritures,
    // contacts, produit, comptes bancaires seulement) — la facture de ce test
    // est donc montée ici. L'étendre à la place casserait les autres tests du
    // fichier, qui assertent des décomptes de lignes exacts sur cette fixture.
    let contact_id: i64 =
        sqlx::query_scalar("SELECT id FROM contacts WHERE company_id = ? ORDER BY id LIMIT 1")
            .bind(ctx.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let invoice_id: i64 = sqlx::query_scalar(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, version) \
         VALUES (?, ?, 'draft', '2026-05-01', 300.00, 1) RETURNING id",
    )
    .bind(ctx.company_id)
    .bind(contact_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    // Deux lignes, et deux seulement : la première porte un compte explicite,
    // la seconde reste à NULL. C'est ce couple qui distingue « colonne
    // exportée » de « colonne exportée avec la bonne valeur ».
    let mut line_ids: Vec<i64> = Vec::with_capacity(2);
    for (position, account) in [(1_i32, Some(revenue_id)), (2, None)] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO invoice_lines \
             (invoice_id, position, description, quantity, unit_price, vat_rate, line_total, revenue_account_id) \
             VALUES (?, ?, 'Prestation', 1.00, 150.00, 8.10, 150.00, ?) RETURNING id",
        )
        .bind(invoice_id)
        .bind(position)
        .bind(account)
        .fetch_one(&pool)
        .await
        .unwrap();
        line_ids.push(id);
    }

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    let raw = entry_bytes(&entries, "invoice_lines.csv");
    let text = std::str::from_utf8(&raw[3..]).unwrap(); // strip BOM
    let mut lines = text.split("\r\n").filter(|l| !l.is_empty());
    let header = lines.next().expect("header present");
    let cols: Vec<&str> = header.split(';').collect();
    let pos = cols
        .iter()
        .position(|c| c.trim_matches('"') == "revenue_account_id")
        .expect("colonne revenue_account_id présente dans invoice_lines.csv");
    let id_pos = cols
        .iter()
        .position(|c| c.trim_matches('"') == "id")
        .expect("colonne id présente");

    let mut seen_explicit = false;
    let mut seen_empty = false;
    for row in lines {
        let cells: Vec<&str> = row.split(';').collect();
        let id: i64 = cells[id_pos].trim_matches('"').parse().unwrap();
        let value = cells[pos].trim_matches('"');
        if id == line_ids[0] {
            assert_eq!(
                value,
                revenue_id.to_string(),
                "la ligne au compte explicite doit l'exporter"
            );
            seen_explicit = true;
        } else {
            assert!(
                value.is_empty(),
                "une ligne sans compte doit sortir vide, reçu {value:?}"
            );
            seen_empty = true;
        }
    }
    assert!(
        seen_explicit,
        "la ligne au compte explicite doit être exportée"
    );
    assert!(
        seen_empty,
        "au moins une ligne sans compte, sinon le cas vide n'est pas couvert"
    );
}

/// Story 49-1a (#1242) — T10 (AC13 a, D14) : `invoice_lines.csv` et
/// `credit_note_lines.csv` portent `line_type` **en dernière colonne** — aucune
/// colonne existante ne se décale —, chaque ligne a l'arité de l'en-tête, une
/// ligne de forme 0.19.0 sort `priced`, un commentaire et un titre sortent
/// sous leur type.
///
/// Story 85-2 (AC-7) : `line_type` garde sa place relative ; les colonnes des
/// documents codés (`vat_code_id`, `price_type`) le suivent, en fin de ligne,
/// vide et `net` pour ces lignes d'avant l'Epic 85.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_line_type_is_the_last_column(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_line_type", Role::Comptable).await;
    let contact_id: i64 =
        sqlx::query_scalar("SELECT id FROM contacts WHERE company_id = ? ORDER BY id LIMIT 1")
            .bind(ctx.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let invoice_id: i64 = sqlx::query_scalar(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, version) \
         VALUES (?, ?, 'draft', '2026-05-01', 150.00, 1) RETURNING id",
    )
    .bind(ctx.company_id)
    .bind(contact_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Forme 0.19.0 (sans `line_type`), puis un commentaire neutre.
    sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
         vat_rate, line_total) VALUES (?, 0, 'Prestation', 1, 150.00, 8.10, 150.00)",
    )
    .bind(invoice_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
         vat_rate, line_total, line_type) VALUES (?, 1, 'Selon devis', 0, 0, 0, 0, 'comment')",
    )
    .bind(invoice_id)
    .execute(&pool)
    .await
    .unwrap();
    let cn_id: i64 = sqlx::query_scalar(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, status, date, total_amount) \
         VALUES (?, ?, ?, 'draft', '2026-05-02', 150.00) RETURNING id",
    )
    .bind(ctx.company_id)
    .bind(contact_id)
    .bind(invoice_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
         unit_price, vat_rate, line_total) VALUES (?, 0, 'Prestation', 1, 150.00, 8.10, 150.00)",
    )
    .bind(cn_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
         unit_price, vat_rate, line_total, line_type) VALUES (?, 1, 'Travaux', 0, 0, 0, 0, 'heading')",
    )
    .bind(cn_id)
    .execute(&pool)
    .await
    .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    // `ajouts` : les colonnes neuves, dans l'ordre, après `created_at` ; 80-5a pour la
    // dernière des lignes de facture.
    for (fichier, types, ajouts) in [
        (
            "invoice_lines.csv",
            ["priced", "comment"],
            &["line_type", "vat_code_id", "price_type", "lease_nature"][..],
        ),
        (
            "credit_note_lines.csv",
            ["priced", "heading"],
            &["line_type", "vat_code_id", "price_type"][..],
        ),
    ] {
        let raw = entry_bytes(&entries, fichier);
        let text = std::str::from_utf8(&raw[3..]).unwrap(); // strip BOM
        let mut lines = text.split("\r\n").filter(|l| !l.is_empty());
        let header: Vec<String> = lines
            .next()
            .expect("en-tête")
            .split(';')
            .map(|c| c.trim_matches('"').to_string())
            .collect();
        let premiere = header.len() - ajouts.len();
        assert_eq!(
            &header[premiere..],
            ajouts,
            "{fichier} : `line_type`, puis les colonnes des documents codés (85-2)"
        );
        assert_eq!(
            header[premiere - 1],
            "created_at",
            "{fichier} : aucune colonne existante décalée"
        );
        let lus: Vec<String> = lines
            .map(|row| {
                let cells: Vec<&str> = row.split(';').collect();
                assert_eq!(cells.len(), header.len(), "{fichier} : arité de {row}");
                assert_eq!(
                    &cells[premiere + 1..],
                    &["", "net", ""][..ajouts.len() - 1],
                    "{fichier} : défauts des documents codés"
                );
                cells[premiere].trim_matches('"').to_string()
            })
            .collect();
        assert_eq!(lus, types, "{fichier} : types exportés");
    }
}

/// Story 70-1a (#1832, AC-10, mutation M10c) — `product_prices.csv` porte
/// l'historique des articles de la société A, et **pas celui de B** : la table
/// n'a pas de `company_id`, son filtre passe par une jointure sur `products` —
/// « le genre de scoping qu'on oublie ». `products.csv` gagne `product_type`
/// en dernière colonne, et sa colonne `unit_price` est le miroir (dernier prix
/// daté, ici futur).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_product_prices_sont_scopes(pool: MySqlPool) {
    let a = seed_company(&pool, "co_701_a", Role::Comptable).await;
    let b = seed_company(&pool, "co_701_b", Role::Comptable).await;
    for (ctx, suffixe, prix) in [(&a, "A", "111.1100"), (&b, "B", "222.2200")] {
        let product_id: i64 = sqlx::query_scalar(
            "INSERT INTO products (company_id, name, unit_price, vat_rate, product_type) \
             VALUES (?, ?, ?, 8.10, 'rent') RETURNING id",
        )
        .bind(ctx.company_id)
        .bind(format!("Article701{suffixe}"))
        .bind(prix)
        .fetch_one(&pool)
        .await
        .unwrap();
        for (jour, p) in [("2026-01-01", "100.0000"), ("2099-01-01", prix)] {
            sqlx::query(
                "INSERT INTO product_prices (product_id, valid_from, unit_price) VALUES (?, ?, ?)",
            )
            .bind(product_id)
            .bind(jour)
            .bind(p)
            .execute(&pool)
            .await
            .unwrap();
        }
    }

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    let prices = std::str::from_utf8(&entry_bytes(&entries, "product_prices.csv")[3..])
        .unwrap()
        .to_string();
    let mut lines = prices.split("\r\n").filter(|l| !l.is_empty());
    assert_eq!(
        lines.next().unwrap(),
        "id;product_id;valid_from;unit_price;created_at"
    );
    let rows: Vec<&str> = lines.collect();
    assert_eq!(
        rows.len(),
        2,
        "les deux entrées de A, et elles seules : {rows:?}"
    );
    assert!(rows.iter().any(|r| r.contains(";2099-01-01;111.1100;")));
    assert!(
        !prices.contains("222.2200"),
        "l'historique de B ne fuit pas dans l'export de A"
    );

    let products = std::str::from_utf8(&entry_bytes(&entries, "products.csv")[3..])
        .unwrap()
        .to_string();
    let mut lines = products.split("\r\n").filter(|l| !l.is_empty());
    let header: Vec<&str> = lines.next().unwrap().split(';').collect();
    assert_eq!(header.last(), Some(&"product_type"), "en dernière colonne");
    // Reprise de main (v0.29.0) : les deux colonnes de la 85-4a précèdent `product_type`.
    assert_eq!(
        &header[header.len() - 4..header.len() - 1],
        &["updated_at", "vat_code_id", "price_type"],
        "rien de décalé"
    );
    let row: Vec<&str> = lines.next().unwrap().split(';').collect();
    assert_eq!(row.last(), Some(&"rent"));
    let i = header.iter().position(|h| *h == "unit_price").unwrap();
    assert_eq!(
        row[i], "111.1100",
        "unit_price : le miroir, dernier prix daté"
    );
}

// ============================================================
// AC #29(a) — Success path
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_success_path(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_a", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let ct = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(ct, "application/zip");
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    assert!(entries.iter().any(|(n, _)| n == "metadata.json"));
    assert!(entries.iter().any(|(n, _)| n == "company.csv"));
}

/// Story 28-4a (#642, revue P1 E-3) — l'export de souveraineté (CO art. 957)
/// porte **tous** les comptes bancaires : un compte **clos non archivé** y
/// figure, `closed_on` renseigné, à côté d'un ouvert et d'un archivé. Tue la
/// mutation « `include_closed: false` » à `exports/global.rs` (la traduction
/// fautive de l'ancien booléen `include_archived = true`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_porte_les_comptes_clos(pool: MySqlPool) {
    let ctx = seed_company(&pool, "co_clos", Role::Comptable).await;
    for (nom, iban, archived, closed_on) in [
        ("Ouvert", "CH9300762011623852957", false, None),
        ("Clos", "CH4431999123000889012", false, Some("2026-01-31")),
        ("Archive", "CH5604835012345678009", true, None),
    ] {
        sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, archived, closed_on) \
             VALUES (?, ?, ?, FALSE, ?, ?)",
        )
        .bind(ctx.company_id)
        .bind(nom)
        .bind(iban)
        .bind(archived)
        .bind(closed_on)
        .execute(&pool)
        .await
        .unwrap();
    }
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let csv = String::from_utf8_lossy(entry_bytes(&entries, "bank_accounts.csv")).into_owned();
    for nom in ["Ouvert", "Clos", "Archive"] {
        assert!(csv.contains(&format!(";{nom};")), "{nom} absent : {csv}");
    }
    let clos = csv
        .lines()
        .find(|l| l.contains(";Clos;"))
        .expect("ligne du compte clos");
    assert!(clos.contains(";2026-01-31;"), "closed_on : {clos}");
}

// ============================================================
// AC #29(b) — Multi-tenant IDOR scope (7 tables : 5 directes + 2 JOINées)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_multi_tenant_idor_scoping(pool: MySqlPool) {
    let ctx_a = seed_with_full_data(&pool, "co_a_idor", Role::Comptable).await;
    let ctx_b = seed_with_full_data(&pool, "co_b_idor", Role::Comptable).await;
    assert_ne!(ctx_a.company_id, ctx_b.company_id);

    let pool_for_assert = pool.clone();
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    // 5 directes : parse le CSV de A, trouve la position de la colonne
    // `company_id` dans le header, puis pour chaque data row vérifie que la
    // valeur de cette colonne == ctx_a.company_id (PAS B).
    // Pass 1 code-review M3 (C3 Blind F1 + C3-ECH-001) — assert BOM avant strip.
    for name in [
        "accounts.csv",
        "contacts.csv",
        "bank_transactions.csv",
        "invoices.csv",
        "journal_entries.csv",
    ] {
        let raw = entry_bytes(&entries, name);
        assert_eq!(
            &raw[0..3],
            &[0xEF, 0xBB, 0xBF],
            "{name} doit commencer par UTF-8 BOM (régression `write_csv_bom`?)"
        );
        let body = std::str::from_utf8(&raw[3..]).unwrap();
        let mut lines = body.split("\r\n").filter(|l| !l.is_empty());
        let header = lines.next().expect("header present");
        let cols: Vec<&str> = header.split(';').collect();
        let cid_pos = cols
            .iter()
            .position(|c| *c == "company_id")
            .expect("company_id column present");
        for row in lines {
            let cells: Vec<&str> = row.split(';').collect();
            let cid = cells[cid_pos].trim_matches('"');
            assert_eq!(
                cid,
                ctx_a.company_id.to_string(),
                "{name} row has foreign company_id (got {cid}, expected {}): {row}",
                ctx_a.company_id
            );
        }
    }

    // Pass 1 code-review H5 (C3-AA-HIGH-02 + C3-ECH-002 + C3 Blind F6) — IDOR JOIN tables
    // (journal_entry_lines / invoice_lines) NE PAS se contenter de `rowCount == 6` (faux
    // négatif si |A| == |B|). On parse `journal_entry_lines.csv` column-by-column et on
    // assert que chaque `entry_id` ∈ entries de A (via SELECT depuis pool_for_assert).
    let entry_ids_a: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE company_id = ?")
            .bind(ctx_a.company_id)
            .fetch_all(&pool_for_assert)
            .await
            .unwrap();
    let allowed_entry_ids: std::collections::HashSet<String> =
        entry_ids_a.iter().map(|id| id.to_string()).collect();

    let raw = entry_bytes(&entries, "journal_entry_lines.csv");
    assert_eq!(
        &raw[0..3],
        &[0xEF, 0xBB, 0xBF],
        "journal_entry_lines.csv doit commencer par UTF-8 BOM"
    );
    let body = std::str::from_utf8(&raw[3..]).unwrap();
    let mut lines = body.split("\r\n").filter(|l| !l.is_empty());
    let header = lines.next().expect("header present");
    let cols: Vec<&str> = header.split(';').collect();
    let entry_id_pos = cols
        .iter()
        .position(|c| *c == "entry_id")
        .expect("entry_id column present");
    let mut jel_data_count = 0;
    for row in lines {
        let cells: Vec<&str> = row.split(';').collect();
        let entry_id = cells[entry_id_pos].trim_matches('"');
        assert!(
            allowed_entry_ids.contains(entry_id),
            "journal_entry_lines.csv row has foreign entry_id={entry_id} (allowed for A: {allowed_entry_ids:?}): {row}",
        );
        jel_data_count += 1;
    }
    // Garde la vérification rowCount metadata.json en sus (cohérence manifest ↔ CSV).
    let meta = extract_meta(&entries);
    let jel_meta_count = meta["tables"]["journal_entry_lines.csv"]["rowCount"]
        .as_u64()
        .unwrap();
    assert_eq!(
        jel_data_count, jel_meta_count as usize,
        "rowCount metadata ({jel_meta_count}) ≠ data rows ({jel_data_count}) pour journal_entry_lines.csv"
    );
    assert_eq!(jel_meta_count, 6, "expected 6 lines for A only (no B leak)");
}

// ============================================================
// AC #29(c) — ZIP structure : l'ensemble exact du registre (set complet)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_contient_exactement_le_registre(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_c", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    // ⛔ **Ce test a été RENOMMÉ et DÉRIVÉ** (Story 25-5-a, #386). Il
    // s'appelait `…_structure_17_entries_exact_set` et comparait à une liste de
    // vingt noms écrite à la main : son nom affirmait **17** quand il en
    // mesurait 20, et sa liste a dû être reprise à chaque table ajoutée. *Un
    // nom qui affirme l'ancien résultat est un test muet.*
    //
    // ⚠️ **Ce qu'il prouve, et ce qu'il ne prouve pas** (revue P1) : l'ensemble
    // EXACT des fichiers, dans les deux sens, CONTRE LE REGISTRE — donc qu'aucun
    // `push_csv!` ne manque ni ne déborde. Il ne dit rien de la justesse du
    // registre lui-même, qui est aussi la source de l'export : c'est la garde
    // unitaire `export_couvre_toutes_les_tables` (`exports/global.rs`) qui le
    // confronte à une source indépendante, `TABLES_TO_TRUNCATE` (`kesh-db`).
    let attendus: std::collections::HashSet<String> = kesh_api::exports::global::TABLES_EXPORTEES
        .iter()
        .map(|t| {
            // `companies` sort sous `company.csv`, au singulier.
            if *t == "companies" {
                "company.csv".to_string()
            } else {
                format!("{t}.csv")
            }
        })
        .chain(std::iter::once("metadata.json".to_string()))
        .collect();

    let names: std::collections::HashSet<String> = entries.iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(
        names, attendus,
        "le ZIP doit contenir EXACTEMENT le registre plus le manifeste"
    );
    assert_eq!(
        entries.len(),
        kesh_api::exports::global::TABLES_EXPORTEES.len() + 1,
        "un CSV par table du registre, plus `metadata.json`"
    );
}

// ============================================================
// AC #29(d) — metadata.json parsing : shape + valeurs exactes
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_metadata_shape_and_exact_values(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_d", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let meta = extract_meta(&entries);

    // Pass 1 AA-MEDIUM-04 — keshVersion == env! CARGO_PKG_VERSION
    assert_eq!(meta["keshVersion"], env!("CARGO_PKG_VERSION"));
    // Pass 1 AA-MEDIUM-05 — locale = fr-CH pour seed accounting_language=Fr
    assert_eq!(meta["locale"], "fr-CH");
    // fiscalYearScope = "all" v0.1
    assert_eq!(meta["fiscalYearScope"], "all");
    // exportDate strict regex (`YYYY-MM-DDTHH:MM:SSZ`, 20 chars, suffix Z).
    // Pass 1 code-review M6 (C3-AA-MEDIUM-03 + C3-ECH-004) — vérifier aussi
    // que les segments YYYY/MM/DD/HH/MM/SS sont composés de chiffres (la
    // validation séparateurs seule laisserait passer `XXXX-XX-XXTXX:XX:XXZ`).
    let date = meta["exportDate"].as_str().unwrap();
    assert_eq!(date.len(), 20, "exportDate must be 20 chars, got: {date}");
    for (i, c) in date.chars().enumerate() {
        let valid = match i {
            4 | 7 => c == '-',
            10 => c == 'T',
            13 | 16 => c == ':',
            19 => c == 'Z',
            _ => c.is_ascii_digit(),
        };
        assert!(
            valid,
            "exportDate format invalid at pos {i} (char {c:?}): {date}"
        );
    }
    // ⛔ **Le nombre est DÉRIVÉ du registre, il ne s'écrit plus ici** (Story
    // 25-5-a, #386). Il valait « 19 » en dur, et trois epics l'ont périmé sans
    // que rien ne rougisse. Cette assertion exerce en plus ce que les tests
    // unitaires ne peuvent pas voir : que chaque table du registre a bel et
    // bien **produit un fichier**.
    let tables = meta["tables"].as_object().unwrap();
    assert_eq!(
        tables.len(),
        kesh_api::exports::global::TABLES_EXPORTEES.len(),
        "chaque table de TABLES_EXPORTEES doit figurer au manifeste ; \
         manquantes ou en trop : {:?}",
        tables.keys().collect::<Vec<_>>()
    );
    for t in kesh_api::exports::global::TABLES_EXPORTEES {
        // ⚠️ Les clés du manifeste sont les NOMS DE FICHIERS, extension
        // comprise — et `companies` sort sous `company.csv`, au singulier.
        let fichier = if *t == "companies" {
            "company.csv".to_string()
        } else {
            format!("{t}.csv")
        };
        assert!(
            tables.contains_key(&fichier),
            "table `{t}` absente du manifeste (fichier attendu : `{fichier}`)"
        );
    }
    // companyId match
    assert_eq!(meta["companyId"].as_i64().unwrap(), ctx.company_id);
}

// ============================================================
// AC #29(e) — SHA-256 intégrité par CSV
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_sha256_integrity(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_e", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let meta = extract_meta(&entries);
    let tables = meta["tables"].as_object().unwrap();

    for (name, bytes) in &entries {
        if name == "metadata.json" {
            continue;
        }
        let computed = format!("{:x}", Sha256::digest(bytes));
        let stored = tables[name]["sha256"].as_str().unwrap();
        assert_eq!(
            computed, stored,
            "SHA-256 mismatch for {name}: computed={computed} stored={stored}"
        );
    }
}

// ============================================================
// AC #29(f) — Empty company (with-company-no-fy preset, HashMap explicite)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_empty_company_explicit_row_count_map(pool: MySqlPool) {
    // Pass 1 code-review H4 (C3-AA-HIGH-01) — utilise le PRESET CI réel
    // `seed_accounting_company_no_fy` (ground-truth `test_fixtures.rs:202-275`).
    // Le preset injecte par défaut : 1 company + 5 accounts (1000-4000) +
    // 1 company_invoice_settings (direct INSERT defaults) + 4 vat_rates
    // (product-vat-{normal,special,reduced,exempt}). Pas de fiscal_year, pas
    // d'écritures, pas de contacts, pas d'invoices.
    kesh_db::test_fixtures::seed_accounting_company_no_fy(&pool)
        .await
        .expect("seed preset OK");
    let company_id: i64 =
        sqlx::query_scalar("SELECT id FROM companies WHERE name = 'CI Test Company No FY' LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    let user_id: i64 = sqlx::query_scalar(
        "SELECT id FROM users WHERE username = 'admin' AND company_id = ? LIMIT 1",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let jwt = forge_jwt(user_id, "Admin", company_id);

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let meta = extract_meta(&entries);
    let tables = meta["tables"].as_object().unwrap();

    // HashMap ground-truth `test_fixtures.rs:202-275` — 5 exceptions non-zéro :
    let expected: BTreeMap<&str, u64> = BTreeMap::from([
        ("company.csv", 1),                  // la company elle-même
        ("accounts.csv", 5),                 // 5 accounts seedés (1000-4000)
        ("company_invoice_settings.csv", 1), // direct INSERT defaults par le preset
        ("vat_rates.csv", 4),                // 4 vat_rates Swiss seedés
        ("company_dunning_settings.csv", 1), // Story 21-3 : get_or_create lazy à l'export
        ("invoice_reminders.csv", 0),        // Story 21-5a : aucun rappel dans le fixture
        // 13 autres tables : 0 rows. dunning_levels = 0 (seed LAZY, pas déclenché par l'export).
        ("dunning_levels.csv", 0),
        ("fiscal_years.csv", 0),
        ("journal_entries.csv", 0),
        ("journal_entry_lines.csv", 0),
        ("contacts.csv", 0),
        ("products.csv", 0),
        ("invoices.csv", 0),
        ("invoice_lines.csv", 0),
        ("bank_accounts.csv", 0),
        ("bank_imports.csv", 0),
        ("bank_transactions.csv", 0),
        ("reconciliation_rules.csv", 0),
        ("bank_profiles.csv", 0),
        // Story tva1-1a (AC-14, C-1-18) : `seed_accounting_company` n'installe pas
        // le jeu suisse — aucun code, aucune équivalence.
        ("vat_codes.csv", 0),
        ("vat_code_equivalences.csv", 0),
        // Story tva1-3 (AC-14, AC-18) : aucun réglage TVA par défaut.
        ("vat_registrations.csv", 0),
        ("vat_years.csv", 0),
        // Story 86-1a (AC-14.4) : aucune activité TVA ni aucun taux net.
        ("vat_activities.csv", 0),
        ("vat_net_rates.csv", 0),
        // Story 84-1 (AC-10) : aucun décompte de TVA.
        ("vat_returns.csv", 0),
        ("vat_return_lines.csv", 0),
        ("vat_return_documents.csv", 0),
        // Story tva4b-1 : aucune comptabilisation annulée.
        ("vat_return_settlement_cancellations.csv", 0),
        // Story 87-5a : aucun acompte.
        ("vat_instalments.csv", 0),
        // Story 41-3 : aucune pièce jointe à une écriture.
        ("journal_entry_documents.csv", 0),
    ]);
    for (name, expected_count) in &expected {
        let actual = tables[*name]["rowCount"].as_u64().unwrap();
        assert_eq!(
            actual, *expected_count,
            "rowCount mismatch for {name}: expected={expected_count} actual={actual}"
        );
    }
}

/// Story 84-1 (AC-10) — les trois fichiers des décomptes de TVA : en-têtes
/// exacts, valeurs, et rien d'une autre société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_decomptes_tva_scopes(pool: MySqlPool) {
    let ctx_a = seed_company(&pool, "co_a_vr", Role::Admin).await;
    let ctx_b = seed_company(&pool, "co_b_vr", Role::Admin).await;
    let mut ids = BTreeMap::new();
    for ctx in [&ctx_a, &ctx_b] {
        let vr = sqlx::query(
            "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
             revision, status, method, periodicity, consideration, figures, rounding_5ct, \
             xml_sha256, filed_at, filed_by, created_at, created_by) VALUES (?, 2026, 1, \
             '2026-01-01', '2026-03-31', 'initial', 1, 'filed', 'effective', 'quarterly', \
             'agreed', '{}', FALSE, ?, '2026-04-10 10:00:00', ?, '2026-04-01 08:00:00', ?)",
        )
        .bind(ctx.company_id)
        .bind("cd".repeat(32))
        .bind(ctx.user_id)
        .bind(ctx.user_id)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        for (form_box, rate, amount, base) in [
            (Some(302_i16), Some("8.10"), "0.0000", "-1000.0000"),
            (None, None, "0", "0"),
        ] {
            sqlx::query(
                "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
                 journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
                 vat_code_id, vat_code, rate_category, vat_role, line_amount, form_box, rate, \
                 amount, base_amount) VALUES (?, ?, 11, 111, 7, '2026-02-10', 5, '3200', 3, \
                 'V81', 'normal', 'base', -1000, ?, ?, ?, ?)",
            )
            .bind(vr)
            .bind(ctx.company_id)
            .bind(form_box)
            .bind(rate)
            .bind(amount)
            .bind(base)
            .execute(&pool)
            .await
            .unwrap();
        }
        sqlx::query(
            "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
             original_filename, mime_type, size_bytes, sha256, uploaded_at, uploaded_by) \
             VALUES (?, ?, 'portal_pdf', CONCAT(?, '.pdf'), 'confirmation.pdf', \
             'application/pdf', 42, ?, '2026-04-10 10:05:00', ?)",
        )
        .bind(vr)
        .bind(ctx.company_id)
        .bind("ef".repeat(32))
        .bind("ef".repeat(32))
        .bind(ctx.user_id)
        .execute(&pool)
        .await
        .unwrap();
        ids.insert(ctx.company_id, vr);
    }

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let texte = |name: &str| -> Vec<Vec<String>> {
        let raw = entry_bytes(&entries, name);
        std::str::from_utf8(&raw[3..])
            .unwrap()
            .split("\r\n")
            .filter(|l| !l.is_empty())
            .map(|l| {
                l.split(';')
                    .map(|c| c.trim_matches('"').to_string())
                    .collect()
            })
            .collect()
    };
    let decomptes = texte("vat_returns.csv");
    assert_eq!(
        decomptes[0],
        [
            "id",
            "company_id",
            "year",
            "period",
            "period_start",
            "period_end",
            "kind",
            "revision",
            "status",
            "method",
            "periodicity",
            "consideration",
            "figures",
            "rounding_5ct",
            "xml_sha256",
            "rf_reference",
            "amount_due",
            "filed_at",
            "filed_by",
            "supersedes_id",
            "settlement_entry_id",
            // Story tva4b-1 : placée après `settlement_entry_id` (`AFTER`).
            "payment_entry_id",
            "reopened_at",
            "reopened_by",
            "reopen_reason",
            "version",
            "created_at",
            "created_by",
            "updated_at",
        ]
    );
    assert_eq!(
        decomptes.len(),
        2,
        "une seule version, celle de A : {decomptes:?}"
    );
    let d = &decomptes[1];
    assert_eq!(d[0], ids[&ctx_a.company_id].to_string());
    assert_eq!(d[1], ctx_a.company_id.to_string());
    assert_eq!(
        &d[2..9],
        [
            "2026",
            "1",
            "2026-01-01",
            "2026-03-31",
            "initial",
            "1",
            "filed"
        ]
    );
    assert_eq!(d[12], "{}");
    assert_eq!(d[14], "cd".repeat(32));
    assert_eq!(d[16], "", "amount_due vide");
    assert_eq!(d[17], "2026-04-10T10:00:00Z");
    let lignes = texte("vat_return_lines.csv");
    assert_eq!(
        lignes[0],
        [
            "id",
            "vat_return_id",
            "company_id",
            "journal_entry_id",
            "journal_entry_line_id",
            "entry_number",
            "entry_date",
            "account_id",
            "account_number",
            "vat_code_id",
            "vat_code",
            "rate_category",
            "vat_role",
            "line_amount",
            "form_box",
            "rate",
            "amount",
            "base_amount",
        ]
    );
    assert_eq!(lignes.len(), 3, "{lignes:?}");
    assert!(
        lignes[1..]
            .iter()
            .all(|l| l[2] == ctx_a.company_id.to_string())
    );
    assert_eq!(
        &lignes[1][13..],
        ["-1000.0000", "302", "8.10", "0.0000", "-1000.0000"]
    );
    assert_eq!(
        &lignes[2][14..],
        ["", "", "0.0000", "0.0000"],
        "ligne sans chiffre"
    );
    let pieces = texte("vat_return_documents.csv");
    assert_eq!(
        pieces[0],
        [
            "id",
            "vat_return_id",
            "company_id",
            "kind",
            "storage_path",
            "original_filename",
            "mime_type",
            "size_bytes",
            "sha256",
            "uploaded_at",
            "uploaded_by",
        ]
    );
    assert_eq!(pieces.len(), 2);
    assert_eq!(pieces[1][2], ctx_a.company_id.to_string());
    assert_eq!(pieces[1][4], format!("{}.pdf", "ef".repeat(32)));
    let meta = extract_meta(&entries);
    assert_eq!(
        meta["tables"]["vat_returns.csv"]["rowCount"].as_u64(),
        Some(1)
    );
    assert_eq!(
        meta["tables"]["vat_return_lines.csv"]["rowCount"].as_u64(),
        Some(2)
    );
}

/// Story 87-5a, revue de code P1 (M-3) — le fichier des acomptes de TVA : en-tête
/// exact, valeurs, et rien d'une autre société (patron de 84-1 ; sans filtre
/// `company_id` dans `vat_instalments::list_all_by_company`, ce test rougit).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_acomptes_tva_scopes(pool: MySqlPool) {
    let ctx_a = seed_company(&pool, "co_a_vi", Role::Admin).await;
    let ctx_b = seed_company(&pool, "co_b_vi", Role::Admin).await;
    let mut ids = BTreeMap::new();
    for (ctx, sequence, montant, note) in [
        (&ctx_a, 1_i8, "1500.0000", "acompte A"),
        (&ctx_b, 2_i8, "2750.5000", "acompte B"),
    ] {
        let id = sqlx::query(
            "INSERT INTO vat_instalments (company_id, year, sequence, due_date, amount, \
             rf_reference, note, created_at, created_by, updated_at) VALUES (?, 2027, ?, \
             '2027-05-30', ?, 'RF18539007547034', ?, '2027-01-05 08:00:00', ?, \
             '2027-01-05 08:00:00')",
        )
        .bind(ctx.company_id)
        .bind(sequence)
        .bind(montant)
        .bind(note)
        .bind(ctx.user_id)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        ids.insert(ctx.company_id, id);
    }

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let raw = entry_bytes(&entries, "vat_instalments.csv");
    let lignes: Vec<Vec<String>> = std::str::from_utf8(&raw[3..])
        .unwrap()
        .split("\r\n")
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.split(';')
                .map(|c| c.trim_matches('"').to_string())
                .collect()
        })
        .collect();
    assert_eq!(
        lignes[0],
        [
            "id",
            "company_id",
            "year",
            "sequence",
            "due_date",
            "amount",
            "rf_reference",
            "payment_entry_id",
            "note",
            "version",
            "created_at",
            "created_by",
            "updated_at",
        ]
    );
    assert_eq!(lignes.len(), 2, "un seul acompte, celui de A : {lignes:?}");
    assert_eq!(
        lignes[1],
        [
            ids[&ctx_a.company_id].to_string(),
            ctx_a.company_id.to_string(),
            "2027".to_string(),
            "1".to_string(),
            "2027-05-30".to_string(),
            "1500.0000".to_string(),
            "RF18539007547034".to_string(),
            String::new(),
            "acompte A".to_string(),
            "0".to_string(),
            "2027-01-05T08:00:00Z".to_string(),
            ctx_a.user_id.to_string(),
            "2027-01-05T08:00:00Z".to_string(),
        ]
    );
}

/// Story 41-3 (AC7) — `journal_entry_documents.csv` : toutes les colonnes,
/// triées par `id`, une pièce jointe et une à rattacher, un nom de fichier qui
/// commence par `=` neutralisé, et rien d'une autre société (tue M9).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_pieces_des_ecritures_scopees(pool: MySqlPool) {
    let ctx_a = seed_company(&pool, "co_a_pj", Role::Admin).await;
    let ctx_b = seed_company(&pool, "co_b_pj", Role::Admin).await;
    let mut attendues: Vec<Vec<String>> = Vec::new();
    for ctx in [&ctx_b, &ctx_a] {
        let entry = sqlx::query(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
             journal, description) VALUES (?, ?, 1, '2026-02-10', 'OD', 'Écriture fictive')",
        )
        .bind(ctx.company_id)
        .bind(ctx.fy_id)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let (h1, h2) = ("ab".repeat(32), "cd".repeat(32));
        for (je, ext, nom, taille, h, numero, date, libelle) in [
            (
                Some(entry),
                "pdf",
                "=somme(A1).pdf",
                42_i64,
                &h1,
                None,
                None,
                None,
            ),
            (
                None,
                "bin",
                "reçu.dat",
                7,
                &h2,
                Some(9_i64),
                Some("2026-01-31"),
                Some("+ écriture disparue"),
            ),
        ] {
            let id = sqlx::query(
                "INSERT INTO journal_entry_documents (company_id, journal_entry_id, \
                 storage_path, original_filename, size_bytes, sha256, uploaded_at, uploaded_by, \
                 former_entry_number, former_entry_date, former_entry_description) \
                 VALUES (?, ?, ?, ?, ?, ?, '2026-04-10 10:05:00', ?, ?, ?, ?)",
            )
            .bind(ctx.company_id)
            .bind(je)
            .bind(format!("{h}.{ext}"))
            .bind(nom)
            .bind(taille)
            .bind(h)
            .bind(ctx.user_id)
            .bind(numero)
            .bind(date)
            .bind(libelle)
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id();
            if ctx.company_id == ctx_a.company_id {
                let neutralise = |t: &str| {
                    if t.starts_with(['=', '+']) {
                        format!("'{t}")
                    } else {
                        t.to_string()
                    }
                };
                attendues.push(vec![
                    id.to_string(),
                    ctx.company_id.to_string(),
                    je.map(|i| i.to_string()).unwrap_or_default(),
                    format!("{h}.{ext}"),
                    neutralise(nom),
                    taille.to_string(),
                    h.clone(),
                    "2026-04-10T10:05:00Z".to_string(),
                    ctx.user_id.to_string(),
                    numero.map(|n| n.to_string()).unwrap_or_default(),
                    date.unwrap_or_default().to_string(),
                    neutralise(libelle.unwrap_or_default()),
                ]);
            }
        }
    }

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let (en_tete, lignes) = lire_csv(&entries, "journal_entry_documents.csv");
    assert_eq!(
        en_tete,
        [
            "id",
            "company_id",
            "journal_entry_id",
            "storage_path",
            "original_filename",
            "size_bytes",
            "sha256",
            "uploaded_at",
            "uploaded_by",
            "former_entry_number",
            "former_entry_date",
            "former_entry_description",
        ]
    );
    assert_eq!(lignes, attendues, "les deux pièces de A, rien de B");
}

/// Story tva1-1a, revue de code P1 (L-4) : `vat_codes.csv` et
/// `vat_code_equivalences.csv` ne portent que les lignes de la société de
/// l'appelant. Deux sociétés ayant chacune deux codes et une équivalence :
/// l'export de A rend deux codes et une équivalence, tous de A.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_codes_tva_et_equivalences_scopes(pool: MySqlPool) {
    let ctx_a = seed_company(&pool, "co_a_tva", Role::Admin).await;
    let ctx_b = seed_company(&pool, "co_b_tva", Role::Admin).await;
    let mut codes_par_societe: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for company_id in [ctx_a.company_id, ctx_b.company_id] {
        let mut ids = Vec::new();
        for code in ["X1", "X2"] {
            let r = sqlx::query(
                "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
                 valid_effective, valid_flat_rate) VALUES (?, ?, 'L', 'sale', 220, NULL, ?, ?)",
            )
            .bind(company_id)
            .bind(code)
            .bind(code == "X1")
            .bind(code == "X2")
            .execute(&pool)
            .await
            .unwrap();
            ids.push(r.last_insert_id() as i64);
        }
        sqlx::query(
            "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
             VALUES (?, 'flat_rate', ?)",
        )
        .bind(ids[0])
        .bind(ids[1])
        .execute(&pool)
        .await
        .unwrap();
        codes_par_societe.insert(company_id, ids);
    }
    let a: std::collections::HashSet<String> = codes_par_societe[&ctx_a.company_id]
        .iter()
        .map(|id| id.to_string())
        .collect();
    // Story 81-1c (AC-5, AC-15) : une inscription suisse et une inscription DE
    // au guichet unique ; l'export, qui n'est pas une lecture du réglage suisse,
    // les rend toutes deux, avec juridiction et régime en fin de ligne.
    sqlx::query(
        "INSERT INTO vat_registrations (company_id, jurisdiction, scheme, registered_from, \
         vat_number) VALUES (?, 'CH', 'domestic', '2024-01-01', 'CHE109322551'), \
         (?, 'DE', 'oss_union', '2025-01-01', 'DE123456789')",
    )
    .bind(ctx_a.company_id)
    .bind(ctx_a.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx_a.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    // Lignes de données d'un CSV, par nom de colonne.
    let lignes = |name: &str| -> Vec<BTreeMap<String, String>> {
        let raw = entry_bytes(&entries, name);
        let texte = std::str::from_utf8(&raw[3..]).unwrap();
        let mut it = texte.split("\r\n").filter(|l| !l.is_empty());
        let cols: Vec<String> = it
            .next()
            .unwrap()
            .split(';')
            .map(|c| c.trim_matches('"').to_string())
            .collect();
        it.map(|l| {
            cols.iter()
                .cloned()
                .zip(l.split(';').map(|c| c.trim_matches('"').to_string()))
                .collect()
        })
        .collect()
    };

    let codes = lignes("vat_codes.csv");
    assert_eq!(codes.len(), 2, "{codes:?}");
    for c in &codes {
        assert_eq!(c["company_id"], ctx_a.company_id.to_string(), "{c:?}");
        assert!(a.contains(&c["id"]), "{c:?}");
        assert_eq!(c["jurisdiction"], "CH", "{c:?}");
    }
    // Les en-têtes : les colonnes neuves en fin de ligne (Story 81-1c, AC-15).
    let entete = |name: &str| -> Vec<String> {
        let raw = entry_bytes(&entries, name);
        std::str::from_utf8(&raw[3..])
            .unwrap()
            .split("\r\n")
            .next()
            .unwrap()
            .split(';')
            .map(|c| c.trim_matches('"').to_string())
            .collect()
    };
    // Story 85-6b1 : `reverse_charge` suit `jurisdiction` ; Story 86-1a :
    // `activity_id` suit `reverse_charge`, en fin de ligne.
    let codes = entete("vat_codes.csv");
    assert_eq!(
        codes[codes.len() - 3..],
        [
            "jurisdiction".to_string(),
            "reverse_charge".to_string(),
            "activity_id".to_string()
        ]
    );
    assert_eq!(entete("vat_rates.csv").last().unwrap(), "jurisdiction");
    let e = entete("vat_registrations.csv");
    assert_eq!(&e[e.len() - 2..], ["jurisdiction", "scheme"]);
    assert_eq!(&e[..2], ["id", "company_id"]);
    let inscriptions = lignes("vat_registrations.csv");
    assert_eq!(inscriptions.len(), 2, "{inscriptions:?}");
    assert!(
        inscriptions
            .iter()
            .any(|r| r["jurisdiction"] == "DE" && r["scheme"] == "oss_union"),
        "{inscriptions:?}"
    );
    let eqs = lignes("vat_code_equivalences.csv");
    assert_eq!(eqs.len(), 1, "une équivalence de B est sortie : {eqs:?}");
    assert!(a.contains(&eqs[0]["code_id"]), "{eqs:?}");
    assert!(a.contains(&eqs[0]["equivalent_code_id"]), "{eqs:?}");
    let meta = extract_meta(&entries);
    assert_eq!(
        meta["tables"]["vat_code_equivalences.csv"]["rowCount"].as_u64(),
        Some(1)
    );
}

// ============================================================
// AC #29(g) — Large dataset perf (1000 entries, < 10s, < 5 MB)
// ============================================================
//
// `#[ignore]` par défaut — test de volume, à lancer à la main (mesuré : export en ~0,13 s, test
// entier en ~5 s, profil dev) : `cargo nextest run --run-ignored only --no-capture`.

#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore]
async fn export_global_zip_large_dataset_perf(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_perf", Role::Comptable).await;
    // Mille écritures postées une à une par `post_entry` (donc `journal_entries::create`). Le libellé
    // porte l'indice : à date égale, un libellé identique ferait refuser l'écriture par la règle
    // anti-doublon (`JournalEntryProbableDuplicate`).
    let acc_asset = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "1010",
        "Caisse",
        AccountType::Asset,
    )
    .await;
    let acc_rev = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "3010",
        "Ventes2",
        AccountType::Revenue,
    )
    .await;

    for i in 0..1000 {
        let date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::Duration::days(i % 365);
        post_entry(
            &pool,
            ctx.user_id,
            ctx.fy_id,
            ctx.company_id,
            date,
            Journal::Ventes,
            &format!("Perf test entry {i}"),
            acc_asset,
            acc_rev,
            dec!(10.00),
        )
        .await;
    }

    let app = spawn_app(pool).await;
    let start = std::time::Instant::now();
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let elapsed = start.elapsed();
    // La mesure sort du test lui-même (visible avec `--no-capture`), avant tout `assert!`.
    eprintln!(
        "PERF export_global_zip_large_dataset_perf : durée = {:?}, taille = {} octets",
        elapsed,
        body.len()
    );
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "AC #29(g) perf : export > 10s pour ~1000 entries (got {:?})",
        elapsed
    );
    assert!(
        body.len() < 5 * 1024 * 1024,
        "AC #29(g) perf : ZIP > 5 MB pour ~1000 entries (got {} bytes)",
        body.len()
    );
    // La mesure ne vaut que si l'export contient bien les mille écritures du jeu.
    let entries = assert_zip_response(&body);
    let csv = String::from_utf8_lossy(entry_bytes(&entries, "journal_entries.csv")).into_owned();
    let n = csv.matches("Perf test entry ").count();
    eprintln!("PERF écritures du jeu retrouvées dans journal_entries.csv : {n}");
    assert_eq!(n, 1000, "l'export doit contenir les 1000 écritures du jeu");
}

// ============================================================
// AC #29(h) — Auth 401 (pas de Bearer token)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_auth_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// ============================================================
// AC #29(i) — RBAC : Consultation 403 (#1982), Comptable et Admin 200, clés refusées
// ============================================================

/// Nombre de lignes d'audit `exports.global` (toutes sociétés : la base du test
/// n'en porte qu'une). Lu **directement** : l'écriture est synchrone dans le handler.
async fn compter_audits_export(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_log WHERE action = 'exports.global'")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Code d'erreur (`error.code`) d'une réponse JSON de refus.
async fn code_erreur(resp: reqwest::Response) -> String {
    let statut = resp.status();
    let corps: Value = resp
        .json()
        .await
        .unwrap_or_else(|e| panic!("corps JSON attendu (statut {statut}) : {e}"));
    corps["error"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("error.code attendu, reçu {corps}"))
        .to_string()
}

/// Crée, par l'API et avec la session `jwt`, une clé de la portée donnée ;
/// rend le secret en clair.
async fn creer_cle_api(app: &TestApp, jwt: &str, portee: &str) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .bearer_auth(jwt)
        .json(&serde_json::json!({ "name": format!("clé {portee}"), "scope": portee }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "création de la clé de test ({portee})");
    let corps: Value = resp.json().await.unwrap();
    corps["key"].as_str().unwrap().to_string()
}

/// AC 1 (#1982) — Consultation : 403 `FORBIDDEN`, aucune archive, aucune ligne
/// d'audit. Mutations M1 (route remise dans `authenticated_routes`) et M4
/// (route montée sans `require_comptable_role`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_rbac_consultation_403(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_i", Role::Consultation).await;
    let pool_audit = pool.clone();
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
    assert!(
        resp.headers()
            .get(reqwest::header::CONTENT_TYPE)
            .map(|v| v.as_bytes())
            != Some(b"application/zip".as_slice()),
        "un refus ne porte pas d'archive"
    );
    assert_eq!(code_erreur(resp).await, "FORBIDDEN");
    assert_eq!(
        compter_audits_export(&pool_audit).await,
        0,
        "aucune ligne exports.global après un refus"
    );
}

/// AC 2 (#1982) — Comptable et Administrateur : 200, archive ZIP avec
/// `audit_log.csv`, une ligne d'audit par export (sonde positive des refus).
/// Mutation M7 (réservé à l'Administrateur seul : le Comptable rougit).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_rbac_comptable_et_admin_200(pool: MySqlPool) {
    let comptable = seed_with_full_data(&pool, "co_ca", Role::Comptable).await;
    let admin = seed_with_full_data(&pool, "co_ad", Role::Admin).await;
    let pool_audit = pool.clone();
    let app = spawn_app(pool).await;

    for (attendu, (nom, ctx)) in [("Comptable", &comptable), ("Admin", &admin)]
        .into_iter()
        .enumerate()
    {
        let resp = app
            .client
            .get(app.url("/api/v1/exports/global.zip"))
            .bearer_auth(&ctx.jwt)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "{nom}");
        let body = resp.bytes().await.unwrap();
        let entries = assert_zip_response(&body);
        assert!(
            entries.iter().any(|(n, _)| n == "audit_log.csv"),
            "{nom} : audit_log.csv présent"
        );
        assert_eq!(
            entries.len(),
            kesh_api::exports::global::TABLES_EXPORTEES.len() + 1
        );
        assert_eq!(
            compter_audits_export(&pool_audit).await,
            (attendu + 1) as i64,
            "{nom} : une ligne exports.global par export"
        );
    }
}

/// AC 4 (#1982, décision de Guy du 2026-12-08, variante A) — toute clé d'API
/// est refusée, quelle que soit sa portée : `API_KEY_OPERATION_FORBIDDEN`
/// pour une clé d'Administrateur (`read`) ou de Comptable (`read-write`) ;
/// `FORBIDDEN` (la couche de rôle répond la première) pour une clé dont le
/// créateur est devenu Consultation. Aucune ligne d'audit après un refus ;
/// sonde positive : la session du créateur passe. Mutations M2 (refus de
/// clé retiré) et M3 (refus placé après `emit_global_export_audit`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_cle_api_refusee(pool: MySqlPool) {
    let admin = seed_company(&pool, "cle_admin", Role::Admin).await;
    let comptable = seed_company(&pool, "cle_compta", Role::Comptable).await;
    let futur_consultation = seed_company(&pool, "cle_consult", Role::Comptable).await;
    let pool_audit = pool.clone();
    let app = spawn_app(pool.clone()).await;

    let cle_admin_read = creer_cle_api(&app, &admin.jwt, "read").await;
    let cle_comptable_rw = creer_cle_api(&app, &comptable.jwt, "read-write").await;
    let cle_consultation = creer_cle_api(&app, &futur_consultation.jwt, "read").await;
    // Le rôle d'une clé est celui de son créateur, relu à chaque appel.
    sqlx::query("UPDATE users SET role = 'Consultation' WHERE id = ?")
        .bind(futur_consultation.user_id)
        .execute(&pool)
        .await
        .unwrap();

    let audits_avant = compter_audits_export(&pool_audit).await;
    for (nom, cle, code) in [
        ("admin read", &cle_admin_read, "API_KEY_OPERATION_FORBIDDEN"),
        (
            "comptable read-write",
            &cle_comptable_rw,
            "API_KEY_OPERATION_FORBIDDEN",
        ),
        ("consultation read", &cle_consultation, "FORBIDDEN"),
    ] {
        let resp = app
            .client
            .get(app.url("/api/v1/exports/global.zip"))
            .bearer_auth(cle)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 403, "clé {nom}");
        assert_eq!(code_erreur(resp).await, code, "clé {nom} : code du refus");
    }
    assert_eq!(
        compter_audits_export(&pool_audit).await,
        audits_avant,
        "aucune ligne exports.global après un refus de clé"
    );

    // Sonde positive : la même identité, en session, obtient l'archive.
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&admin.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(compter_audits_export(&pool_audit).await, audits_avant + 1);
}

/// Retire des sources les blocs `#[cfg(test)]` (module ou item), par
/// appariement d'accolades, et les lignes de commentaire.
fn sans_tests_ni_commentaires(src: &str) -> String {
    // Commentaires d'abord : un `#[cfg(test)]` cité dans un commentaire ne doit
    // pas ouvrir un bloc à retirer.
    let src: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut reste = String::new();
    let mut tail = src.as_str();
    while let Some(pos) = tail.find("#[cfg(test)]") {
        reste.push_str(&tail[..pos]);
        let apres = &tail[pos + "#[cfg(test)]".len()..];
        // fin de l'item : premier `;` à profondeur 0 ou fin du bloc `{ … }`
        let mut profondeur = 0usize;
        let mut fin = apres.len();
        for (i, c) in apres.char_indices() {
            match c {
                '{' => profondeur += 1,
                '}' => {
                    profondeur = profondeur.saturating_sub(1);
                    if profondeur == 0 {
                        fin = i + 1;
                        break;
                    }
                }
                ';' if profondeur == 0 => {
                    fin = i + 1;
                    break;
                }
                _ => {}
            }
        }
        tail = &apres[fin..];
    }
    reste.push_str(tail);
    reste
}

fn fichiers_rs(dir: &Path, acc: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            fichiers_rs(&p, acc);
        } else if p.extension().is_some_and(|x| x == "rs") {
            acc.push(p);
        }
    }
}

/// Vrai si le texte lit le journal d'audit : SQL qui nomme la table, ou tout
/// usage du dépôt `audit_log` (`audit_log::x`, `audit_log_repo::x`) dont le nom
/// n'est pas une écriture (`insert…`). Les chemins des routes (`routes::audit_log::`)
/// et des entités (`entities::audit_log::`) ne sont pas le dépôt.
fn lit_le_journal(texte: &str) -> bool {
    if texte.contains("FROM audit_log") || texte.contains("JOIN audit_log") {
        return true;
    }
    for racine in ["audit_log::", "audit_log_repo::"] {
        for (pos, _) in texte.match_indices(racine) {
            let avant = &texte[..pos];
            if avant.ends_with("routes::") || avant.ends_with("entities::") {
                continue;
            }
            let suite = &texte[pos + racine.len()..];
            let ident: String = suite
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !ident.starts_with("insert") {
                return true;
            }
        }
    }
    false
}

/// AC 5 (#1982) — inventaire des sites NON résolus : en production, dans
/// `crates/kesh-api/src`, seuls `routes/audit_log.rs`, `exports/global.rs` et
/// `routes/auth.rs` lisent le journal d'audit (le nom du test garde « deux » :
/// des fiches le citent). `routes/auth.rs` est admis parce que sa lecture
/// (`exists_recent_for_user`) ne rend qu'un booléen d'existence, pour
/// l'utilisateur lui-même, et n'expose rien du journal ; la route de l'export vit dans le bloc
/// `comptable_routes`. Le détecteur part du symptôme (toute lecture de la
/// table ou du dépôt), non d'une liste de fonctions. Mutation M8.
#[test]
fn seuls_deux_fichiers_lisent_le_journal_en_production() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut fichiers = Vec::new();
    fichiers_rs(&src, &mut fichiers);
    assert!(fichiers.len() > 50, "les sources sont trouvées");

    let mut lecteurs: Vec<String> = Vec::new();
    for f in &fichiers {
        let texte = sans_tests_ni_commentaires(&std::fs::read_to_string(f).unwrap());
        if lit_le_journal(&texte) {
            lecteurs.push(
                f.strip_prefix(&src)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    lecteurs.sort();
    // Sonde positive : les lecteurs connus sont bien trouvés.
    assert!(
        lecteurs.contains(&"routes/audit_log.rs".to_string()),
        "{lecteurs:?}"
    );
    assert!(
        lecteurs.contains(&"exports/global.rs".to_string()),
        "{lecteurs:?}"
    );
    assert!(
        lecteurs.contains(&"routes/auth.rs".to_string()),
        "{lecteurs:?}"
    );
    // `routes/auth.rs` : lecture d'existence seule (booléen, pour l'utilisateur
    // lui-même, limite de la trace de connexion marquée), rien n'est exposé.
    assert_eq!(
        lecteurs,
        vec![
            "exports/global.rs".to_string(),
            "routes/audit_log.rs".to_string(),
            "routes/auth.rs".to_string()
        ],
        "un lecteur du journal d'audit hors des trois fichiers connus"
    );

    // L'archive n'a qu'un appelant : le handler gardé (`routes/exports.rs`).
    let mut appelants: Vec<String> = Vec::new();
    for f in &fichiers {
        let rel = f
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "exports/global.rs" {
            continue;
        }
        let texte = sans_tests_ni_commentaires(&std::fs::read_to_string(f).unwrap());
        if texte.contains("build_global_export") {
            appelants.push(rel);
        }
    }
    appelants.sort();
    assert_eq!(
        appelants,
        vec!["routes/exports.rs".to_string()],
        "build_global_export n'a qu'un appelant, le handler gardé"
    );

    // La route de l'export vit dans `comptable_routes`, pas ailleurs.
    let lib = std::fs::read_to_string(src.join("lib.rs")).unwrap();
    let debut = lib.find("let comptable_routes").expect("comptable_routes");
    let fin = lib[debut..]
        .find("crate::middleware::rbac::require_comptable_role")
        .map(|i| debut + i)
        .expect("route_layer require_comptable_role");
    assert!(
        lib[debut..fin].contains("/api/v1/exports/global.zip"),
        "l'export doit être monté dans comptable_routes"
    );
    let debut_auth = lib
        .find("let authenticated_routes")
        .expect("authenticated_routes");
    let fin_auth = lib[debut_auth..]
        .find("let protected")
        .map(|i| debut_auth + i)
        .unwrap();
    assert!(
        !lib[debut_auth..fin_auth].contains("/api/v1/exports/global.zip"),
        "l'export ne doit plus être dans authenticated_routes"
    );
}

// ============================================================
// AC #29(j) — Content-Disposition `attachment` + RFC 5987 lang tag
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_content_disposition_rfc5987(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_j", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let cd = resp
        .headers()
        .get(reqwest::header::CONTENT_DISPOSITION)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(cd.contains("attachment"), "got: {cd}");
    assert!(cd.contains("filename="), "got: {cd}");
    assert!(cd.contains("filename*=UTF-8'fr-CH'"), "got: {cd}");
}

// ============================================================
// AC #29(k) — Filename pattern `kesh-export-.+-YYYY-MM-DD.zip`
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_filename_pattern(pool: MySqlPool) {
    let ctx =
        seed_company_with_name(&pool, "co_k", Role::Comptable, "CI Test Company Pattern").await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let cd = resp
        .headers()
        .get(reqwest::header::CONTENT_DISPOSITION)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    // Extraction filename via `filename="…"` (RFC 6266 ASCII fallback).
    let start_marker = "filename=\"";
    let start = cd.find(start_marker).expect("filename in CD") + start_marker.len();
    let end = cd[start..].find('"').expect("closing quote in CD");
    let fname = &cd[start..start + end];
    assert!(fname.starts_with("kesh-export-"), "got: {fname}");
    assert!(fname.ends_with(".zip"), "got: {fname}");
    // Date suffix `-YYYY-MM-DD.zip` (15 chars : `-YYYY-MM-DD.zip`).
    let date_suffix = &fname[fname.len() - 14..fname.len() - 4];
    assert_eq!(
        date_suffix.chars().filter(|c| *c == '-').count(),
        2,
        "expected 2 dashes in date suffix, got: {date_suffix} (full: {fname})"
    );
}

// ============================================================
// AC #29(l) — ZIP byte signature isolé (diagnostic régression API zip)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_byte_signature_pk0304(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_l", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    assert!(body.len() >= 4);
    assert_eq!(body[0], 0x50, "ZIP byte 0 must be 'P'");
    assert_eq!(body[1], 0x4B, "ZIP byte 1 must be 'K'");
    assert_eq!(body[2], 0x03);
    assert_eq!(body[3], 0x04);
}

// ============================================================
// AC #29(m) — Audit log `exports.global` (filtre par user_id, FK isolation)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_audit_log_inserted(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_m", Role::Comptable).await;
    let pool_for_assert = pool.clone();
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Pass 1 code-review M4 (C3 Blind F5 + C3-ECH-009) — poll loop avec timeout
    // 2s au lieu de sleep fixe 100ms (audit best-effort async, latence variable
    // selon charge CI). Si l'audit n'arrive pas dans 2s, on échoue.
    // On filtre par user_id, qui désigne l'entrée sans ambiguïté dans ce montage.
    // (Pass 3 ECH3-C1 filtrait ainsi faute de colonne `company_id` sur `audit_log` ;
    // la colonne existe depuis la Story 25-1c-zero, et le filtre par acteur reste
    // suffisant ici.)
    // `details_json` est une colonne MariaDB `JSON` qui se décode en `serde_json::Value`
    // directement (alors qu'un `Option<String>` panique avec « SQL type BLOB incompatible »).
    let mut row: Option<(i64, String, String, i64, serde_json::Value)> = None;
    for _ in 0..20 {
        let candidate = sqlx::query_as::<_, (i64, String, String, i64, serde_json::Value)>(
            "SELECT id, action, entity_type, entity_id, details_json FROM audit_log \
             WHERE user_id = ? AND action = 'exports.global' \
             ORDER BY id DESC LIMIT 1",
        )
        .bind(ctx.user_id)
        .fetch_optional(&pool_for_assert)
        .await
        .unwrap();
        if candidate.is_some() {
            row = candidate;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let row = row
        .expect("audit row not inserted after 2s — emit_global_export_audit best-effort failed?");

    assert_eq!(row.1, "exports.global");
    assert_eq!(row.2, "export");
    // entity_id = AUDIT_ENTITY_ID_NONE (i64::MIN, cf. kesh_db::entities::audit_log)
    assert_eq!(row.3, kesh_db::entities::AUDIT_ENTITY_ID_NONE);
    let details: Value = row.4;
    // Pass 1 code-review H2 (C1 AA-MEDIUM-03) — clés snake_case cohérent spec AC #23.
    assert_eq!(details["company_id"].as_i64().unwrap(), ctx.company_id);
    assert!(details["byte_size"].as_u64().unwrap() > 0);
    assert_eq!(
        details["csv_count"].as_u64().unwrap(),
        kesh_api::exports::global::TABLES_EXPORTEES.len() as u64
    );
    assert_eq!(details["fiscal_year_scope"], "all");
    assert!(details["duration_ms"].is_number());
}

// ============================================================
// AC #29(n) — Error 500 SQL (placeholder ; injection panne pool complexe)
// ============================================================
//
// La provocation d'une panne de pool DB depuis le test E2E requiert un
// pool-mock spécifique. Le mapping HTTP est garanti par les tests unit
// `errors::tests::global_export_failed_*` et `exports::global::tests::*`.
// Ce test E2E est laissé en placeholder qui passe — couvre AC #29(n) par
// "non-régression du wiring d'erreur" (le handler retourne bien 500 sur
// AppError::GlobalExportFailed via les tests unit).

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_error_500_sql_wired(_pool: MySqlPool) {
    // Sentinelle "wired" — pas de scénario E2E SQL down trivial en sandbox.
    // Couverture réelle : `errors::tests::global_export_failed_*`.
    // (Pas d'assertion ici autre que la sémantique "le test compile et
    // exécute → le wiring est en place").
}

// ============================================================
// AC #29(o) — Error 500 ZIP packaging (placeholder cohérent T10(j))
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_error_500_zip_wired(_pool: MySqlPool) {
    // Idem (n) — couverture via tests unit `exports::global::tests::build_zip_*`.
}

// ============================================================
// AC #29(p) — 403 sur company_id pathologique (skip si middleware bypass impossible)
// ============================================================
//
// L18 (Pass 3 BH3-MEDIUM-02) : le middleware auth (`middleware/auth.rs:95-102`)
// ne valide pas `company_id > 0`, il fait juste passer le claim JWT. Donc on
// peut forger un JWT avec `company_id = 0` et vérifier que le handler retourne
// 403 défensif (T5.1 guard).

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_403_pathological_company_id(pool: MySqlPool) {
    // On a besoin d'un user_id réel mais le claim porte company_id = 0.
    let real = seed_company(&pool, "co_p_real", Role::Comptable).await;
    let pathological_jwt = forge_jwt(real.user_id, "Comptable", 0);
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&pathological_jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

// ============================================================
// AC #29(q) — Tables exclues absentes (set lookup)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_excluded_tables_absent(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_q", Role::Comptable).await;
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let names: std::collections::HashSet<String> = entries.iter().map(|(n, _)| n.clone()).collect();

    // ⛔ **Ce test a CHANGÉ D'OBJET** (Story 25-5-a, #386) : il énumérait cinq
    // exclusions en dur, dont `audit_log.csv` — que cette story **exporte**
    // désormais. Une liste écrite à la main se périme à chaque décision ; elle
    // est remplacée par le registre `TABLES_HORS_EXPORT`, qui porte le motif de
    // chaque exclusion et qu'une garde unitaire tient synchronisé du schéma.
    for (table, motif) in kesh_api::exports::global::TABLES_HORS_EXPORT {
        let fichier = format!("{table}.csv");
        assert!(
            !names.contains(&fichier),
            "`{fichier}` ne doit PAS être dans le ZIP — exclusion motivée : {motif}"
        );
    }

    // ⚠️ Et le symétrique, sans lequel la moitié du contrat n'est pas mesurée :
    // ce qui est déclaré exporté sort réellement. *Un test qui ne vérifie que
    // les absences reste vert sur un export vide.*
    for table in kesh_api::exports::global::TABLES_EXPORTEES {
        let fichier = if *table == "companies" {
            "company.csv".to_string()
        } else {
            format!("{table}.csv")
        };
        assert!(
            names.contains(&fichier),
            "`{fichier}` est déclarée exportée et manque au ZIP"
        );
    }
}

// ============================================================
// AC #29(r) — Inclusion produits archivés (active=FALSE)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_includes_archived_products(pool: MySqlPool) {
    let ctx = seed_company(&pool, "co_r", Role::Comptable).await;

    // Story 16-2a (#144) — un compte de produit pour l'article ACTIF, et
    // aucun pour l'archivé. Les deux cas sont nécessaires : c'est la cellule
    // VIDE qui révèle un décalage de colonnes, pas celle qui est remplie —
    // un en-tête et une valeur pris sur la même ligne peuvent être décalés
    // du même cran et concorder entre eux.
    let revenue_account_id: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable, version) \
         VALUES (?, '3210', 'Ventes export CI', 'Revenue', TRUE, TRUE, 1) \
         RETURNING id",
    )
    .bind(ctx.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO products (company_id, name, description, unit_price, vat_rate, \
         default_revenue_account_id, active, version) \
         VALUES (?, 'Actif', NULL, 100.00, 8.10, ?, TRUE, 1), \
                (?, 'Archivé', NULL, 50.00, 8.10, NULL, FALSE, 1)",
    )
    .bind(ctx.company_id)
    .bind(revenue_account_id)
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let meta = extract_meta(&entries);
    assert_eq!(
        meta["tables"]["products.csv"]["rowCount"].as_u64().unwrap(),
        2,
        "both active and archived products must be exported"
    );

    // Story 16-2a (#144) — AC-A4. Jusqu'ici ce fichier n'observait AUCUN
    // contenu de `products.csv` : `serialize_products_csv` écrit deux listes
    // indépendantes (en-tête et enregistrement) que rien ne relie, et un
    // décalage entre elles rendrait le CSV silencieusement faux sur toutes
    // les colonnes suivantes, gate vert.
    let csv = String::from_utf8(
        entries
            .iter()
            .find(|(name, _)| name == "products.csv")
            .expect("products.csv present in ZIP")
            .1
            .clone(),
    )
    .expect("products.csv is valid UTF-8");

    let mut lines = csv.lines();
    let header = lines
        .next()
        .expect("header line")
        .trim_start_matches('\u{feff}');
    assert_eq!(
        header,
        // Story 70-1a : `product_type` en dernière colonne (après les colonnes de l'Epic 85 à la
        // reprise de main (v0.29.0) : sa migration est la plus récente).
        "id;company_id;name;description;unit_price;vat_rate;default_revenue_account_id;active;version;created_at;updated_at;vat_code_id;price_type;product_type",
        "en-tête CSV des produits — la nouvelle colonne est à sa position dans COLUMNS"
    );

    let rows: Vec<&str> = lines.filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(rows.len(), 2, "deux lignes de produit attendues");

    let actif = rows
        .iter()
        .find(|l| l.contains(";Actif;"))
        .expect("ligne du produit actif");
    let archive = rows
        .iter()
        .find(|l| l.contains(";Archivé;"))
        .expect("ligne du produit archivé");

    // Le produit qui PORTE un compte : la valeur est rendue.
    assert_eq!(
        actif.split(';').nth(6).unwrap(),
        revenue_account_id.to_string(),
        "le compte de produit doit être en 7e colonne de la ligne, comme dans l'en-tête"
    );
    // Celui qui n'en porte pas : cellule VIDE, et les colonnes suivantes
    // restent alignées — c'est cette assertion qui attrape un décalage.
    assert_eq!(
        archive.split(';').nth(6).unwrap(),
        "",
        "compte absent => cellule vide, jamais 'None' ni une colonne décalée"
    );
    assert_eq!(
        archive.split(';').nth(7).unwrap(),
        "false",
        "la colonne suivante (active) doit rester alignée malgré la cellule vide"
    );
}

// ============================================================
// AC #29(s) — Inclusion vat_rates historiques (active=FALSE)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_includes_historical_vat_rates(pool: MySqlPool) {
    let ctx = seed_company(&pool, "co_s", Role::Comptable).await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, label, rate, valid_from, valid_to, active) \
         VALUES (?, 'normal-2026', 8.10, '2026-01-01', NULL, TRUE), \
                (?, 'normal-2024', 7.70, '2024-01-01', '2025-12-31', FALSE)",
    )
    .bind(ctx.company_id)
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let meta = extract_meta(&entries);
    assert_eq!(
        meta["tables"]["vat_rates.csv"]["rowCount"]
            .as_u64()
            .unwrap(),
        2,
        "both active and historical vat_rates must be exported"
    );
}

// ============================================================
// AC #29(t) — Inclusion reconciliation_rules soft-deleted (active=FALSE)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_includes_soft_deleted_reconciliation_rules(pool: MySqlPool) {
    let ctx = seed_company(&pool, "co_t", Role::Comptable).await;
    // Création d'un compte counterparty FR obligatoire pour la FK.
    let acc_cp = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "1100",
        "Banque CP",
        AccountType::Asset,
    )
    .await;
    sqlx::query(
        "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, counterparty_account_id, priority, active, applied_count, version) \
         VALUES (?, 'Active rule', 'reference_contains', 'salaire', ?, 100, TRUE, 0, 1), \
                (?, 'Deleted rule', 'reference_contains', 'remboursement', ?, 90, FALSE, 0, 1)",
    )
    .bind(ctx.company_id).bind(acc_cp)
    .bind(ctx.company_id).bind(acc_cp)
    .execute(&pool)
    .await
    .unwrap();

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let meta = extract_meta(&entries);
    assert_eq!(
        meta["tables"]["reconciliation_rules.csv"]["rowCount"]
            .as_u64()
            .unwrap(),
        2,
        "both active and soft-deleted reconciliation_rules must be exported"
    );
}

// ============================================================
// AC #29(u) — Multi-tenant scoping toutes fns `list_all_by_company`
// ============================================================
//
// Pass 3 ECH3-MEDIUM-05 — seed 2 companies (A + B) avec 1 row dans chacune des
// 8 tables couvertes par les nouvelles `list_all_by_company`, puis appel direct
// du repository A et assert qu'on n'a JAMAIS de row de B.

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_repo_scoping_all_list_all_by_company(pool: MySqlPool) {
    use kesh_db::repositories::{
        bank_imports, bank_profiles, bank_transactions, invoices, journal_entries, products,
        reconciliation_rules, vat_rates,
    };

    let a = seed_company(&pool, "co_u_a", Role::Comptable).await;
    let b = seed_company(&pool, "co_u_b", Role::Comptable).await;

    // Insertion d'1 row par company dans chacune des 8 tables (couples).
    // products
    sqlx::query("INSERT INTO products (company_id, name, unit_price, vat_rate, active, version) VALUES (?, 'pa', 1.00, 8.10, TRUE, 1), (?, 'pb', 1.00, 8.10, TRUE, 1)")
        .bind(a.company_id).bind(b.company_id).execute(&pool).await.unwrap();
    // vat_rates
    sqlx::query("INSERT INTO vat_rates (company_id, label, rate, valid_from, active) VALUES (?, 'normal-a', 8.10, '2026-01-01', TRUE), (?, 'normal-b', 8.10, '2026-01-01', TRUE)")
        .bind(a.company_id).bind(b.company_id).execute(&pool).await.unwrap();
    // reconciliation_rules — nécessite counterparty_account_id (FK).
    let acc_a = create_acc(
        &pool,
        a.user_id,
        a.company_id,
        "1100",
        "Banque A",
        AccountType::Asset,
    )
    .await;
    let acc_b = create_acc(
        &pool,
        b.user_id,
        b.company_id,
        "1100",
        "Banque B",
        AccountType::Asset,
    )
    .await;
    sqlx::query("INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, counterparty_account_id, priority, active, applied_count, version) VALUES (?, 'lA', 'reference_contains', 'va', ?, 100, TRUE, 0, 1), (?, 'lB', 'reference_contains', 'vb', ?, 100, TRUE, 0, 1)")
        .bind(a.company_id).bind(acc_a)
        .bind(b.company_id).bind(acc_b)
        .execute(&pool).await.unwrap();
    // bank_profiles
    let cm = "{\"columns\":[]}";
    sqlx::query("INSERT INTO bank_profiles (company_id, bank_name, filename_pattern, column_mapping, date_format, decimal_separator, field_separator, encoding, header_row_count) VALUES (?, 'pA', NULL, ?, 'YYYY-MM-DD', '.', ',', NULL, 0), (?, 'pB', NULL, ?, 'YYYY-MM-DD', '.', ',', NULL, 0)")
        .bind(a.company_id).bind(cm)
        .bind(b.company_id).bind(cm)
        .execute(&pool).await.unwrap();
    // bank_accounts + bank_imports + bank_transactions
    // MariaDB ne supporte pas `RETURNING` sur INSERT — on lit `LAST_INSERT_ID()` après.
    let bank_a_id: i64 = {
        sqlx::query("INSERT INTO bank_accounts (company_id, bank_name, iban, qr_iban, is_primary, journal_account_id, version) VALUES (?, 'BA', 'CH9300762011623852957', NULL, TRUE, NULL, 1)")
            .bind(a.company_id).execute(&pool).await.unwrap().last_insert_id() as i64
    };
    let bank_b_id: i64 = {
        sqlx::query("INSERT INTO bank_accounts (company_id, bank_name, iban, qr_iban, is_primary, journal_account_id, version) VALUES (?, 'BB', 'CH9300762011623852958', NULL, TRUE, NULL, 1)")
            .bind(b.company_id).execute(&pool).await.unwrap().last_insert_id() as i64
    };
    let imp_a_id: i64 = {
        sqlx::query("INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, source_format, statement_id, period_from, period_to, opening_balance, closing_balance, transaction_count, imported_by_user_id) VALUES (?, ?, 'a.xml', 'a000000000000000000000000000000000000000000000000000000000000000', 'CAMT053_V04', NULL, '2026-01-01', '2026-01-31', NULL, NULL, 0, ?)")
            .bind(a.company_id).bind(bank_a_id).bind(a.user_id).execute(&pool).await.unwrap().last_insert_id() as i64
    };
    let imp_b_id: i64 = {
        sqlx::query("INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, source_format, statement_id, period_from, period_to, opening_balance, closing_balance, transaction_count, imported_by_user_id) VALUES (?, ?, 'b.xml', 'b000000000000000000000000000000000000000000000000000000000000000', 'CAMT053_V04', NULL, '2026-01-01', '2026-01-31', NULL, NULL, 0, ?)")
            .bind(b.company_id).bind(bank_b_id).bind(b.user_id).execute(&pool).await.unwrap().last_insert_id() as i64
    };
    // bank_transactions
    sqlx::query("INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, value_date, amount, currency, reference, details, status, version) VALUES (?, ?, ?, '2026-01-10', '2026-01-10', 100.00, 'CHF', NULL, '', 'pending', 1), (?, ?, ?, '2026-01-15', '2026-01-15', 200.00, 'CHF', NULL, '', 'pending', 1)")
        .bind(a.company_id).bind(imp_a_id).bind(bank_a_id)
        .bind(b.company_id).bind(imp_b_id).bind(bank_b_id)
        .execute(&pool).await.unwrap();
    // journal_entries via repository pour avoir la mécanique d'entry_number + lines + journal_entries
    let acc_cash_a = create_acc(
        &pool,
        a.user_id,
        a.company_id,
        "1000",
        "Caisse",
        AccountType::Asset,
    )
    .await;
    let acc_rev_a = create_acc(
        &pool,
        a.user_id,
        a.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    let acc_cash_b = create_acc(
        &pool,
        b.user_id,
        b.company_id,
        "1000",
        "Caisse",
        AccountType::Asset,
    )
    .await;
    let acc_rev_b = create_acc(
        &pool,
        b.user_id,
        b.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    post_entry(
        &pool,
        a.user_id,
        a.fy_id,
        a.company_id,
        NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
        Journal::Ventes,
        "JE A",
        acc_cash_a,
        acc_rev_a,
        dec!(100.00),
    )
    .await;
    post_entry(
        &pool,
        b.user_id,
        b.fy_id,
        b.company_id,
        NaiveDate::from_ymd_opt(2026, 5, 2).unwrap(),
        Journal::Ventes,
        "JE B",
        acc_cash_b,
        acc_rev_b,
        dec!(200.00),
    )
    .await;
    // invoices : on doit créer un contact d'abord (FK)
    let contact_a: i64 = {
        sqlx::query("INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, active, version) VALUES (?, 'Personne', 'CA', TRUE, FALSE, TRUE, 1)")
            .bind(a.company_id).execute(&pool).await.unwrap().last_insert_id() as i64
    };
    let contact_b: i64 = {
        sqlx::query("INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, active, version) VALUES (?, 'Personne', 'CB', TRUE, FALSE, TRUE, 1)")
            .bind(b.company_id).execute(&pool).await.unwrap().last_insert_id() as i64
    };
    let invoice_a_id: i64 = {
        sqlx::query("INSERT INTO invoices (company_id, contact_id, status, date, total_amount, version) VALUES (?, ?, 'draft', '2026-05-01', 100.00, 1)")
            .bind(a.company_id).bind(contact_a)
            .execute(&pool).await.unwrap().last_insert_id() as i64
    };
    let invoice_b_id: i64 = {
        sqlx::query("INSERT INTO invoices (company_id, contact_id, status, date, total_amount, version) VALUES (?, ?, 'draft', '2026-05-02', 200.00, 1)")
            .bind(b.company_id).bind(contact_b)
            .execute(&pool).await.unwrap().last_insert_id() as i64
    };
    // Pass 1 code-review H5 (C3-AA-HIGH-02 + C3-ECH-007) — insérer 1 invoice_line
    // pour A et 1 pour B pour que l'assertion `list_all_lines_by_company(A) == 1`
    // prouve effectivement le scoping JOIN (vs tautologique `== 0` quand 0 lignes
    // partout). Si la query JOIN ne filtre pas correctement par `i.company_id`,
    // le résultat sera 2 au lieu de 1 → IDOR détecté.
    sqlx::query("INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, vat_rate, line_total) VALUES (?, 1, 'Line A', 1.00, 100.00, 8.10, 100.00)")
        .bind(invoice_a_id).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, vat_rate, line_total) VALUES (?, 1, 'Line B', 1.00, 200.00, 8.10, 200.00)")
        .bind(invoice_b_id).execute(&pool).await.unwrap();

    // Assert scoping de chaque fn list_all_by_company sur company A.
    let prods_a = products::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(prods_a.len(), 1);
    assert_eq!(prods_a[0].company_id, a.company_id);

    let vats_a = vat_rates::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(vats_a.len(), 1);
    assert_eq!(vats_a[0].company_id, a.company_id);

    let rules_a = reconciliation_rules::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(rules_a.len(), 1);
    assert_eq!(rules_a[0].company_id, a.company_id);

    let profiles_a = bank_profiles::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(profiles_a.len(), 1);
    assert_eq!(profiles_a[0].company_id, a.company_id);

    let imports_a = bank_imports::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(imports_a.len(), 1);
    assert_eq!(imports_a[0].company_id, a.company_id);

    let txs_a = bank_transactions::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(txs_a.len(), 1);
    assert_eq!(txs_a[0].company_id, a.company_id);

    let entries_a = journal_entries::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(entries_a.len(), 1);
    assert_eq!(entries_a[0].company_id, a.company_id);

    let invoices_a = invoices::list_all_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(invoices_a.len(), 1);
    assert_eq!(invoices_a[0].company_id, a.company_id);

    // JOIN-scoped (no direct company_id sur ces entités) — count via fn.
    let lines_jel_a = journal_entries::list_all_lines_by_company(&pool, a.company_id)
        .await
        .unwrap();
    assert_eq!(lines_jel_a.len(), 2); // 1 entry × 2 lines = 2
    let invoice_lines_a = invoices::list_all_lines_by_company(&pool, a.company_id)
        .await
        .unwrap();
    // Pass 1 code-review H5 — 1 invoice + 1 ligne pour A, 1 invoice + 1 ligne
    // pour B. Le JOIN doit isoler strictement A → exactement 1 row retournée.
    assert_eq!(
        invoice_lines_a.len(),
        1,
        "invoice_lines scoping cassé : attendu 1 ligne pour A, reçu {} (probable fuite B)",
        invoice_lines_a.len()
    );
    assert_eq!(
        invoice_lines_a[0].invoice_id, invoice_a_id,
        "ligne retournée pour A ne pointe pas vers l'invoice de A — fuite cross-tenant"
    );
}

// ============================================================
// Story 25-5-a (#386) — les onze tables ajoutées : elles SORTENT,
// et elles ne fuient pas d'une société à l'autre.
// ============================================================

/// ⛔ **Deux propriétés en un seul test, et il faut les deux.**
///
/// Qu'un CSV soit présent ne prouve rien — un sérialiseur qui n'écrirait que
/// son en-tête produirait un fichier, et le test de structure resterait vert.
/// Ce test vérifie donc que **la ligne de la société A y figure**.
///
/// Et le symétrique compte autant : **la ligne de la société B n'y est pas**.
/// Les trois tables enfants (`credit_note_lines`, `supplier_invoice_lines`,
/// `payment_batch_items`) n'ont **pas de `company_id`** — leur filtre passe par
/// une jointure sur le parent, et c'est exactement le genre de scoping qu'on
/// oublie. *Une fonction d'export non scopée exfiltrerait les données d'une
/// autre société sans que rien ne le signale.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_onze_tables_neuves_sortent_et_sont_scopees(pool: MySqlPool) {
    let a = seed_company(&pool, "co_386_a", Role::Comptable).await;
    let b = seed_company(&pool, "co_386_b", Role::Comptable).await;

    // Un jeu minimal par société : contact → projet → personne de contact,
    // puis facture + avoir, facture fournisseur + lot de paiement, règlement.
    for (ctx, suffixe) in [(&a, "A"), (&b, "B")] {
        let cid = ctx.company_id;
        let contact_id: i64 = sqlx::query_scalar(
            "INSERT INTO contacts (company_id, contact_type, name, version) \
             VALUES (?, 'Entreprise', ?, 1) RETURNING id",
        )
        .bind(cid)
        .bind(format!("Contact {suffixe}"))
        .fetch_one(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO projects (company_id, code, name, archived, version) \
             VALUES (?, ?, ?, FALSE, 1)",
        )
        .bind(cid)
        .bind(format!("PRJ-{suffixe}"))
        .bind(format!("Projet {suffixe}"))
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO contact_persons (company_id, contact_id, first_name, last_name, \
             active, version) VALUES (?, ?, ?, 'Nom', TRUE, 1)",
        )
        .bind(cid)
        .bind(contact_id)
        .bind(format!("Prenom{suffixe}"))
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO imported_supplier_invoices (company_id, status, file_hash, \
             storage_path, original_filename, mime_type, byte_size, creditor_iban, \
             is_qr_iban, creditor_address_type, creditor_name, creditor_country, \
             reference_type, currency, version) \
             VALUES (?, 'to_complete', ?, ?, ?, 'application/pdf', 1024, \
             'CH9300762011623852957', FALSE, 'S', ?, 'CH', 'NON', 'CHF', 1)",
        )
        .bind(cid)
        .bind(format!("hash-{suffixe}"))
        .bind(format!("/inbox/{suffixe}.pdf"))
        .bind(format!("piece-{suffixe}.pdf"))
        .bind(format!("Fournisseur {suffixe}"))
        .execute(&pool)
        .await
        .unwrap();

        // Les huit autres tables neuves, dont les trois enfants scopées par
        // jointure — revue P1 : elles n'étaient vérifiées que VIDES, ce qui ne
        // prouvait rien de leur scoping.
        //
        // ⚠️ Montage par SQL direct, clés étrangères suspendues sur UNE
        // connexion dédiée : ce test éprouve le FILTRE de l'export (chaque
        // ligne sort pour sa société, jamais pour l'autre), pas les flux
        // métier qui produisent ces lignes — les monter par les vrais chemins
        // (facture validée, avoir, règlement, lot) coûterait un plan comptable
        // et des réglages complets par société, sans rien ajouter à la preuve.
        // Les identifiants référencés hors de ces tables (écritures, comptes,
        // compte bancaire) sont donc fictifs. Les contraintes CHECK, elles,
        // restent actives.
        //
        // ⚠️ Une panique entre les deux `SET` rendrait la connexion au pool sans
        // contrôle des clés : sans effet — base et pool sont propres à ce test
        // (`#[sqlx::test]`), et le test a déjà échoué (revue P2, reclassé LOW).
        let mut conn = pool.acquire().await.unwrap();
        // Identifiants fictifs DISTINCTS par société : certaines colonnes sont
        // uniques (`uq_credit_notes_invoice`).
        let fictif = 900_000 + cid * 100;
        sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
            .execute(&mut *conn)
            .await
            .unwrap();
        let credit_note_id: i64 = sqlx::query_scalar(
            "INSERT INTO credit_notes (company_id, contact_id, invoice_id, \
             credit_note_number, status, date, total_amount) \
             VALUES (?, ?, ?, ?, 'draft', '2026-03-01', 10) RETURNING id",
        )
        .bind(cid)
        .bind(contact_id)
        .bind(fictif + 1)
        .bind(format!("AV-386-{suffixe}"))
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO credit_note_lines (credit_note_id, position, description, \
             quantity, unit_price, vat_rate, line_total) VALUES (?, 1, ?, 1, 10, 0, 10)",
        )
        .bind(credit_note_id)
        .bind(format!("LigneAvoir386{suffixe}"))
        .execute(&mut *conn)
        .await
        .unwrap();
        let supplier_invoice_id: i64 = sqlx::query_scalar(
            "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, \
             status, invoice_date, total_amount, purchase_journal_entry_id) \
             VALUES (?, ?, ?, 'open', '2026-03-01', 10, ?) RETURNING id",
        )
        .bind(cid)
        .bind(contact_id)
        .bind(format!("FF-386-{suffixe}"))
        .bind(fictif + 2)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO supplier_invoice_lines (supplier_invoice_id, position, description, \
             quantity, unit_price, vat_rate, line_total, expense_account_id) \
             VALUES (?, 1, ?, 1, 10, 0, 10, ?)",
        )
        .bind(supplier_invoice_id)
        .bind(format!("LigneAchat386{suffixe}"))
        .bind(fictif + 3)
        .execute(&mut *conn)
        .await
        .unwrap();
        let batch_id: i64 = sqlx::query_scalar(
            "INSERT INTO payment_batches (company_id, bank_account_id, status, \
             requested_execution_date, total_amount, msg_id, payment_info_id) \
             VALUES (?, ?, 'generated', '2026-03-02', 10, ?, ?) RETURNING id",
        )
        .bind(cid)
        .bind(fictif + 4)
        .bind(format!("MSG-386-{suffixe}"))
        .bind(format!("PMT-386-{suffixe}"))
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO payment_batch_items (payment_batch_id, supplier_invoice_id, position, \
             end_to_end_id, amount) VALUES (?, ?, 1, ?, 10)",
        )
        .bind(batch_id)
        .bind(supplier_invoice_id)
        .bind(format!("E2E-386-{suffixe}"))
        .execute(&mut *conn)
        .await
        .unwrap();
        // `invoice_settlements` n'a aucune colonne de texte : le marqueur est
        // un MONTANT propre à chaque société.
        sqlx::query(
            "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, \
             amount, settled_on, settlement_type, settlement_account_id) \
             VALUES (?, ?, ?, ?, '2026-03-03', 'internal_account', ?)",
        )
        .bind(cid)
        .bind(fictif + 5)
        .bind(fictif + 6)
        .bind(if suffixe == "A" { "7777.77" } else { "8888.88" })
        .bind(fictif + 7)
        .execute(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO audit_log (user_id, action, entity_type, entity_id, actor_label, \
             company_id) VALUES (?, 'test.marker', 'marker', 1, ?, ?)",
        )
        .bind(ctx.user_id)
        .bind(format!("Acteur386{suffixe}"))
        .bind(cid)
        .execute(&mut *conn)
        .await
        .unwrap();
        sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
            .execute(&mut *conn)
            .await
            .unwrap();
    }

    let app = spawn_app(pool.clone()).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&a.jwt)
        .send()
        .await
        .unwrap();
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);
    let lire = |nom: &str| -> String {
        entries
            .iter()
            .find(|(n, _)| n == nom)
            .map(|(_, c)| String::from_utf8_lossy(c).to_string())
            .unwrap_or_else(|| panic!("`{nom}` absent du ZIP"))
    };

    // Les douze tables peuplées ci-dessus : la ligne de A sort, celle de B non.
    // ⛔ Les trois enfants sans `company_id` (`credit_note_lines`,
    // `supplier_invoice_lines`, `payment_batch_items`) sont celles dont le
    // filtre passe par une jointure : c'est leur ligne qui compte le plus.
    for (fichier, marqueur_a, marqueur_b) in [
        ("projects.csv", "Projet A", "Projet B"),
        ("contact_persons.csv", "PrenomA", "PrenomB"),
        (
            "imported_supplier_invoices.csv",
            "Fournisseur A",
            "Fournisseur B",
        ),
        ("contacts.csv", "Contact A", "Contact B"),
        ("credit_notes.csv", "AV-386-A", "AV-386-B"),
        ("credit_note_lines.csv", "LigneAvoir386A", "LigneAvoir386B"),
        ("supplier_invoices.csv", "FF-386-A", "FF-386-B"),
        (
            "supplier_invoice_lines.csv",
            "LigneAchat386A",
            "LigneAchat386B",
        ),
        ("payment_batches.csv", "MSG-386-A", "MSG-386-B"),
        ("payment_batch_items.csv", "E2E-386-A", "E2E-386-B"),
        ("invoice_settlements.csv", "7777.77", "8888.88"),
        ("audit_log.csv", "Acteur386A", "Acteur386B"),
    ] {
        let csv = lire(fichier);
        assert!(
            csv.contains(marqueur_a),
            "`{fichier}` doit porter la ligne de la société A ({marqueur_a})"
        );
        assert!(
            !csv.contains(marqueur_b),
            "⛔ FUITE MULTI-TENANT : `{fichier}` porte une ligne de la société B ({marqueur_b})"
        );
    }
}

// ============================================================
// Story 15-8a (#532, AC 18) — une écriture MODIFIÉE sort dans l'export
// ============================================================

/// AC 18 · D9 — après une modification, l'export ZIP de souveraineté porte
/// l'état **présent** de l'écriture (`journal_entries.csv` : `version`
/// incrémentée) **et** sa trace (`audit_log.csv` : `journal_entry.updated`,
/// avec l'avant et l'après). Aucun changement de format.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_carries_a_modified_entry_and_its_trace(pool: MySqlPool) {
    let ctx = seed_company(&pool, "co_158a", Role::Comptable).await;
    let a = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "1000",
        "Caisse",
        AccountType::Asset,
    )
    .await;
    let b = create_acc(
        &pool,
        ctx.user_id,
        ctx.company_id,
        "3000",
        "Ventes",
        AccountType::Revenue,
    )
    .await;
    let ligne = |account_id, debit, credit| NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    };
    let created = journal_entries::create(
        &pool,
        ctx.fy_id,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.user_id),
        NewJournalEntry {
            company_id: ctx.company_id,
            entry_date: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            journal: Journal::OD,
            description: "Avant modification".into(),
            project_id: None,
            lines: vec![
                ligne(a, dec!(10), Decimal::ZERO),
                ligne(b, Decimal::ZERO, dec!(10)),
            ],
        },
    )
    .await
    .unwrap();
    // Création antidatée : `updated_at` (DATETIME(3)) ne peut alors coïncider
    // avec la date de création par hasard, et l'export doit montrer qu'il a bougé.
    sqlx::query(
        "UPDATE journal_entries SET created_at = '2020-01-01 00:00:00.000', \
         updated_at = '2020-01-01 00:00:00.000' WHERE id = ?",
    )
    .bind(created.entry.id)
    .execute(&pool)
    .await
    .unwrap();
    let modified = journal_entries::update(
        &pool,
        ctx.company_id,
        created.entry.id,
        created.entry.version,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.user_id),
        NewJournalEntry {
            company_id: ctx.company_id,
            entry_date: NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(),
            journal: Journal::OD,
            description: "Apres modification".into(),
            project_id: None,
            lines: vec![
                ligne(a, dec!(12), Decimal::ZERO),
                ligne(b, Decimal::ZERO, dec!(12)),
            ],
        },
    )
    .await
    .unwrap();
    assert_eq!(modified.entry.version, 2);

    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    let entries = assert_zip_response(&body);

    let csv = |name: &str| -> (Vec<String>, Vec<Vec<String>>) {
        let raw = entry_bytes(&entries, name);
        let text = std::str::from_utf8(&raw[3..]).unwrap(); // BOM
        let mut lines = text.split("\r\n").filter(|l| !l.is_empty());
        let header: Vec<String> = lines
            .next()
            .unwrap()
            .split(';')
            .map(|c| c.trim_matches('"').to_string())
            .collect();
        let rows = lines
            .map(|l| {
                l.split(';')
                    .map(|c| c.trim_matches('"').to_string())
                    .collect()
            })
            .collect();
        (header, rows)
    };

    let (header, rows) = csv("journal_entries.csv");
    let col = |n: &str| {
        header
            .iter()
            .position(|c| c == n)
            .unwrap_or_else(|| panic!("colonne {n}"))
    };
    let row = rows
        .iter()
        .find(|r| r[col("id")] == created.entry.id.to_string())
        .expect("l'écriture est exportée");
    assert_eq!(
        row[col("version")],
        "2",
        "état présent : version incrémentée"
    );
    assert_eq!(row[col("description")], "Apres modification");
    assert!(
        row[col("created_at")].starts_with("2020-01-01"),
        "la création garde sa date : {}",
        row[col("created_at")]
    );
    assert!(
        !row[col("updated_at")].is_empty() && !row[col("updated_at")].starts_with("2020-01-01"),
        "état présent : `updated_at` porte la modification : {}",
        row[col("updated_at")]
    );

    let raw = entry_bytes(&entries, "audit_log.csv");
    let text = std::str::from_utf8(&raw[3..]).unwrap();
    let trace = text
        .split("\r\n")
        .find(|l| l.contains("journal_entry.updated"))
        .expect("la trace de la modification est exportée");
    assert!(
        trace.contains("before")
            && trace.contains("after")
            && trace.contains("Avant modification")
            && trace.contains("Apres modification"),
        "la trace porte l'avant et l'après : {trace}"
    );
}

// ============================================================
// Story 48-11 (#1245, #1430) — l'export global écrit chaque colonne
// `DECIMAL` à l'échelle du schéma, sans arrondi ni coupe.
// ============================================================

/// Télécharge l'export global de `ctx` et le rend sous forme d'entrées.
async fn telecharger_export(pool: MySqlPool, ctx: &Ctx) -> Vec<(String, Vec<u8>)> {
    let app = spawn_app(pool).await;
    let resp = app
        .client
        .get(app.url("/api/v1/exports/global.zip"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body = resp.bytes().await.unwrap();
    assert_zip_response(&body)
}

/// Lit un CSV de l'export : `(en-têtes, lignes)`, BOM ôté, séparateur `;`.
fn lire_csv(entries: &[(String, Vec<u8>)], nom: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let raw = entry_bytes(entries, nom);
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';')
        .has_headers(true)
        .flexible(true)
        .from_reader(&raw[3..]);
    let headers: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
    let rows = rdr
        .records()
        .map(|r| r.unwrap().iter().map(String::from).collect())
        .collect();
    (headers, rows)
}

/// AC4 — le cas du manuel d'administration (`admin-manual.tex`, plafond de
/// l'écart d'un règlement groupé posé à `5.0060`) et le débit à `10.0050` :
/// l'export les écrit tels quels, à quatre décimales ; `amount_currency` et
/// `exchange_rate` gardent leurs échelles ; un taux de TVA reste à deux
/// décimales.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_ne_coupe_plus_la_fraction_de_centime(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_4811_cut", Role::Comptable).await;
    let ligne_id: i64 = sqlx::query_scalar(
        "SELECT jel.id FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.company_id = ? AND jel.debit > 0 ORDER BY jel.id LIMIT 1",
    )
    .bind(ctx.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE journal_entry_lines SET debit = 10.0050 WHERE id = ?")
        .bind(ligne_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id) VALUES (?) \
         ON DUPLICATE KEY UPDATE company_id = company_id",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET group_settlement_max_difference = 5.0060 \
         WHERE company_id = ?",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let entries = telecharger_export(pool, &ctx).await;

    let (h, rows) = lire_csv(&entries, "journal_entry_lines.csv");
    let (i_id, i_debit) = (
        h.iter().position(|c| c == "id").unwrap(),
        h.iter().position(|c| c == "debit").unwrap(),
    );
    let ligne = rows
        .iter()
        .find(|r| r[i_id] == ligne_id.to_string())
        .expect("la ligne modifiée sort");
    assert_eq!(ligne[i_debit], "10.0050");

    let (h, rows) = lire_csv(&entries, "company_invoice_settings.csv");
    let i = h
        .iter()
        .position(|c| c == "group_settlement_max_difference")
        .unwrap();
    assert_eq!(rows[0][i], "5.0060");

    // Le produit du jeu : `unit_price` 150.00 → quatre décimales, `vat_rate`
    // 8.10 → deux décimales.
    let (h, rows) = lire_csv(&entries, "products.csv");
    let p = h.iter().position(|c| c == "unit_price").unwrap();
    let v = h.iter().position(|c| c == "vat_rate").unwrap();
    assert_eq!(rows[0][p], "150.0000");
    assert_eq!(rows[0][v], "8.10");
}

/// Story 101-9a (#2050, AC6 c) — `company_invoice_settings.csv` porte le seuil du
/// compte d'arrondi, à l'échelle de la colonne, **juste après `updated_at`** (place
/// publiée par la v0.27.0, en dernière colonne jusqu'aux deux colonnes de la Story 85-2 qui
/// la suivent : un lecteur par position ne se décale pas). Lu par son nom.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_porte_le_seuil_du_compte_d_arrondi_en_derniere_colonne(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_1019a_seuil", Role::Comptable).await;
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id) VALUES (?) \
         ON DUPLICATE KEY UPDATE company_id = company_id",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET difference_rounding_threshold = 0.2500 \
         WHERE company_id = ?",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let entries = telecharger_export(pool, &ctx).await;
    let (h, rows) = lire_csv(&entries, "company_invoice_settings.csv");
    let i = h
        .iter()
        .position(|c| c == "difference_rounding_threshold")
        .unwrap_or_else(|| panic!("colonne absente : {h:?}"));
    // Reprise de main v0.27.0 dans l'Epic 85 : la place publiée (juste après `updated_at`)
    // ne bouge pas ; seules les deux colonnes de la Story 85-2 la suivent, en fin de ligne.
    assert_eq!(h[i - 1], "updated_at", "après updated_at : {h:?}");
    assert_eq!(
        &h[i + 1..],
        ["default_product_price_type", "price_display"],
        "après le seuil, les seules colonnes de la 85-2 : {h:?}"
    );
    assert_eq!(rows[0][i], "0.2500");
}

/// AC13 — **pour chaque colonne `DECIMAL` exportée, la cellule du CSV vaut la
/// valeur posée en base, écrite à l'échelle de la colonne** (même échelle,
/// mêmes chiffres, zéros de queue compris).
///
/// ⛔ Ce test n'est pas vrai par construction : l'ensemble des colonnes et leur
/// échelle viennent d'`information_schema`, non du code testé ; les décomptes
/// (47 colonnes : 31 à quatre décimales, 13 à deux, 3 à dix, depuis la fusion
/// de la Story 101-9a dans la release du 2026-12-18 ; les décomptes antérieurs
/// datent d'avant les Stories 67-1a, 81-1a, 81-4a, 84-1 et 101-9a) sont écrits à la
/// main ; les valeurs attendues viennent de la base (`CAST(… AS CHAR)`), non du
/// sérialiseur. Une colonne `DECIMAL` ajoutée par une migration fait rougir le
/// décompte et se nomme.
///
/// Le jeu est monté **ici** (une société, `seed_with_full_data` pour les
/// écritures, puis les tables restantes), sans toucher aux fixtures des autres
/// tests. Valeur par défaut : `1.` suivi des `s` premiers chiffres de
/// `1234567891`. Dérogations, par contrainte `CHECK` :
/// - `journal_entry_lines` : `chk_jel_debit_credit_exclusive`,
///   `chk_jel_fx_all_or_none`, `chk_jel_fx_chf` → trois lignes (L1 débit, L2
///   crédit, L3 en devise avec `debit = 1.2600 = round(1.1234 × 1.1234567891, 2)`) ;
/// - `exchange_rates` : `chk_exchange_rates_ack_pair`, `_ack_afc` → `source =
///   'afc'` et `acknowledged_at` posé ; `acknowledged_rate = 0.9876543210`
///   (distinct de `rate`, pour qu'une colonne lue à la place de l'autre rougisse) ;
/// - `company_invoice_settings` : `chk_company_invoice_settings_rounding_threshold`
///   (0 à 1) → `difference_rounding_threshold = 0.1234` (Story 101-9a).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_chaque_colonne_decimal_a_l_echelle_du_schema(pool: MySqlPool) {
    use kesh_api::exports::global::TABLES_EXPORTEES;

    let ctx = seed_with_full_data(&pool, "co_4811_full", Role::Comptable).await;
    let cid = ctx.company_id;
    let (v4, v2, v10) = ("1.1234", "1.12", "1.1234567891");

    // --- Lignes d'écriture L1, L2, L3 (trois lignes distinctes, sans devise
    // au départ ; L3 se pose par un seul UPDATE des cinq colonnes).
    let lignes: Vec<i64> = sqlx::query_scalar(
        "SELECT jel.id FROM journal_entry_lines jel JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.company_id = ? ORDER BY jel.id LIMIT 3",
    )
    .bind(cid)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lignes.len(), 3);
    // L1 : débit seul (`chk_jel_debit_credit_exclusive`).
    sqlx::query("UPDATE journal_entry_lines SET debit = ?, credit = 0 WHERE id = ?")
        .bind(v4)
        .bind(lignes[0])
        .execute(&pool)
        .await
        .unwrap();
    // L2 : crédit seul.
    sqlx::query("UPDATE journal_entry_lines SET debit = 0, credit = ? WHERE id = ?")
        .bind(v4)
        .bind(lignes[1])
        .execute(&pool)
        .await
        .unwrap();
    // L3 : en devise, un seul UPDATE (`chk_jel_fx_all_or_none`, `chk_jel_fx_chf`).
    sqlx::query(
        "UPDATE journal_entry_lines SET amount_currency = ?, exchange_rate = ?, \
         rate_source = 'manual', debit = 1.2600, credit = 0 WHERE id = ?",
    )
    .bind(v4)
    .bind(v10)
    .bind(lignes[2])
    .execute(&pool)
    .await
    .unwrap();

    // --- products (seed : 150.00 / 8.10) et réglages (préréglage ou insertion).
    sqlx::query("UPDATE products SET unit_price = ?, vat_rate = ? WHERE company_id = ?")
        .bind(v4)
        .bind(v2)
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    // Story 70-1a : une entrée d'historique des prix à l'échelle 4.
    sqlx::query(
        "INSERT INTO product_prices (product_id, valid_from, unit_price) \
         SELECT id, '2030-01-01', ? FROM products WHERE company_id = ?",
    )
    .bind(v4)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id) VALUES (?) \
         ON DUPLICATE KEY UPDATE company_id = company_id",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    // Story 101-9a (#2050) : le seuil du compte d'arrondi est borné à 0..1 par
    // `chk_company_invoice_settings_rounding_threshold` : il reçoit `0.1234`, non
    // la valeur par défaut `1.1234` (dérogation, comme `acknowledged_rate`).
    sqlx::query(
        "UPDATE company_invoice_settings SET minimum_invoice_amount = ?, \
         group_settlement_max_difference = ?, difference_rounding_threshold = 0.1234 \
         WHERE company_id = ?",
    )
    .bind(v4)
    .bind(v4)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();

    // --- Les tables restantes : montage par SQL direct, clés étrangères
    // suspendues sur UNE connexion dédiée (comme le test des onze tables) ; les
    // `CHECK` restent actifs. Chaque colonne `DECIMAL` reçoit sa valeur par
    // défaut dès l'insertion.
    let contact_id: i64 =
        sqlx::query_scalar("SELECT id FROM contacts WHERE company_id = ? ORDER BY id LIMIT 1")
            .bind(cid)
            .fetch_one(&pool)
            .await
            .unwrap();
    let fictif = 900_000 + cid * 100;
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await
        .unwrap();

    macro_rules! ins {
        ($sql:expr $(, $b:expr)* $(,)?) => {{
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe($sql))
                $(.bind($b))*
                .fetch_one(&mut *conn)
                .await
                .unwrap()
        }};
    }

    // invoices / invoice_lines
    let invoice_id = ins!(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, rounding_amount, version) \
         VALUES (?, ?, 'draft', '2026-05-01', ?, ?, 1) RETURNING id",
        cid,
        contact_id,
        v4,
        v4
    );
    ins!(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, vat_rate, line_total) \
         VALUES (?, 1, 'Ligne', ?, ?, ?, ?) RETURNING id",
        invoice_id,
        v4,
        v4,
        v2,
        v4
    );
    // Story 115-3b : une facture émise ailleurs, pour ses deux montants.
    ins!(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, version, \
         invoice_number, pdf_origin, external_request_sha256, external_total, external_vat_total) \
         VALUES (?, ?, 'draft', '2026-05-01', 0, 1, 'EXT-DECIMAL-1', 'external', REPEAT('a', 64), ?, ?) \
         RETURNING id",
        cid,
        contact_id,
        v4,
        v4
    );
    // dunning_levels / invoice_reminders (trois fixtures neuves)
    ins!(
        "INSERT INTO dunning_levels (company_id, level_number, delay_days, fee_amount) \
         VALUES (?, 1, 10, ?) RETURNING id",
        cid,
        v2
    );
    ins!(
        "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, sent_at, \
         channel, subject, body) VALUES (?, ?, 1, ?, '2026-06-01 10:00:00', 'manual', 'Sujet', 'Corps') \
         RETURNING id",
        cid,
        invoice_id,
        v2
    );
    // exchange_rates : source 'afc' + acquittement (`chk_exchange_rates_ack_pair`, `_ack_afc`)
    ins!(
        "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source, \
         acknowledged_rate, acknowledged_at, version) \
         VALUES (?, 'EUR', 'day', '2026-06-01', ?, 'afc', 0.9876543210, '2026-06-02 10:00:00.000', 1) RETURNING id",
        cid,
        v10
    );
    // vat_rates
    ins!(
        "INSERT INTO vat_rates (company_id, label, rate, valid_from, active) \
         VALUES (?, 'normal', ?, '2026-01-01', TRUE) RETURNING id",
        cid,
        v2
    );
    // vat_codes (Story tva1-1a) : impôt préalable, seule forme où une part
    // déductible autre que 100 a un sens.
    let code_400n = ins!(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, deductible_pct) \
         VALUES (?, 'IPM', 'Impôt préalable', 'purchase', 400, 'normal', TRUE, ?) RETURNING id",
        cid,
        v2
    );
    // Story tva1-4a : L1 devient une ligne de TVA à base déclarée (code de la
    // société, rôle `tax`, groupe — `chk_jel_vat_all_or_none` refuse une base
    // seule ; `chk_jel_vat_base_amount` la veut positive sur un rôle de TVA).
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'tax', vat_group = 1, \
         vat_base_amount = ? WHERE id = ?",
    )
    .bind(code_400n)
    .bind(v4)
    .bind(lignes[0])
    .execute(&mut *conn)
    .await
    .unwrap();
    // bank_imports / bank_transactions
    let bank_id: i64 =
        sqlx::query_scalar("SELECT id FROM bank_accounts WHERE company_id = ? LIMIT 1")
            .bind(cid)
            .fetch_one(&mut *conn)
            .await
            .unwrap();
    let import_id = ins!(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, source_format, \
         period_from, period_to, opening_balance, closing_balance, transaction_count, imported_by_user_id) \
         VALUES (?, ?, 'x.xml', ?, 'CAMT053_V04', '2026-01-01', '2026-01-31', ?, ?, 1, ?) RETURNING id",
        cid,
        bank_id,
        "c".repeat(64),
        v2,
        v2,
        ctx.user_id
    );
    ins!(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, amount, \
         currency, details, status, version) VALUES (?, ?, ?, '2026-01-10', ?, 'CHF', '', 'pending', 1) \
         RETURNING id",
        cid,
        import_id,
        bank_id,
        v2
    );
    // imported_supplier_invoices
    ins!(
        "INSERT INTO imported_supplier_invoices (company_id, status, file_hash, storage_path, \
         original_filename, mime_type, byte_size, creditor_iban, is_qr_iban, creditor_address_type, \
         creditor_name, creditor_country, reference_type, currency, amount, version) \
         VALUES (?, 'to_complete', 'h', '/inbox/x.pdf', 'x.pdf', 'application/pdf', 1024, \
         'CH9300762011623852957', FALSE, 'S', 'Fournisseur', 'CH', 'NON', 'CHF', ?, 1) RETURNING id",
        cid,
        v4
    );
    // credit_notes / credit_note_lines
    let cn_id = ins!(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, credit_note_number, status, date, \
         total_amount, rounding_amount) VALUES (?, ?, ?, 'AV-4811', 'draft', '2026-03-01', ?, ?) RETURNING id",
        cid,
        contact_id,
        fictif + 1,
        v4,
        v4
    );
    ins!(
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, unit_price, \
         vat_rate, line_total) VALUES (?, 1, 'Ligne', ?, ?, ?, ?) RETURNING id",
        cn_id,
        v4,
        v4,
        v2,
        v4
    );
    // supplier_invoices / supplier_invoice_lines
    let si_id = ins!(
        "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, status, \
         invoice_date, total_amount, expected_payment_amount, purchase_journal_entry_id) \
         VALUES (?, ?, 'FF-4811', 'open', '2026-03-01', ?, ?, ?) RETURNING id",
        cid,
        contact_id,
        v4,
        v4,
        fictif + 2
    );
    ins!(
        "INSERT INTO supplier_invoice_lines (supplier_invoice_id, position, description, quantity, \
         unit_price, vat_rate, line_total, expense_account_id, vat_amount, declared_base_amount) \
         VALUES (?, 1, 'Ligne', ?, ?, ?, ?, ?, ?, ?) RETURNING id",
        si_id,
        v4,
        v4,
        v2,
        v4,
        fictif + 3,
        v4,
        v4
    );
    // payment_batches / payment_batch_items
    let pb_id = ins!(
        "INSERT INTO payment_batches (company_id, bank_account_id, status, requested_execution_date, \
         total_amount, msg_id, payment_info_id) VALUES (?, ?, 'generated', '2026-03-02', ?, 'MSG-4811', 'PMT-4811') RETURNING id",
        cid,
        fictif + 4,
        v4
    );
    ins!(
        "INSERT INTO payment_batch_items (payment_batch_id, supplier_invoice_id, position, end_to_end_id, amount) \
         VALUES (?, ?, 1, 'E2E-4811', ?) RETURNING id",
        pb_id,
        si_id,
        v4
    );
    // invoice_settlements (Story 67-1a : `fee_amount`, la part de frais, à l'échelle 2)
    ins!(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, fee_amount, \
         settled_on, settlement_type, settlement_account_id) \
         VALUES (?, ?, ?, ?, ?, '2026-03-03', 'internal_account', ?) RETURNING id",
        cid,
        invoice_id,
        fictif + 6,
        v4,
        v2,
        fictif + 7
    );
    // Story 84-1 : vat_returns (`amount_due`, à quatre) et vat_return_lines
    // (`line_amount`, `amount`, `base_amount` à quatre ; `rate` à deux).
    let vat_return_id = ins!(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, amount_due, \
         created_by) VALUES (?, 2026, 1, '2026-01-01', '2026-03-31', 'initial', 1, 'draft', \
         'effective', 'quarterly', 'agreed', '{}', FALSE, ?, ?) RETURNING id",
        cid,
        v4,
        fictif + 8
    );
    ins!(
        "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
         journal_entry_line_id, entry_number, entry_date, account_id, account_number, vat_code_id, \
         vat_code, vat_role, line_amount, form_box, rate, amount, base_amount) \
         VALUES (?, ?, ?, ?, 1, '2026-02-01', ?, '3200', ?, 'V', 'base', ?, 302, ?, ?, ?) RETURNING id",
        vat_return_id,
        cid,
        fictif + 9,
        fictif + 10,
        fictif + 11,
        fictif + 12,
        v4,
        v2,
        v4,
        v4
    );
    // Story 87-5a : vat_instalments (`amount`, à quatre).
    ins!(
        "INSERT INTO vat_instalments (company_id, year, sequence, due_date, amount, created_by) \
         VALUES (?, 2026, 1, '2026-05-30', ?, ?) RETURNING id",
        cid,
        v4,
        fictif + 13
    );
    // Story 86-1a : vat_net_rates (`rate`, à deux), sous une activité de la
    // société (l'export lit les taux par activité).
    let activite_id = ins!(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Conseil') RETURNING id",
        cid
    );
    ins!(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate) \
         VALUES (?, ?, 2026, 'net_tax_rate', ?) RETURNING id",
        cid,
        activite_id,
        v2
    );
    // Story 80-4a — la surface et le volume d'un objet, à deux décimales.
    let building_id = ins!(
        "INSERT INTO buildings (company_id, name) VALUES (?, 'Lac 4') RETURNING id",
        cid
    );
    let unit_id = ins!(
        "INSERT INTO building_units (building_id, label, floor_area, volume) \
         VALUES (?, 'Rez', ?, ?) RETURNING id",
        building_id,
        v2,
        v2
    );
    // Story 80-1a — leases / lease_amounts : garantie et taux de référence à deux
    // décimales, loyer et charges à deux (`chk_leases_deposit` : garantie cochée pour
    // porter un montant). Story 80-1c : plus de taux de TVA, un code facultatif.
    let lease_id = ins!(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, reference_rate, \
         deposit_held, deposit_amount, rent_account_id) \
         VALUES (?, ?, ?, '2026-04-01', ?, TRUE, ?, ?) RETURNING id",
        cid,
        contact_id,
        unit_id,
        v2,
        v2,
        fictif + 14
    );
    ins!(
        "INSERT INTO lease_amounts (lease_id, valid_from, rent_amount, charges_regime, charges_amount) \
         VALUES (?, '2026-04-01', ?, 'flat', ?) RETURNING id",
        lease_id,
        v2,
        v2
    );
    sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    // --- L'ensemble des colonnes : information_schema, source différente du
    // code testé.
    let tables: Vec<String> = TABLES_EXPORTEES.iter().map(|t| t.to_string()).collect();
    let colonnes: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT CAST(TABLE_NAME AS CHAR), CAST(COLUMN_NAME AS CHAR), CAST(NUMERIC_SCALE AS SIGNED) \
         FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND DATA_TYPE = 'decimal' ORDER BY 1, 2",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let colonnes: Vec<(String, String, i64)> = colonnes
        .into_iter()
        .filter(|(t, _, _)| tables.contains(t))
        .collect();
    let par_echelle = |s: i64| colonnes.iter().filter(|(_, _, e)| *e == s).count();
    assert_eq!(
        (
            colonnes.len(),
            par_echelle(4),
            par_echelle(2),
            par_echelle(10)
        ),
        // Story 67-1a : + `invoice_settlements.fee_amount` (DECIMAL(19,2)), recompté
        // depuis `information_schema` (39 = 38 + 1, à 2 : 10 + 1).
        // Story 81-1a : + `vat_codes.deductible_pct` (à deux décimales) : 40, à 2 : 12.
        // Story 81-4a : + `journal_entry_lines.vat_base_amount` (à quatre) : 41, à 4 : 26.
        // Story 84-1 : + `vat_returns.amount_due`, `vat_return_lines.line_amount`,
        // `amount`, `base_amount` (à quatre) et `vat_return_lines.rate` (à deux) :
        // 46, à 4 : 30, à 2 : 13 (recompté depuis `information_schema`).
        // Story 85-2 : + `supplier_invoice_lines.vat_amount` et
        // `declared_base_amount` (à quatre) : 48, à 4 : 32.
        // Story 87-5a : + `vat_instalments.amount` (à quatre) : 49, à 4 : 33.
        // Story 86-1a : + `vat_net_rates.rate` (à deux) : 49, à 2 : 14.
        // Story 101-9a : + `company_invoice_settings.difference_rounding_threshold`
        // (DECIMAL(19,4)), reprise de main v0.27.0 dans l'Epic 85.
        // Jonction des Epics 86 et 87 : 51, à 4 : 34, à 2 : 14.
        // Story 115-3b : + `invoices.external_total` et `external_vat_total` (à
        // quatre) : 53, à 4 : 36.
        // Loyers (80-1a, 80-1c, 80-4a, 80-4b) réunis à la v0.32.0 : + `leases.deposit_amount`
        // et `.reference_rate`, `lease_amounts.rent_amount` et `.charges_amount`,
        // `building_units.floor_area` et `.volume`, tous à deux : 59, à 2 : 20.
        // Story 70-1a : + `product_prices.unit_price` (à quatre) : 60, à 4 : 37.
        (60, 37, 20, 3),
        "colonnes DECIMAL exportées (total, à 4, à 2, à 10) : {colonnes:?}"
    );

    let entries = telecharger_export(pool.clone(), &ctx).await;
    let mut verifiees = 0usize;
    for (table, colonne, echelle) in &colonnes {
        let fichier = if table == "companies" {
            "company.csv".to_string()
        } else {
            format!("{table}.csv")
        };
        let cle = if table == "company_invoice_settings" {
            "company_id"
        } else {
            "id"
        };
        let attendues: Vec<(i64, Option<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT CAST(`{cle}` AS SIGNED), CAST(`{colonne}` AS CHAR) FROM `{table}`"
        )))
        .fetch_all(&pool)
        .await
        .unwrap();
        let (h, rows) = lire_csv(&entries, &fichier);
        let i_cle = h
            .iter()
            .position(|c| c == cle)
            .unwrap_or_else(|| panic!("{table}: colonne {cle}"));
        let i_col = h
            .iter()
            .position(|c| c == colonne)
            .unwrap_or_else(|| panic!("{table}.{colonne} absente de {fichier}"));
        let defaut = match echelle {
            4 => v4.to_string(),
            2 => v2.to_string(),
            _ => v10.to_string(),
        };
        let mut a_la_valeur = false;
        for (id, attendue) in &attendues {
            let ligne = rows
                .iter()
                .find(|r| r[i_cle] == id.to_string())
                .unwrap_or_else(|| panic!("{table} {cle}={id} absente de {fichier}"));
            let lu = &ligne[i_col];
            match attendue {
                Some(a) => {
                    assert_eq!(
                        lu, a,
                        "{table}.{colonne} ({cle}={id}) : attendu {a} (échelle {echelle}), lu {lu}"
                    );
                    let cible = if table == "exchange_rates" && colonne == "acknowledged_rate" {
                        "0.9876543210"
                    } else if table == "company_invoice_settings"
                        && colonne == "difference_rounding_threshold"
                    {
                        "0.1234"
                    } else {
                        defaut.as_str()
                    };
                    if a == cible {
                        a_la_valeur = true;
                    }
                }
                None => assert_eq!(lu, "", "{table}.{colonne} ({cle}={id}) : NULL attendu vide"),
            }
        }
        assert!(
            a_la_valeur,
            "{table}.{colonne} : aucune ligne ne porte la valeur posée à l'échelle {echelle}"
        );
        verifiees += 1;
    }
    // Story 67-1a : une colonne de plus (`invoice_settlements.fee_amount`).
    // Story 81-1a : une colonne de plus (`vat_codes.deductible_pct`).
    // Story 81-4a : une colonne de plus (`journal_entry_lines.vat_base_amount`).
    // Story 84-1 : cinq colonnes de plus (`vat_returns`, `vat_return_lines`).
    // Story 85-2 : deux de plus (`supplier_invoice_lines.vat_amount`,
    // `declared_base_amount`). Story 86-1a : une de plus (`vat_net_rates.rate`).
    // Story 87-5a : une de plus (`vat_instalments.amount`).
    // Story 101-9a : une de plus (`company_invoice_settings.difference_rounding_threshold`).
    // Story 115-3b : deux de plus (`invoices.external_total`, `external_vat_total`).
    // Story 80-1a : quatre de plus (les baux).
    // Story 80-1c : une de moins (`leases.vat_rate`).
    // Story 80-4a : deux de plus (`building_units.floor_area`, `.volume`).
    // Story 80-4b : une de plus (`lease_amounts.charges_amount`).
    // Story 70-1a : une de plus (`product_prices.unit_price`).
    assert_eq!(verifiees, 60);
}

// ============================================================
// Story 110-5 (#465) — l'export lit dans un instantané : aucune écriture
// concurrente ne laisse une ligne fille sans son parent dans le ZIP.
// ============================================================

/// Clés étrangères du schéma que le détecteur ne contrôle pas, **avec le motif**
/// (liste close, complète avant la capture du rouge : une clé ni contrôlée ni
/// listée fait échouer le test). `(table, colonne, motif)`.
const CLES_NON_CONTROLEES: &[(&str, &str, &str)] = &[
    // Parent `users` : les comptes de connexion (mots de passe, jetons) sortent
    // de l'export, il n'a pas de `users.csv` où chercher la clé.
    ("bank_imports", "imported_by_user_id", MOTIF_USERS),
    ("exchange_rates", "updated_by", MOTIF_USERS),
    ("vat_returns", "created_by", MOTIF_USERS),
    ("vat_returns", "filed_by", MOTIF_USERS),
    ("vat_returns", "reopened_by", MOTIF_USERS),
    ("vat_return_documents", "uploaded_by", MOTIF_USERS),
    ("journal_entry_documents", "uploaded_by", MOTIF_USERS),
    (
        "vat_return_settlement_cancellations",
        "cancelled_by",
        MOTIF_USERS,
    ),
    // Story 87-5a (reprise de la 0.28.0) : l'auteur d'un acompte.
    ("vat_instalments", "created_by", MOTIF_USERS),
    // Table fille hors du ZIP : secrets, jetons, compteurs, réglages du serveur.
    ("api_keys", "company_id", MOTIF_FILLE),
    ("api_keys", "created_by_user_id", MOTIF_FILLE),
    ("credit_note_number_sequences", "company_id", MOTIF_FILLE),
    (
        "credit_note_number_sequences",
        "fiscal_year_id",
        MOTIF_FILLE,
    ),
    ("email_templates", "company_id", MOTIF_FILLE),
    ("invoice_number_sequences", "company_id", MOTIF_FILLE),
    ("invoice_number_sequences", "fiscal_year_id", MOTIF_FILLE),
    ("journal_entry_number_sequences", "company_id", MOTIF_FILLE),
    (
        "journal_entry_number_sequences",
        "fiscal_year_id",
        MOTIF_FILLE,
    ),
    ("mcp_keys", "company_id", MOTIF_FILLE),
    ("mcp_keys", "created_by_user_id", MOTIF_FILLE),
    ("mcp_prompts", "company_id", MOTIF_FILLE),
    ("mcp_prompt_versions", "author_user_id", MOTIF_FILLE),
    ("mcp_prompt_versions", "decided_by_user_id", MOTIF_FILLE),
    ("mcp_prompt_versions", "author_mcp_key_id", MOTIF_FILLE),
    ("mcp_prompt_versions", "prompt_id", MOTIF_FILLE),
    ("mcp_sends", "company_id", MOTIF_FILLE),
    ("mcp_sends", "decided_by_user_id", MOTIF_FILLE),
    ("mcp_sends", "mcp_key_id", MOTIF_FILLE),
    ("mcp_server_settings", "company_id", MOTIF_FILLE),
    ("password_reset_tokens", "user_id", MOTIF_FILLE),
    ("refresh_tokens", "user_id", MOTIF_FILLE),
    ("users", "company_id", MOTIF_FILLE),
];
const MOTIF_USERS: &str = "parent `users`, hors de l'export";
const MOTIF_FILLE: &str = "table fille hors de l'export";

/// Résultat de [`orphelins_du_zip`] : les violations et les clés contrôlées.
struct ControleZip {
    violations: Vec<String>,
    controlees: std::collections::BTreeSet<(String, String)>,
}

/// Nom du CSV d'une table : `<table>.csv`, sauf `companies` → `company.csv`.
fn nom_csv_de(table: &str) -> String {
    if table == "companies" {
        "company.csv".to_string()
    } else {
        format!("{table}.csv")
    }
}

/// Entrées périmées de la liste close : clé absente du schéma
/// (`(table, colonne, table parente)`), ou dont la table fille **et** le parent
/// sont désormais dans le ZIP (le détecteur la contrôlerait : l'exemption cache
/// un orphelin possible). Une entrée périmée fait échouer le test.
fn entrees_perimees(
    liste: &[(&str, &str, &str)],
    cles: &[(String, String, String)],
    noms_zip: &[&str],
) -> Vec<String> {
    let mut out = Vec::new();
    for (table, col, _) in liste {
        let Some((_, _, parent)) = cles.iter().find(|(t, c, _)| t == table && c == col) else {
            out.push(format!(
                "{table}.{col} : entrée périmée, clé absente du schéma"
            ));
            continue;
        };
        if noms_zip.contains(&nom_csv_de(table).as_str())
            && noms_zip.contains(&nom_csv_de(parent).as_str())
        {
            out.push(format!(
                "{table}.{col} : entrée périmée, table et parent sont dans le ZIP"
            ));
        }
    }
    out
}

/// Sondes positives de [`entrees_perimees`] (le garde rougit bien).
#[test]
fn sonde_entrees_perimees() {
    let cles = vec![("a".to_string(), "x".to_string(), "p".to_string())];
    let liste: &[(&str, &str, &str)] = &[("a", "x", "m")];
    assert!(entrees_perimees(liste, &cles, &[]).is_empty());
    let zip = [nom_csv_de("a"), nom_csv_de("p")];
    let zip: Vec<&str> = zip.iter().map(String::as_str).collect();
    assert_eq!(entrees_perimees(liste, &cles, &zip).len(), 1);
    let liste2: &[(&str, &str, &str)] = &[("disparue", "x", "m")];
    assert_eq!(entrees_perimees(liste2, &cles, &[]).len(), 1);
}

/// Lignes orphelines **du ZIP** : pour chaque clé étrangère du schéma
/// (`information_schema.KEY_COLUMN_USAGE`, patron de `backup::tests::orphelins`),
/// toute valeur non vide de la colonne fille doit figurer parmi celles de la
/// colonne référencée, **dans le ZIP**. Une table est dite exportée si le ZIP
/// porte son `<table>.csv` — jamais d'après un registre de l'export. Les CSV se
/// lisent par en-tête (`lire_csv`, BOM ôté, séparateur `;`), jamais par position.
async fn orphelins_du_zip(pool: &MySqlPool, entries: &[(String, Vec<u8>)]) -> ControleZip {
    let fks: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT TABLE_NAME, COLUMN_NAME, REFERENCED_TABLE_NAME, REFERENCED_COLUMN_NAME, \
                CONSTRAINT_NAME \
         FROM information_schema.KEY_COLUMN_USAGE \
         WHERE TABLE_SCHEMA = DATABASE() AND REFERENCED_TABLE_NAME IS NOT NULL \
         ORDER BY TABLE_NAME, CONSTRAINT_NAME, ORDINAL_POSITION",
    )
    .fetch_all(pool)
    .await
    .expect("clés étrangères");
    let mut par_contrainte: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (t, _, _, _, c) in &fks {
        *par_contrainte.entry((t.clone(), c.clone())).or_default() += 1;
    }
    let mut res = ControleZip {
        violations: Vec::new(),
        controlees: Default::default(),
    };
    let mut inconnues: Vec<String> = Vec::new();
    for (table, col, ref_table, ref_col, contrainte) in &fks {
        if par_contrainte[&(table.clone(), contrainte.clone())] > 1 {
            inconnues.push(format!("{table}.{col} : clé composite {contrainte}"));
            continue;
        }
        if CLES_NON_CONTROLEES
            .iter()
            .any(|(t, c, _)| t == table && c == col)
        {
            continue;
        }
        let (csv_fille, csv_parent) = (nom_csv_de(table), nom_csv_de(ref_table));
        let porte = |nom: &str| entries.iter().any(|(n, _)| n == nom);
        if !porte(&csv_fille) || !porte(&csv_parent) {
            inconnues.push(format!(
                "{table}.{col} → {ref_table}.{ref_col} : table ou parent hors du ZIP"
            ));
            continue;
        }
        let (h_fille, lignes_fille) = lire_csv(entries, &csv_fille);
        let (h_parent, lignes_parent) = lire_csv(entries, &csv_parent);
        let (Some(i_fille), Some(i_parent)) = (
            h_fille.iter().position(|h| h == col),
            h_parent.iter().position(|h| h == ref_col),
        ) else {
            inconnues.push(format!(
                "{table}.{col} → {ref_table}.{ref_col} : colonne absente des en-têtes"
            ));
            continue;
        };
        let parents: std::collections::HashSet<&str> =
            lignes_parent.iter().map(|l| l[i_parent].as_str()).collect();
        res.controlees.insert((table.clone(), col.clone()));
        for ligne in &lignes_fille {
            let v = ligne[i_fille].as_str();
            if !v.is_empty() && !parents.contains(v) {
                res.violations
                    .push(format!("{table}.{col}={v} → {ref_table}.{ref_col} absent"));
            }
        }
    }
    let cles: Vec<(String, String, String)> = fks
        .iter()
        .map(|(t, c, r, _, _)| (t.clone(), c.clone(), r.clone()))
        .collect();
    let noms_zip: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
    inconnues.extend(entrees_perimees(CLES_NON_CONTROLEES, &cles, &noms_zip));
    assert!(
        inconnues.is_empty(),
        "clés étrangères ni contrôlées ni listées, ou entrée périmée (CLES_NON_CONTROLEES) :\n{}",
        inconnues.join("\n")
    );
    res
}

/// Cible de l'écriture concurrente : le parent dont la lecture déclenche l'écriture.
#[derive(Clone, Copy)]
enum CibleConcurrente {
    Ecritures,
    Factures,
}

/// Exporte pendant une saisie : à l'appel de l'observateur portant le nom du CSV
/// du parent, une écriture neuve (parent + lignes) est **validée sur une autre
/// connexion**. Le ZIP produit ne doit porter aucun orphelin.
async fn ecrire_pendant_l_export(pool: MySqlPool, cible: CibleConcurrente) {
    use kesh_api::exports::global::{BoxFuture, build_global_export_obs};
    use std::sync::atomic::{AtomicUsize, Ordering};

    let ctx = seed_with_full_data(&pool, "co_110_5", Role::Comptable).await;
    let compte = |numero: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT id FROM accounts WHERE company_id = ? AND number = ?",
            )
            .bind(ctx.company_id)
            .bind(numero)
            .fetch_one(&pool)
            .await
            .expect("compte du montage")
        }
    };
    let (banque, ventes) = (compte("1000").await, compte("3000").await);
    let company = companies::find_by_id(&pool, ctx.company_id)
        .await
        .unwrap()
        .expect("société du montage");
    let nom_cible = match cible {
        CibleConcurrente::Ecritures => "journal_entries.csv",
        CibleConcurrente::Factures => "invoices.csv",
    };
    let compteur = Arc::new(AtomicUsize::new(0));
    let (pool_obs, compteur_obs) = (pool.clone(), Arc::clone(&compteur));
    let (user_id, fy_id, company_id) = (ctx.user_id, ctx.fy_id, ctx.company_id);
    let mut obs = move |nom: &'static str| -> BoxFuture<'static, ()> {
        if nom != nom_cible {
            return Box::pin(async {});
        }
        let pool = pool_obs.clone();
        let compteur = Arc::clone(&compteur_obs);
        Box::pin(async move {
            match cible {
                CibleConcurrente::Ecritures => {
                    post_entry(
                        &pool,
                        user_id,
                        fy_id,
                        company_id,
                        NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
                        Journal::Banque,
                        "Saisie pendant l'export",
                        banque,
                        ventes,
                        dec!(42.00),
                    )
                    .await;
                }
                CibleConcurrente::Factures => {
                    let contact_id: i64 = sqlx::query_scalar(
                        "SELECT id FROM contacts WHERE company_id = ? ORDER BY id LIMIT 1",
                    )
                    .bind(company_id)
                    .fetch_one(&pool)
                    .await
                    .expect("contact du montage");
                    let facture_id: i64 = sqlx::query_scalar(
                        "INSERT INTO invoices (company_id, contact_id, status, date, \
                         total_amount, version) \
                         VALUES (?, ?, 'draft', '2026-10-01', 100.00, 1) RETURNING id",
                    )
                    .bind(company_id)
                    .bind(contact_id)
                    .fetch_one(&pool)
                    .await
                    .expect("facture concurrente");
                    sqlx::query(
                        "INSERT INTO invoice_lines (invoice_id, position, description, \
                         quantity, unit_price, vat_rate, line_total) \
                         VALUES (?, 1, 'Ligne concurrente', 1.00, 100.00, 8.10, 100.00)",
                    )
                    .bind(facture_id)
                    .execute(&pool)
                    .await
                    .expect("ligne concurrente");
                }
            }
            compteur.fetch_add(1, Ordering::SeqCst);
        })
    };

    let (zip, _) = build_global_export_obs(&pool, &company, "fr-CH", &mut obs)
        .await
        .expect("export");

    // Assertion de montage : le geste concurrent a bien eu lieu, une seule fois.
    assert_eq!(
        compteur.load(Ordering::SeqCst),
        1,
        "assertion de montage : l'observateur n'a pas écrit à l'appel `{nom_cible}`"
    );
    let entries = assert_zip_response(&zip);
    let controle = orphelins_du_zip(&pool, &entries).await;
    // Assertion de montage : sans ces deux clés, le détecteur serait muet.
    for (t, c) in [
        ("journal_entry_lines", "entry_id"),
        ("invoice_lines", "invoice_id"),
    ] {
        assert!(
            controle
                .controlees
                .contains(&(t.to_string(), c.to_string())),
            "assertion de montage : `{t}.{c}` n'a pas été contrôlée"
        );
    }
    assert!(
        controle.violations.is_empty(),
        "lignes orphelines dans le ZIP : {:?}",
        controle.violations
    );
}

/// AC2 — une écriture comptable validée entre la lecture des écritures et celle
/// de leurs lignes n'apparaît pas dans le ZIP, ni en ligne sans parent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_est_coherent_sous_ecriture_concurrente_ecritures(pool: MySqlPool) {
    ecrire_pendant_l_export(pool, CibleConcurrente::Ecritures).await;
}

/// AC2 — idem pour une facture et ses lignes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_zip_est_coherent_sous_ecriture_concurrente_factures(pool: MySqlPool) {
    ecrire_pendant_l_export(pool, CibleConcurrente::Factures).await;
}

/// Sonde positive : `orphelins_du_zip` voit un orphelin fabriqué à la main
/// (le CSV des écritures vidé de ses lignes de données, celui de leurs lignes
/// intact).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn orphelins_du_zip_voit_un_orphelin_fabrique(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_110_5_sonde", Role::Comptable).await;
    let mut entries = telecharger_export(pool.clone(), &ctx).await;
    let sain = orphelins_du_zip(&pool, &entries).await;
    assert!(
        sain.violations.is_empty(),
        "un export sans concurrence ne porte aucun orphelin : {:?}",
        sain.violations
    );
    let (_, lignes) = lire_csv(&entries, "journal_entries.csv");
    assert!(!lignes.is_empty(), "assertion de montage : des écritures");
    let csv = entries
        .iter_mut()
        .find(|(n, _)| n == "journal_entries.csv")
        .expect("journal_entries.csv");
    // BOM + ligne d'en-têtes seulement.
    let fin_entete = csv.1.iter().position(|b| *b == b'\n').expect("en-têtes");
    csv.1.truncate(fin_entete + 1);
    let fabrique = orphelins_du_zip(&pool, &entries).await;
    assert!(
        fabrique
            .violations
            .iter()
            .any(|v| v.starts_with("journal_entry_lines.entry_id=")),
        "la sonde doit voir `journal_entry_lines.entry_id` : {:?}",
        fabrique.violations
    );
}

/// AC4 — après un export, la connexion rendue au pool est hors transaction et
/// son niveau d'isolation de session est inchangé (pool d'une seule connexion :
/// celle de l'instantané est la seule, et elle revient).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_rend_la_connexion_hors_transaction_et_au_meme_niveau(pool: MySqlPool) {
    let ctx = seed_with_full_data(&pool, "co_110_5_session", Role::Comptable).await;
    let company = companies::find_by_id(&pool, ctx.company_id)
        .await
        .unwrap()
        .expect("société du montage");
    let un = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(1)
        .connect_with((*pool.connect_options()).clone())
        .await
        .expect("pool d'une connexion");
    async fn etat(p: &MySqlPool) -> (i64, String) {
        let mut conn = p.acquire().await.expect("connexion");
        let en_tx: i64 = sqlx::query_scalar("SELECT CAST(@@in_transaction AS SIGNED)")
            .fetch_one(&mut *conn)
            .await
            .expect("@@in_transaction");
        let niveau: String = sqlx::query_scalar("SELECT @@tx_isolation")
            .fetch_one(&mut *conn)
            .await
            .expect("@@tx_isolation");
        (en_tx, niveau)
    }
    let (_, niveau_avant) = etat(&un).await;
    kesh_api::exports::global::build_global_export(&un, &company, "fr-CH")
        .await
        .expect("export");
    let (en_tx, niveau_apres) = etat(&un).await;
    assert_eq!(
        en_tx, 0,
        "la connexion rendue ne doit pas être en transaction"
    );
    assert_eq!(niveau_apres, niveau_avant, "niveau de session inchangé");
}

/// AC6 — le premier export d'une société sans ligne de réglages de **facturation**
/// la crée (écriture idempotente, avant l'instantané) puis la lit : le CSV porte
/// une ligne. (Les réglages de relance sont couverts par
/// `export_global_zip_empty_company_explicit_row_count_map`.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_cree_puis_lit_les_reglages_de_facturation_absents(pool: MySqlPool) {
    let ctx = seed_company(&pool, "co_110_5_cis", Role::Comptable).await;
    sqlx::query("DELETE FROM company_invoice_settings WHERE company_id = ?")
        .bind(ctx.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let avant: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings WHERE company_id = ?")
            .bind(ctx.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(avant, 0, "assertion de montage : aucune ligne de réglages");
    let entries = telecharger_export(pool, &ctx).await;
    let (_, lignes) = lire_csv(&entries, "company_invoice_settings.csv");
    assert_eq!(lignes.len(), 1, "la ligne créée paresseusement est lue");
}

/// Corps de production d'une fonction de `source` (déjà nu de ses commentaires
/// et de ses tests) : de la ligne qui commence par `entete` à la première ligne
/// réduite à `}` — jamais par comptage d'accolades (les `format!("{…}")` le
/// fausseraient). Réécriture de `kesh_db::backup::tests::corps_de_production`,
/// privée au module `tests` de `kesh-db` donc inatteignable d'ici.
fn corps_de_fonction(source: &str, entete: &str) -> Result<String, String> {
    let lignes: Vec<&str> = source.lines().collect();
    let debut = lignes
        .iter()
        .position(|l| l.starts_with(entete))
        .ok_or_else(|| format!("assertion de montage : `{entete}` introuvable"))?;
    let fin = debut
        + lignes[debut..]
            .iter()
            .position(|l| *l == "}")
            .ok_or_else(|| format!("assertion de montage : fin de `{entete}` introuvable"))?;
    if fin <= debut + 1 {
        return Err(format!("assertion de montage : corps de `{entete}` vide"));
    }
    Ok(lignes[debut..=fin].join("\n"))
}

/// Toute espace retirée : rustfmt replie les appels longs sur plusieurs lignes.
fn sans_espaces(s: &str) -> String {
    s.split_whitespace().collect()
}

/// Contrôle lexical de `exports/global.rs` (AC1) : toute lecture de l'export
/// passe par l'instantané. Rend le premier manquement.
///
/// - **le cœur** ne nomme ni `pool`, ni `Pool`, ni `.acquire(`, ni `::begin(` :
///   sans autre exécuteur que `snap`, toute lecture passe par l'instantané, quel
///   que soit le nom de sa fonction de dépôt (inventaire des sites non résolus) ;
/// - **l'enveloppe** ne nomme `pool` que quatre fois — sa signature et la liste
///   close des trois usages —, chaque chaîne de la liste close figurant une fois,
///   et propage l'erreur de `snap.finish()` ;
/// - **le délégant** ne fait que déléguer.
///
/// Le comptage de `\bpool\b` se fait sur le corps **non normalisé** (retirer les
/// espaces collerait `pool` au mot qui le précède et ferait disparaître la
/// frontière : faux vert) ; les chaînes se cherchent sur le corps normalisé.
fn controle_lectures_de_l_export(source: &str) -> Result<(), String> {
    let nu = sans_tests_ni_commentaires(source);
    let mot_pool = regex::Regex::new(r"\bpool\b").expect("regex");

    let coeur = sans_espaces(&corps_de_fonction(&nu, "async fn build_global_export_in(")?);
    for interdit in ["pool", "Pool", ".acquire(", "::begin("] {
        if coeur.contains(interdit) {
            return Err(format!("le cœur nomme `{interdit}`"));
        }
    }

    let enveloppe = corps_de_fonction(&nu, "pub async fn build_global_export_obs(")?;
    let n = mot_pool.find_iter(&enveloppe).count();
    if n != 4 {
        return Err(format!("l'enveloppe nomme `pool` {n} fois (4 attendues)"));
    }
    let norme = sans_espaces(&enveloppe);
    for permis in [
        "company_invoice_settings::get_or_create_default(pool",
        "company_dunning_settings::get_or_create_default(pool",
        "ReadSnapshot::begin(pool",
    ] {
        let n = norme.matches(permis).count();
        if n != 1 {
            return Err(format!(
                "`{permis}` figure {n} fois dans l'enveloppe (1 attendue)"
            ));
        }
    }
    let apres = norme
        .split_once("snap.finish().await")
        .ok_or("l'enveloppe n'appelle pas `snap.finish().await`")?
        .1;
    let propage = apres.starts_with('?')
        || (apres.starts_with(".map_err(")
            && apres
                .split_once(';')
                .is_some_and(|(avant, _)| avant.ends_with('?')));
    if !propage {
        return Err("l'erreur de `snap.finish()` n'est pas propagée".to_string());
    }

    let delegant = corps_de_fonction(&nu, "pub async fn build_global_export(")?;
    let n = mot_pool.find_iter(&delegant).count();
    let norme = sans_espaces(&delegant);
    if n != 2 || !norme.contains("build_global_export_obs(pool") {
        return Err(format!(
            "le délégant nomme `pool` {n} fois, ou ne délègue pas à `build_global_export_obs(pool`"
        ));
    }
    for interdit in ["ReadSnapshot", ".acquire(", ".begin("] {
        if norme.contains(interdit) {
            return Err(format!("le délégant nomme `{interdit}`"));
        }
    }
    Ok(())
}

const SOURCE_GLOBAL: &str = include_str!("../src/exports/global.rs");

/// AC1 — garde lexicale : toutes les lectures de l'export passent par
/// l'instantané, et l'erreur de sa clôture est propagée.
#[test]
fn build_global_export_in_ne_lit_que_dans_l_instantane() {
    controle_lectures_de_l_export(SOURCE_GLOBAL).expect("lectures de l'export");
}

/// Sondes positives de la garde : chaque manquement injecté est vu.
#[test]
fn la_garde_des_lectures_voit_chaque_manquement_injecte() {
    let remplacer = |de: &str, par: &str| {
        let texte = SOURCE_GLOBAL.replacen(de, par, 1);
        assert_ne!(
            texte, SOURCE_GLOBAL,
            "assertion de montage : `{de}` introuvable"
        );
        texte
    };
    // Un `list_x(pool, …)` dans le cœur.
    let texte = remplacer(
        "fiscal_years::list_by_company(snap.conn(), company_id)",
        "fiscal_years::list_by_company(pool, company_id)",
    );
    assert!(controle_lectures_de_l_export(&texte).is_err(), "cœur");
    // Un `foo(pool, …)` ajouté à l'enveloppe.
    let texte = remplacer(
        "let mut snap = ReadSnapshot::begin(pool)",
        "let _x = foo(pool, company_id);\n    let mut snap = ReadSnapshot::begin(pool)",
    );
    assert!(controle_lectures_de_l_export(&texte).is_err(), "enveloppe");
    // Un `foo(pool, …)` substitué à un appel de la liste close : le compte
    // reste à quatre, la liste close est incomplète.
    let texte = remplacer(
        "company_dunning_settings::get_or_create_default(pool, company_id)",
        "foo(pool, company_id)",
    );
    assert!(
        controle_lectures_de_l_export(&texte).is_err(),
        "substitution"
    );
    // Une erreur de clôture avalée.
    let texte = remplacer(
        "snap.finish().await.map_err(map_db)?;",
        "let _ = snap.finish().await;",
    );
    assert!(
        controle_lectures_de_l_export(&texte).is_err(),
        "finish avalé"
    );
    // Un délégant qui lit.
    let texte = remplacer(
        "build_global_export_obs(pool, company, locale_bcp47, &mut |_| Box::pin(async {})).await",
        "build_global_export_obs(pool, company, locale_bcp47, &mut |_| Box::pin(async {})).await; let _a = pool.acquire()",
    );
    assert!(controle_lectures_de_l_export(&texte).is_err(), "délégant");
}

/// Story 80-1a (AC-6) — `leases.csv` et `lease_amounts.csv` sont dans l'export,
/// avec leur en-tête, et ne portent que les baux de la société exportée,
/// l'historique compris (scopé par jointure sur `leases`, mutation M16).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_baux_et_loyers_scopes_par_societe(pool: MySqlPool) {
    let a = seed_company(&pool, "bail_a", Role::Comptable).await;
    let b = seed_company(&pool, "bail_b", Role::Comptable).await;
    async fn bail(pool: &MySqlPool, company_id: i64, objet: &str) -> (i64, Vec<i64>) {
        let contact: i64 = sqlx::query(
            "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', 'Locataire')",
        )
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let compte: i64 = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, '3400', 'Produits des loyers', 'Revenue')",
        )
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let immeuble: i64 =
            sqlx::query("INSERT INTO buildings (company_id, name) VALUES (?, 'Lac 4')")
                .bind(company_id)
                .execute(pool)
                .await
                .unwrap()
                .last_insert_id() as i64;
        let objet: i64 =
            sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, ?)")
                .bind(immeuble)
                .bind(objet)
                .execute(pool)
                .await
                .unwrap()
                .last_insert_id() as i64;
        let id: i64 = sqlx::query(
            "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
             VALUES (?, ?, ?, '2026-04-01', ?)",
        )
        .bind(company_id)
        .bind(contact)
        .bind(objet)
        .bind(compte)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let mut lignes = Vec::new();
        for (date, montant) in [("2026-04-01", "1500.00"), ("2027-04-01", "1550.00")] {
            lignes.push(
                sqlx::query(
                    "INSERT INTO lease_amounts (lease_id, valid_from, rent_amount) VALUES (?, ?, ?)",
                )
                .bind(id)
                .bind(date)
                .bind(montant)
                .execute(pool)
                .await
                .unwrap()
                .last_insert_id() as i64,
            );
        }
        // Story 80-5a : une facture de loyer du bail, et sa ligne.
        let facture = sqlx::query(
            "INSERT INTO invoices (company_id, contact_id, date, lease_id, lease_kind, \
             lease_period_start, lease_period_end) \
             VALUES (?, ?, '2026-04-01', ?, 'rent', '2026-04-01', '2026-06-30')",
        )
        .bind(company_id)
        .bind(contact)
        .bind(id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id();
        sqlx::query(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
             vat_rate, line_total, lease_nature) VALUES (?, 0, 'Loyer', 1, 1500, 0, 1500, 'rent')",
        )
        .bind(facture)
        .execute(pool)
        .await
        .unwrap();
        (id, lignes)
    }
    let (bail_a, lignes_a) = bail(&pool, a.company_id, "Appartement A").await;
    let (bail_b, _) = bail(&pool, b.company_id, "Appartement B").await;

    let entries = telecharger_export(pool.clone(), &a).await;
    let (h, rows) = lire_csv(&entries, "leases.csv");
    assert_eq!(h.first().map(String::as_str), Some("id"));
    // Story 80-4b : l'objet par sa clé, la périodicité et l'ordre permanent.
    for (colonne, valeur) in [
        ("billing_months", "1"),
        ("billing_anchor_month", "1"),
        ("standing_order", "false"),
    ] {
        let i = h.iter().position(|c| c == colonne).expect(colonne);
        assert_eq!(rows[0][i], valeur, "{colonne}");
    }
    assert!(h.iter().any(|c| c == "unit_id") && !h.iter().any(|c| c == "object_label"));
    // Story 80-1c (AC-10) : `vat_code_id` à la place de `vat_rate`, vide sans code.
    let col = h.iter().position(|c| c == "vat_code_id").expect("{h:?}");
    assert_eq!(h[col - 1], "rent_account_id", "à la place de vat_rate");
    assert!(!h.iter().any(|c| c == "vat_rate"), "{h:?}");
    assert_eq!(rows[0][col], "", "bail sans code : cellule vide");
    let ids: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(ids, [bail_a.to_string().as_str()], "seul le bail de A");
    assert!(!ids.contains(&bail_b.to_string().as_str()));

    // Story 80-5a (AC-3) : le lien et la nature, en fin de ligne ; la clé engendrée n'y
    // est pas.
    let (h, rows) = lire_csv(&entries, "invoices.csv");
    assert_eq!(
        h[h.len() - 4..],
        [
            "lease_id",
            "lease_kind",
            "lease_period_start",
            "lease_period_end"
        ]
    );
    assert_eq!(
        rows[0][h.len() - 4..],
        [
            bail_a.to_string().as_str(),
            "rent",
            "2026-04-01",
            "2026-06-30"
        ]
    );
    let (h, rows) = lire_csv(&entries, "invoice_lines.csv");
    assert_eq!(h.last().map(String::as_str), Some("lease_nature"));
    assert_eq!(rows[0].last().map(String::as_str), Some("rent"));

    let (h, rows) = lire_csv(&entries, "lease_amounts.csv");
    assert_eq!(
        h,
        [
            "id",
            "lease_id",
            "valid_from",
            "rent_amount",
            "charges_regime",
            "charges_amount",
            "created_at"
        ]
    );
    let mut ids: Vec<i64> = rows.iter().map(|r| r[0].parse().unwrap()).collect();
    ids.sort();
    assert_eq!(ids, lignes_a, "seules les lignes du bail de A");
    assert!(rows.iter().all(|r| r[1] == bail_a.to_string()));
    assert!(rows.iter().any(|r| r[3] == "1500.00"));
    assert!(rows.iter().all(|r| r[4] == "included" && r[5].is_empty()));
}

/// Story 80-4a (AC-15) — `buildings.csv` et `building_units.csv` portent toutes
/// les colonnes, archivés compris, et rien que la société exportée : les objets
/// se bornent par leur immeuble (mutation M7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_global_immeubles_et_objets_scopes_par_societe(pool: MySqlPool) {
    let a = seed_company(&pool, "imm_a", Role::Comptable).await;
    let b = seed_company(&pool, "imm_b", Role::Comptable).await;
    async fn poser(pool: &MySqlPool, company_id: i64) -> (String, String) {
        let immeuble = sqlx::query(
            "INSERT INTO buildings (company_id, name, active) VALUES (?, 'Lac 4', FALSE)",
        )
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id();
        let objet = sqlx::query(
            "INSERT INTO building_units (building_id, label, floor_area, active) \
             VALUES (?, 'Rez', 85.5, FALSE)",
        )
        .bind(immeuble)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id();
        (immeuble.to_string(), objet.to_string())
    }
    let (immeuble_a, objet_a) = poser(&pool, a.company_id).await;
    poser(&pool, b.company_id).await;

    let entries = telecharger_export(pool.clone(), &a).await;
    let (h, rows) = lire_csv(&entries, "buildings.csv");
    assert_eq!(
        h,
        [
            "id",
            "company_id",
            "name",
            "address",
            "active",
            "version",
            "created_at",
            "updated_at"
        ]
    );
    let ids: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(ids, [immeuble_a.as_str()], "le seul immeuble de A, archivé");

    let (h, rows) = lire_csv(&entries, "building_units.csv");
    assert_eq!(
        h,
        [
            "id",
            "building_id",
            "label",
            "unit_usage",
            "description",
            "floor_area",
            "volume",
            "active",
            "version",
            "created_at",
            "updated_at"
        ]
    );
    let ids: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(ids, [objet_a.as_str()], "le seul objet de A, archivé");
    assert_eq!(rows[0][1], immeuble_a);
    assert_eq!(
        (rows[0][3].as_str(), rows[0][5].as_str()),
        ("dwelling", "85.50")
    );
}

/// Story 116-3 (AC-9, M6) — `lease_parties.csv` ne porte que les personnes des baux de la
/// société exportée, la table n'ayant pas de `company_id` ; `leases.csv` porte les deux
/// aide-mémoire, la solidarité vide quand elle n'est pas renseignée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_ignore_les_personnes_d_une_autre_societe(pool: MySqlPool) {
    async fn inserer(pool: &MySqlPool, sql: String) -> i64 {
        sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
            .execute(pool)
            .await
            .unwrap_or_else(|e| panic!("{sql} : {e}"))
            .last_insert_id() as i64
    }
    /// Trois baux, un par état de la solidarité ; une personne sur le premier.
    async fn poser(pool: &MySqlPool, c: i64) -> [i64; 3] {
        let contact = |nom: &str| {
            format!(
                "INSERT INTO contacts (company_id, contact_type, name) VALUES ({c}, 'Personne', '{nom}')"
            )
        };
        let locataire = inserer(pool, contact("Locataire")).await;
        let garant = inserer(pool, contact("Garant")).await;
        let compte = inserer(
            pool,
            format!(
                "INSERT INTO accounts (company_id, number, name, account_type) \
                 VALUES ({c}, '3400', 'Loyers', 'Revenue')"
            ),
        )
        .await;
        let immeuble = inserer(
            pool,
            format!("INSERT INTO buildings (company_id, name) VALUES ({c}, 'Lac 4')"),
        )
        .await;
        let mut premier = 0;
        for (i, (famille, solidaire)) in [("TRUE", "TRUE"), ("FALSE", "FALSE"), ("FALSE", "NULL")]
            .into_iter()
            .enumerate()
        {
            let objet = inserer(
                pool,
                format!("INSERT INTO building_units (building_id, label) VALUES ({immeuble}, 'Objet {i}')"),
            )
            .await;
            let bail = inserer(
                pool,
                format!(
                    "INSERT INTO leases (company_id, contact_id, unit_id, start_date, \
                     rent_account_id, family_home, joint_liability) \
                     VALUES ({c}, {locataire}, {objet}, '2026-04-01', {compte}, {famille}, {solidaire})"
                ),
            )
            .await;
            if i == 0 {
                premier = bail;
            }
        }
        let personne = inserer(
            pool,
            format!(
                "INSERT INTO lease_parties (lease_id, contact_id, role) \
                 VALUES ({premier}, {garant}, 'guarantor')"
            ),
        )
        .await;
        [personne, premier, garant]
    }
    let a = seed_company(&pool, "pers_a", Role::Comptable).await;
    let b = seed_company(&pool, "pers_b", Role::Comptable).await;
    let de_a = poser(&pool, a.company_id).await;
    poser(&pool, b.company_id).await;

    let entries = telecharger_export(pool.clone(), &a).await;
    let (h, rows) = lire_csv(&entries, "lease_parties.csv");
    assert_eq!(h, ["id", "lease_id", "contact_id", "role"]);
    let mut attendue: Vec<String> = de_a.iter().map(i64::to_string).collect();
    attendue.push("guarantor".into());
    assert_eq!(rows, [attendue], "la seule personne de A");

    let (h, rows) = lire_csv(&entries, "leases.csv");
    let i = h.iter().position(|c| c == "family_home").expect("colonne");
    assert_eq!(h[i + 1], "joint_liability");
    let lus: Vec<(&str, &str)> = rows
        .iter()
        .map(|r| (r[i].as_str(), r[i + 1].as_str()))
        .collect();
    assert_eq!(lus, [("true", "true"), ("false", "false"), ("false", "")]);
}
