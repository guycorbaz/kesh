//! Story 88-2 (AC-6, AC-9) — `editPermission` et le motif `ACCOUNT_FROZEN_FULL`
//! traversent la frontière HTTP : `GET /api/v1/journal-entries/{id}` porte,
//! pour chaque geste, le verdict et sa cause structurée `{ code, label,
//! details }`, et la liste des gels actifs (`freezes`) ; ni la liste, ni le
//! `PUT` ne la portent. Sous gel des montants, `modifiable` reste vrai et un
//! `PUT` d'attributs passe (`200`).
//!
//! Pré-requis : MariaDB démarré. Fixtures synthétiques ; bornes posées en SQL.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{Duration, NaiveDate, TimeDelta};
use common::jour::aujourd_hui_test;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
use kesh_db::repositories::journal_entries;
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
        methode: reqwest::Method,
        chemin: &str,
        corps: Option<Value>,
    ) -> (u16, Value) {
        let mut r = self
            .client
            .request(methode, format!("{}{chemin}", self.base_url))
            .bearer_auth(&self.admin);
        if let Some(c) = corps {
            r = r.json(&c);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn fiche(&self, id: i64) -> Value {
        let (s, b) = self
            .req(
                reqwest::Method::GET,
                &format!("/api/v1/journal-entries/{id}"),
                None,
            )
            .await;
        assert_eq!(s, 200, "{b}");
        b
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

fn sous_la_borne() -> NaiveDate {
    borne() - Duration::days(5)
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

async fn creer(pool: &MySqlPool, ctx: &Ctx, date: NaiveDate) -> i64 {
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
            description: "Écriture du plus strict".into(),
            project_id: None,
            lines: vec![
                ligne(ctx.s.accounts["1000"], dec!(70), Decimal::ZERO),
                ligne(ctx.s.accounts["3000"], Decimal::ZERO, dec!(70)),
            ],
        },
    )
    .await
    .unwrap()
    .entry
    .id
}

fn cause_gel(ctx: &Ctx, code: &str, numero: &str) -> Value {
    json!({
        "code": code,
        "label": numero,
        "details": {
            "accountId": ctx.s.accounts[numero],
            "accountNumber": numero,
            "through": borne().to_string(),
        }
    })
}

/// Sans gel, gel complet (et verrou de période), gel des montants : la
/// projection et le motif, à travers HTTP.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn edit_permission_traverse_la_frontiere_http(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = creer(&pool, &ctx, sous_la_borne()).await;

    // Sans gel.
    let b = ctx.fiche(id).await;
    let permis = json!({ "verdict": "allowed", "cause": null });
    assert_eq!(
        b["editPermission"],
        json!({
            "amounts": permis,
            "vatAttributes": permis,
            "otherAttributes": permis,
            "attachDocument": permis,
            "deleteDocument": permis,
            "freezes": [],
        }),
        "{b}"
    );
    assert_eq!(b["modifiable"], true);

    // Gel complet de 3000 et verrou de période : le motif d'écran est le gel
    // complet (avant `PERIOD_LOCKED`), et `freezes` porte les deux.
    geler(&pool, ctx.s.accounts["3000"], Some(borne()), None).await;
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(borne())
        .bind(ctx.s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let b = ctx.fiche(id).await;
    let complet = cause_gel(&ctx, "ACCOUNT_FROZEN_FULL", "3000");
    let verrou = json!({
        "code": "PERIOD_LOCKED",
        "label": borne().to_string(),
        "details": { "through": borne().to_string() },
    });
    assert_eq!(b["modifiable"], false, "{b}");
    assert_eq!(b["modificationBlockedBy"], "ACCOUNT_FROZEN_FULL", "{b}");
    assert_eq!(b["modificationBlockedLabel"], "3000", "{b}");
    for geste in [
        "amounts",
        "vatAttributes",
        "otherAttributes",
        "attachDocument",
        "deleteDocument",
    ] {
        assert_eq!(
            b["editPermission"][geste],
            json!({ "verdict": "refused", "cause": complet }),
            "{geste} : {b}"
        );
    }
    assert_eq!(
        b["editPermission"]["freezes"],
        json!([complet, verrou]),
        "{b}"
    );

    // Gel des montants de 1000 seul : aucun motif, montants refusés,
    // attributs permis ; un `PUT` de libellé passe.
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(ctx.s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    geler(&pool, ctx.s.accounts["3000"], None, None).await;
    geler(&pool, ctx.s.accounts["1000"], None, Some(borne())).await;
    let b = ctx.fiche(id).await;
    let montants = cause_gel(&ctx, "ACCOUNT_FROZEN_AMOUNTS", "1000");
    assert_eq!(b["modifiable"], true, "{b}");
    assert_eq!(b["modificationBlockedBy"], Value::Null, "{b}");
    assert_eq!(
        b["editPermission"],
        json!({
            "amounts": { "verdict": "refused", "cause": montants },
            "vatAttributes": permis,
            "otherAttributes": permis,
            "attachDocument": permis,
            "deleteDocument": permis,
            "freezes": [montants],
        }),
        "{b}"
    );
    let (s, put) = ctx
        .req(
            reqwest::Method::PUT,
            &format!("/api/v1/journal-entries/{id}"),
            Some(json!({
                "entryDate": sous_la_borne().to_string(),
                "journal": "Caisse",
                "description": "Libellé corrigé",
                "version": 1,
                "lines": [
                    { "accountId": ctx.s.accounts["1000"], "debit": "70.00", "credit": "0" },
                    { "accountId": ctx.s.accounts["3000"], "debit": "0", "credit": "70.00" },
                ]
            })),
        )
        .await;
    assert_eq!(s, 200, "{put}");
    assert!(
        put.get("editPermission").is_none(),
        "la réponse du PUT ne porte pas editPermission : {put}"
    );

    // La liste ne la porte pas non plus.
    let (s, liste) = ctx
        .req(reqwest::Method::GET, "/api/v1/journal-entries", None)
        .await;
    assert_eq!(s, 200, "{liste}");
    assert!(!liste.to_string().contains("editPermission"), "{liste}");
}

/// Exercice clos : `editPermission` nomme l'exercice dans `details` ; le motif
/// garde son code. Story 41-2 : joindre une pièce reste permis, l'effacer non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_exercice_clos_est_nomme(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = creer(&pool, &ctx, sous_la_borne()).await;
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(ctx.s.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let b = ctx.fiche(id).await;
    assert_eq!(b["modificationBlockedBy"], "FISCAL_YEAR_CLOSED", "{b}");
    let cause = json!({
        "code": "FISCAL_YEAR_CLOSED",
        "label": "Exercice CI 2020-2030",
        "details": { "fiscalYearName": "Exercice CI 2020-2030" },
    });
    assert_eq!(
        b["editPermission"]["amounts"],
        json!({ "verdict": "refused", "cause": cause }),
        "{b}"
    );
    assert_eq!(
        b["editPermission"]["otherAttributes"],
        json!({ "verdict": "needsAcknowledgement", "cause": cause }),
        "{b}"
    );
    // Story 41-2 — une pièce s'y joint, aucune ne s'y efface.
    assert_eq!(
        b["editPermission"]["attachDocument"],
        json!({ "verdict": "allowed", "cause": null }),
        "{b}"
    );
    assert_eq!(
        b["editPermission"]["deleteDocument"],
        json!({ "verdict": "refused", "cause": cause }),
        "{b}"
    );
}
