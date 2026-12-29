//! Story 84-2 (AC-7, AC-9, AC-10) — les refus d'un décompte de TVA déposé
//! traversent la frontière HTTP : `409 VAT_PERIOD_FILED` au `POST
//! /journal-entries` et au `PATCH …/line-attributes`, `409 VAT_RETURN_FROZEN`
//! au `PUT` et au `DELETE`, par session et par clé d'API `read-write` (aucun
//! accusé ne les lève) ; `409 VAT_RATE_FROZEN` sur `PUT` et `DELETE
//! /vat-rates/{id}` ; `editPermission` de `GET /journal-entries/{id}` avec
//! ses causes et leurs `details`.
//!
//! Les décomptes sont posés par le dépôt de 84-1 (aucune route de dépôt avant
//! 84-3a). Codes TVA hors champ (genre `outside`), créés par le test.
//! Pré-requis : MariaDB démarré.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};
use common::audit_traces::create_key_via_http;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, VatReturnKind, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::repositories::vat_returns as vr;
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;
use std::collections::HashMap;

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

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn instant() -> NaiveDateTime {
    d(2027, 1, 10).and_hms_opt(10, 0, 0).unwrap()
}

/// L'instantané (sans ligne) du premier trimestre 2026.
fn instantane_t1() -> InstantaneDecompte {
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2026,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(2026, 1, 1),
            au: d(2026, 3, 31),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes: Vec::new(),
        codes: HashMap::new(),
        taux: HashMap::new(),
        historique_des_taux: Vec::new(),
        aujourd_hui: d(2027, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0
}

/// Le décompte du T1 2026, déposé, qui compte l'écriture `entry_id` (ligne de
/// catégorie `normal` datée du 2026-02-10).
async fn deposer_t1(pool: &MySqlPool, s: &SeededCompany, entry_id: i64) -> VatReturnRecord {
    let ligne = LigneInstantanee {
        journal_entry_id: entry_id,
        journal_entry_line_id: 1,
        entry_number: 1,
        entry_date: d(2026, 2, 10),
        account_id: s.accounts["4000"],
        account_number: "4000".into(),
        vat_code_id: 1,
        vat_code: "X".into(),
        rate_category: Some("normal".into()),
        vat_role: VatLineRole::Base,
        line_amount: dec!(100),
        form_box: Some(400),
        rate: Some(dec!(8.1)),
        amount: dec!(0),
        base_amount: dec!(100),
    };
    let mut tx = pool.begin().await.unwrap();
    let v = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant(),
        VatReturnKind::Initial,
        None,
        &instantane_t1(),
        &[ligne],
    )
    .await
    .unwrap();
    vr::lock_for_filing_in_tx(&mut tx, s.company_id, v.id, v.version)
        .await
        .unwrap();
    let v = vr::mark_filed_in_tx(
        &mut tx,
        s.company_id,
        v.id,
        s.admin_user_id,
        instant(),
        None,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    v
}

async fn code_hors_champ(pool: &MySqlPool, s: &SeededCompany, nom: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, active) \
         VALUES (?, ?, 'Libellé', 'outside', 900, TRUE, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(s.company_id)
    .bind(nom)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn corps(ctx: &Ctx, date: &str, montant: &str, code: Option<i64>) -> Value {
    let vat = code.map(|c| json!({ "codeId": c, "role": "base", "group": 1 }));
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": "Écriture du décompte",
        "lines": [
            { "accountId": ctx.s.accounts["4000"], "debit": montant, "credit": "0", "vat": vat },
            { "accountId": ctx.s.accounts["1000"], "debit": "0", "credit": montant },
        ]
    })
}

#[track_caller]
fn assert_refus(status: u16, b: &Value, code: &str, v: &VatReturnRecord, attempted: Option<&str>) {
    assert_eq!(status, 409, "{b}");
    assert_eq!(b["error"]["code"], code, "{b}");
    let mut attendu = json!({
        "vatReturnId": v.id,
        "periodStart": "2026-01-01",
        "periodEnd": "2026-03-31",
    });
    if let Some(a) = attempted {
        attendu["attempted"] = json!(a);
    }
    assert_eq!(b["error"]["details"], attendu, "{b}");
    let message = b["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("01.01.2026") && message.contains("31.03.2026"),
        "le message dit la période en forme suisse : {b}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_du_journal_par_session_et_par_cle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (_, cle) = create_key_via_http(
        &ctx.client,
        &ctx.base_url,
        &ctx.admin,
        "Clé du décompte",
        "read-write",
    )
    .await;
    let x = code_hors_champ(&pool, &ctx.s, "X").await;
    // Une écriture codée, puis le dépôt qui la compte ; une écriture sans code
    // de la période.
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            "/api/v1/journal-entries",
            Some(corps(&ctx, "2026-02-10", "100.00", Some(x))),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let comptee = b["id"].as_i64().unwrap();
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::POST,
            "/api/v1/journal-entries",
            Some(corps(&ctx, "2026-02-11", "50.00", None)),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let sans = b["id"].as_i64().unwrap();
    let ligne_sans = b["lines"][0]["id"].as_i64().unwrap();
    let t1 = deposer_t1(&pool, &ctx.s, comptee).await;

    for jeton in [ctx.admin.as_str(), cle.as_str()] {
        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::POST,
                "/api/v1/journal-entries",
                Some(corps(&ctx, "2026-02-15", "10.00", Some(x))),
            )
            .await;
        assert_refus(s, &b, "VAT_PERIOD_FILED", &t1, Some("2026-02-15"));

        let mut put = corps(&ctx, "2026-02-10", "120.00", Some(x));
        put["version"] = json!(1);
        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::PUT,
                &format!("/api/v1/journal-entries/{comptee}"),
                Some(put),
            )
            .await;
        assert_refus(s, &b, "VAT_RETURN_FROZEN", &t1, None);

        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::DELETE,
                &format!("/api/v1/journal-entries/{comptee}"),
                None,
            )
            .await;
        assert_refus(s, &b, "VAT_RETURN_FROZEN", &t1, None);

        let (s, b) = ctx
            .req(
                jeton,
                reqwest::Method::PATCH,
                &format!("/api/v1/journal-entries/{sans}/line-attributes"),
                Some(json!({
                    "version": 1,
                    "lines": [ { "lineId": ligne_sans, "vat": { "codeId": x, "role": "base", "group": 1 } } ]
                })),
            )
            .await;
        assert_refus(s, &b, "VAT_PERIOD_FILED", &t1, Some("2026-02-11"));
    }

    // Une écriture sans code de la période se crée.
    let (s, b) = ctx
        .req(
            &cle,
            reqwest::Method::POST,
            "/api/v1/journal-entries",
            Some(corps(&ctx, "2026-02-15", "10.00", None)),
        )
        .await;
    assert_eq!(s, 201, "{b}");

    // La fiche : `editPermission` dit la cause, *Modifier* reste offert.
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::GET,
            &format!("/api/v1/journal-entries/{comptee}"),
            None,
        )
        .await;
    assert_eq!(s, 200, "{b}");
    let p = &b["editPermission"];
    assert_eq!(p["amounts"]["verdict"], "refused", "{p}");
    assert_eq!(p["amounts"]["cause"]["code"], "VAT_RETURN_FROZEN", "{p}");
    assert_eq!(p["amounts"]["cause"]["label"], Value::Null, "{p}");
    assert_eq!(
        p["amounts"]["cause"]["details"],
        json!({ "vatReturnId": t1.id, "periodStart": "2026-01-01", "periodEnd": "2026-03-31" }),
        "{p}"
    );
    assert_eq!(p["vatAttributes"]["verdict"], "refused", "{p}");
    assert_eq!(p["otherAttributes"]["verdict"], "allowed", "{p}");
    let codes: Vec<&str> = p["freezes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, vec!["VAT_RETURN_FROZEN", "VAT_PERIOD_FILED"], "{p}");
    assert_eq!(b["modifiable"], true, "{b}");

    // L'écriture sans code : montants permis, TVA refusée par la période.
    let (_, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::GET,
            &format!("/api/v1/journal-entries/{sans}"),
            None,
        )
        .await;
    let p = &b["editPermission"];
    assert_eq!(p["amounts"]["verdict"], "allowed", "{p}");
    assert_eq!(
        p["vatAttributes"]["cause"]["code"], "VAT_PERIOD_FILED",
        "{p}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_taux_figes_par_http(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t1 = deposer_t1(&pool, &ctx.s, 999).await;
    let (id, version, label): (i64, i32, String) = sqlx::query_as(
        "SELECT id, version, label FROM vat_rates WHERE company_id = ? AND category = 'normal' \
         AND jurisdiction = 'CH'",
    )
    .bind(ctx.s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let attendu = json!({
        "vatRateId": id,
        "vatReturnId": t1.id,
        "periodStart": "2026-01-01",
        "periodEnd": "2026-03-31",
        "entryDate": "2026-02-10",
    });
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::PUT,
            &format!("/api/v1/vat-rates/{id}"),
            Some(json!({ "label": label, "validTo": "2026-02-01", "active": true, "version": version })),
        )
        .await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "VAT_RATE_FROZEN", "{b}");
    assert_eq!(b["error"]["details"], attendu, "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("10.02.2026"),
        "{b}"
    );
    let (s, b) = ctx
        .req(
            &ctx.admin,
            reqwest::Method::DELETE,
            &format!("/api/v1/vat-rates/{id}"),
            Some(json!({ "version": version })),
        )
        .await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "VAT_RATE_FROZEN", "{b}");
}
