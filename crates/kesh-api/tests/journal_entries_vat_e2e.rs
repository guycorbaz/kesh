//! Story tva1-4b (AC-1, AC-3, AC-4, AC-5) — les contrôles de fond d'une
//! écriture codée et la proposition d'un code, **par HTTP** :
//!
//! - `POST` / `PUT /journal-entries` : les dix refus `VAT_*` (`details.line`,
//!   `group`, `reason`), leur ordre, le réglage de la date (non assujettie hors
//!   inscription, année non réglée, effective, TDFN), l'isolation entre
//!   sociétés, l'exception du rang 2 au `PUT` ; une écriture sans TVA inchangée
//!   (JSON, audit) ; la contre-passation exemptée ;
//! - les avertissements base × taux (`warnings`, omis sans avertissement ;
//!   `vatWarnings` à la racine de l'audit), le taux de la date, la part
//!   déductible, la TVA oubliée, le `PUT` no-op ;
//! - `GET /vat-codes/proposal` : défaut, équivalent, hors assujettissement,
//!   `404`, `400` nommant le paramètre.
//!
//! Fixtures fictives.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::{ApiKeyScope, NewApiKey, NewUser, Role, VatRegistrationFields};
use kesh_db::repositories::{api_keys, journal_entries, users, vat_settings};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";

struct Ctx {
    seeded: SeededCompany,
    base_url: String,
    client: reqwest::Client,
    admin: String,
    /// Compte de TVA due (rôle `VatPayable`).
    tva_due: i64,
    /// Compte d'impôt préalable (rôle `VatRecoverable`).
    impot_prealable: i64,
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

async fn compte_tva(pool: &MySqlPool, company_id: i64, numero: &str, typ: &str, role: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role) \
         VALUES (?, ?, 'Compte de TVA', ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(typ)
    .bind(role)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    // Le semis pose déjà ses taux avec leur catégorie (81-1d) ; cette mise à
    // jour, sans effet aujourd'hui, garde le 8,1 (dès 2024) en `normal`.
    sqlx::query(
        "UPDATE vat_rates SET category = 'normal' \
         WHERE company_id = ? AND label = 'product-vat-normal'",
    )
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .expect("catégorie du taux normal");
    let tva_due = compte_tva(pool, seeded.company_id, "2200", "Liability", "VatPayable").await;
    let impot_prealable =
        compte_tva(pool, seeded.company_id, "1170", "Asset", "VatRecoverable").await;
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
    let resp = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let admin = body["accessToken"].as_str().expect("jeton").to_string();
    Ctx {
        seeded,
        base_url,
        client,
        admin,
        tva_due,
        impot_prealable,
    }
}

async fn envoyer(
    c: &Ctx,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    envoyer_avec(c, &c.admin, methode, chemin, corps).await
}

/// Comme [`envoyer`], avec un autre jeton (rôle lecteur, clé d'API).
async fn envoyer_avec(
    c: &Ctx,
    jeton: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut req = c
        .client
        .request(methode, format!("{}{chemin}", c.base_url))
        .bearer_auth(jeton);
    if let Some(b) = corps {
        req = req.json(&b);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    let body = if text.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    };
    (status, body)
}

async fn post(c: &Ctx, corps: Value) -> (u16, Value) {
    envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(corps),
    )
    .await
}

async fn put(c: &Ctx, id: i64, corps: Value) -> (u16, Value) {
    envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{id}"),
        Some(corps),
    )
    .await
}

async fn get(c: &Ctx, chemin: &str) -> (u16, Value) {
    envoyer(c, reqwest::Method::GET, chemin, None).await
}

fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un code TVA de la société ; rend son identifiant.
async fn code(
    pool: &MySqlPool,
    company_id: i64,
    code: &str,
    kind: &str,
    categorie: Option<&str>,
    (eff, tdfn): (bool, bool),
    deductible: &str,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, deductible_pct) VALUES (?, ?, 'Libellé', ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .bind(kind)
    .bind(categorie)
    .bind(eff)
    .bind(tdfn)
    .bind(deductible)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn vente(pool: &MySqlPool, c: &Ctx) -> i64 {
    code(
        pool,
        c.seeded.company_id,
        "V81",
        "sale",
        Some("normal"),
        (true, false),
        "100",
    )
    .await
}

/// Inscrit la société de `du` à `au` (inclus ; `None` = en cours) et règle les
/// années données, par le dépôt de tva1-3.
async fn inscrire(
    pool: &MySqlPool,
    company_id: i64,
    du: NaiveDate,
    au: Option<NaiveDate>,
    annees: &[(i32, VatMethod)],
) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: du,
            registered_to: au,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    for (year, method) in annees {
        let periodicity = if *method == VatMethod::Effective {
            VatPeriodicity::Quarterly
        } else {
            VatPeriodicity::HalfYearly
        };
        vat_settings::create_year_in_tx(
            &mut tx,
            company_id,
            &ReglageAnnee {
                year: *year,
                method: *method,
                periodicity,
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

/// Inscrit la société dès `du`, sans fin, et règle les années données.
async fn assujettir(pool: &MySqlPool, company_id: i64, du: NaiveDate, annees: &[(i32, VatMethod)]) {
    inscrire(pool, company_id, du, None, annees).await;
}

/// Inscrite dès 2021 ; seule 2026 est réglée (effective) : 2020 est hors
/// inscription, 2025 inscrite mais non réglée.
async fn effective_2026(pool: &MySqlPool, c: &Ctx) {
    assujettir(
        pool,
        c.seeded.company_id,
        d(2021, 1, 1),
        &[(2026, VatMethod::Effective)],
    )
    .await;
}

fn vat(code_id: i64, role: &str, group: i64) -> Value {
    json!({ "codeId": code_id, "role": role, "group": group })
}

/// Une vente de 100 : débiteur 1100, produit 3000 (base), TVA due (tax).
fn vente_100(c: &Ctx, date: &str, x: i64, tva: &str) -> Value {
    let a = &c.seeded.accounts;
    let total = (rust_decimal::Decimal::ONE_HUNDRED
        + tva.parse::<rust_decimal::Decimal>().unwrap())
    .to_string();
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("vente {date} {tva}"),
        "lines": [
            { "accountId": a["1100"], "debit": total, "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(x, "base", 1) },
            { "accountId": c.tva_due, "debit": "0", "credit": tva, "vat": vat(x, "tax", 1) },
        ],
    })
}

async fn audit(pool: &MySqlPool, action: &str, entity_id: i64) -> Value {
    let s: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = ? AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .bind(entity_id)
    .fetch_one(pool)
    .await
    .unwrap();
    serde_json::from_str(&s).unwrap()
}

async fn compte_audits(pool: &MySqlPool, action: &str, entity_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = ? AND entity_id = ?")
        .bind(action)
        .bind(entity_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn refus(s: u16, b: &Value, code: &str, line: i64) {
    assert_eq!((s, code_erreur(b)), (400, code), "{b}");
    assert_eq!(b["error"]["details"]["line"], line, "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains(&line.to_string()),
        "le message nomme la ligne : {b}"
    );
}

// ---------------------------------------------------------------------------
// Une écriture sans TVA ne change pas (AC-4)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_sans_tva_ne_change_pas(pool: MySqlPool) {
    let c = setup(&pool).await;
    // Aucun réglage TVA : une écriture codée serait refusée (rang 3) ; une
    // écriture sans TVA passe comme avant, sans `warnings` ni `vatWarnings`.
    let a = &c.seeded.accounts;
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-02", "journal": "OD", "description": "sans",
                "lines": [
                    { "accountId": a["1100"], "debit": "10.00", "credit": "0" },
                    { "accountId": a["3000"], "debit": "0", "credit": "10.00" } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    let mut cles: Vec<&String> = e.as_object().unwrap().keys().collect();
    cles.sort();
    assert_eq!(
        cles,
        vec![
            "companyId",
            "createdAt",
            "description",
            "entryDate",
            "entryNumber",
            "fiscalYearId",
            "id",
            "journal",
            "lines",
            "reversesEntryId",
            "updatedAt",
            "version"
        ],
        "{e}"
    );
    let id = e["id"].as_i64().unwrap();
    // Revue de code P1, L-5 : outre ses clés (ci-dessus), chaque valeur de la
    // réponse est **identique** à celle de la lecture (`GET`, chemin que cette
    // story ne touche pas, qui porte en plus les drapeaux de modification), et
    // l'audit égale l'instantané de l'écriture tel qu'il s'écrivait avant elle
    // (en-tête et lignes, sans `vatWarnings`).
    let comme_la_lecture = |x: &Value, relue: &Value, quoi: &str| {
        for (k, v) in x.as_object().unwrap() {
            assert_eq!(v, &relue[k], "{quoi} : clé {k}");
        }
    };
    let (s, relue) = get(&c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{relue}");
    comme_la_lecture(&e, &relue, "réponse du POST");
    let instantane = |x: &Value| {
        json!({
            "id": x["id"], "entryNumber": x["entryNumber"], "entryDate": x["entryDate"],
            "journal": x["journal"], "description": x["description"], "version": x["version"],
            "lines": x["lines"].as_array().unwrap().iter().map(|l| json!({
                "lineOrder": l["lineOrder"], "accountId": l["accountId"],
                "debit": l["debit"], "credit": l["credit"], "projectId": l["projectId"],
            })).collect::<Vec<_>>(),
        })
    };
    let details = audit(&pool, "journal_entry.created", id).await;
    assert_eq!(details, instantane(&e), "audit de la création");

    // PUT sans TVA : 200, ni `warnings` ni `vatWarnings`.
    let mut corps = json!({ "entryDate": "2026-03-02", "journal": "OD", "description": "sans 2",
        "lines": [
            { "accountId": a["1100"], "debit": "10.00", "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": "10.00" } ] });
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, id, corps).await;
    assert_eq!(s, 200, "{m}");
    let mut cles_put: Vec<&String> = m.as_object().unwrap().keys().collect();
    cles_put.sort();
    assert_eq!(cles_put, cles, "{m}");
    let (s, relue) = get(&c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{relue}");
    comme_la_lecture(&m, &relue, "réponse du PUT");
    let details = audit(&pool, "journal_entry.updated", id).await;
    assert_eq!(
        details,
        json!({ "before": instantane(&e), "after": instantane(&m) }),
        "audit de la modification"
    );
}

// ---------------------------------------------------------------------------
// Les dix refus (AC-4)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_dix_refus_au_post(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    effective_2026(&pool, &c).await;
    let a = c.seeded.accounts.clone();
    let x = vente(&pool, &c).await;

    // Rang 1 : code inconnu.
    let (s, b) = post(&c, vente_100(&c, "2026-03-02", x + 1000, "8.10")).await;
    refus(s, &b, "VAT_CODE_NOT_FOUND", 2);

    // Rang 2 : code inactif.
    let inactif = code(
        &pool,
        cid,
        "INA",
        "sale",
        Some("normal"),
        (true, false),
        "100",
    )
    .await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(inactif)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = post(&c, vente_100(&c, "2026-03-02", inactif, "8.10")).await;
    refus(s, &b, "VAT_CODE_INACTIVE", 2);

    // Rang 3 : hors assujettissement (avant l'inscription).
    let (s, b) = post(&c, vente_100(&c, "2020-06-03", x, "8.10")).await;
    refus(s, &b, "VAT_CODE_NOT_REGISTERED", 2);
    assert_eq!(b["error"]["details"]["reason"], "not_registered", "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("assujettie"),
        "{b}"
    );
    // … et année non réglée (2025 : inscrite, non réglée) : autre motif.
    let (s, b) = post(&c, vente_100(&c, "2025-06-03", x, "8.10")).await;
    refus(s, &b, "VAT_CODE_NOT_REGISTERED", 2);
    assert_eq!(b["error"]["details"]["reason"], "year_not_set", "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Paramètres"),
        "{b}"
    );

    // Rang 4 : code non valide pour la méthode (TDFN seule).
    let tdfn = code(
        &pool,
        cid,
        "TD",
        "sale",
        Some("normal"),
        (false, true),
        "100",
    )
    .await;
    let (s, b) = post(&c, vente_100(&c, "2026-03-02", tdfn, "8.10")).await;
    refus(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD", 2);

    // Rang 6 : ligne de TVA hors compte de TVA.
    let mut e = vente_100(&c, "2026-03-02", x, "8.10");
    e["lines"][2]["accountId"] = json!(a["2000"]);
    let (s, b) = post(&c, e).await;
    refus(s, &b, "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT", 3);

    // Rang 7 : ligne de base sur un compte de TVA.
    let mut e = vente_100(&c, "2026-03-02", x, "8.10");
    e["lines"][1]["accountId"] = json!(c.impot_prealable);
    let (s, b) = post(&c, e).await;
    refus(s, &b, "VAT_BASE_LINE_ON_VAT_ACCOUNT", 2);

    // Rang 8 : code de vente au débit d'une charge.
    let (s, b) = post(
        &c,
        json!({ "entryDate": "2026-03-02", "journal": "OD", "description": "r8",
            "lines": [
                { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(x, "base", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "100.00" } ] }),
    )
    .await;
    refus(s, &b, "VAT_SALE_CODE_ON_EXPENSE_DEBIT", 1);

    // Rang 9 : deux codes dans un groupe.
    let y = code(
        &pool,
        cid,
        "V82",
        "sale",
        Some("normal"),
        (true, false),
        "100",
    )
    .await;
    let mut e = vente_100(&c, "2026-03-02", x, "8.10");
    e["lines"][2]["vat"] = vat(y, "tax", 1);
    let (s, b) = post(&c, e).await;
    refus(s, &b, "VAT_GROUP_MIXED_CODES", 2);
    assert_eq!(b["error"]["details"]["group"], 1, "{b}");

    // Rang 10 : ligne de TVA sans base dans un groupe sans ligne de base.
    let mut e = vente_100(&c, "2026-03-02", x, "8.10");
    e["lines"][1].as_object_mut().unwrap().remove("vat");
    let (s, b) = post(&c, e).await;
    refus(s, &b, "VAT_TAX_LINE_WITHOUT_BASE", 3);
    assert_eq!(b["error"]["details"]["group"], 1, "{b}");

    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "rien n'est écrit en cas de refus");
}

/// Rang 5 et statut TDFN : une ligne de TVA est refusée ; une ligne de base
/// d'un code valide en TDFN passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn en_tdfn_la_ligne_de_tva_est_refusee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(&pool, cid, d(2020, 1, 1), &[(2026, VatMethod::NetTaxRate)]).await;
    let t = code(
        &pool,
        cid,
        "TD",
        "sale",
        Some("normal"),
        (true, true),
        "100",
    )
    .await;
    let (s, b) = post(&c, vente_100(&c, "2026-03-02", t, "8.10")).await;
    refus(s, &b, "VAT_TAX_LINE_NOT_ALLOWED", 3);
    let a = &c.seeded.accounts;
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-02", "journal": "OD", "description": "tdfn",
            "lines": [
                { "accountId": a["1100"], "debit": "108.10", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "108.10", "vat": vat(t, "base", 1) } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    // Aucune TVA oubliée en TDFN (pas de `VAT_AMOUNT_DEVIATION`). Story 86-9
    // (R-10) : le code de ce montage, une vente valide en TDFN sans activité que
    // l'API n'admet plus à la création (86-1b), est averti dès la saisie, le
    // formulaire ne le comptant pas.
    assert_eq!(
        e["warnings"],
        json!([{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": 2, "group": 1, "year": 2026,
                 "method": "net_tax_rate", "reason": "sale_without_activity",
                 "variant": "taxable" }]),
        "{e}"
    );
}

// ---------------------------------------------------------------------------
// Story 81-1c (AC-7) — le contrôle des lignes de TVA par juridiction
// ---------------------------------------------------------------------------

/// Un code de vente d'une autre juridiction (`DE`, fixture : aucun code étranger
/// ne se crée par l'API), valide pour les trois méthodes, et le taux `normal`
/// `DE` à 19 % ; rend l'identifiant du code.
async fn vente_de(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'DE', 'VDE', 'Vente DE', 'sale', 'normal', TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une vente de 100 au code `x`, la ligne de TVA de `tva` sur le compte `compte`.
fn vente_100_sur(c: &Ctx, date: &str, x: i64, tva: &str, compte: i64) -> Value {
    let mut e = vente_100(c, date, x, tva);
    e["lines"][2]["accountId"] = json!(compte);
    e
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ligne_de_tva_etrangere_par_juridiction(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    let x = vente_de(&pool, cid).await;
    let due_de = compte_tva(&pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let rec_de = compte_tva(&pool, cid, "1175", "Asset", "ForeignVatRecoverable").await;

    // Société non assujettie en Suisse : la ligne DE est acceptée (rang 3 muet).
    let (s, e) = post(&c, vente_100_sur(&c, "2025-03-02", x, "19.00", due_de)).await;
    assert_eq!(s, 201, "{e}");
    assert!(e.get("warnings").is_none(), "{e}");

    // Effective : accepté ; l'avertissement se lit au taux DE (19 %), non au taux suisse.
    effective_2026(&pool, &c).await;
    let (s, e) = post(&c, vente_100_sur(&c, "2026-03-02", x, "19.00", due_de)).await;
    assert_eq!(s, 201, "{e}");
    assert!(e.get("warnings").is_none(), "{e}");
    let (s, e) = post(&c, vente_100_sur(&c, "2026-03-03", x, "8.10", due_de)).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(e["warnings"][0]["code"], "VAT_AMOUNT_DEVIATION", "{e}");
    assert_eq!(e["warnings"][0]["expected"], "19.00", "{e}");

    // TVA DE sur un compte de TVA suisse : rang 6 bis.
    let (s, b) = post(&c, vente_100_sur(&c, "2026-03-04", x, "19.00", c.tva_due)).await;
    refus(s, &b, "VAT_TAX_LINE_JURISDICTION_MISMATCH", 3);
    // TVA CH sur un compte de TVA étrangère : rang 6 bis.
    let v = vente(&pool, &c).await;
    let (s, b) = post(&c, vente_100_sur(&c, "2026-03-05", v, "8.10", rec_de)).await;
    refus(s, &b, "VAT_TAX_LINE_JURISDICTION_MISMATCH", 3);
    // TVA DE sur un compte de charge : rang 6.
    let charge = c.seeded.accounts["4000"];
    let (s, b) = post(&c, vente_100_sur(&c, "2026-03-06", x, "19.00", charge)).await;
    refus(s, &b, "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT", 3);
    // Base DE sur un compte de TVA étrangère : rang 7.
    let mut e = vente_100_sur(&c, "2026-03-07", x, "19.00", due_de);
    e["lines"][1]["accountId"] = json!(due_de);
    let (s, b) = post(&c, e).await;
    refus(s, &b, "VAT_BASE_LINE_ON_VAT_ACCOUNT", 2);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn en_tdfn_la_ligne_de_tva_etrangere_est_admise(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(&pool, cid, d(2020, 1, 1), &[(2026, VatMethod::NetTaxRate)]).await;
    let x = vente_de(&pool, cid).await;
    let due_de = compte_tva(&pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let (s, e) = post(&c, vente_100_sur(&c, "2026-03-02", x, "19.00", due_de)).await;
    assert_eq!(s, 201, "{e}");
    // La ligne de TVA d'un code CH reste refusée en TDFN.
    let t = code(
        &pool,
        cid,
        "TD",
        "sale",
        Some("normal"),
        (true, true),
        "100",
    )
    .await;
    let (s, b) = post(&c, vente_100(&c, "2026-03-03", t, "8.10")).await;
    refus(s, &b, "VAT_TAX_LINE_NOT_ALLOWED", 3);
}

/// L'ordre : deux refus sur une écriture, le premier (ligne par ligne) rendu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_premier_refus_est_rendu(pool: MySqlPool) {
    let c = setup(&pool).await;
    effective_2026(&pool, &c).await;
    let x = vente(&pool, &c).await;
    // Ligne 2 : base sur un compte de TVA (rang 7) ; ligne 3 : code inconnu
    // (rang 1). La ligne 2 parle d'abord.
    let mut e = vente_100(&c, "2026-03-02", x, "8.10");
    e["lines"][1]["accountId"] = json!(c.impot_prealable);
    e["lines"][2]["vat"] = vat(x + 1000, "tax", 1);
    let (s, b) = post(&c, e).await;
    refus(s, &b, "VAT_BASE_LINE_ON_VAT_ACCOUNT", 2);
}

/// Isolation : le code d'une autre société est inconnu (rang 1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_code_d_une_autre_societe_est_inconnu(pool: MySqlPool) {
    let c = setup(&pool).await;
    effective_2026(&pool, &c).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger = code(
        &pool,
        autre,
        "V81",
        "sale",
        Some("normal"),
        (true, false),
        "100",
    )
    .await;
    let (s, b) = post(&c, vente_100(&c, "2026-03-02", etranger, "8.10")).await;
    refus(s, &b, "VAT_CODE_NOT_FOUND", 2);
    // Et la proposition sur un compte d'une autre société : 404.
    let compte_etranger: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3000', 'Ventes', 'Revenue') RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (s, _) = get(
        &c,
        &format!("/api/v1/vat-codes/proposal?accountId={compte_etranger}&date=2026-03-02"),
    )
    .await;
    assert_eq!(s, 404);
}

/// Au `PUT` : un code devenu inactif mais déjà porté est admis (rang 2) ; un
/// code devenu non valide pour la méthode est refusé (rang 4), même si seule la
/// description change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn au_put_le_code_deja_porte(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    effective_2026(&pool, &c).await;
    let x = vente(&pool, &c).await;
    let (s, e) = post(&c, vente_100(&c, "2026-03-02", x, "8.10")).await;
    assert_eq!(s, 201, "{e}");
    let id = e["id"].as_i64().unwrap();
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(x)
        .execute(&pool)
        .await
        .unwrap();
    let mut corps = vente_100(&c, "2026-03-02", x, "8.10");
    corps["description"] = json!("renommée");
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, id, corps).await;
    assert_eq!(s, 200, "{m}");

    // Un AUTRE code inactif, ajouté au PUT : refusé.
    let y = code(
        &pool,
        cid,
        "V82",
        "sale",
        Some("normal"),
        (true, false),
        "100",
    )
    .await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(y)
        .execute(&pool)
        .await
        .unwrap();
    let mut corps = vente_100(&c, "2026-03-02", y, "8.10");
    corps["version"] = m["version"].clone();
    let (s, b) = put(&c, id, corps).await;
    refus(s, &b, "VAT_CODE_INACTIVE", 2);

    // Le code porté devient non valide en effective : refusé au rang 4.
    sqlx::query(
        "UPDATE vat_codes SET active = TRUE, valid_effective = FALSE, valid_net_tax_rate = TRUE \
         WHERE id = ?",
    )
    .bind(x)
    .execute(&pool)
    .await
    .unwrap();
    let mut corps = vente_100(&c, "2026-03-02", x, "8.10");
    corps["description"] = json!("encore");
    corps["version"] = m["version"].clone();
    let (s, b) = put(&c, id, corps).await;
    refus(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD", 2);
}

/// La contre-passation recopie les attributs sans contrôle ni avertissement
/// (C-4-10), même à une date non assujettie.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_contre_passation_n_est_pas_controlee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    // Assujettie du 2026-01-01 au 2026-06-30 seulement.
    inscrire(
        &pool,
        cid,
        d(2026, 1, 1),
        Some(d(2026, 6, 30)),
        &[(2026, VatMethod::Effective)],
    )
    .await;
    let x = vente(&pool, &c).await;
    // Écart de deux centimes : l'origine porte un avertissement.
    let (s, e) = post(&c, vente_100(&c, "2026-03-02", x, "8.12")).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(e["warnings"].as_array().map(Vec::len), Some(1), "{e}");
    let id = e["id"].as_i64().unwrap();
    let inverse = journal_entries::reverse(
        &pool,
        cid,
        id,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2026, 9, 1),
    )
    .await
    .expect("contre-passation à une date non assujettie");
    assert!(inverse.vat_warnings.is_empty());
    assert!(inverse.lines.iter().any(|l| l.vat_code_id == Some(x)));
    let details = audit(&pool, "journal_entry.created", inverse.entry.id).await;
    assert!(details.get("vatWarnings").is_none(), "{details}");
}

// ---------------------------------------------------------------------------
// Avertissements base × taux (AC-5)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_avertissements_base_fois_taux(pool: MySqlPool) {
    let c = setup(&pool).await;
    effective_2026(&pool, &c).await;
    let x = vente(&pool, &c).await;

    // Exacte, puis à un centime : pas d'avertissement, `warnings` omis.
    for tva in ["8.10", "8.11"] {
        let (s, e) = post(&c, vente_100(&c, "2026-03-02", x, tva)).await;
        assert_eq!(s, 201, "{e}");
        assert!(e.get("warnings").is_none(), "{tva} : {e}");
        let details = audit(&pool, "journal_entry.created", e["id"].as_i64().unwrap()).await;
        assert!(details.get("vatWarnings").is_none(), "{details}");
    }
    // À deux centimes : avertissement, en réponse et à la racine de l'audit.
    let (s, e) = post(&c, vente_100(&c, "2026-03-03", x, "8.12")).await;
    assert_eq!(s, 201, "{e}");
    let attendu = json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": 3, "group": 1,
                           "expected": "8.10", "found": "8.12" }]);
    assert_eq!(e["warnings"], attendu, "{e}");
    let details = audit(&pool, "journal_entry.created", e["id"].as_i64().unwrap()).await;
    assert_eq!(details["vatWarnings"], attendu, "{details}");
    assert!(
        details.get("lines").is_some(),
        "l'instantané reste : {details}"
    );

    // Deux bases dans un groupe : tolérance de deux centimes.
    let a = &c.seeded.accounts;
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-04", "journal": "OD", "description": "deux bases",
            "lines": [
                { "accountId": a["1100"], "debit": "108.12", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "60.00", "vat": vat(x, "base", 1) },
                { "accountId": a["3000"], "debit": "0", "credit": "40.00", "vat": vat(x, "base", 1) },
                { "accountId": c.tva_due, "debit": "0", "credit": "8.12", "vat": vat(x, "tax", 1) } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    assert!(e.get("warnings").is_none(), "{e}");

    // `baseAmount` : la ligne de TVA se compare à sa base déclarée.
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-05", "journal": "OD", "description": "base déclarée",
            "lines": [
                { "accountId": a["1100"], "debit": "16.25", "credit": "0" },
                { "accountId": c.tva_due, "debit": "0", "credit": "16.25",
                  "vat": { "codeId": x, "role": "tax", "group": 2, "baseAmount": "200" } } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(
        e["warnings"],
        json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 2,
                 "expected": "16.20", "found": "16.25" }]),
        "{e}"
    );

    // Groupe imposable sans ligne de TVA, en effective : la TVA oubliée.
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-06", "journal": "OD", "description": "oubliée",
            "lines": [
                { "accountId": a["1100"], "debit": "100.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(x, "base", 3) } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(
        e["warnings"],
        json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 3,
                 "expected": "8.10", "found": "0.00" }]),
        "{e}"
    );
}

/// Le taux de la date : 7,7 en 2023, 8,1 en 2024 ; une catégorie sans taux à
/// la date avertit sans refuser.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_taux_de_la_date_et_la_categorie_sans_taux(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(
        &pool,
        cid,
        d(2020, 1, 1),
        &[(2023, VatMethod::Effective), (2024, VatMethod::Effective)],
    )
    .await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'normal', 'Normal 2018', 7.70, '2018-01-01', '2024-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let x = vente(&pool, &c).await;
    let (s, e) = post(&c, vente_100(&c, "2023-05-02", x, "7.70")).await;
    assert_eq!(s, 201, "{e}");
    assert!(e.get("warnings").is_none(), "7,7 en 2023 : {e}");
    let (s, e) = post(&c, vente_100(&c, "2024-05-02", x, "7.70")).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(e["warnings"][0]["expected"], "8.10", "8,1 en 2024 : {e}");

    let sans = code(
        &pool,
        cid,
        "SANS",
        "sale",
        Some("inexistante"),
        (true, false),
        "100",
    )
    .await;
    let (s, e) = post(&c, vente_100(&c, "2024-05-03", sans, "8.10")).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(
        e["warnings"],
        json!([{ "code": "VAT_RATE_MISSING_AT_DATE", "line": 3, "group": 1,
                 "category": "inexistante" }]),
        "{e}"
    );
}

/// La part non déductible : la ligne d'impôt préalable porte la part
/// déductible ; la part non déductible est une ligne ordinaire sur la charge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_part_deductible_a_cinquante_pour_cent(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    effective_2026(&pool, &c).await;
    let achat = code(
        &pool,
        cid,
        "A50",
        "purchase",
        Some("normal"),
        (true, false),
        "50",
    )
    .await;
    let a = &c.seeded.accounts;
    // Scindée : impôt préalable 4.05 (déductible), charge 4.05 (non déductible,
    // ligne ordinaire sans code).
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-04-01", "journal": "OD", "description": "achat scindé",
            "lines": [
                { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(achat, "base", 1) },
                { "accountId": c.impot_prealable, "debit": "4.05", "credit": "0", "vat": vat(achat, "tax", 1) },
                { "accountId": a["4000"], "debit": "4.05", "credit": "0" },
                { "accountId": a["1100"], "debit": "0", "credit": "108.10" } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    assert!(e.get("warnings").is_none(), "{e}");
    // Non scindée : toute la TVA en impôt préalable, avertie.
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-04-02", "journal": "OD", "description": "achat entier",
            "lines": [
                { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(achat, "base", 1) },
                { "accountId": c.impot_prealable, "debit": "8.10", "credit": "0", "vat": vat(achat, "tax", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "108.10" } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(e["warnings"][0]["expected"], "4.05", "{e}");
    assert_eq!(e["warnings"][0]["found"], "8.10", "{e}");
}

/// Impôt sur les acquisitions (revue de code P1, M1, C-4b-rp1-1) : la TVA due
/// et l'impôt préalable, de sens opposés dans le même groupe, se comparent
/// chacun de son côté ; une acquisition juste n'est pas avertie.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_se_compare_cote_par_cote(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    effective_2026(&pool, &c).await;
    let entiere = code(
        &pool,
        cid,
        "AQ100",
        "acquisition",
        Some("normal"),
        (true, false),
        "100",
    )
    .await;
    let moitie = code(
        &pool,
        cid,
        "AQ50",
        "acquisition",
        Some("normal"),
        (true, false),
        "50",
    )
    .await;
    let a = &c.seeded.accounts;
    let ecriture = |date: &str, x: i64, prealable: &str| {
        let dette = rust_decimal::Decimal::ONE_HUNDRED
            + prealable.parse::<rust_decimal::Decimal>().unwrap()
            - rust_decimal::Decimal::new(810, 2);
        json!({ "entryDate": date, "journal": "OD", "description": format!("acquisition {date}"),
            "lines": [
                { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(x, "base", 1) },
                { "accountId": c.impot_prealable, "debit": prealable, "credit": "0", "vat": vat(x, "tax", 1) },
                { "accountId": c.tva_due, "debit": "0", "credit": "8.10", "vat": vat(x, "tax", 1) },
                { "accountId": a["2000"], "debit": "0", "credit": dette.to_string() } ] })
    };
    for (date, x, prealable) in [
        ("2026-04-03", entiere, "8.10"),
        ("2026-04-04", moitie, "4.05"),
    ] {
        let (s, e) = post(&c, ecriture(date, x, prealable)).await;
        assert_eq!(s, 201, "{e}");
        assert!(e.get("warnings").is_none(), "acquisition juste : {e}");
    }
    // Part de 50 % mais impôt préalable entier : seule la ligne d'impôt
    // préalable est avertie.
    let (s, e) = post(&c, ecriture("2026-04-05", moitie, "8.10")).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(
        e["warnings"],
        json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 1,
                 "expected": "4.05", "found": "8.10" }]),
        "{e}"
    );
}

/// Un `PUT` no-op rend les avertissements calculés, sans entrée d'audit ; un
/// `PUT` qui écrit les porte à la racine de `{ before, after }`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_put_rend_les_avertissements(pool: MySqlPool) {
    let c = setup(&pool).await;
    effective_2026(&pool, &c).await;
    let x = vente(&pool, &c).await;
    let (s, e) = post(&c, vente_100(&c, "2026-03-02", x, "8.12")).await;
    assert_eq!(s, 201, "{e}");
    let id = e["id"].as_i64().unwrap();
    let mut corps = vente_100(&c, "2026-03-02", x, "8.12");
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, id, corps).await;
    assert_eq!(s, 200, "{m}");
    assert_eq!(m["version"], e["version"], "no-op : {m}");
    assert_eq!(m["warnings"][0]["code"], "VAT_AMOUNT_DEVIATION", "{m}");
    assert_eq!(compte_audits(&pool, "journal_entry.updated", id).await, 0);

    let mut corps = vente_100(&c, "2026-03-02", x, "8.12");
    corps["description"] = json!("modifiée");
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, id, corps).await;
    assert_eq!(s, 200, "{m}");
    assert_eq!(m["warnings"][0]["found"], "8.12", "{m}");
    let details = audit(&pool, "journal_entry.updated", id).await;
    assert_eq!(details["vatWarnings"], m["warnings"], "{details}");
    assert!(details.get("before").is_some() && details.get("after").is_some());
}

// ---------------------------------------------------------------------------
// Proposition (AC-3)
// ---------------------------------------------------------------------------

async fn defaut(pool: &MySqlPool, account_id: i64, code_id: i64) {
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code_id)
        .bind(account_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Deux jetons de lecture de la société : celui d'un utilisateur en rôle
/// Consultation (connecté par l'API) et une clé d'API de portée `read`.
async fn jetons_de_lecture(pool: &MySqlPool, c: &Ctx) -> [String; 2] {
    users::create(
        pool,
        NewUser {
            username: "lecteur".into(),
            password_hash: hash_password("lecteur-mot-de-passe").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: c.seeded.company_id,
            email: None,
        },
    )
    .await
    .unwrap();
    let corps: Value = c
        .client
        .post(format!("{}/api/v1/auth/login", c.base_url))
        .json(&json!({ "username": "lecteur", "password": "lecteur-mot-de-passe" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let lecteur = corps["accessToken"]
        .as_str()
        .unwrap_or_else(|| panic!("jeton du lecteur : {corps}"))
        .to_string();
    let (cle, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    api_keys::create_in_tx(
        &mut tx,
        NewApiKey {
            company_id: c.seeded.company_id,
            created_by_user_id: c.seeded.admin_user_id,
            name: "lecture".into(),
            key_hash,
            scope: ApiKeyScope::Read,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    [lecteur, cle]
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_d_un_code(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(
        &pool,
        cid,
        d(2024, 1, 1),
        &[(2025, VatMethod::Effective), (2026, VatMethod::NetTaxRate)],
    )
    .await;
    let compte = c.seeded.accounts["3000"];
    let x = vente(&pool, &c).await;
    let t = code(
        &pool,
        cid,
        "TD",
        "sale",
        Some("normal"),
        (false, true),
        "100",
    )
    .await;
    // Story 86-3 (AC-3b) : en TDFN, l'équivalent de vente proposé porte une activité.
    let act: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '54321', 'Conseil') RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE vat_codes SET activity_id = ? WHERE id = ?")
        .bind(act)
        .bind(t)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
         VALUES (?, 'net_tax_rate', ?)",
    )
    .bind(x)
    .bind(t)
    .execute(&pool)
    .await
    .unwrap();
    let url = |date: &str| format!("/api/v1/vat-codes/proposal?accountId={compte}&date={date}");

    // Sans défaut : rien, la méthode de l'année.
    let (s, b) = get(&c, &url("2025-03-02")).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b,
        json!({ "vatCodeId": null, "source": null, "method": "effective", "acquisitionCodeId": null })
    );

    defaut(&pool, compte, x).await;
    let (s, b) = get(&c, &url("2025-03-02")).await;
    assert_eq!(
        (s, b),
        (
            200,
            json!({ "vatCodeId": x, "source": "account", "method": "effective", "acquisitionCodeId": null })
        )
    );
    // En TDFN, l'équivalent.
    let (s, b) = get(&c, &url("2026-03-02")).await;
    assert_eq!(
        (s, b),
        (
            200,
            json!({ "vatCodeId": t, "source": "equivalence", "method": "net_tax_rate", "acquisitionCodeId": null })
        )
    );
    // Tout rôle, clés d'API comprises (revue de code P1, L-4) : un
    // utilisateur en rôle Consultation et une clé d'API `read` reçoivent la
    // même proposition.
    for jeton in jetons_de_lecture(&pool, &c).await {
        let (s, b) = envoyer_avec(&c, &jeton, reqwest::Method::GET, &url("2026-03-02"), None).await;
        assert_eq!(
            (s, b),
            (
                200,
                json!({ "vatCodeId": t, "source": "equivalence", "method": "net_tax_rate", "acquisitionCodeId": null })
            )
        );
    }
    // Hors assujettissement : un défaut imposable n'est pas proposé.
    let (s, b) = get(&c, &url("2023-03-02")).await;
    assert_eq!(
        (s, b),
        (
            200,
            json!({ "vatCodeId": null, "source": null, "method": null, "acquisitionCodeId": null })
        )
    );
    // … un défaut hors champ l'est, même sur un compte archivé.
    let h = code(&pool, cid, "HC", "outside", None, (true, true), "100").await;
    defaut(&pool, compte, h).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(compte)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = get(&c, &url("2023-03-02")).await;
    assert_eq!(
        (s, b),
        (
            200,
            json!({ "vatCodeId": h, "source": "account", "method": null, "acquisitionCodeId": null })
        )
    );
}

/// Story 83-4a (AC-15) — un compte dont le défaut est un code d'impôt préalable
/// sur investissements (genre `purchase`, chiffre 405, `normal`, `CH`) : la
/// proposition reste ce code et porte, en `acquisitionCodeId`, l'acquisition de
/// la même famille (chiffre de déduction 405, `normal`), retrouvée par critère
/// après l'installation du jeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_porte_la_famille_d_acquisition(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    effective_2026(&pool, &c).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_codes::install_swiss_set_in_tx(&mut tx, cid)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let par_critere = |kind: &str, fb: i16| {
        let pool = pool.clone();
        let kind = kind.to_string();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT id FROM vat_codes WHERE company_id = ? AND kind = ? AND form_box = ? \
                 AND rate_category = 'normal' AND jurisdiction = 'CH' ORDER BY code LIMIT 1",
            )
            .bind(cid)
            .bind(kind)
            .bind(fb)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    let ipi = par_critere("purchase", 405).await;
    let famille = par_critere("acquisition", 405).await;
    let compte = c.seeded.accounts["4000"];
    defaut(&pool, compte, ipi).await;
    let (s, b) = get(
        &c,
        &format!("/api/v1/vat-codes/proposal?accountId={compte}&date=2026-03-02"),
    )
    .await;
    assert_eq!(
        (s, b),
        (
            200,
            json!({ "vatCodeId": ipi, "source": "account", "method": "effective", "acquisitionCodeId": famille })
        )
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_refuse_les_parametres_mal_formes(pool: MySqlPool) {
    let c = setup(&pool).await;
    let compte = c.seeded.accounts["3000"];
    for (q, champ) in [
        ("date=2026-03-02".to_string(), "accountId"),
        ("accountId=abc&date=2026-03-02".to_string(), "accountId"),
        (format!("accountId={compte}"), "date"),
        (format!("accountId={compte}&date=02.03.2026"), "date"),
        (format!("accountId={compte}&date=0999-12-31"), "date"),
    ] {
        let (s, b) = get(&c, &format!("/api/v1/vat-codes/proposal?{q}")).await;
        assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{q} : {b}");
        assert!(
            b["error"]["message"].as_str().unwrap().contains(champ),
            "{q} : {b}"
        );
    }
    let (s, _) = get(
        &c,
        &format!(
            "/api/v1/vat-codes/proposal?accountId={}&date=2026-03-02",
            compte + 1000
        ),
    )
    .await;
    assert_eq!(s, 404);
}

/// Story 85-8a2 (AC-6, AC-7 (a) et (b), C-8a2-2, C-8a2-3) — la proposition **sans
/// contexte** (`GET /vat-codes/proposal?accountId=…&date=…`, l'appel de la saisie d'une
/// écriture) suit la règle de méthode du code d'achat « sans impôt préalable » (genre
/// `purchase`, suisse, ni catégorie ni chiffre ; valable en toutes méthodes) posé en
/// défaut d'un compte de charge : proposé en méthode effective, **non proposé** en TDFN ni
/// au taux forfaitaire (`vatCodeId: null`), proposé hors assujettissement (il ne demande
/// pas l'assujettissement).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_sans_contexte_suit_la_regle_de_methode(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(
        &pool,
        cid,
        d(2024, 1, 1),
        &[
            (2024, VatMethod::Effective),
            (2025, VatMethod::NetTaxRate),
            (2026, VatMethod::FlatRate),
        ],
    )
    .await;
    let sansip: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, form_box, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'SIP', 'Libellé', 'purchase', NULL, NULL, TRUE, TRUE, TRUE, 0) RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let compte = c.seeded.accounts["4000"];
    defaut(&pool, compte, sansip).await;
    let url = |date: &str| format!("/api/v1/vat-codes/proposal?accountId={compte}&date={date}");
    for (date, attendu) in [
        (
            "2024-03-02",
            json!({ "vatCodeId": sansip, "source": "account", "method": "effective", "acquisitionCodeId": null }),
        ),
        (
            "2025-03-02",
            json!({ "vatCodeId": null, "source": null, "method": "net_tax_rate", "acquisitionCodeId": null }),
        ),
        (
            "2026-03-02",
            json!({ "vatCodeId": null, "source": null, "method": "flat_rate", "acquisitionCodeId": null }),
        ),
        (
            "2023-03-02",
            json!({ "vatCodeId": sansip, "source": "account", "method": null, "acquisitionCodeId": null }),
        ),
    ] {
        let (s, b) = get(&c, &url(date)).await;
        assert_eq!((s, b), (200, attendu), "{date}");
    }
}

// ---------------------------------------------------------------------------
// Story 85-8a1 (AC-4, AC-7 a) — un code d'achat sur un compte de produit
// ---------------------------------------------------------------------------

/// Une vente de 100 au crédit du produit 3000, sa ligne de base codée `x`,
/// sans ligne de TVA.
fn vente_codee_sans_tva(c: &Ctx, date: &str, x: i64) -> Value {
    let a = &c.seeded.accounts;
    json!({
        "entryDate": date, "journal": "OD", "description": format!("vente {date}"),
        "lines": [
            { "accountId": a["1100"], "debit": "100.00", "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(x, "base", 1) },
        ],
    })
}

/// AC-7 (a) — `POST` d'une vente dont la ligne de base d'un produit porte un
/// code d'impôt préalable (genre `purchase`) : `201`, `warnings` porte
/// `VAT_PURCHASE_CODE_ON_REVENUE` avec `line` et `group`, l'audit le retient ;
/// la même vente codée d'un code de vente : aucun avertissement ; le `PUT` le
/// rend aussi. Jamais un refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s8a1_un_code_d_achat_sur_un_produit_est_signale(pool: MySqlPool) {
    let c = setup(&pool).await;
    effective_2026(&pool, &c).await;
    // Codes fictifs sans catégorie : aucun avertissement base × taux.
    let achat = code(
        &pool,
        c.seeded.company_id,
        "A81",
        "purchase",
        None,
        (true, false),
        "100",
    )
    .await;
    let vente_hc = code(
        &pool,
        c.seeded.company_id,
        "V82",
        "sale",
        None,
        (true, false),
        "100",
    )
    .await;
    let attendu = json!([{ "code": "VAT_PURCHASE_CODE_ON_REVENUE", "line": 2, "group": 1 }]);

    let (s, e) = post(&c, vente_codee_sans_tva(&c, "2026-03-02", achat)).await;
    assert_eq!(s, 201, "jamais un refus : {e}");
    assert_eq!(e["warnings"], attendu, "{e}");
    let id = e["id"].as_i64().unwrap();
    let details = audit(&pool, "journal_entry.created", id).await;
    assert_eq!(details["vatWarnings"], attendu, "{details}");

    // Une autre date : sinon un doublon probable (les codes n'y comptent pas).
    let (s, e2) = post(&c, vente_codee_sans_tva(&c, "2026-03-03", vente_hc)).await;
    assert_eq!(s, 201, "{e2}");
    assert!(e2.get("warnings").is_none(), "code de vente : {e2}");

    // PUT : une ligne, même avertissement.
    let mut corps = vente_codee_sans_tva(&c, "2026-03-02", achat);
    corps["description"] = json!("modifiée");
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, id, corps).await;
    assert_eq!(s, 200, "{m}");
    assert_eq!(m["warnings"], attendu, "{m}");
    let details = audit(&pool, "journal_entry.updated", id).await;
    assert_eq!(details["vatWarnings"], attendu, "{details}");
}

// ---------------------------------------------------------------------------
// Story 86-3 — saisie en TDFN : codes d'activité, avertissements de taux net
// ---------------------------------------------------------------------------

/// Une activité créée par la route de 86-1b ; rend son identifiant.
async fn activite(c: &Ctx, numero: &str) -> i64 {
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-activities",
        Some(json!({ "activityNumber": numero, "label": "Conseil" })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["activity"]["id"].as_i64().unwrap()
}

/// Un code d'activité (vente, catégorie `normal`) créé par la route des codes
/// (86-1b, AC-3), valide pour `methods` (TDFN, taux forfaitaire) ; rend son id.
async fn code_d_activite(c: &Ctx, code: &str, activite: i64, methods: &[&str]) -> i64 {
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-codes",
        Some(json!({ "code": code, "label": "Ventes", "kind": "sale",
                     "rateCategory": "normal", "methods": methods, "activityId": activite })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

/// Un code de vente valide en effective seulement, avec ses équivalences, créé par
/// la route des codes ; rend son identifiant.
async fn vente_effective_vers(c: &Ctx, code: &str, equivalences: Value) -> i64 {
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-codes",
        Some(
            json!({ "code": code, "label": "Vente", "kind": "sale", "formBox": null,
                     "rateCategory": "normal", "methods": ["effective"],
                     "equivalences": equivalences }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

/// Le taux net d'une activité pour une année, par la route de 86-1b.
async fn poser_taux_net(c: &Ctx, activite: i64, annee: i32, method: &str) {
    let (s, b) = envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-activities/{activite}/net-rates/{annee}"),
        Some(json!({ "method": method, "rate": "6.2" })),
    )
    .await;
    assert!(s == 200 || s == 201, "{s} {b}");
}

/// Une vente de 100 TVA comprise codée `x` en `base`, sans ligne de TVA.
fn vente_d_activite(c: &Ctx, date: &str, x: i64) -> Value {
    vente_codee_sans_tva(c, date, x)
}

/// AC-1 — la proposition par équivalence rend le code d'activité (TDFN, puis taux
/// forfaitaire pour une association) ; en effective, le défaut ; équivalent
/// désactivé : rien. Aucun code de production neuf.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposition_code_d_activite_par_equivalence(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    sqlx::query("UPDATE companies SET org_type = 'Association' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    assujettir(
        &pool,
        cid,
        d(2024, 1, 1),
        &[
            (2024, VatMethod::Effective),
            (2025, VatMethod::NetTaxRate),
            (2026, VatMethod::FlatRate),
        ],
    )
    .await;
    let a = activite(&c, "12345").await;
    let tdfn = code_d_activite(&c, "ACT1", a, &["net_tax_rate"]).await;
    let forfait = code_d_activite(&c, "ACT2", a, &["flat_rate"]).await;
    let x = vente_effective_vers(
        &c,
        "VE",
        json!([{ "method": "net_tax_rate", "equivalentCodeId": tdfn },
               { "method": "flat_rate", "equivalentCodeId": forfait }]),
    )
    .await;
    let compte = c.seeded.accounts["3000"];
    defaut(&pool, compte, x).await;
    let url = |date: &str| format!("/api/v1/vat-codes/proposal?accountId={compte}&date={date}");
    for (date, attendu) in [
        (
            "2025-03-02",
            json!({ "vatCodeId": tdfn, "source": "equivalence", "method": "net_tax_rate", "acquisitionCodeId": null }),
        ),
        (
            "2026-03-02",
            json!({ "vatCodeId": forfait, "source": "equivalence", "method": "flat_rate", "acquisitionCodeId": null }),
        ),
        (
            "2024-03-02",
            json!({ "vatCodeId": x, "source": "account", "method": "effective", "acquisitionCodeId": null }),
        ),
    ] {
        let (s, b) = get(&c, &url(date)).await;
        assert_eq!((s, b), (200, attendu), "{date}");
    }
    // Équivalent désactivé : rien.
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(tdfn)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = get(&c, &url("2025-03-02")).await;
    assert_eq!((s, b["vatCodeId"].clone()), (200, Value::Null), "{b}");
}

/// AC-3 — les contrôles existants tiennent avec un code d'activité.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_controles_tiennent_avec_un_code_d_activite(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(
        &pool,
        cid,
        d(2024, 1, 1),
        &[(2025, VatMethod::Effective), (2026, VatMethod::NetTaxRate)],
    )
    .await;
    let a = activite(&c, "12345").await;
    let x = code_d_activite(&c, "ACT1", a, &["net_tax_rate"]).await;
    // 1. base seule : 201.
    let (s, b) = post(&c, vente_d_activite(&c, "2026-03-02", x)).await;
    assert_eq!(s, 201, "{b}");
    // 2. avec une ligne de TVA du même code : refus.
    let (s, b) = post(&c, vente_100(&c, "2026-03-03", x, "8.10")).await;
    refus(s, &b, "VAT_TAX_LINE_NOT_ALLOWED", 3);
    // 3. en effective : code non valide pour la méthode.
    let (s, b) = post(&c, vente_d_activite(&c, "2025-03-02", x)).await;
    refus(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD", 2);
    // 4. acquisition (trois méthodes) en base seule au débit d'une charge : 201 ; avec
    //    une ligne de TVA : refus.
    let acq: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, form_box, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'ACQ', 'Libellé', 'acquisition', 'normal', 400, TRUE, TRUE, TRUE, 100) \
         RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let ac = &c.seeded.accounts;
    let charge = |date: &str, avec_tva: bool| {
        let mut lignes = vec![
            json!({ "accountId": ac["4000"], "debit": "100.00", "credit": "0", "vat": vat(acq, "base", 1) }),
            json!({ "accountId": ac["1000"], "debit": "0", "credit": "100.00" }),
        ];
        if avec_tva {
            lignes.push(
                json!({ "accountId": c.impot_prealable, "debit": "8.10", "credit": "0",
                                "vat": vat(acq, "tax", 1) }),
            );
            lignes.push(
                json!({ "accountId": c.tva_due, "debit": "0", "credit": "8.10",
                                "vat": vat(acq, "tax", 1) }),
            );
        }
        json!({ "entryDate": date, "journal": "OD", "description": format!("achat {date}"),
                "lines": lignes })
    };
    let (s, b) = post(&c, charge("2026-04-02", false)).await;
    assert_eq!(s, 201, "{b}");
    let (s, b) = post(&c, charge("2026-04-03", true)).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_TAX_LINE_NOT_ALLOWED"),
        "{b}"
    );
    // 5. correction 415 en base seule : 201.
    let cor: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, form_box, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'COR', 'Libellé', 'correction', 'normal', 415, TRUE, TRUE, TRUE, 100) \
         RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let corps = json!({ "entryDate": "2026-05-02", "journal": "OD", "description": "correction",
        "lines": [
            { "accountId": ac["4000"], "debit": "0", "credit": "20.00", "vat": vat(cor, "base", 1) },
            { "accountId": ac["1000"], "debit": "20.00", "credit": "0" },
        ] });
    let (s, b) = post(&c, corps).await;
    assert_eq!(s, 201, "{b}");
    // 6. diminution : code d'activité au débit d'un produit.
    let corps = json!({ "entryDate": "2026-06-02", "journal": "OD", "description": "rabais",
        "lines": [
            { "accountId": ac["3000"], "debit": "10.00", "credit": "0", "vat": vat(x, "base", 1) },
            { "accountId": ac["1100"], "debit": "0", "credit": "10.00" },
        ] });
    let (s, b) = post(&c, corps).await;
    assert_eq!(s, 201, "{b}");
}

/// AC-3b — une vente imposable sans activité valide en TDFN (code d'avant 86-1b,
/// monté par SQL : la route le refuse, `ActivityRequired`) n'est pas proposée en
/// TDFN ; en effective, si ; dotée d'une activité, elle l'est en TDFN.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposition_vente_imposable_sans_activite_en_tdfn(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(
        &pool,
        cid,
        d(2024, 1, 1),
        &[(2025, VatMethod::Effective), (2026, VatMethod::NetTaxRate)],
    )
    .await;
    let v = code(
        &pool,
        cid,
        "VN",
        "sale",
        Some("normal"),
        (true, true),
        "100",
    )
    .await;
    let compte = c.seeded.accounts["3000"];
    defaut(&pool, compte, v).await;
    let url = |date: &str| format!("/api/v1/vat-codes/proposal?accountId={compte}&date={date}");
    let (s, b) = get(&c, &url("2025-03-02")).await;
    assert_eq!(
        (s, b["vatCodeId"].clone(), b["source"].clone()),
        (200, json!(v), json!("account"))
    );
    let (s, b) = get(&c, &url("2026-03-02")).await;
    assert_eq!((s, b["vatCodeId"].clone()), (200, Value::Null), "{b}");
    // Le même code reçoit une activité (méthodes sans effective) : proposé.
    let a = activite(&c, "12345").await;
    sqlx::query("UPDATE vat_codes SET activity_id = ?, valid_effective = FALSE WHERE id = ?")
        .bind(a)
        .bind(v)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = get(&c, &url("2026-03-02")).await;
    assert_eq!(
        (s, b["vatCodeId"].clone(), b["source"].clone()),
        (200, json!(v), json!("account"))
    );
}

/// AC-5, AC-7 — en TDFN, une ligne d'activité sans taux net : `201` et
/// `VAT_NET_RATE_MISSING` (avec `activityId`, `year`), à l'audit aussi ; le taux
/// posé : rien ; un taux d'une autre méthode : `VAT_NET_RATE_METHOD_MISMATCH` avec
/// `rateMethod`. En effective, jamais.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_avertissements_de_taux_net_a_la_saisie(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettir(
        &pool,
        cid,
        d(2024, 1, 1),
        &[(2025, VatMethod::Effective), (2026, VatMethod::NetTaxRate)],
    )
    .await;
    let a = activite(&c, "12345").await;
    let x = code_d_activite(&c, "ACT1", a, &["net_tax_rate"]).await;
    let attendu = json!([{ "code": "VAT_NET_RATE_MISSING", "line": 2, "group": 1,
                           "activityId": a, "year": 2026 }]);
    let (s, e) = post(&c, vente_d_activite(&c, "2026-03-02", x)).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(e["warnings"], attendu, "{e}");
    let id = e["id"].as_i64().unwrap();
    let details = audit(&pool, "journal_entry.created", id).await;
    assert_eq!(details["vatWarnings"], attendu, "{details}");

    // Le taux posé : la même écriture modifiée n'avertit plus.
    poser_taux_net(&c, a, 2026, "net_tax_rate").await;
    let mut corps = vente_d_activite(&c, "2026-03-02", x);
    corps["description"] = json!("modifiée");
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, id, corps).await;
    assert_eq!(s, 200, "{m}");
    assert!(m.get("warnings").is_none(), "{m}");

    // Un taux d'une autre méthode (admis et averti à sa route, C-1-10).
    let b = activite(&c, "23456").await;
    let y = code_d_activite(&c, "ACT2", b, &["net_tax_rate"]).await;
    poser_taux_net(&c, b, 2026, "flat_rate").await;
    let (s, e) = post(&c, vente_d_activite(&c, "2026-03-03", y)).await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(
        e["warnings"],
        json!([{ "code": "VAT_NET_RATE_METHOD_MISMATCH", "line": 2, "group": 1,
                 "activityId": b, "year": 2026, "rateMethod": "flat_rate" }]),
        "{e}"
    );
}
