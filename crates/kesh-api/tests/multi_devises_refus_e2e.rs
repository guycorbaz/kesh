//! Multi-devises — les refus et les calculs du serveur repris par le lot de solde
//! 1D : message propre à chaque `FX_AMOUNT_MISMATCH` (#1290, #1293), comptes de
//! change propres à la création d'un compte sans devise (#1281), colonnes à 0
//! d'une ligne en devise (#1311), message traduit de la conversion (#1323).
//!
//! Harnais recopié, comme dans les autres fichiers E2E de ce répertoire.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_i18n::{I18nBundle, Locale};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

// ============================================================
// Harnais
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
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

fn catalogues() -> I18nBundle {
    I18nBundle::load(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("kesh-i18n/locales"),
    )
    .expect("catalogues")
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(catalogues());
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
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

struct Ctx {
    app: TestApp,
    jwt: String,
    s: SeededCompany,
    usd: i64,
    /// Compte de charge en CHF, admis comme compte de change.
    change: i64,
}

async fn compte(
    pool: &MySqlPool,
    company_id: i64,
    numero: &str,
    genre: &str,
    devise: Option<&str>,
    role: Option<&str>,
) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, currency, role) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(numero)
    .bind(format!("Compte {numero}"))
    .bind(genre)
    .bind(devise)
    .bind(role)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Société et exercice multi-devises, un compte en USD, un compte de report.
async fn monter(pool: &MySqlPool) -> Ctx {
    let s = seed_accounting_company(pool).await.unwrap();
    let c = s.company_id;
    let change = compte(pool, c, "6950", "Expense", None, None).await;
    let transit = compte(pool, c, "1090", "Asset", None, None).await;
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(change)
    .bind(change)
    .bind(transit)
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("UPDATE fiscal_years SET multi_currency = TRUE WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(pool)
        .await
        .unwrap();
    let usd = compte(pool, c, "1022", "Asset", Some("USD"), None).await;
    compte(pool, c, "2970", "Liability", None, Some("RetainedEarnings")).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(s.admin_user_id, "Admin", c);
    Ctx {
        app,
        jwt,
        s,
        usd,
        change,
    }
}

async fn envoyer(ctx: &Ctx, chemin: &str, corps: &Value) -> (u16, Value) {
    let r = ctx
        .app
        .client
        .post(format!("{}{chemin}", ctx.app.base_url))
        .bearer_auth(&ctx.jwt)
        .json(corps)
        .send()
        .await
        .unwrap();
    let status = r.status().as_u16();
    (status, r.json().await.unwrap_or(Value::Null))
}

fn code(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

fn message(b: &Value) -> &str {
    b["error"]["message"].as_str().unwrap_or("")
}

/// `POST /journal-entries` : la ligne en USD, contre un compte en CHF au crédit.
async fn ecriture(ctx: &Ctx, mut ligne: Value, contre: &str) -> (u16, Value) {
    ligne["accountId"] = json!(ctx.usd);
    let corps = json!({
        "entryDate": "2026-03-15", "journal": "OD", "description": "Ligne en devise",
        "lines": [
            ligne,
            { "accountId": ctx.s.accounts["3000"], "debit": "0", "credit": contre },
        ],
    });
    envoyer(ctx, "/api/v1/journal-entries", &corps).await
}

/// #1293 — `foreign.chf` contraire à `debit` : le code ne change pas, le message
/// parle du débit ou du crédit, non du cours.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chf_contraire_au_debit_le_message_le_dit(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (st, b) = ecriture(
        &ctx,
        json!({ "debit": "90.00", "credit": "0",
                "foreign": { "amount": "100", "rate": "0.90", "chf": "91.00" } }),
        "90.00",
    )
    .await;
    assert_eq!((st, code(&b)), (400, "FX_AMOUNT_MISMATCH"), "{b}");
    assert_eq!(
        b["error"]["details"],
        json!({ "line": 1, "expected": "91.00", "provided": "90.00" })
    );
    assert!(message(&b).contains("débit"), "{b}");
    assert!(!message(&b).contains("multiplié"), "{b}");

    // Le CHF contraire au cours garde son message.
    let (st, b) = ecriture(
        &ctx,
        json!({ "debit": "91.00", "credit": "0", "foreign": { "amount": "100", "rate": "0.90" } }),
        "91.00",
    )
    .await;
    assert_eq!((st, code(&b)), (400, "FX_AMOUNT_MISMATCH"), "{b}");
    assert!(message(&b).contains("multiplié"), "{b}");
}

/// #1290 — sans cours saisi, un CHF qu'aucun cours ne redonne : le message
/// demande de corriger le CHF ou de saisir le cours.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chf_sans_cours_possible_le_message_demande_le_cours(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let foreign = json!({ "amount": "10000000000000", "chf": "9123456789012.34", "side": "debit" });
    let (st, b) = ecriture(&ctx, json!({ "foreign": foreign }), "9123456789012.34").await;
    assert_eq!((st, code(&b)), (400, "FX_AMOUNT_MISMATCH"), "{b}");
    assert_eq!(b["error"]["details"]["provided"], "9123456789012.34", "{b}");
    assert!(message(&b).contains("saisissez le cours"), "{b}");
    assert!(!message(&b).contains("multiplié"), "{b}");

    let (st, b) = envoyer(
        &ctx,
        "/api/v1/opening-balances",
        &json!({ "lines": [
            { "accountId": ctx.usd, "foreign": foreign },
            { "accountId": ctx.s.accounts["2000"], "debit": "0", "credit": "9123456789012.34" },
        ]}),
    )
    .await;
    assert_eq!((st, code(&b)), (400, "FX_AMOUNT_MISMATCH"), "{b}");
    assert!(message(&b).contains("saisissez le cours"), "{b}");
}

/// #1311 — `debit` et `credit` à 0 avec un `side` : le CHF est calculé, à
/// l'ouverture, au complément et à la saisie d'une écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn colonnes_a_zero_avec_un_cote_le_chf_est_calcule(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ligne = |cote: &str| {
        json!({ "accountId": ctx.usd, "debit": "0", "credit": "0",
                "foreign": { "amount": "100", "rate": "0.9", "side": cote } })
    };
    let ouverture = json!({ "lines": [
        ligne("debit"),
        { "accountId": ctx.s.accounts["2000"], "debit": "0", "credit": "90.00" },
    ]});
    let (st, b) = envoyer(&ctx, "/api/v1/opening-balances", &ouverture).await;
    assert_eq!(st, 201, "{b}");
    assert_eq!(b["lines"][0]["debit"], "90.0000", "{b}");

    let usd2 = compte(&pool, ctx.s.company_id, "1023", "Asset", Some("USD"), None).await;
    let mut l = ligne("credit");
    l["accountId"] = json!(usd2);
    let (st, b) = envoyer(
        &ctx,
        "/api/v1/opening-balances/complete",
        &json!({ "lines": [l] }),
    )
    .await;
    assert_eq!(st, 201, "{b}");
    assert_eq!(b["lines"][0]["credit"], "90.0000", "{b}");

    let (st, b) = ecriture(&ctx, ligne("debit"), "90.00").await;
    assert_eq!(st, 201, "{b}");
    assert_eq!(b["lines"][0]["debit"], "90.0000", "{b}");
}

/// #1311 — sans `side`, rien ne dit où poser le CHF : la ligne reste refusée.
/// Un côté contraire à une colonne remplie l'est toujours aussi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn colonnes_a_zero_sans_cote_restent_refusees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for (ligne, attendu) in [
        (
            json!({ "debit": "0", "credit": "0", "foreign": { "amount": "100", "rate": "0.9" } }),
            "FX_AMOUNT_MISMATCH",
        ),
        (
            json!({ "debit": "90", "credit": "0",
                    "foreign": { "amount": "100", "rate": "0.9", "side": "credit" } }),
            "VALIDATION_ERROR",
        ),
        (
            json!({ "debit": "0", "credit": "0", "foreign": { "amount": "100", "side": "debit" } }),
            "VALIDATION_ERROR",
        ),
    ] {
        let (st, b) = ecriture(&ctx, ligne.clone(), "90.00").await;
        assert_eq!((st, code(&b)), (400, attendu), "{ligne} : {b}");
    }
}

/// #1281 — comptes de change propres sans devise, à la création : le message
/// parle du compte, non du mode, que la société a déjà ; code et `details`
/// inchangés. Une société mono-devise garde le message du mode.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn creation_sans_devise_avec_comptes_propres_le_message_parle_du_compte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let corps = json!({ "number": "1030", "name": "Compte", "accountType": "Asset",
        "fxGainAccountId": ctx.change, "fxLossAccountId": ctx.change });
    let attendus = json!({ "field": "fxGainAccountId", "reason": "unexpected" });
    let (st, b) = envoyer(&ctx, "/api/v1/accounts", &corps).await;
    assert_eq!((st, code(&b)), (400, "FX_ACCOUNT_INVALID"), "{b}");
    assert_eq!(b["error"]["details"], attendus);
    assert!(message(&b).contains("sur un compte en devise"), "{b}");
    assert!(!message(&b).contains("mode multi-devises"), "{b}");

    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = FALSE, fx_gain_account_id = NULL, \
         fx_loss_account_id = NULL, fx_transit_account_id = NULL WHERE id = ?",
    )
    .bind(ctx.s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (st, b) = envoyer(&ctx, "/api/v1/accounts", &corps).await;
    assert_eq!((st, code(&b)), (400, "FX_ACCOUNT_INVALID"), "{b}");
    assert_eq!(b["error"]["details"], attendus);
    assert!(message(&b).contains("mode multi-devises"), "{b}");
}

/// #1323 — le refus d'une conversion qui n'a pas deux écritures vient du
/// catalogue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn conversion_sans_deux_ecritures_message_du_catalogue(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (st, b) = envoyer(
        &ctx,
        "/api/v1/journal-entries/conversions",
        &json!({ "entries": [] }),
    )
    .await;
    assert_eq!((st, code(&b)), (400, "VALIDATION_ERROR"), "{b}");
    let attendu = catalogues().format(&Locale::FrCh, "error-conversion-two-entries", None);
    assert_eq!(message(&b), attendu);
}

/// Les messages du lot existent dans les quatre langues, chacun distinct.
#[test]
fn messages_dans_les_quatre_langues() {
    let bundle = catalogues();
    for cle in [
        "error-conversion-two-entries",
        "error-fx-account-unexpected-create",
        "error-fx-chf-differs-from-debit-credit",
        "error-fx-chf-no-exact-rate",
    ] {
        let mut textes: Vec<String> = Locale::ALL
            .iter()
            .map(|l| bundle.format(l, cle, None))
            .collect();
        assert!(textes.iter().all(|t| t != cle), "{cle} : {textes:?}");
        textes.sort();
        textes.dedup();
        assert_eq!(textes.len(), 4, "{cle} : {textes:?}");
    }
}
