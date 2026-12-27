//! Story 88-1b (AC-12) — le `409 ACCOUNT_FROZEN` et ses `details` traversent
//! la frontière HTTP : `POST`, `PUT` et `DELETE` d'une écriture, `POST` et
//! `DELETE` d'un lettrage, la réaffectation analytique d'une facture,
//! l'annulation d'un règlement depuis la fiche (datée de l'origine : refusée) ;
//! par contraste, `POST /journal-entries/{id}/reverse`, daté du jour après la
//! borne, est permis. Par session et par clé d'API `read-write` : le gel vaut
//! pour tout acteur, Administrateur compris.
//!
//! Les refus des lots (`failed[]` du rapprochement, refus de groupe du
//! règlement groupé) sont dans `reconciliation_group_e2e.rs`, qui porte leurs
//! montages.
//!
//! Pré-requis : MariaDB démarré. Fixtures synthétiques ; bornes posées en SQL
//! (la pose réelle, Story 88-1a, a ses propres tests).

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{Duration, NaiveDate, TimeDelta};
use common::audit_traces::create_key_via_http;
use common::jour::aujourd_hui_test;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    NewInvoice, NewInvoiceLine, NewJournalEntry, NewJournalEntryLine, SettlementChoice,
};
use kesh_db::repositories::{invoice_settlements_write, invoices, journal_entries};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";

struct Ctx {
    base_url: String,
    client: reqwest::Client,
    s: SeededCompany,
    admin: String,
}

impl Ctx {
    async fn req(
        &self,
        jeton: &str,
        methode: reqwest::Method,
        chemin: &str,
        corps: Option<Value>,
    ) -> (u16, Value) {
        let mut r = self
            .client
            .request(methode, format!("{}{chemin}", self.base_url))
            .bearer_auth(jeton);
        if let Some(c) = corps {
            r = r.json(&c);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let s = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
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
    let client = reqwest::Client::new();
    let base_url = format!("http://{addr}");
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let admin = body["accessToken"].as_str().unwrap().to_string();
    Ctx {
        base_url,
        client,
        s,
        admin,
    }
}

/// La borne des gels : dix jours avant le jour de l'horloge de test.
fn borne() -> NaiveDate {
    aujourd_hui_test() - Duration::days(10)
}

/// Une date sous la borne.
fn sous_la_borne() -> NaiveDate {
    borne() - Duration::days(5)
}

fn suisse(d: NaiveDate) -> String {
    d.format("%d.%m.%Y").to_string()
}

async fn geler(pool: &MySqlPool, id: i64, full: Option<NaiveDate>, amounts: Option<NaiveDate>) {
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? WHERE id = ?",
    )
    .bind(full)
    .bind(amounts)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

fn corps(ctx: &Ctx, date: NaiveDate, debit: &str, credit: &str, montant: &str) -> Value {
    json!({
        "entryDate": date.to_string(),
        "journal": "OD",
        "description": "Écriture du gel",
        "lines": [
            { "accountId": ctx.s.accounts[debit], "debit": montant, "credit": "0" },
            { "accountId": ctx.s.accounts[credit], "debit": "0", "credit": montant },
        ]
    })
}

/// Une écriture créée par le dépôt (montage).
async fn creer(pool: &MySqlPool, ctx: &Ctx, date: NaiveDate, debit: &str, credit: &str) -> i64 {
    let ligne = |account_id: i64, debit: Decimal, credit: Decimal| NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    };
    journal_entries::create(
        pool,
        ctx.s.fiscal_year_id,
        Acteur::utilisateur(ctx.s.admin_user_id),
        NewJournalEntry {
            company_id: ctx.s.company_id,
            entry_date: date,
            journal: Journal::OD,
            description: "Écriture du gel".into(),
            project_id: None,
            lines: vec![
                ligne(ctx.s.accounts[debit], dec!(70), Decimal::ZERO),
                ligne(ctx.s.accounts[credit], Decimal::ZERO, dec!(70)),
            ],
        },
    )
    .await
    .unwrap()
    .entry
    .id
}

/// Le refus attendu : `409 ACCOUNT_FROZEN`, ses `details` exacts, un message
/// qui nomme le compte et les dates en forme suisse.
#[track_caller]
fn assert_gele(
    status: u16,
    b: &Value,
    account_id: i64,
    number: &str,
    level: &str,
    through: NaiveDate,
    attempted: NaiveDate,
) {
    assert_eq!(status, 409, "{b}");
    assert_eq!(b["error"]["code"], "ACCOUNT_FROZEN", "{b}");
    assert_eq!(
        b["error"]["details"],
        json!({
            "accountId": account_id,
            "accountNumber": number,
            "level": level,
            "frozenThrough": through.to_string(),
            "attempted": attempted.to_string(),
        }),
        "{b}"
    );
    let message = b["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains(number) && message.contains(&suisse(through)),
        "le message nomme le compte et la borne : {b}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn post_put_delete_d_une_ecriture_gelee_par_session_et_par_cle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (_, cle) = create_key_via_http(
        &ctx.client,
        &ctx.base_url,
        &ctx.admin,
        "Clé du gel",
        "read-write",
    )
    .await;
    let caisse = ctx.s.accounts["1000"];
    let id = creer(&pool, &ctx, sous_la_borne(), "1000", "3000").await;
    geler(&pool, caisse, Some(borne()), None).await;

    for jeton in [ctx.admin.as_str(), cle.as_str()] {
        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::POST,
                "/api/v1/journal-entries",
                Some(corps(&ctx, sous_la_borne(), "1000", "3000", "10.00")),
            )
            .await;
        assert_gele(s, &b, caisse, "1000", "full", borne(), sous_la_borne());

        let mut put = corps(&ctx, sous_la_borne(), "1000", "3000", "70.00");
        put["version"] = json!(1);
        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::PUT,
                &format!("/api/v1/journal-entries/{id}"),
                Some(put),
            )
            .await;
        assert_gele(s, &b, caisse, "1000", "full", borne(), sous_la_borne());

        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::DELETE,
                &format!("/api/v1/journal-entries/{id}"),
                None,
            )
            .await;
        assert_gele(s, &b, caisse, "1000", "full", borne(), sous_la_borne());
    }

    // Gel des montants : le `PUT` d'un libellé passe, celui d'un montant non.
    geler(&pool, caisse, None, Some(borne())).await;
    let mut libelle = corps(&ctx, sous_la_borne(), "1000", "3000", "70.00");
    libelle["description"] = json!("Libellé corrigé");
    libelle["version"] = json!(1);
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::PUT,
            &format!("/api/v1/journal-entries/{id}"),
            Some(libelle),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    let mut montant = corps(&ctx, sous_la_borne(), "1000", "3000", "71.00");
    montant["version"] = json!(2);
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::PUT,
            &format!("/api/v1/journal-entries/{id}"),
            Some(montant),
        )
        .await;
    assert_gele(s, &b, caisse, "1000", "amounts", borne(), sous_la_borne());
}

/// `POST /reverse`, daté du jour après la borne : permis ; l'annulation d'un
/// règlement depuis la fiche, datée de l'origine : refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reverse_permis_annulation_depuis_la_fiche_refusee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = creer(&pool, &ctx, sous_la_borne(), "1000", "3000").await;
    let inv = facture_validee(&pool, &ctx, sous_la_borne()).await;
    let out = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(ctx.s.admin_user_id),
        ctx.s.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: ctx.s.accounts["1000"],
        },
        dec!(100),
        sous_la_borne(),
        version_facture(&pool, inv).await,
    )
    .await
    .expect("règlement");
    let sid: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    geler(&pool, ctx.s.accounts["1000"], Some(borne()), None).await;

    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            &format!("/api/v1/journal-entries/{id}/reverse"),
            None,
        )
        .await;
    assert_eq!(s, 201, "la contre-passation du jour passe : {b}");

    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{inv}/settlements/{sid}/cancel"),
            Some(json!({})),
        )
        .await;
    assert_gele(
        s,
        &b,
        ctx.s.accounts["1000"],
        "1000",
        "full",
        borne(),
        sous_la_borne(),
    );
}

/// `POST` et `DELETE /letterings` : refusés quand une écriture du groupe est
/// gelée complètement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lettrage_et_delettrage_d_une_ecriture_gelee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let a = creer(&pool, &ctx, sous_la_borne(), "1100", "3000").await;
    let b_id = creer(&pool, &ctx, sous_la_borne(), "1000", "1100").await;
    let lignes: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE entry_id IN (?, ?) AND account_id = ? ORDER BY id",
    )
    .bind(a)
    .bind(b_id)
    .bind(ctx.s.accounts["1100"])
    .fetch_all(&pool)
    .await
    .unwrap();
    geler(&pool, ctx.s.accounts["3000"], Some(borne()), None).await;
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            "/api/v1/letterings",
            Some(json!({ "lineIds": lignes })),
        )
        .await;
    assert_gele(
        s,
        &b,
        ctx.s.accounts["3000"],
        "3000",
        "full",
        borne(),
        sous_la_borne(),
    );

    geler(&pool, ctx.s.accounts["3000"], None, None).await;
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            "/api/v1/letterings",
            Some(json!({ "lineIds": lignes })),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let key = b["key"].as_i64().expect("clé du groupe");
    geler(&pool, ctx.s.accounts["3000"], Some(borne()), None).await;
    let (s, detail) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::GET,
            &format!("/api/v1/letterings/{key}"),
            None,
        )
        .await;
    assert_eq!(s, 200, "{detail}");
    assert_eq!(
        detail["manualDissolutionBlockedBy"], "ACCOUNT_FROZEN",
        "{detail}"
    );
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::DELETE,
            &format!("/api/v1/letterings/{key}"),
            None,
        )
        .await;
    assert_gele(
        s,
        &b,
        ctx.s.accounts["3000"],
        "3000",
        "full",
        borne(),
        sous_la_borne(),
    );
}

/// La réaffectation analytique d'une facture dont une écriture est gelée
/// complètement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reaffectation_d_une_facture_gelee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let inv = facture_validee(&pool, &ctx, sous_la_borne()).await;
    let projet = sqlx::query(
        "INSERT INTO projects (company_id, code, name) VALUES (?, 'G1', 'Compte analytique')",
    )
    .bind(ctx.s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    geler(&pool, ctx.s.accounts["3000"], Some(borne()), None).await;
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{inv}/reassign-project"),
            Some(json!({ "projectId": projet, "version": version_facture(&pool, inv).await })),
        )
        .await;
    assert_gele(
        s,
        &b,
        ctx.s.accounts["3000"],
        "3000",
        "full",
        borne(),
        sous_la_borne(),
    );
}

async fn version_facture(pool: &MySqlPool, inv: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Une facture validée de 100 datée `date`, écriture de vente `D 1100 / C 3000`.
async fn facture_validee(pool: &MySqlPool, ctx: &Ctx, date: NaiveDate) -> i64 {
    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client du gel', TRUE) RETURNING id",
    )
    .bind(ctx.s.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let inv = invoices::create(
        pool,
        Acteur::utilisateur(ctx.s.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: ctx.s.company_id,
            contact_id,
            date,
            due_date: Some(date),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100),
                vat_rate: dec!(0),
                revenue_account_id: Some(ctx.s.accounts["3000"]),
                line_type: kesh_db::entities::LineType::Priced,
            }],
        },
    )
    .await
    .unwrap()
    .0;
    let je = journal_entries::create(
        pool,
        ctx.s.fiscal_year_id,
        Acteur::utilisateur(ctx.s.admin_user_id),
        NewJournalEntry {
            company_id: ctx.s.company_id,
            entry_date: date,
            journal: Journal::Ventes,
            description: "Vente".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: ctx.s.accounts["1100"],
                    debit: dec!(100),
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: ctx.s.accounts["3000"],
                    debit: Decimal::ZERO,
                    credit: dec!(100),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE invoices SET status = 'validated', journal_entry_id = ? WHERE id = ?")
        .bind(je.entry.id)
        .bind(inv.id)
        .execute(pool)
        .await
        .unwrap();
    inv.id
}
